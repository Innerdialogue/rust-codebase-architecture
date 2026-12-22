mod raw_math {
    pub(crate) fn half_up_tax(amount_cents: u64, rate_bps: u32) -> u64 {
        (amount_cents * u64::from(rate_bps) + 5_000) / 10_000
    }

    #[cfg(feature = "strict_rounding")]
    pub(crate) fn half_even_tax(amount_cents: u64, rate_bps: u32) -> u64 {
        let num = amount_cents * u64::from(rate_bps);
        let q = num / 10_000;
        let r = num % 10_000;
        if r > 5_000 || (r == 5_000 && q % 2 == 1) {
            q + 1
        } else {
            q
        }
    }
}

/// Default behaviour stays half-up regardless of whether `strict_rounding` is enabled.
pub fn tax_cents(amount_cents: u64, rate_bps: u32) -> u64 {
    raw_math::half_up_tax(amount_cents, rate_bps)
}

/// Additive feature API: enabling `strict_rounding` adds this entry point without
/// mutating the meaning of `tax_cents`.
#[cfg(feature = "strict_rounding")]
pub fn tax_cents_half_even(amount_cents: u64, rate_bps: u32) -> u64 {
    raw_math::half_even_tax(amount_cents, rate_bps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_half_up_is_unchanged() {
        assert_eq!(tax_cents(10, 500), 1);
    }

    #[cfg(feature = "strict_rounding")]
    #[test]
    fn half_even_is_explicitly_opt_in() {
        assert_eq!(tax_cents_half_even(10, 500), 0);
        assert_eq!(tax_cents(10, 500), 1);
    }
}
