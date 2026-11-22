# Pantheon Stage-0 candidate evaluator — Tranche 1 evidence

Date: 2026-11-21  
Accountable sponsor: human user  
Disposition: **candidate boundary repaired; full Stage-0 qualification remains pending the independent canonical oracle.** No adoption or rollout decision is implied.

## BLUF

Pantheon now contains a bounded Rust evaluator around the exact Smith-generated recursive-frame and sovereign-effect controllers. It accepts controller lineage, a source state, a destination-only selection, and bounded caller-supplied obligation verdicts. It returns either a typed refusal or an `EvaluatedCandidate` containing the controller-generated destination and signal.

The result is explicitly `NonAuthoritative`. It is not a durable state, transition-journal commit, emitted signal, owner observation, or continuation receipt. It cannot be supplied back as a prior receipt. A sovereign host must independently authenticate current position and evidence, settle the applicable owner effect, durably commit, re-observe owner-native truth, and issue the durable receipt.

This correction follows an independent semantic/security rejection of the first implementation, which incorrectly represented controller evaluation as canonical advancement. That rejected claim has been removed rather than relabeled.

## Frozen identities

| Artifact | SHA-256 | Evidence |
|---|---|---|
| `design/runes/pantheon-stage-zero-kernel-admission.machine.rune` | `c2cebae47ae3bbc8cbb20efc2672c89d038321bfda82c53a0f7b19c9b5ff0571` | Scry pass; Smith Rust compatibility complete; `unsupported: []` |
| admission Scry IR | `94379ab89cad8e22030a76b132f04b0c225514dfeec2f137c59ccfd1d9d640d3` | exact temporary projection |
| admission Smith Rust | `76a169462e4dc441fed841dd05c9328d0657980b33f2bf013d4363e63eaca54f` | standalone Rust compilation pass |
| `design/runes/pantheon-stage-zero-candidate-evaluation-tests.machine.rune` | `987db0acd825b5462382e3fa30bce176414234164f882d1a32e5af55d791d11c` | Scry pass; Smith Rust compatibility complete; `unsupported: []` |
| test-machine Scry IR | `6be74849e1576d9851aba3639ac2dc9dd954f5fbdf6892aee11ba62a177361ab` | exact temporary projection |
| test-machine Smith Rust | `6c23c900283f49c2c4d12bf799c7e63582ac13851b0d07b96e168ee78b5d8d35` | standalone Rust compilation pass |
| `src/deterministic.rs` | `6d2cae53e2eeaf51291b929024068240537270f7646c994524a5506e43af0637` | corrected non-authoritative evaluator |
| `tests/stage_zero_candidate_evaluation.rs` | `73b801b6a174d5c979da815a5a9c4162f41f67e8f497f34c0d65cfd83c7e3f32` | corrected focused executable evidence |

The unchanged generated controller files reproduced byte-for-byte from Rune → Scry → Smith:

- recursive controller: `b48b1c2bb505f2539f047bc7f16de70283e62c029a6613e09571df21112c4e1b`;
- sovereign-effect controller: `3f1f26a0a0dc0d840df49ba451a514786619c1192e011a48a60e5f2bda41c86b`.

## Behavioral evidence

The focused test executable passed 8/8 tests in 0.00 seconds when the exact built bytes were executed from `/private/tmp`. Coverage includes:

- all 11 recursive-frame and all 10 sovereign-effect controller edges;
- destination-only selection and generated-signal output direction;
- explicit non-authoritative candidate results, including the proposed `TransitionCommitted` edge;
- no prior-receipt input or synthetic continuation path;
- a canonical, lossless identity of the complete caller-supplied evidence set, without claiming evidence authenticity;
- distinct unknown, duplicate, missing, misbound, extra, denied, lineage, machine-selection, and evidence-bound refusals;
- observer panic containment without semantic-result changes;
- distinct versioned controller lineages.

Focused gates passed:

- `cargo check -p pantheon --lib`;
- `cargo clippy -p pantheon --lib --test stage_zero_candidate_evaluation -- -D warnings`;
- `cargo test -p pantheon --test stage_zero_candidate_evaluation --no-run`;
- targeted `rustfmt`;
- `git diff --check`;
- both revised design/test Runes through Scry, Smith Rust compatibility, Smith Rust projection, and standalone `rustc`.

## Independent review and unresolved gate

The first independent semantic and security reviews correctly rejected the original false-commit boundary. Their required corrections are now present:

- `Advanced` became `EvaluatedCandidate` with explicit `NonAuthoritative` authority;
- public prior-receipt chaining was removed;
- caller selection contains only the destination; generated signal is output-only;
- the result binds the complete evidence-set identity but does not authenticate it;
- the generated controllers' monotonic diagnostic clock is disclosed and excluded from semantic output rather than falsely claimed absent.

Full qualification is still **pending** because the focused tests use `describe_stage_zero_turn`, which executes the same generated controllers, to obtain obligation identities. The edge topology table is independently enumerated, but the obligation oracle is not yet independently derived from canonical Rune/Scry IR. Shared controller defects could therefore survive agreement. The admission FSM requires this oracle, so the tranche cannot truthfully enter `differential-evidence-qualified` yet.

Current observations are a bounded diagnostic schema only. Complete host-level RED/USE/golden-signal aggregation is not implemented.

## Pantheon dogfood and friction

- Chronos selected the existing P9 `rune-compiler-supervisor-semantic-parity` frontier before orchestration work and preserved the production-supervisor dependency.
- Pantheon/Tellus exercised the authenticated Dendrite concern lattice and Rune-author gate successfully.
- Claude and Codex C&C reviewed the Rune independently through three bounded cycles; semantic and security stakeholders then independently rejected the false-commit implementation.
- Vellum dogfood made three bounded owner-native attempts. Existing sockets returned `NotSent`; a fresh live-repository owner refused workspace identity reservation; a later exact-digest snapshot returned `ServiceEditorError(Access(OutcomeUnknown))`. No success is claimed. Existing Chronos item `pantheon-canonical-dogfood-workspace-attachment` owns this friction.
- The workspace-path test executable previously stalled at `_dyld_start`; identical bytes ran immediately from `/private/tmp`. Existing Chronos item `pantheon-shared-target-build-stall-diagnostic` owns this evidence.

## Dendrite corpus reconciliation

No corpus mutation is justified by the already-known rules re-proved here: state/edge consistency, authoritative disposition precedence, gate/effect settlement, timeout ambiguity, and explicit test-resource ownership already exist in the formal-methods, distributed-systems, and test-harness groundings.

The newly sharpened lesson is candidate evaluation versus authoritative settlement. It should enter the corpus only after the independent review dispositions this corrected boundary; doing so beforehand would launder a still-pending qualification result into grounding.

## Remaining compelled work

1. Build the independent canonical Rune/Scry obligation oracle and rerun the frozen differential gate.
2. Define the sovereign host contract: authenticated current-position receipt → exact candidate evaluation → sovereign settlement → owner-native committed receipt.
3. Make effect classification machine-visible before host execution; Rosetta prose is not executable authority.
4. Bind projection, toolchain, adapter, and evidence identities in the eventual versioned transport receipt.
5. Then close parent condition → criteria → gate → authority parity and two-level invoked-child settlement.

No claim is made that `rune-compiler-supervisor-semantic-parity`, production composition, adoption, or rollout is complete.
