//! SEM-004: versioned demographic, economic, and service-demand scenarios.

use std::fmt::Write as _;

use crate::Document;

const SCENARIOS: [&str; 3] = ["baseline", "stress", "recovery"];
const MEASURES: [&str; 4] = [
    "beneficiary-growth-bps",
    "wage-growth-bps",
    "inflation-bps",
    "service-demand-growth-bps",
];

fn keys() -> Vec<String> {
    let mut keys = vec![
        "schema".to_owned(),
        "source_id".to_owned(),
        "baseline_version".to_owned(),
        "successor_version".to_owned(),
        "horizon_years".to_owned(),
    ];
    for scenario in SCENARIOS {
        for measure in MEASURES {
            keys.push(format!("scenario.{scenario}.{measure}"));
        }
    }
    keys
}

/// Compares three versioned aggregate scenarios.
///
/// # Errors
///
/// Rejects unknown fields, invalid versions, out-of-bound measures, or a
/// successor that mutates the baseline identity in place.
pub fn run(input: &str) -> Result<String, String> {
    let doc = Document::parse(input)?;
    let keys = keys();
    let borrowed: Vec<&str> = keys.iter().map(String::as_str).collect();
    doc.exact(&borrowed)?;
    if doc.text("schema")? != "anchor.aggregate-scenarios.v1" {
        return Err("unsupported schema".into());
    }
    let baseline_version = doc.text("baseline_version")?;
    let successor_version = doc.text("successor_version")?;
    if baseline_version == successor_version {
        return Err("successor scenario must have a new immutable version".into());
    }
    let horizon = doc.u64("horizon_years")?;
    if !(1..=100).contains(&horizon) {
        return Err("horizon_years is outside 1..=100".into());
    }
    let mut output = String::new();
    write!(output, "{{\"schema\":\"anchor.scenario-comparison.v1\",\"source_id\":\"{}\",\"baseline_version\":\"{baseline_version}\",\"successor_version\":\"{successor_version}\",\"horizon_years\":{horizon},\"scenarios\":[", doc.text("source_id")?).unwrap();
    for (index, scenario) in SCENARIOS.iter().enumerate() {
        if index > 0 {
            output.push(',');
        }
        let mut values = Vec::new();
        for measure in MEASURES {
            let value = doc.u64(&format!("scenario.{scenario}.{measure}"))?;
            if value > 10_000 {
                return Err(format!(
                    "scenario measure exceeds 10000: {scenario}.{measure}"
                ));
            }
            values.push(value);
        }
        let pressure = i128::from(values[0]) + i128::from(values[2]) + i128::from(values[3])
            - i128::from(values[1]);
        write!(output, "{{\"id\":\"{scenario}\",\"beneficiary_growth_bps\":{},\"wage_growth_bps\":{},\"inflation_bps\":{},\"service_demand_growth_bps\":{},\"illustrative_pressure_index\":{pressure}}}", values[0], values[1], values[2], values[3]).unwrap();
    }
    output.push_str("],\"limits\":{\"projection\":\"illustrative-not-actuarial\",\"probability\":\"not-assigned\"},\"authority\":{\"policy_recommendation\":false,\"benefit_change\":false,\"taxlane_action\":false,\"release\":false}}\n");
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    const FIXTURE: &str = include_str!("../../../fixtures/synthetic/aggregate-scenarios.fixture");

    #[test]
    fn exposes_distinct_baseline_stress_and_recovery_pressure() {
        let output = run(FIXTURE).unwrap();
        assert!(output.contains("\"id\":\"baseline\""));
        assert!(output.contains("\"illustrative_pressure_index\":520"));
        assert!(output.contains("\"illustrative_pressure_index\":970"));
        assert!(output.contains("\"illustrative_pressure_index\":420"));
    }

    #[test]
    fn rejects_in_place_version_mutation_and_unknowns() {
        assert!(
            run(&FIXTURE.replace(
                "successor_version=anchor-scenario-v2",
                "successor_version=anchor-scenario-v1"
            ))
            .is_err()
        );
        assert!(
            run(&format!("{FIXTURE}person_name=Alex\n"))
                .unwrap_err()
                .contains("unknown field")
        );
    }
}
