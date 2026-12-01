use std::collections::BTreeSet;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufReader, Write};
use std::process::ExitCode;

use jev_date_extractor_tools::test_run::{
    BENCHMARK, Call, FALSE_POSITIVES, RESULTS_FILE, Returned, Snapshot, run_directory,
};

const USAGE: &str = "Usage: compare-runs <baseline> <candidate> [--case <key>]";
const SUMMARY_LIMIT: usize = 10;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (baseline, candidate, case) = match args.as_slice() {
        [flag] if flag == "-h" || flag == "--help" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        [baseline, candidate] => (baseline, candidate, None),
        [baseline, candidate, flag, key] if flag == "--case" => {
            (baseline, candidate, Some(key.as_str()))
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };

    if let Err(error) = compare(baseline, candidate, case, &mut io::stdout().lock()) {
        eprintln!("compare-runs: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn compare(
    baseline: &str,
    candidate: &str,
    case: Option<&str>,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let before = read_snapshot(baseline)?;
    let after = read_snapshot(candidate)?;
    match case {
        Some(key) => {
            let old_calls = before.get(key);
            let new_calls = after.get(key);
            if old_calls.is_none() && new_calls.is_none() {
                return Err(format!("case {key:?} was not found in either run").into());
            }
            writeln!(output, "{key}")?;
            write_calls(output, baseline, old_calls)?;
            write_calls(output, candidate, new_calls)?;
        }
        None => write_summary(output, &before, &after)?,
    }
    Ok(())
}

fn read_snapshot(name: &str) -> Result<Snapshot, Box<dyn Error>> {
    let root = run_directory(name)?;
    let mut snapshot = Snapshot::new();
    for suite in [BENCHMARK, FALSE_POSITIVES] {
        let directory = root.join(suite);
        if !directory.try_exists()? {
            continue;
        }
        let path = directory.join(RESULTS_FILE);
        let file = File::open(&path)
            .map_err(|error| format!("could not open {}: {error}", path.display()))?;
        let cases: Snapshot = serde_json::from_reader(BufReader::new(file))
            .map_err(|error| format!("could not read {}: {error}", path.display()))?;
        for (key, calls) in cases {
            if snapshot.insert(key.clone(), calls).is_some() {
                return Err(format!("duplicate case key {key:?} in run {name:?}").into());
            }
        }
    }
    if snapshot.is_empty() {
        return Err(format!("no recorded cases for run {name:?} at {}", root.display()).into());
    }
    Ok(snapshot)
}

fn write_summary(output: &mut impl Write, before: &Snapshot, after: &Snapshot) -> io::Result<()> {
    let keys: BTreeSet<_> = before.keys().chain(after.keys()).collect();
    let (mut unchanged, mut changed, mut added, mut missing) = (0, 0, 0, 0);
    let mut details = Vec::new();

    for key in keys {
        let change = match (before.get(key), after.get(key)) {
            (Some(old), Some(new)) if old == new => {
                unchanged += 1;
                continue;
            }
            (Some(old), Some(new)) => {
                changed += 1;
                format!(
                    "changed ({old_passes}/{old_total} → {new_passes}/{new_total} passed)",
                    old_passes = passes(old),
                    old_total = old.len(),
                    new_passes = passes(new),
                    new_total = new.len()
                )
            }
            (None, Some(_)) => {
                added += 1;
                "added".to_owned()
            }
            (Some(_), None) => {
                missing += 1;
                "missing".to_owned()
            }
            (None, None) => unreachable!("key came from one of the two runs"),
        };
        if details.len() < SUMMARY_LIMIT {
            details.push(format!("{key}: {change}"));
        }
    }

    writeln!(
        output,
        "{unchanged} unchanged, {changed} changed, {added} added, {missing} missing"
    )?;
    for detail in &details {
        writeln!(output, "{detail}")?;
    }
    let omitted = changed + added + missing - details.len();
    if omitted > 0 {
        writeln!(output, "{omitted} more cases omitted")?;
    }
    Ok(())
}

fn passes(calls: &[Call]) -> usize {
    calls.iter().filter(|call| call.passed).count()
}

fn write_calls(output: &mut impl Write, run: &str, calls: Option<&Vec<Call>>) -> io::Result<()> {
    let Some(calls) = calls else {
        return writeln!(output, "{run}: case missing");
    };
    writeln!(output, "{run}: {}/{} passed", passes(calls), calls.len())?;
    for (index, call) in calls.iter().enumerate() {
        let verdict = if call.passed { "pass" } else { "fail" };
        let returned = match &call.returned {
            Returned::Dates(dates) => serde_json::to_string(dates)?,
            Returned::ExtractorError => "extractor error".to_owned(),
        };
        writeln!(output, "  call {}: {verdict}, {returned}", index + 1)?;
    }
    Ok(())
}
