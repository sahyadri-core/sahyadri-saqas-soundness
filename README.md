# Sahyadri SAQAS Soundness Certificate

Reproducible soundness accounting for **SAQAS** — Sahyadri's signatureless
STARK-based account-authorization relation over the Goldilocks prime field
(Poseidon2-W8 + Plonky3 FRI).

## Status

- **Construction**: documented at https://docs.sahyadri.io/saqas
- **Research paper**: https://docs.sahyadri.io/signatureless_stark.pdf
- **Current build**: ML-DSA-65 signatures; SAQAS migration in progress
- **This repo**: soundness bounds, assumptions, and reproduction contracts

## What this repo contains

- `crates/fri-soundness` — FRI soundness bound calculator for SAQAS parameters
- `crates/poseidon2-assumptions` — Poseidon2-W8 cryptanalysis notes and assumptions
- `crates/air-audit` — AIR constraint audit harness
- `contracts/` — verification contracts for each claim
- `reports/` — generated JSON reports with source-pinned hashes

## Security boundary

This repo documents **what is proven and what remains open**. It does not
claim a completed end-to-end post-quantum security theorem for SAQAS.

## License

Apache-2.0. See `LICENSE`.
