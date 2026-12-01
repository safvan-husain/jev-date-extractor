use std::sync::OnceLock;

use jev_date_extractor::{DateMention, extract_dates};
use serde::Deserialize;
use time::{Date, Month};
use typesafe_sdk::TypeSafeClient;

#[derive(Deserialize)]
struct Case {
    messages: Vec<String>,
    expected: Vec<String>,
}

#[tokio::test]
async fn extracts_date_mentions_from_benchmark() {
    run_cases(include_str!("fixtures/benchmark.json")).await;
}

#[tokio::test]
async fn rejects_false_date_mentions() {
    run_cases(include_str!("fixtures/false_positives.json")).await;
}

async fn run_cases(fixture: &str) {
    let cases: Vec<Case> = serde_json::from_str(fixture).expect("valid date extraction fixtures");
    assert!(!cases.is_empty());
    if std::env::var("RUN_LIVE_TYPESAFE_TESTS").as_deref() != Ok("1") {
        eprintln!("Skipped live TypeSafe calls. Set RUN_LIVE_TYPESAFE_TESTS=1 to enable them.");
        return;
    }

    static CLIENT: OnceLock<TypeSafeClient> = OnceLock::new();
    let client = CLIENT.get_or_init(|| {
        dotenvy::from_path(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../apps/backend/.env"
        ))
        .ok();
        TypeSafeClient::from_env().expect("Configure TypeSafe for the live test")
    });
    let today = Date::from_calendar_date(2026, Month::November, 30).unwrap();
    let mut failures = Vec::new();

    for attempt in 1..=2 {
        for case in &cases {
            let messages: Vec<_> = case.messages.iter().map(String::as_str).collect();
            match extract_dates(client, &messages, today).await {
                Ok(mentions) => {
                    let actual: Vec<_> = mentions
                        .unwrap_or_default()
                        .into_iter()
                        .map(|mention| match mention {
                            DateMention::Valid(date) => date.to_string(),
                            DateMention::Invalid(text) => text,
                        })
                        .collect();
                    if actual != case.expected {
                        failures.push(format!(
                            "Run {attempt}, {messages:?}: expected {:?}, got {actual:?}",
                            case.expected
                        ));
                    }
                }
                Err(error) => {
                    failures.push(format!("Run {attempt}, {messages:?}: API error: {error}"))
                }
            }
        }
    }

    assert!(
        failures.is_empty(),
        "{} of {} trials failed:\n{}",
        failures.len(),
        cases.len() * 2,
        failures.join("\n")
    );
}
