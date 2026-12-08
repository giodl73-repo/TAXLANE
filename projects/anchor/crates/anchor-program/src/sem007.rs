//! SEM-007: adequacy-solvency alternative comparison.

use std::fmt::Write as _;

use crate::Document;

const ALTERNATIVES: [&str; 4] = [
    "no-change",
    "service-only",
    "targeted-relief",
    "balanced-adjustment",
];
const FIELDS: [&str; 5] = [
    "adequacy-floor-bps",
    "annual-balance-millions",
    "transition-cost-millions",
    "delivery-bps",
    "rights-floor-bps",
];

fn keys() -> Vec<String> {
    let mut keys = vec![
        "schema".to_owned(),
        "scenario_version".to_owned(),
        "unit".to_owned(),
    ];
    for alternative in ALTERNATIVES {
        for field in FIELDS {
            keys.push(format!("alternative.{alternative}.{field}"));
        }
    }
    keys
}

/// Compares complete alternatives without selecting one.
///
/// # Errors
///
/// Rejects unknown fields, invalid dimensions, out-of-bound floors, or a
/// negative transition cost.
pub fn run(input: &str) -> Result<String, String> {
    let doc = Document::parse(input)?;
    let keys = keys();
    let borrowed: Vec<&str> = keys.iter().map(String::as_str).collect();
    doc.exact(&borrowed)?;
    if doc.text("schema")? != "anchor.adequacy-solvency-alternatives.v1"
        || doc.text("unit")? != "millions-usd"
    {
        return Err("unsupported schema or unit".into());
    }
    let baseline_adequacy = doc.u64("alternative.no-change.adequacy-floor-bps")?;
    let baseline_balance = doc.i64("alternative.no-change.annual-balance-millions")?;
    let mut output = String::new();
    write!(output, "{{\"schema\":\"anchor.alternative-comparison.v1\",\"scenario_version\":\"{}\",\"unit\":\"millions-usd\",\"alternatives\":[", doc.text("scenario_version")?).unwrap();
    for (index, alternative) in ALTERNATIVES.iter().enumerate() {
        if index > 0 {
            output.push(',');
        }
        let adequacy = doc.u64(&format!("alternative.{alternative}.adequacy-floor-bps"))?;
        let balance = doc.i64(&format!(
            "alternative.{alternative}.annual-balance-millions"
        ))?;
        let transition = doc.u64(&format!(
            "alternative.{alternative}.transition-cost-millions"
        ))?;
        let delivery = doc.u64(&format!("alternative.{alternative}.delivery-bps"))?;
        let rights = doc.u64(&format!("alternative.{alternative}.rights-floor-bps"))?;
        if [adequacy, delivery, rights]
            .iter()
            .any(|value| *value > 10_000)
        {
            return Err(format!("basis-point value exceeds 10000 for {alternative}"));
        }
        let posture = if rights < 9_000 {
            "held-rights-floor"
        } else if delivery < 7_000 {
            "held-delivery"
        } else {
            "research-comparable"
        };
        let adequacy_change = i128::from(adequacy) - i128::from(baseline_adequacy);
        let balance_change = i128::from(balance) - i128::from(baseline_balance);
        write!(output, "{{\"id\":\"{alternative}\",\"posture\":\"{posture}\",\"adequacy_floor_bps\":{adequacy},\"adequacy_change_bps\":{adequacy_change},\"annual_balance_millions\":{balance},\"balance_change_millions\":{balance_change},\"transition_cost_millions\":{transition},\"delivery_bps\":{delivery},\"rights_floor_bps\":{rights}}}").unwrap();
    }
    output.push_str("],\"comparison_rule\":\"no-alternative-selected\",\"limits\":{\"values\":\"safe-synthetic\",\"realizable_savings\":\"not-claimed\"},\"authority\":{\"policy_recommendation\":false,\"benefit_change\":false,\"financing_change\":false,\"release\":false}}\n");
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    const FIXTURE: &str =
        include_str!("../../../fixtures/synthetic/adequacy-solvency-alternatives.fixture");

    #[test]
    fn compares_adequacy_balance_delivery_and_rights_without_selection() {
        let output = run(FIXTURE).unwrap();
        assert!(output.contains("\"id\":\"service-only\""));
        assert!(output.contains("\"adequacy_change_bps\":0"));
        assert!(output.contains("\"id\":\"balanced-adjustment\""));
        assert!(output.contains("\"balance_change_millions\":118800"));
        assert!(output.contains("\"comparison_rule\":\"no-alternative-selected\""));
    }

    #[test]
    fn holds_rights_failure_and_rejects_unknowns() {
        let held = run(&FIXTURE.replace(
            "alternative.targeted-relief.rights-floor-bps=9500",
            "alternative.targeted-relief.rights-floor-bps=8500",
        ))
        .unwrap();
        assert!(held.contains("\"posture\":\"held-rights-floor\""));
        assert!(
            run(&format!("{FIXTURE}recommended_rate=12\n"))
                .unwrap_err()
                .contains("unknown field")
        );
    }
}
