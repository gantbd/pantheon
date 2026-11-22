# Daimon refusal-fidelity minimum-seam design admission candidate

Date: 2026-11-21  
Scope: design admission only; no projection, implementation, integration, provider invocation, or runtime claim

## Candidate disposition

**ADMIT DESIGN ONLY** the existing Daimon authority-refusal-fidelity V2 target
as the typed evidence boundary consumed by the Moira minimum breadth-safe
settlement seam.

The current Daimon runtime is **not eligible** for the breadth run. It preserves
the five definitive execution dispositions, but current authority and client
boundaries collapse refusal provenance and do not expose owner-proof that a
provider call was not sent. The admitted target is therefore a contract and
qualification obligation, not evidence that the deployed owner implements it.

## Immutable parent evidence

| Evidence | SHA-256 |
|---|---|
| Moira minimum-seam FSM | `35e25c4766b8aa559fb4659dd35d483f49e1eb54d08810d371ccd0c330b7ad37` |
| Moira minimum-seam TEST FSM | `c9aad927e8f1fafec5ac2958766a0e7e3a811ed42c1faf5754aea771fe361b11` |
| Moira instrumentation | `8dbfe434e2fb835129f452ffe472d5e003c96b3d3a9fd5c850c1d6bb8cbc80f8` |
| Moira oracle | `73c0d5c6e23a199c4452bf962008d1ca48635998f9e4936bab0b1ca50f946611` |
| Moira threat register | `22b09460509038d2fbc843e7c07a0ff37c8660c20afc02a1363bc1f328dfd658` |
| Moira owner packet | `bc4eed1ae6d342e51eb2728128f6a061698702f73a6242333da272fdda768d4c` |
| Aegis V2 admission packet | `cf41338cf66b4607ae2a62ded8d3ba9a8b4e0916cfb0524e87ff88e3ef8ad818` |
| Full Heartbeat+Fail blocked receipt | `abc1c335db5f02b66f11cb22d79a36d4d834aa67a7c6d55a89750cfad219c569` |

## Canonical Daimon design evidence

| Evidence | SHA-256 | Admission |
|---|---|---|
| `design/runes/daimon-authority-refusal-fidelity-v2-target.machine.rune` | `c7a6fb381e16ef287d1e78750a6fc946c78dd9a71e441850de5341c290fc4330` | design input only |
| `design/runes/daimon-authority-refusal-fidelity-v2-target-tests.machine.rune` | `87c4053c2ed8301e1f3465f9cc1367ee4948413e6b0a67d0e1f298f6a0ffa1c9` | independent qualification contract |
| `design/evidence/daimon-authority-refusal-fidelity-v2-target-review.md` | `f66d7dc34ffd92ff409b1bd1c73f587c2aa32acdeb26334cf5154b042a13c747` | prior owner review |

The V2 target is additive and exact: it requires explicit capability
negotiation before authority-bearing requests, preserves V1 bytes, carries
typed source provenance through each boundary, refuses downgrade, and records
`NotSent` separately from `OutcomeUnknownAfterSend`. It grants no parent-saga
or settlement authority.

## Owner-source evidence

| Owner source | SHA-256 | Relevant fact |
|---|---|---|
| `../daimon/crates/daimon-protocol/src/lib.rs` | `22ddbcdbcb84b9a8f06bbefefd694e58174ec18f1b818680a69390c6c9e94d64` | preserves `Completed`, `Failed`, `Cancelled`, `TimedOut`, `Uncertain`, but V1 refusals are not provenance-complete |
| `../daimon/crates/daimon-client/src/lib.rs` | `65e8c587ad389e47336db0376babc6a8bbc9e1018bd4f9b56017e77f538d22eb` | read facades collapse results to `Denied` or `Unavailable`; execution clients expose the raw port |
| `../daimon/crates/daimon-service/src/lib.rs` | `777984f8cbff3656bb1dda0b8daf2983208944f5e7fa08e64d7515f5243725cb` | maps `AuthorityRefusalV1::Unavailable` to `AuthorityDenied`, erasing unavailability provenance |
| `../daimon/crates/daimon-service/src/model.rs` | `e8295f1cddcd823d2fbfd3c4d1290f443f18284ea251496bd6af9a30d7fb78a8` | persists `OutcomeUnknown` before provider dispatch and cannot publicly prove `NotSent` versus started effect |
| `../daimon/crates/daimon-host/src/lib.rs` | `94037809565ac6e16d82e83bbcaa669c5021fdbb69274718184d68345dbed5b2` | host authority refusal has only `Denied`, `Expired`, `Unavailable` |
| `../daimon/adapters/daimon-aegis/src/lib.rs` | `60888205506095f07dc5617f348fe3ea506ea69636983e8a9556c44d1dda1128` | Aegis transport errors become `Unavailable`; non-expiry owner refusals become `Denied` |
| `../daimon/crates/daimon-local-daemon/src/lib.rs` | `d7230e37bb6d5bf8c6d8e542f9e141429727e3691efbed23c757170f85025370` | transport distinguishes `NotSent` and `OutcomeUnknown` internally |
| `../hestia/crates/hestia-protocol/src/lib.rs` | `97a56fc0bc999db7a17df36c6dcb4125686bad43c910f584bcbda94fbd056641` | readiness and lifecycle expose typed `Unknown`, `Unavailable`, and `OutcomeUnknown` owner facts |

## Total minimum-seam decision table

The Daimon child receipt carries source class, stage, exact operation identity,
owner-receipt identity, provider-call disposition, and effect certainty. Moira
owns settlement; Daimon does not choose a Chronos transition.

| Daimon evidence | Required proof | Moira-visible class | Allowed minimum-seam action |
|---|---|---|---|
| Aegis `policy-denied` | exact Aegis V2 owner receipt; provider call count `0`; effect absent | `PolicyDeniedBeforeSend` | `Fail(Policy, Terminal)` |
| owner `unavailable` or `not-ready` | typed Hestia/provider-owner receipt; provider call count `0`; effect absent | `UnavailableBeforeSend` | `Fail(ResourceUnavailable, Retry)`; Retry grants no redispatch |
| invalid work | typed validation refusal before provider dispatch; provider call count `0`; no caller text classification | `InvalidWorkBeforeSend` | `Fail(InvalidWork, Terminal)` |
| transport `NotSent` | transport-owner receipt bound to exact operation; proof that no provider call crossed the boundary | `NotSentBeforeProvider` | `Fail(ResourceUnavailable, Retry)`; Retry grants no redispatch |
| unclassified refusal with proven zero effect | exact refusal retained; provider call count `0`; no admitted total mapping | `UnclassifiedZeroEffect` | remain Active; raise Andon; owner reconciliation only |
| authority or launch ambiguity | call may have started, authority/effect truth unknown, contradictory receipt, or invalid/impossible reply | `OutcomeUnknownAfterSend` | `FenceUncertain`; no Fail, retry, fallback, or resend |
| definitive provider result `Completed` | one result bound to exact execution, attempt, provider, invocation evidence, and result digest | `Completed` | propose `Complete`; only its owner receipt may permit `ReadyForReview` |
| definitive provider result `Failed` | same binding and one definitive disposition | `Failed` | `Fail(Execution, Retry)`; Retry grants no local redispatch |
| definitive provider result `Cancelled` | same binding and one definitive disposition | `Cancelled` | `Fail(Policy, Terminal)` |
| definitive provider result `TimedOut` | same binding and one definitive disposition | `TimedOut` | `Fail(ResourceUnavailable, Retry)`; Retry grants no local redispatch |
| provider result `Uncertain` or owner settlement reply lost | exact operation retained; outcome not definitive | `OutcomeUnknown` | fence/reconcile; never resend and never propose `ReadyForReview` |

No row may be selected by error text, status-message substring, caller-chosen
enum, nearest legacy refusal, observation, or timeout inference. A receipt that
does not prove its row is `OutcomeUnknown` or `UnclassifiedZeroEffect` as
specified above; it is never normalized to a more convenient class.

## Required evidence vocabulary

The typed child receipt must bind these bounded facts without protected content:

- protocol/profile version and exact mapping digest;
- session, execution, task-incarnation, attempt, authority-operation, and
  owner-receipt digests;
- stage: `aegis`, `hestia-readiness`, `provider-transport`,
  `provider-execution`, `daimon-settlement`, or `client-observation`;
- disposition from the closed table above;
- provider-call disposition: `zero-owner-proven`, `one-started`, or `unknown`;
- effect certainty: `absent`, `definitive`, or `unknown`;
- result/invocation evidence digests where a provider result exists;
- one closed next-safe-action code that confers no authority.

Credentials, prompts, outputs, policy text, raw identifiers, endpoint material,
grant contents, and refusal strings are prohibited. Correlation digests remain
event attributes, never metric labels.

## Proof obligations before projection or breadth execution

1. The V2 capability profile and mapping digest are negotiated before the
   authority-bearing request; any mismatch produces zero authority requests and
   zero provider calls without V1 fallback.
2. Literal fixtures independently prove all admitted source classes at every
   host, model, wire, agent, client, and parent-composition boundary.
3. A direct owner/provider ledger proves zero calls for every pre-provider
   refusal; emitted telemetry is insufficient.
4. `NotSent` and `OutcomeUnknownAfterSend` remain distinct through every layer.
5. The five execution dispositions round-trip without collapse and retain exact
   invocation/result evidence.
6. Ambiguous transport, malformed reply, mixed-version, wrong correlation,
   duplicate, late, or replayed evidence fences and never selects a nearby row.
7. Dropped, duplicated, delayed, reordered, or forged Hermes/Oculus events do
   not change owner state, provider-call truth, mapping, or settlement.
8. The public bounded client cannot extract a raw port or obtain authority to
   retry, fall back, resume, or choose a settlement.

## Telemetry contract

RED, USE, golden-signal, and cost observations may report closed stage, class,
call-disposition, effect-certainty, latency bucket, and zero/one/unknown call
counts. They are lossy, noncausal, content-free, bounded-cardinality, and
nonauthoritative. Owner receipts and direct ledgers remain the semantic source
of truth.

## Economics and local-model routing

Literal matrix generation, digest verification, codec fixture generation,
provider-ledger checks, mutation execution, and receipt assembly are bounded
mechanical work suitable for deterministic tooling or a constrained local
model after Hestia readiness is owner-proven. Contract admission, ambiguous
effect classification, security disposition, and semantic acceptance remain
with accountable owners and independent IV&V. Current Hestia
`owner_unavailable` forbids claiming local-model savings or silently routing
mechanical work to a frontier model.

## Residual risks and dissent

- The V2 target is broader than the first breadth seam because it retains all
  fifteen authority classes. That breadth is accepted as an append-only owner
  taxonomy, while the parent may consume only the explicitly admitted rows.
- Current public Daimon surfaces collapse distinctions, so design admission
  does not imply an incremental runtime patch is safe.
- Current execution clients expose `into_port`; the bounded composer-facing
  client must not expose that escape.
- Hestia readiness proves endpoint readiness, not model conformance or task
  success.
- Cross-source telemetry is not atomic and cannot reconcile owner truth.

## Nonclaims

- No Rune, Scry, Smith, Forge, Daimon, Hestia, Aegis, Moira, or Rust source was
  changed by this review.
- No semantic fixture, provider ledger, mutant, process, or model was executed.
- No V2 capability negotiation or typed refusal path exists in the current
  runtime merely because the target Runes are admitted for design.
- No projection, integration, deployment, production, local-model economics,
  Chronos mutation, human go/no-go, or rollout readiness is claimed.

## Proposed accountable-owner disposition

Admit this packet and the bound V2 CODE/TEST Runes for **design progression
only**. The next program transition, if the Daimon owner concurs, is independent
admission of a minimum-seam projection/qualification plan. No implementation
may begin until that plan proves exact preservation of this table and the
immutable Moira/Aegis parents.
