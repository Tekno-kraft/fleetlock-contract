#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, BytesN, Env, String};

fn setup_registry(env: &Env) -> (FleetRegistryClient<'_>, Address) {
    let admin = Address::generate(env);
    let contract_id = env.register(FleetRegistry, (&admin,));
    let client = FleetRegistryClient::new(env, &contract_id);
    (client, admin)
}

#[test]
fn test_register_fleet_and_getters() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, _) = setup_registry(&env);
    let governor = Address::generate(&env);
    let factory = Address::generate(&env);
    let tag = String::from_str(&env, "vault-v1");
    let label = String::from_str(&env, "Main Vault Fleet");
    let wasm_hash = BytesN::from_array(&env, &[1u8; 32]);

    assert_eq!(client.get_fleet_count(), 0);
    assert_eq!(client.get_fleet_at(&0), None);

    client.register_fleet(&governor, &tag, &wasm_hash, &Some(factory.clone()), &label);

    assert_eq!(client.get_fleet_count(), 1);
    let fleet_id = client.get_fleet_at(&0).unwrap();
    assert_eq!(fleet_id.governor, governor);
    assert_eq!(fleet_id.tag, tag);

    let record = client.get_fleet(&governor, &tag).unwrap();
    assert_eq!(record.governor, governor);
    assert_eq!(record.tag, tag);
    assert_eq!(record.label, label);
    assert_eq!(record.factory, Some(factory));
    assert_eq!(record.current_wasm_hash, wasm_hash);
    assert_eq!(record.instance_count, 0);
}

#[test]
fn test_duplicate_fleet_rejected() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, _) = setup_registry(&env);
    let governor = Address::generate(&env);
    let tag = String::from_str(&env, "vault");
    let label = String::from_str(&env, "Vault");
    let wasm_hash = BytesN::from_array(&env, &[2u8; 32]);

    client.register_fleet(&governor, &tag, &wasm_hash, &None, &label);
    let res = client.try_register_fleet(&governor, &tag, &wasm_hash, &None, &label);
    assert_eq!(res, Err(Ok(RegistryError::AlreadyRegistered)));
}

#[test]
fn test_sync_wasm_hash() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, _) = setup_registry(&env);
    let governor = Address::generate(&env);
    let tag = String::from_str(&env, "vault");
    let label = String::from_str(&env, "Vault");
    let hash_v1 = BytesN::from_array(&env, &[1u8; 32]);
    let hash_v2 = BytesN::from_array(&env, &[2u8; 32]);

    assert_eq!(
        client.try_sync_wasm_hash(&governor, &tag, &hash_v2),
        Err(Ok(RegistryError::FleetNotFound))
    );

    client.register_fleet(&governor, &tag, &hash_v1, &None, &label);
    client.sync_wasm_hash(&governor, &tag, &hash_v2);

    let record = client.get_fleet(&governor, &tag).unwrap();
    assert_eq!(record.current_wasm_hash, hash_v2);
}

#[test]
fn test_register_instance_and_dedup() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, _) = setup_registry(&env);
    let governor = Address::generate(&env);
    let factory = Address::generate(&env);
    let stranger = Address::generate(&env);
    let inst1 = Address::generate(&env);
    let inst2 = Address::generate(&env);
    let tag = String::from_str(&env, "vault");
    let label = String::from_str(&env, "Vault");
    let wasm_hash = BytesN::from_array(&env, &[3u8; 32]);

    assert_eq!(
        client.try_register_instance(&governor, &governor, &tag, &inst1),
        Err(Ok(RegistryError::FleetNotFound))
    );

    client.register_fleet(&governor, &tag, &wasm_hash, &Some(factory.clone()), &label);

    // Unauthorized caller rejected
    assert_eq!(
        client.try_register_instance(&stranger, &governor, &tag, &inst1),
        Err(Ok(RegistryError::Unauthorized))
    );

    // Governor and factory can both register instances
    client.register_instance(&governor, &governor, &tag, &inst1);
    client.register_instance(&factory, &governor, &tag, &inst2);

    // Duplicate instance rejected
    assert_eq!(
        client.try_register_instance(&factory, &governor, &tag, &inst1),
        Err(Ok(RegistryError::InstanceAlreadyRegistered))
    );

    let record = client.get_fleet(&governor, &tag).unwrap();
    assert_eq!(record.instance_count, 2);
    assert_eq!(client.get_instance(&governor, &tag, &0), Some(inst1));
    assert_eq!(client.get_instance(&governor, &tag, &1), Some(inst2));
    assert_eq!(client.get_instance(&governor, &tag, &2), None);
}

#[test]
#[should_panic]
fn test_register_fleet_requires_auth() {
    let env = Env::default();
    let (client, _) = setup_registry(&env);
    let governor = Address::generate(&env);
    let tag = String::from_str(&env, "vault");
    let label = String::from_str(&env, "Vault");
    let wasm_hash = BytesN::from_array(&env, &[4u8; 32]);

    client.register_fleet(&governor, &tag, &wasm_hash, &None, &label);
}

#[test]
fn test_update_factory() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, _) = setup_registry(&env);
    let governor = Address::generate(&env);
    let factory = Address::generate(&env);
    let inst = Address::generate(&env);
    let tag = String::from_str(&env, "vault");
    let unknown_tag = String::from_str(&env, "unknown");
    let label = String::from_str(&env, "Vault");
    let wasm_hash = BytesN::from_array(&env, &[5u8; 32]);

    assert_eq!(
        client.try_update_factory(&governor, &unknown_tag, &Some(factory.clone())),
        Err(Ok(RegistryError::FleetNotFound))
    );

    client.register_fleet(&governor, &tag, &wasm_hash, &None, &label);

    assert_eq!(
        client.try_register_instance(&factory, &governor, &tag, &inst),
        Err(Ok(RegistryError::Unauthorized))
    );

    client.update_factory(&governor, &tag, &Some(factory.clone()));
    assert_eq!(
        client.get_fleet(&governor, &tag).unwrap().factory,
        Some(factory.clone())
    );

    client.register_instance(&factory, &governor, &tag, &inst);
    assert_eq!(client.get_instance(&governor, &tag, &0), Some(inst));
}
