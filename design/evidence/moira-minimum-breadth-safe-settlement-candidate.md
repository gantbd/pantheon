# Moira minimum breadth-safe settlement — corrected candidate packet

Disposition: **DESIGN/TEST/INSTRUMENTATION/THREAT CANDIDATE; NOT ADMITTED**.

This binding correction retains one task, one privately retained claim, one
deadline-bounded tool-free local dispatch and one terminal settlement. It adds
no inherited Aegis authority: a fresh owner decision is always required.

## Corrected artifacts

| Artifact | SHA-256 | Scope |
|---|---|---|
| `design/runes/moira-minimum-breadth-safe-settlement.machine.rune` | `35e25c4766b8aa559fb4659dd35d483f49e1eb54d08810d371ccd0c330b7ad37` | Canonical DESIGN FSM |
| `design/runes/moira-minimum-breadth-safe-settlement-tests.machine.rune` | `c9aad927e8f1fafec5ac2958766a0e7e3a811ed42c1faf5754aea771fe361b11` | Independent TEST FSM design |
| `design/contracts/moira-minimum-breadth-safe-settlement-instrumentation.json` | `8dbfe434e2fb835129f452ffe472d5e003c96b3d3a9fd5c850c1d6bb8cbc80f8` | Bounded RED/USE/golden-signals contract |
| `design/evidence/moira-minimum-breadth-safe-settlement-test-oracle.json` | `73c0d5c6e23a199c4452bf962008d1ca48635998f9e4936bab0b1ca50f946611` | Closed design vectors/counters/mutants; not executed |
| `design/evidence/moira-minimum-breadth-safe-settlement-threat-register.md` | `22b09460509038d2fbc843e7c07a0ff37c8660c20afc02a1363bc1f328dfd658` | Threat contract and residual owners |
| This consolidated packet | reported externally after freeze | Matrices, provenance, delta, nonclaims and friction |

## Explicit prior lineage

This correction preserves, rather than rewrites from memory, the prior six
candidate identities:

| Prior artifact | Prior SHA-256 |
|---|---|
| DESIGN FSM | `47b9c140d0916389fa8c6d44391be9d80832786cb566d7a262e389fe86b1d5ca` |
| TEST FSM | `2b0decae24c4b05476b42c47a847767ac01008b939b2d2d6db04b4760b29f922` |
| Instrumentation | `d454afcf63008135140c0d889aa2fe66aec169cfaacfd9af006ef764d218d003` |
| Oracle | `b0ede48832b56f6601bb1d8586d7acb5c90a1adcec3cc63d5722dac8f6d00a64` |
| Threat contract | `648b0e95f7316392536778c31a980f9c4dd32a8ee40d740c4362ad64cf1f12c8` |
| Consolidated packet | `0167455589b5be2d3041cda012f045215177cacf46eacf8224ae88610ef4a05d` |

The full Heartbeat+Fail route remains Blocked by
`design/evidence/moira-v2_1-owner-projection-route-blocked.md`, SHA-256
`abc1c335db5f02b66f11cb22d79a36d4d834aa67a7c6d55a89750cfad219c569`.
This candidate does not supersede it.

## Grounded evidence roots

| Exact path | SHA-256 |
|---|---|
| `design/runes/pantheon-claimed-task-composition-root.machine.rune` | `31a2854baab344505ddaddf94f2ae27b4d1a5ea8684880d873122482876d6b63` |
| `design/runes/pantheon-claimed-task-local-agent-settlement.machine.rune` | `82f4f4021bf1096a3ef7b27923ff8af232c46825376beb066e6784bf5c415a37` |
| `design/runes/pantheon-claimed-task-local-agent-settlement-tests.machine.rune` | `1a1b48a54bef709c88eb0247b68e9170f1087b616b05ca16c9e7f58af886826f` |
| `../moira/adapters/moira-chronos-worker/src/lib.rs` | `be776c7f1d84e8b25d0e831ca40177db13d274675f8e7ba4545e66c8e2f59dc1` |
| `design/evidence/pantheon-claimed-task-local-agent-composer-v1-test-first-verification.md` | `090affd002f65ed17818eb1353f357285fcfda93afe576a0adc6b4a99830a3c5` |
| `design/runes/aegis-v2-owner-mapping.machine.rune` | `b54aecead1782b7e9a212d1e01b10e462cec7487b3c00fe4604a29725d1ea667` |
| `design/runes/aegis-v2-owner-mapping-tests.machine.rune` | `7f9598094da712e87e326011dfe944c20429c1bcb5e80c99123567b15bf8fa83` |
| `design/runes/daimon-authority-refusal-fidelity-v2-target.machine.rune` | `c7a6fb381e16ef287d1e78750a6fc946c78dd9a71e441850de5341c290fc4330` |
| `design/runes/daimon-authority-refusal-fidelity-v2-target-tests.machine.rune` | `87c4053c2ed8301e1f3465f9cc1367ee4948413e6b0a67d0e1f298f6a0ffa1c9` |

The Aegis identities are design lineage, not authority. The deployed owner must
separately establish current qualification and issue one fresh decision.

## Corrected decision matrix

| Condition | Proven effects | Exact disposition | Forbidden |
|---|---|---|---|
| Invalid/zero lease or margin, mixed clock, invalid time, checked overflow, reversed order, or deadline-bound equality | Claim 0; provider 0 | Refuse **before Claim** | Claim, dispatch or settlement |
| Valid pre-Claim algebra and exact owner claim | Claim 1; provider 0 | Retain task/incarnation/attempt/private lease/exact owner `expires_at` | Reconstructed expiry or authority export |
| Safe dispatch point missed after valid Claim | Claim 1; provider 0 | `Fail(ResourceUnavailable, Retry, "resource-unavailable")` once | Local retry, fallback, renewal |
| Fresh Aegis definitive zero-effect denial | Claim 1; provider 0 | `Fail(Policy, Terminal, "policy")` once | Inherited authority, dispatch or Fence |
| Daimon definitive pre-provider policy refusal | Claim 1; provider 0 | `Fail(Policy, Terminal, "policy")` once | Model-result fabrication |
| Daimon definitive pre-provider unavailable/not-ready | Claim 1; provider 0 | `Fail(ResourceUnavailable, Retry, "resource-unavailable")` once | Local retry/fallback |
| Daimon definitive pre-provider invalid-work | Claim 1; provider 0 | `Fail(InvalidWork, Terminal, "invalid-work")` once | Caller-selected mapping |
| Daimon proven `NotSent` | Claim 1; provider 0 | `Fail(ResourceUnavailable, Retry, "resource-unavailable")` once | Redispatch/local retry |
| Unclassified refusal with proven zero provider effect | Claim 1; provider 0 | Remain `Active`; raise Andon; owner reconciliation | Complete, Fail, Fence, retry, fallback, renewal, release |
| Authority/refusal/dispatch effect unknown | Claim 1; provider 0 or unknown/1 | `FenceUncertain` once | Complete, Fail, retry or fallback |
| Definitive `Completed` | Claim 1; provider 1 | `Complete` once; definitive Chronos receipt may propose `ReadyForReview` | `Done`, acceptance or rollout |
| Definitive `Failed` | Claim 1; provider 1 | `Fail(Execution, Retry, "execution")` once | Local retry |
| Definitive `Cancelled` | Claim 1; provider 1 | `Fail(Policy, Terminal, "policy")` once | Complete or Fence |
| Definitive `TimedOut` | Claim 1; provider 1 | `Fail(ResourceUnavailable, Retry, "resource-unavailable")` once | Local retry |
| Complete/Fail/Fence reply lost after possible send | Original settlement call 1; owner outcome unknown | `OutcomeUnknown`; no resend; no `ReadyForReview`; owner reconciliation only | Second settlement or inferred owner state |

`Retry` is a Chronos owner disposition, never permission for this seam to issue
a second claim or provider call.

## TEST and instrumentation invariants

- Invalid deadline/lease vectors prove every effect counter, including Claim, is
  zero.
- A classified zero-provider outcome has Claim 1, provider 0, exactly one mapped
  Fail and retry/fallback/renewal 0.
- An unclassified zero-provider refusal has Claim 1 and every later effect
  counter 0 while Andon/reconciliation remains visible.
- Unknown authority/effect has at most one Fence and no Complete/Fail/retry.
- A lost settlement reply records the original call but no receipt; it never
  increments `ready_for_review_receipts_total` and is never resent.
- Enabled, disabled, backpressured and failed telemetry preserve identical
  semantic decisions and owner calls.

Instrumentation remains bounded content-free RED (requests/errors/duration),
USE (one-slot inflight/capacity/saturation/deadline headroom) and golden signals
(traffic/latency/errors/saturation). No task, claim, lease, principal, exact
time, prompt, output, path, credential or event correlation becomes a metric
label. Telemetry is lossy and nonauthoritative.

## Semantic delta from prior candidate

1. Deterministic invalid deadline/lease input now refuses before Claim.
2. Missed safe dispatch after Claim is a classified zero-provider
   `ResourceUnavailable/Retry` Fail.
3. Aegis denial and total Daimon pre-provider refusal classes now have exact
   mappings; no Aegis authority is inherited from design lineage.
4. Proven NotSent maps `ResourceUnavailable/Retry` with no redispatch.
5. Unclassified proven zero-effect refusal remains Active under Andon rather
   than being fabricated as Fail or uncertainty.
6. Unknown authority/effect takes FenceUncertain.
7. Lost settlement reply has an explicit OutcomeUnknown, no-resend,
   no-ReadyForReview owner-reconciliation posture.

## Friction and residuals

- Full material-aware Rune→Smith projection is still Blocked by `abc1c335…`;
  a generic controller would be a weaker executable.
- Active Andon may remain held until owner classification or expiry. This is a
  bounded reconciliation posture, not long-running work permission.
- Exact settlement lookup/reconciliation remains an owner/runtime gap; this
  candidate only forbids resend and inference.
- Overlapping untracked Moira artifacts exist in the shared workspace. These
  six established paths alone were changed.
- No admitted Pantheon/Vellum write surface was available; direct design-tree
  editing remains dogfooding friction, not Vellum admission evidence.
- Hashes are artifact identities, not signatures, proof or authority.

## Nonclaims

No Scry validation, Smith compatibility/projection, generated controller, Rust,
fixture, model, semantic case, mutant, owner call, integration or runtime was
executed. This packet does not claim implementation, current Moira capability,
admission, ReadyForReview, Done, acceptance, go/no-go, rollout, release,
production fitness, resolution of `abc1c335…`, or resolution of settlement
lookup/reconciliation. Independent owners and the human sponsor retain every
admission decision.
