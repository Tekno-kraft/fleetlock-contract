use soroban_sdk::contracterror;

/// Errors returned by the `fleet-governor` contract.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum GovernorError {
    InvalidConfig = 1,
    NotSigner = 2,
    UnknownTag = 3,
    TagAlreadyExists = 4,
    TimelockTooShort = 5,
    SameWasmHash = 6,
    ProposalNotFound = 7,
    InvalidStatus = 8,
    AlreadyApproved = 9,
    TimelockNotElapsed = 10,
    ContractPaused = 11,
    NotGuardian = 12,
}
