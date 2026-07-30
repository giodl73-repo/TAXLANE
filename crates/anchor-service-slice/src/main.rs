use std::env;
use std::fs;
use std::process::ExitCode;

fn usage() {
    eprintln!("usage: anchor assess <safe-synthetic-fixture>");
}

fn run() -> Result<(), String> {
    let arguments = env::args().skip(1).collect::<Vec<_>>();
    if arguments.len() != 2 || arguments[0] != "assess" {
        usage();
        return Err("invalid arguments".to_owned());
    }
    let input = fs::read_to_string(&arguments[1])
        .map_err(|error| format!("cannot read fixture: {error}"))?;
    let scenario = anchor_service_slice::parse_scenario(&input)
        .map_err(|error| format!("invalid fixture: {error}"))?;
    let assessment = anchor_service_slice::assess(&scenario);
    print!("{}", assessment.to_canonical_json());
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("anchor: {error}");
            ExitCode::from(2)
        }
    }
}
