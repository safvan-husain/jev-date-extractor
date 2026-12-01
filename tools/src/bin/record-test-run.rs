use std::process::ExitCode;

use jev_date_extractor_tools::live_typesafe::{run_benchmark, run_false_positives};
use jev_date_extractor_tools::test_run::{BENCHMARK, FALSE_POSITIVES};

const USAGE: &str = "Usage: record-test-run <name> [benchmark|false-positives]";

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (name, suite) = match args.as_slice() {
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        [name] => (name, None),
        [name, suite] if suite == BENCHMARK || suite == FALSE_POSITIVES => {
            (name, Some(suite.as_str()))
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };

    let recording = Some(name.as_str());
    let (benchmark, false_positives) = match suite {
        Some(BENCHMARK) => (run_benchmark(recording).await, Ok(())),
        Some(FALSE_POSITIVES) => (Ok(()), run_false_positives(recording).await),
        None => tokio::join!(run_benchmark(recording), run_false_positives(recording)),
        _ => unreachable!("validated suite argument"),
    };

    let mut failed = false;
    for (suite, result) in [(BENCHMARK, benchmark), (FALSE_POSITIVES, false_positives)] {
        if let Err(error) = result {
            eprintln!("{suite}: {error}");
            failed = true;
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
