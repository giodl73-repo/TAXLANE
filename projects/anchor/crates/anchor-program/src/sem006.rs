//! SEM-006: separated OASI and DI program accounting.

use std::fmt::Write as _;

use crate::Document;

const LEDGERS: [&str; 2] = ["oasi", "di"];
const FIELDS: [&str; 6] = [
    "opening",
    "contributions",
    "interest",
    "benefits",
    "administration",
    "reported-closing",
];

fn keys() -> Vec<String> {
    let mut keys = vec![
        "schema".to_owned(),
        "period".to_owned(),
        "unit".to_owned(),
        "price_basis".to_owned(),
    ];
    for ledger in LEDGERS {
        for field in FIELDS {
            keys.push(format!("ledger.{ledger}.{field}"));
        }
    }
    keys
}

/// Reconciles separated fictional OASI and DI stock-flow ledgers.
///
/// # Errors
///
/// Rejects unknown fields, incompatible units, overflow, or any non-zero
/// residual between calculated and reported closing stocks.
pub fn run(input: &str) -> Result<String, String> {
    let doc = Document::parse(input)?;
    let keys = keys();
    let borrowed: Vec<&str> = keys.iter().map(String::as_str).collect();
    doc.exact(&borrowed)?;
    if doc.text("schema")? != "anchor.program-accounting.v1" {
        return Err("unsupported schema".into());
    }
    if doc.text("unit")? != "millions-usd" || doc.text("price_basis")? != "current-period" {
        return Err("incompatible accounting dimension".into());
    }
    let mut combined_opening = 0_u64;
    let mut combined_closing = 0_u64;
    let mut combined_balance = 0_i128;
    let mut output = String::new();
    write!(output, "{{\"schema\":\"anchor.reconciled-program-accounting.v1\",\"period\":\"{}\",\"unit\":\"millions-usd\",\"price_basis\":\"current-period\",\"ledgers\":[", doc.text("period")?).unwrap();
    for (index, ledger) in LEDGERS.iter().enumerate() {
        if index > 0 {
            output.push(',');
        }
        let opening = doc.u64(&format!("ledger.{ledger}.opening"))?;
        let contributions = doc.u64(&format!("ledger.{ledger}.contributions"))?;
        let interest = doc.u64(&format!("ledger.{ledger}.interest"))?;
        let benefits = doc.u64(&format!("ledger.{ledger}.benefits"))?;
        let administration = doc.u64(&format!("ledger.{ledger}.administration"))?;
        let reported = doc.u64(&format!("ledger.{ledger}.reported-closing"))?;
        let inflows = contributions
            .checked_add(interest)
            .ok_or_else(|| "inflow overflow".to_owned())?;
        let outflows = benefits
            .checked_add(administration)
            .ok_or_else(|| "outflow overflow".to_owned())?;
        let calculated = opening
            .checked_add(inflows)
            .and_then(|value| value.checked_sub(outflows))
            .ok_or_else(|| "stock-flow calculation failed".to_owned())?;
        if calculated != reported {
            return Err(format!("non-zero {ledger} accounting residual"));
        }
        let balance = i128::from(inflows) - i128::from(outflows);
        combined_opening = combined_opening
            .checked_add(opening)
            .ok_or_else(|| "combined opening overflow".to_owned())?;
        combined_closing = combined_closing
            .checked_add(reported)
            .ok_or_else(|| "combined closing overflow".to_owned())?;
        combined_balance += balance;
        write!(output, "{{\"id\":\"{ledger}\",\"opening\":{opening},\"inflows\":{inflows},\"benefits\":{benefits},\"administration\":{administration},\"annual_balance\":{balance},\"calculated_closing\":{calculated},\"reported_closing\":{reported},\"residual\":0}}").unwrap();
    }
    writeln!(output, "],\"combined\":{{\"opening\":{combined_opening},\"annual_balance\":{combined_balance},\"closing\":{combined_closing},\"residual\":0}},\"limits\":{{\"values\":\"safe-synthetic-accounting\",\"solvency_projection\":\"not-performed\"}},\"authority\":{{\"financing_change\":false,\"benefit_change\":false,\"taxlane_action\":false,\"release\":false}}}}").unwrap();
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    const FIXTURE: &str = include_str!("../../../fixtures/synthetic/program-accounting.fixture");

    #[test]
    fn reconciles_separate_ledgers_and_combined_stock() {
        let output = run(FIXTURE).unwrap();
        assert!(output.contains("\"id\":\"oasi\""));
        assert!(output.contains("\"annual_balance\":-266300"));
        assert!(output.contains("\"id\":\"di\""));
        assert!(output.contains("\"annual_balance\":-52500"));
        assert!(output.contains("\"closing\":2481200"));
    }

    #[test]
    fn rejects_residuals_and_false_dimension() {
        assert!(
            run(&FIXTURE.replace(
                "ledger.di.reported-closing=247500",
                "ledger.di.reported-closing=247501"
            ))
            .is_err()
        );
        assert!(run(&FIXTURE.replace("unit=millions-usd", "unit=percent")).is_err());
    }
}
