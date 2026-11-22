# Moira minimum breadth-safe settlement — threat contract

Disposition: **design candidate; not admitted, executed, projected, implemented, or runtime-qualified**.

Lineage: this correction descends from threat contract SHA-256
`648b0e95f7316392536778c31a980f9c4dd32a8ee40d740c4362ad64cf1f12c8`.

| ID | Threat / failure mode | Required control | Independent oracle | Residual / owner |
|---|---|---|---|---|
| T01 | Claim expiry reconstructed from request time | Retain exact owner-returned `Running Claim.expires_at` privately | Owner expiry substitution and reconstruction mutants refuse | Chronos clock integrity — Chronos owner |
| T02 | Lease escapes as a bearer through client/worker access | No raw client, lease, grant, worker, task ID, or authority accessor; one retained wrapper | Compile-time/public-surface challenge; raw-client mutant refuses | Compromised process memory — platform security |
| T03 | Deadline uses mixed clocks | All three time values share one qualified owner clock domain | Mixed-domain vector refuses before dispatch | Clock implementation assurance — Chronos/platform |
| T04 | Safety margin or lease is zero, implicit, subtracted, or ignored | Explicit finite positive margin and lease duration; checked addition before Claim | Zero/subtraction mutants refuse with claims zero | Margin sizing policy — human sponsor/operations |
| T05 | Arithmetic overflow wraps to an apparently safe deadline | Checked requested-expiry and deadline-bound additions before Claim; overflow refuses with claims zero | Maximum-time boundary vector | Underlying time representation — language/runtime owner |
| T06 | Equality is treated as safe | Require strict pre-Claim `attempt_deadline + safety_margin < requested_expiry`; rebind to exact owner expiry after Claim | Exact equality vector refuses before Claim | Scheduler jitter inside margin — operations |
| T07 | Expired or reversed ordering dispatches | Validate current owner time, attempt deadline, bound, and expiry order | Reversed and now-after-deadline vectors refuse | Race between final check and dispatch — owner implementation reviewer |
| T07A | Safe dispatch point is missed after a valid Claim | Prove provider calls zero; settle exactly `Fail(ResourceUnavailable, Retry)` with no local retry | Missed-window vector and mapping-swap mutant | Chronos resulting status — Chronos owner |
| T08 | Hidden heartbeat/renewal creates long-running authority | Renewal counter fixed at zero; no heartbeat state or edge | Renewal and long-running mutants refuse | Full renewable worker remains Blocked `abc1c335…` — Rune/Smith owner |
| T09 | More than one task or claim is processed | Capacity one and exactly one retained claim | Second-task/second-claim mutants refuse | Future scaling design is out of scope — architecture owner |
| T10 | Tools or ambient shell/filesystem/network authority leak into model | Empty capabilities and `max_tool_calls=0`; no ambient authority | Each capability/tool mutant refuses before dispatch | Compromised provider runtime — Hestia/platform |
| T11 | Stale/substituted Aegis decision authorizes dispatch | Bind exact admitted V2 lineage, task, claim, operation, deadline, provider and empty tools | Field-by-field substitution/expiry matrix | Aegis owner compromise — security owner |
| T11A | Aegis design identity is treated as inherited authority | Require a fresh owner decision; definitive zero-effect denial maps `Policy/Terminal`; unknown authority fences | Inherited-authority, denial-map and unknown-authority mutants | Aegis availability — security owner |
| T12 | Daimon collapses NotSent, definite refusal, or OutcomeUnknown | Bind exact refusal-fidelity V2 lineage and discriminants | Refusal-collapse mutants refuse | Transport cannot always prove send stage — Daimon owner |
| T12A | Daimon pre-provider refusal receives the wrong settlement | Total mapping: policy→`Policy/Terminal`; unavailable/not-ready and NotSent→`ResourceUnavailable/Retry`; invalid-work→`InvalidWork/Terminal` | Pairwise mapping-swap matrix | New refusal classes remain unclassified — Daimon/Moira owners |
| T12B | Unclassified proven zero-effect refusal is fabricated as Fail or Fence | Remain Active under Andon and owner reconciliation; no new effect | Unclassified-to-Fail and unclassified-to-Fence mutants | Bounded hold may reach owner expiry — operator/Chronos owner |
| T13 | Retry/fallback causes duplicate provider effect | Provider call at most one; retry and fallback counters exactly zero | Duplicate dispatch, alternate provider and fallback mutants refuse | Manual out-of-band action — operator governance |
| T14 | Completed result is promoted to Done | Complete can only propose ReadyForReview; separate human disposition owns Done | Completed-to-Done mutant refuses | Human review process quality — sponsor |
| T15 | Failure class/disposition is caller-selected or swapped | Closed total mapping: Failed→Execution/Retry; Cancelled→Policy/Terminal; TimedOut→ResourceUnavailable/Retry | All pairwise mapping swaps and free-text reason refuse | Chronos may independently choose resulting task status — Chronos owner |
| T16 | Retry disposition is interpreted as local retry authority | This seam terminates after Fail; any later claim is a new owner action | Retry-after-Fail mutant refuses | Future scheduling policy — Chronos owner |
| T17 | Unknown effect is mislabeled known failure or success | Unknown/refusal uncertainty takes FenceUncertain only | Unknown-to-Complete and unknown-to-Fail mutants refuse | Fence reconciliation remains outside scope — Chronos owner |
| T18 | Fence is replayed or treated as resolution | Retain original operation; at most one fence; no ResolveUncertain without separate qualified knowledge | Repeated fence/resolution-inference mutants refuse | Lost fence reply remains uncertain — Chronos owner |
| T19 | Settlement reply loss causes resubmission or inferred ReadyForReview | OutcomeUnknown for original Complete/Fail/Fence; no resend, second fence, status claim or ReadyForReview; owner reconciliation only | Lost Complete/Fail/Fence reply, resend and false-ReadyForReview mutants | Exact lookup/reconciliation implementation absent — owner implementation reviewer |
| T20 | Metrics become authority or leak identity/content | Closed low-cardinality schema; observer invariance; no task/claim/content labels | Enabled/disabled/backpressure/failure comparison and leakage mutants | Side-channel timing/cardinality — privacy/security |
| T21 | Full V2.1 projection blocker is hidden by the narrow design | Bind `abc1c335…` as an explicit Blocked state and nonclaim | Blocker-erasure mutant refuses | Material-aware projection route unresolved — Rune/Smith owner |
| T22 | Design artifacts are reported as executable proof | No Scry/Smith projection, semantic runner, CODE, Rust, integration, or runtime claim | Provenance/nonclaim review | Human review error — accountable reviewers |

## STRIDE/LINDDUN summary

- Spoofing and tampering: exact owner identities, Aegis binding, retained claim,
  and field-by-field substitution oracles.
- Repudiation: typed owner receipts and explicit uncertainty; telemetry is never
  the receipt.
- Information disclosure/linkability: no identity, authority, content, exact
  time, or correlation labels in metrics.
- Denial of service: capacity one and saturation telemetry; no retry storms.
- Elevation of privilege: empty tools, no raw client, no renewal, no fallback.
- Detectability/unawareness: bounded events orient operators without claiming
  durable delivery or semantic authority.

No threat is marked closed by authorship alone. Independent review must assign
each oracle a disposition, and the named residual owners must accept or repair
their residuals before any later admission.
