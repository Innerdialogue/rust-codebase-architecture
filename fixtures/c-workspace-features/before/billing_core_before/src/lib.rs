/// Leaked internal module referenced directly by downstream workspace crate.
pub mod raw_math {
    /// Non-additive feature: enabling `strict_rounding` changes the meaning of
    /// `tax_cents` for every caller in the workspace via feature unification.
    pub fn tax_cents(amount_cents: u64, rate_bps: u32) -> u64 {
        let num = amount_cents * u64::from(rate_bps);
        #[cfg(not(feature = "strict_rounding"))]
        {
            (num + 5_000) / 10_000
        }
        #[cfg(feature = "strict_rounding")]
        {
            let q = num / 10_000;
            let r = num % 10_000;
            if r > 5_000 || (r == 5_000 && q % 2 == 1) {
                q + 1
            } else {
                q
            }
        }
    }
}
