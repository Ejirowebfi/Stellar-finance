//! Role-Based Access Control (RBAC) contract.
//!
//! Roles:
//!   - Admin   : can grant/revoke roles, pause/unpause the protocol
//!   - Operator: can update yield strategies
//!   - Minter  : can mint/burn stXLM (granted to the Pool contract)

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol};

// ── Storage keys ────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone)]
pub enum RbacKey {
    Role(Symbol, Address), // (role_name, account) → bool
    Paused,
}

// ── Errors ───────────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Copy, Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum RbacError {
    Unauthorized = 1,
    AlreadyPaused = 2,
    NotPaused = 3,
}

// ── Role constants ────────────────────────────────────────────────────────────

pub const ROLE_ADMIN: Symbol = symbol_short!("ADMIN");
pub const ROLE_OPERATOR: Symbol = symbol_short!("OPERATOR");
pub const ROLE_MINTER: Symbol = symbol_short!("MINTER");

// ── Contract ─────────────────────────────────────────────────────────────────

#[contract]
pub struct RbacContract;

#[contractimpl]
impl RbacContract {
    /// Bootstrap: caller becomes the first Admin.
    pub fn initialize(env: Env, admin: Address) {
        admin.require_auth();
        Self::_set_role(&env, &ROLE_ADMIN, &admin, true);
        env.storage().instance().set(&RbacKey::Paused, &false);
    }

    // ── Role management ───────────────────────────────────────────────────

    pub fn grant_role(env: Env, caller: Address, role: Symbol, account: Address) {
        caller.require_auth();
        Self::_require_role(&env, &ROLE_ADMIN, &caller);
        Self::_set_role(&env, &role, &account, true);
    }

    pub fn revoke_role(env: Env, caller: Address, role: Symbol, account: Address) {
        caller.require_auth();
        Self::_require_role(&env, &ROLE_ADMIN, &caller);
        Self::_set_role(&env, &role, &account, false);
    }

    pub fn has_role(env: Env, role: Symbol, account: Address) -> bool {
        Self::_has_role(&env, &role, &account)
    }

    // ── Pause / unpause ───────────────────────────────────────────────────

    pub fn pause(env: Env, caller: Address) -> Result<(), RbacError> {
        caller.require_auth();
        Self::_require_role(&env, &ROLE_ADMIN, &caller);
        if env.storage().instance().get::<_, bool>(&RbacKey::Paused).unwrap_or(false) {
            return Err(RbacError::AlreadyPaused);
        }
        env.storage().instance().set(&RbacKey::Paused, &true);
        Ok(())
    }

    pub fn unpause(env: Env, caller: Address) -> Result<(), RbacError> {
        caller.require_auth();
        Self::_require_role(&env, &ROLE_ADMIN, &caller);
        if !env.storage().instance().get::<_, bool>(&RbacKey::Paused).unwrap_or(false) {
            return Err(RbacError::NotPaused);
        }
        env.storage().instance().set(&RbacKey::Paused, &false);
        Ok(())
    }

    pub fn is_paused(env: Env) -> bool {
        env.storage().instance().get::<_, bool>(&RbacKey::Paused).unwrap_or(false)
    }

    // ── Internal helpers ──────────────────────────────────────────────────

    fn _set_role(env: &Env, role: &Symbol, account: &Address, value: bool) {
        env.storage()
            .persistent()
            .set(&RbacKey::Role(role.clone(), account.clone()), &value);
    }

    fn _has_role(env: &Env, role: &Symbol, account: &Address) -> bool {
        env.storage()
            .persistent()
            .get::<_, bool>(&RbacKey::Role(role.clone(), account.clone()))
            .unwrap_or(false)
    }

    pub fn _require_role(env: &Env, role: &Symbol, account: &Address) {
        if !Self::_has_role(env, role, account) {
            panic!("rbac: unauthorized");
        }
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    fn setup() -> (Env, Address, super::RbacContractClient<'static>) {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, RbacContract);
        let client = RbacContractClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        client.initialize(&admin);
        (env, admin, client)
    }

    #[test]
    fn admin_can_grant_and_revoke() {
        let (env, admin, client) = setup();
        let operator = Address::generate(&env);
        client.grant_role(&admin, &ROLE_OPERATOR, &operator);
        assert!(client.has_role(&ROLE_OPERATOR, &operator));
        client.revoke_role(&admin, &ROLE_OPERATOR, &operator);
        assert!(!client.has_role(&ROLE_OPERATOR, &operator));
    }

    #[test]
    fn pause_unpause_cycle() {
        let (_env, admin, client) = setup();
        assert!(!client.is_paused());
        client.pause(&admin);
        assert!(client.is_paused());
        client.unpause(&admin);
        assert!(!client.is_paused());
    }

    #[test]
    #[should_panic(expected = "rbac: unauthorized")]
    fn non_admin_cannot_grant() {
        let (env, admin, client) = setup();
        let rando = Address::generate(&env);
        client.grant_role(&rando, &ROLE_OPERATOR, &admin);
    }
}
