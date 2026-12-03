#![allow(deprecated)]
use soroban_sdk::{symbol_short, Address, BytesN, Env, String, Symbol};

/// Emits an event when a new fleet is registered.
pub fn emit_fleet_registered(env: &Env, governor: &Address, tag: &String, wasm_hash: &BytesN<32>) {
    env.events().publish(
        (symbol_short!("fleet_reg"), governor.clone(), tag.clone()),
        wasm_hash.clone(),
    );
}

/// Emits an event when a fleet's WASM hash is synchronized.
pub fn emit_fleet_synced(env: &Env, governor: &Address, tag: &String, new_wasm_hash: &BytesN<32>) {
    env.events().publish(
        (
            Symbol::new(env, "fleet_sync"),
            governor.clone(),
            tag.clone(),
        ),
        new_wasm_hash.clone(),
    );
}

/// Emits an event when a new instance is registered under a fleet.
pub fn emit_instance_registered(env: &Env, governor: &Address, tag: &String, instance: &Address) {
    env.events().publish(
        (symbol_short!("inst_reg"), governor.clone(), tag.clone()),
        instance.clone(),
    );
}

/// Emits an event when a fleet's authorized factory is updated.
pub fn emit_factory_updated(
    env: &Env,
    governor: &Address,
    tag: &String,
    factory: &Option<Address>,
) {
    env.events().publish(
        (symbol_short!("fleet_fac"), governor.clone(), tag.clone()),
        factory.clone(),
    );
}
