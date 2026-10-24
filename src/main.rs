use std::env;
use std::fs;
use std::process::ExitCode;

use lifeline::official;

use lifeline::{analysis_json, analyze, held_pack_json, parse};

fn run(args: &[String]) -> Result<String, String> {
    let [command, path] = args else {
        return Err(
            "usage: lifeline <analyze|held-pack|official-baseline|official-held-pack|candidate-baseline|candidate-held-pack|level2-baseline|level2-held-pack|observation-readiness|observation-held-pack|program-scenarios|program-realization|program-accounting|program-alternatives|program-incidence|program-delivery|program-adaptive|program-peers|program-held-pack> <fixture.tsv>"
                .into(),
        );
    };
    let input = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    if command == "browser" {
        return lifeline::browser::evaluate_tsv(&input);
    }
    if !input.contains("# source_id=") || !input.contains("# evidence_label=") {
        return Err("fixture must declare source_id and evidence_label".into());
    }
    if command.starts_with("program-") {
        return lifeline_program::run(command, &input);
    }
    if command.starts_with("candidate-")
        || command.starts_with("level2-")
        || command.starts_with("observation-")
    {
        return lifeline_calfresh::run(command, &input);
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
