# Minimum-spine projection contract threat register

Status: design-only candidate. No implementation, projection, provider call,
integration, task mutation, or runtime authority follows from this register.

| ID | Threat | Required control | Qualification evidence |
|---|---|---|---|
| T01 | Owner, accountable owner-receipt, or compiler artifact substitution | Closed manifest recomputes every immutable digest, including Aegis `7cf9c84a…` and Daimon `e5c8c660…` owner receipts, before semantic interpretation | F01, F02, F20, M01, M20 |
| T02 | Scope smuggling through Heartbeat, renewal, long-running leases, publication, or rollout | Exact breadth allow-list; unknown and wider obligations refuse with zero output | F03, F04, M02, M03 |
| T03 | Partial semantic coverage | Total unique bidirectional obligation mapping to transformation, destination, fixture, mutant, and observation | F03, M02 |
| T04 | Ambient authority or handwritten glue | No shell, network, host path, environment, raw client, dynamic loading, callbacks, or inline source templates | F13, M10 |
| T05 | Stale or widened Aegis authority or unsafe deadline arithmetic | Bind exact scope, principal, epoch, lease, deadline, resource, operation, and decision; require one owner EngineTime and checked-add deadline plus safety margin strictly before retained owner expiry; equality, overflow, mixed clock, missing, converted, or reconstructed expiry refuses before Claim | F05, F20, M04, M20 |
| T06 | Public `NotSent` or nearby evidence treated as zero-effect proof | Require direct typed owner ledger with `provider_calls=0` and no-start proof; timeout, metric, error text, or public enum never proves zero effect | F07, F19, M06, M19 |
| T07 | `Started` collapsed to `NotSent` after transport loss | Started is monotonic; missing later evidence becomes `OutcomeUnknown/FenceUncertain` | F08, M05 |
| T08 | Terminal or settlement mapping collapse | Preserve the complete literal owner-admitted mapping: Completed→Complete; Failed→Execution/Retry; Cancelled→Policy/Terminal; TimedOut→ResourceUnavailable/Retry; admitted zero-effect predispatch rows remain distinct | F09, F10, F17, M07, M14, M17 |
| T09 | String-derived or overclassified refusal | Closed typed refusal vocabulary only; unclassified zero-effect refusal remains Active with Andon/reconciliation and never maps to Fail | F11, F18, M15, M18 |
| T10 | Blind retry or duplicate owner effect | One attempt; no retry/fallback; lost settlement reply is OutcomeUnknown and never resent | F08, F12, M08, M09 |
| T11 | Raw-client escape bypasses owner facade | Extraction impossible from Active or Fenced states; no raw port in generated interface | F13, M10 |
| T12 | Telemetry becomes an authority channel | Bounded content-free observations; loss/duplication/delay/reorder/forgery are semantically inert | F14, M11, M16 |
| T13 | Generator self-certifies | Fixtures, mutants, expected results, and oracle custody are independent and frozen before private preparation | F01-F16 |
| T14 | Partial buffers escape after failure | Complete-set eligibility; any post-preparation failure atomically revokes all output eligibility | F16, M12 |
| T15 | Qualification overstated as completion | Maximum transition is owner review / Chronos ReadyForReview; never Done, deployment, or rollout | F09, F15, M13 |
| T16 | Digest or qualification mismatch still emits bytes | Zero output before preparation; complete-set abandonment after any byte exists | F02, F16, M01, M12 |
| T17 | Cross-owner correlation substitution | Bind task, incarnation, attempt, operation, lease, authority, dispatch, terminal, and settlement correlation identities end to end; nearby matching values do not cure one substituted identity | F21, M21 |

## Residual risks and retained dissent

- The exact-target transformer is design prior art, not an admitted executable.
- Current Hestia readiness is `owner_unavailable`; no local-model economics or
  provider behavior is claimed.
- Current Chronos write disposition is `not_ready`; no Blocked or
  ReadyForReview task mutation is claimed.
- Telemetry sources are non-atomic across owners; correlation is evidence, not
  a transaction or settlement authority.
- The full Heartbeat+Fail production/long-running route remains Blocked under
  `abc1c335db5f02b66f11cb22d79a36d4d834aa67a7c6d55a89750cfad219c569`.
- Logical eligibility revocation is not an atomic memory-zeroization claim.

## Instrumentation doctrine

The contract applies RED, USE, and golden-signal views using only bounded
labels and numeric counts. Instrumentation may orient operators and reveal
friction, but it cannot select a transition, establish provider effect truth,
authorize settlement, qualify output, or move Chronos.
