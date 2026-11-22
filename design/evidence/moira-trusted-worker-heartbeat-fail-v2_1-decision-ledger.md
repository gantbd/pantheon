# Moira TrustedWorker heartbeat + Fail V2.1 decision ledger

Status: bounded team candidate for supervisor and accountable-owner review.

## Five blocker dispositions

1. **Revision provenance:** remove the false claim. V2 exposes `claim_expected_revision`, explicitly the pre-command input, and no admission/current/successor revision. An authoritative post-command revision can only be added by a future owner receipt.
2. **Shared dispatch blast radius:** avoid it. V2 uses four operation-specific private functions and does not modify or reuse V1 `call` or `advance_time`.
3. **ResultWithheld:** close `ResultWithheldStageV2_1` to exactly four values—`Heartbeat.AdvanceTime`, `Heartbeat.Effect`, `Fail.AdvanceTime`, and `Fail.Effect`. Every row maps to dedicated `ResultWithheld { stage }`, fences, and prohibits replay; no default or unmapped path exists. It is not Unauthorized, Limit, domain refusal, or transport failure.
4. **Vocabulary alignment:** compose existing `ChronosWorkerSignalsV1` for owner dispatch facts with a bounded Moira-only adapter aggregate for preflight/private-state/receipt facts. Do not duplicate owner counters.
5. **Client extraction migration:** introduce `TrustedWorkerV2` alongside V1. V2 has no `into_client`, exposes only consuming Idle-only `try_into_client`, and cannot convert an Active/Fenced worker into V1.

## Alternatives rejected

- `expected_revision + 1`: false under an engine-global revision.
- Adding a current-revision field without an owner receipt: invented provenance.
- Patching shared V1 dispatch: unnecessary blast radius for two new operations.
- Mapping ResultWithheld to OwnerRefused: loses the fact that execution/commit may have occurred.
- Replacing WorkerSignalsV1 with adapter metrics: duplicates and can contradict the owner.
- Removing V1 `into_client` in place: breaking migration without qualification.

## Preserved V2 core

Exact AdvanceTime then effect sagas; exact owner-returned expiry custody; fixed failure mapping; Active preflight versus post-dispatch fencing; Idle-only V2 extraction; token privacy; no replay; telemetry nonauthority.

## Dissent and uncertainty

- A separate `TrustedWorkerV2` increases temporary API surface. This is accepted as safer than silently changing V1; retirement remains a later owner decision.
- Cross-source telemetry cannot be exactly attributed without a new atomic owner receipt. V2.1 records this as unavailable rather than inventing correlation; telemetry remains lossy, noncausal, and nonauthoritative, and no semantic verdict depends on it.
- Operation-specific dispatch duplicates a small amount of matching logic. This is accepted to contain semantic blast radius; a future proven abstraction may consolidate it.

## Chronos candidates

- Owner-authorized V2 implementation and migration qualification.
- Semantic runner for all 37 cases and 13 mutants after owner admission.
- Public API compile-fail qualification for authority extraction.
- Oculus ingest/delivery remains separate from this owner contract.
- Orchestration capacity must support MD → director → supervisor → team without serial checkpointing.
