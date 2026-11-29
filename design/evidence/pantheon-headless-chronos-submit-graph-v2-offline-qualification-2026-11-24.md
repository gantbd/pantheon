# Chronos SubmitGraph v2 offline qualification

Date: 2026-11-24. Scope: offline only. No live Chronos owner, model, task, or Stage0 effect.

## Projection chain

TEST Rune was authored before CODE Rune. Both were formatted, checked by Scry, and reported complete Rust compatibility with no unsupported semantics. Smith projected the semantic controllers. Rune, Scry, and Smith were not changed.

Ordered projection receipts after IV&V closure:

1. TEST Rune: `2b7017b34cd8911881e13c2fd819bfefe90f1555099b4f80a39016d30c20f1bf`.
2. TEST Scry IR: `248f68c942ec538187602727c6334bc6b91f7491455ad0489e0b11e66a218049`.
3. TEST Smith Rust projection: `58841edce01dcea844bf62a23258e2244c787bdeef22e3731e46d2e599fb984b`.
4. CODE Rune: `ca0757721411de5693c59de0080ade23b137fa1111678802dc6c90da34e6cf5a`.
5. CODE Scry IR: `e9801bd8739e0448082e8378869b7f08dc11e2798f9bb41f1205e0a0e3ade98f`.
6. CODE Smith Rust projection: `9c8ab16f9de4956ee956ad8706f8fa3df6002a620bf13e79ccd66249b6adfc3e`.

The v2 tranche reuses only the existing public `SubmitGraphRequest`,
`SubmittedTask`, and `SubmittedRetrySafety` schema definitions. The v1 mutation
adapter, tests, generated controller, and management command are outside this
qualification and are not included in the focused owner commit. The admitted
opaque-cursor composition dependency and mirrored canonical constraints are
bound to Chronos Model
`2c3f7d5b47cdd8db9d6f3c79ca6aca1e2212cb8e9e00935037781d46070a5c46`,
Engine admission
`519a3295d210cdf9cfb8c91815e553dd20ab0218bca192d120f6a87b28f5fe73`,
and Engine limits/model
`589512fe4ae16413ebda35be1b8794663b82efb1b680f8611ab430c1ec019163`.

The handwritten `headless_chronos_submit_graph_v2` module is limited to the mechanical boundary that Smith does not project: receiving existing `chronos_model::Worker` views, dispatching existing `Action::NextPage` and exactly one existing `Action::SubmitGraph`, enforcing fixed resource bounds, and serializing a content-minimal receipt. This is explicit projection debt; it may be retired when Smith can project asynchronous typed adapters without changing the source machine's meaning.

The same module also owns a pure request renderer. It accepts the exact profile
digest, one workstream, one authoritative finite revision, and the existing
typed task vector. It emits compact struct-ordered JSON, round-trips those bytes
through the same strict unknown-field-refusing loader and pure graph validator,
and derives the 32-lowercase-hex operation ID as the first 16 bytes of
`SHA256("pantheon.chronos.submit-graph-v2.operation-id\\0" || request_bytes)`.
The all-zero result is refused. Rendering performs no filesystem or owner call.
The management owner reloads the artifact and refuses an operation argument
that differs from the byte-derived identity before entering the replay fence.

Version 1 is unchanged. Version 2 has a distinct management command and shares the management session's operation replay fence with version 1.

## Invariants qualified

- A complete, unique, strictly ordered, revision-stable preflight is required before mutation.
- Canonical wire, Model, and Engine TaskSpec/graph constraints are checked before dispatch, including names, attempts, uniqueness, dependencies, capabilities, self-dependency, cycles, board conflicts, task capacity, and dependency-edge capacity.
- Page, row, estimated-byte, per-wait, and whole-traversal bounds fail closed.
- Mutation dispatch count is zero before complete preflight and exactly one afterward.
- Applied settlement begins bounded multi-page readback at one newer revision.
- Partial, refused, errored, stale, duplicate, substituted, or mismatched readback becomes `applied_readback_held`; mutation retry remains zero.
- RED/USE/golden fields distinguish observation traffic from mutation dispatch/retry, include initial and failed-page waits in traversal duration, and contain no task content.

## Focused result

`cargo test --manifest-path cli/Cargo.toml --lib headless_chronos_submit_graph_v2 --locked --offline`: 31 passed, 0 failed on 2026-11-28. Fixtures cover canonical malformed TaskSpec and graph refusal; unknown dependency and existing-task board conflicts; 64, 65, and 71 existing rows; page/row/byte/duration bound plus one; revision drift; duplicate/loop, empty-next, and order substitution; page-two refusal/error; definitive mutation refusal; OutcomeUnknown fencing; individual post-apply partial, stale, refused, unavailable, loop, duplicate, missing-task, and field-mismatch holds; and the no-retry-after-apply invariant. Renderer cases additionally pin exact canonical request, graph, and operation identities; strict unknown-field refusal; invalid profile/revision/empty-graph refusal; input preservation; every-byte operation binding; and all-zero operation refusal. Executable control-fault assertions—not unexecuted source-mutation claims—prove zero owner observation for static-invalid requests, zero mutation before complete preflight, exactly one mutation after it, complete-readback-only success, and zero replay.

Fresh 2026-11-28 DESIGN/TEST verification reproduced the recorded source and
Scry IR SHA-256 identities above. `smith fmt --check` passed for both machines;
`smith compatibility --target rust` returned `status=complete` with no
unsupported semantics for both. Fresh Rune Oracle v6 returned success with
authority source
`c66f1b69282b0676b6d34d7fee9dcfc7c0c1d6f81acde2b9f3c76882de4f72a8`.
The owner-selected authenticated Tellus endpoint returned typed
`Refused(503)`, `complete=false`; this is retained as an andon and no substitute
grounding was used.

Residuals: the canonical Model intentionally hides raw cursors and maps transport timeout/error into typed view signals. Therefore the adapter proves cursor safety through stable revision, strict global identity order/uniqueness, nonempty continuation pages, and traversal bounds; it does not duplicate or parse the owner's opaque cursor. A fresh human-authorized live gate remains required before rollout.
