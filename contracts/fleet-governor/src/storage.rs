use soroban_sdk::{contracttype, Address, BytesN, Env, String, Vec};

/// Instance TTL threshold (~7 days at 5s/ledger).
pub const INSTANCE_LIFETIME_THRESHOLD: u32 = 100_800;
/// Instance TTL extension (~30 days at 5s/ledger).
pub const INSTANCE_BUMP_AMOUNT: u32 = 518_400;
/// Persistent TTL threshold (~30 days at 5s/ledger).
pub const PERSISTENT_LIFETIME_THRESHOLD: u32 = 518_400;
/// Persistent TTL extension (~180 days at 5s/ledger).
pub const PERSISTENT_BUMP_AMOUNT: u32 = 3_110_400;

/// Governance configuration for the `fleet-governor` contract.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GovernorConfig {
    pub registry: Address,
    pub signers: Vec<Address>,
    pub threshold: u32,
    pub min_timelock_secs: u64,
    pub guardian: Address,
}

/// Lifecycle status of an upgrade proposal.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ProposalStatus {
    Pending,
    Queued,
    Executed,
    Vetoed,
}

/// Upgrade proposal stored in persistent storage.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpgradeProposal {
    pub id: u64,
    pub tag: String,
    pub proposer: Address,
    pub new_wasm_hash: BytesN<32>,
    pub approvals: Vec<Address>,
    pub timelock_secs: u64,
    pub eta: u64,
    pub status: ProposalStatus,
    pub metadata_uri: String,
    pub created_at: u64,
}

/// Storage keys for the `fleet-governor` contract.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Config,
    Paused,
    NextProposalId,
    TagHash(String),
    Proposal(u64),
}

/// Extends the contract instance TTL.
pub fn extend_instance_ttl(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);
}

/// Extends the TTL of a persistent storage entry.
pub fn extend_persistent_ttl(env: &Env, key: &DataKey) {
    env.storage().persistent().extend_ttl(
        key,
        PERSISTENT_LIFETIME_THRESHOLD,
        PERSISTENT_BUMP_AMOUNT,
    );
}
