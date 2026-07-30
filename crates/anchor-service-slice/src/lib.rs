//! One safe-synthetic ANCHOR semantic slice: cohort service-path assessment.
//!
//! The slice is aggregate-only. It does not calculate individual benefits,
//! decide eligibility, interpret medical evidence, or recommend policy.

use std::collections::BTreeMap;
use std::fmt::{Display, Write as _};

pub const INPUT_SCHEMA: &str = "anchor.synthetic-cohort-service-path.v1";
pub const OUTPUT_SCHEMA: &str = "anchor.cohort-service-assessment.v1";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EvidenceState {
    Current,
    Missing,
    Stale,
    NotApplicable,
}

impl EvidenceState {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::Missing => "missing",
            Self::Stale => "stale",
            Self::NotApplicable => "not-applicable",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Observation {
    pub state: EvidenceState,
    pub value: Option<u32>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ComparisonRule {
    AtLeast(u32),
    AtMost(u32),
}

impl ComparisonRule {
    const fn threshold(self) -> u32 {
        match self {
            Self::AtLeast(value) | Self::AtMost(value) => value,
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::AtLeast(_) => "at-least",
            Self::AtMost(_) => "at-most",
        }
    }

    const fn passes(self, value: u32) -> bool {
        match self {
            Self::AtLeast(threshold) => value >= threshold,
            Self::AtMost(threshold) => value <= threshold,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct FacetSpec {
    id: &'static str,
    path: &'static str,
    unit: &'static str,
    rule: ComparisonRule,
}

const FACETS: [FacetSpec; 11] = [
    FacetSpec {
        id: "retirement-replacement",
        path: "retirement.replacement_bps",
        unit: "basis-points",
        rule: ComparisonRule::AtLeast(5_000),
    },
    FacetSpec {
        id: "retirement-notice-access",
        path: "retirement.notice_access_bps",
        unit: "basis-points",
        rule: ComparisonRule::AtLeast(8_500),
    },
    FacetSpec {
        id: "retirement-claim-completion",
        path: "retirement.claim_completion_bps",
        unit: "basis-points",
        rule: ComparisonRule::AtLeast(9_000),
    },
    FacetSpec {
        id: "retirement-decision-time",
        path: "retirement.decision_days",
        unit: "days",
        rule: ComparisonRule::AtMost(60),
    },
    FacetSpec {
        id: "retirement-payment-accuracy",
        path: "retirement.payment_accuracy_bps",
        unit: "basis-points",
        rule: ComparisonRule::AtLeast(9_800),
    },
    FacetSpec {
        id: "retirement-appeal-access",
        path: "retirement.appeal_access_bps",
        unit: "basis-points",
        rule: ComparisonRule::AtLeast(8_000),
    },
    FacetSpec {
        id: "disability-notice-access",
        path: "disability.notice_access_bps",
        unit: "basis-points",
        rule: ComparisonRule::AtLeast(8_500),
    },
    FacetSpec {
        id: "disability-accommodation",
        path: "disability.accommodation_bps",
        unit: "basis-points",
        rule: ComparisonRule::AtLeast(8_500),
    },
    FacetSpec {
        id: "disability-decision-time",
        path: "disability.decision_days",
        unit: "days",
        rule: ComparisonRule::AtMost(120),
    },
    FacetSpec {
        id: "disability-payment-continuity",
        path: "disability.payment_continuity_bps",
        unit: "basis-points",
        rule: ComparisonRule::AtLeast(9_500),
    },
    FacetSpec {
        id: "disability-appeal-access",
        path: "disability.appeal_access_bps",
        unit: "basis-points",
        rule: ComparisonRule::AtLeast(8_000),
    },
];

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CohortScenario {
    pub cohort_id: String,
    pub population: u64,
    pub source_label: String,
    baseline: BTreeMap<&'static str, Observation>,
    alternative: BTreeMap<&'static str, Observation>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FacetPosture {
    Pass,
    Concern,
    Held,
    NotApplicable,
}

impl FacetPosture {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Concern => "concern",
            Self::Held => "held",
            Self::NotApplicable => "not-applicable",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FacetAssessment {
    pub id: &'static str,
    pub evidence_state: EvidenceState,
    pub observed: Option<u32>,
    pub unit: &'static str,
    pub comparison: &'static str,
    pub threshold: u32,
    pub posture: FacetPosture,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScenarioPosture {
    Assessable,
    NeedsAttention,
    Held,
}

impl ScenarioPosture {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Assessable => "assessable",
            Self::NeedsAttention => "needs-attention",
            Self::Held => "held",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScenarioAssessment {
    pub posture: ScenarioPosture,
    pub pass_count: usize,
    pub concern_count: usize,
    pub held_count: usize,
    pub facets: Vec<FacetAssessment>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Comparison {
    pub improved_facets: Vec<&'static str>,
    pub worsened_facets: Vec<&'static str>,
    pub held_resolved_facets: Vec<&'static str>,
    pub baseline_attention_count: usize,
    pub alternative_attention_count: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CohortAssessment {
    pub cohort_id: String,
    pub population: u64,
    pub source_label: String,
    pub baseline: ScenarioAssessment,
    pub alternative: ScenarioAssessment,
    pub comparison: Comparison,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SliceError {
    DuplicateKey(String),
    InvalidLine(usize),
    MissingKey(String),
    InvalidValue { key: String, value: String },
    UnexpectedKey(String),
    WrongSchema(String),
    UnsafeIdentifier(String),
    PopulationOutOfRange,
}

impl Display for SliceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DuplicateKey(key) => write!(formatter, "duplicate key: {key}"),
            Self::InvalidLine(line) => write!(formatter, "invalid line: {line}"),
            Self::MissingKey(key) => write!(formatter, "missing key: {key}"),
            Self::InvalidValue { key, value } => {
                write!(formatter, "invalid value for {key}: {value}")
            }
            Self::UnexpectedKey(key) => write!(formatter, "unexpected key: {key}"),
            Self::WrongSchema(schema) => write!(formatter, "unsupported schema: {schema}"),
            Self::UnsafeIdentifier(value) => write!(formatter, "unsafe identifier: {value}"),
            Self::PopulationOutOfRange => {
                formatter.write_str("population must be between 1 and 1000000000")
            }
        }
    }
}

impl std::error::Error for SliceError {}

fn safe_text(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':' | b'/')
        })
}

fn take(map: &mut BTreeMap<String, String>, key: &str) -> Result<String, SliceError> {
    map.remove(key)
        .ok_or_else(|| SliceError::MissingKey(key.to_owned()))
}

fn parse_observation(key: &str, value: &str, unit: &str) -> Result<Observation, SliceError> {
    let invalid = || SliceError::InvalidValue {
        key: key.to_owned(),
        value: value.to_owned(),
    };
    if value == "missing" {
        return Ok(Observation {
            state: EvidenceState::Missing,
            value: None,
        });
    }
    if value == "not-applicable" {
        return Ok(Observation {
            state: EvidenceState::NotApplicable,
            value: None,
        });
    }
    let (state, raw) = value.split_once(':').ok_or_else(invalid)?;
    let state = match state {
        "current" => EvidenceState::Current,
        "stale" => EvidenceState::Stale,
        _ => return Err(invalid()),
    };
    let parsed = raw.parse::<u32>().map_err(|_| invalid())?;
    if (unit == "basis-points" && parsed > 10_000) || (unit == "days" && parsed > 3_650) {
        return Err(invalid());
    }
    Ok(Observation {
        state,
        value: Some(parsed),
    })
}

/// Parses the closed safe-synthetic fixture format.
///
/// # Errors
///
/// Returns [`SliceError`] when the schema, key set, identifier, population, or
/// observation representation is invalid.
pub fn parse_scenario(input: &str) -> Result<CohortScenario, SliceError> {
    let mut values = BTreeMap::new();
    for (index, raw) in input.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or(SliceError::InvalidLine(index + 1))?;
        let key = key.trim().to_owned();
        let value = value.trim().to_owned();
        if values.insert(key.clone(), value).is_some() {
            return Err(SliceError::DuplicateKey(key));
        }
    }
    let schema = take(&mut values, "schema")?;
    if schema != INPUT_SCHEMA {
        return Err(SliceError::WrongSchema(schema));
    }
    let cohort_id = take(&mut values, "cohort_id")?;
    let source_label = take(&mut values, "source_label")?;
    if !safe_text(&cohort_id) || !safe_text(&source_label) {
        return Err(SliceError::UnsafeIdentifier(format!(
            "{cohort_id}/{source_label}"
        )));
    }
    let population_text = take(&mut values, "population")?;
    let population = population_text
        .parse::<u64>()
        .map_err(|_| SliceError::InvalidValue {
            key: "population".to_owned(),
            value: population_text.clone(),
        })?;
    if !(1..=1_000_000_000).contains(&population) {
        return Err(SliceError::PopulationOutOfRange);
    }
    let mut baseline = BTreeMap::new();
    let mut alternative = BTreeMap::new();
    for spec in FACETS {
        for (prefix, destination) in [
            ("baseline", &mut baseline),
            ("alternative", &mut alternative),
        ] {
            let key = format!("{prefix}.{}", spec.path);
            let raw = take(&mut values, &key)?;
            destination.insert(spec.path, parse_observation(&key, &raw, spec.unit)?);
        }
    }
    if let Some(key) = values.keys().next() {
        return Err(SliceError::UnexpectedKey(key.clone()));
    }
    Ok(CohortScenario {
        cohort_id,
        population,
        source_label,
        baseline,
        alternative,
    })
}

fn assess_scenario(values: &BTreeMap<&'static str, Observation>) -> ScenarioAssessment {
    let facets = FACETS
        .iter()
        .map(|spec| {
            let observation = values[spec.path];
            let posture = match observation.state {
                EvidenceState::Current => {
                    if spec
                        .rule
                        .passes(observation.value.expect("current observation has value"))
                    {
                        FacetPosture::Pass
                    } else {
                        FacetPosture::Concern
                    }
                }
                EvidenceState::Missing | EvidenceState::Stale => FacetPosture::Held,
                EvidenceState::NotApplicable => FacetPosture::NotApplicable,
            };
            FacetAssessment {
                id: spec.id,
                evidence_state: observation.state,
                observed: observation.value,
                unit: spec.unit,
                comparison: spec.rule.name(),
                threshold: spec.rule.threshold(),
                posture,
            }
        })
        .collect::<Vec<_>>();
    let pass_count = facets
        .iter()
        .filter(|facet| facet.posture == FacetPosture::Pass)
        .count();
    let concern_count = facets
        .iter()
        .filter(|facet| facet.posture == FacetPosture::Concern)
        .count();
    let held_count = facets
        .iter()
        .filter(|facet| facet.posture == FacetPosture::Held)
        .count();
    let posture = if held_count > 0 {
        ScenarioPosture::Held
    } else if concern_count > 0 {
        ScenarioPosture::NeedsAttention
    } else {
        ScenarioPosture::Assessable
    };
    ScenarioAssessment {
        posture,
        pass_count,
        concern_count,
        held_count,
        facets,
    }
}

#[must_use]
pub fn assess(scenario: &CohortScenario) -> CohortAssessment {
    let baseline = assess_scenario(&scenario.baseline);
    let alternative = assess_scenario(&scenario.alternative);
    let mut improved_facets = Vec::new();
    let mut worsened_facets = Vec::new();
    let mut held_resolved_facets = Vec::new();
    for (before, after) in baseline.facets.iter().zip(&alternative.facets) {
        let rank = |posture| match posture {
            FacetPosture::Pass | FacetPosture::NotApplicable => 0,
            FacetPosture::Concern => 1,
            FacetPosture::Held => 2,
        };
        if before.posture == FacetPosture::Held
            && matches!(after.posture, FacetPosture::Pass | FacetPosture::Concern)
        {
            held_resolved_facets.push(before.id);
        }
        if rank(after.posture) < rank(before.posture) {
            improved_facets.push(before.id);
        } else if rank(after.posture) > rank(before.posture) {
            worsened_facets.push(before.id);
        }
    }
    let baseline_attention_count = baseline.concern_count + baseline.held_count;
    let alternative_attention_count = alternative.concern_count + alternative.held_count;
    CohortAssessment {
        cohort_id: scenario.cohort_id.clone(),
        population: scenario.population,
        source_label: scenario.source_label.clone(),
        baseline,
        alternative,
        comparison: Comparison {
            improved_facets,
            worsened_facets,
            held_resolved_facets,
            baseline_attention_count,
            alternative_attention_count,
        },
    }
}

fn json_string(output: &mut String, value: &str) {
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            value if value.is_control() => {
                let _ = write!(output, "\\u{:04x}", value as u32);
            }
            value => output.push(value),
        }
    }
    output.push('"');
}

fn write_string_array(output: &mut String, values: &[&str]) {
    output.push('[');
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            output.push(',');
        }
        json_string(output, value);
    }
    output.push(']');
}

fn write_scenario(output: &mut String, scenario: &ScenarioAssessment) {
    let _ = write!(
        output,
        "{{\"posture\":\"{}\",\"pass_count\":{},\"concern_count\":{},\"held_count\":{},\"facets\":[",
        scenario.posture.as_str(),
        scenario.pass_count,
        scenario.concern_count,
        scenario.held_count
    );
    for (index, facet) in scenario.facets.iter().enumerate() {
        if index > 0 {
            output.push(',');
        }
        let _ = write!(
            output,
            "{{\"id\":\"{}\",\"evidence_state\":\"{}\",\"observed\":",
            facet.id,
            facet.evidence_state.as_str()
        );
        if let Some(value) = facet.observed {
            let _ = write!(output, "{value}");
        } else {
            output.push_str("null");
        }
        let _ = write!(
            output,
            ",\"unit\":\"{}\",\"comparison\":\"{}\",\"threshold\":{},\"posture\":\"{}\"}}",
            facet.unit,
            facet.comparison,
            facet.threshold,
            facet.posture.as_str()
        );
    }
    output.push_str("]}");
}

impl CohortAssessment {
    #[must_use]
    pub fn to_canonical_json(&self) -> String {
        let mut output = String::new();
        output.push_str("{\"schema\":");
        json_string(&mut output, OUTPUT_SCHEMA);
        output.push_str(",\"cohort_id\":");
        json_string(&mut output, &self.cohort_id);
        let _ = write!(output, ",\"population\":{}", self.population);
        output.push_str(",\"source_label\":");
        json_string(&mut output, &self.source_label);
        output.push_str(",\"baseline\":");
        write_scenario(&mut output, &self.baseline);
        output.push_str(",\"alternative\":");
        write_scenario(&mut output, &self.alternative);
        output.push_str(",\"comparison\":{");
        output.push_str("\"improved_facets\":");
        write_string_array(&mut output, &self.comparison.improved_facets);
        output.push_str(",\"worsened_facets\":");
        write_string_array(&mut output, &self.comparison.worsened_facets);
        output.push_str(",\"held_resolved_facets\":");
        write_string_array(&mut output, &self.comparison.held_resolved_facets);
        let _ = write!(
            output,
            ",\"baseline_attention_count\":{},\"alternative_attention_count\":{}}}",
            self.comparison.baseline_attention_count, self.comparison.alternative_attention_count
        );
        output.push_str(",\"authority\":{\"individual_decision\":false,\"benefit_calculation\":false,\"policy_recommendation\":false,\"taxlane_action\":false}}\n");
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    const FIXTURE: &str = include_str!("../../../fixtures/synthetic/cohort-service-path.fixture");

    #[test]
    fn synthetic_slice_finds_pain_and_bounded_improvement() {
        let scenario = parse_scenario(FIXTURE).expect("fixture parses");
        let result = assess(&scenario);
        assert_eq!(result.population, 100_000);
        assert_eq!(result.baseline.posture, ScenarioPosture::NeedsAttention);
        assert_eq!(result.baseline.concern_count, 10);
        assert_eq!(result.alternative.concern_count, 1);
        assert_eq!(result.comparison.improved_facets.len(), 9);
        assert_eq!(result.comparison.worsened_facets, Vec::<&str>::new());
        assert_eq!(result.comparison.alternative_attention_count, 1);
    }

    #[test]
    fn missing_and_stale_evidence_hold_without_becoming_zero() {
        let changed = FIXTURE
            .replace(
                "baseline.disability.accommodation_bps=current:7000",
                "baseline.disability.accommodation_bps=missing",
            )
            .replace(
                "alternative.disability.accommodation_bps=current:8800",
                "alternative.disability.accommodation_bps=stale:8800",
            );
        let result = assess(&parse_scenario(&changed).expect("held fixture parses"));
        assert_eq!(result.baseline.posture, ScenarioPosture::Held);
        assert_eq!(result.alternative.posture, ScenarioPosture::Held);
        assert!(
            result
                .baseline
                .facets
                .iter()
                .any(|facet| facet.evidence_state == EvidenceState::Missing
                    && facet.observed.is_none())
        );
    }

    #[test]
    fn retirement_and_disability_paths_remain_distinct() {
        let result = assess(&parse_scenario(FIXTURE).expect("fixture parses"));
        let ids = result
            .baseline
            .facets
            .iter()
            .map(|facet| facet.id)
            .collect::<BTreeSet<_>>();
        assert_eq!(ids.len(), FACETS.len());
        assert!(ids.contains("retirement-notice-access"));
        assert!(ids.contains("disability-notice-access"));
    }

    #[test]
    fn parser_is_closed_and_rejects_person_shaped_extra_fields() {
        let extra = format!("{FIXTURE}person_name=Example Person\n");
        assert!(
            matches!(parse_scenario(&extra), Err(SliceError::UnexpectedKey(key)) if key == "person_name")
        );
    }

    #[test]
    fn canonical_output_is_stable_and_declares_no_authority() {
        let result = assess(&parse_scenario(FIXTURE).expect("fixture parses"));
        let first = result.to_canonical_json();
        let second = result.to_canonical_json();
        assert_eq!(first, second);
        assert!(first.starts_with("{\"schema\":\"anchor.cohort-service-assessment.v1\""));
        assert!(first.contains("\"individual_decision\":false"));
        assert!(first.ends_with('\n'));
    }
}
