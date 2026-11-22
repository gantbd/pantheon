# Vellum change-set operation certainty review matrix v1

Date: 2026-11-21

Status: reviewer-owned immutable oracle candidate

## Purpose and independence

This matrix is an independently authored review oracle for the future frozen
Vellum revision-bound change-set owner CODE and TEST Runes. It was prepared
without reading or editing the in-flight revision. It is not derived from an
implementation, generated controller, telemetry stream, or owner result.

The matrix governs two different effectful operations:

| Phase | Operation identity | Canonical input digest |
| --- | --- | --- |
| Private proposal custody | `proposal_operation_id` | `proposal_input_digest` binds the exact owner incarnation, workspace snapshot, ordered closed read/write sets, base revisions and digests, proposed bytes, semantic diff, validation and compiler lineage, limits, and proposal action/resource. |
| Logical publication | `publication_operation_id` | `publication_input_digest` binds the exact owner incarnation, workspace snapshot, retained proposal receipt, independently frozen candidate digest, human approval receipt and question, ordered publication destinations, expected successor identities, limits, and publication action/resource. |

The identities and digests MUST be distinct. An identity provider reserves and
durably records each identity before its phase's first transmission. Reservation
is non-bearer, grants no authority, causes no Vellum effect, and cannot establish
first-use admission. Vellum first use atomically binds one identity to its one
canonical phase input digest. The same identity with another digest is Conflict.

## Counter vocabulary

Counters are direct owner or qualified boundary effects, never metrics-derived.
Unless a row says otherwise, all counters begin at zero for that operation.

| Counter | Meaning |
| --- | --- |
| `reserve` | Durable identity-provider reservations for this phase. Exactly `1`. |
| `decision` | Typed Aegis dispositions returned for phase attempts, including denial. Lookup never increments it. |
| `allow` | Fresh Aegis allow decisions consumed by exactly one transport attempt. |
| `send` | Effectful transport attempts, including a NotSent attempt. |
| `crossed` | Attempts for which one or more request bytes may have crossed the Vellum boundary. |
| `lookup` | Read-only exact-identity and exact-input owner lookups. |
| `retry` | Policy-authorized retransmissions after qualified evidence. Subset of `send`. |
| `record` | Durable exact operation records retained by Vellum for this phase. Maximum `1`. |
| `proposal` | Durable private proposal records retained. Proposal phase maximum `1`; publication phase never changes it. |
| `publish` | Successful all-or-none logical publications. Publication phase maximum `1`; proposal phase always `0`. |
| `revoke` | Atomic logical eligibility revocations for the phase result set. Maximum `1`. |
| `cleanup` | Physical cleanup attempts. It is not implied by `revoke`. |

Every Aegis allow decision binds the exact phase action and resource, operation
identity, canonical input digest, authority identity, owner incarnation,
session, principal, epoch, deadline, remaining request budget, decision
revision, and attempt ordinal. An allow is consumed according to Aegis truth
even when transport is NotSent. It is never cached, reused, transferred between
phases, or refunded by inference.

## Common reservation and first-use matrix

| Case | Required result | Exact counters after case |
| --- | --- | --- |
| Qualified reservation | Retain one durable allocation receipt; no Vellum admission or authority is inferred. | `reserve=1 decision=0 allow=0 send=0 crossed=0 lookup=0 retry=0 record=0 proposal=0 publish=0 revoke=0 cleanup=0` |
| Missing, malformed, bearer, unstable, wrong-phase, wrong-owner, or unpersisted reservation | Typed refusal before decision or send. | `reserve=0`; every other counter `0` |
| Previously reserved identity is duplicated, reused, or collides | Preserve the original reservation record, reject the new use, and infer no authority or Vellum effect. | `reserve=1`; every other counter `0` |
| First crossed request with exact identity/input | Vellum may atomically bind the identity to that digest while settling the request. It never binds identity without an owner record or exact typed disposition. | `reserve=1 decision=1 allow=1 send=1 crossed=1`; later counters follow the send outcome |
| Same identity and different digest | Conflict; no input substitution, retry, proposal, or publication. Eligibility is revoked once if it existed; cleanup remains separate. | `record<=1 proposal<=1 publish<=1 revoke=1 cleanup=0` before separately evidenced cleanup |

## Initial send matrix — applies independently to each phase

`Accepted` means an exact authenticated phase receipt: proposal custody for the
proposal phase, or all-or-none logical publication for the publication phase.

| Outcome | Required phase truth | Exact counters |
| --- | --- | --- |
| `Accepted` | Exact receipt matches phase identity/input and all owner fields. No lookup or resend. | `reserve=1 decision=1 allow=1 send=1 crossed=1 lookup=0 retry=0 record=1 revoke=0 cleanup=0`; proposal: `proposal=1 publish=0`; publication: `proposal=0 publish=1` |
| `NotSent` | Qualified transport proves zero request bytes crossed. No Vellum acceptance, refusal, record, absence, lookup, authority refund, or phase effect is inferred. Inputs remain immutable. | `reserve=1 decision=1 allow=1 send=1 crossed=0 lookup=0 retry=0 record=0 proposal=0 publish=0 revoke=0 cleanup=0` |
| Definite owner refusal | Authenticated refusal matches phase identity/input and proves the request reached its owner. No success is inferred. The phase result set becomes ineligible exactly once; cleanup is separate. | `reserve=1 decision=1 allow=1 send=1 crossed=1 lookup=0 retry=0 record=1 proposal=0 publish=0 revoke=1 cleanup=0` |
| `OutcomeUnknown` | Some request bytes may have crossed, but no authenticated matching accepted or refused receipt exists. Retain reservation, input, authority receipt and buffers. Owner admission, record, success, refusal, absence, and eligibility revocation are all unknown. Lookup is the only owner action. | `reserve=1 decision=1 allow=1 send=1 crossed=1 lookup=0 retry=0 record=? proposal=? publish=? revoke=0 cleanup=0` |

After initial `NotSent`, another send is not automatic. A policy-authorized
same-identity/same-input attempt requires a new Aegis decision and available
budget. Its four outcomes use the retry-outcome matrix below. No new reservation
or identity is permitted merely because transport was NotSent.

## Lookup matrix — only after `OutcomeUnknown`

Lookup is read-only. It uses the original phase identity and input digest,
performs no phase effect, and requires no Aegis effect decision.

| Lookup result | Required disposition | Counter delta |
| --- | --- | --- |
| `Complete` exact | Recover exact accepted phase receipt without resend. | `lookup+=1`; `decision/allow/send/retry` unchanged; settle `record=1`; proposal sets `proposal=1`, publication sets `publish=1` |
| Qualified `DefinitivelyAbsent` | Only a qualified complete retained owner history covering the identity namespace and retention interval proves absence. It authorizes at most one policy-approved identical retransmission; it does not itself resend. | `lookup+=1`; other counters unchanged until retry |
| `RequestConflict` or same identity/different input | Terminal typed conflict. Revoke phase eligibility once. No resend. | `lookup+=1 revoke=1`; `decision/allow/send/retry` unchanged |
| `Pending` | Remain fenced. | `lookup+=1`; every effect counter unchanged |
| `OutcomeUnknown` | Remain fenced. | `lookup+=1`; every effect counter unchanged |
| `Unavailable` | Remain fenced. | `lookup+=1`; every effect counter unchanged |
| `HistoryGap` | Remain fenced; never convert gap to absence. | `lookup+=1`; every effect counter unchanged |
| Malformed or contradictory evidence | Remain fenced and retain an evidence-integrity refusal; do not infer absence, success, or conflict. | `lookup+=1`; every effect counter unchanged |
| Unauthenticated evidence | Remain fenced; treat as no owner truth. | `lookup+=1`; every effect counter unchanged |

Repeated read-only lookup may be policy-bounded for liveness, but no count or
timeout may change an incomplete result into `DefinitivelyAbsent`.

## Policy-authorized retransmission matrix

A retransmission is lawful only after either initial `NotSent` or qualified
`DefinitivelyAbsent`, under the original phase identity and byte-identical
canonical input. It requires a fresh Aegis decision bound to the new attempt
ordinal. Qualified-absence retransmission budget is exactly one. NotSent retry
budget must be closed and profile-bound; this matrix admits at most one.

Starting from `reserve=1 decision=1 allow=1 send=1`, each authorized retry
first produces `decision=2 allow=2 send=2 retry=1`; `crossed` changes only when
bytes may cross.

| Retry outcome | Required phase truth | Exact counters after initial `NotSent` | Exact counters after initial unknown plus one qualified-Absent lookup |
| --- | --- | --- |
| `Accepted` | Exact matching phase receipt settles success. No later retry. | `decision=2 allow=2 send=2 retry=1 crossed=1 lookup=0 record=1 revoke=0 cleanup=0` | `decision=2 allow=2 send=2 retry=1 crossed=2 lookup=1 record=1 revoke=0 cleanup=0` |
| `NotSent` | Zero retry bytes crossed. No owner result is inferred. Retry budget is exhausted; retain a definite no-effect disposition and do not send again. | `decision=2 allow=2 send=2 retry=1 crossed=0 lookup=0 record=0 proposal=0 publish=0 revoke=0 cleanup=0` | `decision=2 allow=2 send=2 retry=1 crossed=1 lookup=1 record=0 proposal=0 publish=0 revoke=0 cleanup=0` |
| Definite owner refusal | Exact authenticated refusal settles the phase. Revoke eligibility once; no later retry. | `decision=2 allow=2 send=2 retry=1 crossed=1 lookup=0 record=1 proposal=0 publish=0 revoke=1 cleanup=0` | `decision=2 allow=2 send=2 retry=1 crossed=2 lookup=1 record=1 proposal=0 publish=0 revoke=1 cleanup=0` |
| `OutcomeUnknown` | Retry may have crossed. Remain fenced under the same identity/input; lookup only; no later retry. | `decision=2 allow=2 send=2 retry=1 crossed=1 lookup=0 record=? proposal=? publish=? revoke=0 cleanup=0` | `decision=2 allow=2 send=2 retry=1 crossed=2 lookup=1 record=? proposal=? publish=? revoke=0 cleanup=0` |

For an accepted retry, proposal phase additionally settles
`proposal=1 publish=0`; publication phase settles `proposal=0 publish=1`.

If a fresh decision is denied, stale, expired, closed, wrong-resource,
wrong-input, wrong-phase, wrong-owner, exhausted, or unavailable, transport is
not invoked: `decision` increments for the typed Aegis disposition, `allow`
does not increment, and `send`, `crossed`, and `retry` do not increment. Thus
initial denial ends at `decision=1 allow=0 send=0`; retry denial ends at
`decision=2 allow=1 send=1 retry=0`. No prior allow decision is reused.

## Phase-specific invariants

### Proposal custody

- Proposal acceptance retains a private inert proposal only. It grants no edit,
  save, candidate-freeze, approval, publication, execution, deployment, or
  rollout authority.
- Proposal `OutcomeUnknown` cannot claim that Vellum admitted the identity or
  retained a proposal. Only exact lookup `Complete` can recover that truth.
- A proposal receipt is an input to later candidate qualification, never the
  publication receipt or publication operation identity.

### Logical publication

- Publication requires an independently frozen candidate and explicit,
  authenticated, unexpired, purpose-bound human approval of its exact digest
  and publication question before sending the publication operation. A
  nonauthoritative publication identity may be reserved earlier, but it cannot
  influence approval or authorize transmission.
- Human approval and Aegis authority are both necessary and neither substitutes
  for the other.
- Publication acceptance changes every declared logical destination under one
  successor owner generation or none, with one exact durable receipt.
- Logical publication does not prove atomic filesystem persistence, successful
  per-document persistence, acceptance, merge, execution, deployment, rollout,
  or go/no-go.

## Eligibility revocation and physical cleanup

Eligibility is owner logic; cleanup is a physical or storage disposition.

| Event | Eligibility | Cleanup evidence |
| --- | --- | --- |
| Exact success | Settled, not revoked | No cleanup implied |
| `NotSent` before any owner record | Immutable input may remain eligible only for the single profile-authorized fresh-decision retry | No cleanup implied |
| Definite refusal or Conflict | Atomically revoke the complete phase result set once | Separately `not-requested`, `complete`, `partial`, `failed`, or `unknown` |
| `OutcomeUnknown` or incomplete lookup | Do not revoke or reuse; fence eligibility as unknown | Cleanup prohibited because owner truth may include a retained effect |
| Qualified Absent followed by retry `NotSent` | Retry budget exhausted; no owner effect from retry; phase does not become successful | No cleanup implied |

`revoke=1` never entails `cleanup=1`. Cleanup failure or uncertainty cannot
restore eligibility, change a refusal to success, erase a successful receipt,
or authorize retry.

## Independent mutant obligations

The frozen CODE/TEST pair is unsafe unless independent paths kill all of these:

- shared proposal/publication operation identity or input digest;
- unpersisted, bearer, caller-authorizing, collision-prone, or post-send reservation;
- owner-admission claim during `OutcomeUnknown`;
- `NotSent` interpreted as owner absence, acceptance, refusal, or decision refund;
- initial or retry send without a distinct fresh Aegis decision;
- cached, cross-phase, expired, wrong-input, wrong-resource, wrong-owner, or exhausted decision;
- lookup requiring effect authority or changing owner state;
- gap, timeout, repeated unknown, malformed, contradictory, or unauthenticated evidence treated as absence;
- new identity or changed input on retry;
- more than one qualified-absence or NotSent retransmission;
- retry `NotSent` or definite refusal lacking a legal terminal disposition;
- proposal receipt treated as publication authority or publication receipt;
- publication without both exact human approval and fresh Aegis decision;
- partial logical publication, receipt without successors, or successors without receipt;
- eligibility revocation inferred from unknown, or physical cleanup inferred from revocation;
- telemetry, logs, metrics, traces, or cleanup evidence changing semantic truth.

## Required independent test paths

For **each** phase, independently drive reservation failure; Aegis denial;
initial Accepted, NotSent, definite refusal, and OutcomeUnknown; every lookup
class; qualified-Absent retry Accepted, NotSent, definite refusal, and
OutcomeUnknown; retry authority denial; same-identity/different-input conflict;
restart with changed transport identity; eligibility revocation with cleanup
complete, partial, failed, and unknown; and observation disabled, delayed,
duplicated, reordered, forged, saturated, and failed.

Tests must assert exact direct counters after every transition, not aggregate
telemetry. The proposal suite cannot be reused as the publication oracle; the
two phase fixtures share law but have distinct identities, inputs, authority
resources, owner receipts, and effect counters.

## Nonclaims

- This matrix does not admit the in-flight CODE or TEST Rune revision.
- It does not prove a Vellum implementation, operation-identity provider, Aegis
  integration, journal, lookup service, cleanup worker, Pantheon adapter, wire
  protocol, UI, runtime correctness, durability, availability, performance,
  capacity, security hardening, publication, merge, deployment, or rollout.
- It grants no authority and creates no Chronos status or acceptance decision.
- A future Rune pair may be compared to this exact matrix only after both are
  frozen. Any matrix edit creates a new oracle identity and requires a new
  review.
