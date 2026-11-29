//! Pagination-aware Chronos graph admission through the canonical model worker.
//!
//! The generated FSM controller carries semantic lineage. This adapter is the
//! deliberately small mechanical bridge to the existing asynchronous worker.
#![forbid(unsafe_code)]

use crate::headless_chronos_submit_graph::{
    SubmitGraphRequest, SubmittedRetrySafety, SubmittedTask,
};
use chronos_client::{WireClientV1, WorkflowWireClientV9};
use chronos_model::{Action, Row, TaskMutationDisposition, View, Worker};
use chronos_protocol::{Command, Request as ProtocolRequest, RetrySafety, Revision, TaskSpec};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    path::Path,
    time::{Duration, Instant},
};

const OPERATION_ID_DOMAIN: &[u8] = b"pantheon.chronos.submit-graph-v2.operation-id\0";

const PAGE_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_PAGES: usize = 32;
const MAX_ROWS: usize = 2_048;
const MAX_ESTIMATED_BYTES: usize = 1_048_576;
const MAX_DURATION: Duration = Duration::from_secs(160);
// Canonical Chronos EngineLimits::default constraints. Their evidence identity
// is bound in the offline qualification packet; this adapter does not weaken
// or replace owner-side validation.
const ENGINE_MAX_TASKS: usize = 10_000;
const ENGINE_MAX_DEPENDENCY_EDGES: usize = 100_000;
const ENGINE_MAX_ATTEMPTS: u32 = 1_000;

#[derive(Clone, Copy, Debug)]
struct Limits {
    pages: usize,
    rows: usize,
    bytes: usize,
    duration: Duration,
    page_timeout: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            pages: MAX_PAGES,
            rows: MAX_ROWS,
            bytes: MAX_ESTIMATED_BYTES,
            duration: MAX_DURATION,
            page_timeout: PAGE_TIMEOUT,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReceiptStatus {
    Completed,
    Refused,
    Fenced,
    AppliedReadbackHeld,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RefusalClass {
    RequestBound,
    TaskSpecInvalid,
    InitialObservationUnavailable,
    MutationBlocked,
    ObservationRefused,
    ObservationError,
    RevisionMismatch,
    PageTooLarge,
    EmptyPageWithNext,
    DuplicateIdentity,
    IdentityOrder,
    PageLimit,
    RowLimit,
    ByteLimit,
    DurationLimit,
    NextPageDispatchRefused,
    NextPageUnavailable,
    MutationDispatchRefused,
    MutationRefused,
    MutationOutcomeUnknown,
    ReadbackNotNewer,
    ReadbackMismatch,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct ObservationMetrics {
    pub requests: u64,
    pub pages: usize,
    pub rows: usize,
    pub estimated_bytes: usize,
    pub duration_ms: u128,
}

#[derive(Debug, Serialize)]
pub struct Receipt {
    pub version: u16,
    pub operation_id: String,
    pub status: ReceiptStatus,
    pub stage: &'static str,
    pub refusal_class: Option<RefusalClass>,
    pub profile_sha256: String,
    pub workstream: String,
    pub request_sha256: String,
    pub graph_sha256: String,
    pub before_revision: String,
    pub after_revision: Option<String>,
    pub task_count: usize,
    pub preflight: ObservationMetrics,
    pub readback: ObservationMetrics,
    pub owner_requests: u64,
    pub owner_refusals: u64,
    pub owner_errors: u64,
    pub owner_saturated: bool,
    pub mutation_dispatches: u8,
    pub mutation_retries: u8,
    pub readback_complete: bool,
    pub human_gate: &'static str,
    pub nonclaims: [&'static str; 6],
}

struct Pages {
    rows: Vec<Row>,
    metrics: ObservationMetrics,
    final_view: View,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenderedSubmitGraphV2 {
    pub operation_id: String,
    pub request_bytes: Vec<u8>,
    pub request_sha256: String,
    pub graph_sha256: String,
}

/// Renders one canonical, mutation-free request for the management owner.
///
/// This function performs no filesystem or Chronos operation. The returned
/// operation ID is bound to the exact compact request bytes; callers cannot
/// select an unrelated replay-fence identity.
pub fn render(
    profile_sha256: &str,
    workstream: &str,
    expected_revision: &str,
    tasks: Vec<SubmittedTask>,
) -> Result<RenderedSubmitGraphV2, String> {
    let request = SubmitGraphRequest {
        version: 2,
        profile_sha256: profile_sha256.to_owned(),
        workstream: workstream.to_owned(),
        expected_revision: expected_revision.to_owned(),
        tasks,
    };
    validate_request(&request, profile_sha256, workstream)?;
    let request_bytes = serde_json::to_vec(&request).map_err(|_| "request_encoding_refused")?;
    let (roundtrip, operation_id, request_sha256, graph_sha256) = decode(&request_bytes)?;
    if roundtrip != request {
        return Err("request_roundtrip_refused".into());
    }
    Ok(RenderedSubmitGraphV2 {
        operation_id,
        request_bytes,
        request_sha256,
        graph_sha256,
    })
}

pub fn load(path: &Path) -> Result<(SubmitGraphRequest, String, String, String), String> {
    let bytes = std::fs::read(path).map_err(|error| format!("request_unavailable:{error}"))?;
    decode(&bytes)
}

fn decode(bytes: &[u8]) -> Result<(SubmitGraphRequest, String, String, String), String> {
    if bytes.len() > chronos_local::MAX_REQUEST_BYTES {
        return Err("request_limit_refused".into());
    }
    let request: SubmitGraphRequest =
        serde_json::from_slice(&bytes).map_err(|_| "request_malformed".to_owned())?;
    validate_request(&request, &request.profile_sha256, &request.workstream)?;
    let graph = serde_json::to_vec(&request.tasks).map_err(|_| "graph_encoding_refused")?;
    Ok((
        request,
        derive_operation_id(bytes)?,
        sha256(bytes),
        sha256(&graph),
    ))
}

pub fn execute<C>(
    operation_id: &str,
    configured_profile_sha256: &str,
    configured_workstream: &str,
    client: C,
    request: SubmitGraphRequest,
    request_sha256: String,
    graph_sha256: String,
) -> Receipt
where
    C: WireClientV1 + WorkflowWireClientV9 + Send + 'static,
{
    execute_with_limits(
        operation_id,
        configured_profile_sha256,
        configured_workstream,
        client,
        request,
        request_sha256,
        graph_sha256,
        Limits::default(),
    )
}

#[allow(clippy::too_many_arguments)]
fn execute_with_limits<C>(
    operation_id: &str,
    profile: &str,
    workstream: &str,
    client: C,
    request: SubmitGraphRequest,
    request_sha256: String,
    graph_sha256: String,
    limits: Limits,
) -> Receipt
where
    C: WireClientV1 + WorkflowWireClientV9 + Send + 'static,
{
    let base = |status, stage, refusal_class| Receipt {
        version: 2,
        operation_id: operation_id.to_owned(),
        status,
        stage,
        refusal_class,
        profile_sha256: profile.to_owned(),
        workstream: workstream.to_owned(),
        request_sha256: request_sha256.clone(),
        graph_sha256: graph_sha256.clone(),
        before_revision: request.expected_revision.clone(),
        after_revision: None,
        task_count: request.tasks.len(),
        preflight: ObservationMetrics::default(),
        readback: ObservationMetrics::default(),
        owner_requests: 0,
        owner_refusals: 0,
        owner_errors: 0,
        owner_saturated: false,
        mutation_dispatches: 0,
        mutation_retries: 0,
        readback_complete: false,
        human_gate: "required_for_rollout",
        nonclaims: nonclaims(),
    };
    match validate_request(&request, profile, workstream) {
        Ok(()) => {}
        Err(error) if error == "request_bound_refused" => {
            return base(
                ReceiptStatus::Refused,
                "request_bound",
                Some(RefusalClass::RequestBound),
            );
        }
        Err(_) => {
            return base(
                ReceiptStatus::Refused,
                "request_bound",
                Some(RefusalClass::TaskSpecInvalid),
            );
        }
    }

    let tasks = request
        .tasks
        .iter()
        .cloned()
        .map(task_spec)
        .collect::<Vec<_>>();

    let worker = Worker::spawn(client, true);
    let preflight_started = Instant::now();
    let Ok(first) = worker.updates.recv_timeout(limits.page_timeout) else {
        let mut receipt = base(
            ReceiptStatus::Refused,
            "preflight",
            Some(RefusalClass::InitialObservationUnavailable),
        );
        receipt.preflight.requests = 1;
        receipt.preflight.duration_ms = preflight_started.elapsed().as_millis();
        return receipt;
    };
    let preflight = match collect_pages(
        &worker,
        first,
        &request.expected_revision,
        limits,
        preflight_started,
    ) {
        Ok(pages) => pages,
        Err((class, view, metrics)) => {
            let mut receipt = base(ReceiptStatus::Refused, "preflight", Some(class));
            receipt.preflight = metrics;
            if let Some(view) = view.as_ref() {
                copy_signals(&mut receipt, view);
            }
            return receipt;
        }
    };

    if !valid_task_specs_against_board(&tasks, &preflight.rows) {
        let mut receipt = base(
            ReceiptStatus::Refused,
            "preflight",
            Some(RefusalClass::TaskSpecInvalid),
        );
        receipt.preflight = preflight.metrics;
        copy_signals(&mut receipt, &preflight.final_view);
        return receipt;
    }

    if worker.try_dispatch(Action::SubmitGraph(tasks)).is_err() {
        let mut receipt = base(
            ReceiptStatus::Refused,
            "dispatch",
            Some(RefusalClass::MutationDispatchRefused),
        );
        receipt.preflight = preflight.metrics;
        copy_signals(&mut receipt, &preflight.final_view);
        return receipt;
    }
    let mut dispatched = base(ReceiptStatus::Fenced, "settlement", None);
    dispatched.preflight = preflight.metrics;
    dispatched.mutation_dispatches = 1;
    let readback_started = Instant::now();
    let Ok(after_first) = worker.updates.recv_timeout(limits.page_timeout) else {
        dispatched.refusal_class = Some(RefusalClass::MutationOutcomeUnknown);
        dispatched.readback.requests = 1;
        dispatched.readback.duration_ms = readback_started.elapsed().as_millis();
        return dispatched;
    };
    copy_signals(&mut dispatched, &after_first);
    match after_first.last_task_mutation {
        Some(TaskMutationDisposition::Refused) => {
            dispatched.status = ReceiptStatus::Refused;
            dispatched.stage = "mutation";
            dispatched.refusal_class = Some(RefusalClass::MutationRefused);
            return dispatched;
        }
        Some(TaskMutationDisposition::OutcomeUnknown) | None => {
            dispatched.refusal_class = Some(RefusalClass::MutationOutcomeUnknown);
            return dispatched;
        }
        Some(TaskMutationDisposition::Applied) => {}
    }

    dispatched.readback.requests = 1;
    dispatched.readback.duration_ms = readback_started.elapsed().as_millis();
    let after_revision = after_first.revision.clone();
    dispatched.after_revision = Some(after_revision.clone());
    if revision_number(&after_revision)
        .zip(revision_number(&request.expected_revision))
        .is_none_or(|(after, before)| after <= before)
    {
        dispatched.status = ReceiptStatus::AppliedReadbackHeld;
        dispatched.stage = "readback";
        dispatched.refusal_class = Some(RefusalClass::ReadbackNotNewer);
        return dispatched;
    }
    let readback = match collect_pages(
        &worker,
        after_first,
        &after_revision,
        limits,
        readback_started,
    ) {
        Ok(pages) => pages,
        Err((class, view, metrics)) => {
            dispatched.status = ReceiptStatus::AppliedReadbackHeld;
            dispatched.stage = "readback";
            dispatched.refusal_class = Some(class);
            dispatched.readback = metrics;
            if let Some(view) = view.as_ref() {
                copy_signals(&mut dispatched, view);
            }
            return dispatched;
        }
    };
    dispatched.readback = readback.metrics;
    copy_signals(&mut dispatched, &readback.final_view);
    if !exact_readback(&request.tasks, &readback.rows) {
        dispatched.status = ReceiptStatus::AppliedReadbackHeld;
        dispatched.stage = "readback";
        dispatched.refusal_class = Some(RefusalClass::ReadbackMismatch);
        return dispatched;
    }
    dispatched.status = ReceiptStatus::Completed;
    dispatched.stage = "readback";
    dispatched.readback_complete = true;
    dispatched
}

fn collect_pages(
    worker: &Worker,
    mut view: View,
    expected_revision: &str,
    limits: Limits,
    started: Instant,
) -> Result<Pages, (RefusalClass, Option<View>, ObservationMetrics)> {
    let mut metrics = ObservationMetrics {
        requests: 1,
        ..ObservationMetrics::default()
    };
    let mut rows = Vec::new();
    let mut identities = BTreeSet::new();
    let mut previous: Option<(String, String)> = None;
    loop {
        metrics.pages += 1;
        metrics.duration_ms = started.elapsed().as_millis();
        let fail = |class, view, metrics| Err((class, Some(view), metrics));
        if started.elapsed() >= limits.duration {
            return fail(RefusalClass::DurationLimit, view, metrics);
        }
        if view.mutation_blocked {
            let class = if view.signals.refused > 0 {
                RefusalClass::ObservationRefused
            } else if view.signals.backend_errors > 0 {
                RefusalClass::ObservationError
            } else {
                RefusalClass::MutationBlocked
            };
            return fail(class, view, metrics);
        }
        if view.revision != expected_revision {
            return fail(RefusalClass::RevisionMismatch, view, metrics);
        }
        if metrics.pages > limits.pages {
            return fail(RefusalClass::PageLimit, view, metrics);
        }
        if view.rows.len() > 64 {
            return fail(RefusalClass::PageTooLarge, view, metrics);
        }
        if view.has_next && view.rows.is_empty() {
            return fail(RefusalClass::EmptyPageWithNext, view, metrics);
        }
        for row in &view.rows {
            let identity = (
                row.reference.task.clone(),
                row.reference.incarnation.clone(),
            );
            if previous.as_ref().is_some_and(|prior| identity <= *prior) {
                let class = if identities.contains(&identity) {
                    RefusalClass::DuplicateIdentity
                } else {
                    RefusalClass::IdentityOrder
                };
                return fail(class, view, metrics);
            }
            if !identities.insert(identity.clone()) {
                return fail(RefusalClass::DuplicateIdentity, view, metrics);
            }
            previous = Some(identity);
            metrics.rows += 1;
            metrics.estimated_bytes = metrics
                .estimated_bytes
                .saturating_add(estimated_row_bytes(row));
            if metrics.rows > limits.rows {
                return fail(RefusalClass::RowLimit, view, metrics);
            }
            if metrics.estimated_bytes > limits.bytes {
                return fail(RefusalClass::ByteLimit, view, metrics);
            }
        }
        rows.extend(view.rows.iter().cloned());
        if !view.has_next {
            metrics.duration_ms = started.elapsed().as_millis();
            return Ok(Pages {
                rows,
                metrics,
                final_view: view,
            });
        }
        if worker.try_dispatch(Action::NextPage).is_err() {
            return fail(RefusalClass::NextPageDispatchRefused, view, metrics);
        }
        metrics.requests += 1;
        view = match worker.updates.recv_timeout(limits.page_timeout) {
            Ok(next) => next,
            Err(_) => {
                metrics.duration_ms = started.elapsed().as_millis();
                return Err((RefusalClass::NextPageUnavailable, None, metrics));
            }
        };
    }
}

fn exact_readback(tasks: &[SubmittedTask], rows: &[Row]) -> bool {
    tasks.iter().all(|task| {
        let mut matches = rows.iter().filter(|row| row.reference.task == task.id);
        let Some(row) = matches.next() else {
            return false;
        };
        matches.next().is_none()
            && row.priority == task.priority
            && row.dependency_count == task.dependencies.len()
            && row.required_capability_count == task.capabilities.len()
            && row.attempt.is_none()
    })
}

fn valid_task_specs(tasks: &[TaskSpec]) -> bool {
    let request = ProtocolRequest {
        version: 1,
        command: Command::SubmitGraph {
            expected: Revision::Finite("0".into()),
            tasks: tasks.to_vec(),
        },
    };
    if request.validate(chronos_local::wire_limits()).is_err()
        || tasks.iter().any(|task| {
            task.max_attempts == 0
                || task.max_attempts > ENGINE_MAX_ATTEMPTS
                || task
                    .dependencies
                    .iter()
                    .any(|dependency| dependency == &task.id)
        })
    {
        return false;
    }
    let ids = tasks
        .iter()
        .map(|task| task.id.as_str())
        .collect::<BTreeSet<_>>();
    if ids.len() != tasks.len() {
        return false;
    }

    // Kahn's algorithm over proposed members only. Dependencies already owned
    // by Chronos are checked after the complete preflight observation.
    let mut remaining = ids.clone();
    while !remaining.is_empty() {
        let removable = remaining
            .iter()
            .copied()
            .filter(|id| {
                tasks
                    .iter()
                    .find(|task| task.id == **id)
                    .is_some_and(|task| {
                        task.dependencies
                            .iter()
                            .all(|dependency| !remaining.contains(dependency.as_str()))
                    })
            })
            .collect::<Vec<_>>();
        if removable.is_empty() {
            return false;
        }
        for id in removable {
            remaining.remove(id);
        }
    }
    true
}

fn validate_request(
    request: &SubmitGraphRequest,
    configured_profile_sha256: &str,
    configured_workstream: &str,
) -> Result<(), String> {
    if request.version != 2
        || request.profile_sha256 != configured_profile_sha256
        || request.workstream != configured_workstream
        || request.profile_sha256.len() != 64
        || !request
            .profile_sha256
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
        || request.workstream.is_empty()
        || revision_number(&request.expected_revision).is_none()
        || request.tasks.is_empty()
        || request.tasks.len() > chronos_model::MAX_SUBMIT_BATCH
    {
        return Err("request_bound_refused".into());
    }
    let tasks = request
        .tasks
        .iter()
        .cloned()
        .map(task_spec)
        .collect::<Vec<_>>();
    if !valid_task_specs(&tasks) {
        return Err("task_spec_refused".into());
    }
    Ok(())
}

fn valid_task_specs_against_board(tasks: &[TaskSpec], rows: &[Row]) -> bool {
    if rows.len().saturating_add(tasks.len()) > ENGINE_MAX_TASKS {
        return false;
    }
    let existing = rows
        .iter()
        .map(|row| row.reference.task.as_str())
        .collect::<BTreeSet<_>>();
    let proposed = tasks
        .iter()
        .map(|task| task.id.as_str())
        .collect::<BTreeSet<_>>();
    if proposed.iter().any(|id| existing.contains(id)) {
        return false;
    }
    if tasks.iter().any(|task| {
        task.dependencies.iter().any(|dependency| {
            !existing.contains(dependency.as_str()) && !proposed.contains(dependency.as_str())
        })
    }) {
        return false;
    }
    let existing_edges = rows
        .iter()
        .try_fold(0usize, |sum, row| sum.checked_add(row.dependency_count));
    let new_edges = tasks
        .iter()
        .try_fold(0usize, |sum, task| sum.checked_add(task.dependencies.len()));
    existing_edges
        .zip(new_edges)
        .and_then(|(existing, new)| existing.checked_add(new))
        .is_some_and(|total| total <= ENGINE_MAX_DEPENDENCY_EDGES)
}

fn estimated_row_bytes(row: &Row) -> usize {
    row.reference
        .task
        .len()
        .saturating_add(row.reference.incarnation.len())
        .saturating_add(64)
}

fn copy_signals(receipt: &mut Receipt, view: &View) {
    receipt.owner_requests = view.signals.requests;
    receipt.owner_refusals = view.signals.refused;
    receipt.owner_errors = view.signals.backend_errors;
    receipt.owner_saturated = view.signals.saturated;
}

fn task_spec(value: SubmittedTask) -> TaskSpec {
    TaskSpec {
        id: value.id,
        priority: value.priority,
        dependencies: value.dependencies,
        capabilities: value.capabilities,
        max_attempts: value.max_attempts,
        retry_safety: match value.retry_safety {
            SubmittedRetrySafety::FenceUnknown => RetrySafety::FenceUnknown,
            SubmittedRetrySafety::ConnectorIdempotent => RetrySafety::ConnectorIdempotent,
        },
    }
}

const fn nonclaims() -> [&'static str; 6] {
    [
        "done",
        "deploy",
        "rollout",
        "release",
        "production_fitness",
        "human_go",
    ]
}

fn revision_number(value: &str) -> Option<u64> {
    if value.is_empty()
        || value.len() > 20
        || !value.bytes().all(|byte| byte.is_ascii_digit())
        || (value.len() > 1 && value.starts_with('0'))
    {
        return None;
    }
    value.parse().ok()
}

fn sha256(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

fn derive_operation_id(request_bytes: &[u8]) -> Result<String, String> {
    let mut hasher = Sha256::new();
    hasher.update(OPERATION_ID_DOMAIN);
    hasher.update(request_bytes);
    operation_id_from_digest(hasher.finalize().into())
}

fn operation_id_from_digest(digest: [u8; 32]) -> Result<String, String> {
    let selected = &digest[..16];
    if selected.iter().all(|byte| *byte == 0) {
        return Err("operation_id_refused".into());
    }
    Ok(selected.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chronos_protocol::{
        Cursor, Outcome, Reference, Request, Response, Revision,
        workflow_v9::{self, ExecutionPhase, Status},
    };
    use std::{
        collections::VecDeque,
        sync::{Arc, Mutex},
    };

    const PROFILE_SHA256: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    #[derive(Clone)]
    struct Scripted {
        state: Arc<Mutex<Script>>,
    }
    struct Script {
        mutations: VecDeque<Result<Response, ()>>,
        pages: VecDeque<Result<workflow_v9::Response, ()>>,
        mutation_calls: usize,
        page_calls: usize,
    }
    impl WireClientV1 for Scripted {
        type Error = ();
        fn request(&mut self, _: Request) -> Result<Response, ()> {
            let mut s = self.state.lock().unwrap();
            s.mutation_calls += 1;
            s.mutations.pop_front().unwrap_or(Err(()))
        }
    }
    impl WorkflowWireClientV9 for Scripted {
        type Error = ();
        fn request_workflow_v9(
            &mut self,
            _: workflow_v9::Request,
        ) -> Result<workflow_v9::Response, ()> {
            let mut state = self.state.lock().unwrap();
            state.page_calls += 1;
            state.pages.pop_front().unwrap_or(Err(()))
        }
    }

    fn request(revision: &str) -> SubmitGraphRequest {
        SubmitGraphRequest {
            version: 2,
            profile_sha256: PROFILE_SHA256.into(),
            workstream: "Chronos".into(),
            expected_revision: revision.into(),
            tasks: vec![SubmittedTask {
                id: "target".into(),
                priority: 10,
                dependencies: vec![],
                capabilities: vec!["director".into()],
                max_attempts: 1,
                retry_safety: SubmittedRetrySafety::FenceUnknown,
            }],
        }
    }
    fn entry(n: usize) -> workflow_v9::Entry {
        workflow_v9::Entry {
            reference: Reference {
                task: format!("task-{n:04}"),
                incarnation: "1".into(),
            },
            snapshot: workflow_v9::Snapshot {
                status: Status::Open,
                blocker: None,
                execution_phase: ExecutionPhase::Ready,
                attempt_number: None,
                dependency_count: 0,
                required_capability_count: 0,
                priority: 0,
                max_attempts: 1,
            },
        }
    }
    fn target() -> workflow_v9::Entry {
        let mut value = entry(9999);
        value.reference.task = "target".into();
        value.snapshot.priority = 10;
        value.snapshot.required_capability_count = 1;
        value
    }
    fn page(revision: &str, entries: Vec<workflow_v9::Entry>, more: bool) -> workflow_v9::Response {
        let next = more.then(|| Cursor {
            revision: Revision::Finite(revision.into()),
            after: entries
                .last()
                .map(|entry| entry.reference.clone())
                .unwrap_or_else(|| Reference {
                    task: "cursor".into(),
                    incarnation: "1".into(),
                }),
        });
        workflow_v9::Response {
            version: 9,
            outcome: workflow_v9::Outcome::Page {
                revision: Revision::Finite(revision.into()),
                entries,
                next,
            },
        }
    }
    fn scripted(
        pages: Vec<Result<workflow_v9::Response, ()>>,
        mutations: Vec<Result<Response, ()>>,
    ) -> (Scripted, Arc<Mutex<Script>>) {
        let state = Arc::new(Mutex::new(Script {
            pages: pages.into(),
            mutations: mutations.into(),
            mutation_calls: 0,
            page_calls: 0,
        }));
        (
            Scripted {
                state: state.clone(),
            },
            state,
        )
    }
    fn applied() -> Result<Response, ()> {
        Ok(Response {
            version: 1,
            outcome: Outcome::Applied {},
        })
    }
    fn mutation_refused() -> Result<Response, ()> {
        Ok(Response {
            version: 1,
            outcome: Outcome::Refused {
                failure: chronos_protocol::Failure::Refused {
                    code: chronos_protocol::FailureCode::UnknownDependency,
                },
            },
        })
    }
    fn refused() -> Result<workflow_v9::Response, ()> {
        Ok(workflow_v9::Response {
            version: 9,
            outcome: workflow_v9::Outcome::Refused {
                code: workflow_v9::RefusalCode::Unavailable,
            },
        })
    }
    fn run(client: Scripted, request: SubmitGraphRequest) -> Receipt {
        execute(
            "11111111111111111111111111111111",
            PROFILE_SHA256,
            "Chronos",
            client,
            request,
            "sha256:request".into(),
            "sha256:graph".into(),
        )
    }
    fn split_pages(
        revision: &str,
        count: usize,
        include_target: bool,
    ) -> Vec<Result<workflow_v9::Response, ()>> {
        let mut all = (0..count).map(entry).collect::<Vec<_>>();
        if include_target {
            all.push(target());
            all.sort_by(|a, b| a.reference.task.cmp(&b.reference.task));
        }
        let chunks = all.chunks(64).map(|c| c.to_vec()).collect::<Vec<_>>();
        let last = chunks.len();
        chunks
            .into_iter()
            .enumerate()
            .map(|(i, c)| Ok(page(revision, c, i + 1 < last)))
            .collect()
    }

    #[test]
    fn renderer_is_pure_canonical_and_deterministic() {
        let source_tasks = request("7").tasks;
        let retained = source_tasks.clone();
        let first = render(PROFILE_SHA256, "Chronos", "7", source_tasks).unwrap();
        let second = render(PROFILE_SHA256, "Chronos", "7", retained.clone()).unwrap();

        assert_eq!(first, second);
        assert_eq!(retained, request("7").tasks);
        assert_eq!(first.operation_id, "f3086a6aab9626b6164942d29ba12989");
        assert_eq!(
            first.request_sha256,
            "sha256:fdb149ef8eec3583ab6c2a56da9ddd7b1849d4b4daebbf61e6bce8891dd35c3a"
        );
        assert_eq!(
            first.graph_sha256,
            "sha256:bc0ea2d511e62c6de189d93babb4acde60c5c2b7f3a715a871398a40b53121b4"
        );
        assert_eq!(first.operation_id.len(), 32);
        assert!(
            first
                .operation_id
                .bytes()
                .all(|byte| { byte.is_ascii_digit() || matches!(byte, b'a'..=b'f') })
        );
        assert_eq!(first.request_sha256, sha256(&first.request_bytes));
        let (decoded, operation_id, request_sha256, graph_sha256) =
            decode(&first.request_bytes).unwrap();
        assert_eq!(decoded, request("7"));
        assert_eq!(operation_id, first.operation_id);
        assert_eq!(request_sha256, first.request_sha256);
        assert_eq!(graph_sha256, first.graph_sha256);
        assert_eq!(
            first.operation_id,
            derive_operation_id(&first.request_bytes).unwrap()
        );
    }

    #[test]
    fn strict_decoder_refuses_unknown_fields() {
        let rendered = render(PROFILE_SHA256, "Chronos", "7", request("7").tasks).unwrap();
        let mut value: serde_json::Value = serde_json::from_slice(&rendered.request_bytes).unwrap();
        value["requester_selected_operation"] = serde_json::json!("bypass");
        let bytes = serde_json::to_vec(&value).unwrap();
        assert_eq!(decode(&bytes), Err("request_malformed".into()));
    }

    #[test]
    fn renderer_refuses_noncanonical_request_bounds() {
        assert_eq!(
            render("sha256:not-a-profile", "Chronos", "7", request("7").tasks),
            Err("request_bound_refused".into())
        );
        assert_eq!(
            render(PROFILE_SHA256, "Chronos", "07", request("7").tasks),
            Err("request_bound_refused".into())
        );
        assert_eq!(
            render(PROFILE_SHA256, "Chronos", "7", Vec::new()),
            Err("request_bound_refused".into())
        );
    }

    #[test]
    fn operation_id_is_bound_to_every_request_byte() {
        let rendered = render(PROFILE_SHA256, "Chronos", "7", request("7").tasks).unwrap();
        for index in 0..rendered.request_bytes.len() {
            let mut changed = rendered.request_bytes.clone();
            changed[index] ^= 1;
            assert_ne!(
                derive_operation_id(&changed).unwrap(),
                rendered.operation_id,
                "byte {index} did not affect operation identity"
            );
        }
        assert_eq!(
            operation_id_from_digest([0; 32]),
            Err("operation_id_refused".into())
        );
    }

    #[test]
    fn boundary_64_applies_once() {
        assert_completed(64);
    }
    #[test]
    fn boundary_65_applies_once() {
        assert_completed(65);
    }
    #[test]
    fn observed_71_applies_once() {
        assert_completed(71);
    }
    fn assert_completed(count: usize) {
        let mut pages = split_pages("7", count, false);
        pages.extend(split_pages("8", count, true));
        let (client, state) = scripted(pages, vec![applied()]);
        let receipt = run(client, request("7"));
        assert_eq!(receipt.status, ReceiptStatus::Completed);
        assert_eq!(receipt.mutation_dispatches, 1);
        assert_eq!(state.lock().unwrap().mutation_calls, 1);
    }

    #[test]
    fn malformed_task_specs_refuse_before_any_owner_request() {
        let mut cases = Vec::new();
        let mut empty = request("7");
        empty.tasks[0].id.clear();
        cases.push(empty);
        let mut no_attempt = request("7");
        no_attempt.tasks[0].max_attempts = 0;
        cases.push(no_attempt);
        let mut too_many_attempts = request("7");
        too_many_attempts.tasks[0].max_attempts = ENGINE_MAX_ATTEMPTS + 1;
        cases.push(too_many_attempts);
        let mut long_id = request("7");
        long_id.tasks[0].id = "x".repeat(257);
        cases.push(long_id);
        let mut duplicate_ids = request("7");
        duplicate_ids.tasks.push(duplicate_ids.tasks[0].clone());
        cases.push(duplicate_ids);
        let mut duplicate_dependencies = request("7");
        duplicate_dependencies.tasks[0].dependencies = vec!["a".into(), "a".into()];
        cases.push(duplicate_dependencies);
        let mut duplicate_capabilities = request("7");
        duplicate_capabilities.tasks[0].capabilities = vec!["a".into(), "a".into()];
        cases.push(duplicate_capabilities);
        let mut self_dependency = request("7");
        self_dependency.tasks[0].dependencies = vec!["target".into()];
        cases.push(self_dependency);
        let mut cycle = request("7");
        cycle.tasks[0].id = "a".into();
        cycle.tasks[0].dependencies = vec!["b".into()];
        let mut b = cycle.tasks[0].clone();
        b.id = "b".into();
        b.dependencies = vec!["a".into()];
        cycle.tasks.push(b);
        cases.push(cycle);

        for request in cases {
            let (client, state) = scripted(vec![], vec![]);
            let receipt = run(client, request);
            assert_eq!(receipt.refusal_class, Some(RefusalClass::TaskSpecInvalid));
            let state = state.lock().unwrap();
            assert_eq!(state.page_calls, 0);
            assert_eq!(state.mutation_calls, 0);
        }
    }

    #[test]
    fn unknown_dependency_refuses_after_complete_preflight_without_mutation() {
        let mut value = request("7");
        value.tasks[0].dependencies = vec!["absent".into()];
        let (client, state) = scripted(vec![Ok(page("7", vec![entry(0)], false))], vec![]);
        let receipt = run(client, value);
        assert_eq!(receipt.refusal_class, Some(RefusalClass::TaskSpecInvalid));
        assert_eq!(state.lock().unwrap().mutation_calls, 0);
    }

    #[test]
    fn existing_task_identity_refuses_after_complete_preflight_without_mutation() {
        let mut value = request("7");
        value.tasks[0].id = "task-0000".into();
        let (client, state) = scripted(vec![Ok(page("7", vec![entry(0)], false))], vec![]);
        let receipt = run(client, value);
        assert_eq!(receipt.refusal_class, Some(RefusalClass::TaskSpecInvalid));
        assert_eq!(state.lock().unwrap().mutation_calls, 0);
    }

    #[test]
    fn mutation_refusal_is_distinct_and_never_retried() {
        let (client, state) = scripted(split_pages("7", 1, false), vec![mutation_refused()]);
        let receipt = run(client, request("7"));
        assert_eq!(receipt.status, ReceiptStatus::Refused);
        assert_eq!(receipt.refusal_class, Some(RefusalClass::MutationRefused));
        assert_eq!(receipt.mutation_retries, 0);
        assert_eq!(state.lock().unwrap().mutation_calls, 1);
    }

    #[test]
    fn mutation_outcome_unknown_is_fenced_and_never_retried() {
        let (client, state) = scripted(split_pages("7", 1, false), vec![Err(())]);
        let receipt = run(client, request("7"));
        assert_eq!(receipt.status, ReceiptStatus::Fenced);
        assert_eq!(
            receipt.refusal_class,
            Some(RefusalClass::MutationOutcomeUnknown)
        );
        assert_eq!(receipt.mutation_retries, 0);
        assert_eq!(state.lock().unwrap().mutation_calls, 1);
    }

    #[test]
    fn revision_drift_refuses_before_mutation() {
        let pages = vec![
            Ok(page("7", (0..64).map(entry).collect(), true)),
            Ok(page("8", vec![entry(64)], false)),
        ];
        let (client, state) = scripted(pages, vec![]);
        let receipt = run(client, request("7"));
        assert_eq!(receipt.refusal_class, Some(RefusalClass::RevisionMismatch));
        assert_eq!(state.lock().unwrap().mutation_calls, 0);
    }
    #[test]
    fn duplicate_loop_refuses_before_mutation() {
        let first = (0..64).map(entry).collect::<Vec<_>>();
        let pages = vec![
            Ok(page("7", first.clone(), true)),
            Ok(page("7", first, false)),
        ];
        let (client, state) = scripted(pages, vec![]);
        let receipt = run(client, request("7"));
        assert_eq!(receipt.refusal_class, Some(RefusalClass::DuplicateIdentity));
        assert_eq!(state.lock().unwrap().mutation_calls, 0);
    }
    #[test]
    fn empty_next_refuses_before_mutation() {
        let (client, state) = scripted(vec![Ok(page("7", vec![], true))], vec![]);
        let receipt = run(client, request("7"));
        assert_eq!(receipt.refusal_class, Some(RefusalClass::EmptyPageWithNext));
        assert_eq!(state.lock().unwrap().mutation_calls, 0);
    }
    #[test]
    fn page_two_error_refuses_before_mutation() {
        let (client, state) = scripted(
            vec![Ok(page("7", (0..64).map(entry).collect(), true)), Err(())],
            vec![],
        );
        let receipt = run(client, request("7"));
        assert_eq!(receipt.refusal_class, Some(RefusalClass::ObservationError));
        assert_eq!(state.lock().unwrap().mutation_calls, 0);
    }
    #[test]
    fn page_two_refusal_refuses_before_mutation() {
        let (client, state) = scripted(
            vec![Ok(page("7", (0..64).map(entry).collect(), true)), refused()],
            vec![],
        );
        let receipt = run(client, request("7"));
        assert_eq!(
            receipt.refusal_class,
            Some(RefusalClass::ObservationRefused)
        );
        assert_eq!(state.lock().unwrap().mutation_calls, 0);
    }
    #[test]
    fn order_substitution_refuses_before_mutation() {
        let (client, state) =
            scripted(vec![Ok(page("7", vec![entry(1), entry(0)], false))], vec![]);
        let receipt = run(client, request("7"));
        assert_eq!(receipt.refusal_class, Some(RefusalClass::IdentityOrder));
        assert_eq!(state.lock().unwrap().mutation_calls, 0);
    }
    #[test]
    fn page_bound_plus_one_refuses_without_dispatch() {
        let limits = Limits {
            pages: 1,
            ..Limits::default()
        };
        let (client, state) = scripted(split_pages("7", 65, false), vec![]);
        let receipt = execute_with_limits(
            "11111111111111111111111111111111",
            PROFILE_SHA256,
            "Chronos",
            client,
            request("7"),
            "r".into(),
            "g".into(),
            limits,
        );
        assert_eq!(receipt.refusal_class, Some(RefusalClass::PageLimit));
        assert_eq!(state.lock().unwrap().mutation_calls, 0);
    }
    #[test]
    fn byte_bound_plus_one_refuses_without_dispatch() {
        let limits = Limits {
            bytes: 1,
            ..Limits::default()
        };
        let (client, state) = scripted(vec![Ok(page("7", vec![entry(0)], false))], vec![]);
        let receipt = execute_with_limits(
            "11111111111111111111111111111111",
            PROFILE_SHA256,
            "Chronos",
            client,
            request("7"),
            "r".into(),
            "g".into(),
            limits,
        );
        assert_eq!(receipt.refusal_class, Some(RefusalClass::ByteLimit));
        assert_eq!(state.lock().unwrap().mutation_calls, 0);
    }
    #[test]
    fn duration_bound_refuses_without_dispatch() {
        let limits = Limits {
            duration: Duration::ZERO,
            ..Limits::default()
        };
        let (client, state) = scripted(vec![Ok(page("7", vec![], false))], vec![]);
        let receipt = execute_with_limits(
            "11111111111111111111111111111111",
            PROFILE_SHA256,
            "Chronos",
            client,
            request("7"),
            "r".into(),
            "g".into(),
            limits,
        );
        assert_eq!(receipt.refusal_class, Some(RefusalClass::DurationLimit));
        assert_eq!(state.lock().unwrap().mutation_calls, 0);
    }
    #[test]
    fn post_apply_partial_holds_without_replay() {
        let mut pages = split_pages("7", 65, false);
        pages.push(Ok(page("8", (0..64).map(entry).collect(), true)));
        pages.push(Err(()));
        let (client, state) = scripted(pages, vec![applied()]);
        let receipt = run(client, request("7"));
        assert_eq!(receipt.status, ReceiptStatus::AppliedReadbackHeld);
        assert_eq!(receipt.mutation_retries, 0);
        assert_eq!(state.lock().unwrap().mutation_calls, 1);
    }
    #[test]
    fn post_apply_revision_drift_holds_without_replay() {
        let mut pages = split_pages("7", 65, false);
        pages.push(Ok(page("8", (0..64).map(entry).collect(), true)));
        pages.push(Ok(page("9", vec![target()], false)));
        assert_post_apply_hold(pages, RefusalClass::RevisionMismatch);
    }
    #[test]
    fn post_apply_refusal_holds_without_replay() {
        let mut pages = split_pages("7", 65, false);
        pages.push(Ok(page("8", (0..64).map(entry).collect(), true)));
        pages.push(refused());
        assert_post_apply_hold(pages, RefusalClass::ObservationRefused);
    }
    #[test]
    fn post_apply_unavailable_holds_without_replay() {
        let mut pages = split_pages("7", 65, false);
        pages.push(Ok(page("8", (0..64).map(entry).collect(), true)));
        pages.push(Err(()));
        assert_post_apply_hold(pages, RefusalClass::ObservationError);
    }
    #[test]
    fn post_apply_loop_holds_without_replay() {
        let mut pages = split_pages("7", 65, false);
        let first = (0..64).map(entry).collect::<Vec<_>>();
        pages.push(Ok(page("8", first.clone(), true)));
        pages.push(Ok(page("8", first, false)));
        assert_post_apply_hold(pages, RefusalClass::DuplicateIdentity);
    }
    #[test]
    fn post_apply_duplicate_holds_without_replay() {
        let mut pages = split_pages("7", 65, false);
        pages.push(Ok(page("8", (0..64).map(entry).collect(), true)));
        pages.push(Ok(page("8", vec![entry(63)], false)));
        assert_post_apply_hold(pages, RefusalClass::DuplicateIdentity);
    }
    #[test]
    fn post_apply_missing_task_holds_without_replay() {
        let mut pages = split_pages("7", 65, false);
        pages.extend(split_pages("8", 65, false));
        assert_post_apply_hold(pages, RefusalClass::ReadbackMismatch);
    }
    #[test]
    fn post_apply_field_mismatch_holds_without_replay() {
        let mut pages = split_pages("7", 65, false);
        let mut wrong = target();
        wrong.snapshot.priority = 11;
        let mut after = (0..65).map(entry).collect::<Vec<_>>();
        after.push(wrong);
        after.sort_by(|a, b| a.reference.task.cmp(&b.reference.task));
        let chunks = after
            .chunks(64)
            .map(|chunk| chunk.to_vec())
            .collect::<Vec<_>>();
        let count = chunks.len();
        pages.extend(
            chunks
                .into_iter()
                .enumerate()
                .map(|(index, entries)| Ok(page("8", entries, index + 1 < count))),
        );
        assert_post_apply_hold(pages, RefusalClass::ReadbackMismatch);
    }

    fn assert_post_apply_hold(
        pages: Vec<Result<workflow_v9::Response, ()>>,
        expected: RefusalClass,
    ) {
        let (client, state) = scripted(pages, vec![applied()]);
        let receipt = run(client, request("7"));
        assert_eq!(receipt.status, ReceiptStatus::AppliedReadbackHeld);
        assert_eq!(receipt.refusal_class, Some(expected));
        assert_eq!(receipt.mutation_dispatches, 1);
        assert_eq!(receipt.mutation_retries, 0);
        assert_eq!(state.lock().unwrap().mutation_calls, 1);
    }
    #[test]
    fn post_apply_mismatch_holds_without_replay() {
        let mut pages = split_pages("7", 65, false);
        pages.extend(split_pages("8", 65, false));
        let (client, state) = scripted(pages, vec![applied()]);
        let receipt = run(client, request("7"));
        assert_eq!(receipt.refusal_class, Some(RefusalClass::ReadbackMismatch));
        assert_eq!(state.lock().unwrap().mutation_calls, 1);
    }
    #[test]
    fn row_bound_plus_one_refuses_without_dispatch() {
        let limits = Limits {
            rows: 64,
            ..Limits::default()
        };
        let (client, state) = scripted(split_pages("7", 65, false), vec![]);
        let receipt = execute_with_limits(
            "11111111111111111111111111111111",
            PROFILE_SHA256,
            "Chronos",
            client,
            request("7"),
            "r".into(),
            "g".into(),
            limits,
        );
        assert_eq!(receipt.refusal_class, Some(RefusalClass::RowLimit));
        assert_eq!(state.lock().unwrap().mutation_calls, 0);
    }
}
