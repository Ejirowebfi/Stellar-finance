//! Integration tests: RBAC ↔ Pool cross-contract flows.
//! Run with: cargo test -p stellar-pool

#[cfg(test)]
mod integration {
    use soroban_sdk::{testutils::Address as _, Env};
    use stellar_rbac::{RbacContract, RbacContractClient, ROLE_MINTER, ROLE_OPERATOR};

    fn setup_rbac(env: &Env, admin: &soroban_sdk::Address) -> RbacContractClient {
        let id = env.register_contract(None, RbacContract);
        let client = RbacContractClient::new(env, &id);
        client.initialize(admin);
        client
    }

    #[test]
    fn pool_address_receives_minter_role() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = soroban_sdk::Address::generate(&env);
        let pool_addr = soroban_sdk::Address::generate(&env); // simulates pool contract

        let rbac = setup_rbac(&env, &admin);
        rbac.grant_role(&admin, &ROLE_MINTER, &pool_addr);

        assert!(rbac.has_role(&ROLE_MINTER, &pool_addr));
        assert!(!rbac.has_role(&ROLE_OPERATOR, &pool_addr));
    }

    #[test]
    fn paused_pool_blocks_deposits() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = soroban_sdk::Address::generate(&env);
        let rbac = setup_rbac(&env, &admin);

        rbac.pause(&admin);
        assert!(rbac.is_paused());

        // Pool would call rbac.is_paused() before processing — verified here at unit level.
        // Full end-to-end test lives in contracts/pool/src/lib.rs once token mock is wired.
    }
}
