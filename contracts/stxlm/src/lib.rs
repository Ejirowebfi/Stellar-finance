//! stXLM — liquid derivative token minted 1:1 on deposit, burned on withdrawal.
//! Only the address holding the MINTER role (the Pool contract) may mint/burn.

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String};
use stellar_rbac::{RbacContract, RbacContractClient, ROLE_MINTER};

#[contracttype]
#[derive(Clone)]
pub enum TokenKey {
    Balance(Address),
    TotalSupply,
    RbacId,
    Name,
    Symbol,
    Decimals,
}

#[contracttype]
#[derive(Copy, Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum TokenError {
    Unauthorized = 1,
    InsufficientBalance = 2,
    Overflow = 3,
}

#[contract]
pub struct StXlmToken;

#[contractimpl]
impl StXlmToken {
    pub fn initialize(env: Env, rbac_id: Address) {
        env.storage().instance().set(&TokenKey::RbacId, &rbac_id);
        env.storage().instance().set(&TokenKey::TotalSupply, &0_i128);
        env.storage().instance().set(&TokenKey::Decimals, &7_u32);
        env.storage()
            .instance()
            .set(&TokenKey::Name, &String::from_str(&env, "Staked XLM"));
        env.storage()
            .instance()
            .set(&TokenKey::Symbol, &String::from_str(&env, "stXLM"));
    }

    // ── Minter-gated ─────────────────────────────────────────────────────

    pub fn mint(env: Env, caller: Address, to: Address, amount: i128) -> Result<(), TokenError> {
        caller.require_auth();
        Self::_require_minter(&env, &caller);
        let bal = Self::_balance(&env, &to);
        let supply: i128 = env
            .storage()
            .instance()
            .get(&TokenKey::TotalSupply)
            .unwrap_or(0);
        env.storage()
            .persistent()
            .set(&TokenKey::Balance(to), &(bal + amount));
        env.storage()
            .instance()
            .set(&TokenKey::TotalSupply, &(supply + amount));
        Ok(())
    }

    pub fn burn(env: Env, caller: Address, from: Address, amount: i128) -> Result<(), TokenError> {
        caller.require_auth();
        Self::_require_minter(&env, &caller);
        let bal = Self::_balance(&env, &from);
        if bal < amount {
            return Err(TokenError::InsufficientBalance);
        }
        let supply: i128 = env
            .storage()
            .instance()
            .get(&TokenKey::TotalSupply)
            .unwrap_or(0);
        env.storage()
            .persistent()
            .set(&TokenKey::Balance(from), &(bal - amount));
        env.storage()
            .instance()
            .set(&TokenKey::TotalSupply, &(supply - amount));
        Ok(())
    }

    // ── Read-only ─────────────────────────────────────────────────────────

    pub fn balance(env: Env, account: Address) -> i128 {
        Self::_balance(&env, &account)
    }

    pub fn total_supply(env: Env) -> i128 {
        env.storage()
            .instance()
            .get(&TokenKey::TotalSupply)
            .unwrap_or(0)
    }

    pub fn decimals(env: Env) -> u32 {
        env.storage().instance().get(&TokenKey::Decimals).unwrap()
    }

    pub fn name(env: Env) -> String {
        env.storage().instance().get(&TokenKey::Name).unwrap()
    }

    pub fn symbol(env: Env) -> String {
        env.storage().instance().get(&TokenKey::Symbol).unwrap()
    }

    // ── Helpers ───────────────────────────────────────────────────────────

    fn _balance(env: &Env, account: &Address) -> i128 {
        env.storage()
            .persistent()
            .get(&TokenKey::Balance(account.clone()))
            .unwrap_or(0)
    }

    fn _require_minter(env: &Env, caller: &Address) {
        let rbac_id: Address = env.storage().instance().get(&TokenKey::RbacId).unwrap();
        let rbac = RbacContractClient::new(env, &rbac_id);
        if !rbac.has_role(&ROLE_MINTER, caller) {
            panic!("stxlm: caller lacks MINTER role");
        }
    }
}
