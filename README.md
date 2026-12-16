# onuros-mayo

This repository provides Onuros integration wrappers and finite-field helpers for the MAYO post-quantum signature scheme.

> **Cryptographic status: NOT AN INDEPENDENTLY AUDITED PRODUCTION IMPLEMENTATION.**
>
> The signing and verification implementation in `crates/mayo-core` delegates to the upstream `pq-mayo` crate (currently pinned to 0.6.0). This repository does not implement the full MAYO signature algorithm from scratch. MAYO is a candidate in the NIST post-quantum standardization process and is not yet a finalized NIST standard.

## Repository components

- `crates/mayo-core` — typed Onuros wrappers around upstream `pq-mayo::Mayo3`, including key, signature, and address types.
- `crates/mayo-core/src/field.rs` — an Onuros GF(16) helper. Its multiplication and inversion now avoid secret-indexed lookup tables and use fixed-iteration source-level arithmetic. The boolean `is_zero` helper is not constant-time and must not be used to branch on secret values.
- `onuros-mayo-core` — a separate experimental GF(16) helper crate. Its field operations are branchless at source level; this is not a substitute for target-level constant-time analysis.

## MAYO-3 parameter sizes

The upstream `pq-mayo` crate documents the MAYO-3 parameter set as a 32-byte seed, 2,986-byte public key, and 681-byte signature. These sizes identify the selected parameter set; they are not by themselves evidence of implementation conformance or system security.

## Build and test

```bash
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

A passing test suite does not establish constant-time behavior, NIST standardization, or cryptographic soundness. Production use requires independent review of the upstream implementation, wrapper/serialization behavior, seed lifecycle, zeroization, compiler output on supported targets, and test vectors against the authoritative MAYO specification.

## License

MIT OR Apache-2.0
