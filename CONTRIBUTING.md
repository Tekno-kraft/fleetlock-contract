# Contributing to FleetLock Contracts

Thank you for your interest in contributing to **FleetLock** (`Tekno-kraft/fleetlock-contract`).

## Prerequisites

- **Rust:** `1.98.1` (pinned in [rust-toolchain.toml](rust-toolchain.toml)) with target `wasm32v1-none` and components `rustfmt` and `clippy`.
- **Stellar CLI:** `stellar-cli >= 28.0.0` (CI uses `30.0.1`).

```bash
rustup show
stellar --version
```

## Development Workflow

1. **Fork** `Tekno-kraft/fleetlock-contract` and create a feature branch from `main`:
   ```bash
   git checkout -b feat/your-feature
   ```
2. **Build the demo-vault WASM artifacts first** (required by `fleet-governor` and `demo-fleet-factory` tests):
   ```bash
   stellar contract build --manifest-path contracts/demo-vault/Cargo.toml
   cp target/wasm32v1-none/release/demo_vault.wasm target/wasm32v1-none/release/demo_vault_v1.wasm

   stellar contract build --manifest-path contracts/demo-vault/Cargo.toml --features v2
   cp target/wasm32v1-none/release/demo_vault.wasm target/wasm32v1-none/release/demo_vault_v2.wasm
   ```
3. **Build all contracts** with `stellar contract build`:
   ```bash
   stellar contract build --manifest-path contracts/fleet-registry/Cargo.toml
   stellar contract build --manifest-path contracts/fleet-governor/Cargo.toml
   stellar contract build --manifest-path contracts/demo-fleet-factory/Cargo.toml
   ```
4. **Run formatting, Clippy, and tests** (must match the `build-and-test` CI job):
   ```bash
   cargo fmt --all -- --check
   cargo clippy --all-targets -- -D warnings
   cargo test --workspace
   ```
5. **Commit** using [Conventional Commits](https://www.conventionalcommits.org/) (`type(scope): description`, e.g. `feat(governor): ...`, `test(registry): ...`, `fix(scripts): ...`).
6. **Open a Pull Request** against `main` and ensure the `build-and-test` check passes.
