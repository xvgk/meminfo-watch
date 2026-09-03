mod meminfo;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use meminfo::{format_report, read_meminfo, Pressure};

struct Config {
    warn: f64,
    critical: f64,
    meminfo_path: PathBuf,
}

fn usage() -> &'static str {
    r#"usage: meminfo [--warn PCT] [--critical PCT] [--meminfo PATH]

Reads /proc/meminfo and reports used memory against thresholds.

options:
  --warn PCT       warning threshold, default 90
  --critical PCT   critical threshold, default 95
  --meminfo PATH   meminfo file, default /proc/meminfo
  -h, --help       show this help"#
}

fn parse_threshold(raw: &str, name: &str) -> Result<f64, String> {
    let value: f64 = raw
        .parse()
        .map_err(|_| format!("{name} must be a number"))?;
    if !(0.0..=100.0).contains(&value) {
        return Err(format!("{name} must be between 0 and 100"));
    }
    Ok(value)
}

fn parse_args<I>(mut args: I) -> Result<Option<Config>, String>
where
    I: Iterator<Item = String>,
{
    let mut warn = 90.0;
    let mut critical = 95.0;
    let mut meminfo_path = PathBuf::from("/proc/meminfo");

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--warn" => {
                let raw = args.next().ok_or("--warn needs a value")?;
                warn = parse_threshold(&raw, "--warn")?;
            }
            "--critical" => {
                let raw = args.next().ok_or("--critical needs a value")?;
                critical = parse_threshold(&raw, "--critical")?;
            }
            "--meminfo" => {
                let raw = args.next().ok_or("--meminfo needs a path")?;
                meminfo_path = PathBuf::from(raw);
            }
            "-h" | "--help" => {
                println!("{}", usage());
                return Ok(None);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    if critical < warn {
        return Err("--critical must be greater than or equal to --warn".to_string());
    }

    Ok(Some(Config {
        warn,
        critical,
        meminfo_path,
    }))
}

fn run() -> Result<u8, String> {
    let config = match parse_args(env::args().skip(1))? {
        Some(config) => config,
        None => return Ok(0),
    };
    let info = read_meminfo(&config.meminfo_path)
        .map_err(|err| format!("failed to read {}: {err}", config.meminfo_path.display()))?;
    println!("{}", format_report(&info, config.warn, config.critical));
    Ok(match info.pressure(config.warn, config.critical) {
        Pressure::Ok => 0,
        Pressure::Warn => 1,
        Pressure::Critical => 2,
    })
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}
