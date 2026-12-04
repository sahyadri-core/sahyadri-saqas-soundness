//! FRI soundness bound calculator for SAQAS.
//!
//! Computes the round-by-round soundness bound for FRI as used in
//! SAQAS's Plonky3 STARK authorization proof.
//!
//! # Model
//!
//! Total security bits = query_phase_bits + grinding_bits
//!                     - folding_union_loss_bits - conservative_loss_bits
//!
//! Where:
//! - query_phase_bits = q × log2(1/(1-δ))
//! - grinding_bits    = Fiat-Shamir query PoW bits
//! - folding_union_loss_bits = log2(number_of_folding_rounds)
//! - conservative_loss_bits = list decoding gap (configurable)
//!
//! # References
//! - Ben-Sasson et al. 2018 (FRI)
//! - Ben-Sasson et al. 2020 (Proximity Gaps)
//! - StarkWare 2021 (ethSTARK soundness)

use serde::{Deserialize, Serialize};

/// SAQAS FRI parameters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FriParams {
    pub log_blowup: u32,
    pub num_queries: u32,
    pub query_pow_bits: u32,
    pub num_folding_rounds: u32,
    /// Loss in bits for list decoding gaps, field truncation, DEEP overhead.
    /// Set 0.0 for the simple bound; positive for conservative.
    pub conservative_loss_bits: f64,
}

impl FriParams {
    /// Parameters from docs.sahyadri.io/saqas (60 queries).
    pub fn saqas_60() -> Self {
        Self {
            log_blowup: 4,
            num_queries: 60,
            query_pow_bits: 20,
            num_folding_rounds: 20,
            conservative_loss_bits: 0.0,
        }
    }

    /// Parameters from signatureless STARK paper Table 10 (72 queries).
    pub fn saqas_72() -> Self {
        Self {
            log_blowup: 4,
            num_queries: 72,
            query_pow_bits: 20,
            num_folding_rounds: 20,
            conservative_loss_bits: 0.0,
        }
    }

    /// Same as saqas_60 with 25-bit list decoding gap.
    pub fn saqas_60_conservative() -> Self {
        Self { conservative_loss_bits: 25.0, ..Self::saqas_60() }
    }

    /// Same as saqas_72 with 25-bit list decoding gap.
    pub fn saqas_72_conservative() -> Self {
        Self { conservative_loss_bits: 25.0, ..Self::saqas_72() }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Regime {
    /// Conjectured: δ = 1 - √ρ (Johnson)
    Johnson,
    /// Proven: δ = 1 - ρ (capacity)
    Capacity,
}

impl Regime {
    pub fn name(&self) -> &'static str {
        match self {
            Regime::Johnson => "Johnson (conjectured)",
            Regime::Capacity => "Capacity (proven)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundnessResult {
    pub params: FriParams,
    pub regime: String,
    pub rate: f64,
    pub proximity_delta: f64,
    pub per_query_bits: f64,
    pub query_phase_bits: f64,
    pub grinding_bits: f64,
    pub folding_union_loss_bits: f64,
    pub conservative_loss_bits: f64,
    pub total_bits: f64,
}

pub fn calculate(params: &FriParams, regime: Regime) -> SoundnessResult {
    assert!(params.log_blowup > 0);
    assert!(params.num_queries > 0);
    assert!(params.num_folding_rounds > 0);

    let rate = 1.0 / (1u64 << params.log_blowup) as f64;
    let proximity_delta = match regime {
        Regime::Johnson => 1.0 - rate.sqrt(),
        Regime::Capacity => 1.0 - rate,
    };

    let per_query_bits = -(1.0 - proximity_delta).log2();
    let query_phase_bits = per_query_bits * params.num_queries as f64;
    let grinding_bits = params.query_pow_bits as f64;
    let folding_union_loss_bits = (params.num_folding_rounds as f64).log2();

    let total_bits = query_phase_bits
        + grinding_bits
        - folding_union_loss_bits
        - params.conservative_loss_bits;

    SoundnessResult {
        params: params.clone(),
        regime: regime.name().to_string(),
        rate,
        proximity_delta,
        per_query_bits,
        query_phase_bits,
        grinding_bits,
        folding_union_loss_bits,
        conservative_loss_bits: params.conservative_loss_bits,
        total_bits,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const EPS: f64 = 0.5;

    #[test]
    fn johnson_60_simple() {
        let r = calculate(&FriParams::saqas_60(), Regime::Johnson);
        // 60×2 + 20 - log2(20) = 135.68
        assert!((r.total_bits - 135.68).abs() < EPS, "got {}", r.total_bits);
    }

    #[test]
    fn johnson_60_conservative() {
        let r = calculate(&FriParams::saqas_60_conservative(), Regime::Johnson);
        assert!((r.total_bits - 110.68).abs() < EPS, "got {}", r.total_bits);
    }

    #[test]
    fn capacity_72_simple() {
        let r = calculate(&FriParams::saqas_72(), Regime::Capacity);
        // 72×4 + 20 - log2(20) = 303.68
        assert!((r.total_bits - 303.68).abs() < EPS, "got {}", r.total_bits);
    }

    #[test]
    fn more_queries_more_security() {
        let a = calculate(&FriParams::saqas_60(), Regime::Johnson);
        let b = calculate(&FriParams::saqas_72(), Regime::Johnson);
        assert!(b.total_bits > a.total_bits);
    }

    #[test]
    fn capacity_beats_johnson() {
        let j = calculate(&FriParams::saqas_72(), Regime::Johnson);
        let c = calculate(&FriParams::saqas_72(), Regime::Capacity);
        assert!(c.total_bits > j.total_bits);
    }
}
