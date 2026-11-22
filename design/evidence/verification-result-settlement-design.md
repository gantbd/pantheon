# Verification-result settlement design

## Decision

Use `pantheon-verification-result-settlement` as the child machine for
`bounded-agent-development`'s `candidate-frozen → verification-recorded`
edge. Pantheon is the effect-free composition host. Moira owns durable
verification-result publication. Vellum owns the frozen candidate, Daimon owns
execution evidence, Aegis owns current authority, Chronos owns the task attempt,
and the accountable human retains acceptance and rollout decisions.

The canonical source is
[`pantheon-verification-result-settlement.machine.rune`](../runes/pantheon-verification-result-settlement.machine.rune).
Scry admits its eight states, eleven edges, and eleven signals. Smith reports
complete Rust compatibility with no unsupported semantics and emitted
[`pantheon_verification_result_settlement.rs`](../generated/pantheon_verification_result_settlement.rs).
The generated projection compiles independently as a Rust library.

The test law is independently canonical in
[`pantheon-verification-result-settlement-qualification.machine.rune`](../runes/pantheon-verification-result-settlement-qualification.machine.rune).
Scry admits its eight states, seven edges, and seven signals. Smith reports
complete Rust compatibility with no unsupported semantics and emitted
[`pantheon_verification_result_settlement_qualification.rs`](../generated/pantheon_verification_result_settlement_qualification.rs).
The focused harness binds both generated lineages and compels the qualification
sequence across definitive, incomplete, execution-unknown,
publication-unknown, refusal, and content-free observation proofs. All seven
focused tests pass through both direct `rustc --test` and the Pantheon CLI
Cargo integration target.

This tranche does not yet claim a qualified Moira publication adapter or live
parent invocation. The generated controller is law, not evidence that all
named owners expose the required runtime facts.

## Precedent archaeology

Pies and Axon are read-only archives for this work. They were inspected and are
not development targets.

The Pies lineage supplies the architectural laws Rune distilled:

- `arch/adr/0185-...total-functional...md` establishes the total, closed Bool
  rail and delegates Turing-complete effects across explicit boundaries.
- `arch/adr/0191-...honest-node-constructors...md` requires effects to be
  edge-borne motion and forbids immobile or weakly explained states.
- `arch/adr/0260-...ensemble-is-a-fold-of-fsms...md` makes refusal compositional
  and requires uncertainty to propagate through the recursive fold.
- `arch/adr/0275-...monadic-fold-of-maybe-into-bool...md` distinguishes
  monadic evidence folding from additive semantic mutation.
- `arch/adr/0150-...well-behaved-lens...md` requires the Rune-to-target
  projection to carry the semantic residual rather than silently forget it.

The Axon archive supplies operational failure evidence:

- `spec/reliability-flow.machine.rune` journals identity before effects,
  separates durable settlement from delivery, redelivers committed outcomes,
  and sends uncertain effects to explicit reconciliation instead of retry.
- `spec/process-boundary.machine.rune` permits terminal completion only after
  authoritative cleanup evidence and preserves cleanup uncertainty as failure.
- `plan/EXECUTION_NORMALIZATION_DESIGN.md` separates wire authenticity from
  model/UI currency and refuses a generic correlation registry where owners do
  not share the same identity contract.
- `lib/axon/room_agent_turn/reconciler.ex` recovers exact owner receipts and
  blocks missing or invalid terminal evidence instead of inferring completion
  from process state.

The current Rune machine preserves those lessons in the stronger closed
grammar: distinct execution and publication uncertainty states, exact
operation-bound reconciliation, refusal absorption, immutable candidate
identity, and no direct effect encoded as a state claim.

## Options considered

### 1. Treat a valid Pantheon JSON envelope as published verification

Pros: smallest implementation and already shape-validates identity fields.

Cons: the envelope explicitly says its owner references are unverified. This
would let caller strings impersonate Vellum, Daimon, Aegis, Moira, and Chronos
truth. It would also collapse validation, publication, and task settlement.

Decision: rejected.

### 2. Feed every verification result directly to the retained Chronos worker

Pros: reuses the existing exact claim/bind/settle capability.

Cons: `Completed` makes the task `Ready for Review`; it is wrong for cancelled,
timed-out, or uncertain execution and premature for a failed result that must
loop through design or implementation repair. The current worker deliberately
supports only completed and uncertainty settlement; broadening it before the
journey owns verification evidence would couple task state to transport-level
result classification.

Decision: rejected as the publication mechanism. The worker remains the task
owner bridge and is settled only when the parent journey compels it.

### 3. Create another Pantheon scheduler or verification registry

Pros: locally convenient and could hide missing owner APIs.

Cons: duplicates Chronos scheduling and Moira journey/effect ownership,
creates divergent retry and recovery laws, and makes Pantheon a semantic owner.

Decision: rejected.

### 4. Extend the generic Moira workflow receipt in place

Pros: the existing Moira engine already prepares Daimon effects and retains all
five execution dispositions.

Cons: its receipt lacks frozen Vellum source, Rune/Smith lineage, profile,
authority, output/evidence digests, duration, nonclaims, and publication
operation identity. Changing that shared V1 shape would broaden unrelated
Agora-response workflows and persistence.

Decision: retain it as operational prior art and reusable effect machinery, but
do not mutate its V1 meaning.

### 5. Add a versioned Moira verification-result sub-contract and compose it

Pros: preserves current owners, reuses Moira effect and storage patterns,
supports exact idempotent lookup, records passed and failed evidence without
premature task completion, and maps cancellation, timeout, and uncertainty to
distinct recovery paths. It is independently projectable and testable.

Cons: requires a new Moira-owned durable record plus exact read adapters for
Vellum and Daimon facts. Parent/child settlement and worker heartbeat/fencing
still need live qualification.

Decision: recommended.

## Result classification

| Daimon/result fact | Child verdict | Parent/task consequence |
| --- | --- | --- |
| Passed, exact and durably recorded | Succeeded | Parent enters `verification-recorded`, then prepares human review |
| Failed, exact and durably recorded | Succeeded | Parent enters `verification-recorded`, then classifies design or implementation repair; Chronos is not completed |
| Cancelled or timed out | Refused/incomplete | Parent cannot advance; a fresh policy, budget, effect, and authority cycle is required |
| Execution uncertain | Unknown | Moira and Chronos fence; exact Daimon lookup precedes any retry |
| Publication reply lost | Unknown | Exact Moira operation lookup precedes any resend |
| Stale/mismatched owner fact | Refused | No publication or task transition |

## Threat and instrumentation obligations

- Substitution: task, candidate, effect, execution, profile, authority, and
  digest mismatches refuse before publication.
- Replay: matching operation replay returns the retained receipt; conflicting
  operation reuse refuses.
- TOCTOU: Vellum candidate identity is re-observed immediately before Moira
  publication; changed source refuses.
- Lost reply: execution and publication uncertainty have different identities
  and lookup owners; neither retries from timeout alone.
- Privilege: no bearer grant, credential, raw output, or arbitrary command is
  stored in the result record.
- RED: request, recorded, refused, incomplete, execution-unknown, and
  publication-unknown counts plus bounded service duration.
- USE: result-store capacity, pending-operation saturation, and bounded receipt
  size; no inferred CPU or memory claim without an owner source.
- Golden signals: latency, traffic, errors, saturation, and explicit source,
  window, sampling, gaps, disclosure, and `oculus_published=false` until the
  sovereign Oculus path exists.

## Next executable slice

Implement the smallest pure Moira V1 record/apply/lookup kernel for one
verification operation, using owner-issued typed facts rather than the private
JSON document. Derive tests from every machine edge: exact success, exact failed
result, cancellation/timeout refusal, execution uncertainty, matching replay,
conflicting replay, publication lost-reply lookup, stale Vellum candidate,
foreign task/attempt, and bounded-capacity refusal. Only after that kernel is
qualified should Pantheon compose live Vellum/Daimon observations or add the
parent invocation.

## Chronos admission

The authoritative roadmap had no exact Moira verification-result publication
item after a Pantheon headless deduplication scan. The gap was admitted through
Pantheon's write-enabled Chronos TUI as
`moira-verification-result-publication-v1`, Open, priority 10, incarnation 125,
and re-observed through Pantheon headless at owner revision 87. The existing
`pantheon-asynchronous-local-verifier` and
`daimon-agent-result-execution-binding` items remain distinct: they cover the
worker and execution seams, not Moira's durable result ownership.
