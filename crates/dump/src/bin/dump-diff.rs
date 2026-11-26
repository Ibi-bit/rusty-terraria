use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use terraria_dump::diff::{diff, DiffOptions};
use terraria_dump::Dump;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [flag, a, b] if flag == "--dir" => run_dir(Path::new(a), Path::new(b)),
        [a, b] => run_files(Path::new(a), Path::new(b)),
        _ => {
            eprintln!("usage: dump-diff <a.bin> <b.bin>");
            eprintln!("       dump-diff --dir <a-dir> <b-dir>");
            ExitCode::from(2)
        }
    }
}

fn run_files(a: &Path, b: &Path) -> ExitCode {
    match compare_files(a, b) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

fn run_dir(a: &Path, b: &Path) -> ExitCode {
    let names_a = match dump_names(a) {
        Ok(names) => names,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(2);
        }
    };
    let names_b = match dump_names(b) {
        Ok(names) => names,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(2);
        }
    };

    let names: BTreeSet<&String> = names_a.iter().chain(&names_b).collect();
    let mut equal = true;
    for name in names {
        let path_a = a.join(name);
        let path_b = b.join(name);
        match (path_a.exists(), path_b.exists()) {
            (true, true) => match compare_files(&path_a, &path_b) {
                Ok(true) => {}
                Ok(false) => equal = false,
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::from(2);
                }
            },
            (false, true) => {
                println!("missing {name} in {}", a.display());
                equal = false;
            }
            (true, false) => {
                println!("missing {name} in {}", b.display());
                equal = false;
            }
            (false, false) => {}
        }
    }

    if equal {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// Compares two dump files, printing each difference. Returns whether equal.
fn compare_files(a: &Path, b: &Path) -> Result<bool, String> {
    let expected = load(a)?;
    let actual = load(b)?;
    let diffs = diff(&expected, &actual, &DiffOptions::default());
    for d in &diffs {
        println!(
            "tick={} field={} expected={} actual={}",
            d.tick, d.field, d.expected, d.actual
        );
    }
    Ok(diffs.is_empty())
}

fn load(path: &Path) -> Result<Dump, String> {
    let bytes = fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    Dump::decode(&bytes).map_err(|error| format!("{}: {error:?}", path.display()))
}

fn dump_names(dir: &Path) -> Result<Vec<String>, String> {
    let entries = fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("{}: {error}", dir.display()))?;
        let file_name = entry.file_name();
        let Some(name) = file_name.to_str() else {
            continue;
        };
        if name.starts_with("tick-") && name.ends_with(".bin") {
            names.push(name.to_string());
        }
    }
    names.sort();
    Ok(names)
}
