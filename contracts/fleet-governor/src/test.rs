#![cfg(test)]

use super::*;
use soroban_sdk::{
    contract, contractimpl,
    testutils::{Address as _, Ledger as _},
    vec, Address, BytesN, Env, String,
};

const MINIMAL_WASM_V1: &[u8] =
    include_bytes!("../../../target/wasm32v1-none/release/demo_vault_v1.wasm");
const MINIMAL_WASM_V2: &[u8] =
    include_bytes!("../../../target/wasm32v1-none/release/demo_vault_v2.wasm");

fn upload_v1(env: &Env) -> BytesN<32> {
    env.deployer().upload_contract_wasm(MINIMAL_WASM_V1)
}

fn upload_v2(env: &Env) -> BytesN<32> {
    env.deployer().upload_contract_wasm(MINIMAL_WASM_V2)
}

#[contract]
pub struct MockRegistry;

#[contractimpl]
impl MockRegistry {
    pub fn register_fleet(
        _env: Env,
        _governor: Address,
        _tag: String,
        _current_wasm_hash: BytesN<32>,
        _factory: Option<Address>,
        _label: String,
    ) {
    }

    pub fn sync_wasm_hash(_env: Env, _governor: Address, _tag: String, _new_wasm_hash: BytesN<32>) {
    }

    pub fn update_factory(_env: Env, _governor: Address, _tag: String, _factory: Option<Address>) {}
}

fn setup_governor(
    env: &Env,
    threshold: u32,
    min_timelock_secs: u64,
) -> (FleetGovernorClient<'_>, Address, Address, Address, Address) {
    let registry_id = env.register(MockRegistry, ());
    let signer1 = Address::generate(env);
    let signer2 = Address::generate(env);
    let guardian = Address::generate(env);
    let signers = vec![env, signer1.clone(), signer2.clone()];

    let gov_id = env.register(
        FleetGovernor,
        (
            &registry_id,
            &signers,
            &threshold,
            &min_timelock_secs,
            &guardian,
        ),
    );
    let client = FleetGovernorClient::new(env, &gov_id);
    (client, signer1, signer2, guardian, registry_id)
}

#[test]
#[should_panic]
fn test_invalid_config_duplicate_signers() {
    let env = Env::default();
    let registry_id = env.register(MockRegistry, ());
    let s1 = Address::generate(&env);
    let guardian = Address::generate(&env);
    let signers = vec![&env, s1.clone(), s1];
    env.register(
        FleetGovernor,
        (&registry_id, &signers, &1u32, &60u64, &guardian),
    );
}

#[test]
#[should_panic]
fn test_invalid_config_threshold_exceeds_signers() {
    let env = Env::default();
    let registry_id = env.register(MockRegistry, ());
    let s1 = Address::generate(&env);
    let guardian = Address::generate(&env);
    let signers = vec![&env, s1];
    env.register(
        FleetGovernor,
        (&registry_id, &signers, &2u32, &60u64, &guardian),
    );
}

#[test]
fn test_register_tag_and_validations() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, signer1, _, _, _) = setup_governor(&env, 2, 100);
    let stranger = Address::generate(&env);
    let tag = String::from_str(&env, "vault");
    let label = String::from_str(&env, "Vault Fleet");
    let hash1 = upload_v1(&env);

    assert_eq!(
        client.try_register_tag(&stranger, &tag, &hash1, &None, &label),
        Err(Ok(GovernorError::NotSigner))
    );

    client.register_tag(&signer1, &tag, &hash1, &None, &label);
    assert_eq!(client.get_tag_hash(&tag), Some(hash1.clone()));

    assert_eq!(
        client.try_register_tag(&signer1, &tag, &hash1, &None, &label),
        Err(Ok(GovernorError::TagAlreadyExists))
    );
}

#[test]
fn test_multisig_propose_approve_and_timelock_execute() {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(1_000);

    let (client, signer1, signer2, _, _) = setup_governor(&env, 2, 300);
    let executor = Address::generate(&env);
    let tag = String::from_str(&env, "vault");
    let label = String::from_str(&env, "Vault Fleet");
    let uri = String::from_str(&env, "ipfs://QmReleaseNotes");
    let hash_v1 = upload_v1(&env);
    let hash_v2 = upload_v2(&env);

    client.register_tag(&signer1, &tag, &hash_v1, &None, &label);

    // Validation checks on propose
    assert_eq!(
        client.try_propose_upgrade(&signer1, &tag, &hash_v1, &300, &uri),
        Err(Ok(GovernorError::SameWasmHash))
    );
    assert_eq!(
        client.try_propose_upgrade(&signer1, &tag, &hash_v2, &100, &uri),
        Err(Ok(GovernorError::TimelockTooShort))
    );

    let prop_id = client.propose_upgrade(&signer1, &tag, &hash_v2, &300, &uri);
    let prop = client.get_proposal(&prop_id).unwrap();
    assert_eq!(prop.status, ProposalStatus::Pending);
    assert_eq!(prop.eta, 0);

    // Duplicate approval rejected
    assert_eq!(
        client.try_approve_upgrade(&signer1, &prop_id),
        Err(Ok(GovernorError::AlreadyApproved))
    );

    // Second signer approves -> Queued with eta = 1000 + 300 = 1300
    client.approve_upgrade(&signer2, &prop_id);
    let prop = client.get_proposal(&prop_id).unwrap();
    assert_eq!(prop.status, ProposalStatus::Queued);
    assert_eq!(prop.eta, 1_300);

    // Cannot execute before eta
    env.ledger().set_timestamp(1_299);
    assert_eq!(
        client.try_execute_upgrade(&executor, &prop_id),
        Err(Ok(GovernorError::TimelockNotElapsed))
    );

    // Execute at eta
    env.ledger().set_timestamp(1_300);
    client.execute_upgrade(&executor, &prop_id);

    let prop = client.get_proposal(&prop_id).unwrap();
    assert_eq!(prop.status, ProposalStatus::Executed);
    assert_eq!(client.get_tag_hash(&tag), Some(hash_v2));
}

#[test]
fn test_veto_and_pause() {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(5_000);

    let (client, signer1, _, guardian, _) = setup_governor(&env, 1, 100);
    let tag = String::from_str(&env, "vault");
    let label = String::from_str(&env, "Vault Fleet");
    let uri = String::from_str(&env, "ipfs://QmVeto");
    let reason = String::from_str(&env, "Critical bug found");
    let hash_v1 = upload_v1(&env);
    let hash_v2 = upload_v2(&env);

    client.register_tag(&signer1, &tag, &hash_v1, &None, &label);

    // Threshold == 1 auto-queues
    let prop_id = client.propose_upgrade(&signer1, &tag, &hash_v2, &100, &uri);
    assert_eq!(
        client.get_proposal(&prop_id).unwrap().status,
        ProposalStatus::Queued
    );

    // Non-guardian cannot veto
    assert_eq!(
        client.try_veto_upgrade(&signer1, &prop_id, &reason),
        Err(Ok(GovernorError::NotGuardian))
    );

    // Guardian vetoes
    client.veto_upgrade(&guardian, &prop_id, &reason);
    assert_eq!(
        client.get_proposal(&prop_id).unwrap().status,
        ProposalStatus::Vetoed
    );

    // Vetoed proposal cannot be executed
    env.ledger().set_timestamp(5_200);
    assert_eq!(
        client.try_execute_upgrade(&signer1, &prop_id),
        Err(Ok(GovernorError::InvalidStatus))
    );

    // Pause checks
    assert_eq!(
        client.try_set_paused(&signer1, &true),
        Err(Ok(GovernorError::NotGuardian))
    );
    client.set_paused(&guardian, &true);
    assert!(client.is_paused());

    assert_eq!(
        client.try_propose_upgrade(&signer1, &tag, &hash_v2, &100, &uri),
        Err(Ok(GovernorError::ContractPaused))
    );

    client.set_paused(&guardian, &false);
    assert!(!client.is_paused());
}

#[test]
#[should_panic]
fn test_propose_upgrade_requires_auth() {
    let env = Env::default();
    let (client, signer1, _, _, _) = setup_governor(&env, 1, 100);
    let tag = String::from_str(&env, "vault");
    let uri = String::from_str(&env, "ipfs://Qm");
    let hash_v2 = BytesN::from_array(&env, &[2u8; 32]);
    client.propose_upgrade(&signer1, &tag, &hash_v2, &100, &uri);
}

#[test]
fn test_update_fleet_factory() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, signer1, _, _, _) = setup_governor(&env, 1, 100);
    let stranger = Address::generate(&env);
    let factory = Address::generate(&env);
    let tag = String::from_str(&env, "vault");
    let unknown_tag = String::from_str(&env, "unknown");
    let label = String::from_str(&env, "Vault Fleet");
    let hash_v1 = upload_v1(&env);

    assert_eq!(
        client.try_update_fleet_factory(&stranger, &tag, &Some(factory.clone())),
        Err(Ok(GovernorError::NotSigner))
    );

    assert_eq!(
        client.try_update_fleet_factory(&signer1, &unknown_tag, &Some(factory.clone())),
        Err(Ok(GovernorError::UnknownTag))
    );

    client.register_tag(&signer1, &tag, &hash_v1, &None, &label);
    client.update_fleet_factory(&signer1, &tag, &Some(factory));
}

#[test]
fn test_execute_rejects_stale_same_hash_proposal() {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(2_000);

    let (client, signer1, _, _, _) = setup_governor(&env, 1, 100);
    let executor = Address::generate(&env);
    let tag = String::from_str(&env, "vault");
    let label = String::from_str(&env, "Vault Fleet");
    let uri = String::from_str(&env, "ipfs://QmV2");
    let hash_v1 = upload_v1(&env);
    let hash_v2 = upload_v2(&env);

    client.register_tag(&signer1, &tag, &hash_v1, &None, &label);

    let prop1 = client.propose_upgrade(&signer1, &tag, &hash_v2, &100, &uri);
    let prop2 = client.propose_upgrade(&signer1, &tag, &hash_v2, &100, &uri);

    env.ledger().set_timestamp(2_100);
    client.execute_upgrade(&executor, &prop1);

    assert_eq!(
        client.try_execute_upgrade(&executor, &prop2),
        Err(Ok(GovernorError::SameWasmHash))
    );
}
