//! Main Deposit Pool — accepts XLM, mints stXLM, routes yield via Strategy Router.

#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, token, Address, Env,
};
use stellar_rbac::{RbacContract, RbacContractClient, ROLE_ADMIN};

// ── Storage keys ──────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone)]
pub enum PoolKey {
    RbacId,
    StxlmId,
    RouterId,
    XlmId,
    TotalDeposited,
}

// ── Errors ────────────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Copy, Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum PoolError {
    Paused = 1,
    ZeroAmount = 2,
    Unauthorized = 3,
    InsufficientShares = 4,
}

// ── Contract ──────────────────────────────────────────────────────────────────

#[contract]
pub struct PoolContract;

#[contractimpl]
impl PoolContract {
    /// One-time setup. The pool contract address must already hold MINTER role
    /// in the RBAC contract before deposits can succeed.
    pub fn initialize(
        env: Env,
        rbac_id: Address,
        stxlm_id: Address,
        router_id: Address,
        xlm_id: Address,
    ) {
        env.storage().instance().set(&PoolKey::RbacId, &rbac_id);
        env.storage().instance().set(&PoolKey::StxlmId, &stxlm_id);
        env.storage().instance().set(&PoolKey::RouterId, &router_id);
        env.storage().instance().set(&PoolKey::XlmId, &xlm_id);
        env.storage().instance().set(&PoolKey::TotalDeposited, &0_i128);
    }

    // ── User actions ──────────────────────────────────────────────────────

    /// Deposit `amount` stroops of XLM; receive stXLM at current exchange rate.
    pub fn deposit(env: Env, depositor: Address, amount: i128) -> Result<i128, PoolError> {
        depositor.require_auth();
        Self::_assert_not_paused(&env)?;
        if amount <= 0 {
            return Err(PoolError::ZeroAmount);
        }

        // Pull XLM from depositor into pool
        let xlm_id: Address = env.storage().instance().get(&PoolKey::XlmId).unwrap();
        let xlm = token::Client::new(&env, &xlm_id);
        xlm.transfer(&depositor, &env.current_contract_address(), &amount);

        // Compute shares: shares = amount * total_supply / total_deposited  (or 1:1 if first)
        let shares = Self::_shares_for(&env, amount);

        // Mint stXLM
        let stxlm_id: Address = env.storage().instance().get(&PoolKey::StxlmId).unwrap();
        let stxlm = stellar_stxlm::StXlmTokenClient::new(&env, &stxlm_id);
        stxlm.mint(&env.current_contract_address(), &depositor, &shares);

        // Update TVL
        let total: i128 = env
            .storage()
            .instance()
            .get(&PoolKey::TotalDeposited)
            .unwrap_or(0);
        env.storage()
            .instance()
            .set(&PoolKey::TotalDeposited, &(total + amount));

        Ok(shares)
    }

    /// Burn `shares` of stXLM; receive proportional XLM back.
    pub fn withdraw(env: Env, user: Address, shares: i128) -> Result<i128, PoolError> {
        user.require_auth();
        Self::_assert_not_paused(&env)?;
        if shares <= 0 {
            return Err(PoolError::ZeroAmount);
        }

        let xlm_amount = Self::_xlm_for(&env, shares);

        // Burn stXLM
        let stxlm_id: Address = env.storage().instance().get(&PoolKey::StxlmId).unwrap();
        let stxlm = stellar_stxlm::StXlmTokenClient::new(&env, &stxlm_id);
        stxlm.burn(&env.current_contract_address(), &user, &shares);

        // Send XLM back
        let xlm_id: Address = env.storage().instance().get(&PoolKey::XlmId).unwrap();
        let xlm = token::Client::new(&env, &xlm_id);
        xlm.transfer(&env.current_contract_address(), &user, &xlm_amount);

        let total: i128 = env
            .storage()
            .instance()
            .get(&PoolKey::TotalDeposited)
            .unwrap_or(0);
        env.storage()
            .instance()
            .set(&PoolKey::TotalDeposited, &(total - xlm_amount));

        Ok(xlm_amount)
    }

    // ── Admin ─────────────────────────────────────────────────────────────

    /// Harvest yield from the router and credit it to the pool's TVL,
    /// increasing the stXLM exchange rate for all holders.
    pub fn harvest(env: Env, caller: Address) -> Result<i128, PoolError> {
        caller.require_auth();
        Self::_require_admin(&env, &caller);

        let router_id: Address = env.storage().instance().get(&PoolKey::RouterId).unwrap();
        let router = stellar_strategy_router::StrategyRouterClient::new(&env, &router_id);
        let yield_amount = router.harvest();

        let total: i128 = env
            .storage()
            .instance()
            .get(&PoolKey::TotalDeposited)
            .unwrap_or(0);
        env.storage()
            .instance()
            .set(&PoolKey::TotalDeposited, &(total + yield_amount));

        Ok(yield_amount)
    }

    // ── Views ─────────────────────────────────────────────────────────────

    pub fn total_deposited(env: Env) -> i128 {
        env.storage()
            .instance()
            .get(&PoolKey::TotalDeposited)
            .unwrap_or(0)
    }

    /// Exchange rate: how many stroops of XLM one stXLM is worth (scaled ×10^7).
    pub fn exchange_rate(env: Env) -> i128 {
        let stxlm_id: Address = env.storage().instance().get(&PoolKey::StxlmId).unwrap();
        let stxlm = stellar_stxlm::StXlmTokenClient::new(&env, &stxlm_id);
        let supply = stxlm.total_supply();
        if supply == 0 {
            return 10_000_000; // 1.0 in 7-decimal fixed point
        }
        let total: i128 = env
            .storage()
            .instance()
            .get(&PoolKey::TotalDeposited)
            .unwrap_or(0);
        total * 10_000_000 / supply
    }

    // ── Internal ──────────────────────────────────────────────────────────

    fn _shares_for(env: &Env, xlm_amount: i128) -> i128 {
        let stxlm_id: Address = env.storage().instance().get(&PoolKey::StxlmId).unwrap();
        let stxlm = stellar_stxlm::StXlmTokenClient::new(env, &stxlm_id);
        let supply = stxlm.total_supply();
        let total: i128 = env
            .storage()
            .instance()
            .get(&PoolKey::TotalDeposited)
            .unwrap_or(0);
        if supply == 0 || total == 0 {
            xlm_amount // 1:1 bootstrap
        } else {
            xlm_amount * supply / total
        }
    }

    fn _xlm_for(env: &Env, shares: i128) -> i128 {
        let stxlm_id: Address = env.storage().instance().get(&PoolKey::StxlmId).unwrap();
        let stxlm = stellar_stxlm::StXlmTokenClient::new(env, &stxlm_id);
        let supply = stxlm.total_supply();
        let total: i128 = env
            .storage()
            .instance()
            .get(&PoolKey::TotalDeposited)
            .unwrap_or(0);
        if supply == 0 {
            shares
        } else {
            shares * total / supply
        }
    }

    fn _assert_not_paused(env: &Env) -> Result<(), PoolError> {
        let rbac_id: Address = env.storage().instance().get(&PoolKey::RbacId).unwrap();
        let rbac = RbacContractClient::new(env, &rbac_id);
        if rbac.is_paused() {
            return Err(PoolError::Paused);
        }
        Ok(())
    }

    fn _require_admin(env: &Env, caller: &Address) {
        let rbac_id: Address = env.storage().instance().get(&PoolKey::RbacId).unwrap();
        let rbac = RbacContractClient::new(env, &rbac_id);
        if !rbac.has_role(&ROLE_ADMIN, caller) {
            panic!("pool: caller lacks ADMIN role");
        }
    }
}
