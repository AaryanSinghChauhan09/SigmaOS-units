#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! sigmaos-units — physical unit conversion.
//!
//! usage: sigmaos-units <value> <from> <to>
//!        sigmaos-units convert <value> <from> <to>
//!        sigmaos-units list [dimension]
//!        sigmaos-units search <unit-or-dimension>
//!
//! Examples:
//!   sigmaos-units 100 F C
//!   sigmaos-units convert 1 GiB MB
//!   sigmaos-units 60 mph km/h
//!   sigmaos-units list temperature

use std::env;
use std::process::ExitCode;

use sigmaos_units::{convert, lookup, parse_quantity, units, Dimension, UnitError};

const USAGE: &str = "usage: sigmaos-units <value> <from> <to>\n\
         \x20      sigmaos-units convert <value> <from> <to>\n\
         \x20      sigmaos-units list [dimension]\n\
         \x20      sigmaos-units search <unit-or-dimension>\n\
         \n\
         supported dimensions: length mass temperature data time speed\n\
         \x20pressure energy angle";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn fail(e: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-units: {e}");
    ExitCode::FAILURE
}

fn dim_from(s: &str) -> Option<Dimension> {
    match s.to_lowercase().as_str() {
        "length" => Some(Dimension::Length),
        "mass" => Some(Dimension::Mass),
        "temperature" | "temp" => Some(Dimension::Temperature),
        "data" | "storage" => Some(Dimension::Data),
        "time" => Some(Dimension::Time),
        "speed" | "velocity" => Some(Dimension::Speed),
        "pressure" => Some(Dimension::Pressure),
        "energy" => Some(Dimension::Energy),
        "angle" => Some(Dimension::Angle),
        _ => None,
    }
}

fn fmt_num(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{v:.0}")
    } else {
        let s = format!("{v:.10}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    if !matches!(args[0].as_str(), "list" | "search" | "convert") && args.len() < 3 {
        usage();
    }
    let result = run(&args);
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => fail(e),
    }
}

fn run(args: &[String]) -> Result<(), String> {
    match args[0].as_str() {
        "list" => {
            let filter = args.get(1).and_then(|d| dim_from(d));
            let mut last_dim: Option<Dimension> = None;
            for u in units() {
                if let Some(f) = filter {
                    if u.dimension != f {
                        continue;
                    }
                }
                if last_dim != Some(u.dimension) {
                    if last_dim.is_some() {
                        println!();
                    }
                    println!("{}:", u.dimension.name());
                    last_dim = Some(u.dimension);
                }
                let aliases: Vec<&str> = u.aliases.iter().take(4).copied().collect();
                println!("  {:<10} {}", u.name, aliases.join(", "));
            }
            Ok(())
        }
        "search" => {
            let q = args
                .get(1)
                .ok_or("search requires a unit or dimension name")?;
            if dim_from(q).is_some() {
                return run(&["list".into(), q.clone()]);
            }
            let norm = q.trim().to_lowercase();
            for u in units() {
                if u.name.eq_ignore_ascii_case(&norm)
                    || u.aliases.iter().any(|a| a.eq_ignore_ascii_case(&norm))
                {
                    println!(
                        "{} ({}) = base via {:?}",
                        u.name,
                        u.dimension.name(),
                        u.aliases.first().copied().unwrap_or("")
                    );
                }
            }
            // verify lookup worked
            lookup(q).map_err(|e| e.to_string())?;
            Ok(())
        }
        "convert" => convert_cmd(&args[1..]),
        _ => {
            // Bare form: `sigmaos-units <value> <from> <to>` — join leading
            // args that parse as part of the quantity.
            if args.len() < 3 {
                return Err("expected <value> <from> <to>".into());
            }
            // value may be "5" and unit may be multi-word ("meters per second"):
            // try splitting from the right: last two tokens are from/to only
            // when from is single-token; simplest robust form: value = args[0],
            // from = args[1], to = args[2..].join(" ").
            let value: f64 = args[0]
                .parse()
                .map_err(|_| UnitError::BadValue(args[0].clone()).to_string())?;
            let from = args[1].clone();
            let to = args[2..].join(" ");
            convert_cmd(&[value.to_string(), from, to])
        }
    }
}

fn convert_cmd(args: &[String]) -> Result<(), String> {
    // Two accepted forms:
    //   convert <value> <from> <to>
    //   convert "<value> <from>" <to>
    let (value, from, to) = match args.len() {
        3 => {
            let v: f64 = args[0]
                .parse()
                .map_err(|_| UnitError::BadValue(args[0].clone()).to_string())?;
            (v, args[1].clone(), args[2].clone())
        }
        2 => {
            let (v, u) = parse_quantity(&args[0]).map_err(|e| e.to_string())?;
            (v, u, args[1].clone())
        }
        _ => return Err("convert requires <value> <from> <to>".into()),
    };
    let result = convert(value, &from, &to).map_err(|e| e.to_string())?;
    let fname = lookup(&from).map_err(|e| e.to_string())?.name;
    let tname = lookup(&to).map_err(|e| e.to_string())?.name;
    println!(
        "{} {} = {} {}",
        fmt_num(value),
        fname,
        fmt_num(result),
        tname
    );
    Ok(())
}
