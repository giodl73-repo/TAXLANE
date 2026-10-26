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

/// Selects a frozen source view without admitting user-provided aggregate values.
///
/// # Errors
/// Rejects oversized or unknown queries; preserves the native admission errors.
pub fn explore(query: &str) -> Result<String, String> {
    if query.len() > 65_536 {
        return Err("Source query exceeds 64 KiB".into());
    }
    let view = match query {
        "ssa-source:beneficiaries" => "beneficiaries",
        "ssa-source:payments" => "payments",
        "ssa-source:monthly-benefits" => "monthly-benefits",
        _ => return Err("Select one of the three frozen SSA views".into()),
    };
    let fixture = include_str!("../../../fixtures/public/ssa-2025-highlights.fixture");
    let native = run(fixture)?;
    let doc = Document::parse(fixture)?;
    let oasi = doc.u64("oasi_admin_millions")?;
    let di = doc.u64("di_admin_millions")?;
    Ok(format!(
        concat!(
            "{{\"schema\":\"anchor.ssa-source.v1\",\"view\":\"{view}\",",
            "\"evidence\":\"frozen official aggregate\",\"snapshot_period\":\"December 2024\",",
            "\"annual_period\":\"calendar year 2024\",\"source_page_certified\":\"2026-04-01\",",
            "\"legacy_metadata_note\":\"native publication_date 2026-03-30 is not verified by this page; native current means admitted, not current-day data\",",
            "\"rounding\":\"source counts in millions and annual dollar billions to one decimal; monthly dollars rounded whole\",",
            "\"ratio_rounding\":\"derived integer basis points truncated down, using rounded source amounts\",",
            "\"native\":{native},\"administration_millions\":{{\"oasi\":{oasi},\"di\":{di}}},",
            "\"unobserved\":{{\"adequacy\":null,\"access\":null,\"timeliness\":null,\"accuracy\":null,\"disability_rights\":null,\"appeals\":null,\"cohort_distribution\":null,\"solvency\":null,\"public_savings\":null}},",
            "\"authority\":{{\"individual_decision\":false,\"benefit_change\":false,\"policy_recommendation\":false,\"fiscal_projection\":false,\"savings\":false,\"allocation\":false,\"rate_change\":false,\"taxlane_admission\":false,\"research_release\":false}}}}"
        ),
        view = view,
        native = native.trim_end(),
        oasi = oasi,
        di = di
    ))
}

#[cfg(test)]
mod browser_source_tests {
    use super::*;
    #[test]
    fn views_replay_original_native_aggregate_without_promoting_freshness_or_rights() {
        let native = run(include_str!(
            "../../../fixtures/public/ssa-2025-highlights.fixture"
        ))
        .unwrap();
        for view in ["beneficiaries", "payments", "monthly-benefits"] {
            let result = explore(&format!("ssa-source:{view}")).unwrap();
            assert!(result.contains(native.trim_end()));
            assert!(result.contains("\"source_page_certified\":\"2026-04-01\""));
            assert!(result.contains("\"solvency\":null"));
            assert!(result.contains("\"research_release\":false"));
        }
    }
    #[test]
    fn source_queries_cannot_change_counts_or_introduce_people() {
        for query in [
            "",
            "ssa-source:all",
            "ssa-source:payments\n",
            "ssa-source:payments:0",
            "person_name=example",
            "ssa-source:<script>",
        ] {
            assert!(explore(query).is_err());
        }
        assert!(explore(&"x".repeat(65_537)).is_err());
    }
}
