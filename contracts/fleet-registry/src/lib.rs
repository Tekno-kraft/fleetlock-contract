#![no_std]

mod errors;
mod events;
mod storage;

pub use errors::RegistryError;
pub use storage::{FleetId, FleetRecord};

use soroban_sdk::{contract, contractimpl, Address, BytesN, Env, String};
use storage::{extend_instance_ttl, extend_persistent_ttl, DataKey};

#[contract]
pub struct FleetRegistry;

#[contractimpl]
impl FleetRegistry {
    /// Initializes the registry with an admin address and zero fleets.
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::FleetCount, &0u32);
        extend_instance_ttl(&env);
    }

    /// Registers a new fleet under `(governor, tag)`.
    pub fn register_fleet(
        env: Env,
        governor: Address,
        tag: String,
        current_wasm_hash: BytesN<32>,
        factory: Option<Address>,
        label: String,
    ) -> Result<(), RegistryError> {
        governor.require_auth();

        let fleet_key = DataKey::Fleet(governor.clone(), tag.clone());
        if env.storage().persistent().has(&fleet_key) {
            return Err(RegistryError::AlreadyRegistered);
        }

        let count: u32 = env
            .storage()
            .instance()
            .get(&DataKey::FleetCount)
            .unwrap_or(0);

        let record = FleetRecord {
            governor: governor.clone(),
            tag: tag.clone(),
            label,
            factory,
            current_wasm_hash: current_wasm_hash.clone(),
            instance_count: 0,
            created_at: env.ledger().timestamp(),
        };

        env.storage().persistent().set(&fleet_key, &record);
        extend_persistent_ttl(&env, &fleet_key);

        let index_key = DataKey::FleetKey(count);
        let fleet_id = FleetId {
            governor: governor.clone(),
            tag: tag.clone(),
        };
        env.storage().persistent().set(&index_key, &fleet_id);
        extend_persistent_ttl(&env, &index_key);

        let next_count = count.checked_add(1).unwrap_or(u32::MAX);
        env.storage()
            .instance()
            .set(&DataKey::FleetCount, &next_count);
        extend_instance_ttl(&env);

        events::emit_fleet_registered(&env, &governor, &tag, &current_wasm_hash);
        Ok(())
    }

    /// Synchronizes the recorded WASM hash for an existing fleet.
    pub fn sync_wasm_hash(
        env: Env,
        governor: Address,
        tag: String,
        new_wasm_hash: BytesN<32>,
    ) -> Result<(), RegistryError> {
        governor.require_auth();

        let fleet_key = DataKey::Fleet(governor.clone(), tag.clone());
        let mut record: FleetRecord = env
            .storage()
            .persistent()
            .get(&fleet_key)
            .ok_or(RegistryError::FleetNotFound)?;

        record.current_wasm_hash = new_wasm_hash.clone();
        env.storage().persistent().set(&fleet_key, &record);
        extend_persistent_ttl(&env, &fleet_key);

        events::emit_fleet_synced(&env, &governor, &tag, &new_wasm_hash);
        Ok(())
    }
}
