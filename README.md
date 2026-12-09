# onuros-mayo

Pure-Rust, `no_std` constant-time implementation of the **MAYO-3** post-quantum multivariate quadratic digital signature algorithm for the Onuros Wormhole Chain.

## Cryptographic & Standardization Status

- **Algorithm Category:** Multivariate Quadratic (UOV-based with polynomial whipping).
- **Security Level:** NIST Category 3 (192-bit security equivalent, AES-192 / SHA-384 strength).
- **NIST Status:** Advanced to **Round 3** of the NIST Additional Post-Quantum Signatures Standardization Process as documented in **NIST IR 8610**.
- **Field:** Galois Field $\mathbb{F}_{16} \cong \mathbb{F}_2[X] / (X^4 + X + 1)$ (4-bit elements).

## Parameters (MAYO-3)

| Parameter | Symbol | Value | Notes |
|---|---|---|---|
| Field Size | $q$ | 16 | Nibble-sized elements in $\mathbb{F}_{16}$ |
| Total Variables | $n$ | 118 | $n = v + o$ |
| Equations | $m$ | 108 | System of $m$ quadratic forms |
| Vinegar Dimension | $v$ | 108 | Trapdoor subspace |
| Oil Dimension | $o$ | 10 | Target quadratic subspace |
| Whipping Parameter | $k$ | 11 | Polynomial folding parameter |
| Public Key | $PK$ | **2,986 bytes** | 16-byte seed + 2,970 bytes $P^{(3)}$ upper-triangular |
| Signature | $\sigma$ | **681 bytes** | 649 bytes ($S \in \mathbb{F}_{16}^{118 \times 11}$) + 32-byte salt |
| Secret Key | $SK$ | **32 bytes** | Compact PRNG seed |
| Account Address | $Addr$ | **32 bytes** | `BLAKE3("ONRS_MAYO3_ADDR_V1" || PK)` |

## Performance Benchmarks (Single CPU Core, Release)

- **Key Generation:** **0.58 ms / op**
- **Signing:** **1.52 ms / op**
- **Verification:** **0.405 ms / op** (> 2,460 verifications / sec per core)

## Security & Memory Safety

- All signing keys and master seeds implement `zeroize::Zeroize` and `zeroize::ZeroizeOnDrop` to securely erase secret material from RAM upon leaving scope.
- Pure `no_std` design with zero heap allocations in core field arithmetic.

## License

MIT OR Apache-2.0
