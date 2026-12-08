//! SEM-012: held, non-admitted Taxlane evidence pack.

use std::fmt::Write as _;

use crate::Document;

const KEYS: [&str; 21] = [
    "schema",
    "lane_id",
    "source_digest",
    "scenario_version",
    "need_summary",
    "alternative_count",
    "comparison_rule",
    "annual_balance_low_millions",
    "annual_balance_high_millions",
    "transition_cost_low_millions",
    "transition_cost_high_millions",
    "delivery_confidence_bps",
    "rights_floor_bps",
    "distribution_complete",
    "uncertainty_bps",
    "overlap_millions",
    "dissent_count",
    "unresolved_holds",
    "admission_state",
    "taxlane_contract_state",
    "evidence_state",
];

/// Builds a complete held pack that cannot admit or emit itself.
///
/// # Errors
///
/// Rejects incomplete, stale, non-held, self-admitting, false-floor, or
/// reversed range inputs.
pub fn run(input: &str) -> Result<String, String> {
    let doc = Document::parse(input)?;
    doc.exact(&KEYS)?;
    if doc.text("schema")? != "anchor.held-taxlane-pack.v1"
        || doc.text("evidence_state")? != "current"
    {
        return Err("unsupported or stale pack".into());
    }
    if doc.text("admission_state")? != "held" || doc.text("taxlane_contract_state")? != "unaccepted"
    {
        return Err("pack cannot self-admit or claim an accepted contract".into());
    }
    if doc.text("comparison_rule")? != "no-alternative-selected"
        || doc.text("distribution_complete")? != "true"
    {
        return Err("comparison or distribution evidence is incomplete".into());
    }
    let balance_low = doc.i64("annual_balance_low_millions")?;
    let balance_high = doc.i64("annual_balance_high_millions")?;
    let transition_low = doc.u64("transition_cost_low_millions")?;
    let transition_high = doc.u64("transition_cost_high_millions")?;
    let delivery = doc.u64("delivery_confidence_bps")?;
    let rights = doc.u64("rights_floor_bps")?;
    let uncertainty = doc.u64("uncertainty_bps")?;
    if balance_low > balance_high
        || transition_low > transition_high
        || [delivery, rights, uncertainty]
            .iter()
            .any(|value| *value > 10_000)
        || rights < 9_000
    {
        return Err("invalid range or non-compensating floor".into());
    }
    if doc.u64("alternative_count")? == 0 || doc.text("unresolved_holds")? == "none" {
        return Err("held pack requires alternatives and unresolved holds".into());
    }
    let mut output = String::new();
    writeln!(output, "{{\"schema\":\"anchor.lane-evidence-pack-candidate.v1\",\"lane_id\":\"{}\",\"source_digest\":\"{}\",\"scenario_version\":\"{}\",\"need_summary\":\"{}\",\"alternative_count\":{},\"comparison_rule\":\"no-alternative-selected\",\"annual_balance_range_millions\":[{balance_low},{balance_high}],\"transition_cost_range_millions\":[{transition_low},{transition_high}],\"delivery_confidence_bps\":{delivery},\"rights_floor_bps\":{rights},\"distribution_complete\":true,\"uncertainty_bps\":{uncertainty},\"overlap_millions\":{},\"dissent_count\":{},\"unresolved_holds\":\"{}\",\"admission_state\":\"held\",\"admission_owner\":\"external-taxlane\",\"emitted\":false,\"authority\":{{\"taxlane_admission\":false,\"budget_allocation\":false,\"rate_change\":false,\"policy_change\":false,\"release\":false}}}}", doc.text("lane_id")?, doc.text("source_digest")?, doc.text("scenario_version")?, doc.text("need_summary")?, doc.u64("alternative_count")?, doc.u64("overlap_millions")?, doc.u64("dissent_count")?, doc.text("unresolved_holds")?).unwrap();
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    const FIXTURE: &str = include_str!("../../../fixtures/synthetic/held-taxlane-pack.fixture");

    #[test]
    fn packages_need_ranges_delivery_distribution_uncertainty_and_holds() {
        let output = run(FIXTURE).unwrap();
        assert!(output.contains("\"annual_balance_range_millions\":[-340000,-200000]"));
        assert!(output.contains("\"distribution_complete\":true"));
        assert!(output.contains("\"admission_state\":\"held\""));
        assert!(output.contains("\"emitted\":false"));
    }

    #[test]
    fn rejects_self_admission_missing_distribution_or_failed_rights() {
        assert!(run(&FIXTURE.replace("admission_state=held", "admission_state=admitted")).is_err());
        assert!(
            run(&FIXTURE.replace("distribution_complete=true", "distribution_complete=false"))
                .is_err()
        );
        assert!(run(&FIXTURE.replace("rights_floor_bps=9400", "rights_floor_bps=8500")).is_err());
    }
}
