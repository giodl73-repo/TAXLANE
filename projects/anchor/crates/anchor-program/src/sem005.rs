//! SEM-005: aggregate benefit authorization-to-payment realization.

use std::fmt::Write as _;

use crate::Document;

const PATHS: [&str; 2] = ["retirement", "disability"];
const STAGES: [&str; 5] = [
    "authorized",
    "notified",
    "claims-completed",
    "decisions",
    "payments-realized",
];

fn keys() -> Vec<String> {
    let mut keys = vec!["schema".to_owned(), "scenario_version".to_owned()];
    for path in PATHS {
        for stage in STAGES {
            keys.push(format!("path.{path}.{stage}"));
        }
        keys.push(format!("path.{path}.payment-errors"));
        keys.push(format!("path.{path}.errors-corrected"));
        keys.push(format!("path.{path}.appeals-requested"));
        keys.push(format!("path.{path}.appeals-resolved"));
    }
    keys
}

/// Traces separate aggregate retirement and disability realization paths.
///
/// # Errors
///
/// Rejects unknown fields, non-conserving funnels, or error/appeal subsets
/// that exceed their parent aggregate.
pub fn run(input: &str) -> Result<String, String> {
    let doc = Document::parse(input)?;
    let keys = keys();
    let borrowed: Vec<&str> = keys.iter().map(String::as_str).collect();
    doc.exact(&borrowed)?;
    if doc.text("schema")? != "anchor.aggregate-benefit-realization.v1" {
        return Err("unsupported schema".into());
    }
    let mut output = String::new();
    write!(
        output,
        "{{\"schema\":\"anchor.benefit-realization.v1\",\"scenario_version\":\"{}\",\"paths\":[",
        doc.text("scenario_version")?
    )
    .unwrap();
    for (path_index, path) in PATHS.iter().enumerate() {
        if path_index > 0 {
            output.push(',');
        }
        let mut values = Vec::new();
        for stage in STAGES {
            values.push(doc.u64(&format!("path.{path}.{stage}"))?);
        }
        if values[0] == 0 || values.windows(2).any(|pair| pair[1] > pair[0]) {
            return Err(format!("non-conserving {path} realization funnel"));
        }
        let errors = doc.u64(&format!("path.{path}.payment-errors"))?;
        let corrected = doc.u64(&format!("path.{path}.errors-corrected"))?;
        let appeals = doc.u64(&format!("path.{path}.appeals-requested"))?;
        let appeals_resolved = doc.u64(&format!("path.{path}.appeals-resolved"))?;
        if errors > values[4]
            || corrected > errors
            || appeals > values[3]
            || appeals_resolved > appeals
        {
            return Err(format!("invalid {path} error or appeal subset"));
        }
        let realized_bps = values[4]
            .checked_mul(10_000)
            .ok_or_else(|| "realization overflow".to_owned())?
            / values[0];
        let correction_bps = match errors {
            0 => 10_000,
            _ => corrected
                .checked_mul(10_000)
                .and_then(|value| value.checked_div(errors))
                .ok_or_else(|| "correction calculation failed".to_owned())?,
        };
        write!(output, "{{\"id\":\"{path}\",\"authorized\":{},\"notified\":{},\"claims_completed\":{},\"decisions\":{},\"payments_realized\":{},\"realization_bps\":{realized_bps},\"payment_errors\":{errors},\"errors_corrected\":{corrected},\"correction_bps\":{correction_bps},\"appeals_requested\":{appeals},\"appeals_resolved\":{appeals_resolved}}}", values[0], values[1], values[2], values[3], values[4]).unwrap();
    }
    output.push_str("],\"limits\":{\"individual_eligibility\":\"not-evaluated\",\"unrealized_is_savings\":false},\"authority\":{\"benefit_decision\":false,\"payment_action\":false,\"policy_recommendation\":false,\"release\":false}}\n");
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    const FIXTURE: &str = include_str!("../../../fixtures/synthetic/benefit-realization.fixture");

    #[test]
    fn keeps_retirement_and_disability_realization_separate() {
        let output = run(FIXTURE).unwrap();
        assert!(output.contains("\"id\":\"retirement\""));
        assert!(output.contains("\"realization_bps\":8900"));
        assert!(output.contains("\"id\":\"disability\""));
        assert!(output.contains("\"realization_bps\":6800"));
        assert!(output.contains("\"unrealized_is_savings\":false"));
    }

    #[test]
    fn rejects_nonconserving_or_person_shaped_input() {
        assert!(
            run(&FIXTURE.replace(
                "path.retirement.notified=98000",
                "path.retirement.notified=101000"
            ))
            .is_err()
        );
        assert!(
            run(&format!("{FIXTURE}account_id=123\n"))
                .unwrap_err()
                .contains("unknown field")
        );
    }
}
