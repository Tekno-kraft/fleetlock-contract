#![no_std]

#[cfg(test)]
mod test;

use soroban_sdk::{contract, contractimpl, contracttype, panic_with_error, Address, Env};

const INSTANCE_LIFETIME_THRESHOLD: u32 = 100_800;
const INSTANCE_BUMP_AMOUNT: u32 = 518_400;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
enum DataKey {
    Owner,
    Counter,
}

#[contract]
pub struct DemoVault;

#[contractimpl]
impl DemoVault {
    /// Initializes the vault with an owner address and zeroed counter.
    pub fn __constructor(env: Env, owner: Address) {
        env.storage().instance().set(&DataKey::Owner, &owner);
        env.storage().instance().set(&DataKey::Counter, &0u64);
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);
    }

    /// Returns the contract version (`1` by default, `2` when built with `--features v2`).
    pub fn version(_env: Env) -> u32 {
        #[cfg(feature = "v2")]
        {
            2
        }
        #[cfg(not(feature = "v2"))]
        {
            1
        }
    }

    /// Increments and returns the vault counter.
    pub fn ping(env: Env, caller: Address) -> u64 {
        caller.require_auth();

        let counter: u64 = env
            .storage()
            .instance()
            .get(&DataKey::Counter)
            .unwrap_or(0);
        let next = counter
            .checked_add(1)
            .unwrap_or_else(|| panic_with_error!(&env, soroban_sdk::Error::from_contract_error(1)));

        env.storage().instance().set(&DataKey::Counter, &next);
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);
        next
    }

    /// Returns `(owner, counter, version)`.
    pub fn get_state(env: Env) -> (Address, u64, u32) {
        let owner: Address = env
            .storage()
            .instance()
            .get(&DataKey::Owner)
            .unwrap_or_else(|| panic_with_error!(&env, soroban_sdk::Error::from_contract_error(2)));
        let counter: u64 = env
            .storage()
            .instance()
            .get(&DataKey::Counter)
            .unwrap_or(0);
        let ver = Self::version(env);
        (owner, counter, ver)
    }
}
