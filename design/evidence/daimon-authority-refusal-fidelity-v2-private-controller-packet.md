# Daimon authority-refusal-fidelity V2 private controller packet

Date: 2026-11-21  
Disposition: **WITHHELD — generated controllers do not map effectfully to Daimon owner seams**

## Executive result

Pantheon, Scry, and Smith were exercised against the admitted CODE and TEST
Runes without mutating the Daimon sibling repository. Exact-source Pantheon
Rune-author refused the request at its owner boundary because its current
request dialect does not admit `$.exact_sources`. Direct Scry and Smith produced
private, target-valid Rust controllers and both compile as libraries.

The controllers preserve topology, obligation text and digests, transition
selection, lineage, and content-free controller observations. They do **not**
define Daimon data variants, wire frames or tags, capability negotiation,
Aegis-source classification, client receipts, provider-call ledgers, or Hermes/
Oculus schemas. Their evaluator accepts arbitrary booleans and imports no
Daimon owner crate. Applying them would create a parallel declarative controller
without implementing or proving the owner behavior.

This is a projection boundary gap, not a CODE/TEST Rune defect and not a reason
to weaken Smith. The smallest missing capability is a qualified
`daimon-owner-seam-projection-v1` adapter plus a closed exact-target manifest.
It must consume Smith lineage and refuse unless every CODE and TEST obligation
is bound to an exact owner seam, independent oracle, and buffered Vellum patch.

## Pantheon Rune-author evidence

Request:

- `design/requests/daimon-authority-refusal-fidelity-v2-exact-source.rune-author.json`
- SHA-256 `bbd3d222b78512015069c47ec531a782a1703390273238c71fd3c3c04a411514`

Command:

```text
target/debug/pantheon rune-author \
  design/requests/pantheon-claimed-task-local-agent-settlement.rune-profile.json \
  design/requests/daimon-authority-refusal-fidelity-v2-exact-source.rune-author.json
```

Private response `/tmp/daimon-v2-rune-author.json` has SHA-256
`6d162d9af23a56bdc4c414fb5d7bb3db395f693a4c32e1f2ca945c086e27f3a8`.
It returned:

- `status=refused`, `complete=false`;
- `machine_state=author_refusal_returned`;
- `classification=owner_refusal`, `adapter_errors=0`;
- path `$.exact_sources`, reason `unknown field`;
- one request, 15 ms, no intentional workspace or network binding;
- `oculus_published=false` and inline private result only.

The refusal is correct for the current dialect. Reconstructing the admitted Rune
through the narrower structured request would omit structural refs and exact
existing-source identity and is therefore not an acceptable substitute.

## Exact private Scry and Smith results

| Private artifact | SHA-256 | Size | Result |
|---|---|---:|---|
| CODE Scry IR `/tmp/daimon-v2-code.ir` | `0779841f2891c9cdd9a3024e5b919196f5f9b3bb524de25daa57b8a7781fc924` | private | Scry PASS |
| TEST Scry IR `/tmp/daimon-v2-test.ir` | `890f513ef3699220987286caf3c1c771b2bba5c5692dc24e173bd74a737947eb` | private | Scry PASS |
| CODE controller `/tmp/daimon-v2-code-controller.rs` | `ab113db1656d6e4a996abe1235242e6a8b29de04e47508674c25f0dc7f0153b9` | 98,688 bytes | Smith projection; `rustc --crate-type lib --edition 2024` PASS |
| TEST controller `/tmp/daimon-v2-test-controller.rs` | `5436550efc18e3da46fe76b92e17549a3e6c098a884e5fceea90dde775a6e320` | 84,042 bytes | Smith projection; `rustc --crate-type lib --edition 2024` PASS |
| CODE library `/tmp/libdaimon_v2_code_controller.rlib` | `10744c5a6fc95c6298f19c2d3704bb10216eb6dfd83ad67d14054e37a12a3e52` | private | compiler output only |
| TEST library `/tmp/libdaimon_v2_test_controller.rlib` | `e1fcfcfe35d9ffc4b9ff7d2a1d594e067c9d8153255a2faf55c0d702bb982b8e` | private | compiler output only |

Smith identities embedded by the controller match the canonical CODE and TEST
source and IR identities. No generated file was written to Pantheon or Daimon.

## What Smith projected and what it did not

The CODE projection contains:

- nine FSM state variants and eight signal variants;
- precondition and postcondition obligations with exact digests and prose;
- generated transition cardinality, chooser, evaluator, observer, refusal, and
  lineage machinery;
- controller-level timing and saturation observations.

The TEST projection contains the analogous seven-state qualification controller
and exact independent-test obligations.

Neither generated artifact contains an import or typed reference to
`daimon_host`, `daimon_protocol`, `daimon_wire`, `daimon_service`,
`daimon_client`, `daimon_local_daemon`, Hermes, or Oculus. Neither contains an
`AuthorityRefusalV2`, tag encoder/decoder, capability frame, provider counter,
owner receipt, or executable test fixture. `provider_call=0` appears only in
obligation strings evaluated by a caller-supplied boolean evaluator.

## Exact semantic target diff

The target inventory is bound to these current source identities:

| Owner seam | Current SHA-256 |
|---|---|
| `crates/daimon-host/src/lib.rs` | `94037809565ac6e16d82e83bbcaa669c5021fdbb69274718184d68345dbed5b2` |
| `adapters/daimon-aegis/src/lib.rs` | `60888205506095f07dc5617f348fe3ea506ea69636983e8a9556c44d1dda1128` |
| `crates/daimon-protocol/src/lib.rs` | `22ddbcdbcb84b9a8f06bbefefd694e58174ec18f1b818680a69390c6c9e94d64` |
| `crates/daimon-protocol/src/agent.rs` | `b7fa1cf575d22579701f02950f6b5d8b2634111272b9a8f33ad10399ac40ecec` |
| `crates/daimon-service/src/lib.rs` | `777984f8cbff3656bb1dda0b8daf2983208944f5e7fa08e64d7515f5243725cb` |
| `crates/daimon-service/src/agent.rs` | `513bb3f21d8ca2725cf166b489f07bf1ce6f6586985bf3bb05e434aa80a951ca` |
| `crates/daimon-wire/src/lib.rs` | `b19695ef8a7093c1911d445ab566ab2f3ec795806f44e11eb5120c72104bbdc5` |
| `crates/daimon-wire/src/agent.rs` | `3a9786ed9f00fd8fb29d4df60ace8819878c0e065c8732da05d510d53ee10fa8` |
| `crates/daimon-client/src/unix.rs` | `f172031b6cb9d0fb1f2cf771330b772f17ef14d4eba4092fcefb15ce6dc5eb12` |
| `crates/daimon-local-daemon/src/lib.rs` | `d7230e37bb6d5bf8c6d8e542f9e141429727e3691efbed23c757170f85025370` |
| `crates/daimon-local-daemon/src/unix.rs` | `4d8c9741a65952e66468f90610d3a70ad4a0caab97fa664bd12de95d6ef64147` |

| Semantic seam | Current target | Required V2 mapping | Controller mapping | Verdict |
|---|---|---|---|---|
| Compatibility handshake | Daemon writes the unchanged V1 session frame and immediately enters the model or agent request loop; client decodes only the session | DAIMONW1 transport-control kinds 9/10, exact required capability/digest/operation, immutable connection mode, legacy immediate-request path | States and obligation prose only | Missing effectful seam |
| Aegis transport/source classification | Adapter maps every client error to `Unavailable`, preserves only `Expired`, and maps every other accepted/refused result to `Denied` | Closed 15-row source classifier retaining NotSent vs OutcomeUnknown, invalid reply, wrong owner, stale epoch, revoked and fenced | No adapter types or matches | Missing effectful seam |
| Host refusal algebra | `AuthorityRefusalV1::{Denied,Expired,Unavailable}` | Fifteen-variant `AuthorityRefusalV2` plus opaque owner/operation correlation | Generated controller has FSM states, not host refusal values | Missing type projection |
| Execution service | Authority runs before attempt/prepare/provider; `authority_refusal` collapses Denied and Unavailable; provider call occurs later | Exact V2 reply, zero provider call for every initial class, no retry, retained child receipt | Obligation evaluator can assert but cannot inspect service/provider ledger | Missing service adapter and oracle |
| Model protocol | General `RefusalV1` variants, no V2 authority family or correlation receipt | Fifteen authority-specific variants without changing old variants | No protocol definitions | Missing type projection |
| Model wire | Existing refusal tags 0..20 and reply kinds 5..8; no negotiated profile | V1 bytes frozen; negotiated V2 authority tags 21..35; reject mixed/unassigned tags | No codec or golden bytes | Missing codec projection |
| Agent service | `map_refusal` maps authority/tool denial together, capacity/exhausted together, and defaults all remaining classes to `InvalidInput` | Identity mapping of all 15 classes with exact correlations and first-boundary fence | No service mapping | Missing effectful seam |
| Agent protocol/wire | 21 generic variants and tags 0..20 under `DAIMONA2` | Same 15 authority variants and tags 21..35 after transport negotiation | No protocol or codec definitions | Missing type/codec projection |
| Client | Connect reads only session handshake; request write/read errors after construction become `OutcomeUnknown`; no capability state or refusal receipt | Required-mode negotiation, distinct compatibility refusal/fence, exact V2 decode and versioned child receipt | No client port or receipt | Missing client adapter |
| Owner provenance | Refusal enums carry no authority operation or owner receipt identity | Exact session/request/authority-operation/owner correlations outside the one-byte tag | Only static obligation digests | Missing receipt algebra |
| Independent tests | Some useful provider-call and durable no-redispatch tests exist, but no 15-row initial-refusal matrix, capability matrix, or V1 byte ledger | Literal independent fixtures, 15 zero-call rows, capability and mixed-mode mutants, model→agent and agent→client fence families | TEST controller schedules boolean obligations but creates no fixture | Missing test projection adapter |
| Instrumentation | Local daemon health exposes ready, active/accepted/refused connections, outcome-unknown, and saturation | Bounded RED/USE/golden/cost-zero class/stage signals, noninterference, Hermes/Oculus delivery | Controller observer reports controller timing only | Missing owner observation adapter/schema |

The favorable execution ordering is reusable: current service authorization
precedes attempt validation, durable preparation, and provider invocation. The
existing durable tests also prove selected zero-call/no-redispatch cases. They
do not constitute the exhaustive V2 oracle.

## Smallest missing projection capability

Name: `daimon-owner-seam-projection-v1`.

This should be a Pantheon-owned, Vellum-buffered projection adapter, not a
weakening or ad-hoc extension of Smith. Smith remains the canonical Rune-to-
controller projector. The adapter consumes:

1. exact CODE and TEST Rune, Scry IR, Smith controller, and tool identities;
2. a closed manifest whose every entry binds an obligation digest to an exact
   target repository, source SHA, Rust symbol/owner seam, transformation kind,
   generated destination, independent test oracle, and observation schema;
3. the frozen V1 golden-byte/tag ledger and the canonical 15-row V2 table;
4. explicit expected target hashes so target drift refuses before generation.

The closed transformation kinds needed for this slice are:

- append enum variants without renumbering existing variants;
- append codec frame kinds and tags with literal golden fixtures;
- add exhaustive one-to-one match arms;
- add connection-local required capability state and refusal receipt fields;
- add direct owner/provider counters and independent fixture cases;
- add bounded content-free observation schemas;
- add imports/module registrations required by generated artifacts.

The adapter must output one private multi-file Vellum change-set, semantic-diff
ledger, independent TEST change-set, and instrumentation packet. It must refuse
on an unbound obligation, unknown symbol, changed source hash, non-exhaustive
mapping, V1-byte change, unqualified observation sink, missing independent
oracle, or any generated hand-edit requirement. It grants no publication,
merge, status, acceptance, or rollout authority.

A manifest alone is insufficient today because no qualified consumer maps it
to owner code; a generic Smith controller alone is insufficient because its
evaluator can merely assert booleans. Both the closed manifest schema and its
qualified Pantheon/Vellum adapter are the minimum honest bridge.

## Independent test and instrumentation obligations retained for the bridge

- Byte-compare every current V1 handshake, request, reply, model and agent
  refusal fixture; V1 decoders reject tags 21..35.
- Exercise exact/missing/legacy/refused/malformed/wrong-magic/session/family/
  version/digest/operation/ordering/duplicate/late/uncertain negotiation.
- Drive all 15 source rows through host, model protocol/wire, agent service/
  protocol/wire and client receipt using literal expected ordinals and tags.
- Read a provider ledger directly and prove zero for every initial refusal and
  compatibility failure; emitted metrics are never the oracle.
- Independently mutate valid-model→agent and valid-agent→client boundaries and
  require the first semantic fence with prior evidence retained.
- Prove OutcomeUnknownAfterSend retains one unresolved authority operation and
  grants no retry or fallback.
- Prove RED, USE, golden, capability, recovery and cost-zero observations are
  bounded, content-free, low-cardinality, and noninterfering under loss,
  duplication, reorder, delay, and forgery.
- Run proportional real-process model and agent socket tests after deterministic
  fixture qualification; runtime absence remains a nonclaim rather than green.

## Dendrite and Chronos candidates

Live Dendrite routing reports that canonical trigger fold `88e4aa...` lacks
`reviewing-fsm-semantics`, `owner-contract-design`, and
`supervising-child-sagas`, while dogfood fold `f211be...` contains the intended
routes. This is a corpus promotion/reconciliation gap, not model or prompt
failure and not automatic authority. The packet does not repair or claim those
routes.

Proposed Chronos candidates, not forged records or statuses:

- qualify `daimon-owner-seam-projection-v1` and its closed manifest schema;
- add exact-existing-source support to Pantheon Rune-author without weakening
  current strict request validation;
- reconcile and promote the three proven Dendrite trigger routes from dogfood
  to the canonical fold with independent corpus review;
- add a Vellum buffered multi-file generated-patch proposal and semantic-diff
  review surface;
- add a reusable append-only wire ledger and independent provider-effect oracle.

## Nonclaims

- No Daimon, Rune, Smith, Scry, Vellum, Hermes, Oculus, or Dendrite source was
  mutated.
- No Rust was hand-authored or applied.
- Private controller compilation does not prove owner integration or runtime
  behavior.
- No Vellum publication or change-set occurred.
- No Chronos item or status was created.
- No human acceptance, go/no-go, merge, deployment, or rollout is authorized.
