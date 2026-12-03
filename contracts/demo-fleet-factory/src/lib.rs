#![no_std]

mod events;
mod registry_client;

use registry_client::FleetRegistryClient;
use soroban_sdk::{
    contract, contractimpl, contracttype, panic_with_error, Address, BytesN, ContractExecutable,
    ContractExecutableRef, Env, Error, String,
};

const INSTANCE_LIFETIME_THRESHOLD: u32 = 100_800;
const INSTANCE_BUMP_AMOUNT: u32 = 518_400;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
enum DataKey {
    Governor,
    Registry,
    Tag,
}

#[contract]
pub struct DemoFleetFactory;

#[contractimpl]
impl DemoFleetFactory {
    /// Initializes the factory with its governing contract, registry, and fleet tag.
    pub fn __constructor(env: Env, governor: Address, registry: Address, tag: String) {
        env.storage().instance().set(&DataKey::Governor, &governor);
        env.storage().instance().set(&DataKey::Registry, &registry);
        env.storage().instance().set(&DataKey::Tag, &tag);
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);
    }

    /// Deploys a new `demo-vault` instance bound to `(governor, tag)` via CAP-85 ExternalRef.
    pub fn deploy_instance(
        env: Env,
        caller: Address,
        salt: BytesN<32>,
        instance_owner: Address,
    ) -> Address {
        caller.require_auth();

        let governor: Address = env
            .storage()
            .instance()
            .get(&DataKey::Governor)
            .unwrap_or_else(|| panic_with_error!(&env, Error::from_contract_error(1)));
        let registry: Address = env
            .storage()
            .instance()
            .get(&DataKey::Registry)
            .unwrap_or_else(|| panic_with_error!(&env, Error::from_contract_error(2)));
        let tag: String = env
            .storage()
            .instance()
            .get(&DataKey::Tag)
            .unwrap_or_else(|| panic_with_error!(&env, Error::from_contract_error(3)));

        let deployed = env
            .deployer()
            .with_current_contract(salt)
            .deploy_contract(
                ContractExecutable::ExternalRef(ContractExecutableRef {
                    owner: governor.clone(),
                    tag: tag.clone(),
                }),
                (instance_owner,),
            );

        FleetRegistryClient::new(&env, &registry).register_instance(
            &env.current_contract_address(),
            &governor,
            &tag,
            &deployed,
        );

        events::emit_demo_deployed(&env, &tag, &deployed);
        deployed
    }
}
