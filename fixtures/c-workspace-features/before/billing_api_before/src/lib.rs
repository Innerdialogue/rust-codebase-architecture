use billing_core_before::raw_math;

pub fn total_due(amount_cents: u64, rate_bps: u32) -> u64 {
    amount_cents + raw_math::tax_cents(amount_cents, rate_bps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_default_half_up_total() {
        // 100 * 500 / 10_000 = 5 exactly; 10 * 500 / 10_000 = 0.5 -> 1 under half-up
        assert_eq!(total_due(10, 500), 11);
    }
}
