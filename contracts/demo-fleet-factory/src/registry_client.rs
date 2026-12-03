use soroban_sdk::{contractclient, Address, Env, String};

/// Cross-contract client interface for `fleet-registry`.
#[allow(dead_code)]
#[contractclient(name = "FleetRegistryClient")]
pub trait FleetRegistryInterface {
    fn register_instance(
        env: Env,
        caller: Address,
        governor: Address,
        tag: String,
        instance: Address,
    );
}
