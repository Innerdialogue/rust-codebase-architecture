pub mod parser {
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct RawLine {
        pub sku: String,
        pub qty: i64,
        pub unit_cents: i64,
    }

    pub fn parse_lines(input: &str) -> Result<Vec<RawLine>, String> {
        let mut out = Vec::new();
        for (idx, line) in input.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let parts: Vec<&str> = trimmed.split(',').map(str::trim).collect();
            if parts.len() != 3 {
                return Err(format!("line {}: expected 3 columns", idx + 1));
            }
            let qty = parts[1]
                .parse::<i64>()
                .map_err(|_| format!("line {}: invalid qty", idx + 1))?;
            let unit_cents = parts[2]
                .parse::<i64>()
                .map_err(|_| format!("line {}: invalid unit_cents", idx + 1))?;
            out.push(RawLine {
                sku: parts[0].to_string(),
                qty,
                unit_cents,
            });
        }
        Ok(out)
    }
}

pub mod validator {
    use crate::parser::RawLine;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ValidLine {
        pub sku: String,
        pub qty: u64,
        pub unit_cents: u64,
    }

    pub fn validate_lines(raw: Vec<RawLine>) -> Result<Vec<ValidLine>, String> {
        let mut out = Vec::with_capacity(raw.len());
        for line in raw {
            if line.sku.is_empty() {
                return Err("sku cannot be empty".to_string());
            }
            if line.qty <= 0 || line.unit_cents < 0 {
                return Err(format!("invalid values for {}", line.sku));
            }
            out.push(ValidLine {
                sku: line.sku,
                qty: line.qty as u64,
                unit_cents: line.unit_cents as u64,
            });
        }
        Ok(out)
    }
}

pub mod calculator {
    use crate::validator::ValidLine;

    pub fn line_subtotal(line: &ValidLine) -> u64 {
        line.qty * line.unit_cents
    }

    pub fn apply_tax_wrapper(subtotal_cents: u64, tax_rate_bps: u32) -> u64 {
        compute_tax_inner(subtotal_cents, tax_rate_bps)
    }

    pub fn compute_tax_inner(subtotal_cents: u64, tax_rate_bps: u32) -> u64 {
        (subtotal_cents * u64::from(tax_rate_bps) + 5_000) / 10_000
    }
}

pub mod formatter {
    pub fn render_total(subtotal_cents: u64, tax_cents: u64) -> String {
        let total = subtotal_cents + tax_cents;
        format!("subtotal={subtotal_cents} tax={tax_cents} total={total}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_pipeline(input: &str, tax_rate_bps: u32) -> Result<(u64, u64, u64, String), String> {
        let raw = parser::parse_lines(input)?;
        let valid = validator::validate_lines(raw)?;
        let subtotal: u64 = valid.iter().map(calculator::line_subtotal).sum();
        let tax = calculator::apply_tax_wrapper(subtotal, tax_rate_bps);
        let rendered = formatter::render_total(subtotal, tax);
        Ok((subtotal, tax, subtotal + tax, rendered))
    }

    #[test]
    fn summarizes_valid_invoice() {
        let (sub, tax, total, text) = run_pipeline("widget,2,500\ncable,1,250\n", 2_000).unwrap();
        assert_eq!(sub, 1_250);
        assert_eq!(tax, 250);
        assert_eq!(total, 1_500);
        assert_eq!(text, "subtotal=1250 tax=250 total=1500");
    }

    #[test]
    fn rejects_negative_qty() {
        let err = run_pipeline("widget,-1,500", 2_000).unwrap_err();
        assert!(err.contains("widget"));
    }

    #[test]
    fn rejects_malformed_row() {
        let err = run_pipeline("only_two,10", 2_000).unwrap_err();
        assert!(err.contains("line 1"));
    }
}
