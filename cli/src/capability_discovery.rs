//! Deterministic, read-only capability coordinate discovery.
//!
//! This joins one explicit bootstrap manifest to the existing workspace
//! profile and closed agent-tool catalogue. It never searches `PATH`, reads a
//! credential, opens a component connection, or mutates an owner.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{
    capabilities,
    profile::{DeploymentMode, WorkspaceProfile},
};

const MAX_MANIFEST_BYTES: u64 = 16 * 1024;
const VELLUM_HOST_MAX_DOCUMENT_BYTES: u64 = 65_536;
const MAX_BOUND_EVIDENCE_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BoundCoordinate {
    path: PathBuf,
    sha256: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DiscoveryManifest {
    version: u8,
    workspace_profile: PathBuf,
    rune_oracle_launcher: PathBuf,
    #[serde(default)]
    rune_oracle_launcher_sha256: Option<String>,
    #[serde(default)]
    rune_scry_launcher: Option<PathBuf>,
    #[serde(default)]
    rune_scry_launcher_sha256: Option<String>,
    rune_oracle_protocol_version: u8,
    #[serde(default)]
    chronos_guarded_intake: bool,
    #[serde(default)]
    vellum_edit: bool,
    #[serde(default)]
    vellum_save: bool,
    #[serde(default)]
    required_vellum_documents: Vec<PathBuf>,
    #[serde(default)]
    dendrite_request: Option<BoundCoordinate>,
    #[serde(default)]
    candidate_evidence: Option<BoundCoordinate>,
}

pub fn run(
    mut args: impl Iterator<Item = std::ffi::OsString>,
) -> Result<(), Box<dyn std::error::Error>> {
    let manifest = args
        .next()
        .ok_or("usage: pantheon capability-discovery MANIFEST")?;
    if args.next().is_some() {
        return Err("usage: pantheon capability-discovery MANIFEST".into());
    }
    let manifest = PathBuf::from(manifest);
    println!("{}", serde_json::to_string_pretty(&discover(&manifest)?)?);
    Ok(())
}

pub fn discover(path: &Path) -> Result<Value, Box<dyn std::error::Error>> {
    let metadata = fs::metadata(path)?;
    if metadata.len() > MAX_MANIFEST_BYTES {
        return Err("capability discovery manifest exceeds 16 KiB".into());
    }
    let bytes = fs::read(path)?;
    let manifest: DiscoveryManifest = serde_json::from_slice(&bytes)?;
    if manifest.version != 1 {
        return Err("unsupported capability discovery manifest version".into());
    }
    if manifest.rune_oracle_protocol_version == 0 {
        return Err("Rune Oracle protocol version must be nonzero".into());
    }
    let base = path.parent().unwrap_or_else(|| Path::new("."));
    let dendrite_request =
        verify_bound_coordinate("Dendrite request", base, manifest.dendrite_request.as_ref())?;
    let candidate_evidence = verify_bound_coordinate(
        "candidate evidence",
        base,
        manifest.candidate_evidence.as_ref(),
    )?;
    let profile_path = resolve(base, &manifest.workspace_profile);
    let rune = resolve(base, &manifest.rune_oracle_launcher);
    if !rune.is_absolute() || manifest.rune_oracle_launcher.components().count() == 1 {
        return Err(
            "Rune Oracle launcher must be an explicit path; PATH lookup is forbidden".into(),
        );
    }
    let scry = manifest
        .rune_scry_launcher
        .as_ref()
        .map(|launcher| resolve(base, launcher));
    let oracle_sha256 = verify_sealed_rune_launcher(
        "Rune Oracle",
        &rune,
        manifest.rune_oracle_launcher_sha256.as_deref(),
    )?;
    let scry_sha256 = match (&scry, manifest.rune_scry_launcher_sha256.as_deref()) {
        (Some(launcher), expected) => {
            Some(verify_sealed_rune_launcher("Scry", launcher, expected)?)
        }
        (None, None) => None,
        _ => return Err("Scry launcher and SHA-256 must be supplied together".into()),
    };
    let (profile, profile_sha256) = WorkspaceProfile::load_with_digest(&profile_path)?;
    let manifest_sha256 = hex_digest(&bytes);
    let pantheon = std::env::current_exe()?;
    let mut andons = Vec::new();
    if manifest.required_vellum_documents.len() > 16 {
        return Err("required Vellum document count exceeds 16".into());
    }

    let rune_present = is_file(&rune);
    if !rune_present {
        andons.push(andon("rune_launcher_unavailable", "rune", "restore the owner-selected Rune launcher and update this manifest only after its identity is qualified"));
    }

    let dendrite = if let Some(tellus) = &profile.tellus {
        json!({
            "status": "configured_unverified",
            "authority": "dendrite_owner_via_tellus",
            "version": null,
            "protocols": ["mcp_streamable_http", "tellus_http_v1"],
            "health": "not_probed",
            "tellus_endpoint": tellus.endpoint.to_string(),
            "mcp_endpoint": format!("http://{}/mcp", tellus.endpoint),
            "token_coordinate": tellus.token.as_ref().map(|p| p.display().to_string()),
            "token_present": tellus.token.as_ref().is_some_and(|p| is_file(p)),
            "capabilities": tellus.requires,
            "request_coordinate": dendrite_request,
            "mutation_authority": false
        })
    } else {
        andons.push(andon("dendrite_endpoint_unavailable", "dendrite", "add one owner-selected Tellus endpoint and token coordinate to the workspace profile, start Dendrite separately, then re-run discovery"));
        unavailable("dendrite_owner_via_tellus")
    };

    let vellum = if let Some(vellum) = &profile.vellum {
        let socket_present = path_present(&vellum.socket);
        if !socket_present {
            andons.push(andon("vellum_socket_unavailable", "vellum", "start or attach the profile-selected Vellum owner at the exact socket; do not substitute another workspace"));
        }
        json!({
            "status": if socket_present { "configured" } else { "configured_unavailable" },
            "authority": "vellum_owner",
            "protocol_version": 1,
            "health": if socket_present { "socket_present_unverified" } else { "socket_absent" },
            "deployment": deployment(vellum.deployment),
            "socket": vellum.socket.display().to_string(),
            "credential_coordinate": vellum.credential.as_ref().map(|p| p.display().to_string()),
            "credential_present": vellum.credential.as_ref().is_none_or(|p| is_file(p)),
            "locators": vellum.roots.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
            "read": {"capability": "workspace.snapshot.v1", "command": "vellum-document-read"},
            "write": {
                "add_file": vellum.allow_add_file,
                "edit": manifest.vellum_edit,
                "save": manifest.vellum_save,
                "changeset_proposal": "surface_not_admissible",
                "reason": "workspace.changeset.propose.v1 is an existing explicit catalogue gap"
            }
        })
    } else {
        andons.push(andon("vellum_coordinate_unavailable", "vellum", "add one exact Vellum deployment socket credential policy and admitted roots to the workspace profile"));
        unavailable("vellum_owner")
    };

    let required_vellum_documents = manifest.required_vellum_documents.iter().map(|document| {
        let document = resolve(base, document);
        match fs::metadata(&document) {
            Ok(metadata) if metadata.is_file() && metadata.len() <= VELLUM_HOST_MAX_DOCUMENT_BYTES => json!({
                "path": document.display().to_string(),
                "status": "within_current_host_capacity",
                "bytes": metadata.len()
            }),
            Ok(metadata) if metadata.is_file() => {
                andons.push(json!({
                    "code": "vellum_required_document_capacity_exceeded",
                    "component": "vellum",
                    "status": "held",
                    "path": document.display().to_string(),
                    "bytes": metadata.len(),
                    "current_host_limit_bytes": VELLUM_HOST_MAX_DOCUMENT_BYTES,
                    "resolution": "qualify a larger Vellum owner capacity for the exact canonical document; never truncate, split, or bypass the owner",
                    "fallback": false
                }));
                json!({"path": document.display().to_string(), "status": "capacity_exceeded", "bytes": metadata.len()})
            }
            _ => {
                andons.push(andon("vellum_required_document_unavailable", "vellum", "restore the exact required document or update the owner-selected manifest; do not substitute another locator"));
                json!({"path": document.display().to_string(), "status": "unavailable"})
            }
        }
    }).collect::<Vec<_>>();

    let chronos = if let Some(chronos) = &profile.chronos {
        let workstreams = chronos.workstreams.iter().map(|stream| {
            json!({
                "name": stream.name,
                "directory": stream.directory.display().to_string(),
                "health": if path_present(&stream.directory) { "directory_present_unverified" } else { "directory_absent" }
            })
        }).collect::<Vec<_>>();
        if chronos
            .workstreams
            .iter()
            .any(|stream| !path_present(&stream.directory))
        {
            andons.push(andon(
                "chronos_service_unavailable",
                "chronos",
                "restore the exact profile-selected Chronos workstream directory before admission",
            ));
        }
        json!({
            "status": "configured",
            "authority": "chronos_owner",
            "observation_protocol_version": 9,
            "guarded_intake_version": 2,
            "health": "workstream_metadata_only",
            "deployment": deployment(chronos.deployment),
            "workstreams": workstreams,
            "observation": {"capability": "tasks.workflow.observe.v9", "command": "chronos-task-observe"},
            "guarded_intake": if manifest.chronos_guarded_intake {
                json!({
                    "status": "admitted_by_launcher_policy",
                    "transport": "pantheon_management_stdin_v1",
                    "command": "chronos-submit-graph-v2 OPERATION_ID REQUEST_JSON",
                    "retries": 0,
                    "authority": "profile_digest_and_explicit_chronos_allow_writes"
                })
            } else {
                json!({"status": "not_admitted", "reason": "manifest launcher policy does not attest chronos writes"})
            }
        })
    } else {
        andons.push(andon(
            "chronos_coordinate_unavailable",
            "chronos",
            "add one exact Chronos deployment and workstream directory to the workspace profile",
        ));
        unavailable("chronos_owner")
    };

    let component_status = component_status(&profile, rune_present);
    let roles = capabilities::AGENT_ROLE_PROFILES.iter().map(|role| {
        let tools = role.required_tools.iter().map(|required| {
            let gateway = capabilities::AGENT_TOOL_ROUTES.iter().find(|route| route.capability == *required);
            let owner = capabilities::AGENT_OWNER_TOOL_ROUTES.iter().find(|route| route.capability == *required);
            let (component, catalogued, route_kind) = if let Some(route) = gateway {
                (route.component, true, "pantheon_gateway")
            } else if let Some(route) = owner {
                (route.component, true, "component_owner_surface")
            } else {
                ("unmapped", false, "unavailable")
            };
            let coordinate = capability_coordinate_status(
                &profile,
                rune_present,
                component,
                required,
                component_status.get(component).copied(),
            );
            json!({"semantic_capability": required, "component": component, "catalogued": catalogued, "route_kind": route_kind, "coordinate_status": coordinate})
        }).collect::<Vec<_>>();
        let missing = tools.iter().filter(|tool| tool["catalogued"] != true || tool["coordinate_status"] == "unavailable").map(|tool| tool["semantic_capability"].clone()).collect::<Vec<_>>();
        let admissible = missing.is_empty();
        if !admissible {
            andons.push(json!({
                "code": "agent_role_not_admissible",
                "component": "agent-role",
                "role": role.role,
                "status": "held",
                "missing_semantic_capabilities": missing,
                "resolution": "provision each exact owner surface through the workspace profile and closed tool catalogue; do not grant an aggregate fallback",
                "fallback": false
            }));
        }
        json!({
            "role": role.role,
            "admissible": admissible,
            "required_tools": tools,
            "human_gates": role.human_gates,
            "forbidden_authorities": role.forbidden_authorities
        })
    }).collect::<Vec<_>>();

    Ok(json!({
        "version": 1,
        "mode": "pantheon_capability_discovery",
        "complete": true,
        "authority": {
            "manifest": path.display().to_string(),
            "manifest_sha256": manifest_sha256,
            "workspace_profile": profile_path.display().to_string(),
            "workspace_profile_sha256": profile_sha256,
            "workspace_profile_version": profile.version,
            "grants_capability": false
        },
        "pantheon": {
            "version": env!("CARGO_PKG_VERSION"),
            "launcher": pantheon.display().to_string(),
            "agent_tools": {"arguments": ["agent-tools"], "authority": "closed_pantheon_catalogue", "health": "same_process"}
        },
        "rune": {
            "status": if rune_present { "configured" } else { "configured_unavailable" },
            "authority": "rune_owner_selected_manifest_coordinate",
            "version": null,
            "oracle_protocol_version": manifest.rune_oracle_protocol_version,
            "health": if rune_present { "launcher_present_unverified" } else { "launcher_absent" },
            "launcher": rune.display().to_string(),
            "launcher_sha256": oracle_sha256,
            "scry_launcher": scry.as_ref().map(|path| path.display().to_string()),
            "scry_launcher_sha256": scry_sha256,
            "arguments": ["oracle", "--format", "rune"],
            "path_lookup": false
        },
        "dendrite": dendrite,
        "candidate_evidence": candidate_evidence,
        "vellum": vellum,
        "required_vellum_documents": required_vellum_documents,
        "chronos": chronos,
        "roles": roles,
        "andons": andons,
        "boundary": "read-only metadata discovery; no PATH search, shell fallback, credential read, network probe, owner invocation, mutation, or authority grant"
    }))
}

fn component_status(
    profile: &WorkspaceProfile,
    rune_present: bool,
) -> BTreeMap<&'static str, &'static str> {
    let mut status = BTreeMap::new();
    status.insert(
        "agora",
        if profile.agora.is_some() {
            "configured"
        } else {
            "unavailable"
        },
    );
    status.insert(
        "chronos",
        if profile.chronos.is_some() {
            "configured"
        } else {
            "unavailable"
        },
    );
    status.insert(
        "daimon",
        if profile.daimon.is_some() {
            "configured"
        } else {
            "unavailable"
        },
    );
    status.insert(
        "dendrite",
        if profile.tellus.is_some() {
            "configured"
        } else {
            "unavailable"
        },
    );
    status.insert("external-web", "configured");
    status.insert(
        "hermes",
        if profile.hermes.is_some() {
            "configured"
        } else {
            "unavailable"
        },
    );
    status.insert(
        "hestia",
        if profile.hestia.is_some() {
            "configured"
        } else {
            "unavailable"
        },
    );
    status.insert(
        "moira",
        if profile.moira.is_some() {
            "configured"
        } else {
            "unavailable"
        },
    );
    status.insert(
        "rune",
        if rune_present {
            "configured"
        } else {
            "unavailable"
        },
    );
    status.insert("smith", "unavailable");
    status.insert(
        "task-conversation",
        if profile.task_conversation.is_some() {
            "configured"
        } else {
            "unavailable"
        },
    );
    status.insert(
        "tellus",
        if profile.tellus.is_some() {
            "configured"
        } else {
            "unavailable"
        },
    );
    status.insert(
        "vellum",
        if profile.vellum.is_some() {
            "configured"
        } else {
            "unavailable"
        },
    );
    status.insert("verification", "configured");
    status
}

fn capability_coordinate_status(
    profile: &WorkspaceProfile,
    _rune_present: bool,
    component: &str,
    capability: &str,
    component_default: Option<&'static str>,
) -> &'static str {
    match (component, capability) {
        ("chronos", "product-alignment.observe.v1") => profile
            .chronos
            .as_ref()
            .is_some_and(|chronos| {
                chronos.product_alignment.is_some() || !chronos.alignment.is_empty()
            })
            .then_some("configured")
            .unwrap_or("unavailable"),
        ("daimon", "agents.session.inspect.v1") => profile
            .daimon
            .as_ref()
            .is_some_and(|daimon| {
                daimon.agent_socket.is_some()
                    && (daimon.agent_session.is_some() || !daimon.agent_sessions.is_empty())
            })
            .then_some("configured")
            .unwrap_or("unavailable"),
        ("hestia", "artifacts.observe.v1" | "artifacts.catalog.v1") => profile
            .hestia
            .as_ref()
            .is_some_and(|hestia| hestia.artifact_catalog)
            .then_some("configured")
            .unwrap_or("unavailable"),
        ("rune", "rune.machine-path.validate.v1") => "unavailable",
        ("smith", _) => "unavailable",
        ("daimon", "verification.test.run.v1") => profile
            .daimon
            .as_ref()
            .and_then(|daimon| daimon.execution.as_ref())
            .is_some_and(|execution| !execution.tools.is_empty())
            .then_some("configured")
            .unwrap_or("unavailable"),
        _ => component_default.unwrap_or("unavailable"),
    }
}

fn resolve(base: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_owned()
    } else {
        base.join(path)
    }
}

fn deployment(mode: DeploymentMode) -> &'static str {
    match mode {
        DeploymentMode::Attach => "attach",
        DeploymentMode::Hosted => "hosted",
    }
}

fn is_file(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|m| m.is_file())
}
fn path_present(path: &Path) -> bool {
    fs::metadata(path).is_ok()
}
fn hex_digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn verify_sealed_rune_launcher(
    label: &str,
    launcher: &Path,
    expected_sha256: Option<&str>,
) -> Result<String, Box<dyn std::error::Error>> {
    let canonical = fs::canonicalize(launcher)?;
    if canonical
        .components()
        .any(|component| component.as_os_str() == "_build")
    {
        return Err(format!("{label} launcher resolves through mutable _build output").into());
    }
    let bytes = fs::read(&canonical)?;
    let actual = hex_digest(&bytes);
    if expected_sha256.is_some_and(|expected| expected != actual) {
        return Err(format!("{label} launcher SHA-256 mismatch").into());
    }
    Ok(actual)
}
fn verify_bound_coordinate(
    label: &str,
    base: &Path,
    coordinate: Option<&BoundCoordinate>,
) -> Result<Value, Box<dyn std::error::Error>> {
    let Some(coordinate) = coordinate else {
        return Ok(json!({
            "status": "unavailable",
            "reason": format!("{label} coordinate is not bound by the discovery manifest"),
            "mutation_authority": false
        }));
    };
    if coordinate.sha256.len() != 64
        || !coordinate
            .sha256
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    {
        return Err(format!("{label} SHA-256 must be 64 lowercase hexadecimal digits").into());
    }
    let path = fs::canonicalize(resolve(base, &coordinate.path))?;
    let metadata = fs::metadata(&path)?;
    if !metadata.is_file() {
        return Err(format!("{label} coordinate must select one regular file").into());
    }
    if metadata.len() > MAX_BOUND_EVIDENCE_BYTES {
        return Err(format!("{label} exceeds the 1 MiB discovery evidence bound").into());
    }
    let bytes = fs::read(&path)?;
    let actual = hex_digest(&bytes);
    if actual != coordinate.sha256 {
        return Err(format!("{label} SHA-256 mismatch").into());
    }
    Ok(json!({
        "status": "current",
        "path": path.display().to_string(),
        "sha256": format!("sha256:{actual}"),
        "bytes": bytes.len(),
        "content_disclosed": false,
        "mutation_authority": false
    }))
}
fn unavailable(authority: &str) -> Value {
    json!({"status": "unavailable", "authority": authority, "version": null, "health": "unavailable"})
}
fn andon(code: &str, component: &str, resolution: &str) -> Value {
    json!({"code": code, "component": component, "status": "held", "resolution": resolution, "fallback": false})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_path_lookup_for_rune() {
        let root = std::env::temp_dir().join(format!(
            "pantheon-capability-discovery-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("profile.json"), br#"{"version":1,"name":"test","surfaces":["overview"],"agora":null,"task_conversation":null,"moira":null,"daimon":null,"hestia":null,"hermes":null,"aegis":null,"tellus":null,"chronos":null,"vellum":null}"#).unwrap();
        fs::write(
            root.join("manifest.json"),
            br#"{"version":1,"workspace_profile":"profile.json","rune_oracle_launcher":"rune","rune_oracle_protocol_version":6}"#,
        )
        .unwrap();
        let error = discover(&root.join("manifest.json"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("PATH lookup is forbidden"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn missing_components_are_typed_andons_without_fallback() {
        let root =
            std::env::temp_dir().join(format!("pantheon-capability-andons-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let rune = root.join("rune");
        fs::write(&rune, b"fixture").unwrap();
        fs::write(root.join("profile.json"), br#"{"version":1,"name":"test","surfaces":["overview"],"agora":null,"task_conversation":null,"moira":null,"daimon":null,"hestia":null,"hermes":null,"aegis":null,"tellus":null,"chronos":null,"vellum":null}"#).unwrap();
        fs::write(
            root.join("manifest.json"),
            format!(
                r#"{{"version":1,"workspace_profile":"profile.json","rune_oracle_launcher":"{}","rune_oracle_protocol_version":6}}"#,
                rune.display()
            ),
        )
        .unwrap();
        let result = discover(&root.join("manifest.json")).unwrap();
        let codes = result["andons"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry["code"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert!(codes.contains(&"dendrite_endpoint_unavailable"));
        assert!(codes.contains(&"vellum_coordinate_unavailable"));
        assert!(codes.contains(&"chronos_coordinate_unavailable"));
        assert_eq!(
            result["boundary"]
                .as_str()
                .unwrap()
                .contains("no PATH search"),
            true
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn unknown_manifest_fields_refuse_before_profile_or_owner_access() {
        let root = std::env::temp_dir().join(format!(
            "pantheon-capability-unknown-field-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(
            root.join("manifest.json"),
            br#"{"version":1,"workspace_profile":"missing.json","rune_oracle_launcher":"/missing/rune","fallback":"PATH"}"#,
        )
        .unwrap();
        let error = discover(&root.join("manifest.json"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("unknown field"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn successor_reports_vellum_capacity_and_role_holds_without_reading_credentials() {
        let root = std::env::temp_dir().join(format!(
            "pantheon-capability-successor-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let rune = root.join("rune");
        let credential = root.join("vellum.credential");
        let socket = root.join("vellum.sock");
        let document = root.join("oversized.md");
        fs::write(&rune, b"fixture").unwrap();
        fs::write(&credential, b"secret-must-not-appear").unwrap();
        fs::write(&socket, b"metadata-only fixture").unwrap();
        let oversized = fs::File::create(&document).unwrap();
        oversized
            .set_len(VELLUM_HOST_MAX_DOCUMENT_BYTES + 1)
            .unwrap();
        fs::write(
            root.join("profile.json"),
            format!(
                r#"{{"version":1,"name":"test","surfaces":["overview","vellum"],"agora":null,"task_conversation":null,"moira":null,"daimon":null,"hestia":null,"hermes":null,"aegis":null,"tellus":null,"chronos":null,"vellum":{{"deployment":"hosted","socket":"{}","credential":"{}","roots":["{}"],"allow_add_file":true,"requires":["workspace.snapshot.v1"]}}}}"#,
                socket.display(),
                credential.display(),
                document.display()
            ),
        )
        .unwrap();
        fs::write(
            root.join("manifest.json"),
            format!(
                r#"{{"version":1,"workspace_profile":"profile.json","rune_oracle_launcher":"{}","rune_oracle_protocol_version":6,"vellum_edit":true,"vellum_save":true,"required_vellum_documents":["{}"]}}"#,
                rune.display(),
                document.display()
            ),
        )
        .unwrap();

        let result = discover(&root.join("manifest.json")).unwrap();
        let encoded = serde_json::to_string(&result).unwrap();
        assert!(!encoded.contains("secret-must-not-appear"));
        assert_eq!(result["vellum"]["write"]["edit"], true);
        assert_eq!(result["vellum"]["write"]["save"], true);
        assert!(result["andons"].as_array().unwrap().iter().any(|entry| {
            entry["code"] == "vellum_required_document_capacity_exceeded"
                && entry["fallback"] == false
        }));
        assert!(result["andons"].as_array().unwrap().iter().any(|entry| {
            entry["code"] == "agent_role_not_admissible" && entry["fallback"] == false
        }));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn bound_dendrite_request_and_candidate_evidence_are_digest_checked_without_disclosure() {
        let root = std::env::temp_dir().join(format!(
            "pantheon-capability-bound-evidence-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let rune = root.join("rune");
        let request = root.join("request.json");
        let evidence = root.join("evidence.json");
        fs::write(&rune, b"fixture").unwrap();
        fs::write(&request, br#"{"tags":["formal-methods"]}"#).unwrap();
        fs::write(&evidence, br#"{"secret":"not-disclosed"}"#).unwrap();
        fs::write(root.join("profile.json"), br#"{"version":1,"name":"test","surfaces":["overview","tellus"],"agora":null,"task_conversation":null,"moira":null,"daimon":null,"hestia":null,"hermes":null,"aegis":null,"tellus":{"endpoint":"127.0.0.1:4501","token":null,"requires":["tellus.sme-plan.v1"]},"chronos":null,"vellum":null}"#).unwrap();
        let request_sha = hex_digest(&fs::read(&request).unwrap());
        let evidence_sha = hex_digest(&fs::read(&evidence).unwrap());
        fs::write(
            root.join("manifest.json"),
            format!(
                r#"{{"version":1,"workspace_profile":"profile.json","rune_oracle_launcher":"{}","rune_oracle_protocol_version":6,"dendrite_request":{{"path":"request.json","sha256":"{}"}},"candidate_evidence":{{"path":"evidence.json","sha256":"{}"}}}}"#,
                rune.display(), request_sha, evidence_sha
            ),
        )
        .unwrap();
        let result = discover(&root.join("manifest.json")).unwrap();
        assert_eq!(
            result["dendrite"]["request_coordinate"]["status"],
            "current"
        );
        assert_eq!(result["candidate_evidence"]["status"], "current");
        let encoded = serde_json::to_string(&result).unwrap();
        assert!(!encoded.contains("not-disclosed"));

        fs::write(&request, b"changed").unwrap();
        let error = discover(&root.join("manifest.json"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("Dendrite request SHA-256 mismatch"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rune_launcher_identity_refuses_mismatch_and_mutable_build_output() {
        let root = std::env::temp_dir().join(format!(
            "pantheon-capability-rune-seal-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let mutable = root.join("_build/default");
        fs::create_dir_all(&mutable).unwrap();
        let launcher = mutable.join("rune");
        fs::write(&launcher, b"qualified fixture").unwrap();
        let digest = hex_digest(b"qualified fixture");
        let error = verify_sealed_rune_launcher("Rune", &launcher, Some(&digest))
            .unwrap_err()
            .to_string();
        assert!(error.contains("mutable _build"));

        let sealed = root.join("sealed-rune");
        fs::write(&sealed, b"qualified fixture").unwrap();
        let error = verify_sealed_rune_launcher("Rune", &sealed, Some(&"0".repeat(64)))
            .unwrap_err()
            .to_string();
        assert!(error.contains("SHA-256 mismatch"));
        assert_eq!(
            verify_sealed_rune_launcher("Rune", &sealed, Some(&digest)).unwrap(),
            digest
        );
        fs::remove_dir_all(root).unwrap();
    }
}
