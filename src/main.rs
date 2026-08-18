use std::env;
use std::fs;
use std::process::ExitCode;

mod official;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Stage {
    name: String,
    entered: u64,
    completed: u64,
    median_days: u64,
    rural_access_bps: u64,
    continuity_bps: u64,
    appeal: bool,
    clinical_safety: bool,
}

#[cfg(test)]
mod lane_pack_contract_tests {
    use super::*;

    #[test]
    fn held_pack_exposes_every_taxlane_contract_section() {
        let fixture = include_str!("../fixtures/cedar-veteran-continuity.tsv");
        let pack = held_pack_json(&analyze(&parse(fixture).unwrap()));
        for section in [
            "identity",
            "scope",
            "source_custody",
            "problem",
            "intervention",
            "outcomes",
            "service_floors",
            "costs",
            "fiscal_bridge",
            "adaptive_pathways",
            "delivery",
            "overlap",
            "readiness",
            "claim_boundaries",
        ] {
            assert!(
                pack.contains(&format!("\"{section}\":")),
                "missing {section}"
            );
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Analysis {
    stages: usize,
    end_to_end_realization_bps: u64,
    largest_loss_stage: String,
    largest_loss_people: u64,
    longest_median_wait_days: u64,
    rural_access_floor_bps: u64,
    continuity_floor_bps: u64,
    rights_and_safety_pass: bool,
}

fn bool_field(value: &str, line: usize) -> Result<bool, String> {
    match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(format!("line {line}: expected true or false")),
    }
}

fn parse(input: &str) -> Result<Vec<Stage>, String> {
    let mut rows = Vec::new();
    for (index, line) in input.lines().enumerate() {
        let line_number = index + 1;
        if line.is_empty() || line.starts_with('#') || line.starts_with("stage\t") {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != 8 {
            return Err(format!("line {line_number}: expected 8 fields"));
        }
        let number = |field: usize| {
            fields[field]
                .parse::<u64>()
                .map_err(|_| format!("line {line_number}: invalid integer"))
        };
        let stage = Stage {
            name: fields[0].to_owned(),
            entered: number(1)?,
            completed: number(2)?,
            median_days: number(3)?,
            rural_access_bps: number(4)?,
            continuity_bps: number(5)?,
            appeal: bool_field(fields[6], line_number)?,
            clinical_safety: bool_field(fields[7], line_number)?,
        };
        if stage.completed > stage.entered
            || stage.rural_access_bps > 10_000
            || stage.continuity_bps > 10_000
        {
            return Err(format!("line {line_number}: invalid stage bounds"));
        }
        rows.push(stage);
    }
    if rows.is_empty() {
        return Err("at least one stage is required".into());
    }
    for pair in rows.windows(2) {
        if pair[0].completed != pair[1].entered {
            return Err(format!(
                "handoff mismatch: {} completes {}, {} enters {}",
                pair[0].name, pair[0].completed, pair[1].name, pair[1].entered
            ));
        }
    }
    Ok(rows)
}

fn has_custody_metadata(input: &str, key: &str) -> bool {
    let prefix = format!("# {key}=");
    input
        .lines()
        .take_while(|line| line.trim().is_empty() || line.starts_with('#'))
        .filter_map(|line| line.strip_prefix(&prefix))
        .any(|value| !value.trim().is_empty())
}

fn analyze(rows: &[Stage]) -> Analysis {
    let first = &rows[0];
    let last = &rows[rows.len() - 1];
    let largest = rows
        .iter()
        .max_by_key(|row| row.entered - row.completed)
        .expect("nonempty stages");
    Analysis {
        stages: rows.len(),
        end_to_end_realization_bps: last.completed * 10_000 / first.entered,
        largest_loss_stage: largest.name.clone(),
        largest_loss_people: largest.entered - largest.completed,
        longest_median_wait_days: rows.iter().map(|row| row.median_days).max().unwrap_or(0),
        rural_access_floor_bps: rows
            .iter()
            .map(|row| row.rural_access_bps)
            .min()
            .unwrap_or(0),
        continuity_floor_bps: rows.iter().map(|row| row.continuity_bps).min().unwrap_or(0),
        rights_and_safety_pass: rows.iter().all(|row| row.appeal && row.clinical_safety),
    }
}

fn analysis_json(result: &Analysis) -> String {
    format!(
        "{{\"schema\":\"covenant.continuity-chain.v1\",\"stages\":{},\"end_to_end_realization_bps\":{},\"largest_loss_stage\":\"{}\",\"largest_loss_people\":{},\"longest_median_wait_days\":{},\"rural_access_floor_bps\":{},\"continuity_floor_bps\":{},\"rights_and_safety_pass\":{},\"throughput_alone_is_success\":false}}",
        result.stages,
        result.end_to_end_realization_bps,
        result.largest_loss_stage,
        result.largest_loss_people,
        result.longest_median_wait_days,
        result.rural_access_floor_bps,
        result.continuity_floor_bps,
        result.rights_and_safety_pass
    )
}

fn held_pack_json(result: &Analysis) -> String {
    format!(
        "{{\"schema\":\"taxlane.lane-evidence-pack-candidate.v1\",\"identity\":{{\"pack_id\":\"covenant:cedar-veteran-continuity:v1\",\"track\":\"VET\",\"domain_repository\":\"COVENANT\",\"candidate_id\":\"cedar-veteran-continuity\",\"candidate_name\":\"Cedar veteran continuity screen\",\"fiscal_owner\":\"TAXLANE\"}},\"scope\":{{\"geography\":\"synthetic Cedar\",\"population_or_network\":\"aggregate veteran service cohort\",\"ownership\":\"illustrative multi-service\",\"time_basis\":\"annual illustration\",\"unit_basis\":\"people days and basis points\",\"included\":\"handoffs waits rural access continuity appeals safety\",\"excluded\":\"individual claims and clinical decisions\"}},\"source_custody\":{{\"source_id\":\"VA-VBA-ABR-2025\",\"publisher\":\"Veterans Benefits Administration\",\"source_path_or_url\":\"https://www.benefits.va.gov/REPORTS/abr/docs/2025-abr.pdf\",\"vintage\":\"FY2025\",\"capture_status\":\"registry_linked\",\"checksum_or_null\":null}},\"problem\":{{\"baseline_metric\":\"service continuity realization\",\"baseline_value_or_null\":null,\"affected_population_or_exposure_or_null\":null,\"problem_boundary\":\"synthetic aggregate chain\",\"realization_bps\":{},\"largest_loss_people\":{},\"longest_wait_days\":{}}},\"intervention\":{{\"mechanism\":null,\"implementing_owner\":null,\"eligibility_rule\":null,\"exclusions\":\"no clinical or claims decision\",\"existing_treatment_or_programmed_work\":null}},\"outcomes\":{{\"bounded_marginal_effect_or_null\":null,\"effect_population\":\"aggregate veterans\",\"horizon\":\"annual illustration\",\"uncertainty\":\"not estimated\",\"transferability_boundary\":\"synthetic only\"}},\"service_floors\":{{\"access\":\"rural access reported\",\"quality_safety\":\"clinical safety explicit\",\"equity_distribution\":\"not yet evaluated\",\"adequacy_resilience\":\"continuity reported\",\"delivery_feasibility\":\"not yet evaluated\",\"rural_access_bps\":{},\"continuity_bps\":{},\"rights_and_safety_pass\":{}}},\"costs\":{{\"price_year_or_null\":null,\"gross_cost_or_null\":null,\"implementation_cost_or_null\":null,\"maintenance_cost_or_null\":null,\"offsets_or_null\":null,\"dedicated_receipts_or_null\":null,\"state_local_private_shift_or_null\":null,\"net_cost_or_null\":null,\"public_savings\":null}},\"fiscal_bridge\":{{\"gross_public_funding_need_or_null\":null,\"delivery_efficiency_public_savings_or_null\":null,\"external_economic_benefit_or_null\":null,\"operator_or_private_revenue_or_null\":null,\"legally_dedicated_public_receipts_or_null\":null,\"collection_and_financing_cost_or_null\":null,\"net_public_fiscal_pressure_or_null\":null,\"revenue_authority\":\"none\",\"demand_and_incidence_basis\":\"not established\",\"netting_rule\":\"no values admitted\"}},\"adaptive_pathways\":{{\"pathway_classes\":\"service continuity only\",\"peer_goal_basis\":null,\"evaluation_horizons\":\"annual\",\"realization_owner_or_null\":null,\"transition_and_implementation_cost_or_null\":null,\"uncertainty_and_downside\":\"unbounded\",\"service_floor_and_distribution_result\":\"held\",\"overlap_and_non_additivity\":\"not reconciled\",\"observation_cadence\":null,\"reopen_triggers\":\"official bounded candidate\",\"current_disposition\":\"held\"}},\"delivery\":{{\"capacity\":null,\"schedule\":null,\"milestones\":null,\"useful_life\":null,\"sunset_or_review\":\"review before use\"}},\"overlap\":{{\"shared_projects\":null,\"shared_cost_allocation\":null,\"other_lane_interactions\":\"HLT OAS ISF\",\"non_additivity_rule\":\"no automatic addition\"}},\"readiness\":{{\"domain_evidence_ready\":true,\"candidate_bounded\":false,\"outcome_ready\":false,\"cost_ready\":false,\"floors_ready\":false,\"delivery_ready\":false,\"overlap_ready\":false,\"taxlane_admission_ready\":false}},\"claim_boundaries\":{{\"domain_finding_allowed\":true,\"candidate_recommendation_allowed\":false,\"clinical_decision_allowed\":false,\"savings_allowed\":false,\"allocation_allowed\":false,\"rate_change_allowed\":false,\"public_release_allowed\":false}}}}",
        result.end_to_end_realization_bps,
        result.largest_loss_people,
        result.longest_median_wait_days,
        result.rural_access_floor_bps,
        result.continuity_floor_bps,
        result.rights_and_safety_pass
    )
}

fn run(args: &[String]) -> Result<String, String> {
    let [command, path] = args else {
        return Err(
            "usage: covenant <analyze|held-pack|official-baseline|official-held-pack|candidate-baseline|candidate-held-pack|level2-baseline|level2-held-pack|program-scenarios|program-realization|program-accounting|program-alternatives|program-incidence|program-delivery|program-adaptive|program-peers|program-held-pack> <fixture.tsv>"
                .into(),
        );
    };
    let input = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    if !has_custody_metadata(&input, "source_id") || !has_custody_metadata(&input, "evidence_label")
    {
        return Err("fixture must declare source_id and evidence_label".into());
    }
    if command.starts_with("program-") {
        return covenant_program::run(command, &input);
    }
    if command.starts_with("official-") {
        return official::run(command, &input);
    }
    if command.starts_with("candidate-") || command.starts_with("level2-") {
        return covenant_claims::run(command, &input);
    }
    let result = analyze(&parse(&input)?);
    match command.as_str() {
        "analyze" => Ok(analysis_json(&result)),
        "held-pack" => Ok(held_pack_json(&result)),
        _ => Err(format!("unknown command: {command}")),
    }
}

fn main() -> ExitCode {
    match run(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FIXTURE: &str = include_str!("../fixtures/cedar-veteran-continuity.tsv");

    #[test]
    fn preserves_end_to_end_realization() {
        let result = analyze(&parse(FIXTURE).unwrap());
        assert_eq!(result.end_to_end_realization_bps, 6_800);
        assert_eq!(result.largest_loss_stage, "intake");
        assert_eq!(result.largest_loss_people, 1_300);
    }

    #[test]
    fn keeps_access_wait_and_continuity_separate() {
        let result = analyze(&parse(FIXTURE).unwrap());
        assert_eq!(result.longest_median_wait_days, 48);
        assert_eq!(result.rural_access_floor_bps, 7_200);
        assert_eq!(result.continuity_floor_bps, 7_900);
    }

    #[test]
    fn safety_failure_cannot_hide_in_throughput() {
        let changed = FIXTURE.replacen("true\ttrue", "true\tfalse", 1);
        assert!(!analyze(&parse(&changed).unwrap()).rights_and_safety_pass);
    }

    #[test]
    fn rejects_broken_handoff() {
        let changed = FIXTURE.replace("intake\t9200", "intake\t9100");
        assert!(parse(&changed).is_err());
    }

    #[test]
    fn proof_rejects_fixture_without_custody_metadata() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures")
            .join("invalid-metadata.tsv");
        let error = run(&["analyze".to_string(), path.display().to_string()]).unwrap_err();
        assert_eq!(error, "fixture must declare source_id and evidence_label");
    }

    #[test]
    fn custody_metadata_must_be_leading_and_nonempty() {
        assert!(!has_custody_metadata("# source_id=\n", "source_id"));
        assert!(!has_custody_metadata(
            "stage\tentered\n# source_id=late",
            "source_id"
        ));
        assert!(has_custody_metadata(
            "# source_id=VA-VBA-ABR-2025\nstage\tentered",
            "source_id"
        ));
    }

    #[test]
    fn held_pack_preserves_authority() {
        let pack = held_pack_json(&analyze(&parse(FIXTURE).unwrap()));
        assert!(pack.contains("\"track\":\"VET\""));
        assert!(pack.contains("\"public_savings\":null"));
        assert!(pack.contains("\"clinical_decision_allowed\":false"));
        assert!(pack.contains("\"taxlane_admission_ready\":false"));
    }
}
