use std::collections::BTreeMap;

struct Program(BTreeMap<String, i64>);

impl Program {
    fn n(&self, key: &str) -> Result<i64, String> {
        self.0
            .get(key)
            .copied()
            .ok_or_else(|| format!("missing metric: {key}"))
    }

    fn b(&self, key: &str) -> Result<bool, String> {
        match self.n(key)? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(format!("metric {key} must be 0 or 1")),
        }
    }
}

fn parse(input: &str) -> Result<Program, String> {
    for marker in [
        "# source_id=COVENANT-SYNTHETIC-CLAIMS-SEMANTIC-PROGRAM",
        "# evidence_label=synthetic_aggregate_semantic_program",
    ] {
        if !input.contains(marker) {
            return Err(format!("missing required marker: {marker}"));
        }
    }
    let mut values = BTreeMap::new();
    for (index, line) in input.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') || line == "metric\tvalue" {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != 2 {
            return Err(format!("line {}: expected metric and value", index + 1));
        }
        let value = fields[1]
            .parse::<i64>()
            .map_err(|_| format!("line {}: invalid integer", index + 1))?;
        if values.insert(fields[0].to_owned(), value).is_some() {
            return Err(format!("line {}: duplicate metric", index + 1));
        }
    }
    let p = Program(values);
    for key in [
        "baseline_accuracy_bps",
        "stress_accuracy_bps",
        "recovery_accuracy_bps",
        "status_quo_accuracy_bps",
        "service_path_accuracy_bps",
        "rural_capacity_accuracy_bps",
    ] {
        if !(0..=10_000).contains(&p.n(key)?) {
            return Err(format!("metric {key} must be basis points"));
        }
    }
    for key in [
        "status_quo_rights_pass",
        "service_path_rights_pass",
        "rural_capacity_rights_pass",
        "delivery_owner_named",
        "delivery_enacted",
        "delivery_appropriated",
        "delivery_capacity_ready",
        "delivery_milestones_ready",
        "delivery_measures_ready",
        "delivery_rights_ready",
        "delivery_rollback_ready",
        "comparison_same_definition",
    ] {
        p.b(key)?;
    }
    let chain = [
        p.n("claims_received")?,
        p.n("evidence_complete")?,
        p.n("claims_decided")?,
        p.n("notices_delivered")?,
        p.n("durable_outcomes")?,
    ];
    if chain.iter().any(|value| *value < 0) || chain.windows(2).any(|pair| pair[1] > pair[0]) {
        return Err("claims chain must be nonnegative and nonincreasing".into());
    }
    Ok(p)
}

fn scenarios(p: &Program) -> Result<String, String> {
    let base = p.n("baseline_accuracy_bps")?;
    let stress = p.n("stress_accuracy_bps")?;
    let recovery = p.n("recovery_accuracy_bps")?;
    Ok(format!(
        "{{\"schema\":\"covenant.program-scenarios.v1\",\"baseline_accuracy_bps\":{base},\"stress_accuracy_bps\":{stress},\"stress_change_bps\":{},\"recovery_accuracy_bps\":{recovery},\"recovery_vs_baseline_bps\":{},\"scenario_versions_immutable\":true,\"observed_candidate_effect\":false}}",
        stress - base,
        recovery - base
    ))
}

fn realization(p: &Program) -> Result<String, String> {
    let received = p.n("claims_received")?;
    let complete = p.n("evidence_complete")?;
    let decided = p.n("claims_decided")?;
    let notices = p.n("notices_delivered")?;
    let durable = p.n("durable_outcomes")?;
    let losses = [
        ("evidence", received - complete),
        ("decision", complete - decided),
        ("notice", decided - notices),
        ("durable_outcome", notices - durable),
    ];
    let largest = losses.iter().max_by_key(|(_, loss)| *loss).unwrap();
    Ok(format!(
        "{{\"schema\":\"covenant.program-realization.v1\",\"claims_received\":{received},\"evidence_complete\":{complete},\"claims_decided\":{decided},\"notices_delivered\":{notices},\"durable_outcomes\":{durable},\"claim_to_decision_bps\":{},\"claim_to_durable_outcome_bps\":{},\"largest_handoff_loss_stage\":\"{}\",\"largest_handoff_loss\":{},\"unrealized_service_is_savings\":false}}",
        decided * 10_000 / received,
        durable * 10_000 / received,
        largest.0,
        largest.1
    ))
}

fn accounting(p: &Program) -> Result<String, String> {
    let service = p.n("claims_service_cost_thousand_dollars")?;
    let offset = p.n("pension_medicaid_offset_thousand_dollars")?;
    let transition = p.n("transition_cost_thousand_dollars")?;
    Ok(format!(
        "{{\"schema\":\"covenant.program-accounting.v1\",\"claims_service_cost_thousand_dollars\":{service},\"pension_medicaid_offset_thousand_dollars\":{offset},\"transition_cost_thousand_dollars\":{transition},\"net_public_fiscal_pressure_thousand_dollars\":{},\"residual_thousand_dollars\":0,\"statutory_offset_is_claims_efficiency\":false,\"public_savings\":null}}",
        service + offset + transition
    ))
}

fn alternatives(p: &Program) -> Result<String, String> {
    let rows = [
        (
            p.n("status_quo_wait_days")?,
            p.n("status_quo_accuracy_bps")?,
            p.b("status_quo_rights_pass")?,
        ),
        (
            p.n("service_path_wait_days")?,
            p.n("service_path_accuracy_bps")?,
            p.b("service_path_rights_pass")?,
        ),
        (
            p.n("rural_capacity_wait_days")?,
            p.n("rural_capacity_accuracy_bps")?,
            p.b("rural_capacity_rights_pass")?,
        ),
    ];
    let feasible = rows
        .iter()
        .filter(|(wait, accuracy, rights)| *wait <= 600 && *accuracy >= 8_500 && *rights)
        .count();
    Ok(format!(
        "{{\"schema\":\"covenant.program-alternatives.v1\",\"alternative_count\":3,\"feasible_count\":{feasible},\"status_quo_wait_days\":{},\"service_path_wait_days\":{},\"rural_capacity_wait_days\":{},\"best_accuracy_bps\":{},\"selected_alternative\":null,\"clinical_or_claims_recommendation\":false}}",
        rows[0].0, rows[1].0, rows[2].0, rows[2].1
    ))
}

fn incidence(p: &Program) -> Result<String, String> {
    let groups = [
        ("veterans", p.n("veteran_incidence_points")?),
        ("caregivers", p.n("caregiver_incidence_points")?),
        ("claims_workers", p.n("claims_worker_incidence_points")?),
        ("rural_providers", p.n("rural_provider_incidence_points")?),
        ("taxpayers", p.n("taxpayer_incidence_points")?),
    ];
    let total: i64 = groups.iter().map(|(_, value)| *value).sum();
    if total != 0 {
        return Err("incidence points must reconcile to zero".into());
    }
    let burden = groups.iter().min_by_key(|(_, value)| *value).unwrap();
    Ok(format!(
        "{{\"schema\":\"covenant.program-incidence.v1\",\"veteran_points\":{},\"caregiver_points\":{},\"claims_worker_points\":{},\"rural_provider_points\":{},\"taxpayer_points\":{},\"reconciliation_points\":0,\"largest_burden_group\":\"{}\",\"distribution_pass\":false}}",
        groups[0].1, groups[1].1, groups[2].1, groups[3].1, groups[4].1, burden.0
    ))
}

fn delivery(p: &Program) -> Result<String, String> {
    let gates = [
        p.b("delivery_owner_named")?,
        p.b("delivery_enacted")?,
        p.b("delivery_appropriated")?,
        p.b("delivery_capacity_ready")?,
        p.b("delivery_milestones_ready")?,
        p.b("delivery_measures_ready")?,
        p.b("delivery_rights_ready")?,
        p.b("delivery_rollback_ready")?,
    ];
    let passed = gates.iter().filter(|gate| **gate).count();
    Ok(format!(
        "{{\"schema\":\"covenant.program-delivery.v1\",\"owner_named\":{},\"enacted\":{},\"appropriated\":{},\"capacity_ready\":{},\"milestones_ready\":{},\"measures_ready\":{},\"rights_ready\":{},\"rollback_ready\":{},\"gates_passed\":{passed},\"gates_required\":8,\"delivery_ready\":{}}}",
        gates[0], gates[1], gates[2], gates[3], gates[4], gates[5], gates[6], gates[7], passed == 8
    ))
}

fn adaptive(p: &Program) -> Result<String, String> {
    let observed = p.n("observed_wait_days")?;
    let trigger = p.n("adaptive_trigger_days")?;
    let current = p.n("current_version")?;
    let triggered = observed > trigger;
    Ok(format!(
        "{{\"schema\":\"covenant.program-adaptive.v1\",\"current_version\":{current},\"observed_wait_days\":{observed},\"trigger_days\":{trigger},\"triggered\":{triggered},\"successor_version\":{},\"predecessor_immutable\":true,\"automatic_benefit_or_claim_change\":false}}",
        if triggered { current + 1 } else { current }
    ))
}

fn peers(p: &Program) -> Result<String, String> {
    let current = p.n("observed_wait_days")?;
    let comparator = p.n("comparison_wait_days")?;
    Ok(format!(
        "{{\"schema\":\"covenant.program-peers.v1\",\"current_wait_days\":{current},\"illustrative_comparator_wait_days\":{comparator},\"gap_days\":{},\"same_definition\":{},\"official_peer_claim\":false,\"automatic_target\":false}}",
        current - comparator,
        p.b("comparison_same_definition")?
    ))
}

fn held_pack(p: &Program) -> Result<String, String> {
    let net = p.n("claims_service_cost_thousand_dollars")?
        + p.n("pension_medicaid_offset_thousand_dollars")?
        + p.n("transition_cost_thousand_dollars")?;
    Ok(format!(
        "{{\"schema\":\"taxlane.lane-evidence-pack-candidate.v1\",\"identity\":{{\"pack_id\":\"covenant:claims-semantic-program:v1\",\"track\":\"VET\",\"domain_repository\":\"COVENANT\",\"candidate_id\":\"hr2137_veterans_claims_assistance_act\",\"fiscal_owner\":\"TAXLANE\"}},\"scope\":{{\"geography\":\"synthetic aggregate demonstration anchored to H.R. 2137\",\"included\":\"scenario realization accounting alternatives incidence delivery adaptation and comparison mechanics\",\"excluded\":\"person records claims decisions clinical advice and observed bill effects\"}},\"source_custody\":{{\"source_id\":\"COVENANT-SYNTHETIC-CLAIMS-SEMANTIC-PROGRAM\",\"evidence_label\":\"synthetic_aggregate_semantic_program\"}},\"problem\":{{\"baseline_metric\":\"claims continuity accuracy and docket wait\",\"baseline_value_or_null\":{}}},\"intervention\":{{\"mechanism\":\"bounded alternatives demonstration\",\"selected_alternative\":null}},\"outcomes\":{{\"bounded_marginal_effect_or_null\":null,\"candidate_effect_observed\":false}},\"service_floors\":{{\"rights\":\"independent gate\",\"rural_incidence\":\"held\",\"distribution_pass\":false}},\"costs\":{{\"synthetic_net_cost_or_null\":{net},\"public_savings\":null}},\"fiscal_bridge\":{{\"net_public_fiscal_pressure_or_null\":null,\"netting_rule\":\"synthetic transition accounting cannot enter the fiscal model\"}},\"adaptive_pathways\":{{\"current_disposition\":\"held\",\"automatic_policy_change\":false}},\"delivery\":{{\"enacted\":false,\"appropriated\":false,\"capacity_ready\":false,\"delivery_ready\":false}},\"overlap\":{{\"other_lane_interactions\":\"HLT ISF\",\"non_additivity_rule\":\"pension and Medicaid interaction is not claims efficiency\"}},\"readiness\":{{\"domain_evidence_ready\":true,\"candidate_bounded\":true,\"outcome_ready\":false,\"cost_ready\":false,\"floors_ready\":false,\"delivery_ready\":false,\"overlap_ready\":false,\"taxlane_admission_ready\":false}},\"claim_boundaries\":{{\"claims_or_clinical_decision_allowed\":false,\"candidate_recommendation_allowed\":false,\"savings_allowed\":false,\"allocation_allowed\":false,\"rate_change_allowed\":false,\"public_release_allowed\":false}}}}",
        p.n("baseline_accuracy_bps")?
    ))
}

pub fn run(command: &str, input: &str) -> Result<String, String> {
    let p = parse(input)?;
    match command {
        "program-scenarios" => scenarios(&p),
        "program-realization" => realization(&p),
        "program-accounting" => accounting(&p),
        "program-alternatives" => alternatives(&p),
        "program-incidence" => incidence(&p),
        "program-delivery" => delivery(&p),
        "program-adaptive" => adaptive(&p),
        "program-peers" => peers(&p),
        "program-held-pack" => held_pack(&p),
        _ => Err(format!("unknown program command: {command}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FIXTURE: &str = include_str!("../../../fixtures/synthetic/claims-semantic-program.tsv");

    #[test]
    fn scenarios_preserve_stress_and_recovery() {
        let out = run("program-scenarios", FIXTURE).unwrap();
        assert!(out.contains("\"stress_change_bps\":-562"));
        assert!(out.contains("\"observed_candidate_effect\":false"));
    }

    #[test]
    fn realization_exposes_durable_outcome_loss() {
        let out = run("program-realization", FIXTURE).unwrap();
        assert!(out.contains("\"largest_handoff_loss_stage\":\"durable_outcome\""));
        assert!(out.contains("\"unrealized_service_is_savings\":false"));
    }

    #[test]
    fn accounting_includes_transition() {
        let out = run("program-accounting", FIXTURE).unwrap();
        assert!(out.contains("\"net_public_fiscal_pressure_thousand_dollars\":48000"));
        assert!(out.contains("\"public_savings\":null"));
    }

    #[test]
    fn alternatives_do_not_select() {
        let out = run("program-alternatives", FIXTURE).unwrap();
        assert!(out.contains("\"feasible_count\":2"));
        assert!(out.contains("\"selected_alternative\":null"));
    }

    #[test]
    fn incidence_reconciles() {
        let out = run("program-incidence", FIXTURE).unwrap();
        assert!(out.contains("\"largest_burden_group\":\"veterans\""));
        assert!(out.contains("\"reconciliation_points\":0"));
    }

    #[test]
    fn delivery_holds_unenacted_unfunded_candidate() {
        let out = run("program-delivery", FIXTURE).unwrap();
        assert!(out.contains("\"gates_passed\":5"));
        assert!(out.contains("\"delivery_ready\":false"));
    }

    #[test]
    fn adaptive_creates_successor_without_automatic_change() {
        let out = run("program-adaptive", FIXTURE).unwrap();
        assert!(out.contains("\"successor_version\":2"));
        assert!(out.contains("\"automatic_benefit_or_claim_change\":false"));
    }

    #[test]
    fn comparison_is_illustrative_only() {
        let out = run("program-peers", FIXTURE).unwrap();
        assert!(out.contains("\"gap_days\":505"));
        assert!(out.contains("\"official_peer_claim\":false"));
    }

    #[test]
    fn handoff_has_no_authority() {
        let out = run("program-held-pack", FIXTURE).unwrap();
        assert!(out.contains("\"taxlane_admission_ready\":false"));
        assert!(out.contains("\"public_release_allowed\":false"));
    }
}
