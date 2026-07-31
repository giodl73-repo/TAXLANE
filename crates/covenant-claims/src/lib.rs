mod level2;

#[derive(Debug, Clone, PartialEq, Eq)]
struct AnnualEffect {
    fiscal_year: u64,
    direct_outlays_millions: i64,
    appropriation_outlays_millions: i64,
}

#[derive(Debug, PartialEq, Eq)]
struct CandidateAnalysis {
    years: usize,
    direct_outlays_millions: i64,
    appropriation_outlays_millions: i64,
    combined_outlays_millions: i64,
    gross_service_cost_millions: i64,
    pension_medicaid_offset_millions: i64,
    first_net_reduction_year: u64,
    peak_annual_cost_year: u64,
    peak_annual_cost_millions: i64,
}

fn metadata_i64(input: &str, key: &str) -> Result<i64, String> {
    let prefix = format!("# {key}=");
    input
        .lines()
        .find_map(|line| line.strip_prefix(&prefix))
        .ok_or_else(|| format!("missing metadata {key}"))?
        .parse::<i64>()
        .map_err(|_| format!("invalid metadata {key}"))
}

fn parse(input: &str) -> Result<Vec<AnnualEffect>, String> {
    let mut rows = Vec::new();
    for (index, line) in input.lines().enumerate() {
        let line_number = index + 1;
        if line.is_empty() || line.starts_with('#') || line.starts_with("fiscal_year\t") {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != 3 {
            return Err(format!("line {line_number}: expected 3 fields"));
        }
        let number = |field: usize| {
            fields[field]
                .parse::<i64>()
                .map_err(|_| format!("line {line_number}: invalid integer"))
        };
        let fiscal_year = fields[0]
            .parse::<u64>()
            .map_err(|_| format!("line {line_number}: invalid fiscal year"))?;
        rows.push(AnnualEffect {
            fiscal_year,
            direct_outlays_millions: number(1)?,
            appropriation_outlays_millions: number(2)?,
        });
    }
    if rows.is_empty() {
        return Err("at least one annual effect is required".into());
    }
    for pair in rows.windows(2) {
        if pair[1].fiscal_year != pair[0].fiscal_year + 1 {
            return Err("fiscal years must be consecutive".into());
        }
    }
    Ok(rows)
}

fn analyze(input: &str, rows: &[AnnualEffect]) -> Result<CandidateAnalysis, String> {
    let direct: i64 = rows.iter().map(|row| row.direct_outlays_millions).sum();
    let appropriation: i64 = rows
        .iter()
        .map(|row| row.appropriation_outlays_millions)
        .sum();
    let expected_direct = metadata_i64(input, "published_direct_outlays_total_millions")?;
    let expected_appropriation =
        metadata_i64(input, "published_appropriation_outlays_total_millions")?;
    if direct != expected_direct || appropriation != expected_appropriation {
        return Err(format!(
            "annual path does not reconcile: direct {direct}/{expected_direct}, appropriation {appropriation}/{expected_appropriation}"
        ));
    }
    let gross = metadata_i64(input, "gross_service_cost_millions")?;
    let offset = metadata_i64(input, "pension_medicaid_offset_millions")?;
    if gross + offset != direct + appropriation {
        return Err("gross service cost and offset do not reconcile to the combined score".into());
    }
    let first_reduction = rows
        .iter()
        .find(|row| row.direct_outlays_millions + row.appropriation_outlays_millions < 0)
        .ok_or_else(|| "annual path has no net-reduction year".to_owned())?;
    let peak = rows
        .iter()
        .max_by_key(|row| row.direct_outlays_millions + row.appropriation_outlays_millions)
        .expect("nonempty rows");
    Ok(CandidateAnalysis {
        years: rows.len(),
        direct_outlays_millions: direct,
        appropriation_outlays_millions: appropriation,
        combined_outlays_millions: direct + appropriation,
        gross_service_cost_millions: gross,
        pension_medicaid_offset_millions: offset,
        first_net_reduction_year: first_reduction.fiscal_year,
        peak_annual_cost_year: peak.fiscal_year,
        peak_annual_cost_millions: peak.direct_outlays_millions
            + peak.appropriation_outlays_millions,
    })
}

fn annual_path_json(rows: &[AnnualEffect]) -> String {
    rows.iter()
        .map(|row| {
            format!(
                "{{\"fiscal_year\":{},\"direct_outlays_millions\":{},\"appropriation_outlays_millions\":{},\"combined_outlays_millions\":{}}}",
                row.fiscal_year,
                row.direct_outlays_millions,
                row.appropriation_outlays_millions,
                row.direct_outlays_millions + row.appropriation_outlays_millions
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn baseline_json(result: &CandidateAnalysis, rows: &[AnnualEffect]) -> String {
    format!(
        "{{\"schema\":\"covenant.claims-policy-candidate.v1\",\"candidate_id\":\"hr2137_review_every_veterans_claim\",\"legislative_status\":\"reported_in_house_not_enacted\",\"score_years\":{},\"gross_service_cost_millions\":{},\"pension_medicaid_offset_millions\":{},\"direct_outlays_millions\":{},\"appropriation_outlays_millions\":{},\"combined_outlays_millions\":{},\"first_net_reduction_year\":{},\"peak_annual_cost_year\":{},\"peak_annual_cost_millions\":{},\"annual_path\":[{}],\"claims_efficiency_savings_proven\":false,\"candidate_admitted\":false}}",
        result.years,
        result.gross_service_cost_millions,
        result.pension_medicaid_offset_millions,
        result.direct_outlays_millions,
        result.appropriation_outlays_millions,
        result.combined_outlays_millions,
        result.first_net_reduction_year,
        result.peak_annual_cost_year,
        result.peak_annual_cost_millions,
        annual_path_json(rows)
    )
}

fn held_pack_json(result: &CandidateAnalysis, rows: &[AnnualEffect]) -> String {
    format!(
        "{{\"schema\":\"taxlane.lane-evidence-pack-candidate.v1\",\"identity\":{{\"pack_id\":\"covenant:hr2137-review-every-veterans-claim:v1\",\"track\":\"VET\",\"domain_repository\":\"COVENANT\",\"candidate_id\":\"hr2137_review_every_veterans_claim\",\"candidate_name\":\"H.R. 2137 Review Every Veterans Claim Act of 2025\",\"fiscal_owner\":\"TAXLANE\"}},\"scope\":{{\"geography\":\"United States\",\"population_or_network\":\"aggregate VA benefits claims and appeals workload\",\"ownership\":\"VA BVA CAVC and Congress\",\"time_basis\":\"FY2026-FY2035 CBO estimate\",\"unit_basis\":\"nominal millions of dollars and full-time-equivalent staff\",\"included\":\"reported bill claims adjudication appeals IT examinations studies court jurisdiction pension and Medicaid interaction\",\"excluded\":\"individual eligibility clinical decisions enacted implementation and observed outcomes\"}},\"source_custody\":{{\"source_id\":\"CBO-HR2137-2025-11-04\",\"publisher\":\"Congressional Budget Office\",\"source_path_or_url\":\"https://www.cbo.gov/publication/61852\",\"vintage\":\"2025-11-04\",\"capture_status\":\"official_tables_1_to_3_transcribed_and_reconciled\",\"checksum_or_null\":null,\"reported_bill_source\":\"https://www.govinfo.gov/app/details/BILLS-119hr2137rh\",\"reported_bill_sha256\":\"8a3ab9dad836076a4ef43870e3c1c1a2f8791a3f443da942ee118d90052df3ec\"}},\"problem\":{{\"baseline_metric\":\"claims and appeals process changes in a reported bill\",\"baseline_value_or_null\":null,\"affected_population_or_exposure_or_null\":\"approximately 200000 appeals filed annually\",\"problem_boundary\":\"official prospective score, not observed VA performance\"}},\"intervention\":{{\"mechanism\":\"appeal aggregation, missed-exam review, case-management changes, studies, and expanded court jurisdiction\",\"implementing_owner\":\"VA BVA and CAVC following enactment and appropriation\",\"eligibility_rule\":\"reported bill text\",\"exclusions\":\"no automated or individual adjudication by COVENANT\",\"existing_treatment_or_programmed_work\":\"current law is the null path; the bill is reported in the House but not enacted\",\"staffing_context\":\"20 BVA attorneys and 9 claims processors annually, plus 10 CAVC attorneys\"}},\"outcomes\":{{\"bounded_marginal_effect_or_null\":null,\"effect_population\":\"veterans and survivors using affected claims and appeals paths\",\"horizon\":\"FY2026-FY2035\",\"uncertainty\":\"CBO costs depend on the extent BVA uses aggregation; timeliness, accuracy, appeal, and burden effects are not scored\",\"transferability_boundary\":\"reported H.R. 2137 only\"}},\"service_floors\":{{\"access\":\"missed-exam sole-denial protection identified but not evaluated\",\"quality_safety\":\"claims accuracy and disability-determination quality unmeasured\",\"equity_distribution\":\"pension-recipient, Medicaid, rural, disabled-veteran, survivor, and caregiver incidence unmeasured\",\"adequacy_resilience\":\"backlog and appeal stress results absent\",\"delivery_feasibility\":\"staffing quantities identified; implementation plan and capacity test absent\",\"rights_and_safety_pass\":null}},\"costs\":{{\"price_year_or_null\":\"CBO nominal FY2026-FY2035\",\"gross_cost_or_null\":{},\"implementation_cost_or_null\":null,\"maintenance_cost_or_null\":null,\"offsets_or_null\":{},\"dedicated_receipts_or_null\":null,\"state_local_private_shift_or_null\":\"Medicaid interaction is included in the CBO direct-spending offset\",\"net_cost_or_null\":{},\"public_savings\":null,\"annual_path\":[{}]}},\"fiscal_bridge\":{{\"gross_public_funding_need_or_null\":{},\"delivery_efficiency_public_savings_or_null\":null,\"external_economic_benefit_or_null\":null,\"operator_or_private_revenue_or_null\":null,\"legally_dedicated_public_receipts_or_null\":null,\"collection_and_financing_cost_or_null\":null,\"net_public_fiscal_pressure_or_null\":{},\"revenue_authority\":\"none\",\"demand_and_incidence_basis\":\"CBO reported-bill estimate\",\"netting_rule\":\"do not label the pension and Medicaid offset as claims-processing efficiency\"}},\"adaptive_pathways\":{{\"pathway_classes\":\"claims-rights investment plus distinct statutory benefit offset\",\"peer_goal_basis\":null,\"evaluation_horizons\":\"annual FY2026-FY2035\",\"realization_owner_or_null\":\"VA BVA and CAVC if enacted and funded\",\"transition_and_implementation_cost_or_null\":null,\"uncertainty_and_downside\":\"aggregation use, claims delay, accuracy, appeal burden, and beneficiary incidence remain unmeasured\",\"service_floor_and_distribution_result\":\"held\",\"overlap_and_non_additivity\":\"TEF, pension, Medicaid, and court effects are componentized\",\"observation_cadence\":\"annual after enactment\",\"reopen_triggers\":\"enactment, appropriation, implementation plan, and reviewed floor evidence\",\"current_disposition\":\"held\"}},\"delivery\":{{\"capacity\":\"29 VA/BVA FTE and 10 CAVC attorneys identified by CBO; system capacity not tested\",\"schedule\":\"CBO assumes enactment near FY2026 start\",\"milestones\":null,\"useful_life\":\"ten-year score horizon\",\"sunset_or_review\":\"recheck legislative status and rescore if text changes\"}},\"overlap\":{{\"shared_projects\":\"BVA IT, TEF-supported activities, CAVC workload\",\"shared_cost_allocation\":\"CBO splits direct and appropriation outlays\",\"other_lane_interactions\":\"HLT Medicaid, TEF, and NET\",\"non_additivity_rule\":\"the -145 million offset is already inside the -108 million direct total and cannot be added again\"}},\"readiness\":{{\"domain_evidence_ready\":true,\"candidate_bounded\":true,\"outcome_ready\":false,\"cost_ready\":true,\"floors_ready\":false,\"delivery_ready\":false,\"overlap_ready\":true,\"taxlane_admission_ready\":false}},\"claim_boundaries\":{{\"domain_finding_allowed\":true,\"candidate_recommendation_allowed\":false,\"clinical_decision_allowed\":false,\"savings_allowed\":false,\"allocation_allowed\":false,\"rate_change_allowed\":false,\"public_release_allowed\":false}}}}",
        result.gross_service_cost_millions,
        result.pension_medicaid_offset_millions,
        result.combined_outlays_millions,
        annual_path_json(rows),
        result.gross_service_cost_millions,
        result.combined_outlays_millions
    )
}

pub fn run(command: &str, input: &str) -> Result<String, String> {
    if command.starts_with("level2-") {
        return level2::run(command, input);
    }
    if !input.contains("# evidence_label=official_legislative_cost_estimate") {
        return Err(
            "candidate command requires official legislative cost-estimate evidence".into(),
        );
    }
    if !input.contains("# legislative_status=reported_in_house_not_enacted") {
        return Err("candidate fixture must preserve reported, not-enacted status".into());
    }
    let rows = parse(input)?;
    let result = analyze(input, &rows)?;
    match command {
        "candidate-baseline" => Ok(baseline_json(&result, &rows)),
        "candidate-held-pack" => Ok(held_pack_json(&result, &rows)),
        _ => Err(format!("unknown candidate command: {command}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CANDIDATE: &str =
        include_str!("../../../fixtures/official/cbo-hr2137-2025-cost-estimate.tsv");

    #[test]
    fn reconciles_the_annual_cbo_path() {
        let rows = parse(CANDIDATE).unwrap();
        let result = analyze(CANDIDATE, &rows).unwrap();
        assert_eq!(result.years, 10);
        assert_eq!(result.direct_outlays_millions, -108);
        assert_eq!(result.appropriation_outlays_millions, 136);
        assert_eq!(result.combined_outlays_millions, 28);
        assert_eq!(result.peak_annual_cost_millions, 49);
        assert_eq!(result.first_net_reduction_year, 2032);
    }

    #[test]
    fn separates_service_cost_from_the_pension_medicaid_offset() {
        let result = analyze(CANDIDATE, &parse(CANDIDATE).unwrap()).unwrap();
        assert_eq!(result.gross_service_cost_millions, 173);
        assert_eq!(result.pension_medicaid_offset_millions, -145);
        assert_eq!(
            result.gross_service_cost_millions + result.pension_medicaid_offset_millions,
            28
        );
    }

    #[test]
    fn held_pack_is_bounded_but_not_admitted() {
        let pack = run("candidate-held-pack", CANDIDATE).unwrap();
        assert!(pack.contains("\"candidate_bounded\":true"));
        assert!(pack.contains("\"cost_ready\":true"));
        assert!(pack.contains("\"outcome_ready\":false"));
        assert!(pack.contains("\"floors_ready\":false"));
        assert!(pack.contains("\"taxlane_admission_ready\":false"));
        assert!(pack.contains("\"public_savings\":null"));
    }

    #[test]
    fn rejects_a_nonreconciling_annual_path() {
        let changed = CANDIDATE.replace("2035\t-5\t9", "2035\t-4\t9");
        assert!(run("candidate-baseline", &changed).is_err());
    }

    #[test]
    fn pack_exposes_every_taxlane_contract_section() {
        let pack = run("candidate-held-pack", CANDIDATE).unwrap();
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
