#[derive(Debug, Clone, PartialEq, Eq)]
struct Program {
    name: String,
    obligations_millions: u64,
}

#[derive(Debug, PartialEq, Eq)]
struct Baseline {
    programs: usize,
    calculated_total_millions: u64,
    published_total_millions: u64,
    reconciliation_difference_millions: i64,
    largest_program: String,
    largest_program_millions: u64,
    largest_program_share_bps: u64,
    remaining_programs_millions: u64,
}

fn metadata_number(input: &str, key: &str) -> Result<u64, String> {
    let prefix = format!("# {key}=");
    input
        .lines()
        .find_map(|line| line.strip_prefix(&prefix))
        .ok_or_else(|| format!("missing metadata {key}"))?
        .parse::<u64>()
        .map_err(|_| format!("invalid metadata {key}"))
}

fn parse(input: &str) -> Result<Vec<Program>, String> {
    let mut rows = Vec::new();
    for (index, line) in input.lines().enumerate() {
        let line_number = index + 1;
        if line.is_empty() || line.starts_with('#') || line.starts_with("program\t") {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != 2 {
            return Err(format!("line {line_number}: expected 2 fields"));
        }
        let obligations_millions = fields[1]
            .parse::<u64>()
            .map_err(|_| format!("line {line_number}: invalid obligations"))?;
        rows.push(Program {
            name: fields[0].to_owned(),
            obligations_millions,
        });
    }
    if rows.is_empty() {
        return Err("at least one official program is required".into());
    }
    Ok(rows)
}

fn analyze(rows: &[Program], published_total: u64) -> Baseline {
    let calculated_total: u64 = rows.iter().map(|row| row.obligations_millions).sum();
    let largest = rows
        .iter()
        .max_by_key(|row| row.obligations_millions)
        .expect("nonempty official programs");
    Baseline {
        programs: rows.len(),
        calculated_total_millions: calculated_total,
        published_total_millions: published_total,
        reconciliation_difference_millions: calculated_total as i64 - published_total as i64,
        largest_program: largest.name.clone(),
        largest_program_millions: largest.obligations_millions,
        largest_program_share_bps: largest.obligations_millions * 10_000 / calculated_total,
        remaining_programs_millions: calculated_total - largest.obligations_millions,
    }
}

fn baseline_json(result: &Baseline) -> String {
    format!(
        "{{\"schema\":\"covenant.official-program-scale.v1\",\"source_id\":\"VA-VBA-ABR-2025\",\"evidence_label\":\"official_aggregate\",\"programs\":{},\"calculated_total_obligations_millions\":{},\"published_total_obligations_millions\":{},\"reconciliation_difference_millions\":{},\"largest_program\":\"{}\",\"largest_program_obligations_millions\":{},\"largest_program_share_bps\":{},\"remaining_programs_obligations_millions\":{},\"obligations_prove_continuity\":false,\"concentration_proves_overfunding\":false}}",
        result.programs,
        result.calculated_total_millions,
        result.published_total_millions,
        result.reconciliation_difference_millions,
        result.largest_program,
        result.largest_program_millions,
        result.largest_program_share_bps,
        result.remaining_programs_millions
    )
}

fn held_pack_json(result: &Baseline) -> String {
    format!(
        "{{\"schema\":\"taxlane.lane-evidence-pack-candidate.v1\",\"identity\":{{\"pack_id\":\"covenant:va-vba-abr-2025-program-scale:v1\",\"track\":\"VET\",\"domain_repository\":\"COVENANT\",\"candidate_id\":null,\"candidate_name\":null,\"fiscal_owner\":\"TAXLANE\"}},\"scope\":{{\"geography\":\"United States\",\"population_or_network\":\"VBA benefit programs\",\"ownership\":\"Veterans Benefits Administration\",\"time_basis\":\"FY2025\",\"unit_basis\":\"nominal millions of dollars obligated\",\"included\":\"six published benefit-program categories\",\"excluded\":\"VHA NCA individual claims continuity quality need and outcomes\"}},\"source_custody\":{{\"source_id\":\"VA-VBA-ABR-2025\",\"publisher\":\"Veterans Benefits Administration\",\"source_path_or_url\":\"https://www.benefits.va.gov/REPORTS/abr/docs/2025-abr.pdf\",\"vintage\":\"FY2025\",\"capture_status\":\"derived_from_report_page_7\",\"checksum_or_null\":null}},\"problem\":{{\"baseline_metric\":\"VBA program obligation scale and concentration\",\"baseline_value_or_null\":{},\"affected_population_or_exposure_or_null\":null,\"problem_boundary\":\"financial composition only\",\"largest_program_share_bps\":{},\"reconciliation_difference_millions\":{}}},\"intervention\":{{\"mechanism\":null,\"implementing_owner\":null,\"eligibility_rule\":null,\"exclusions\":\"no clinical claims or eligibility decision\",\"existing_treatment_or_programmed_work\":null}},\"outcomes\":{{\"bounded_marginal_effect_or_null\":null,\"effect_population\":\"aggregate VBA portfolio\",\"horizon\":\"one fiscal year\",\"uncertainty\":\"obligations do not measure access continuity or outcomes\",\"transferability_boundary\":\"not total VA spending\"}},\"service_floors\":{{\"access\":null,\"quality_safety\":null,\"equity_distribution\":null,\"adequacy_resilience\":null,\"delivery_feasibility\":null,\"rights_and_safety_pass\":null}},\"costs\":{{\"price_year_or_null\":\"FY2025 nominal\",\"gross_cost_or_null\":null,\"implementation_cost_or_null\":null,\"maintenance_cost_or_null\":null,\"offsets_or_null\":null,\"dedicated_receipts_or_null\":null,\"state_local_private_shift_or_null\":null,\"net_cost_or_null\":null,\"public_savings\":null}},\"fiscal_bridge\":{{\"gross_public_funding_need_or_null\":null,\"delivery_efficiency_public_savings_or_null\":null,\"external_economic_benefit_or_null\":null,\"operator_or_private_revenue_or_null\":null,\"legally_dedicated_public_receipts_or_null\":null,\"collection_and_financing_cost_or_null\":null,\"net_public_fiscal_pressure_or_null\":null,\"revenue_authority\":\"none\",\"demand_and_incidence_basis\":\"not established\",\"netting_rule\":\"reported obligations are context not candidate cost\"}},\"adaptive_pathways\":{{\"pathway_classes\":\"baseline observation only\",\"peer_goal_basis\":null,\"evaluation_horizons\":\"annual\",\"realization_owner_or_null\":null,\"transition_and_implementation_cost_or_null\":null,\"uncertainty_and_downside\":\"service chain unmeasured\",\"service_floor_and_distribution_result\":\"held\",\"overlap_and_non_additivity\":\"VBA only; no VA-wide addition\",\"observation_cadence\":\"annual\",\"reopen_triggers\":\"bounded transition or claims-flow candidate\",\"current_disposition\":\"held\"}},\"delivery\":{{\"capacity\":null,\"schedule\":null,\"milestones\":null,\"useful_life\":null,\"sunset_or_review\":\"refresh with next ABR\"}},\"overlap\":{{\"shared_projects\":null,\"shared_cost_allocation\":null,\"other_lane_interactions\":\"HLT OAS ISF\",\"non_additivity_rule\":\"do not combine with VHA or other VA totals without reconciliation\"}},\"readiness\":{{\"domain_evidence_ready\":true,\"candidate_bounded\":false,\"outcome_ready\":false,\"cost_ready\":false,\"floors_ready\":false,\"delivery_ready\":false,\"overlap_ready\":false,\"taxlane_admission_ready\":false}},\"claim_boundaries\":{{\"domain_finding_allowed\":true,\"candidate_recommendation_allowed\":false,\"clinical_decision_allowed\":false,\"savings_allowed\":false,\"allocation_allowed\":false,\"rate_change_allowed\":false,\"public_release_allowed\":false}}}}",
        result.calculated_total_millions,
        result.largest_program_share_bps,
        result.reconciliation_difference_millions
    )
}

pub fn run(command: &str, input: &str) -> Result<String, String> {
    if !input.contains("# evidence_label=official_aggregate") {
        return Err("official command requires evidence_label=official_aggregate".into());
    }
    let result = analyze(
        &parse(input)?,
        metadata_number(input, "published_total_millions")?,
    );
    match command {
        "official-baseline" => Ok(baseline_json(&result)),
        "official-held-pack" => Ok(held_pack_json(&result)),
        _ => Err(format!("unknown official command: {command}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OFFICIAL: &str = include_str!("../fixtures/official/va-vba-abr-2025-program-scale.tsv");

    #[test]
    fn reconciles_published_program_obligations() {
        let result = analyze(
            &parse(OFFICIAL).unwrap(),
            metadata_number(OFFICIAL, "published_total_millions").unwrap(),
        );
        assert_eq!(result.programs, 6);
        assert_eq!(result.calculated_total_millions, 225_541);
        assert_eq!(result.reconciliation_difference_millions, 0);
        assert_eq!(result.largest_program, "compensation");
        assert_eq!(result.largest_program_millions, 199_720);
        assert_eq!(result.largest_program_share_bps, 8_855);
        assert_eq!(result.remaining_programs_millions, 25_821);
    }

    #[test]
    fn official_pack_does_not_turn_scale_into_savings_or_success() {
        let result = analyze(&parse(OFFICIAL).unwrap(), 225_541);
        let pack = held_pack_json(&result);
        assert!(pack.contains("\"rights_and_safety_pass\":null"));
        assert!(pack.contains("\"public_savings\":null"));
        assert!(pack.contains("\"candidate_id\":null"));
        assert!(pack.contains("\"taxlane_admission_ready\":false"));
    }

    #[test]
    fn detects_published_total_mismatch() {
        let result = analyze(&parse(OFFICIAL).unwrap(), 225_500);
        assert_eq!(result.reconciliation_difference_millions, 41);
    }
}
