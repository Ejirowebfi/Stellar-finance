//! Strategy Router — manages a registry of yield strategies.
//! Only OPERATOR role may add/remove strategies; only the Pool may call harvest.

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, vec, Address, Env, Vec};
use stellar_rbac::{RbacContractClient, ROLE_MINTER, ROLE_OPERATOR};

#[contracttype]
#[derive(Clone)]
pub enum RouterKey {
    RbacId,
    PoolId,
    Strategies,
}

#[contracttype]
#[derive(Copy, Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum RouterError {
    Unauthorized = 1,
    StrategyNotFound = 2,
}

#[contract]
pub struct StrategyRouter;

#[contractimpl]
impl StrategyRouter {
    pub fn initialize(env: Env, rbac_id: Address, pool_id: Address) {
        env.storage().instance().set(&RouterKey::RbacId, &rbac_id);
        env.storage().instance().set(&RouterKey::PoolId, &pool_id);
        let empty: Vec<Address> = vec![&env];
        env.storage().instance().set(&RouterKey::Strategies, &empty);
    }

    // ── Operator-gated ────────────────────────────────────────────────────

    pub fn add_strategy(env: Env, caller: Address, strategy: Address) -> Result<(), RouterError> {
        caller.require_auth();
        Self::_require_operator(&env, &caller);
        let mut strategies: Vec<Address> = env
            .storage()
            .instance()
            .get(&RouterKey::Strategies)
            .unwrap();
        strategies.push_back(strategy);
        env.storage()
            .instance()
            .set(&RouterKey::Strategies, &strategies);
        Ok(())
    }

    pub fn remove_strategy(
        env: Env,
        caller: Address,
        strategy: Address,
    ) -> Result<(), RouterError> {
        caller.require_auth();
        Self::_require_operator(&env, &caller);
        let strategies: Vec<Address> = env
            .storage()
            .instance()
            .get(&RouterKey::Strategies)
            .unwrap();
        let mut updated: Vec<Address> = vec![&env];
        let mut found = false;
        for s in strategies.iter() {
            if s == strategy {
                found = true;
            } else {
                updated.push_back(s);
            }
        }
        if !found {
            return Err(RouterError::StrategyNotFound);
        }
        env.storage()
            .instance()
            .set(&RouterKey::Strategies, &updated);
        Ok(())
    }

    // ── Pool-gated ────────────────────────────────────────────────────────

    /// Calls each registered strategy's `harvest()` and returns total yield in stroops.
    /// In production each strategy contract would transfer XLM back to the pool.
    pub fn harvest(env: Env) -> i128 {
        // Only the pool (MINTER role holder) may trigger harvest
        let caller = env.current_contract_address();
        Self::_require_pool(&env, &caller);

        let strategies: Vec<Address> = env
            .storage()
            .instance()
            .get(&RouterKey::Strategies)
            .unwrap();

        let mut total_yield: i128 = 0;
        for strategy_id in strategies.iter() {
            // Each strategy must implement a `harvest() -> i128` interface
            let strategy = YieldStrategyClient::new(&env, &strategy_id);
            total_yield += strategy.harvest();
        }
        total_yield
    }

    pub fn strategies(env: Env) -> Vec<Address> {
        env.storage()
            .instance()
            .get(&RouterKey::Strategies)
            .unwrap()
    }

    // ── Helpers ───────────────────────────────────────────────────────────

    fn _require_operator(env: &Env, caller: &Address) {
        let rbac_id: Address = env.storage().instance().get(&RouterKey::RbacId).unwrap();
        let rbac = RbacContractClient::new(env, &rbac_id);
        if !rbac.has_role(&ROLE_OPERATOR, caller) {
            panic!("router: caller lacks OPERATOR role");
        }
    }

    fn _require_pool(env: &Env, caller: &Address) {
        let rbac_id: Address = env.storage().instance().get(&RouterKey::RbacId).unwrap();
        let rbac = RbacContractClient::new(env, &rbac_id);
        if !rbac.has_role(&ROLE_MINTER, caller) {
            panic!("router: only pool may harvest");
        }
    }
}

// ── Minimal strategy interface (implemented by each strategy contract) ────────

soroban_sdk::contractclient!(YieldStrategy);
pub trait YieldStrategyTrait {
    fn harvest(env: Env) -> i128;
}
