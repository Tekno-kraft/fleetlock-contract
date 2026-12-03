use soroban_sdk::{contracttype, Address, BytesN, Env, String};

/// Instance TTL threshold (~7 days at 5s/ledger).
pub const INSTANCE_LIFETIME_THRESHOLD: u32 = 100_800;
/// Instance TTL extension (~30 days at 5s/ledger).
pub const INSTANCE_BUMP_AMOUNT: u32 = 518_400;
/// Persistent TTL threshold (~30 days at 5s/ledger).
pub const PERSISTENT_LIFETIME_THRESHOLD: u32 = 518_400;
/// Persistent TTL extension (~180 days at 5s/ledger).
pub const PERSISTENT_BUMP_AMOUNT: u32 = 3_110_400;

/// Unique identifier for a registered fleet.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FleetId {
    pub governor: Address,
    pub tag: String,
}

/// Metadata and current state of a registered fleet.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FleetRecord {
    pub governor: Address,
    pub tag: String,
    pub label: String,
    pub factory: Option<Address>,
    pub current_wasm_hash: BytesN<32>,
    pub instance_count: u32,
    pub created_at: u64,
}

/// Storage keys for the `fleet-registry` contract.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Admin,
    FleetCount,
    FleetKey(u32),
    Fleet(Address, String),
    Instance(Address, String, u32),
    InstanceExists(Address, String, Address),
}

/// Extends the contract instance TTL.
pub fn extend_instance_ttl(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);
}

/// Extends the TTL of a persistent storage entry if present.
pub fn extend_persistent_ttl(env: &Env, key: &DataKey) {
    env.storage().persistent().extend_ttl(
        key,
        PERSISTENT_LIFETIME_THRESHOLD,
        PERSISTENT_BUMP_AMOUNT,
    );
}
