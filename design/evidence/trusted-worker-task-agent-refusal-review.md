# Trusted-worker/task-agent composition refusal review

Status: SME routing is capability-blocked on the live Dendrite registry; the
composition review is not complete and no worker admission, task settlement,
human acceptance, or rollout is inferred.

## Live Pantheon/Tellus evidence

The review request is
`design/requests/trusted-worker-task-agent-composition.sme-plan.json`, SHA-256
`e12c2698925705ecbb79c8ce261605d533608993d7b22b91bc10bb67b76abe9d`.
Pantheon's real `tellus-sme-plan` command was run against the extant
auth-disabled Dendrite endpoint at `127.0.0.1:64832`. The first sandboxed call
returned typed `NotSent(Operation not permitted)`. The permitted loopback call
reached the service and returned typed `Refused(503)` with
`complete=false`; no SME response was invented or folded.

The refusal has three distinct layers:

1. The initial request named `state-machine-design`, which is not a rule in the
   canonical trigger fold. It was an invented tag and has been removed.
2. Replacing it with the canonical `formal-methods` rule preserved the intended
   expertise but exposed an exact lattice gap. `fold_check` selected
   `formal-methods`; `lattice_check` then refused because its concern pair
   `(formal-verification proof-obligations)` is absent from Pantheon's lattice.
   The role source is `../rune/sme/formal-methods.grounding.rune`, SHA-256
   `cf04063645323ad0c4a1c6509d108188b2792a1086d8661e2e37a7c9f74fa2c7`,
   lines 1-27. The current lattice is
   `design/runes/pantheon-concerns.lattice.rune`, SHA-256
   `ae4d8c034772ac22ebcf28633723f23a5a304f98d985076b6235a1375491dfa2`,
   lines 17-39. Its own lines 6-8 and 13-15 require unclassified concerns to
   fail closed rather than be guessed.
3. Removing the unsupported formal-methods tag still produces
   `sme_plan_unavailable` on the live endpoint. The surviving seven-role fold
   is mechanically valid and its registered pairwise lattice check succeeds.
   The known-good six-role sovereign-effect request also returns the same live
   503, even though it passes against a fresh canonical registry. The remaining
   refusal is therefore a live registry/content-set readiness defect rather
   than a defect unique to the new request. Dendrite intentionally collapses
   its internal `query_fold`, `query_surface`, `content_identity`, and
   `query_orthogonality` failures to `sme_plan_unavailable`; Pantheon then
   correctly exposes only the HTTP 503 refusal. The exact failing registry
   operation therefore remains unknown.

The canonical authenticated fixture remains healthy. Running
`make qualify-sovereign-effect-sme-plan` through Pantheon against a fresh
registry passed with `network, distributed-systems, identity, security,
test-harness-engineering, live-verification`, reported
`all_orthogonal=false`, and retained the advisory-only boundary. The request
and harness hashes are respectively
`06b713b14e6cedb2d9664ce9509d71bf4db45a59a2ea6caecc37d7c397c5b76e`
and `f38a355a59322c834ecbf0ab4753a736ef5d47b6b1522daf1c017d98c8e031fe`.
This proves the shipped Pantheon-to-authenticated-Dendrite path and the six-role
cohort, not the live registry or the requested trusted-worker composition.

## Minimum remediation without cohort weakening

1. Add Pantheon-owned classification for the already-existing
   `(formal-verification proof-obligations)` concern under a deliberately
   reviewed facet. Do not rename the role, alias it to rigor, or omit it from a
   consequential FSM review merely to make routing pass.
2. Reload the exact trigger fold, concern lattice, and every selected grounding
   surface into the live Dendrite registry as one versioned content set. Return
   a registry/content-set identity in owner evidence.
3. Preserve the public `sme_plan_unavailable` refusal, but add a bounded,
   operator-authorized diagnostic receipt naming the failing internal stage
   (`fold`, `surface:<role>`, `lattice identity`, or `orthogonality`) without
   disclosing grounding content or credentials.
4. Re-run the exact eight-role request after lattice and registry qualification.
   Do not substitute the working six-role fixture as proof that the requested
   ensemble is complete.

## Pies and Engram lessons adopted for this review

These archives are read-only prior art. Their artifacts do not become Pantheon
authority; only the following bounded structural lessons are adopted.

- Pies `arch/spec/audit/declared-vs-evidenced-tier.machine.rune`, SHA-256
  `deb3bc435795989165bfb03dcf2ceeaa566e9ee2e55bb0aabff23d72acd06e69`,
  lines 3-14, explicitly distinguishes a declared epistemic tier from the
  evidence that earns it and refuses automatic promotion. Applied here: a
  declared trusted worker, reviewer, or `bool` machine is not evidence of
  runtime enforcement.
- Pies `arch/spec/audit/lifecycle-gate-invariant.machine.rune`, SHA-256
  `3681f1d9cec35519742751039ce0bfa5d81f2990b1f6253f144d9ada35c29911`,
  lines 3-14, separates an FSM declaration from an independently observed
  runtime/on-disk invariant. Applied here: owner claim/lease/settlement and
  human-gate transitions require receipts from the real enforcer.
- Pies `arch/spec/loom/auxiliary_observability.machine.rune`, SHA-256
  `0a93c234beb2c668ae3ae21229501de877176cf1dc4b114b018c1eb1ab180b43`,
  lines 12-18, 67-80, and 315-326, distinguishes primary owner evidence from
  auxiliary projections and rejects observability backpressure as a primary
  semantic amplifier. Applied here: operator-visible Agora/Oculus/Hermes
  evidence is required for orientation, but its delivery cannot grant work,
  approval, or settlement authority.
- Pies `arch/spec/tool/gate.threat.md`, SHA-256
  `e865c2ac1af9f259d075105447e505b59bed2b8f0739e521e62cfed47e126ff3`,
  lines 13-14, 48-52, 65-72, and 103-106, records the precise danger of an
  authoritative-looking FSM being weaker than the real gate and of a
  structurally present human veto lacking authenticated ownership. Applied
  here: bootstrap convenience may not bypass the same authenticated human gate
  used after bootstrap, and the canonical machine must not understate the
  runtime enforcement path.
- Engram `apps/engram/test/engram/agent/declared_refusal_test.exs`, SHA-256
  `55048f7e12e8b929871cc87df1978c3c40b0dc010304d3e990e7da10b0363e42`,
  lines 3-24, 31-39, 63-83, and 139-186, proves that coherent dissent can be
  laundered by lexical convergence and that a declared refusal must outrank an
  identical diff. Applied here: any component director or IC Andon/refusal is a
  typed structural outcome, never a prose sentiment averaged away by the
  ensemble.
- Engram `apps/engram/lib/engram/observation.ex`, SHA-256
  `b9c85a0d5b559266d85ec7d2449b4bb3a08a0b52b58ba8003dacf85f6b5001a3`,
  lines 3-12, 23-40, 46-58, and 96-116, keeps derived observations ephemeral by
  default, uses closed vocabularies and kernel-stamped provenance, and requires
  explicit promotion into durable work. Applied here: metrics and discovered
  friction remain observations until Chronos admits a provenance-bound task;
  they cannot silently mutate the roadmap.
- Engram `axioms/observable.md`, SHA-256
  `8b644522febff3581c4b7c7f04234da86671c2689af30dca0acb829cbb400f62`,
  lines 3-8, distinguishes a measurement from its interpretation. Applied here:
  RED/USE/golden/cost values are facts only at their exact measurement grain;
  they do not prove safety, model fitness, or business value without a separate
  decision.

Not adopted: Pies-specific module names, atom sets, consensus mathematics,
heuristic tier inference, observability fallback choices, or historical gate
implementations. The trusted-worker composition must define its own owner
algebras and tests in current Pantheon Runes.

## Adversarial review obligations for the pending composition

The CODE and TEST machines are not yet available. When published, the review
must refuse admission unless all of these are explicit and testable:

- Chronos is the sole owner of claim leases, task status, attempts, dependency
  truth, settlement, and replay; a task-agent or bootstrap host cannot forge or
  infer them.
- A trusted worker is a retained, attenuated capability bound to exact owner,
  task incarnation, attempt, principal, lease/epoch, tool set, workspace
  revisions, budgets, and expiry. It is not a process-global boolean or bearer
  label.
- The task-agent consumes owner receipts and may propose or execute only the
  exact admitted transition. It cannot self-accept, self-review, widen tools,
  or turn a model response into Chronos completion.
- Typed refusal fidelity distinguishes authority unavailable, lease stale,
  wrong owner, task not runnable, dependency blocked, scope mismatch,
  human-gate required, outcome unknown, and instrumentation debt. None may be
  collapsed into denied, failed, or done.
- Human approval is authenticated, challenge-bound, replay-safe, visible in
  the operator agenda, and required for final rollout and every materially
  widened risk/scope decision. Bootstrap has no hidden exemption.
- Agora shows the shared goal, exact participants/stakeholders, proposal,
  declared dissent/Andon, evidence links, human questions, decisions, and
  outcome receipts. The room is a projection and collaboration context, not
  the authority owner.
- Primary owner receipts exist independently of Hermes delivery and Oculus
  query. RED covers claim/execution/settlement rates, typed errors, and
  duration; USE covers worker/lease/queue/tool capacity and saturation; golden
  signals cover availability, latency, errors, and saturation; cost/model-fit
  covers tokens, duration, spend or explicit unavailable, rework, refusal, and
  escalation yield. Measurements are bounded and content-free.
- Tests kill bypass mutants for unretained worker capability, stale lease,
  wrong task/attempt, replay after settlement, duplicate execution,
  self-approval, unauthenticated human action, hidden dissent, missing Agora
  evidence, telemetry-as-authority, and bootstrap special-casing.

## Adversarial review of the landed CODE and TEST machines

Reviewed candidates:

- `design/runes/pantheon-claimed-task-local-agent-settlement.machine.rune`,
  SHA-256
  `e3db3e7d93acdec215ae6ae3d998e83c6fcb69a37c43219cc4c533107bf17e54`;
  Scry IR SHA-256
  `c36aae045651b0e3a1f48bc6a5cee5f89a6b604fc9aa237b63363416afdb63d2`.
- `design/runes/pantheon-claimed-task-local-agent-settlement-tests.machine.rune`,
  SHA-256
  `ec8d5f8c297ba2a2f4aa2fcac507add269ecf9731aa439352063cee104e02507`;
  Scry IR SHA-256
  `9abc19e39509d7e105211b384ece42db40f25e4cbe368ecd6c43ca27c019f7f1`.
- `design/evidence/pantheon-bootstrap-authority-lease-contract.md`, SHA-256
  `fea72bf206788f92eacfc8048cc19dca8b5e4217600fe23041a6c47503d8cfd5`.

Both machine sources pass `smith fmt --check`, Scry, and Smith Rust
compatibility with `unsupported=[]`. That is structural design evidence, not
runtime qualification.

### Strengths retained

- The task-status law is honest: only current Open, dependency-ready work may
  be claimed; Backlog, Blocked, InProgress, ReadyForReview, and Done remain
  distinct. Technical settlement stops at ReadyForReview and explicitly does
  not infer acceptance, Done, go/no-go, or rollout.
- Every effectful owner boundary has a definitive refusal and
  outcome-unknown posture, and uncertainty does not redispatch. The test
  machine uses direct owner state/effect counters rather than controller output
  or telemetry as its oracle.
- The execution route excludes shell, direct filesystem, arbitrary network,
  frontier fallback, and reusable authority. Model fit, context, tool, token,
  time, output, and cost bounds are explicit.
- Agora publication is actor-bound and joined back to Chronos, Aegis, Daimon,
  and Moira owner receipts rather than accepted by display name or prose.
- Instrumentation is content-free and non-controlling. The signals cover claim,
  authority, dispatch, result, publication, composition, review queue,
  uncertainty, Andon, and typed refusal. Tests require RED/USE/golden/cost,
  bounded cardinality, privacy, and telemetry noninterference.

### Blocking findings

1. **Bootstrap authority is assumed rather than modelled.** The evidence
   contract requires `bootstrap-bound -> trusted-worker-retained` before the
   Chronos owner loop and rejects attachment to an already-running owner
   (contract lines 118-127 and 173-176). The code machine instead starts at
   `task-observed` and first mentions an already-retained worker in the claim
   edge. Neither machine proves owner readiness, writable atomic store,
   owner-lock identity, single in-process handle retention, handle
   non-exportability, or the no-late-attach mutant. This is the exact boundary
   that blocked the current live board mutation, so it cannot remain prose.
2. **The parent omits its qualified child contracts.** Its dependency list does
   not name the governing Managing Director machine, the Aegis lease/close
   owner machine, or the Daimon refusal-fidelity machine. `command-admitted`
   binds incarnation/session/epoch/resource/action/scope/expiry but omits the
   required contract digest, idle deadline, remaining request budget, close
   disposition, session-owned grant identity, and explicit current-V1
   ineligibility. The generic `refused` state does not mechanically preserve
   the qualified refusal taxonomy. The prose evidence requires both child
   contracts before runtime (contract lines 128-137 and 194-195).
3. **Lease maintenance is absent.** The evidence contract requires exact
   heartbeat ownership, deadline checks, and immediate stop on authority,
   effect, owner, or outcome uncertainty (lines 159-162). A local model and
   Agora publication can outlive the initial claim lease, but the machine has
   no heartbeat/lease-expiry state or test family. Revalidation only at final
   settlement cannot protect the work between dispatch and result.
4. **Andon is reachable only at four selected pre-effect states and is compressed
   into a terminal hold.** There is no Andon path from `task-observed`, while a
   model attempt is active, after Agora publication/before composition, or
   during reconciliation. `andon-held` has no durable signal identity,
   acknowledgement deadline, implicated-chain bypass, scoped containment
   receipt, independent triage, reporter protection, or resume disposition.
   The governing parent requires an independent child saga from every material
   state; the candidate neither composes that saga nor proves equivalent
   behavior. The tests therefore overstate “every active pre-effect state.”
5. **Human gating is separated correctly but not operationally surfaced.** The
   candidate stops at ReadyForReview, which is correct. However, the test's
   example claims the success appears on a human approval agenda while the code
   emits only an auxiliary `ready-for-review-settled` signal to unspecified
   “human review surfaces.” No Moira agenda owner receipt, named challenge,
   authenticated gate owner, or replay-safe disposition is composed. The design
   must either bind the sovereign Moira agenda projection or retain agenda
   visibility as a nonclaim.
6. **The task-agent identity is implicit.** `trusted worker`, `admitted actor`,
   `Moira participation`, and `local model` are each named, but no explicit
   owner receipt binds one task-agent incarnation and its supervisor to the
   claim, actor session, delegation envelope, and result. This leaves room for
   a role/name alias to bridge distinct authorities—the same invented identity
   class the bootstrap contract rejects.
7. **Agora is a result sink, not yet the operator-visible shared work context.**
   The machine proves one final result message, but not the room's goal,
   stakeholder ensemble, claimed attempt, active actor, declared dissent,
   Andon, human question, or final review link. Those facts need not become
   authority, but the operator must be able to orient and participate without
   reconstructing the saga from opaque telemetry. A bounded owner-linked
   coordination projection is needed, with failures typed as visibility debt.
8. **The bootstrap evidence record is stale after publication.** Its nonclaims
   still say no parent composition Rune has been authored or Scry-proven. The
   evidence must be revised to identify the landed candidate and retain the
   remaining qualification gaps rather than contradict current repository
   state.

### Review disposition

`HOLD_FOR_CORRECTION`, not rejection. The core settlement path is directionally
strong and preserves the most important status, uncertainty, single-dispatch,
Agora attribution, human-separation, and instrumentation laws. The missing
bootstrap/lease/child-composition/Andon/task-agent proofs are authority-boundary
gaps, not formatting concerns. Smith projection or runtime mutation should not
begin until the CODE and TEST Runes incorporate them and pass another
independent review.

## Proposed Chronos friction/discovery items

- `tellus-formal-methods-concern-classification`: classify the existing formal
  methods concern in Pantheon's lattice and qualify the intended eight-role
  ensemble without aliasing or omission.
- `dendrite-versioned-registry-content-set`: atomically load and identify the
  fold, lattice, and selected grounding surfaces used by a plan.
- `tellus-sme-plan-stage-diagnostic-receipt`: expose a bounded operator-only
  internal-stage refusal receipt while keeping public content closed.
- `dendrite-live-registry-readiness-reconciliation`: compare the live registry
  content identity with the canonical authenticated fixture before director
  work is admitted.

These are candidates only. No Chronos task was created or status changed
because this director has no owner-retained trusted-worker mutation route.

## Nonclaims

- The requested ensemble has not been retrieved, reviewed, or accepted.
- The six-role fixture is not the same cohort and does not close formal-methods
  or live-registry gaps.
- No trusted-worker/task-agent CODE or TEST machine has yet been reviewed here.
- No owner runtime, human gate, Agora projection, instrumentation publication,
  task settlement, implementation, production acceptance, or rollout has been
  qualified.
