# Daimon minimum-seam dispatch evidence threat register

Date: 2026-11-21  
Scope: design evidence contract only

| Threat | Required control | Verification obligation | Failure posture |
|---|---|---|---|
| A timeout or string is treated as `NotSent` | Only a typed transport-owner no-start receipt plus direct zero-call ledger may establish `NotSent` | Mutate timeout, error text, missing reply, and nearby refusal independently | `OutcomeUnknown`; fence |
| Authority denial is collapsed to policy denial | Preserve exact Aegis V2 decision and owner receipt | Exercise policy denial and every other zero-effect denial separately | Other refusal stays Active + Andon or fences if truth is unknown |
| Hestia readiness is mistaken for model conformance or task success | Treat readiness as a bounded owner fact only | Supply Ready, Degraded, Unavailable, and Unknown fixtures | No execution success claim |
| Provider call starts before its durable start record | Commit start at the owner boundary before accepting a terminal result | Crash and transport-loss mutants around the boundary | Call disposition unknown; fence |
| Started effect is relabeled `NotSent` | Bind exact operation to direct provider ledger | Lose reply after one start and attempt reclassification | `OutcomeUnknown`; no retry |
| Definitive outcome collapses to generic failure | Preserve `Completed`, `Failed`, `Cancelled`, and `TimedOut` independently | Literal four-row roundtrip with wrong-class mutants | First mismatch fences |
| `Uncertain` is treated as terminal | Exclude it from definitive terminal algebra | Substitute `Uncertain` for every terminal row | `OutcomeUnknown`; fence |
| Wrong task, attempt, operation, invocation, or result evidence is accepted | Compare every immutable correlation and digest | One-field substitution per dimension | Fence at first mismatch |
| Duplicate, late, replayed, or mixed-version evidence is accepted | One operation, one negotiated profile, replay-stable owner receipt | Duplicate/late/replay/version mutants | No new call or settlement |
| Raw client or port bypasses the bounded facade | No raw-client extraction from the composer-facing surface | Compile/API-negative proof in later qualification | Refuse admission |
| Retry or fallback is inferred from `Retry` severity | Keep severity descriptive and grant no local redispatch | Attempt same/alternate provider dispatch after every row | Refuse and retain original receipt |
| Lost Moira settlement reply causes resend | Treat lost Complete/Fail/Fence reply as `OutcomeUnknown` | Drop each settlement reply and attempt resend | Owner reconciliation only |
| Telemetry forges semantic truth | Owner receipt and direct ledger are sole truth | Drop, duplicate, delay, reorder, and forge observations | Instrumentation debt only |
| Sensitive content leaks through observations | Closed allow-list; bounded enums; digests only as event attributes | Schema/privacy fixture and high-cardinality mutant | Drop/refuse observation, never owner effect |
| Hestia or Chronos unavailability is hidden | Retain typed refusal and nonclaim | Owner-unavailable/not-ready fixtures | Route remains blocked |

## Residual risks

- Current Daimon authority and client surfaces collapse source distinctions.
- Current model execution records `OutcomeUnknown` before provider dispatch, so
  the public boundary cannot yet prove `NotSent` versus started effect.
- Hestia readiness is an endpoint observation, not model conformance.
- Cross-source telemetry is non-atomic and cannot reconcile owner truth.
- Full Heartbeat+Fail maturity remains Blocked under `abc1c335…`.

No residual is accepted for runtime by this design artifact.
