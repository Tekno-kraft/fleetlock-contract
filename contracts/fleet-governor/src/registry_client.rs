use soroban_sdk::{contractclient, Address, BytesN, Env, String};

/// Cross-contract client interface for `fleet-registry`.
#[allow(dead_code)]
#[contractclient(name = "FleetRegistryClient")]
pub trait FleetRegistryInterface {
    fn register_fleet(
        env: Env,
        governor: Address,
        tag: String,
        current_wasm_hash: BytesN<32>,
        factory: Option<Address>,
        label: String,
    );

    fn sync_wasm_hash(env: Env, governor: Address, tag: String, new_wasm_hash: BytesN<32>);

    fn update_factory(env: Env, governor: Address, tag: String, factory: Option<Address>);
}
