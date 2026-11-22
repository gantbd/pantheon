# Moira V2.1 owner projection — route-blocked receipt

Disposition: **ROUTE BLOCKED before TEST or CODE projection**.

This receipt covers only the authorized attempt to project an executable semantic
adapter and runner from the accountable-owner-admitted V2.1 contract. It does
not reject that contract. It refuses a weaker executable.

## Bound inputs

| Input | SHA-256 |
| --- | --- |
| `design/runes/moira-trusted-worker-heartbeat-fail-owner-contract-v2_1.machine.rune` | `1348ad22ec9ba1f78c8a2e610fe5f843e90a3c724c06b2f7d0c7b159e3961510` |
| `design/contracts/moira-trusted-worker-heartbeat-fail-public-interface-v2_1.json` | `2897933ce445230ff5612e34c4d4c4b76158acf31981d0911b2f464942aa16e4` |
| `design/contracts/moira-trusted-worker-heartbeat-fail-instrumentation-v2_1.json` | `fe8e82070fe717cbf6321785e0bbe5d53010ac9b223806078349d23682363fba` |
| `design/evidence/moira-trusted-worker-heartbeat-fail-v2_1-threat-register.md` | `1e9092783e6a56129861a6efc66a34bcd1402b2fcf768fa7d9af1c37ef485dee` |
| `../moira/adapters/moira-chronos-worker/src/lib.rs` | `be776c7f1d84e8b25d0e831ca40177db13d274675f8e7ba4545e66c8e2f59dc1` |
| `../chronos/service/chronos-service/src/worker.rs` | `c85dcd5cebdd8d01f877b6a13cc241663d43a7bd0699121481f5dae0ae3d2847` |
| `../rune/bin/scry` | `23a89c6d1695dec0ad4d0ea46f5c7f99362978c808b99a45a3b22bbb0a0b54df` |
| `../rune/bin/smith` | `e7c493cf532bb6f5531fb952fba3d5c4cf857686c661555fadb6eefbc366928a` |
| `../rune/src/rust/smith/src/codegen_rust.rs` | `c8c99ab513730a282e53c47187dc02fd7b859f374824720f735dee1e77cf5805` |

All bound identities reproduced before this disposition.

## Exact blocker

Current Smith Rust projection emits a generic evidence-driven FSM controller.
Transition preconditions are opaque strings passed to a caller-supplied
`Evaluator::evaluate`; invoked children are opaque names passed to a
caller-supplied `Evaluator::settle_invocation`. Smith's own executable test adds
a handwritten evaluator harness after generation. Smith does not currently
project any of the following V2.1 material:

- typed `WorkerRequestV1::AdvanceTime`, `Heartbeat`, or `Fail` construction;
- operation-specific `CommandOutcomeV2` matching;
- private `LeaseToken`, exact owner `expires_at`, result binding, or state
  custody;
- total `ExtensionErrorV2` and `ResultWithheldStageV2_1` mapping;
- `WorkerSignalsV1` plus bounded adapter-signal composition;
- the `TrustedWorkerV2` public API or the compile-time absence of active/fenced
  client extraction;
- a closed semantic fixture, case runner, or mutation runner.

The current `smith compatibility --target rust` result is `complete` with
`unsupported: []`, but its own boundary says it is read-only compatibility
evidence, not code generation, authority, or runtime qualification. That result
is true only for the generic FSM semantics Smith recognizes. It is not evidence
that V2.1's typed owner contract can be projected.

Creating another machine and accepting Smith's generic controller would repeat
the exact weak projection rejected by independent IV&V: it would invoke no
`AdvanceTime`, `Heartbeat`, or `Fail` owner call. Making it executable would
require handwritten Rust or an unadmitted material adapter. Both are outside the
authorized route and violate the no-weak-executable constraint.

## Required resolution owner and proof

Rune/Smith toolchain ownership must provide an admitted, material-aware
projection route that can bind a Rune's closed domain schema and owner ports to
typed Rust without handwritten semantic glue, or explicitly admit a separately
forged adapter mechanism with equivalent source/IR/projection provenance. The
route must prove, before target emission:

1. every V2.1 domain type and closed mapping is represented;
2. owner calls are operation-specific and ordered `AdvanceTime` then effect;
3. private authority cannot be serialized, observed, or extracted;
4. generated TEST material executes all 37 cases and 13 mutants independently
   of generated CODE material;
5. unsupported or unmapped material emits zero target bytes and a typed
   refusal;
6. generated code carries exact Rune, Scry, Smith, material-schema, and owner
   source lineage.

This is a toolchain capability dependency, not a request to weaken or extend
Smith speculatively inside the Moira tranche. Chronos should link the blocked
owner-projection work to that resolution. A design owner must decide whether
the resolution belongs in Rune, Smith, Forge/material stock, or a separately
admitted owner adapter mechanism.

## Routing and economics

No local or frontier model was invoked. Hestia remained previously observed as
`owner_unavailable`; no readiness, token, cost, or task result was invented.
The blocker is deterministic and reproducible from the bound tool surfaces, so
additional inference would add cost without changing admissibility.

## Nonclaims

- No new TEST or CODE Rune was authored.
- No Rust was generated, handwritten, edited, compiled, or executed.
- None of the 37 semantic cases or 13 mutants executed.
- No Moira, Chronos, NativeHost, composer, Oculus, deployment, or runtime state
  changed.
- V2.1 remains an owner-admitted contract design only.
- This receipt does not identify the correct toolchain architecture; it only
  proves the currently admitted Smith Rust route cannot deliver the authorized
  artifact without unadmitted semantic glue.
