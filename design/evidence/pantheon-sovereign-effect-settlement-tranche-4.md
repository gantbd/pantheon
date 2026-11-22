# Tranche 4 MBR — sovereign-effect authority and signal recovery

Date: 2026-11-21  
Sponsor: human sponsor  
Status: completed candidate-law and executable qualification tranche; not production rollout

## Executive summary

The sovereign-effect center is materially stronger and now executable across the
new surface. The canonical law grew from 8 states and 10 edges to 13 states and 27
edges. It now separates inert authority decision, atomic same-operation action
admission, action-result observation, typed admission recovery, transition commit,
and nonblocking signal recovery. Its independent qualification machine contains 9
states and 19 edges.

All three independent C&C reviewers now report `READY` for candidate-design
evidence: distributed/recovery, identity/security, and oracle/verification. The
generated Stage 0 adapter executes all 27 canonical edges; the Smith-generated
qualification controller executes all 19 qualification edges. Nineteen focused
tests pass with zero final failures. This is a large movement in semantic and
verification maturity, but it does not qualify a concrete owner primitive, durable
host, component profile, human go/no-go, or rollout.

## Delivered scope

- Strengthened canonical authority context, same-operation pending/resumption,
  action-time current-principal/standing/gate revalidation, and definitive refusal.
- Made authority-decision issue inert. One named action-admission owner now owns the
  atomic revocation linearization point: revalidate current truth, consume the exact
  decision, and admit or return prior truth for the same operation.
- Separated `action-admitted` from `owner-result-observed` so one edge does not hide
  both an owner effect and a read-only result observation.
- Made lost admission recovery total and exclusive:
  exact presence → `action-admitted`; exact absence plus unconsumed decision and zero
  action → `authority-pending`; atomic-contract violation → `effect-refused`; unknown
  remains `effect-pending`.
- Bound the complete immutable signal envelope at both commit origins.
- Kept `ReplayHistoryLost`, compaction, refusal, timeout, and telemetry from proving
  absence.
- Split signal presence lookup from same-identity readmission and then gave them
  distinct proof states before their common evaluation-only settled fold.
- Aligned the host contract and host Rune on one exact closed pending vocabulary,
  including routing-only `child-authority-pending`.
- Added the canonical qualification Rune, typed IR, Smith Rust projection, executable
  all-edge test, and semantic mutation sensitivity.
- Regenerated the previously stale recursive-frame typed IR and Rust projection from
  its canonical Rune.

## Exact lineage

| Artifact | SHA-256 |
|---|---|
| Sovereign-effect Rune | `ed08ff8babbde2bdfdddab5547cc2c2fcbb3cf2bf96db5fb269f8df6e473db2a` |
| Sovereign-effect Scry IR | `05df33fd5707c0140847615913669d389cd6690de33d7cc0b9a8e4e84c70621e` |
| Sovereign-effect Smith Rust | `db510db170a10d59c14b0bd93d945a8f963d9038b0f2f56e392971c2f91f1070` |
| Qualification Rune | `f7b46f5728926327c68f372c1c227bce03fafdf55367357b2eeade5198ed5ba7` |
| Qualification Scry IR | `1d9b7d374d2473f4dc90609d67ec4eb680f099b3cafa1d38455cd2751737db95` |
| Qualification Smith Rust | `c2d4bcc47de1c040c44c39bc3beddd2155b0120f35c0f75d66cf8a15c87656b5` |
| Recursive-frame Rune | `223eb2a55a8e04279b38cb41f98a4954f60688456fa5596dcede7244d0ecbe16` |
| Recursive-frame Scry IR | `f989eebb8be03500990734a7a0feddfa95d234efe27ee5908cde8d462250dc70` |
| Recursive-frame Smith Rust | `8500de8f3ee44d871c900a156ac2931b76600c3bb2bdf6756f1e171fd94485c7` |

## Verification evidence

The exact sovereign and qualification sources pass:

- `smith fmt --check`;
- `scry`;
- `rune_loader --namespace rune=design/runes` with exact dependency closure;
- `smith compatibility --target rust` with `status: complete` and no unsupported
  guarantees;
- `git diff --check`.

Focused executable results in isolated target directory
`/tmp/pantheon-tranche4-target`:

| Target | Result | Scope |
|---|---:|---|
| `stage_zero_candidate_evaluation` | 8/8 pass | all 27 sovereign edges plus fail-closed adapter behavior |
| `stage_zero_canonical_oracle` | 8/8 pass | exact lineage, 38 total Stage 0 edges, parser bounds, independent mutation oracle |
| `sovereign_effect_settlement_qualification` | 3/3 pass | all 19 qualification edges and six strengthened semantic mutation axes |

The mutation evidence detects removal or weakening of current principal/standing and
gate freshness, lost-admission outcome partitioning, atomic-contract refusal,
immutable signal envelopes, `ReplayHistoryLost` nonabsence, independently selectable
signal recovery, recovery folds, and observer neutrality.

## Instrumentation and value movement

- RED: 3 focused test binaries, 19 tests, 0 final test errors. The first executable
  pass produced two useful failures before correction: ambiguous same-destination
  recovery selection and capacity refusal.
- USE: independent oracle observations assert no resource error or saturation for
  canonical fixtures. Dedicated tests still prove saturation and typed refusal at
  131,073 bytes and beyond 128 obligations.
- Golden signals: isolated cold compile completed in 19.03 seconds; the final three
  warm focused targets completed in approximately 1.3 seconds wall time, with test
  execution reported as 0.00, 0.14, and 0.07 seconds.
- Protocol measures: 27/27 canonical edges and 19/19 qualification edges execute;
  all final lineage comparisons match.
- Artifact sizes: canonical Rune 65,146 bytes, typed IR 95,782 bytes, Rust projection
  158,562 bytes; qualification Rune 40,149 bytes, typed IR 60,478 bytes, Rust
  projection 117,013 bytes.

## Dendrite and ensemble evidence

Pantheon's authenticated Tellus/Dendrite path passed:

```text
PASS: Pantheon -> authenticated Dendrite sovereign-effect SME plan;
roles=network,distributed-systems,identity,security,test-harness-engineering,live-verification;
all_orthogonal=false; advisory-only

PASS: Pantheon-owned concern lattice -> authenticated Tellus review cohorts ->
exact Rune author qualified private projection
```

The Dendrite roles were treated as correlated advisory expertise, not stakeholder
equity. Three independent C&C reviewers then exercised distinct distributed,
identity/security, and oracle/verification ownership. Their blockers drove three
correction rounds before unanimous design readiness.

Corpus lessons are retained in the dogfood-friction evidence: authority issue is
inert; action admission is the atomic linearization point; admission and observation
are separate facts; recovery is phase-sensitive; canonical time is immutable;
every commit origin binds recovery bytes; one edge has one effect class; and distinct
branches must be independently selectable. Pantheon still lacks owner-qualified
corpus publication and Dendrite read-back, so no raw sibling-repository mutation or
false corpus-landing claim was made.

## Surprises and friction

1. Scry and Smith accepted parallel recovery edges with the same source and
   destination, but Stage 0 destination selection could not distinguish their
   signals. The executable adapter exposed this boundary leak. The FSM was corrected
   with two proof states; the oracle was not weakened.
2. The strengthened IR exceeded the independent oracle's old 49,152-byte fixture
   bound and 96-obligation bound while remaining within every state, transition,
   string, and depth limit. The two finite envelopes moved to 128 KiB and 128
   obligations, and their explicit next-value refusal tests moved with them.
3. The canonical oracle exposed an already-stale recursive-frame generated lineage.
   Exact Scry and Smith regeneration repaired it; no expected hash was invented.
4. The shared Cargo target again stalled for more than 60 seconds after printing only
   `Compiling pantheon`. The same focused target completed cold in 19.03 seconds in an
   isolated target directory. This remains build-substrate friction, not a test
   failure.
5. The Dendrite live target needs local TCP event/lock capability that the sandbox
   refuses. The declared target passed when explicitly authorized; the refusal was
   retained rather than bypassed silently.
6. `cargo fmt --all -- --check` reports pre-existing formatting drift in
   `tests/source_contract.rs`. Tranche-owned Rust files were formatted directly and
   `git diff --check` passes; unrelated user work was not rewritten.
7. `make status` does not exist. The declared `make run` Vellum binding defaults to
   `README.md`, not the whole workspace. Direct `apply_patch` edits were therefore a
   disclosed Vellum dogfood bypass. A workspace-capable owner-qualified Vellum edit
   route remains legitimate product friction.
8. No live Chronos owner mutation route was available in this tranche. Discoveries
   are retained here rather than fabricating backlog admission, status, or priority.

## Risks and nonclaims

- Passing generated controllers proves bounded deterministic projection, not durable
  operation, authority, action, journal, or signal-owner primitives.
- The one-owner atomic action-admission capability is a required contract. No current
  component profile is claimed to implement or qualify it.
- The independent oracle is strong mutation evidence, not algebraic proof of every
  external owner implementation.
- Dendrite advisory routing is not ensemble equity, approval, corpus landing, or
  human acceptance.
- No production adoption, go/no-go, rollout, task completion, or sponsor decision is
  implied. Those remain human-gated.

## Remaining work and recommendation

Recommendation: proceed in Tranche 5 with the smallest concrete owner-qualified
primitive/profile that can implement the atomic same-operation action-admission
contract and its four-way recovery observation. Derive its code and tests from a
dedicated Rune, bind the current Aegis identity/gate owner facts, retain the existing
transition and signal journals, and use this qualification suite as its admission
gate. Do not broaden into a generic effects framework or host rollout yet.

Also carry, without diverting the critical path: owner-qualified Dendrite corpus
publication/read-back, workspace-capable Vellum dogfood, shared-target build
diagnostics, and Chronos admission of the retained friction once its live owner is
available.
