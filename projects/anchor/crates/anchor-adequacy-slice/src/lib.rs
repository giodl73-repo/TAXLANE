//! Bounded safe-synthetic cohort adequacy distribution assessment.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

const SCHEMA: &str = "anchor.synthetic-adequacy-distribution.v1";
const OUTPUT_SCHEMA: &str = "anchor.cohort-adequacy-distribution.v1";
const MAX_INPUT_BYTES: usize = 64 * 1024;
const MAX_COHORTS: usize = 16;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Evidence {
    Current(u16),
    Missing,
    Stale(u16),
    NotApplicable,
}

#[derive(Clone, Copy)]
struct FacetSpec {
    id: &'static str,
    threshold_bps: u16,
}

const FACETS: [FacetSpec; 6] = [
    FacetSpec {
        id: "poverty-protection",
        threshold_bps: 8_000,
    },
    FacetSpec {
        id: "income-replacement",
        threshold_bps: 7_500,
    },
    FacetSpec {
        id: "housing-affordability",
        threshold_bps: 7_000,
    },
    FacetSpec {
        id: "health-cost-protection",
        threshold_bps: 7_000,
    },
    FacetSpec {
        id: "caregiving-support",
        threshold_bps: 6_500,
    },
    FacetSpec {
        id: "longevity-resilience",
        threshold_bps: 7_500,
    },
];

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cohort {
    id: String,
    population: u64,
    baseline: Vec<Evidence>,
    service_only: Vec<Evidence>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Input {
    source_label: String,
    scenario_id: String,
    horizon_years: u16,
    cohorts: Vec<Cohort>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Posture {
    Pass,
    Concern,
    Held,
    NotApplicable,
}

impl Posture {
    const fn label(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Concern => "concern",
            Self::Held => "held",
            Self::NotApplicable => "not-applicable",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct FacetResult {
    evidence: Evidence,
    posture: Posture,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CohortResult {
    id: String,
    population: u64,
    concern_count: usize,
    held_count: usize,
    facets: Vec<FacetResult>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Assessment {
    source_label: String,
    scenario_id: String,
    horizon_years: u16,
    total_population: u64,
    cohorts: Vec<CohortResult>,
    affected_population: Vec<u64>,
    held_population: Vec<u64>,
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn parse_evidence(raw: &str) -> Result<Evidence, String> {
    if raw == "missing" {
        return Ok(Evidence::Missing);
    }
    if raw == "not-applicable" {
        return Ok(Evidence::NotApplicable);
    }
    if let Some(value) = raw.strip_prefix("current:") {
        return parse_bps(value).map(Evidence::Current);
    }
    if let Some(value) = raw.strip_prefix("stale:") {
        return parse_bps(value).map(Evidence::Stale);
    }
    Err(format!("invalid evidence value: {raw}"))
}

fn parse_bps(raw: &str) -> Result<u16, String> {
    let value = raw
        .parse::<u16>()
        .map_err(|_| format!("invalid basis points: {raw}"))?;
    if value > 10_000 {
        return Err(format!("basis points exceed 10000: {raw}"));
    }
    Ok(value)
}

fn take<'a>(map: &'a BTreeMap<String, String>, key: &str) -> Result<&'a str, String> {
    map.get(key)
        .map(String::as_str)
        .ok_or_else(|| format!("missing field: {key}"))
}

/// Parses the deliberately closed, aggregate-only fixture format.
///
/// # Errors
///
/// Returns an error for malformed, unknown, duplicate, out-of-bound, or
/// incomplete fields.
pub fn parse(input: &str) -> Result<Input, String> {
    if input.len() > MAX_INPUT_BYTES {
        return Err("input exceeds 65536 bytes".into());
    }
    let mut fields = BTreeMap::new();
    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("line {} lacks '='", index + 1))?;
        if fields.insert(key.to_owned(), value.to_owned()).is_some() {
            return Err(format!("duplicate field: {key}"));
        }
    }

    if take(&fields, "schema")? != SCHEMA {
        return Err("unsupported schema".into());
    }
    let source_label = take(&fields, "source_label")?.to_owned();
    let scenario_id = take(&fields, "scenario_id")?.to_owned();
    if !valid_id(&source_label) || !valid_id(&scenario_id) {
        return Err("source_label and scenario_id must be bounded lowercase identifiers".into());
    }
    let horizon_years = take(&fields, "horizon_years")?
        .parse::<u16>()
        .map_err(|_| "invalid horizon_years".to_owned())?;
    if !(1..=100).contains(&horizon_years) {
        return Err("horizon_years must be from 1 through 100".into());
    }
    let ids: Vec<&str> = take(&fields, "cohort_ids")?.split(',').collect();
    if ids.len() < 3 || ids.len() > MAX_COHORTS {
        return Err("cohort_ids must contain 3 through 16 cohorts".into());
    }
    let unique: BTreeSet<&str> = ids.iter().copied().collect();
    if unique.len() != ids.len() || ids.iter().any(|id| !valid_id(id)) {
        return Err("cohort identifiers must be unique bounded lowercase identifiers".into());
    }

    let mut expected: BTreeSet<String> = [
        "schema".to_owned(),
        "source_label".to_owned(),
        "scenario_id".to_owned(),
        "horizon_years".to_owned(),
        "cohort_ids".to_owned(),
    ]
    .into_iter()
    .collect();
    let mut cohorts = Vec::with_capacity(ids.len());
    for id in ids {
        let population_key = format!("cohort.{id}.population");
        expected.insert(population_key.clone());
        let population = take(&fields, &population_key)?
            .parse::<u64>()
            .map_err(|_| format!("invalid population for {id}"))?;
        if population == 0 || population > 100_000_000 {
            return Err(format!(
                "population for {id} is outside the aggregate fixture bound"
            ));
        }
        let mut baseline = Vec::with_capacity(FACETS.len());
        let mut service_only = Vec::with_capacity(FACETS.len());
        for facet in FACETS {
            let baseline_key = format!("cohort.{id}.baseline.{}", facet.id);
            let service_key = format!("cohort.{id}.service_only.{}", facet.id);
            expected.insert(baseline_key.clone());
            expected.insert(service_key.clone());
            baseline.push(parse_evidence(take(&fields, &baseline_key)?)?);
            service_only.push(parse_evidence(take(&fields, &service_key)?)?);
        }
        cohorts.push(Cohort {
            id: id.to_owned(),
            population,
            baseline,
            service_only,
        });
    }
    if let Some(unknown) = fields.keys().find(|key| !expected.contains(*key)) {
        return Err(format!("unknown field rejected: {unknown}"));
    }
    Ok(Input {
        source_label,
        scenario_id,
        horizon_years,
        cohorts,
    })
}

fn evaluate(evidence: Evidence, threshold: u16) -> Posture {
    match evidence {
        Evidence::Current(value) if value >= threshold => Posture::Pass,
        Evidence::Current(_) => Posture::Concern,
        Evidence::Missing | Evidence::Stale(_) => Posture::Held,
        Evidence::NotApplicable => Posture::NotApplicable,
    }
}

/// Evaluates all cohorts without creating a composite adequacy score.
///
/// # Errors
///
/// Returns an error if a service-only comparator changes adequacy evidence or
/// aggregate population arithmetic overflows.
pub fn assess(input: &Input) -> Result<Assessment, String> {
    let mut total_population = 0_u64;
    let mut affected_population = vec![0_u64; FACETS.len()];
    let mut held_population = vec![0_u64; FACETS.len()];
    let mut cohorts = Vec::with_capacity(input.cohorts.len());

    for cohort in &input.cohorts {
        if cohort.baseline != cohort.service_only {
            return Err(format!(
                "service-only comparator changed adequacy evidence for cohort {}",
                cohort.id
            ));
        }
        total_population = total_population
            .checked_add(cohort.population)
            .ok_or_else(|| "total population overflow".to_owned())?;
        let mut facets = Vec::with_capacity(FACETS.len());
        let mut concern_count = 0;
        let mut held_count = 0;
        for (index, spec) in FACETS.iter().enumerate() {
            let evidence = cohort.baseline[index];
            let posture = evaluate(evidence, spec.threshold_bps);
            if posture == Posture::Concern {
                concern_count += 1;
                affected_population[index] = affected_population[index]
                    .checked_add(cohort.population)
                    .ok_or_else(|| "affected population overflow".to_owned())?;
            } else if posture == Posture::Held {
                held_count += 1;
                held_population[index] = held_population[index]
                    .checked_add(cohort.population)
                    .ok_or_else(|| "held population overflow".to_owned())?;
            }
            facets.push(FacetResult { evidence, posture });
        }
        cohorts.push(CohortResult {
            id: cohort.id.clone(),
            population: cohort.population,
            concern_count,
            held_count,
            facets,
        });
    }
    Ok(Assessment {
        source_label: input.source_label.clone(),
        scenario_id: input.scenario_id.clone(),
        horizon_years: input.horizon_years,
        total_population,
        cohorts,
        affected_population,
        held_population,
    })
}

fn write_evidence(output: &mut String, evidence: Evidence) {
    match evidence {
        Evidence::Current(value) => write!(
            output,
            "\"evidence_state\":\"current\",\"observed_bps\":{value}"
        )
        .unwrap(),
        Evidence::Stale(value) => write!(
            output,
            "\"evidence_state\":\"stale\",\"observed_bps\":{value}"
        )
        .unwrap(),
        Evidence::Missing => {
            output.push_str("\"evidence_state\":\"missing\",\"observed_bps\":null");
        }
        Evidence::NotApplicable => {
            output.push_str("\"evidence_state\":\"not-applicable\",\"observed_bps\":null");
        }
    }
}

/// Emits canonical JSON in fixture order and fixed facet order.
#[must_use]
pub fn canonical_json(assessment: &Assessment) -> String {
    let mut output = String::new();
    write!(
        output,
        "{{\"schema\":\"{OUTPUT_SCHEMA}\",\"source_label\":\"{}\",\"scenario_id\":\"{}\",\"horizon_years\":{},\"total_population\":{},\"comparator\":\"service-only\",\"adequacy_observations_changed\":0,\"cohorts\":[",
        assessment.source_label, assessment.scenario_id, assessment.horizon_years, assessment.total_population
    )
    .unwrap();
    for (cohort_index, cohort) in assessment.cohorts.iter().enumerate() {
        if cohort_index > 0 {
            output.push(',');
        }
        write!(
            output,
            "{{\"id\":\"{}\",\"population\":{},\"concern_count\":{},\"held_count\":{},\"facets\":[",
            cohort.id, cohort.population, cohort.concern_count, cohort.held_count
        )
        .unwrap();
        for (facet_index, result) in cohort.facets.iter().enumerate() {
            if facet_index > 0 {
                output.push(',');
            }
            let spec = FACETS[facet_index];
            write!(output, "{{\"id\":\"{}\",", spec.id).unwrap();
            write_evidence(&mut output, result.evidence);
            write!(
                output,
                ",\"threshold_bps\":{},\"posture\":\"{}\"}}",
                spec.threshold_bps,
                result.posture.label()
            )
            .unwrap();
        }
        output.push_str("]}");
    }
    output.push_str("],\"facet_distribution\":[");
    for (index, spec) in FACETS.iter().enumerate() {
        if index > 0 {
            output.push(',');
        }
        write!(
            output,
            "{{\"id\":\"{}\",\"affected_population\":{},\"held_population\":{}}}",
            spec.id, assessment.affected_population[index], assessment.held_population[index]
        )
        .unwrap();
    }
    output.push_str("],\"authority\":{\"individual_decision\":false,\"benefit_calculation\":false,\"policy_recommendation\":false,\"fiscal_projection\":false,\"taxlane_action\":false,\"release\":false}}\n");
    output
}

/// Parses, assesses, and serializes one fixture.
///
/// # Errors
///
/// Returns any parsing or assessment error without emitting a partial result.
pub fn run(input: &str) -> Result<String, String> {
    let parsed = parse(input)?;
    let assessment = assess(&parsed)?;
    Ok(canonical_json(&assessment))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str =
        include_str!("../../../fixtures/synthetic/cohort-adequacy-distribution.fixture");

    #[test]
    fn exposes_different_cohort_pain_without_a_composite() {
        let output = run(FIXTURE).unwrap();
        assert!(output.contains("\"total_population\":100000"));
        assert!(output.contains(
            "\"id\":\"near-retirement-renters\",\"population\":40000,\"concern_count\":3"
        ));
        assert!(
            output.contains(
                "\"id\":\"retired-fixed-income\",\"population\":35000,\"concern_count\":4"
            )
        );
        assert!(output.contains(
            "\"id\":\"disabled-worker-caregivers\",\"population\":25000,\"concern_count\":5"
        ));
        assert!(!output.contains("composite_score"));
    }

    #[test]
    fn service_only_comparator_cannot_change_adequacy() {
        let changed = FIXTURE.replacen(
            "cohort.near-retirement-renters.service_only.income-replacement=current:6200",
            "cohort.near-retirement-renters.service_only.income-replacement=current:7600",
            1,
        );
        assert!(
            run(&changed)
                .unwrap_err()
                .contains("service-only comparator changed adequacy")
        );
        assert!(
            run(FIXTURE)
                .unwrap()
                .contains("\"adequacy_observations_changed\":0")
        );
    }

    #[test]
    fn missing_and_stale_evidence_hold_population() {
        let changed = FIXTURE
            .replacen(
                "cohort.retired-fixed-income.baseline.health-cost-protection=current:6400",
                "cohort.retired-fixed-income.baseline.health-cost-protection=missing",
                1,
            )
            .replacen(
                "cohort.retired-fixed-income.service_only.health-cost-protection=current:6400",
                "cohort.retired-fixed-income.service_only.health-cost-protection=missing",
                1,
            );
        let output = run(&changed).unwrap();
        assert!(output.contains("\"id\":\"health-cost-protection\",\"affected_population\":25000,\"held_population\":35000"));
    }

    #[test]
    fn parser_rejects_person_shaped_or_unknown_fields() {
        for field in ["person_name=Alex", "account_id=123", "medical_record=none"] {
            let input = format!("{FIXTURE}{field}\n");
            assert!(
                parse(&input)
                    .unwrap_err()
                    .contains("unknown field rejected")
            );
        }
    }

    #[test]
    fn output_is_deterministic_and_declares_no_authority() {
        let first = run(FIXTURE).unwrap();
        assert_eq!(first, run(FIXTURE).unwrap());
        assert!(first.contains("\"individual_decision\":false"));
        assert!(first.contains("\"fiscal_projection\":false"));
        assert!(first.contains("\"release\":false"));
    }
}
