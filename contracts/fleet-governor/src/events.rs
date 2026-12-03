#![allow(deprecated)]
use soroban_sdk::{symbol_short, Address, BytesN, Env, String};

/// Emits an event when a new executable reference tag is registered.
pub fn emit_tag_registered(env: &Env, tag: &String, wasm_hash: &BytesN<32>) {
    env.events()
        .publish((symbol_short!("tag_reg"), tag.clone()), wasm_hash.clone());
}

/// Emits an event when a new upgrade proposal is created.
pub fn emit_proposal_created(env: &Env, id: u64, tag: &String, new_wasm_hash: &BytesN<32>) {
    env.events().publish(
        (symbol_short!("prop_new"), id, tag.clone()),
        new_wasm_hash.clone(),
    );
}

/// Emits an event when a signer approves an upgrade proposal.
pub fn emit_proposal_approved(env: &Env, proposal_id: u64, signer: &Address) {
    env.events()
        .publish((symbol_short!("prop_app"), proposal_id, signer.clone()), ());
}

/// Emits an event when the guardian vetoes an upgrade proposal.
pub fn emit_proposal_vetoed(env: &Env, proposal_id: u64, guardian: &Address, reason: &String) {
    env.events().publish(
        (symbol_short!("prop_veto"), proposal_id, guardian.clone()),
        reason.clone(),
    );
}

/// Emits an event when the contract pause state is updated.
pub fn emit_paused(env: &Env, guardian: &Address, paused: bool) {
    env.events()
        .publish((symbol_short!("paused"), guardian.clone()), paused);
}

/// Emits an event when a queued upgrade proposal is executed.
pub fn emit_proposal_executed(
    env: &Env,
    proposal_id: u64,
    tag: &String,
    new_wasm_hash: &BytesN<32>,
) {
    env.events().publish(
        (symbol_short!("prop_exec"), proposal_id, tag.clone()),
        new_wasm_hash.clone(),
    );
}

/// Emits an event when a fleet tag's authorized factory is updated.
pub fn emit_factory_updated(env: &Env, tag: &String, factory: &Option<Address>) {
    env.events()
        .publish((symbol_short!("tag_fac"), tag.clone()), factory.clone());
}
