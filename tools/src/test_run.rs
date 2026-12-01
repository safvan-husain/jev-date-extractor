use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const BENCHMARK: &str = "benchmark";
pub const FALSE_POSITIVES: &str = "false-positives";
pub const RESULTS_FILE: &str = "results.json";

pub type Snapshot = BTreeMap<String, Vec<Call>>;

#[derive(Serialize, Deserialize, PartialEq, Eq)]
pub struct Call {
    pub returned: Returned,
    pub passed: bool,
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Returned {
    Dates(Vec<String>),
    ExtractorError,
}

pub fn run_directory(name: &str) -> io::Result<PathBuf> {
    if name.is_empty()
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "run names must contain only letters, digits, hyphens, or underscores",
        ));
    }
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("tools crate is inside the repository");
    Ok(repository.join(".test-runs").join(name))
}
