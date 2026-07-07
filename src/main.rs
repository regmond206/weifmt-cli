use std::env;
use std::process::ExitCode;
use wei_formatter::{format_wei, parse_wei};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 1 {
        eprintln!("usage: weifmt <WEI>");
        return ExitCode::from(2);
    }

    match parse_wei(&args[0]) {
        Ok(wei) => {
            println!("{}", format_wei(wei));
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}
