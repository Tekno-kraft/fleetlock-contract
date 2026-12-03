#![no_std]

mod errors;
mod events;
mod registry_client;
mod storage;

pub use errors::GovernorError;
pub use storage::{GovernorConfig, ProposalStatus, UpgradeProposal};

use registry_client::FleetRegistryClient;
use soroban_sdk::{
    contract, contractimpl, panic_with_error, Address, BytesN, Env, String, Vec,
};
use storage::{extend_instance_ttl, extend_persistent_ttl, DataKey};

#[contract]
pub struct FleetGovernor;

#[contractimpl]
impl FleetGovernor {
    /// Initializes the governor with multisig signers, threshold, timelock, and guardian.
    pub fn __constructor(
        env: Env,
        registry: Address,
        signers: Vec<Address>,
        threshold: u32,
        min_timelock_secs: u64,
        guardian: Address,
    ) {
        let len = signers.len();
        if len == 0 || threshold == 0 || threshold > len {
            panic_with_error!(&env, GovernorError::InvalidConfig);
        }

        // Reject duplicate signers.
        for i in 0..len {
            let a = signers.get(i).unwrap_or_else(|| {
                panic_with_error!(&env, GovernorError::InvalidConfig);
            });
            for j in (i + 1)..len {
                let b = signers.get(j).unwrap_or_else(|| {
                    panic_with_error!(&env, GovernorError::InvalidConfig);
                });
                if a == b {
                    panic_with_error!(&env, GovernorError::InvalidConfig);
                }
            }
        }

        let config = GovernorConfig {
            registry,
            signers,
            threshold,
            min_timelock_secs,
            guardian,
        };
        env.storage().instance().set(&DataKey::Config, &config);
        env.storage().instance().set(&DataKey::Paused, &false);
        env.storage()
            .instance()
            .set(&DataKey::NextProposalId, &1u64);
        extend_instance_ttl(&env);
    }

    /// Registers a new CAP-85 executable reference tag and records the fleet in the registry.
    pub fn register_tag(
        env: Env,
        signer: Address,
        tag: String,
        initial_wasm_hash: BytesN<32>,
        factory: Option<Address>,
        label: String,
    ) -> Result<(), GovernorError> {
        signer.require_auth();

        let config = Self::load_config(&env);
        Self::require_signer(&config, &signer)?;

        let tag_key = DataKey::TagHash(tag.clone());
        if env.storage().persistent().has(&tag_key) {
            return Err(GovernorError::TagAlreadyExists);
        }

        env.executable_refs().set(&tag, &initial_wasm_hash);
        env.storage().persistent().set(&tag_key, &initial_wasm_hash);
        extend_persistent_ttl(&env, &tag_key);

        FleetRegistryClient::new(&env, &config.registry).register_fleet(
            &env.current_contract_address(),
            &tag,
            &initial_wasm_hash,
            &factory,
            &label,
        );

        events::emit_tag_registered(&env, &tag, &initial_wasm_hash);
        Ok(())
    }
}

impl FleetGovernor {
    fn load_config(env: &Env) -> GovernorConfig {
        env.storage()
            .instance()
            .get(&DataKey::Config)
            .unwrap_or_else(|| panic_with_error!(env, GovernorError::InvalidConfig))
    }

    fn require_signer(config: &GovernorConfig, signer: &Address) -> Result<(), GovernorError> {
        if !config.signers.contains(signer) {
            return Err(GovernorError::NotSigner);
        }
        Ok(())
    }

    fn require_not_paused(env: &Env) -> Result<(), GovernorError> {
        let paused: bool = env
            .storage()
            .instance()
            .get(&DataKey::Paused)
            .unwrap_or(false);
        if paused {
            return Err(GovernorError::ContractPaused);
        }
        Ok(())
    }
}
