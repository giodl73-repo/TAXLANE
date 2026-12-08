use std::env;
use std::fs;
use std::process::ExitCode;

use envoy::*;

fn run(args: &[String]) -> Result<String, String> {
    let [command, path] = args else {
        return Err(
            "usage: envoy <analyze|held-pack|official-baseline|official-held-pack|candidate-baseline|candidate-held-pack|level2-baseline|level2-held-pack|evaluation-readiness|evaluation-held-pack|safeguard-baseline|safeguard-held-pack|outcome-reference|outcome-held-pack|result-chain-audit|result-chain-held-pack|program-scenarios|program-realization|program-accounting|program-alternatives|program-incidence|program-delivery|program-adaptive|program-peers|program-held-pack> <fixture.tsv>"
                .into(),
        );
    };
    let input = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    if command == "regional-browser" {
        return official::regional_explorer(input.trim_end());
    }
    if command == "browser" {
        return browser::evaluate_tsv(&input);
    }
    if !input.contains("# source_id=") || !input.contains("# evidence_label=") {
        return Err("fixture must declare source_id and evidence_label".into());
    }
    if command.starts_with("program-") {
        return envoy_program::run(command, &input);
    }
    if command.starts_with("candidate-")
        || command.starts_with("level2-")
        || command.starts_with("evaluation-")
        || command.starts_with("safeguard-")
        || command.starts_with("outcome-")
        || command.starts_with("result-chain-")
    {
        return envoy_nepal_compact::run(command, &input);
    }
    if command.starts_with("official-") {
        return official::run(command, &input);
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
    const FIXTURE: &str = include_str!("../fixtures/cedar-assistance-realization.tsv");

    #[test]
    fn distinguishes_money_output_and_outcome() {
        let result = analyze(&parse(FIXTURE).unwrap());
        assert_eq!(result.obligated_millions, 150);
        assert_eq!(result.disbursed_millions, 120);
        assert_eq!(result.disbursement_bps, 8_000);
        assert_eq!(result.verified_output_milli, 7_820);
        assert_eq!(result.durable_outcome_milli, 5_635);
    }

    #[test]
    fn identifies_delivery_gap_and_floor_failure() {
        let result = analyze(&parse(FIXTURE).unwrap());
        assert_eq!(result.largest_delivery_gap_portfolio, "governance");
        assert_eq!(result.largest_delivery_gap_millions, 16);
        assert_eq!(result.local_partner_floor_bps, 4_800);
        assert_eq!(result.diversion_risk_ceiling_bps, 1_400);
        assert!(!result.promotion_floor_pass);
    }

    #[test]
    fn do_no_harm_is_independent() {
        let changed = FIXTURE.replacen("600\ttrue", "600\tfalse", 1);
        assert!(!analyze(&parse(&changed).unwrap()).do_no_harm_pass);
    }

    #[test]
    fn rejects_disbursement_above_obligation() {
        let changed = FIXTURE.replacen("60\t54", "60\t61", 1);
        assert!(parse(&changed).is_err());
    }

    #[test]
    fn held_pack_preserves_authority() {
        let pack = held_pack_json(&analyze(&parse(FIXTURE).unwrap()));
        assert!(pack.contains("\"track\":\"INT\""));
        assert!(pack.contains("\"public_savings\":null"));
        assert!(pack.contains("\"operational_or_award_decision_allowed\":false"));
        assert!(pack.contains("\"taxlane_admission_ready\":false"));
    }
}
