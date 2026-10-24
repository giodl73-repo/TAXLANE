use std::env;
use std::fs;
use std::process::ExitCode;

mod official;

use covenant::*;

fn run(args: &[String]) -> Result<String, String> {
    let [command, path] = args else {
        return Err(
            "usage: covenant <analyze|held-pack|official-baseline|official-held-pack|candidate-baseline|candidate-held-pack|level2-baseline|level2-held-pack|program-scenarios|program-realization|program-accounting|program-alternatives|program-incidence|program-delivery|program-adaptive|program-peers|program-held-pack> <fixture.tsv>"
                .into(),
        );
    };
    let input = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    if command == "browser" {
        return browser::evaluate_tsv(&input);
    }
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
