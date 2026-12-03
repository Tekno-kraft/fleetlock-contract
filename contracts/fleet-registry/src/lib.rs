#![no_std]

mod errors;
mod events;
mod storage;

#[cfg(test)]
mod test;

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

        let next_count = count.saturating_add(1);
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

    /// Updates the authorized factory address for an existing fleet.
    pub fn update_factory(
        env: Env,
        governor: Address,
        tag: String,
        factory: Option<Address>,
    ) -> Result<(), RegistryError> {
        governor.require_auth();

        let fleet_key = DataKey::Fleet(governor.clone(), tag.clone());
        let mut record: FleetRecord = env
            .storage()
            .persistent()
            .get(&fleet_key)
            .ok_or(RegistryError::FleetNotFound)?;

        record.factory = factory.clone();
        env.storage().persistent().set(&fleet_key, &record);
        extend_persistent_ttl(&env, &fleet_key);

        events::emit_factory_updated(&env, &governor, &tag, &factory);
        Ok(())
    }

    /// Registers a deployed contract instance under an existing fleet.
    pub fn register_instance(
        env: Env,
        caller: Address,
        governor: Address,
        tag: String,
        instance: Address,
    ) -> Result<(), RegistryError> {
        caller.require_auth();

        let fleet_key = DataKey::Fleet(governor.clone(), tag.clone());
        let mut record: FleetRecord = env
            .storage()
            .persistent()
            .get(&fleet_key)
            .ok_or(RegistryError::FleetNotFound)?;

        if caller != governor && Some(caller.clone()) != record.factory {
            return Err(RegistryError::Unauthorized);
        }

        let exists_key = DataKey::InstanceExists(governor.clone(), tag.clone(), instance.clone());
        if env.storage().persistent().has(&exists_key) {
            return Err(RegistryError::InstanceAlreadyRegistered);
        }

        let idx = record.instance_count;
        let inst_key = DataKey::Instance(governor.clone(), tag.clone(), idx);
        env.storage().persistent().set(&inst_key, &instance);
        extend_persistent_ttl(&env, &inst_key);

        env.storage().persistent().set(&exists_key, &true);
        extend_persistent_ttl(&env, &exists_key);

        record.instance_count = idx.saturating_add(1);
        env.storage().persistent().set(&fleet_key, &record);
        extend_persistent_ttl(&env, &fleet_key);

        events::emit_instance_registered(&env, &governor, &tag, &instance);
        Ok(())
    }

    /// Returns the fleet record for `(governor, tag)` if registered.
    pub fn get_fleet(env: Env, governor: Address, tag: String) -> Option<FleetRecord> {
        env.storage()
            .persistent()
            .get(&DataKey::Fleet(governor, tag))
    }

    /// Returns the total number of registered fleets.
    pub fn get_fleet_count(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::FleetCount)
            .unwrap_or(0)
    }

    /// Returns the fleet identifier at `index` if it exists.
    pub fn get_fleet_at(env: Env, index: u32) -> Option<FleetId> {
        env.storage().persistent().get(&DataKey::FleetKey(index))
    }

    /// Returns the registered instance address at `index` for `(governor, tag)`.
    pub fn get_instance(env: Env, governor: Address, tag: String, index: u32) -> Option<Address> {
        env.storage()
            .persistent()
            .get(&DataKey::Instance(governor, tag, index))
    }
}
