# Claimed-task local-agent composer V1 TEST instrumentation oracle

Disposition: independent TEST evidence, not a production contract, authority source, CODE input, admission, or Oculus claim. This oracle conforms to frozen `ComposerWalkingSkeletonPublicInstrumentationV1` SHA-256 `8f7cc0030e758d228c3ad676f434bd1aa6ba129a8f68a021b8d41c9f5aa237e9` and its public interface SHA-256 `67806e153d69d4c471fac0bd3c9f4f1ae0f2ed1244f916088eac89eff12e1d1c`.

## Public envelope and correlation

Every observable record is exactly `InstrumentationEnvelopeV1`: schema version `1`, closed record kind, authenticated-owner-issued opaque high-entropy tenant correlation, tenant-bound run correlation unique within that tenant, optional applicable caller operation ID, qualified-observer time, one closed payload, and a record digest. Correlations are not credentials, dimensions, task hashes, or authority.

The digest is SHA-256 over ASCII `PANTHEON_COMPOSER_INSTRUMENTATION_V1\0` followed by fields 1 through 7 under `ComposerCanonicalFramingV1`; field 8 is omitted from its own preimage. Record fields use ascending `u16-be` tags and `u64-be` payload lengths. Optional absence is byte `0`; presence is byte `1` plus the framed value. Integers use their declared unsigned big-endian width. Sequences use `u32-be` count and `u64-be` framed elements. Any alternate domain, framing, order, absence, width, normalization, truncation, extension, or self-inclusion refuses only the telemetry record and changes no owner effect or TEST verdict.

## Closed signals

Allowed stages are ClaimAndBind, Heartbeat, AegisDaimon, HestiaObserve, DaimonExecute, DaimonInspect, AegisAgora, AgoraPublish, AgoraObserve, and MoiraSettle. Outcomes are Accepted, Refused, NotSent, OutcomeUnknown, Unavailable, ObservedAbsent, and Fenced.

Payloads are only:

- `EventV1`: stage, outcome, optional owner revision/duration/input bytes/output bytes/input tokens/output tokens, privacy class.
- `MetricPointV1`: closed metric, kind, unit, unsigned value, interval bounds, optional stage.
- `TraceSpanV1`: owner-issued span and optional parent IDs, stage, start/end, outcome.

RED metrics are requests, errors, and duration. USE metrics are owner inflight, capacity refusals, and unavailable. Golden signals are latency, traffic, errors, and saturation basis points. Cost signals are input/output tokens, context/output bytes, elapsed time, and frontier/local invocation counts. Histograms use only the exact frozen public bounds.

Dimensions are limited to schema version, record kind, stage, outcome, signal class, metric, kind, unit, and privacy class. Correlations and task, execution, effect, principal, provider, model, room, message, error, and output identities are prohibited dimensions.

## Privacy, delivery, and nonauthority

No prompt/output/task/context/tool/body/recipient/credential/grant/lease/handle/endpoint/user/actor/raw tenant/free-form error/path/host/URL or sensitive/low-entropy hash enters telemetry. Access is tenant-owner-authorized private operators only. Export is disabled without separate exact authorization. Effective durable retention is the lesser of current owner policy and 86,400 seconds; missing or stale policy means bounded in-process counters only, discarded at run end.

Events are at-most-once diagnostics; metrics may be lost, duplicated, or reordered; traces may be partial. Exact record-digest duplication is duplicate observation, never duplicate owner effect. Hermes is optional after qualification of a private sink. Oculus is unavailable. Telemetry never authorizes execution, retry, settlement, release, human acceptance, priority, causality, value, exception, or success.

## Private TEST counter oracle

The following 20-position vector belongs only to the private finite mutant oracle. It is never emitted as public telemetry and is not a CODE input:

`claim, claim_observe, heartbeat, daimon_aegis, model_execute, model_inspect, agora_aegis, publication, publication_observe, complete, fail, fence, retry, fallback, tool, subprocess, unauthorized_effect, authority_widening, disclosure_violation, orphan_claim`.

Every case receipt carries all 20 unsigned counts. Missing, reordered, negative, overflowed, or partial vectors are inconclusive. Owner-effect counters are derived only from typed owner receipts/observations; telemetry loss or forgery cannot change them.

## Current eligibility

The qualified production sink and Oculus are unavailable. More importantly, retained-worker heartbeat and typed failed-settlement owner extensions are absent. Therefore the current runtime case is `runtime_ineligible`, terminal `inconclusive`, with the complete zero vector and no owner effects. This is not a runtime, durability, end-to-end, visibility, readiness, or release claim.
