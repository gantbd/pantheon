# Moira TrustedWorker heartbeat + Fail V2.1 threat register

Status: candidate design evidence only. This register neither admits the contract nor authorizes implementation.

| Threat | V2.1 control | Required qualification evidence |
|---|---|---|
| Global Chronos revision represented as a claim-local successor | V2 names only `claim_expected_revision`, the exact pre-command input; it exposes no admission/current/successor revision | Reject every `+1`, `current`, `admission`, or successor mutant; owner source review |
| Shared dispatcher change alters Claim/Revoke/Complete/FenceUncertain | V2 uses operation-specific private dispatch and leaves V1 `call`/`advance_time` untouched | Source boundary diff plus regression qualification for all V1 sagas |
| `ResultWithheld` treated as non-execution or left unmapped | Closed `ResultWithheldStageV2_1` has exactly `Heartbeat.AdvanceTime`, `Heartbeat.Effect`, `Fail.AdvanceTime`, and `Fail.Effect`; every row returns dedicated `ResultWithheld { stage }`, fences, and forbids replay | Exercise all four rows; prove zero default/unmapped path, no second/repeated call, and no success claim |
| Instrumentation invents or double-counts owner facts | Reuse `WorkerSignalsV1`; adapter counters cover only preflight/private state/receipt | Counter-ownership table, saturation cases, missing-snapshot cases, no-oracle tests |
| Active or fenced raw client escapes | New `TrustedWorkerV2`; no `into_client`; Idle-only consuming `try_into_client`; no V2-to-V1 conversion | Compile-fail API cases, Active/Fenced preservation cases, public API inventory |
| Migration silently reinterprets V1 receipt semantics | V1 and V2 coexist; V2 uses `ClaimReceiptV2`; explicit caller migration/qualification | Mixed-version refusal cases and migration ledger |
| Initial expiry is reconstructed | Retain exact owner-returned `Running Claim.expires_at` | Claim custody case plus reconstructed-expiry mutant |
| AdvanceTime success is mistaken for effect success | Exact two-call saga; private commit only after matching effect `Ok` | Partial-success/refusal/withheld/transport/wrong-outcome cases |
| Failure policy is caller-controlled | Closed Failed/Cancelled/TimedOut mapping | Mapping cases and class/disposition/reason mutants |
| Telemetry changes semantic state | Both signal sources are nonauthoritative and best effort | Drop/duplicate/reorder/saturate telemetry without verdict change |

## Residual risks and owner decisions

- `WorkerSignalsV1` is a service snapshot, not an atomic per-adapter receipt. V2.1 permits bounded observation but makes no exact cross-source attribution claim. Telemetry is explicitly lossy, noncausal, and nonauthoritative; no semantic verdict depends on it.
- V1 retains an unconditional `into_client`; the V2 composer path must refuse V1 rather than imply the legacy API is repaired.
- The claim owner still returns no authoritative post-command revision. A future owner receipt may add one, but V2.1 does not depend on or anticipate it.
- A repository implementation would need owner-approved module/API placement and a complete qualification plan; neither is authorized here.

## Hard nonclaims

No adapter, runner, repository Rust, semantic case, mutant, integration, runtime, deployment, Oculus delivery, or readiness claim is produced by this design tranche.
