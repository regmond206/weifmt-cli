use std::env;
use std::process::ExitCode;
use wei_formatter::{format_wei_with, parse_wei};

const HELP: &str = r#"weifmt - format wei as an exact ether string

Usage:
  weifmt [OPTIONS] <WEI>

Options:
  --keep-trailing   Keep all 18 decimal places
  --suffix <TEXT>   Append text after the number
  -h, --help        Print this help
  -V, --version     Print the version
"#;

struct Options {
    keep_trailing: bool,
    suffix: Option<String>,
    wei: String,
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        print!("{HELP}");
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|arg| arg == "-V" || arg == "--version") {
        println!("weifmt {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    match parse_args(&args) {
        Ok(options) => run(options),
        Err(message) => {
            eprintln!("error: {message}");
            eprintln!("try 'weifmt --help' for usage");
            ExitCode::from(2)
        }
    }
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut keep_trailing = false;
    let mut suffix = None;
    let mut wei = None;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--keep-trailing" => keep_trailing = true,
            "--suffix" => {
                index += 1;
                let value = args.get(index).ok_or("--suffix needs a value")?;
                suffix = Some(value.clone());
            }
            arg if arg.starts_with('-') => {
                return Err(format!("unknown option {arg}"));
            }
            arg => {
                if wei.is_some() {
                    return Err("provide exactly one wei amount".to_string());
                }
                wei = Some(arg.to_string());
            }
        }
        index += 1;
    }

    let wei = wei.ok_or("missing wei amount")?;
    Ok(Options { keep_trailing, suffix, wei })
}

fn run(options: Options) -> ExitCode {
    let wei = match parse_wei(&options.wei) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(2);
        }
    };

    let mut output = format_wei_with(wei, !options.keep_trailing);
    if let Some(suffix) = options.suffix {
        output.push_str(&suffix);
    }
    println!("{output}");
    ExitCode::SUCCESS
}
