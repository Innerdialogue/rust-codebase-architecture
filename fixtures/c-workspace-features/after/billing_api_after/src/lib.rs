pub fn total_due(amount_cents: u64, rate_bps: u32) -> u64 {
    amount_cents + billing_core_after::tax_cents(amount_cents, rate_bps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_default_half_up_total() {
        assert_eq!(total_due(10, 500), 11);
    }
}
