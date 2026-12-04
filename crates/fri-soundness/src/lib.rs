//! FRI soundness bound calculator for SAQAS parameters.
//!
//! Current parameters: blowup 16x (log_blowup = 4), 60 queries,
//! 20-bit query proof-of-work, Goldilocks base field.

pub struct FriParams {
    pub log_blowup: u32,
    pub num_queries: u32,
    pub query_pow_bits: u32,
    pub field_bits: u32,
}

pub fn saqas_params() -> FriParams {
    FriParams {
        log_blowup: 4,
        num_queries: 60,
        query_pow_bits: 20,
        field_bits: 128, // Fp2 extension
    }
}
