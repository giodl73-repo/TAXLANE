//! SEM-003: admitted public aggregate mini-corpus.

use std::fmt::Write as _;

use crate::Document;

const KEYS: [&str; 15] = [
    "schema",
    "source_id",
    "source_url",
    "publication_date",
    "data_period",
    "license",
    "evidence_state",
    "oasdi_beneficiaries",
    "retired_workers",
    "disabled_workers",
    "benefit_payments_millions",
    "oasi_admin_millions",
    "di_admin_millions",
    "average_retired_monthly_dollars",
    "average_disabled_monthly_dollars",
];

/// Admits and summarizes one official aggregate source record.
///
/// # Errors
///
/// Rejects non-current, non-official, incomplete, unknown, or arithmetically
/// inconsistent records.
pub fn run(input: &str) -> Result<String, String> {
    let doc = Document::parse(input)?;
    doc.exact(&KEYS)?;
    if doc.text("schema")? != "anchor.public-aggregate-mini-corpus.v1" {
        return Err("unsupported schema".into());
    }
    if doc.text("evidence_state")? != "current" {
        return Err("public aggregate evidence is not current".into());
    }
    let source_url = doc.text("source_url")?;
    if !source_url.starts_with("https://www.ssa.gov/") {
        return Err("source_url is outside the admitted official domain".into());
    }
    let total = doc.u64("oasdi_beneficiaries")?;
    let retired = doc.u64("retired_workers")?;
    let disabled = doc.u64("disabled_workers")?;
    if retired
        .checked_add(disabled)
        .is_none_or(|known| known > total)
    {
        return Err("beneficiary subsets exceed the OASDI total".into());
    }
    let payments = doc.u64("benefit_payments_millions")?;
    let admin = doc
        .u64("oasi_admin_millions")?
        .checked_add(doc.u64("di_admin_millions")?)
        .ok_or_else(|| "administrative expense overflow".to_owned())?;
    if payments == 0 || admin >= payments {
        return Err("aggregate payment and administration relationship is invalid".into());
    }
    let admin_share_bps = admin
        .checked_mul(10_000)
        .ok_or_else(|| "administrative share overflow".to_owned())?
        / payments;
    let mut output = String::new();
    writeln!(
        output,
        "{{\"schema\":\"anchor.admitted-public-aggregate.v1\",\"source_id\":\"{}\",\"source_url\":\"{}\",\"publication_date\":\"{}\",\"data_period\":\"{}\",\"license\":\"{}\",\"evidence_state\":\"current\",\"aggregates\":{{\"oasdi_beneficiaries\":{total},\"retired_workers\":{retired},\"disabled_workers\":{disabled},\"benefit_payments_millions\":{payments},\"administrative_expenses_millions\":{admin},\"administrative_share_bps\":{admin_share_bps},\"average_retired_monthly_dollars\":{},\"average_disabled_monthly_dollars\":{}}},\"limits\":{{\"cohort_adequacy\":\"not-inferred\",\"individual_state\":\"absent\"}},\"authority\":{{\"policy_recommendation\":false,\"fiscal_projection\":false,\"taxlane_action\":false,\"release\":false}}}}",
        doc.text("source_id")?,
        source_url,
        doc.text("publication_date")?,
        doc.text("data_period")?,
        doc.text("license")?,
        doc.u64("average_retired_monthly_dollars")?,
        doc.u64("average_disabled_monthly_dollars")?
    )
    .unwrap();
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../../../fixtures/public/ssa-2025-highlights.fixture");

    #[test]
    fn admits_official_aggregate_and_reconciles_admin_share() {
        let output = run(FIXTURE).unwrap();
        assert!(output.contains("\"oasdi_beneficiaries\":68500000"));
        assert!(output.contains("\"administrative_expenses_millions\":7400"));
        assert!(output.contains("\"administrative_share_bps\":50"));
    }

    #[test]
    fn rejects_nonofficial_stale_or_person_shaped_content() {
        assert!(run(&FIXTURE.replace("https://www.ssa.gov/", "https://example.com/")).is_err());
        assert!(run(&FIXTURE.replace("evidence_state=current", "evidence_state=stale")).is_err());
        assert!(
            run(&format!("{FIXTURE}person_name=Alex\n"))
                .unwrap_err()
                .contains("unknown field")
        );
    }

    #[test]
    fn output_is_deterministic_and_non_authoritative() {
        let first = run(FIXTURE).unwrap();
        assert_eq!(first, run(FIXTURE).unwrap());
        assert!(first.contains("\"cohort_adequacy\":\"not-inferred\""));
        assert!(first.contains("\"taxlane_action\":false"));
    }
}
