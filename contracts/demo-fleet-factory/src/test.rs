#![cfg(test)]

use super::*;
use demo_vault::DemoVaultClient;
use fleet_governor::{FleetGovernor, FleetGovernorClient};
use fleet_registry::{FleetRegistry, FleetRegistryClient};
use soroban_sdk::{
    testutils::{Address as _, Ledger as _},
    vec, Address, BytesN, Env, String,
};

const VAULT_V1_WASM: &[u8] =
    include_bytes!("../../../target/wasm32v1-none/release/demo_vault_v1.wasm");
const VAULT_V2_WASM: &[u8] =
    include_bytes!("../../../target/wasm32v1-none/release/demo_vault_v2.wasm");

#[test]
fn test_end_to_end_cap85_atomic_fleet_upgrade() {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(10_000);

    let v1_hash = env.deployer().upload_contract_wasm(VAULT_V1_WASM);
    let v2_hash = env.deployer().upload_contract_wasm(VAULT_V2_WASM);

    let admin = Address::generate(&env);
    let signer1 = Address::generate(&env);
    let signer2 = Address::generate(&env);
    let guardian = Address::generate(&env);
    let deployer = Address::generate(&env);
    let owner1 = Address::generate(&env);
    let owner2 = Address::generate(&env);

    let registry_id = env.register(FleetRegistry, (&admin,));
    let registry = FleetRegistryClient::new(&env, &registry_id);

    let signers = vec![&env, signer1.clone(), signer2.clone()];
    let governor_id = env.register(
        FleetGovernor,
        (&registry_id, &signers, &2u32, &300u64, &guardian),
    );
    let governor = FleetGovernorClient::new(&env, &governor_id);

    let tag = String::from_str(&env, "vault");
    let label = String::from_str(&env, "Demo Vault Fleet");
    let factory_id = env.register(DemoFleetFactory, (&governor_id, &registry_id, &tag));
    let factory = DemoFleetFactoryClient::new(&env, &factory_id);

    // Register CAP-85 executable ref tag and fleet in registry
    governor.register_tag(&signer1, &tag, &v1_hash, &Some(factory_id.clone()), &label);

    let fleet = registry.get_fleet(&governor_id, &tag).unwrap();
    assert_eq!(fleet.current_wasm_hash, v1_hash);
    assert_eq!(fleet.instance_count, 0);

    // Deploy two ExternalRef demo-vault instances via factory
    let inst1 = factory.deploy_instance(&deployer, &BytesN::from_array(&env, &[1u8; 32]), &owner1);
    let inst2 = factory.deploy_instance(&deployer, &BytesN::from_array(&env, &[2u8; 32]), &owner2);

    let fleet = registry.get_fleet(&governor_id, &tag).unwrap();
    assert_eq!(fleet.instance_count, 2);
    assert_eq!(
        registry.get_instance(&governor_id, &tag, &0),
        Some(inst1.clone())
    );
    assert_eq!(
        registry.get_instance(&governor_id, &tag, &1),
        Some(inst2.clone())
    );

    let vault1 = DemoVaultClient::new(&env, &inst1);
    let vault2 = DemoVaultClient::new(&env, &inst2);

    assert_eq!(vault1.version(), 1);
    assert_eq!(vault2.version(), 1);
    assert_eq!(vault1.ping(&owner1), 1);
    assert_eq!(vault2.ping(&owner2), 1);
    assert_eq!(vault2.ping(&owner2), 2);

    // Propose, approve, wait timelock, and execute upgrade to v2
    let uri = String::from_str(&env, "ipfs://QmDemoVaultV2");
    let prop_id = governor.propose_upgrade(&signer1, &tag, &v2_hash, &300, &uri);
    governor.approve_upgrade(&signer2, &prop_id);

    env.ledger().set_timestamp(10_300);
    governor.execute_upgrade(&deployer, &prop_id);

    // Both instances atomically resolve to v2 while preserving state
    assert_eq!(vault1.version(), 2);
    assert_eq!(vault2.version(), 2);
    assert_eq!(vault1.get_state(), (owner1, 1, 2));
    assert_eq!(vault2.get_state(), (owner2, 2, 2));

    let fleet_after = registry.get_fleet(&governor_id, &tag).unwrap();
    assert_eq!(fleet_after.current_wasm_hash, v2_hash);
}
