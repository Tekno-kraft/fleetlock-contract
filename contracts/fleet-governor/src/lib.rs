#![no_std]

mod errors;
mod events;
mod registry_client;
mod storage;

#[cfg(test)]
mod test;

pub use errors::GovernorError;
pub use storage::{GovernorConfig, ProposalStatus, UpgradeProposal};

use registry_client::FleetRegistryClient;
use soroban_sdk::{
    contract, contractimpl, panic_with_error, vec, Address, BytesN, Env, String, Vec,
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

    /// Updates the authorized factory address for a registered fleet tag.
    pub fn update_fleet_factory(
        env: Env,
        signer: Address,
        tag: String,
        factory: Option<Address>,
    ) -> Result<(), GovernorError> {
        signer.require_auth();

        let config = Self::load_config(&env);
        Self::require_signer(&config, &signer)?;

        if !env
            .storage()
            .persistent()
            .has(&DataKey::TagHash(tag.clone()))
        {
            return Err(GovernorError::UnknownTag);
        }

        FleetRegistryClient::new(&env, &config.registry).update_factory(
            &env.current_contract_address(),
            &tag,
            &factory,
        );

        events::emit_factory_updated(&env, &tag, &factory);
        Ok(())
    }

    /// Proposes a WASM hash upgrade for an existing fleet tag.
    pub fn propose_upgrade(
        env: Env,
        proposer: Address,
        tag: String,
        new_wasm_hash: BytesN<32>,
        timelock_secs: u64,
        metadata_uri: String,
    ) -> Result<u64, GovernorError> {
        proposer.require_auth();
        Self::require_not_paused(&env)?;

        let config = Self::load_config(&env);
        Self::require_signer(&config, &proposer)?;

        let current_hash: BytesN<32> = env
            .storage()
            .persistent()
            .get(&DataKey::TagHash(tag.clone()))
            .ok_or(GovernorError::UnknownTag)?;

        if new_wasm_hash == current_hash {
            return Err(GovernorError::SameWasmHash);
        }
        if timelock_secs < config.min_timelock_secs {
            return Err(GovernorError::TimelockTooShort);
        }

        let id: u64 = env
            .storage()
            .instance()
            .get(&DataKey::NextProposalId)
            .unwrap_or(1);

        let now = env.ledger().timestamp();
        let (status, eta) = if config.threshold == 1 {
            (ProposalStatus::Queued, now.saturating_add(timelock_secs))
        } else {
            (ProposalStatus::Pending, 0)
        };

        let proposal = UpgradeProposal {
            id,
            tag: tag.clone(),
            proposer: proposer.clone(),
            new_wasm_hash: new_wasm_hash.clone(),
            approvals: vec![&env, proposer],
            timelock_secs,
            eta,
            status,
            metadata_uri,
            created_at: now,
        };

        let prop_key = DataKey::Proposal(id);
        env.storage().persistent().set(&prop_key, &proposal);
        extend_persistent_ttl(&env, &prop_key);

        let next_id = id.saturating_add(1);
        env.storage()
            .instance()
            .set(&DataKey::NextProposalId, &next_id);
        extend_instance_ttl(&env);

        events::emit_proposal_created(&env, id, &tag, &new_wasm_hash);
        Ok(id)
    }

    /// Approves a pending upgrade proposal, queuing it once threshold is reached.
    pub fn approve_upgrade(
        env: Env,
        signer: Address,
        proposal_id: u64,
    ) -> Result<(), GovernorError> {
        signer.require_auth();

        let config = Self::load_config(&env);
        Self::require_signer(&config, &signer)?;

        let prop_key = DataKey::Proposal(proposal_id);
        let mut proposal: UpgradeProposal = env
            .storage()
            .persistent()
            .get(&prop_key)
            .ok_or(GovernorError::ProposalNotFound)?;

        if proposal.status != ProposalStatus::Pending {
            return Err(GovernorError::InvalidStatus);
        }
        if proposal.approvals.contains(&signer) {
            return Err(GovernorError::AlreadyApproved);
        }

        proposal.approvals.push_back(signer.clone());
        if proposal.approvals.len() >= config.threshold {
            let now = env.ledger().timestamp();
            proposal.status = ProposalStatus::Queued;
            proposal.eta = now.saturating_add(proposal.timelock_secs);
        }

        env.storage().persistent().set(&prop_key, &proposal);
        extend_persistent_ttl(&env, &prop_key);

        events::emit_proposal_approved(&env, proposal_id, &signer);
        Ok(())
    }

    /// Vetoes a pending or queued upgrade proposal (guardian only).
    pub fn veto_upgrade(
        env: Env,
        guardian: Address,
        proposal_id: u64,
        reason: String,
    ) -> Result<(), GovernorError> {
        guardian.require_auth();

        let config = Self::load_config(&env);
        if guardian != config.guardian {
            return Err(GovernorError::NotGuardian);
        }

        let prop_key = DataKey::Proposal(proposal_id);
        let mut proposal: UpgradeProposal = env
            .storage()
            .persistent()
            .get(&prop_key)
            .ok_or(GovernorError::ProposalNotFound)?;

        if proposal.status != ProposalStatus::Pending && proposal.status != ProposalStatus::Queued {
            return Err(GovernorError::InvalidStatus);
        }

        proposal.status = ProposalStatus::Vetoed;
        env.storage().persistent().set(&prop_key, &proposal);
        extend_persistent_ttl(&env, &prop_key);

        events::emit_proposal_vetoed(&env, proposal_id, &guardian, &reason);
        Ok(())
    }

    /// Pauses or unpauses proposal creation and execution (guardian only).
    pub fn set_paused(env: Env, guardian: Address, paused: bool) -> Result<(), GovernorError> {
        guardian.require_auth();

        let config = Self::load_config(&env);
        if guardian != config.guardian {
            return Err(GovernorError::NotGuardian);
        }

        env.storage().instance().set(&DataKey::Paused, &paused);
        extend_instance_ttl(&env);

        events::emit_paused(&env, &guardian, paused);
        Ok(())
    }

    /// Executes a queued upgrade proposal after its timelock has elapsed.
    pub fn execute_upgrade(
        env: Env,
        executor: Address,
        proposal_id: u64,
    ) -> Result<(), GovernorError> {
        executor.require_auth();
        Self::require_not_paused(&env)?;

        let config = Self::load_config(&env);
        let prop_key = DataKey::Proposal(proposal_id);
        let mut proposal: UpgradeProposal = env
            .storage()
            .persistent()
            .get(&prop_key)
            .ok_or(GovernorError::ProposalNotFound)?;

        if proposal.status != ProposalStatus::Queued {
            return Err(GovernorError::InvalidStatus);
        }
        if env.ledger().timestamp() < proposal.eta {
            return Err(GovernorError::TimelockNotElapsed);
        }

        let tag_key = DataKey::TagHash(proposal.tag.clone());
        let current_hash: BytesN<32> = env
            .storage()
            .persistent()
            .get(&tag_key)
            .ok_or(GovernorError::UnknownTag)?;
        if current_hash == proposal.new_wasm_hash {
            return Err(GovernorError::SameWasmHash);
        }

        env.executable_refs()
            .set(&proposal.tag, &proposal.new_wasm_hash);

        env.storage()
            .persistent()
            .set(&tag_key, &proposal.new_wasm_hash);
        extend_persistent_ttl(&env, &tag_key);

        proposal.status = ProposalStatus::Executed;
        env.storage().persistent().set(&prop_key, &proposal);
        extend_persistent_ttl(&env, &prop_key);

        FleetRegistryClient::new(&env, &config.registry).sync_wasm_hash(
            &env.current_contract_address(),
            &proposal.tag,
            &proposal.new_wasm_hash,
        );

        events::emit_proposal_executed(&env, proposal_id, &proposal.tag, &proposal.new_wasm_hash);
        Ok(())
    }

    /// Returns the governor configuration.
    pub fn get_config(env: Env) -> GovernorConfig {
        Self::load_config(&env)
    }

    /// Returns whether the governor is currently paused.
    pub fn is_paused(env: Env) -> bool {
        env.storage()
            .instance()
            .get(&DataKey::Paused)
            .unwrap_or(false)
    }

    /// Returns the current WASM hash recorded for `tag`.
    pub fn get_tag_hash(env: Env, tag: String) -> Option<BytesN<32>> {
        env.storage().persistent().get(&DataKey::TagHash(tag))
    }

    /// Returns an upgrade proposal by ID.
    pub fn get_proposal(env: Env, proposal_id: u64) -> Option<UpgradeProposal> {
        env.storage()
            .persistent()
            .get(&DataKey::Proposal(proposal_id))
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
