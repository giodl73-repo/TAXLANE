//! SEM-009: delivery-feasibility package.

use std::fmt::Write as _;

use crate::Document;

const KEYS: [&str; 14] = [
    "schema",
    "alternative_id",
    "owner",
    "authority",
    "capacity_bps",
    "milestones_total",
    "milestones_completed",
    "measure_defined",
    "cadence_days",
    "stop_trigger",
    "rollback_action",
    "rights_floor_bps",
    "transition_cost_millions",
    "evidence_state",
];

/// Evaluates whether a research alternative has a testable delivery package.
///
/// # Errors
///
/// Rejects unknown, stale, malformed, or impossible milestone/floor fields.
pub fn run(input: &str) -> Result<String, String> {
    let doc = Document::parse(input)?;
    doc.exact(&KEYS)?;
    if doc.text("schema")? != "anchor.delivery-feasibility.v1" {
        return Err("unsupported schema".into());
    }
    if doc.text("evidence_state")? != "current" {
        return Err("delivery evidence is not current".into());
    }
    let capacity = doc.u64("capacity_bps")?;
    let total = doc.u64("milestones_total")?;
    let completed = doc.u64("milestones_completed")?;
    let rights = doc.u64("rights_floor_bps")?;
    let cadence = doc.u64("cadence_days")?;
    if capacity > 10_000 || rights > 10_000 || completed > total || total == 0 || cadence == 0 {
        return Err("invalid delivery measure".into());
    }
    let complete_controls = doc.text("owner")? != "unassigned"
        && doc.text("authority")? == "research-only"
        && doc.text("measure_defined")? == "true"
        && doc.text("stop_trigger")? != "missing"
        && doc.text("rollback_action")? != "missing";
    let posture = if !complete_controls {
        "held-incomplete-controls"
    } else if capacity < 7_000 {
        "held-capacity"
    } else if rights < 9_000 {
        "held-rights-floor"
    } else {
        "delivery-testable-research"
    };
    let mut output = String::new();
    writeln!(output, "{{\"schema\":\"anchor.delivery-feasibility-result.v1\",\"alternative_id\":\"{}\",\"posture\":\"{posture}\",\"owner\":\"{}\",\"authority_state\":\"research-only\",\"capacity_bps\":{capacity},\"milestones\":{{\"total\":{total},\"completed\":{completed}}},\"measure_defined\":{},\"cadence_days\":{cadence},\"stop_trigger\":\"{}\",\"rollback_action\":\"{}\",\"rights_floor_bps\":{rights},\"transition_cost_millions\":{},\"implementation_ready\":false,\"authority\":{{\"program_action\":false,\"benefit_change\":false,\"taxlane_action\":false,\"release\":false}}}}", doc.text("alternative_id")?, doc.text("owner")?, doc.text("measure_defined")?, doc.text("stop_trigger")?, doc.text("rollback_action")?, doc.u64("transition_cost_millions")?).unwrap();
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    const FIXTURE: &str = include_str!("../../../fixtures/synthetic/delivery-feasibility.fixture");

    #[test]
    fn makes_complete_research_delivery_testable_not_implementation_ready() {
        let output = run(FIXTURE).unwrap();
        assert!(output.contains("\"posture\":\"delivery-testable-research\""));
        assert!(output.contains("\"implementation_ready\":false"));
        assert!(output.contains("\"rollback_action\":\"restore-baseline-service\""));
    }

    #[test]
    fn holds_missing_controls_capacity_or_rights() {
        assert!(
            run(&FIXTURE.replace("owner=benefits-delivery-office", "owner=unassigned"))
                .unwrap()
                .contains("held-incomplete-controls")
        );
        assert!(
            run(&FIXTURE.replace("capacity_bps=8000", "capacity_bps=6500"))
                .unwrap()
                .contains("held-capacity")
        );
        assert!(
            run(&FIXTURE.replace("rights_floor_bps=9400", "rights_floor_bps=8500"))
                .unwrap()
                .contains("held-rights-floor")
        );
    }
}
