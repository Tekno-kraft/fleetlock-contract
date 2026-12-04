# Changelog

All notable changes to `Tekno-kraft/fleetlock-contract` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-04

### Added
- **`fleet-registry`** (`contracts/fleet-registry`): On-chain fleet directory storing `FleetRecord`, `FleetId`, and registered instance addresses, including `register_fleet`, `sync_wasm_hash`, `update_factory`, `register_instance`, and read-only getters.
- **`fleet-governor`** (`contracts/fleet-governor`): M-of-N multisig governance contract with configurable `min_timelock_secs`, guardian `veto_upgrade` and `set_paused` circuit breakers, `update_fleet_factory`, stale same-hash execution guard, and CAP-85 `env.executable_refs().set(...)` atomic upgrades.
- **`demo-vault`** (`contracts/demo-vault`): Minimal stateful target contract (`v1` by default, `v2` via `--features v2`) for demonstrating state-preserving fleet upgrades.
- **`demo-fleet-factory`** (`contracts/demo-fleet-factory`): Factory deploying `demo-vault` instances bound to `(governor, tag)` via `ContractExecutable::ExternalRef` and registering them in `fleet-registry`.
- **Testing & CI:** Unit test suites for all contracts, end-to-end CAP-85 atomic fleet upgrade integration test, and GitHub Actions workflow (`build-and-test`) running `cargo fmt --check`, `stellar contract build`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace`.
- **Testnet Deployment:**
  - `fleet-registry`: `CCWPVHN727J5HC4LHMMO4PZ64XXXNLSAJNXFKDWASP6YCUJ3UWKSXNPH`
  - `fleet-governor`: `CBDZAVNMJQR4I7BWZ42Y5XUY4PTKDYULU2ALN6UMBJSRJKCZR5XA75NW`
  - `demo-fleet-factory`: `CD3ROKIDCZMP2QLWKTLGUKTTRF2OOVF75OJDDLEFFWMYSI5BW2AUWNEB`
  - `demo-vault` v1 hash: `81970cbcac2b16cb089d802839440b95d84b6b6216a4cd9f8fd65831d0e65f1d`
  - `demo-vault` v2 hash: `1992160e5319841cb68d1ca30aa81aad7100bdc639d07521e039a795f8cb5481`
