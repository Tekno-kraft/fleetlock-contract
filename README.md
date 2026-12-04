# FleetLock Contracts

[![CI](https://github.com/Tekno-kraft/fleetlock-contract/actions/workflows/ci.yml/badge.svg)](https://github.com/Tekno-kraft/fleetlock-contract/actions/workflows/ci.yml)
[![Docs](https://img.shields.io/badge/Docs-GitHub%20Pages-7C3AED.svg)](https://tekno-kraft.github.io/fleetlock-contract/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Stellar Soroban](https://img.shields.io/badge/Stellar-Soroban%20SDK%20v28-7C3AED.svg)](https://developers.stellar.org/docs/smart-contracts)

**Documentation:** [https://tekno-kraft.github.io/fleetlock-contract/](https://tekno-kraft.github.io/fleetlock-contract/)

**FleetLock** is a Stellar Soroban smart contract suite for **atomic, governance-controlled fleet upgrades** using **CAP-85 Executable References** (`ContractExecutable::ExternalRef`). Instead of upgrading deployed contract instances one by one, a factory deploys instances bound to a `(governor, tag)` reference, and a multisig + timelock + guardian-veto `FleetGovernor` updates the tag's WASM hash atomically for the entire fleet.

Companion frontend & indexer: [Tekno-kraft/fleetlock-app](https://github.com/Tekno-kraft/fleetlock-app)

---

## Deployed Testnet Contracts

| Contract | Contract ID | Explorer |
| :--- | :--- | :--- |
| `fleet-registry` | `CCWPVHN727J5HC4LHMMO4PZ64XXXNLSAJNXFKDWASP6YCUJ3UWKSXNPH` | [Stellar Expert](https://stellar.expert/explorer/testnet/contract/CCWPVHN727J5HC4LHMMO4PZ64XXXNLSAJNXFKDWASP6YCUJ3UWKSXNPH) |
| `fleet-governor` | `CBDZAVNMJQR4I7BWZ42Y5XUY4PTKDYULU2ALN6UMBJSRJKCZR5XA75NW` | [Stellar Expert](https://stellar.expert/explorer/testnet/contract/CBDZAVNMJQR4I7BWZ42Y5XUY4PTKDYULU2ALN6UMBJSRJKCZR5XA75NW) |
| `demo-fleet-factory` | `CD3ROKIDCZMP2QLWKTLGUKTTRF2OOVF75OJDDLEFFWMYSI5BW2AUWNEB` | [Stellar Expert](https://stellar.expert/explorer/testnet/contract/CD3ROKIDCZMP2QLWKTLGUKTTRF2OOVF75OJDDLEFFWMYSI5BW2AUWNEB) |

- **Demo Vault v1 WASM Hash:** `81970cbcac2b16cb089d802839440b95d84b6b6216a4cd9f8fd65831d0e65f1d`
- **Demo Vault v2 WASM Hash:** `1992160e5319841cb68d1ca30aa81aad7100bdc639d07521e039a795f8cb5481`
- **Demo Vault Instances (Testnet):**
  - `CC45M2FQHSDB4CFWGAP3ERTZ5XPZV7TZHRR6MXNQCGCHXAEW6XK3F4G7`
  - `CC7KDCHQDARLYWYTSSZC6MOT36KHOWTI3Y7MVFVIMFF7CO2DWK63UH3X`

---

## Architecture Overview

```text
  Signers (M-of-N) ──► FleetGovernor ──(CAP-85 executable_refs)──► Ledger WASM Tag ("vault")
       │                    │                                               ▲
   Guardian            sync_wasm_hash                               ExternalRef(governor, tag)
  (veto/pause)              ▼                                               │
                       FleetRegistry ◄── register_instance ── DemoFleetFactory ──► DemoVault instances
```

1. **`fleet-registry`** (`contracts/fleet-registry`): On-chain directory mapping `(governor, tag)` to fleet metadata, current WASM hash, authorized factory, and deployed instance addresses.
2. **`fleet-governor`** (`contracts/fleet-governor`): M-of-N multisig governance with configurable minimum timelock, guardian `veto_upgrade` and `set_paused` circuit breakers, and CAP-85 `env.executable_refs().set(&tag, &wasm_hash)` execution.
3. **`demo-fleet-factory`** (`contracts/demo-fleet-factory`): Deploys `demo-vault` instances using `ContractExecutable::ExternalRef(ContractExecutableRef { owner: governor, tag })` and registers each instance in `fleet-registry`.
4. **`demo-vault`** (`contracts/demo-vault`): Minimal stateful target contract (`v1` by default, `v2` behind `--features v2`) demonstrating atomic fleet-wide upgrades while preserving instance storage.

---

## Quick Start

### Prerequisites

- **Rust:** `1.98.1` with `wasm32v1-none` target (see [rust-toolchain.toml](rust-toolchain.toml))
- **Stellar CLI:** `>= 28.0.0` (`30.0.1` in CI)

### Build & Test Locally

> **Important:** `fleet-governor` and `demo-fleet-factory` tests embed `demo_vault_v1.wasm` and `demo_vault_v2.wasm`. Build `demo-vault` v1 & v2 first before running `cargo test --workspace`.

```bash
# 1. Build demo-vault v1 and v2 WASM artifacts
stellar contract build --manifest-path contracts/demo-vault/Cargo.toml
cp target/wasm32v1-none/release/demo_vault.wasm target/wasm32v1-none/release/demo_vault_v1.wasm

stellar contract build --manifest-path contracts/demo-vault/Cargo.toml --features v2
cp target/wasm32v1-none/release/demo_vault.wasm target/wasm32v1-none/release/demo_vault_v2.wasm

# 2. Build all remaining contracts
stellar contract build --manifest-path contracts/fleet-registry/Cargo.toml
stellar contract build --manifest-path contracts/fleet-governor/Cargo.toml
stellar contract build --manifest-path contracts/demo-fleet-factory/Cargo.toml

# 3. Verify formatting, Clippy, and tests
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
```

### Deploy to Testnet

```bash
STELLAR_ACCOUNT=alice STELLAR_NETWORK=testnet bash scripts/deploy-testnet.sh
```

---

## Maintainer

| Maintainer | GitHub | Telegram |
| :--- | :--- | :--- |
| Cerome360 | [@Cerome360](https://github.com/Cerome360) | [@cerome360](https://t.me/cerome360) |

---

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) for the fork/PR workflow, local build requirements, and conventional commit guidelines, and [SECURITY.md](SECURITY.md) for responsible vulnerability disclosure.

## Contributors

<a href="https://github.com/Tekno-kraft/fleetlock-contract/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=Tekno-kraft/fleetlock-contract" alt="Contributors" />
</a>
