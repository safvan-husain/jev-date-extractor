use jev_date_extractor_tools::live_typesafe;

#[tokio::test]
async fn extracts_date_mentions_from_benchmark() {
    live_typesafe::run_benchmark(None)
        .await
        .unwrap_or_else(|error| panic!("{error}"));
}

#[tokio::test]
async fn rejects_false_date_mentions() {
    live_typesafe::run_false_positives(None)
        .await
        .unwrap_or_else(|error| panic!("{error}"));
}
