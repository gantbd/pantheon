# Moira verification-result owner-kernel proposal

## Decision boundary

This packet proposes, but does not admit, the canonical Moira V1
verification-result owner kernel and its qualification law. Moira remains the
semantic owner. Pantheon may compose the future public contract but must not
implement a shadow registry, reinterpret a receipt, or treat these proposal
artifacts as live owner capability.

The proposal stops before handwritten owner code. The Moira checkout is outside
the writable Pantheon workspace and already contains unrelated in-progress
changes. Moving ahead in Pantheon would violate owner locality; editing the
dirty peer checkout without an admitted owner tranche would risk collision.

## Dendrite partnership

Pantheon's authenticated `tellus.sme-plan.v1` path asked Dendrite the governing
question: **do we have the right ensemble?**

The first request exceeded the currently admitted bounded cohort and failed
closed as `Tellus SME plan unavailable`. It was split instead of weakened.

The owner/data/security cohort is:

- rigor;
- data;
- network and distributed-systems;
- Rust engineering and test-harness engineering;
- security and STRIDE.

The existing verification cohort adds live verification. Dendrite reports both
cohorts as sufficient but not fully orthogonal: network/distributed-systems,
Rust/test-harness engineering, and security/STRIDE are correlated pairs. Their
agreement is useful but is not counted as independent convergence. The result
is advisory evidence, not stakeholder equity, approval, authority, or proof.

The selected grounding materially changed the design:

- Data: each field needs meaning, correction authority, source, provenance,
  consumer invariant, and version evolution—not merely durable bytes.
- Network/distributed systems: timeout remains unknown; operation identity
  precedes retry; exact presence and absence are separate owner observations.
- Rust: opaque types enter at one boundary; one owning type controls mutation;
  expected failures are typed; compile success is not domain proof.
- Test harness: every fixture has one owner and lifetime; synchronization is
  causal; teardown is an assertion; live validation is separate from modeled
  tests.
- Security/STRIDE: full-record comparison protects against substitution and
  tampering; receipts preserve attribution; opaque digests limit disclosure;
  capacity closes a denial-of-service path; the core grants no authority.
- Rigor/live verification: every conclusion names its falsifier and evidence
  scope; green pure-kernel tests cannot establish adapter or process maturity.

The Pantheon request is
[`moira-verification-result-owner-kernel.sme-plan.json`](../requests/moira-verification-result-owner-kernel.sme-plan.json).

## Proposed production law

[`moira-verification-result-owner-kernel.machine.rune`](../proposals/moira-verification-result-owner-kernel.machine.rune)
is the proposed owner FSM:

- 9 states;
- 8 edges;
- 8 signals;
- Scry admitted;
- Smith Rust compatibility complete with no unsupported semantics;
- independently compilable generated projection at
  [`moira_verification_result_owner_kernel.rs`](../proposals/generated/moira_verification_result_owner_kernel.rs).

Its operations are deliberately small:

1. `apply` validates and atomically inserts one new exact record, returns a
   stable matching replay, refuses conflicting operation reuse, or refuses a
   new identity at capacity.
2. `lookup` returns exact presence or absence without mutation.
3. `checkpoint/recover` preserves one closed V1 representation or refuses the
   whole checkpoint; it performs no I/O or migration.

The proposed semantic record binds opaque operation and journey identity,
journey revision, exact Chronos attempt, frozen Vellum candidate and
Rune/Scry/Smith lineage, verification profile and verifier, Aegis attribution,
Daimon effect/execution and evidence/output digests, duration, definitive
passed-or-failed disposition, result digest, and nonclaims digest. Zero
security-relevant identities or digests refuse. Revisions that may legitimately
begin at zero are not falsely rejected merely for being zero.

The kernel does not authenticate those owner facts. Pantheon's composer must
obtain and compare typed owner observations before apply; Moira owns durable
record semantics after admission.

## Proposed test law

[`moira-verification-result-owner-kernel-qualification.machine.rune`](../proposals/moira-verification-result-owner-kernel-qualification.machine.rune)
is a separate canonical proposal for tests:

- 11 states;
- 10 edges;
- 10 signals;
- Scry admitted;
- Smith Rust compatibility complete with no unsupported semantics;
- independently compilable generated projection at
  [`moira_verification_result_owner_kernel_qualification.rs`](../proposals/generated/moira_verification_result_owner_kernel_qualification.rs).

It compels, in order:

1. new apply and immediate lookup;
2. matching replay without revision movement;
3. one-field conflict cases with unchanged checkpoints;
4. distinct read-only presence and absence;
5. invalid-limit, identity, digest, disposition, and revision refusals;
6. capacity refusal while existing replay and lookup remain available;
7. canonical checkpoint round-trip;
8. malformed-checkpoint refusal with no partial engine;
9. bounded, content-free observation that cannot change domain outcomes;
10. lineage-bound qualification completion.

These are test designs, not executed owner-kernel tests. The generated Rust
controllers compile independently, proving projection viability rather than the
future data-store implementation.

## Options

### A. Implement the kernel inside Pantheon

Pros: immediately writable and locally testable.

Cons: creates a shadow verification registry, violates Moira ownership, and
would make later federation and retry semantics divergent.

Decision: reject.

### B. Edit the existing dirty Moira checkout implicitly

Pros: correct repository and shorter apparent path.

Cons: the peer checkout is outside current write authority and contains
unrelated changes in its Cargo graph, Unix peer, local harness, and new files.
Implicit mutation risks overwriting or coupling another workstream.

Decision: reject without explicit owner/workspace admission.

### C. Retain a qualified proposal packet, then admit a bounded Moira tranche

Pros: preserves owner locality, keeps code and tests FSM-first, gives review an
exact diff target, and lets the implementation reuse existing Moira patterns
for opaque types, `BTreeMap` ordering, matching replay, typed refusal,
checkpoint recovery, and optional observations.

Cons: one sponsor checkpoint and workspace handoff precede executable kernel
tests.

Decision: recommended.

## Threat and instrumentation closure

| STRIDE concern | Proposed control and falsifier |
| --- | --- |
| Spoofing | Opaque nonzero identities and owner-composed typed facts; falsify with foreign task, candidate, execution, verifier, or authority identities |
| Tampering | Full semantic-record equality under immutable operation identity; falsify by changing each consequential field independently |
| Repudiation | Operation-bound receipt and monotone storage revision; falsify with missing or unstable replay evidence |
| Information disclosure | Opaque identities, digests, classifications, and content-free observations only; falsify by finding raw output, command, credential, or bearer authority in records or telemetry |
| Denial of service | Nonzero fixed record capacity, checked revision, bounded checkpoint and capture; falsify at the exact capacity and counter ceilings |
| Elevation of privilege | Pure kernel performs no I/O, authentication, authority minting, task mutation, or retry; falsify by reaching any such effect from its public API |

RED observations classify request, applied, replayed, conflicted, refused,
found, absent, and recovered counts plus adapter-supplied bounded duration. USE
reports record count/capacity, capture usage/saturation, and revision exhaustion.
Golden signals retain explicit source, window, gaps, disclosure, and
`oculus_published=false` until the sovereign Oculus path exists. Observation
loss never changes owner state or substitutes for a receipt.

## Owner admission required for the next tranche

The next tranche should occur in an explicitly writable, collision-reviewed
Moira workspace. Before implementation:

1. Moira reviews and admits or revises both proposal FSMs.
2. Existing dirty changes are assigned to their owning workstream or isolated.
3. The production and qualification Rune files become Moira-owned canonical
   sources.
4. Only then is the smallest `src/verification_result.rs` kernel implemented,
   exported, instrumented, and tested from the two machines.
5. Persistence, protocol, service, wire, daemon, Pantheon composition, and live
   process qualification remain later tranches rather than being collapsed into
   the core.

## Tranche 5 owner transfer

The sponsor authorized continuation with instrumentation as a first-class
requirement. A clean detached Moira worktree was created from committed
`e8e80d9`; the dirty primary checkout remained untouched. Both proposal FSMs
were admitted there byte-for-byte before implementation. The production signal
names were then refined in Rune after Clippy rejected a mechanically repetitive
generated enum prefix; Pantheon's proposal copy was updated from that admitted
owner source rather than editing generated Rust or suppressing the lint.

Moira now has a pure `verification_result` module, a separate optional
instrumentation module, and an FSM-bound focused test target in the clean
worktree. Four focused tests and `clippy -D warnings` pass. The tests include 27
one-field operation-conflict cases, invalid-input and recovery matrices,
capacity behavior, content-free observations, capture-loss independence, and
explicit RED, USE, and golden-signal views. Duration and latency remain unknown
in the clock-free core, and every signal disclosure retains
`oculus_published=false`.

This does not yet make `tests.result.publish.v1` a public Moira capability. The
kernel has no persistence adapter, protocol, service, wire, daemon, or live
process qualification, and Pantheon still cannot compose it.

Pantheon headless reconciliation found no exact persistence slice on the
authoritative roadmap. `moira-verification-result-persistence-v1` was therefore
admitted through Pantheon's write-enabled Chronos TUI as Open, priority 10,
incarnation 126, and re-observed through Pantheon headless at owner revision 88.
The parent publication item remains Open rather than being falsely completed or
blocked without a fully admitted dependency graph.
