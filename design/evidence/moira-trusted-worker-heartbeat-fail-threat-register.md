# Moira TrustedWorker heartbeat/fail threat register

| Threat | Required control | Qualification evidence |
|---|---|---|
| `SystemTime` forged as `EngineTime` | Exact `AdvanceTime` owner call precedes effect call | Call-order ledger; skip/swap mutants |
| Lost reply replay | Any owner-call non-success fences; zero replay | Per-call counters and transport mutants |
| Global revision inferred | Admission revision is immutable and no current revision is claimed | Revision-arithmetic mutant |
| Lease expiry reconstructed | Retain exact owner-returned initial expiry; replace only after definitive heartbeat | Initial-expiry case |
| Caller chooses settlement policy | Closed disposition mapping derives class, scheduler disposition, and reason | Three literal mapping rows |
| Result substituted | Exact bound result evidence required before calls | Evidence-mismatch zero-call case |
| Privileged client escapes facade | `try_into_client` returns client only from Idle | Active/Fenced extraction cases |
| Telemetry becomes authority | Observation is write-only best-effort and semantic-trace invariant | Observer-mode family |
| Cardinality or content leak | Closed dimensions; correlation excluded from labels; no identifiers or text | Schema allow-list inspection |
| Partial two-call success misreported | AdvanceTime success alone never claims Heartbeat/Fail success | Effect refusal/unknown cases |

Residual nonclaims: no runtime case or mutant has executed; process death,
persistence/restart reconciliation, sovereign Oculus delivery, performance,
deployment, and production readiness are outside this bounded seam.
