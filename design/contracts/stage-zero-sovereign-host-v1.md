# Stage 0 Sovereign Host Contract v1

Status: candidate design; not owner-qualified or ratified.

## Purpose

This contract defines the smallest honest host boundary around the already-canonical
`pantheon-sovereign-effect-settlement` law. The host is a thin supervisor. It binds
one request to current owner truth, evaluates one non-authoritative candidate,
delegates settlement to the existing sovereign-effect protocol, re-observes the
authoritative commit, and projects a continuation receipt.

It is not a scheduler, a second effect engine, a generic workflow runtime, or an
owner of domain effects. Candidate evaluation, owner action, transition commit,
signal delivery, and continuation are different facts.

## Admission status and accountable ensemble

The present ensemble is sufficient to draft and adversarially review this contract,
but not to ratify it. Ratification requires explicit disposition from:

- the accountable operation-registry and transition-journal owner;
- Aegis's authority, authentication, session, revocation, and human-gate owner;
- each admitted obligation-evidence owner and sovereign action owner;
- the Keystone durability and recovery owner;
- Hermes, Oculus, and distributed-systems owners;
- an independent IV&V owner, human advocate, and accountable sponsor.

The first concrete component profile additionally requires its actual business or
domain decision owner and an affected operator representative. A generic advocate
or sponsor cannot attest another owner's domain semantics.

The sponsor's acceptance cannot substitute for an owner's operational truth. A
reviewer cannot invent an owner's atomicity, fencing, consistency, or recovery
guarantees. Missing, ambiguous, or unavailable owner standing keeps qualification
pending; a definitive incompatibility produces a local refusal.

## Canonical law and boundaries

The host composes, rather than duplicates:

- `pantheon-stage-zero-kernel-admission` and its canonical oracle for pure candidate
  evaluation;
- `pantheon-sovereign-effect-settlement` for prepare, authorize, act, observe,
  compare-and-commit, and signal recovery;
- `pantheon-recursive-frame-settlement` for parent-only consumption of a returned
  child result;
- `aegis-current-principal-observation` for current identity and authority;
- owner-native operation, journal, evidence, and action contracts.

The operation registry and transition journal are well-founded Bool primitives.
They must be independently qualified and must not recursively invoke this host to
provide the durability on which this host depends.

## Closed host turn

The host machine has these states:

1. `turn-bound`
2. `current-position-observed`
3. `candidate-qualified`
4. `settlement-bound`
5. `turn-pending`
6. `commit-reobserved`
7. `continuation-returned`
8. `turn-refused`

The only authoritative advancement occurs at `commit-reobserved`. A candidate,
prepared operation, owner result, emitted signal, metric, log, or trace is not an
advancement.

## HostTurnRequestV1

The request is finite and canonical. It binds:

- contract version;
- request identity and canonical request digest;
- authenticated session handle, never a caller-supplied principal;
- machine instance and exact Rune, typed-IR, Smith, and executable lineage;
- owner-native expected position token, including state, opaque revision or
  frontier, and prior-commit reference;
- destination-only selection when selection is required;
- exact obligation-evidence references;
- required resolver, effect-catalog, and owner-contract versions.

The host separately observes its current incarnation and owner-native fencing epoch
from the fence owner. Neither is caller input. The fence is bound to operation
admission, action admission, transition commit, and recovery.

The request cannot supply a signal, current-state assertion, evidence verdict,
effect classification, owner result, transition commit, or prior receipt as
authority. Identifiers are correlation handles, never bearer capabilities.

## Closed resolver and classification registries

Every obligation key resolves through a versioned registry:

```text
obligation key
  -> authoritative owner and query contract
  -> owner-native observation
  -> freshness, scope, identity, and authority validation
  -> pure adapter verdict
```

A missing resolver is unsupported, not false. An unavailable, ambiguous, stale, or
inconclusive resolver is pending, not success.

Effect classification is keyed by exact machine lineage, source, and destination.
The generated signal is checked against the classification but is never its lookup
key. The alternatives are closed:

- `EvaluationOnly`
- `OwnerEffect { sovereign_owner, bounded_action, authority_scope,
  observation_contract, recovery_route }`

## Adapter-facing owner capabilities

The host depends on separate, explicit semantic capabilities:

```text
PositionOwner.observe_current
FenceOwner.observe_current_incarnation
EvidenceOwner.observe_obligation
OperationRegistry.admit_operation_or_return_prior
OperationRegistry.observe_operation
IdentityOwner.observe_current_principal_and_standing
HumanGateOwner.observe_current_applicability_and_disposition
AuthorityOwner.observe_current_authority
AuthorityOwner.issue_decision_or_return_prior
AuthorityOwner.observe_decision
ActionAdmissionOwner.consume_decision_and_admit_action_or_return_prior
ActionAdmissionOwner.observe_admission
SovereignActionOwner.observe_action
TransitionJournal.commit_transition_or_return_prior
TransitionJournal.observe_commit
SignalOwner.admit_signal_or_return_prior
SignalOwner.observe_signal
ContinuationProjector.project_from_confirmed_commit
```

These names describe host-side adapter roles, not mandatory public component API
names or storage designs. Each accountable component owner maps them to, or rejects
them against, its native types and operations. Pantheon cannot require an owner to
invent UUIDs, revision strings, methods, or durability semantics to fit this shape.

Each mutating port admits exact canonical bytes under one identity or returns the
same prior truth. Reuse of an identity with different bytes is a refusal. Owner
results are closed as `Succeeded`, `Refused`, `NoEffect`, `AbnormalEffect`, or
`Unknown`. `advance` performs at most one FSM edge and at most one owner effect;
`reconcile` performs lookup only.

The authority decision is inert. One named action-admission owner must atomically
re-observe the owner-native current principal, standing, gate applicability, and
unwithdrawn disposition; revalidate current authority; consume the exact decision;
and admit or return prior truth for the same operation. A concrete profile may co-locate that capability with
the authority owner or sovereign action owner, or use an owner-qualified proven
atomic transaction. A cross-owner read followed by an independent write is not an
admitted implementation of this capability.

Every concrete mutating adapter binds the current owner-observed fence. A stale
pre-restart incarnation cannot admit an operation, act, commit, or recover.

Fence rollover does not rewrite an outstanding operation's canonical bytes. A new
incarnation may reconcile and, where safe, finish only the original transition
commit after the operation owner atomically claims or transfers recovery ownership,
fences the prior incarnation, and returns an owner-native adoption proof. Missing
or ambiguous transfer evidence remains pending; a definitive ownership conflict
refuses. The adoption proof is recovery authority, never authority for another
sovereign action.

Keystone `CheckpointStore` and `CommitGate`, or a stronger separately qualified
owner mechanism, are the preferred durability base. The in-memory lifecycle
`HostRegistry` is not durable truth.

## Pending and recovery

Pending phases are closed:

- `position-unavailable`
- `evidence-unavailable`
- `classification-unavailable`
- `admission-unavailable`
- `child-authority-pending`
- `action-admission-unknown`
- `admitted-action-result-unknown`
- `transition-commit-unknown`
- `commit-reobservation-unavailable`
- `recovery-ownership-unresolved`

`signal-recovery-outstanding` is a linked, nonblocking obligation after a confirmed
commit; it is not a host-turn pending phase and cannot prevent continuation.

`child-authority-pending` is a host-visible routing label only. Unresolved authority
and every substantive recovery fact remain inside the canonical sovereign-effect
child after the operation is prepared. The strengthened child candidate exposes
explicit same-operation authority pending, resumption, zero-action action-admission pending,
and refusal paths. A profile may consume them only after the exact child version and
its owner contracts qualify; the supervisor must not invent a parallel saga.

Every pending record retains the exact request, operation, transition, possible
effect identities, known observations, resolution owner, safe next owner-native
lookup, and whether new action is prohibited.

A read-only operator projection also orients the human without becoming control
truth: what is blocked, the consequence, whether action is prohibited, the
accountable resolution owner, the safe next action, escalation route, and linked
Chronos resolution item. A blocked item without a resolution link is incomplete.

After possible action delivery, the host cannot evaluate a new candidate, allocate
a new operation, or retry the action until the original operation and commit have
been reconciled. Timeouts are unknown, never absence. Telemetry is not recovery
truth. A source-position change after an external effect cannot apply that result
to the new source; it becomes attributable abnormal evidence requiring disposition
or compensation.

An unknown action-admission reply is resolved first by `observe_admission`: exact
presence restores the child's `action-admitted` frontier, exact absence with an
unconsumed decision restores its `authority-pending` frontier for complete fresh
revalidation, and a consumed-without-admission or identity conflict refuses. An
unknown commit reply is resolved by `observe_commit`. An unknown admitted-action
result is resolved by `observe_action`. Signal recovery occurs only from a confirmed
commit. Hermes `ReplayHistoryLost` is not absence. Restart must establish a fresh
incarnation or fence before serving new work.

If owner lookup resolves an unknown admitted action as successful while transition lookup
proves the original commit absent, the same sovereign child resumes at its retained
owner result and may attempt only the original idempotent transition commit. It may
not perform another owner action or allocate a replacement operation.

For successor concurrency, each component profile must prove exactly one model:

- a per-instance lease/fence prevents later transitions until continuation
  projection; or
- `observe_commit` returns the immutable historical successor and an owner-native
  descendant proof shows that the current frontier follows the same uninterrupted
  commit chain.

Plain equality against an unconstrained current frontier is insufficient.

## Refusal families

Closed local refusals include:

- absent authentication or current session;
- contract or lineage mismatch;
- expected-position conflict;
- invalid, stale, misbound, duplicate, extra, denied, or unsupported evidence;
- no eligible transition, missing selection, or ineligible selection;
- missing, ambiguous, stale, or unsupported effect classification;
- authority denial or capability-scope mismatch;
- operation identity reused with different bytes;
- definitive owner refusal, no-effect, or abnormal effect;
- transition conflict or commit/re-observation integrity mismatch;
- resource-bound refusal;
- internal deterministic-adapter failure.

A technical refusal is evidence for the governing frame. It is not automatically a
terminal business refusal, parent refusal, human rejection, or rollout decision.

## ContinuationReceiptV1

The receipt is a canonical projection of the durable transition commit, not a
second mutable truth store. It binds:

- contract and owner identity;
- request identity and digest;
- machine instance and exact lineage;
- predecessor position token;
- candidate identity, destination, generated signal, evidence-set digest, and
  classification digest;
- settlement operation and owner-result reference;
- transition-commit identity;
- re-observed successor position token;
- the stable signal-obligation identity, signal owner, schema and codec versions,
  canonical payload digest, immutable creation time, and exact bytes or immutable
  reconstruction snapshot derived from the commit, never mutable delivery status;
- receipt digest and authenticated owner route.

The authenticated owner route is a versioned owner/contract locator only. It
contains no credential, bearer token, endpoint secret, or ambient capability.

The receipt is authoritative historical evidence of that commit. It is not bearer
authorization, proof of the current frontier, parent completion, acceptance, or
rollout approval. Every consumer re-observes its own current owner position. Replay
returns identical receipt bytes; `newly_committed` versus `prior_equivalent` is
delivery metadata and is not encoded in the receipt.

## Bounds

Stage 0 refuses before exceeding a finite, versioned, owner-qualified bound
manifest. Host-owned correlation identifiers may have host-defined canonical
widths. Operation, transition, commit, revision, frontier, fence, and receipt
identities remain opaque owner-native canonical bytes with owner-admitted finite
bounds. Qualification fixtures may propose numeric limits, but fixture values are
not canonical owner contracts. No string revision or invented UUID replaces an
owner-native type.

## Human gates and authority

Authentication, authorization, action admission, and human acceptance are distinct.
Authority-decision issue is inert and is not a bearer capability or the revocation
linearization point. Authority is checked atomically by the named action-admission
owner at `consume_decision_and_admit_action_or_return_prior` against the exact
request, operation, decision, artifact, scope, lineage, owner-observed current
principal and standing, current session/revocation epoch, current fence, current
human-gate applicability and gate-owner contract, and unwithdrawn disposition for
every applicable gate. Unknown applicability remains pending. A principal, standing,
gate, disposition, revocation, or another bound change before that atomic admission
denies it. A later revocation prevents new admission
under the stale epoch but does not retroactively cancel the already-admitted action.
A lost admission reply is reconciled by the original operation identity and may not
cause decision consumption, action admission, or action to be retried.
For an applicable human gate, Aegis proves the current principal, challenge, scope,
presence, session, and revocation state. The accountable human gate owner—not
Aegis—supplies the substantive approve, reject, or defer disposition. Unknown gate
applicability is treated as applicable and pending. No host receipt grants rollout
or go/no-go authority.

## Instrumentation

Oculus receives content-minimal, closed-label observations. They never participate
in verdicts or recovery decisions.

- RED: request rate, refusal/error rate, phase and end-to-end duration;
- USE: utilization, saturation, and errors for resolver, operation registry,
  authority, action owner, journal, and signal boundaries;
- golden signals: latency, traffic, errors, saturation;
- protocol facts: unique operations, unique commits, equivalent replays, pending
  reconciliations, pending dwell, lost replies, identity conflicts, stale-frontier
  conflicts, owner unknowns, and signal-recovery backlog.

Retries are not counted as commits. Signal delivery is not counted as advancement.
Labels contain no commands, evidence contents, credentials, prompts, or outputs.

## Qualification obligations

Before any implementation is called an authoritative host, evidence must prove:

1. exact lineage and canonical-byte stability;
2. owner admission, atomic consume-decision-and-admit-or-return-prior semantics,
   and lost-admission recovery for exact present, absent, and contract-violation truth;
3. candidate-not-commit and owner-result-not-advancement separation;
4. issue-to-admission changes in current principal, standing, authority, revocation,
   gate applicability, gate-owner contract, approval, and approval withdrawal;
5. operation and commit identity collision refusal;
6. no blind retry across every crash cut and lost reply;
7. compare-and-commit against the observed owner frontier;
8. commit and successor re-observation before continuation;
9. identical continuation bytes on replay;
10. signal recovery cannot block authoritative advancement;
11. restart fencing and stale-incarnation refusal;
12. bounded resource refusal and content-minimal instrumentation;
13. owner-native split-brain, transfer, and consistency semantics for any
    distributed claim;
14. generated tests from a qualification Rune plus independent adversarial IV&V.

The adverse matrix explicitly includes stale pre-restart incarnations, authority
or human-disposition revocation at action admission, action-known/commit-absent
recovery, concurrent successor advancement under the selected concurrency model,
and Hermes `ReplayHistoryLost`. History loss never proves nondelivery: the confirmed
transition remains advanced, the stable signal obligation remains outstanding or
escalated, and neither owner action nor transition commit is repeated.

## Nonclaims

This candidate does not claim that the current `HostRegistry` is durable, that a
generic distributed-safe operation registry exists, that any component profile is
already admitted, that telemetry settles uncertainty, or that an executable host
has been implemented. The first implementation slice is the smallest independently
qualified operation-registry and transition-journal primitive, followed by one
concrete owner profile. No generic effects framework is authorized by this design.

The two prior canonical-child gaps now have explicit candidate states and edges in
sovereign-effect settlement rather than supervisor workarounds. They remain
qualification blockers until the exact strengthened source, independent trace and
mutation oracle, generated projection, authority-decision contract, signal-owner
contract, and hostile recovery evidence pass. No end-to-end authority or signal
recovery claim follows from structural legality alone.
