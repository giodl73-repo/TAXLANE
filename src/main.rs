use std::env;
use std::fs;
use std::process::ExitCode;

mod official;

use tribunal::*;

fn run(args: &[String]) -> Result<String, String> {
    let [command, path] = args else {
        return Err(
            "usage: tribunal <analyze|held-pack|official-baseline|official-held-pack|candidate-baseline|candidate-held-pack|level2-baseline|level2-held-pack|program-scenarios|program-realization|program-accounting|program-alternatives|program-incidence|program-delivery|program-adaptive|program-peers|program-held-pack> <fixture.tsv>"
                .into(),
        );
    };
    let input = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    if command == "browser" {
        return browser::evaluate_tsv(&input);
    }
    if !input.contains("# source_id=") || !input.contains("# evidence_label=") {
        return Err("fixture must declare source_id and evidence_label".into());
    }
    if command.starts_with("program-") {
        return tribunal_program::run(command, &input);
    }
    if command.starts_with("candidate-") || command.starts_with("level2-") {
        return tribunal_judgeships::run(command, &input);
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
    const FIXTURE: &str = include_str!("../fixtures/cedar-caseflow.tsv");

    #[test]
    fn reconciles_caseflow_and_reports_resolution() {
        let result = analyze(&parse(FIXTURE).unwrap());
        assert!(result.accounting_reconciles);
        assert_eq!(result.filed, 16_800);
        assert_eq!(result.terminated, 15_150);
        assert_eq!(result.pending_change, 1_650);
    }

    #[test]
    fn preserves_distinct_rights_floors() {
        let result = analyze(&parse(FIXTURE).unwrap());
        assert_eq!(result.counsel_floor_bps, 8_400);
        assert_eq!(result.victim_notice_floor_bps, 7_900);
        assert_eq!(result.longest_detention_days, 41);
        assert_eq!(result.worst_disparity_milli, 1_280);
        assert!(!result.rights_floor_pass);
    }

    #[test]
    fn throughput_does_not_override_rights() {
        let json = analysis_json(&analyze(&parse(FIXTURE).unwrap()));
        assert!(json.contains("\"throughput_alone_is_justice\":false"));
    }

    #[test]
    fn detects_nonreconciling_pending_count() {
        let changed = FIXTURE.replacen("5000\t6200", "5000\t6100", 1);
        assert!(!analyze(&parse(&changed).unwrap()).accounting_reconciles);
    }

    #[test]
    fn held_pack_preserves_judicial_and_taxlane_authority() {
        let pack = held_pack_json(&analyze(&parse(FIXTURE).unwrap()));
        assert!(pack.contains("\"track\":\"JUS\""));
        assert!(pack.contains("\"individual_decision_allowed\":false"));
        assert!(pack.contains("\"public_savings\":null"));
        assert!(pack.contains("\"taxlane_admission_ready\":false"));
    }
}
