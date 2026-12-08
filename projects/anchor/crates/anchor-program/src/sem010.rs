//! SEM-010: observed trigger to immutable successor budgeting cycle.

use std::fmt::Write as _;

use crate::Document;

const KEYS: [&str; 14] = [
    "schema",
    "current_version",
    "successor_version",
    "current_rank",
    "successor_rank",
    "owner",
    "observed_adequacy_floor_bps",
    "adequacy_trigger_bps",
    "observed_annual_balance_millions",
    "balance_trigger_millions",
    "observed_service_realization_bps",
    "service_trigger_bps",
    "action",
    "evidence_state",
];

/// Converts current observations into at most one successor action.
///
/// # Errors
///
/// Rejects stale evidence, in-place mutation, non-monotone rank, invalid
/// measures, or an action inconsistent with trigger state.
pub fn run(input: &str) -> Result<String, String> {
    let doc = Document::parse(input)?;
    doc.exact(&KEYS)?;
    if doc.text("schema")? != "anchor.adaptive-budget-cycle.v1"
        || doc.text("evidence_state")? != "current"
    {
        return Err("unsupported or stale adaptive cycle".into());
    }
    if doc.text("current_version")? == doc.text("successor_version")? {
        return Err("successor cannot mutate current version".into());
    }
    let current_rank = doc.u64("current_rank")?;
    let successor_rank = doc.u64("successor_rank")?;
    if successor_rank
        != current_rank
            .checked_add(1)
            .ok_or_else(|| "rank overflow".to_owned())?
    {
        return Err("successor rank must increment exactly once".into());
    }
    let adequacy = doc.u64("observed_adequacy_floor_bps")?;
    let adequacy_trigger = doc.u64("adequacy_trigger_bps")?;
    let balance = doc.i64("observed_annual_balance_millions")?;
    let balance_trigger = doc.i64("balance_trigger_millions")?;
    let service = doc.u64("observed_service_realization_bps")?;
    let service_trigger = doc.u64("service_trigger_bps")?;
    if [adequacy, adequacy_trigger, service, service_trigger]
        .iter()
        .any(|value| *value > 10_000)
    {
        return Err("adaptive basis-point value exceeds 10000".into());
    }
    let mut triggers = Vec::new();
    if adequacy < adequacy_trigger {
        triggers.push("adequacy-floor");
    }
    if balance < balance_trigger {
        triggers.push("annual-balance");
    }
    if service < service_trigger {
        triggers.push("service-realization");
    }
    let action = doc.text("action")?;
    if triggers.is_empty() && action != "retain" {
        return Err("action requires an observed trigger".into());
    }
    if !triggers.is_empty() && action == "retain" {
        return Err("triggered cycle cannot silently retain".into());
    }
    let mut output = String::new();
    write!(output, "{{\"schema\":\"anchor.adaptive-successor.v1\",\"current_version\":\"{}\",\"successor_version\":\"{}\",\"current_rank\":{current_rank},\"successor_rank\":{successor_rank},\"owner\":\"{}\",\"triggers\":[", doc.text("current_version")?, doc.text("successor_version")?, doc.text("owner")?).unwrap();
    for (index, trigger) in triggers.iter().enumerate() {
        if index > 0 {
            output.push(',');
        }
        write!(output, "\"{trigger}\"").unwrap();
    }
    writeln!(output, "],\"action\":\"{action}\",\"current_mutated\":false,\"same_invocation_retry\":false,\"authority\":{{\"policy_change\":false,\"benefit_change\":false,\"taxlane_action\":false,\"release\":false}}}}").unwrap();
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    const FIXTURE: &str = include_str!("../../../fixtures/synthetic/adaptive-budget-cycle.fixture");

    #[test]
    fn creates_one_successor_from_observed_pain_and_balance_triggers() {
        let output = run(FIXTURE).unwrap();
        assert!(output.contains("\"triggers\":[\"adequacy-floor\",\"annual-balance\"]"));
        assert!(output.contains("\"successor_rank\":3"));
        assert!(output.contains("\"current_mutated\":false"));
    }

    #[test]
    fn rejects_in_place_nonmonotone_or_inconsistent_action() {
        assert!(
            run(&FIXTURE.replace(
                "successor_version=anchor-cycle-v3",
                "successor_version=anchor-cycle-v2"
            ))
            .is_err()
        );
        assert!(run(&FIXTURE.replace("successor_rank=3", "successor_rank=4")).is_err());
        assert!(
            run(&FIXTURE.replace("action=revise-balanced-adjustment", "action=retain")).is_err()
        );
    }
}
