# Stage 0 sovereign host — Tranche 3 evidence

Date: 2026-11-21

Status: candidate design complete; operational qualification intentionally pending.

## Executive result

Tranche 3 converts the Stage-0 pure evaluator into a legally bounded host design
without implementing a second effect engine. The host is a thin supervisor over
the existing sovereign-effect and recursive-frame laws. Candidate, action result,
commit, signal, continuation, parent disposition, human acceptance, and rollout
remain different facts.

Three independent C&C reviewers—semantic, security/operations, and human/owner—now
return `READY` for candidate-design evidence. This is not a production-readiness
verdict. The qualification Rune itself cannot reach its satisfied return while the
operation-registry/transition-journal owner is unfilled and two exact canonical
sovereign-effect child gaps remain unresolved.

## Canonical artifacts

| Artifact | SHA-256 | Role |
|---|---|---|
| `design/contracts/stage-zero-sovereign-host-v1.md` | `b9b7c9ad1a4dee5098da4953bd74c690112690143487486001599f497a824f83` | typed boundary, owner capabilities, recovery, bounds, instrumentation, nonclaims |
| `design/runes/pantheon-stage-zero-sovereign-host.machine.rune` | `b3f1d83337f12f80958fa9782946b28d2ec0a6fedfab74cb08b1a3abe0088b0f` | thin runtime supervisor candidate |
| `design/runes/pantheon-stage-zero-sovereign-host-qualification.machine.rune` | `b429b3a7b2f0480b02e5f3ba30bec8dec00d3e9611abc79da00a41254445e790` | owner, primitive, profile, hostile-path, observation, and human qualification law |
| `design/requests/stage-zero-sovereign-host.sme-plan.json` | `7a774a9fc095a29b1152e19df3d3d1c011355dd893ac67a37713a8b01c99efd5` | retained bounded Dendrite request and refusal evidence |

Two existing Stage-0 dependency references were mechanically namespace-qualified
so the dependency closure is loadable rather than only Scry-legal:

| Artifact | SHA-256 |
|---|---|
| `design/runes/pantheon-stage-zero-kernel-admission.machine.rune` | `9a5dcb009fbed4a922372b1bf47eff3f53d22d6a53e612fa3d2d32752de5fe80` |
| `design/runes/pantheon-recursive-frame-settlement.machine.rune` | `223eb2a55a8e04279b38cb41f98a4954f60688456fa5596dcede7244d0ecbe16` |

## Machine size and shape

| Machine | States | Edges | Signals |
|---|---:|---:|---:|
| sovereign host | 9 | 21 | 12 |
| host qualification | 11 | 25 | 11 |
| total new design | 20 | 46 | 23 |

The extra raw `turn-received` and `suite-received` states are intentional. Invalid,
unavailable, or conflicting admission truth branches before the next state claims
valid admission. Every mandatory qualification frontier has distinct success,
pending, and definitive-refusal alternatives.

## Preserved law

- The canonical Stage-0 evaluator remains pure and non-authoritative.
- `pantheon-sovereign-effect-settlement` remains the sole owner of prepare,
  authorize, act, observe, compare-and-commit, and signal settlement.
- `pantheon-recursive-frame-settlement` retains parent-only return consumption.
- Aegis proves current principal, challenge, scope, presence, session, and
  revocation; the accountable human gate owner supplies the substantive decision.
- Operation, transition, commit, revision, frontier, and fence values remain
  owner-native. No invented UUID or string-revision contract was admitted.
- Telemetry remains diagnostic and cannot settle uncertainty or affect verdicts.
- Confirmed commit can return a deterministic continuation while a stable,
  separately queried signal obligation remains outstanding.

## Recovery and concurrency design

The design distinguishes recovery by phase:

- raw admission, position, evidence, or classification uncertainty may rebound only
  through the full appropriate admission frontier before any effect exists;
- action-known/commit-absent recovery resumes the same sovereign child at its
  retained owner result and permits only the original transition commit;
- action or commit unknown permits owner-native lookup, never blind retry;
- restart recovery requires an atomic owner-native claim/transfer/adoption proof,
  fences the old incarnation, and never rewrites original operation bytes;
- a component profile must prove either a lease through continuation projection or
  an uninterrupted descendant-chain proof for concurrent successor advancement.

The continuation receipt includes only an immutable signal-obligation identity or
creation snapshot. Mutable delivery status, current frontier, and delivery metadata
cannot change replay bytes.

## Human and operator contract

The first concrete profile must include its business/domain decision owner and an
affected operator representative in addition to the human advocate and sponsor.
Every blocked projection is read-only and must show what is blocked, consequence,
whether action is prohibited, resolution owner, safe next action, escalation route,
and linked Chronos resolution item. An incomplete blocked-resolution link refuses
qualification. A definitive in-scope human-advocate usability, orientation,
accessibility, or agency defect can refuse qualification.

No host state or receipt grants human acceptance, business disposition, go/no-go,
adoption, or rollout authority.

## Qualification evidence

All commands used the exact retained sources.

- `smith fmt --check`: pass for both new machines after canonical formatting.
- `scry`: pass for both new machines and the two namespace-qualified transitive
  dependencies.
- `rune_loader --namespace rune=design/runes`: pass for both new roots with full
  transitive closure.
- `smith compatibility --target rust`: `status: complete`, no unsupported
  guarantees, for both new machines.
- `git diff --check`: pass.
- `make qualify-rune-author-review`: sandbox run refused local Mix TCP event/lock
  capability; the same declared qualification passed outside that harness boundary:

```text
PASS: Pantheon-owned concern lattice -> authenticated Tellus review cohorts -> exact Rune author qualified private projection
```

## C&C adversarial review

The first review correctly refused readiness. It found proof failures branching
from already-proven states, an authorization saga leak into the supervisor, missing
same-child commit recovery, invented fixed-width owner identities, missing
structural refs, incomplete fencing, mutable signal-status risk, and human/operator
qualification gaps.

After correction, the same three reviewers independently confirmed:

- semantic: edge sources, classification rebound, raw suite admission, qualified
  dependency refs, and executable child blockers are coherent;
- security/operations: fence adoption, action-time authority, successor concurrency,
  `ReplayHistoryLost`, bounds, and immutable signal obligations are explicit;
- human/owner: operator orientation is gated and a definitive human-advocate defect
  has refusal standing.

Final bounded verdict: three of three `READY` for candidate-design evidence.

## Dendrite dogfood and corpus reconciliation

The bounded SME request was corrected from an initially excessive 12-role/196608
byte request to Dendrite's 8-role/131072 byte limits. The corrected activated and
ambient requests both returned typed `Refused(503)`. The surface did not preserve
enough owner detail to distinguish capacity, projection, or owner availability, so
the third attempt ended the retry loop. The live Pantheon-owned Rune-author review
path nevertheless passed as shown above.

Corpus publication proposal:

> Raw input precedes admitted truth. Success, pending, and refusal branch from the
> proof frontier before a `*-proven` state. Pre-effect uncertainty may rebound only
> through full admission; a prepared child retains its identity; action-known and
> commit-absent resumes the same child at commit; post-action unknown permits exact
> owner lookup but never blind action retry.

Pantheon still has no owner-qualified corpus publication command. The proposal is
retained here and in the dogfood-friction record; raw sibling-repository mutation
was not used. Confirmation through Dendrite remains a QBR disposition.

Pantheon's headless Chronos surface re-observed the retained service directory for
`chronos-rune-machine-planning-projection` and returned typed `not_sent`: request
bytes were not sent and the owner could not be treated as live. No task, status,
priority, or completion was invented. The four blockers therefore remain linked by
this evidence until the existing headless reattachment/service-discovery work makes
an owner-qualified roadmap mutation available.

## Explicit blockers and nonclaims

This tranche does not implement or qualify a host, primitive, owner profile, durable
operation, action, transition commit, signal, continuation, production loop,
acceptance, or rollout.

The next success edge is executable-blocked by:

1. `pantheon-sovereign-effect-settlement` lacks an explicit same-operation
   authority-pending/resume state;
2. its graph lacks an explicit unknown-signal delivery recovery obligation;
3. no accountable Pantheon operation-registry/transition-journal owner has admitted
   exact atomicity, fencing, recovery, and capacity contracts;
4. no first concrete component profile has been owner-qualified.

The existing in-memory `HostRegistry` remains lifecycle-only and is not promoted to
durable truth.

## Recommended next tranche

FSM-first, strengthen and qualify the two explicit sovereign-effect child gaps
without changing its governing intent or moving authorization into the host. Then
admit the accountable operation-registry/transition-journal owner and qualify the
smallest Keystone-backed Bool primitive. Only after those gates should Smith forge
the supervisor or a first Chronos profile.
