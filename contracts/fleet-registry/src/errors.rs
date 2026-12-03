use soroban_sdk::contracterror;

/// Errors returned by the `fleet-registry` contract.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum RegistryError {
    AlreadyRegistered = 1,
    FleetNotFound = 2,
    Unauthorized = 3,
    InstanceAlreadyRegistered = 4,
}
