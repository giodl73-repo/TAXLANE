use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Metric {
    value: u64,
    unit: String,
}

#[derive(Debug, PartialEq, Eq)]
struct FloorSnapshot {
    rating_inventory: u64,
    rating_backlog: u64,
    backlog_share_bps: u64,
    issue_accuracy_3_month_bps: u64,
    issue_accuracy_12_month_bps: u64,
    claim_accuracy_3_month_bps: u64,
    claim_accuracy_12_month_bps: u64,
    fully_developed_claim_average_tenths_days: u64,
    non_fully_developed_claim_average_tenths_days: u64,
    ama_direct_days: u64,
    ama_evidence_days: u64,
    ama_hearing_days: u64,
    hearing_direct_gap_days: u64,
    rural_vha_enrollees: u64,
}

fn parse(input: &str) -> Result<BTreeMap<String, Metric>, String> {
    let mut metrics = BTreeMap::new();
    for (index, line) in input.lines().enumerate() {
        let line_number = index + 1;
        if line.is_empty() || line.starts_with('#') || line.starts_with("metric\t") {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != 3 {
            return Err(format!("line {line_number}: expected 3 fields"));
        }
        let value = fields[1]
            .parse::<u64>()
            .map_err(|_| format!("line {line_number}: invalid value"))?;
        if metrics
            .insert(
                fields[0].to_owned(),
                Metric {
                    value,
                    unit: fields[2].to_owned(),
                },
            )
            .is_some()
        {
            return Err(format!("line {line_number}: duplicate metric"));
        }
    }
    Ok(metrics)
}

fn value(metrics: &BTreeMap<String, Metric>, key: &str, unit: &str) -> Result<u64, String> {
    let metric = metrics
        .get(key)
        .ok_or_else(|| format!("missing metric {key}"))?;
    if metric.unit != unit {
        return Err(format!("metric {key} must use {unit}"));
    }
    Ok(metric.value)
}

fn analyze(metrics: &BTreeMap<String, Metric>) -> Result<FloorSnapshot, String> {
    let rating_inventory = value(metrics, "rating_inventory", "claims")?;
    let rating_backlog = value(metrics, "rating_backlog_gt_125_days", "claims")?;
    if rating_inventory == 0 || rating_backlog > rating_inventory {
        return Err("rating backlog must fit within nonzero inventory".into());
    }
    let basis_points = |key| {
        let result = value(metrics, key, "basis_points")?;
        if result > 10_000 {
            return Err(format!("metric {key} exceeds 10000 basis points"));
        }
        Ok(result)
    };
    let ama_direct_days = value(metrics, "ama_direct_average_days_pending", "days")?;
    let ama_evidence_days = value(metrics, "ama_evidence_average_days_pending", "days")?;
    let ama_hearing_days = value(metrics, "ama_hearing_average_days_pending", "days")?;
    if !(ama_direct_days <= ama_evidence_days && ama_evidence_days <= ama_hearing_days) {
        return Err("appeal docket waits must preserve the reported ordering".into());
    }
    Ok(FloorSnapshot {
        rating_inventory,
        rating_backlog,
        backlog_share_bps: rating_backlog * 10_000 / rating_inventory,
        issue_accuracy_3_month_bps: basis_points("issue_accuracy_3_month")?,
        issue_accuracy_12_month_bps: basis_points("issue_accuracy_12_month")?,
        claim_accuracy_3_month_bps: basis_points("claim_accuracy_3_month")?,
        claim_accuracy_12_month_bps: basis_points("claim_accuracy_12_month")?,
        fully_developed_claim_average_tenths_days: value(
            metrics,
            "fully_developed_claim_average_days",
            "tenths_of_days",
        )?,
        non_fully_developed_claim_average_tenths_days: value(
            metrics,
            "non_fully_developed_claim_average_days",
            "tenths_of_days",
        )?,
        ama_direct_days,
        ama_evidence_days,
        ama_hearing_days,
        hearing_direct_gap_days: ama_hearing_days - ama_direct_days,
        rural_vha_enrollees: value(metrics, "rural_and_highly_rural_vha_enrollees", "people")?,
    })
}

fn baseline_json(snapshot: &FloorSnapshot) -> String {
    format!(
        "{{\"schema\":\"covenant.claims-appeals-level2.v1\",\"candidate_id\":\"hr2137_review_every_veterans_claim\",\"as_of_date\":\"2026-07-31\",\"legislative_status\":\"reported_in_house_not_enacted\",\"rating_claims\":{{\"inventory\":{},\"backlog_over_125_days\":{},\"backlog_share_bps\":{},\"issue_accuracy_3_month_bps\":{},\"issue_accuracy_12_month_bps\":{},\"claim_accuracy_3_month_bps\":{},\"claim_accuracy_12_month_bps\":{},\"fully_developed_average_tenths_days\":{},\"non_fully_developed_average_tenths_days\":{}}},\"board_appeals\":{{\"direct_average_days_pending\":{},\"evidence_average_days_pending\":{},\"hearing_average_days_pending\":{},\"hearing_direct_gap_days\":{}}},\"rural_context\":{{\"vha_enrollees\":{},\"reported_share\":\"one third of VHA enrollees\",\"claims_cohort_match\":false}},\"candidate_effect\":null,\"rights_floor_pass\":null,\"rural_floor_pass\":null,\"delivery_floor_pass\":null,\"level2_complete\":false,\"candidate_admitted\":false}}",
        snapshot.rating_inventory,
        snapshot.rating_backlog,
        snapshot.backlog_share_bps,
        snapshot.issue_accuracy_3_month_bps,
        snapshot.issue_accuracy_12_month_bps,
        snapshot.claim_accuracy_3_month_bps,
        snapshot.claim_accuracy_12_month_bps,
        snapshot.fully_developed_claim_average_tenths_days,
        snapshot.non_fully_developed_claim_average_tenths_days,
        snapshot.ama_direct_days,
        snapshot.ama_evidence_days,
        snapshot.ama_hearing_days,
        snapshot.hearing_direct_gap_days,
        snapshot.rural_vha_enrollees
    )
}

fn held_pack_json(snapshot: &FloorSnapshot) -> String {
    format!(
        "{{\"schema\":\"taxlane.lane-evidence-pack-candidate.v1\",\"identity\":{{\"pack_id\":\"covenant:hr2137-level2-floor-snapshot:v1\",\"track\":\"VET\",\"domain_repository\":\"COVENANT\",\"candidate_id\":\"hr2137_review_every_veterans_claim\",\"candidate_name\":\"H.R. 2137 Review Every Veterans Claim Act of 2025\",\"fiscal_owner\":\"TAXLANE\"}},\"scope\":{{\"geography\":\"United States\",\"population_or_network\":\"aggregate VBA rating claims and Board AMA appeals\",\"ownership\":\"VBA BVA Congress\",\"time_basis\":\"public snapshot through 2026-07-27\",\"unit_basis\":\"claims basis points and days\",\"included\":\"rating inventory backlog accuracy processing time and AMA docket wait baselines\",\"excluded\":\"individual claims clinical decisions and unobserved H.R. 2137 effects\"}},\"source_custody\":{{\"source_id\":\"VA-VET-CLAIMS-APPEALS-FLOORS-2026-07-27\",\"publisher\":\"Veterans Benefits Administration Board of Veterans Appeals VHA Office of Rural Health and Congress.gov\",\"source_path_or_url\":\"https://www.benefits.va.gov/reports/detailed_claims_data.asp\",\"vintage\":\"2026-07-27\",\"capture_status\":\"official aggregate snapshot transcribed with cohort boundaries\",\"checksum_or_null\":null}},\"problem\":{{\"baseline_metric\":\"claims accuracy backlog and docket-specific appeal waits\",\"baseline_value_or_null\":{{\"rating_inventory\":{},\"rating_backlog\":{},\"backlog_share_bps\":{},\"claim_accuracy_3_month_bps\":{},\"ama_direct_days\":{},\"ama_evidence_days\":{},\"ama_hearing_days\":{}}},\"affected_population_or_exposure_or_null\":\"aggregate rating claimants and AMA appellants\",\"problem_boundary\":\"current system snapshot not candidate effect\"}},\"intervention\":{{\"mechanism\":\"reported-bill appeal aggregation missed-exam review case management studies and court jurisdiction\",\"implementing_owner\":\"VA BVA and CAVC only if enacted and funded\",\"eligibility_rule\":\"reported H.R. 2137 text\",\"exclusions\":\"no COVENANT adjudication or automated prioritization\",\"existing_treatment_or_programmed_work\":\"current law remains the null because the bill is introduced and not enacted\"}},\"outcomes\":{{\"bounded_marginal_effect_or_null\":null,\"effect_population\":\"veterans and survivors on affected paths\",\"horizon\":\"post-enactment cohort not yet available\",\"uncertainty\":\"no candidate exposure completion or comparison cohort exists\",\"transferability_boundary\":\"baseline trends cannot be attributed to H.R. 2137\"}},\"service_floors\":{{\"access\":\"AMA wait differs by selected docket; hearing exceeds direct by {} days\",\"quality_safety\":\"three-month claim-level accuracy is {} basis points\",\"equity_distribution\":\"{} rural VHA enrollees provide scale but are not a matched VBA claims cohort\",\"adequacy_resilience\":\"{} rating claims exceed 125 days\",\"delivery_feasibility\":\"no enacted implementation appropriation milestones or observed staffing realization\",\"rights_and_safety_pass\":null}},\"costs\":{{\"price_year_or_null\":\"CBO nominal FY2026-FY2035\",\"gross_cost_or_null\":173,\"implementation_cost_or_null\":null,\"maintenance_cost_or_null\":null,\"offsets_or_null\":-145,\"dedicated_receipts_or_null\":null,\"state_local_private_shift_or_null\":\"Medicaid interaction included in CBO score\",\"net_cost_or_null\":28,\"public_savings\":null}},\"fiscal_bridge\":{{\"gross_public_funding_need_or_null\":173,\"delivery_efficiency_public_savings_or_null\":null,\"external_economic_benefit_or_null\":null,\"operator_or_private_revenue_or_null\":null,\"legally_dedicated_public_receipts_or_null\":null,\"collection_and_financing_cost_or_null\":null,\"net_public_fiscal_pressure_or_null\":28,\"revenue_authority\":\"none\",\"demand_and_incidence_basis\":\"official current-system baseline plus prospective CBO score\",\"netting_rule\":\"do not treat statutory pension and Medicaid offset as claims efficiency\"}},\"adaptive_pathways\":{{\"pathway_classes\":\"rights-preserving claims and appeal investment\",\"peer_goal_basis\":null,\"evaluation_horizons\":\"baseline then post-enactment matched cohorts\",\"realization_owner_or_null\":null,\"transition_and_implementation_cost_or_null\":null,\"uncertainty_and_downside\":\"accuracy access due process workforce and burden effects remain unobserved\",\"service_floor_and_distribution_result\":\"held\",\"overlap_and_non_additivity\":\"VBA BVA CAVC TEF Medicaid and pension components remain separate\",\"observation_cadence\":\"weekly claims and periodic appeals after enactment\",\"reopen_triggers\":\"enactment appropriation implementation plan and matched outcome-floor cohorts\",\"current_disposition\":\"held\"}},\"delivery\":{{\"capacity\":\"current workload baselines known; candidate capacity untested\",\"schedule\":null,\"milestones\":null,\"useful_life\":\"CBO ten-year score horizon only\",\"sunset_or_review\":\"refresh status and baseline before any admission review\"}},\"overlap\":{{\"shared_projects\":\"BVA IT TEF CAVC workload\",\"shared_cost_allocation\":\"CBO componentization retained\",\"other_lane_interactions\":\"HLT Medicaid TEF NET\",\"non_additivity_rule\":\"baseline workload and accuracy are not fiscal effects\"}},\"readiness\":{{\"domain_evidence_ready\":true,\"candidate_bounded\":true,\"outcome_ready\":false,\"cost_ready\":true,\"floors_ready\":false,\"delivery_ready\":false,\"overlap_ready\":true,\"taxlane_admission_ready\":false}},\"claim_boundaries\":{{\"domain_finding_allowed\":true,\"candidate_recommendation_allowed\":false,\"clinical_decision_allowed\":false,\"savings_allowed\":false,\"allocation_allowed\":false,\"rate_change_allowed\":false,\"public_release_allowed\":false}}}}",
        snapshot.rating_inventory,
        snapshot.rating_backlog,
        snapshot.backlog_share_bps,
        snapshot.claim_accuracy_3_month_bps,
        snapshot.ama_direct_days,
        snapshot.ama_evidence_days,
        snapshot.ama_hearing_days,
        snapshot.hearing_direct_gap_days,
        snapshot.claim_accuracy_3_month_bps,
        snapshot.rural_vha_enrollees,
        snapshot.rating_backlog
    )
    .replace(
        "the bill is introduced and not enacted",
        "the bill is reported in the House and not enacted",
    )
}

pub(super) fn run(command: &str, input: &str) -> Result<String, String> {
    if !input.contains("# evidence_label=official_claims_appeals_floor_snapshot") {
        return Err("level2 command requires official claims and appeals evidence".into());
    }
    if !input.contains("# legislative_status=reported_in_house_not_enacted") {
        return Err("level2 fixture must preserve the current not-enacted status".into());
    }
    let snapshot = analyze(&parse(input)?)?;
    match command {
        "level2-baseline" => Ok(baseline_json(&snapshot)),
        "level2-held-pack" => Ok(held_pack_json(&snapshot)),
        _ => Err(format!("unknown level2 command: {command}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLOOR_SNAPSHOT: &str =
        include_str!("../../../fixtures/official/va-claims-appeals-floors-2026-07-27.tsv");

    #[test]
    fn computes_backlog_and_docket_gap_without_merging_floors() {
        let snapshot = analyze(&parse(FLOOR_SNAPSHOT).unwrap()).unwrap();
        assert_eq!(snapshot.backlog_share_bps, 1_156);
        assert_eq!(snapshot.hearing_direct_gap_days, 658);
        assert_eq!(snapshot.claim_accuracy_3_month_bps, 8_362);
    }

    #[test]
    fn rural_context_is_not_promoted_to_a_claims_cohort() {
        let baseline = run("level2-baseline", FLOOR_SNAPSHOT).unwrap();
        assert!(baseline.contains("\"vha_enrollees\":3000000"));
        assert!(baseline.contains("\"claims_cohort_match\":false"));
    }

    #[test]
    fn current_baseline_does_not_create_a_candidate_effect() {
        let pack = run("level2-held-pack", FLOOR_SNAPSHOT).unwrap();
        assert!(pack.contains("\"bounded_marginal_effect_or_null\":null"));
        assert!(pack.contains("\"floors_ready\":false"));
        assert!(pack.contains("\"public_savings\":null"));
        assert!(pack.contains("\"taxlane_admission_ready\":false"));
    }

    #[test]
    fn reported_house_status_does_not_become_enactment() {
        let baseline = run("level2-baseline", FLOOR_SNAPSHOT).unwrap();
        let pack = run("level2-held-pack", FLOOR_SNAPSHOT).unwrap();
        assert!(baseline.contains("\"legislative_status\":\"reported_in_house_not_enacted\""));
        assert!(pack.contains("the bill is reported in the House and not enacted"));
        assert!(pack.contains("\"delivery_ready\":false"));
    }

    #[test]
    fn rejects_backlog_larger_than_inventory() {
        let changed = FLOOR_SNAPSHOT.replace("69481\tclaims", "700000\tclaims");
        assert!(run("level2-baseline", &changed).is_err());
    }

    #[test]
    fn held_pack_exposes_every_taxlane_contract_section() {
        let pack = run("level2-held-pack", FLOOR_SNAPSHOT).unwrap();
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
