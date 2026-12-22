use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceSummary {
    subtotal_cents: u64,
    tax_cents: u64,
}

impl InvoiceSummary {
    pub fn subtotal_cents(&self) -> u64 {
        self.subtotal_cents
    }

    pub fn tax_cents(&self) -> u64 {
        self.tax_cents
    }

    pub fn total_cents(&self) -> u64 {
        self.subtotal_cents + self.tax_cents
    }

    pub fn render(&self) -> String {
        format!(
            "subtotal={} tax={} total={}",
            self.subtotal_cents,
            self.tax_cents,
            self.total_cents()
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvoiceError {
    MalformedRow { line: usize },
    InvalidNumber { line: usize, field: &'static str },
    EmptySku { line: usize },
    InvalidValues { sku: String },
}

impl fmt::Display for InvoiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MalformedRow { line } => write!(f, "line {line}: expected 3 columns"),
            Self::InvalidNumber { line, field } => write!(f, "line {line}: invalid {field}"),
            Self::EmptySku { line } => write!(f, "line {line}: sku cannot be empty"),
            Self::InvalidValues { sku } => write!(f, "invalid values for {sku}"),
        }
    }
}

impl std::error::Error for InvoiceError {}

/// Parses, validates, prices, and summarizes an invoice in one call.
pub fn summarize_invoice(input: &str, tax_rate_bps: u32) -> Result<InvoiceSummary, InvoiceError> {
    let lines = parse_and_validate(input)?;
    let subtotal_cents = lines.iter().map(|l| l.qty * l.unit_cents).sum();
    let tax_cents = (subtotal_cents * u64::from(tax_rate_bps) + 5_000) / 10_000;
    Ok(InvoiceSummary {
        subtotal_cents,
        tax_cents,
    })
}

struct LineItem {
    qty: u64,
    unit_cents: u64,
}

fn parse_and_validate(input: &str) -> Result<Vec<LineItem>, InvoiceError> {
    let mut items = Vec::new();
    for (idx, line) in input.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let line_no = idx + 1;
        let parts: Vec<&str> = trimmed.split(',').map(str::trim).collect();
        if parts.len() != 3 {
            return Err(InvoiceError::MalformedRow { line: line_no });
        }
        let sku = parts[0];
        if sku.is_empty() {
            return Err(InvoiceError::EmptySku { line: line_no });
        }
        let qty = parts[1]
            .parse::<i64>()
            .map_err(|_| InvoiceError::InvalidNumber {
                line: line_no,
                field: "qty",
            })?;
        let unit_cents = parts[2]
            .parse::<i64>()
            .map_err(|_| InvoiceError::InvalidNumber {
                line: line_no,
                field: "unit_cents",
            })?;
        if qty <= 0 || unit_cents < 0 {
            return Err(InvoiceError::InvalidValues {
                sku: sku.to_string(),
            });
        }
        items.push(LineItem {
            qty: qty as u64,
            unit_cents: unit_cents as u64,
        });
    }
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes_valid_invoice() {
        let summary = summarize_invoice("widget,2,500\ncable,1,250\n", 2_000).unwrap();
        assert_eq!(summary.subtotal_cents(), 1_250);
        assert_eq!(summary.tax_cents(), 250);
        assert_eq!(summary.total_cents(), 1_500);
        assert_eq!(summary.render(), "subtotal=1250 tax=250 total=1500");
    }

    #[test]
    fn rejects_negative_qty() {
        let err = summarize_invoice("widget,-1,500", 2_000).unwrap_err();
        assert!(err.to_string().contains("widget"));
    }

    #[test]
    fn rejects_malformed_row() {
        let err = summarize_invoice("only_two,10", 2_000).unwrap_err();
        assert!(err.to_string().contains("line 1"));
    }
}
