# Bootstrap authority, lease, and settlement contract

This is design evidence for the bounded composition
`retained Chronos trusted worker -> Aegis -> Daimon -> Agora -> Chronos`. It is
not an implementation, owner-state mutation, or readiness claim. The paired
Aegis owner/test Runes are the detailed child contract; the clauses below are
the minimum parent-machine spine.

## Adopted source contracts

### Chronos owns work and lease authority

- `../chronos/applications/chronos-daemon/src/lib.rs`, SHA-256
  `c28d0c7f12fb5e2ea4ff9731a7cb71d5ba4bdc6a6ebff43f3b4b62f68e1d9244`,
  lines 276-291: the trusted worker route is installed once, before the owner
  loop, only for ready writable atomic state, and is never projected on a Unix
  socket. Adopt this exact retained-handle boundary. Reject reconstructing,
  attaching, serializing, or transferring worker authority after owner startup.
- `../chronos/host/chronos-host/src/worker.rs`, SHA-256
  `8191a161b952be022cb477b5cba41725e4841a6335fb100ea4b7a1d7c32d31f6`,
  lines 1-25, 28-88, and 245-263: worker requests carry native authority;
  executors receive authority-free attempt references; `ClaimTask`, `Heartbeat`,
  `Complete`, `FenceUncertain`, `Fail`, and `ResolveUncertain` carry exact task,
  lease, time, revision, or evidence as appropriate. Result withholding is not
  permission to retry.
- `../chronos/engine/chronos-engine/src/model.rs`, SHA-256
  `589512fe4ae16413ebda35be1b8794663b82efb1b680f8611ab430c1ec019163`,
  lines 50-55, 85-103, and 115-141: the task/incarnation/attempt tuple is stable,
  authority-free correlation and cannot mutate or complete work. The lease token
  remains the mutation authority. Parent composition must never substitute one
  for the other.
- `../chronos/applications/chronos-daemon/src/driver.rs`, SHA-256
  `4aaa04633bdb7e07c42ccf818938af65d8670e5f1131ebf08b8abfa256c97a86`,
  lines 205-236: an owner persistence error fences the worker result as unknown;
  a dropped reply cannot be treated as refusal or safe retry.

### Aegis owns action authority, but the present contract is insufficient

- `../aegis/crates/aegis-protocol/src/lib.rs`, SHA-256
  `c7b7a126907ab925003bea07c4b25469faf7ff35517bc2c535146e8c23bf9b55`,
  lines 1-5, 13-42, 56-93, 172-196, and 217-238: grant handles are
  session-local and nonauthoritative; scopes bind engine, 16-byte resource, and
  action; refusals are closed and typed. Adopt session locality, attenuation,
  exact resource/action checks, and typed refusal.
- The same source is a current hard blocker: `DecisionSummaryV1` omits the
  resource; `AuthorityStatusV1` omits authority incarnation, session identity,
  idle deadline, request budget, and close disposition. Numeric session, grant,
  and decision handles can be reused across owner restart. The parent machine
  must require the qualified future lease/close child receipt and refuse the
  current weaker contract; it must not infer lease truth from socket health.
- `../aegis/crates/aegis-local-client/src/lib.rs`, SHA-256
  `c2c5146c377efca72cdfbfad1c4ba25b08bad2a8022383ec8adf17ab6d4791da`,
  lines 23-29 and 37-84: connection failure is `NotSent`; once a request write
  begins, failure is `OutcomeUnknown`; session mismatch and invalid wire replies
  are separate. Adopt that certainty boundary. Reject automatic retry after
  transmission.

### Daimon owns bounded execution, not work or conversation truth

- `../daimon/src/lib.rs`, SHA-256
  `d60c2681df7ac03be0df3d0efa8f1ca710e129dd0be0fad7dc67a6ee3cd34ed6`,
  lines 46-78 and 90-124: Daimon's task key/incarnation/attempt reference is
  authority-free and the execution request separately binds principal, profile,
  idempotency, context, tools, and budgets.
- `../daimon/adapters/daimon-chronos/src/lib.rs`, SHA-256
  `8c6dcefae13016f06de128a3a937e0f0ed0dc4fb237ac37c6ff3e8dddabb729e`,
  lines 1-18, 36-74, and 82-124: the explicit bounded one-to-one registry is the
  only mapping between Daimon's opaque 16-byte task key and Chronos's task name;
  validation requires exact incarnation, running phase, and attempt number.
  Adopt this registry law, but bind its digest before claim and construct the
  execution request from the actual claim receipt. Reject invented UUID/string
  conversions, truncating hashes, or name equality as namespace proof.
- `../daimon/crates/daimon-host/src/lib.rs`, SHA-256
  `94037809565ac6e16d82e83bbcaa669c5021fdbb69274718184d68345dbed5b2`,
  lines 12-63, 123-170, and 174-239: authority, attempt validation, provider
  outcome, and durable store certainty are separate. An indeterminate prepared
  snapshot forbids a later provider call. Adopt that fence.
- The current `AuthorityRefusalV1` (`Denied`, `Expired`, `Unavailable`) is too
  weak for this composition and current downstream mappings collapse it further.
  Require the qualified refusal-fidelity child machine before admitting runtime.
- `../daimon/src/lib.rs`, lines 305-359: an Agora message is only a bounded output
  proposal. Reject treating model completion or proposed message bytes as an
  Agora effect or Chronos completion.

### Agora owns durable conversation truth

- `../agora/ports/agora-actor-publication-port/src/lib.rs`, SHA-256
  `43d1d670b9c2671f355434bf3717998013802a176c79fe2d64a4e13020f8f565`,
  lines 1-6, 12-31, 39-116, 118-133, 135-193, and 195-269: a caller-stable opaque
  operation identity plus exact room revision, logical time, body, and addressed
  set is published as the host-authenticated actor; the accepted receipt carries
  exact revision, message identity, and sequence; exact observation can return
  accepted, absent, conflict, or unavailable. Actor and subject are attribution,
  never credentials.
- `../agora/client/agora-local-client/src/lib.rs`, SHA-256
  `5da7bc5fb1165dccfaa6c3b1297a4e862e614531a8736e79b3caedb3a65b14c3`,
  lines 47-61, 85-140, and 205-229: pre-publication transport failures are
  `NotSent`; after the scheduled request is written, failure is
  `OutcomeUnknown`; exact observation is a separate read. Adopt observe-before-
  retry. Reject redispatch on an unread reply.
- `../agora/service/agora-service/src/v2.rs`, SHA-256
  `b72422c8d0bcd8780efd72a07fd5fa834ee7d096d19c20c07aa2af0a68a38edf`,
  lines 680-759: publication identity is namespaced, optimistic revision and the
  complete addressed set are part of replay identity, and observation replays
  the exact command. Adopt exact matching replay; changed input is conflict.
- `../agora/service/agora-durable/src/lib.rs`, SHA-256
  `cfc38b286440399878ae16f9a6e42ce17856fde297eef67470d42926cf6d5573`,
  lines 573-590 and 1033-1130: only `Published` with durable committed or
  previously-committed evidence is success. Indeterminate store outcome fences
  the owner. Suppressed, not-durable, invalid-receipt, and outcome-unknown are
  not successful conversation effects.

## Minimum parent Rune clauses

The parent composition machine should contain these compelled states and edges;
the detailed Aegis owner/test Runes remain child contracts rather than copied
logic.

1. **`bootstrap-bound -> trusted-worker-retained`** only when the exact Chronos
   owner is ready, writable, atomic, owner-locked, and yields its sole in-process
   trusted-worker handle before the run loop. The handle and lease never cross a
   socket, log, event, prompt, or agent boundary.
2. **`trusted-worker-retained -> attempt-claimed`** only from one exact
   `ClaimTask` receipt. Retain Chronos task ID, incarnation, attempt number,
   lease token, owner revision, grant identity, lease deadline, and the digest of
   the prevalidated one-to-one namespace registry. The projected Daimon attempt
   reference is correlation only and must match that actual claim.
3. **`attempt-claimed -> authority-current`** only after the qualified Aegis
   lease child proves contract digest, authority incarnation, authenticated
   session, principal, epoch, deadline, remaining request budget, session-owned
   grant, exact Daimon and Agora resources/actions, decision resource binding,
   and no-widening scope. Current Aegis V1 is ineligible.
4. **`authority-current -> execution-admitted`** only after the qualified Daimon
   refusal-fidelity child, exact Chronos-attempt validation, immutable execution
   envelope, provider-call-zero pre-admission oracle, and durable prepared-state
   receipt all hold. Provider launch is once; an indeterminate prepare or
   provider result enters uncertainty, never a retry edge.
5. **`execution-settled -> publication-offered`** only for one bounded Agora
   message proposal attributable to the exact Daimon execution receipt. Bind an
   owner-selected nonzero `ActorPublicationIdV1`, exact room, expected revision,
   logical time, body, addressed set, actor session, subject provenance, and
   proposal digest. The model cannot select authority, actor, clock, lease, task
   status, or operation identity.
6. **`publication-offered -> publication-settled`** only for Agora
   `Published { value: Accepted, evidence: Committed | PreviouslyCommitted }` or
   the exact matching read-only observation after uncertainty. `Absent` permits
   a new offer only when the original transport proves `NotSent`; conflict,
   unavailable, invalid reply, and outcome unknown do not.
7. **`publication-settled -> chronos-settlement-offered`** uses the original
   retained worker and exact original lease. Known durable Agora acceptance may
   offer `Complete`. Known terminal pre-effect failure may offer `Fail` under an
   explicit disposition. Any uncertain Daimon or Agora effect offers
   `FenceUncertain`, not `Complete` or retry.
8. **`chronos-settlement-offered -> settled`** only after exact Chronos owner
   evidence shows the same task/incarnation/attempt reached the intended state.
   A lost or withheld worker reply is inspected, not resent. `ResolveUncertain`
   requires independently qualified effect knowledge; worker assertion is
   insufficient.
9. **Lease maintenance** may heartbeat only the exact running attempt while all
   prior owner facts remain current and before deadline. Heartbeat never proves
   Daimon/Agora progress and stops immediately on authority, effect, owner, or
   outcome uncertainty.
10. **Instrumentation** records content-free RED/USE/golden facts per owner and
    correlation IDs, including fence cause and reconciliation age. Hermes and
    Oculus projection failure becomes typed observation debt and cannot alter
    authority, effect, or settlement.

Every effectful edge needs sibling definitive-refusal, `not-sent`,
`outcome-unknown`, and Andon/human-gate paths where its owner contract permits
them. Unknown is an absorbing nonpermission until exact owner evidence resolves
it.

## Rejected shortcuts

- No attachment to an already-running Chronos owner that did not retain the
  trusted-worker route.
- No public/private naming alias that implies equivalent authority.
- No task-name, UUID, hash truncation, raw handle, prompt, room role, agent role,
  or model identity as authority.
- No portable Aegis grant, socket-liveness lease, silent grant reissue, or
  refusal collapse.
- No model output as an Agora effect; no Agora send as Chronos completion until
  durable owner evidence exists.
- No retry after `OutcomeUnknown`; no event/log absence as effect absence; no
  telemetry backpressure in the semantic path.
- No claim that the existing Aegis/Daimon runtime is projection-ready.

## Pantheon and Chronos friction candidates

- Add a composition root that retains the single Chronos trusted-worker handle
  before starting the hosted owner; the running host cannot acquire it later.
- Add an owner-visible, digest-bound task-namespace registry receipt and reject
  any unmapped or ambiguous Chronos/Daimon identity.
- Deliver the Aegis lease/close/resource-binding child contract and Daimon
  refusal-fidelity child contract before runtime composition.
- Add a bounded owner reconciliation read joining exact Chronos attempt, Daimon
  execution, and Agora publication receipts without granting mutation authority.
- Add explicit durable operation-identity custody for Agora proposals so a
  model cannot choose or reuse publication identities.
- Repair Tellus/Dendrite availability: Pantheon's actual read-only
  `tellus-sme-plan` call to the running auth-disabled local endpoint returned
  typed `Refused(503)`. No SME result was invented.

These are proposed backlog items only. Chronos revision and task status were not
mutated.

## Nonclaims

- No parent composition Rune has yet been authored or Scry-proven from these
  clauses.
- No Aegis, Daimon, Agora, Chronos, or Pantheon runtime was changed.
- No end-to-end bootstrap execution, provider invocation, message publication,
  task completion, rollout, or human go/no-go occurred.
- The previously authored Aegis owner/test Runes are design candidates with
  successful Scry and Smith compatibility, not independent runtime
  qualification.
