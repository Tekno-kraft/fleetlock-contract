# Security Policy

## Disclaimer

> **Unaudited Software:** The smart contracts in this repository are **unaudited** and provided for Stellar Testnet demonstration and development purposes. Do **not** deploy these contracts to Stellar Mainnet with real value without a thorough independent security audit.

## Scope

This policy covers all Soroban smart contracts in `contracts/`:

- `fleet-registry` (`contracts/fleet-registry`)
- `fleet-governor` (`contracts/fleet-governor`)
- `demo-fleet-factory` (`contracts/demo-fleet-factory`)
- `demo-vault` (`contracts/demo-vault`)

## Reporting a Vulnerability

If you discover a security vulnerability, **do not** open a public GitHub issue. Instead, report it privately via:

- **GitHub Security Advisories:** [Report a vulnerability](https://github.com/Tekno-kraft/fleetlock-contract/security/advisories/new)
- **Maintainer Contact:** `@Cerome360` (GitHub / Telegram)

Please include:
1. A clear description of the vulnerability and affected contract/function.
2. Reproduction steps or a failing `soroban-sdk::testutils` proof of concept.
3. Potential impact and suggested remediation, if known.

We will acknowledge receipt within 48 hours and coordinate a fix before public disclosure.
