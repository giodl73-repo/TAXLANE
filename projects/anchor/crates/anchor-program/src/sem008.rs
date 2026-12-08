//! SEM-008: cross-stakeholder benefit, burden, and incidence map.

use std::fmt::Write as _;

use crate::Document;

const GROUPS: [&str; 6] = [
    "retirees",
    "disabled-claimants",
    "workers",
    "caregivers",
    "employers",
    "future-beneficiaries-taxpayers",
];
const FIELDS: [&str; 4] = [
    "population",
    "benefit-change-bps",
    "administrative-burden-change-bps",
    "cost-incidence-millions",
];

fn keys() -> Vec<String> {
    let mut keys = vec![
        "schema".to_owned(),
        "alternative_id".to_owned(),
        "unit".to_owned(),
    ];
    for group in GROUPS {
        for field in FIELDS {
            keys.push(format!("group.{group}.{field}"));
        }
    }
    keys
}

/// Maps distribution without merging people into a composite score.
///
/// # Errors
///
/// Rejects unknown fields, invalid dimensions, zero populations, out-of-bound
/// changes, or cost incidence that does not net to zero.
pub fn run(input: &str) -> Result<String, String> {
    let doc = Document::parse(input)?;
    let keys = keys();
    let borrowed: Vec<&str> = keys.iter().map(String::as_str).collect();
    doc.exact(&borrowed)?;
    if doc.text("schema")? != "anchor.stakeholder-incidence.v1"
        || doc.text("unit")? != "millions-usd"
    {
        return Err("unsupported schema or unit".into());
    }
    let mut incidence_total = 0_i128;
    let mut population_total = 0_u64;
    let mut output = String::new();
    write!(
        output,
        "{{\"schema\":\"anchor.distribution-map.v1\",\"alternative_id\":\"{}\",\"groups\":[",
        doc.text("alternative_id")?
    )
    .unwrap();
    for (index, group) in GROUPS.iter().enumerate() {
        if index > 0 {
            output.push(',');
        }
        let population = doc.u64(&format!("group.{group}.population"))?;
        let benefit = doc.i64(&format!("group.{group}.benefit-change-bps"))?;
        let burden = doc.i64(&format!("group.{group}.administrative-burden-change-bps"))?;
        let incidence = doc.i64(&format!("group.{group}.cost-incidence-millions"))?;
        if population == 0 || benefit.unsigned_abs() > 10_000 || burden.unsigned_abs() > 10_000 {
            return Err(format!("invalid distribution value for {group}"));
        }
        population_total = population_total
            .checked_add(population)
            .ok_or_else(|| "population overflow".to_owned())?;
        incidence_total += i128::from(incidence);
        write!(output, "{{\"id\":\"{group}\",\"population\":{population},\"benefit_change_bps\":{benefit},\"administrative_burden_change_bps\":{burden},\"cost_incidence_millions\":{incidence}}}").unwrap();
    }
    if incidence_total != 0 {
        return Err("cost incidence does not reconcile to zero".into());
    }
    writeln!(output, "],\"population_total\":{population_total},\"cost_incidence_residual_millions\":0,\"aggregation_rule\":\"no-composite-score\",\"authority\":{{\"priority_ranking\":false,\"policy_recommendation\":false,\"taxlane_action\":false,\"release\":false}}}}").unwrap();
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    const FIXTURE: &str = include_str!("../../../fixtures/synthetic/stakeholder-incidence.fixture");

    #[test]
    fn exposes_every_group_and_reconciles_shifted_cost() {
        let output = run(FIXTURE).unwrap();
        for group in GROUPS {
            assert!(output.contains(&format!("\"id\":\"{group}\"")));
        }
        assert!(output.contains("\"cost_incidence_residual_millions\":0"));
        assert!(output.contains("\"aggregation_rule\":\"no-composite-score\""));
    }

    #[test]
    fn rejects_hidden_cost_shift_and_person_input() {
        assert!(
            run(&FIXTURE.replace(
                "group.employers.cost-incidence-millions=2000",
                "group.employers.cost-incidence-millions=2001"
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
