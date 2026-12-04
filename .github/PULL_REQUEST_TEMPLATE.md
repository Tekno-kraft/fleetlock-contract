## Summary

<!-- Describe what this PR changes and why. -->

## Related Issue

Closes #

## Change Type

- [ ] New feature (`feat`)
- [ ] Bug fix (`fix`)
- [ ] Tests (`test`)
- [ ] CI / tooling / docs (`ci`, `chore`, `docs`)

## Verification Checklist

- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --all-targets -- -D warnings` passes with zero warnings
- [ ] `stellar contract build` succeeds for all contracts (including `demo-vault` v1 & v2)
- [ ] `cargo test --workspace` passes

## Auth & TTL Checklist

- [ ] Every mutating public function calls `.require_auth()` on the authorizing `Address` before mutating state
- [ ] Instance and persistent TTLs are extended on every write
- [ ] No `unwrap()` or `expect()` outside `#[cfg(test)]`
