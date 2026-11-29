//! Canonical public request schema shared by headless Chronos graph admission versions.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SubmitGraphRequest {
    pub version: u16,
    pub profile_sha256: String,
    pub workstream: String,
    pub expected_revision: String,
    pub tasks: Vec<SubmittedTask>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SubmittedTask {
    pub id: String,
    pub priority: i32,
    pub dependencies: Vec<String>,
    pub capabilities: Vec<String>,
    pub max_attempts: u32,
    pub retry_safety: SubmittedRetrySafety,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SubmittedRetrySafety {
    FenceUnknown,
    ConnectorIdempotent,
}
