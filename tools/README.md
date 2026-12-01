# Compare live test runs

Give a live test run a name to record what each call returned and whether it passed. Run the commands from the repository root. Use a fresh name for each run. Names can contain letters, digits, hyphens, and underscores.

```sh
cargo run --manifest-path tools/Cargo.toml --bin record-test-run -- baseline
cargo run --manifest-path tools/Cargo.toml --bin record-test-run -- candidate
cargo run --manifest-path tools/Cargo.toml --bin compare-runs -- baseline candidate
cargo run --manifest-path tools/Cargo.toml --bin compare-runs -- baseline candidate --case benchmark/001
```

Both suites run by default. Pass `benchmark` or `false-positives` after the run name to record just that suite.

Snapshots are stored in the Git-ignored `.test-runs/` directory, including results from suites that fail their final assertion. The comparison runs locally without calling TypeSafe. It shows counts and up to ten affected case keys by default. Use `--case` to see every call for one key.

Case keys are assigned in the fixtures. Keep them when editing or reordering an existing case and use a fresh key for each new case.
