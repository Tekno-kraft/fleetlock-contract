#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn test_demo_vault_ping_and_state() {
    let env = Env::default();
    env.mock_all_auths();

    let owner = Address::generate(&env);
    let caller = Address::generate(&env);
    let id = env.register(DemoVault, (&owner,));
    let client = DemoVaultClient::new(&env, &id);

    let expected_version = if cfg!(feature = "v2") { 2 } else { 1 };
    assert_eq!(client.version(), expected_version);
    assert_eq!(client.get_state(), (owner.clone(), 0, expected_version));

    assert_eq!(client.ping(&caller), 1);
    assert_eq!(client.ping(&caller), 2);
    assert_eq!(client.get_state(), (owner, 2, expected_version));
}

#[test]
#[should_panic]
fn test_demo_vault_ping_requires_auth() {
    let env = Env::default();
    let owner = Address::generate(&env);
    let caller = Address::generate(&env);
    let id = env.register(DemoVault, (&owner,));
    let client = DemoVaultClient::new(&env, &id);
    client.ping(&caller);
}
