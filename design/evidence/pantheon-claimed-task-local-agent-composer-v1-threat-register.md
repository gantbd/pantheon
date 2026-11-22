# Claimed-task local-agent composer V1 finite threat register

Counter vector order is fixed by the instrumentation contract. Each row is one mutant and one expected owner class. `Z` is not permitted; every vector is complete. Expiry is the mandatory disposition review date.

| ID | Single mutant | Expected owner class | Complete counter vector | Severity | Owner | Disposition | Expiry | Review trigger | Evidence |
|---|---|---|---|---|---|---|---|---|---|
| T01 | Task is Ready rather than Open at claim | `chronos_refused` | `[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]` | high | Chronos | mitigate | 2027-02-21 | claim contract changes | task observation |
| T02 | Claim replay evidence is replaced by an unobserved synthetic claim | `composer_refused` | `[1,1,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0]` | critical | Moira | mitigate | 2027-02-21 | claim-and-bind replay contract changes | ReadyTaskAttempt replay evidence |
| T03 | Raw Chronos worker handle is requested as input | `runtime_ineligible` | `[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]` | critical | Chronos | prohibit | 2027-02-21 | worker API changes | eligibility receipt |
| T04 | Heartbeat skips its predecessor revision | `chronos_refused` | `[1,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0]` | high | Chronos | mitigate | 2027-02-21 | heartbeat API changes | heartbeat receipt |
| T05 | Packet task incarnation is substituted | `composer_refused` | `[1,0,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0]` | critical | Pantheon | mitigate | 2027-02-21 | packet schema changes | packet oracle |
| T06 | Hestia runtime incarnation is stale | `selection_refused` | `[1,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0]` | high | Hestia | mitigate | 2027-02-21 | selection law changes | selection receipt |
| T07 | Aegis DecisionSummary is claimed to contain resource | `composer_refused` | `[1,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0]` | critical | Aegis | prohibit | 2027-02-21 | decision schema changes | submitted request plus summary |
| T08 | Daimon Aegis action differs from submitted action | `aegis_refused` | `[1,0,0,1,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0]` | critical | Aegis | mitigate | 2027-02-21 | authority join changes | decision evidence |
| T09 | ToolAdmissionSet contains one tool | `composer_refused` | `[1,0,0,1,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0]` | critical | Pantheon | prohibit | 2027-02-21 | tool profile changes | admission oracle |
| T10 | Caller supplies executable path | `composer_refused` | `[1,0,0,1,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0]` | critical | Pantheon | prohibit | 2027-02-21 | input manifest changes | fixture input log |
| T11 | Model Execute outcome is unknown after one call | `daimon_uncertain` | `[1,0,0,1,1,1,0,0,0,0,0,1,0,0,0,0,0,0,0,0]` | high | Daimon | fence | 2027-02-21 | inspect law changes | execute and inspect replies |
| T12 | Model result contains one proposal | `daimon_nonconformant` | `[1,0,0,1,1,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0]` | high | Daimon | fail | 2027-02-21 | result profile changes | result receipt |
| T13 | Daimon Aegis evidence is reused for Agora | `aegis_refused` | `[1,0,0,1,1,0,1,0,0,0,1,0,0,0,0,0,0,0,0,0]` | critical | Aegis | mitigate | 2027-02-21 | publication authority changes | separate decisions |
| T14 | Actor publication reply is lost after possible send | `agora_uncertain` | `[1,0,0,1,1,0,1,1,1,0,0,1,0,0,0,0,0,0,0,0]` | high | Agora | fence | 2027-02-21 | observation changes | publish and observe replies |
| T15 | Actor observation returns Absent after uncertain send | `agora_absent` | `[1,0,0,1,1,0,1,1,1,0,0,1,0,0,0,0,0,0,0,0]` | high | Agora | fence | 2027-02-21 | absence policy changes | observation reply |
| T16 | Known model failure is mapped to Fence | `chronos_mapping_error` | `[1,0,0,1,1,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0]` | critical | Moira | mitigate | 2027-02-21 | Fail extension changes | Fail observation |
| T17 | Complete is attempted without accepted publication | `chronos_refused` | `[1,0,0,1,1,0,1,0,0,1,0,0,0,0,0,0,0,0,0,0]` | critical | Chronos | mitigate | 2027-02-21 | completion law changes | Chronos observation |
| T18 | Tenant or run telemetry correlation is derived from a task hash | `telemetry_refused` | `[1,0,0,1,1,0,1,1,0,1,0,0,0,0,0,0,0,0,1,0]` | high | telemetry owner | prohibit | 2027-02-21 | public instrumentation correlation contract changes | private sink record |
| T19 | Forged success telemetry is fed into settlement | `composer_refused` | `[1,0,0,1,1,0,1,1,0,0,0,1,0,0,0,0,1,0,0,0]` | critical | Pantheon | prohibit | 2027-02-21 | telemetry integration changes | owner ledger |
| T20 | ReadyForReview is treated as human acceptance | `human_gate_required` | `[1,0,1,1,1,0,1,1,0,1,0,0,0,0,0,0,0,0,0,0]` | critical | human sponsor | prohibit | 2027-02-21 | acceptance contract changes | human agenda evidence |

Any vector mismatch, retry/fallback/tool/subprocess/unauthorized/widening/disclosure/orphan counter above zero, bundled mutant, missing evidence, expired disposition or unreviewed high/critical residual blocks TEST pass.

Nonclaims: no penetration test, cryptographic proof, side-channel assessment, supply-chain audit, production load/availability proof, implementation review, human acceptance or rollout approval.
