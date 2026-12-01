use std::collections::BTreeSet;
use std::fs;
use std::sync::OnceLock;

use jev_date_extractor::{DateMention, extract_dates};
use serde::Deserialize;
use time::{Date, Month};
use typesafe_sdk::TypeSafeClient;

use crate::test_run::{
    BENCHMARK, Call, FALSE_POSITIVES, RESULTS_FILE, Returned, Snapshot, run_directory,
};

const ATTEMPTS: usize = 2;

#[derive(Deserialize)]
struct Case {
    key: String,
    messages: Vec<String>,
    expected: Vec<String>,
}

pub async fn run_benchmark(recording: Option<&str>) -> Result<(), String> {
    run_cases(
        BENCHMARK,
        include_str!("../tests/fixtures/benchmark.json"),
        recording,
    )
    .await
}

pub async fn run_false_positives(recording: Option<&str>) -> Result<(), String> {
    run_cases(
        FALSE_POSITIVES,
        include_str!("../tests/fixtures/false_positives.json"),
        recording,
    )
    .await
}

async fn run_cases(suite: &str, fixture: &str, recording: Option<&str>) -> Result<(), String> {
    let cases: Vec<Case> = serde_json::from_str(fixture).expect("valid date extraction fixtures");
    assert!(!cases.is_empty());
    let mut keys = BTreeSet::new();
    for case in &cases {
        assert!(!case.key.is_empty(), "empty {suite} case key");
        assert!(
            keys.insert(&case.key),
            "duplicate {suite} case key: {}",
            case.key
        );
    }
    if recording.is_none() && std::env::var("RUN_LIVE_TYPESAFE_TESTS").as_deref() != Ok("1") {
        eprintln!("Skipped live TypeSafe calls. Set RUN_LIVE_TYPESAFE_TESTS=1 to enable them.");
        return Ok(());
    }

    let root = recording
        .map(run_directory)
        .transpose()
        .map_err(|error| error.to_string())?;

    static CLIENT: OnceLock<TypeSafeClient> = OnceLock::new();
    let client = CLIENT.get_or_init(|| {
        dotenvy::dotenv().ok();
        TypeSafeClient::from_env().expect("Configure TypeSafe for the live test")
    });
    let directory = if let Some(root) = root {
        fs::create_dir_all(&root)
            .map_err(|error| format!("create test run directory {}: {error}", root.display()))?;
        let directory = root.join(suite);
        fs::create_dir(&directory).map_err(|error| {
            format!(
                "reserve {}: {error}. Use a fresh run name.",
                directory.display()
            )
        })?;
        Some(directory)
    } else {
        None
    };
    let mut snapshot = Snapshot::new();
    let today = Date::from_calendar_date(2026, Month::November, 30).unwrap();
    let mut failures = Vec::new();

    for attempt in 1..=ATTEMPTS {
        for case in &cases {
            let messages: Vec<_> = case.messages.iter().map(String::as_str).collect();
            let call = match extract_dates(client, &messages, today).await {
                Ok(mentions) => {
                    let actual: Vec<_> = mentions
                        .unwrap_or_default()
                        .into_iter()
                        .map(|mention| match mention {
                            DateMention::Valid(date) => date.to_string(),
                            DateMention::Invalid(text) => text,
                        })
                        .collect();
                    let passed = actual == case.expected;
                    if !passed {
                        failures.push(format!(
                            "Run {attempt}, {messages:?}: expected {:?}, got {actual:?}",
                            case.expected
                        ));
                    }
                    Call {
                        returned: Returned::Dates(actual),
                        passed,
                    }
                }
                Err(error) => {
                    failures.push(format!("Run {attempt}, {messages:?}: API error: {error}"));
                    Call {
                        returned: Returned::ExtractorError,
                        passed: false,
                    }
                }
            };
            if directory.is_some() {
                snapshot
                    .entry(format!("{suite}/{}", case.key))
                    .or_default()
                    .push(call);
            }
        }
    }

    if let Some(directory) = directory {
        let pending = directory.join("results.tmp");
        let data = serde_json::to_vec_pretty(&snapshot)
            .map_err(|error| format!("serialize test snapshot: {error}"))?;
        fs::write(&pending, data)
            .map_err(|error| format!("write {}: {error}", pending.display()))?;
        let path = directory.join(RESULTS_FILE);
        fs::rename(pending, &path)
            .map_err(|error| format!("publish {}: {error}", path.display()))?;
    }

    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} of {} trials failed:\n{}",
            failures.len(),
            cases.len() * ATTEMPTS,
            failures.join("\n")
        ))
    }
}
