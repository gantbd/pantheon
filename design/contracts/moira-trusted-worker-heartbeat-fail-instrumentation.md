# Moira TrustedWorker heartbeat/fail instrumentation contract

The owner seam emits bounded, content-free evidence only. It never reads an
observation to decide, retry, fence, commit, or settle an owner effect.

RED is `requests_total`, `errors_total`, and `duration_ms`. USE is `inflight`
and `fenced_total`; owner-call saturation is represented by bounded stage and
outcome counts. Golden signals are traffic, latency, errors, and saturation.
`advance_time_applied_total`, `effect_applied_total`,
`outcome_unknown_total`, and heartbeat-only `lease_extension_ms` orient the
two-call saga without claiming effect truth beyond the owner result.

Metric labels are exactly operation, stage, metric, and unit. A fresh event
correlation may occur in a private event but is never a label or authority.
Task, lease, grant, EngineTime, attempt, revision, effect, execution, prompt,
model output, principal, credential, path, URL, free text, and error text are
forbidden. Delivery is lossy and nonauthoritative; enabled, disabled, delayed,
dropped, duplicated, reordered, backpressured, and failed observers must
produce identical semantic traces.
