use std::{env, fs, process};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 || args[1] != "compare" {
        eprintln!("usage: anchor-adequacy compare <fixture>");
        process::exit(2);
    }
    let input = fs::read_to_string(&args[2]).unwrap_or_else(|error| {
        eprintln!("failed to read fixture: {error}");
        process::exit(2);
    });
    match anchor_adequacy_slice::run(&input) {
        Ok(output) => print!("{output}"),
        Err(error) => {
            eprintln!("assessment rejected: {error}");
            process::exit(1);
        }
    }
}
