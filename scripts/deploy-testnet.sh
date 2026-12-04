#!/usr/bin/env bash
set -euo pipefail

NETWORK="${STELLAR_NETWORK:-testnet}"
SOURCE_ACCOUNT="${STELLAR_ACCOUNT:-alice}"
ADMIN_ADDR="${ADMIN_ADDR:-$(stellar keys address "$SOURCE_ACCOUNT")}"
GUARDIAN_ADDR="${GUARDIAN_ADDR:-$ADMIN_ADDR}"
SIGNERS_JSON="${SIGNERS_JSON:-[\"$ADMIN_ADDR\"]}"
THRESHOLD="${THRESHOLD:-1}"
MIN_TIMELOCK_SECS="${MIN_TIMELOCK_SECS:-300}"
FLEET_TAG="${FLEET_TAG:-vault}"

echo "==> Building contracts with stellar contract build..."
stellar contract build --manifest-path contracts/fleet-registry/Cargo.toml
stellar contract build --manifest-path contracts/fleet-governor/Cargo.toml
stellar contract build --manifest-path contracts/demo-fleet-factory/Cargo.toml
stellar contract build --manifest-path contracts/demo-vault/Cargo.toml
cp target/wasm32v1-none/release/demo_vault.wasm target/wasm32v1-none/release/demo_vault_v1.wasm
stellar contract build --manifest-path contracts/demo-vault/Cargo.toml --features v2
cp target/wasm32v1-none/release/demo_vault.wasm target/wasm32v1-none/release/demo_vault_v2.wasm

echo "==> Uploading demo-vault v1 and v2 WASMs..."
VAULT_V1_HASH=$(stellar contract upload \
  --wasm target/wasm32v1-none/release/demo_vault_v1.wasm \
  --source "$SOURCE_ACCOUNT" \
  --network "$NETWORK")
echo "VAULT_V1_HASH=$VAULT_V1_HASH"

VAULT_V2_HASH=$(stellar contract upload \
  --wasm target/wasm32v1-none/release/demo_vault_v2.wasm \
  --source "$SOURCE_ACCOUNT" \
  --network "$NETWORK")
echo "VAULT_V2_HASH=$VAULT_V2_HASH"

echo "==> Deploying fleet-registry..."
REGISTRY_ID=$(stellar contract deploy \
  --wasm target/wasm32v1-none/release/fleet_registry.wasm \
  --source "$SOURCE_ACCOUNT" \
  --network "$NETWORK" \
  -- \
  --admin "$ADMIN_ADDR")
echo "REGISTRY_ID=$REGISTRY_ID"

echo "==> Deploying fleet-governor..."
GOVERNOR_ID=$(stellar contract deploy \
  --wasm target/wasm32v1-none/release/fleet_governor.wasm \
  --source "$SOURCE_ACCOUNT" \
  --network "$NETWORK" \
  -- \
  --registry "$REGISTRY_ID" \
  --signers "$SIGNERS_JSON" \
  --threshold "$THRESHOLD" \
  --min_timelock_secs "$MIN_TIMELOCK_SECS" \
  --guardian "$GUARDIAN_ADDR")
echo "GOVERNOR_ID=$GOVERNOR_ID"

echo "==> Deploying demo-fleet-factory..."
FACTORY_ID=$(stellar contract deploy \
  --wasm target/wasm32v1-none/release/demo_fleet_factory.wasm \
  --source "$SOURCE_ACCOUNT" \
  --network "$NETWORK" \
  -- \
  --governor "$GOVERNOR_ID" \
  --registry "$REGISTRY_ID" \
  --tag "$FLEET_TAG")
echo "FACTORY_ID=$FACTORY_ID"

echo "==> Registering fleet tag '$FLEET_TAG' on governor..."
stellar contract invoke \
  --id "$GOVERNOR_ID" \
  --source "$SOURCE_ACCOUNT" \
  --network "$NETWORK" \
  -- \
  register_tag \
  --signer "$ADMIN_ADDR" \
  --tag "$FLEET_TAG" \
  --initial_wasm_hash "$VAULT_V1_HASH" \
  --factory "\"$FACTORY_ID\"" \
  --label "Demo Vault Fleet"

echo ""
echo "Deployment complete on $NETWORK:"
echo "  REGISTRY_ID   = $REGISTRY_ID"
echo "  GOVERNOR_ID   = $GOVERNOR_ID"
echo "  FACTORY_ID    = $FACTORY_ID"
echo "  VAULT_V1_HASH = $VAULT_V1_HASH"
echo "  VAULT_V2_HASH = $VAULT_V2_HASH"
