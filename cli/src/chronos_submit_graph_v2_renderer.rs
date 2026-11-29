//! Mutation-free construction of one canonical Chronos SubmitGraph-v2 envelope.
#![forbid(unsafe_code)]

use crate::{
    headless_chronos_submit_graph::SubmittedTask, headless_chronos_submit_graph_v2,
    profile::WorkspaceProfile,
};
use serde::Deserialize;
use serde_json::json;
use std::{
    ffi::OsString,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TaskIntent {
    tasks: Vec<SubmittedTask>,
}

pub fn run(mut args: impl Iterator<Item = OsString>) -> Result<(), Box<dyn std::error::Error>> {
    let usage = "usage: pantheon chronos-submit-graph-v2-render WORKSPACE_PROFILE PROFILE_SHA256 EXPECTED_REVISION TASKS_JSON OUTPUT_JSON";
    let profile_path = PathBuf::from(required(&mut args, usage)?);
    let expected_profile_sha256 = required_text(&mut args, usage)?;
    let expected_revision = required_text(&mut args, usage)?;
    let intent_path = PathBuf::from(required(&mut args, usage)?);
    let output_path = PathBuf::from(required(&mut args, usage)?);
    if args.next().is_some() {
        return Err(usage.into());
    }
    let receipt = render_to_create_new(
        &profile_path,
        &expected_profile_sha256,
        &expected_revision,
        &intent_path,
        &output_path,
    )?;
    println!("{}", serde_json::to_string(&receipt)?);
    Ok(())
}

fn render_to_create_new(
    profile_path: &Path,
    expected_profile_sha256: &str,
    expected_revision: &str,
    intent_path: &Path,
    output_path: &Path,
) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    if expected_profile_sha256.len() != 64
        || !expected_profile_sha256
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
    {
        return Err("profile SHA-256 must be exactly 64 lowercase hexadecimal characters".into());
    }
    if output_path
        .as_os_str()
        .as_encoded_bytes()
        .iter()
        .any(u8::is_ascii_whitespace)
    {
        return Err("output path containing ASCII whitespace is not management-line safe".into());
    }
    let (profile, actual_profile_sha256) = WorkspaceProfile::load_with_digest(profile_path)?;
    if actual_profile_sha256 != expected_profile_sha256 {
        return Err("workspace profile digest mismatch".into());
    }
    let chronos = profile
        .chronos
        .as_ref()
        .ok_or("workspace profile has no Chronos owner coordinate")?;
    let [workstream] = chronos.workstreams.as_slice() else {
        return Err("workspace profile must select exactly one Chronos workstream".into());
    };
    let intent_bytes = fs::read(intent_path)?;
    if intent_bytes.len() > chronos_local::MAX_REQUEST_BYTES {
        return Err("task intent exceeds the canonical Chronos request limit".into());
    }
    let intent: TaskIntent = serde_json::from_slice(&intent_bytes)?;
    let rendered = headless_chronos_submit_graph_v2::render(
        &actual_profile_sha256,
        &workstream.name,
        expected_revision,
        intent.tasks,
    )
    .map_err(std::io::Error::other)?;

    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output_path)?;
    output.write_all(&rendered.request_bytes)?;
    output.sync_all()?;
    drop(output);

    let request_path = output_path.canonicalize()?;
    let (request, operation_id, request_sha256, graph_sha256) =
        headless_chronos_submit_graph_v2::load(&request_path).map_err(std::io::Error::other)?;
    if operation_id != rendered.operation_id
        || request_sha256 != rendered.request_sha256
        || graph_sha256 != rendered.graph_sha256
        || request.profile_sha256 != actual_profile_sha256
        || request.workstream != workstream.name
        || request.expected_revision != expected_revision
    {
        return Err("rendered SubmitGraph-v2 envelope failed canonical readback".into());
    }
    let request_path = request_path
        .to_str()
        .ok_or("canonical request path is not UTF-8")?;
    let management_line = format!("chronos-submit-graph-v2 {operation_id} {request_path}");
    Ok(json!({
        "version": 1,
        "status": "rendered",
        "operation_id": operation_id,
        "request_path": request_path,
        "request_sha256": request_sha256,
        "graph_sha256": graph_sha256,
        "management_line": management_line,
        "mutation_dispatches": 0,
        "mutation_retries": 0,
        "boundary": "mechanical canonical envelope render only; no Chronos owner call, submission, prose field, fallback, or authority grant"
    }))
}

fn required(
    args: &mut impl Iterator<Item = OsString>,
    usage: &'static str,
) -> Result<OsString, Box<dyn std::error::Error>> {
    args.next().ok_or_else(|| usage.into())
}

fn required_text(
    args: &mut impl Iterator<Item = OsString>,
    usage: &'static str,
) -> Result<String, Box<dyn std::error::Error>> {
    required(args, usage)?
        .into_string()
        .map_err(|_| usage.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn fixture(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "pantheon-submit-v2-renderer-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    fn profile(root: &Path) -> (PathBuf, String, PathBuf) {
        let chronos = root.join("chronos");
        fs::create_dir_all(&chronos).unwrap();
        let profile = root.join("profile.json");
        fs::write(
            &profile,
            format!(
                r#"{{"version":1,"name":"renderer","surfaces":["chronos"],"agora":null,"task_conversation":null,"moira":null,"daimon":null,"hestia":null,"hermes":null,"aegis":null,"tellus":null,"chronos":{{"deployment":"attach","workstreams":[{{"name":"Chronos","directory":"{}"}}],"requires":["tasks.workflow.observe.v9"],"moira":[],"daimon":[],"alignment":[],"trusted_worker":null,"product_alignment":null,"planning":null}},"vellum":null}}"#,
                chronos.display()
            ),
        )
        .unwrap();
        let bytes = fs::read(&profile).unwrap();
        let digest = format!("{:x}", Sha256::digest(bytes));
        (profile, digest, chronos)
    }

    fn intent(root: &Path, extra: &str) -> PathBuf {
        let intent = root.join("intent.json");
        fs::write(
            &intent,
            format!(
                r#"{{"tasks":[{{"id":"mechanical-task","priority":9,"dependencies":[],"capabilities":[],"max_attempts":1,"retry_safety":"fence_unknown"}}]{extra}}}"#
            ),
        )
        .unwrap();
        intent
    }

    #[test]
    fn renders_canonical_envelope_without_touching_chronos() {
        let root = fixture("roundtrip");
        let (profile, digest, chronos) = profile(&root);
        let intent = intent(&root, "");
        let output = root.join("request.json");
        let before = fs::read_dir(&chronos).unwrap().count();
        let receipt = render_to_create_new(&profile, &digest, "48", &intent, &output).unwrap();
        assert_eq!(receipt["status"], "rendered");
        assert_eq!(receipt["mutation_dispatches"], 0);
        assert_eq!(fs::read_dir(&chronos).unwrap().count(), before);
        let (_, operation_id, request_sha256, graph_sha256) =
            headless_chronos_submit_graph_v2::load(&output).unwrap();
        assert_eq!(receipt["operation_id"], operation_id);
        assert_eq!(receipt["request_sha256"], request_sha256);
        assert_eq!(receipt["graph_sha256"], graph_sha256);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn refuses_unknown_intent_fields_and_existing_output() {
        let root = fixture("refusals");
        let (profile, digest, _) = profile(&root);
        let unknown = intent(&root, r#","prose":"not in Chronos""#);
        let output = root.join("request.json");
        assert!(render_to_create_new(&profile, &digest, "48", &unknown, &output).is_err());
        assert!(!output.exists());
        let valid = intent(&root, "");
        fs::write(&output, b"retained").unwrap();
        assert!(render_to_create_new(&profile, &digest, "48", &valid, &output).is_err());
        assert_eq!(fs::read(&output).unwrap(), b"retained");
        fs::remove_dir_all(root).unwrap();
    }
}
