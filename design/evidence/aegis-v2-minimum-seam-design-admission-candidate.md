# Aegis V2 minimum-seam design-admission candidate

Disposition: **TEAM RECOMMENDS ADMIT DESIGN ONLY**. This is evidence for the
accountable Aegis owner; it is not owner admission, projection, implementation,
qualification, or runtime authority.

## Immutable basis

| Artifact | SHA-256 |
|---|---|
| Moira minimum-seam FSM | `35e25c4766b8aa559fb4659dd35d483f49e1eb54d08810d371ccd0c330b7ad37` |
| Independent TEST FSM | `c9aad927e8f1fafec5ac2958766a0e7e3a811ed42c1faf5754aea771fe361b11` |
| Instrumentation contract | `8dbfe434e2fb835129f452ffe472d5e003c96b3d3a9fd5c850c1d6bb8cbc80f8` |
| Test oracle | `73c0d5c6e23a199c4452bf962008d1ca48635998f9e4936bab0b1ca50f946611` |
| Threat contract | `22b09460509038d2fbc843e7c07a0ff37c8660c20afc02a1363bc1f328dfd658` |
| Moira owner packet | `bc4eed1ae6d342e51eb2728128f6a061698702f73a6242333da272fdda768d4c` |
| Aegis V2 owner mapping | `b54aecead1782b7e9a212d1e01b10e462cec7487b3c00fe4604a29725d1ea667` |
| Aegis V2 independent TEST | `7f9598094da712e87e326011dfe944c20429c1bcb5e80c99123567b15bf8fa83` |
| Composer design lineage | `5ec2def3f384df39f4a7cc80f8c0149271e09cceea19e8aab72a29c0731d4a63` |
| Composer TEST lineage | `8b8bdc17004423787805cd39a5f4d0833652b863bdf2495aab51cabfe54625e7` |
| Daimon refusal-fidelity target | `c7a6fb381e16ef287d1e78750a6fc946c78dd9a71e441850de5341c290fc4330` |
| Daimon refusal-fidelity TEST | `87c4053c2ed8301e1f3465f9cc1367ee4948413e6b0a67d0e1f298f6a0ffa1c9` |
| Full Heartbeat+Fail blocked receipt | `abc1c335db5f02b66f11cb22d79a36d4d834aa67a7c6d55a89750cfad219c569` |

All six Moira hashes and all listed lineage hashes reproduced byte-exact during
this read-only review. Hash identity is not a signature, qualification result,
or authority receipt.

## Admitted design envelope

One fresh Aegis V2 decision may make one local dispatch *eligible* only when its
canonical authorize input and returned owner evidence bind all of:

- exact workspace, task, incarnation, attempt, retained claim receipt and
  non-bearer operation identity;
- exact terminal Daimon Prompt action and resource, model-selection receipt,
  provider, harness profile, and canonical decision-input digest;
- current Aegis owner incarnation, session, principal, epoch, grant, decision
  revision, request budget, close disposition, and V2 profile;
- exact attempt deadline, exact owner-returned claim expiry, Aegis decision
  expiry, and the already-proven positive safety margin, with current owner time
  strictly before every applicable bound and decision expiry no later than the
  attempt deadline;
- the closed `terminal-no-tool-v1` profile: empty capability set,
  `max_tool_calls = 0`, and explicit false values for shell, filesystem,
  arbitrary network, callback, continuation, fallback, and aggregate gateway.

An accepted decision is non-transferable, single-operation, single-attempt,
and consumed according to Aegis owner truth. It is not a raw grant, client,
lease, worker, credential, or reusable bearer. It grants neither Agora
publication nor Chronos settlement authority.

The client must require the distinct exact V2 compatibility profile and reject
V1, wrong-version, stale, expired, closed, mismatched, or incomplete evidence.
There is no automatic downgrade, compatibility override, cached allow, or host
inference. Before runtime admission, the API migration must prove that no
Active or Fenced Moira state can call `into_client` or otherwise extract a raw
authority-bearing client, grant, lease, or worker.

## Total authority disposition table

| Aegis observation | Required proof | Moira disposition | Forbidden |
|---|---|---|---|
| Pre-Claim deadline/lease invariant invalid | Deterministic preflight | Refuse before Claim; no Aegis request | Claim, decision, dispatch, settlement |
| Exact fresh `Accepted` | Complete tuple above, current owner evidence | Dispatch becomes eligible once; Aegis does not perform dispatch | Reuse, widening, alternate provider, ambient tool |
| Exact `policy-denied` | Definitive owner refusal and provider calls proven zero | `Fail(Policy, Terminal, "policy")` once | Dispatch, Fence, inherited authority |
| `NotSent` with Aegis owner call proven zero | Qualified transport/owner absence proof and provider calls zero | Remain Active; raise Andon; owner reconciliation | Treat as denial/acceptance, Fail, Fence, retry |
| Any other definitive zero-effect Aegis refusal, including principal/context mismatch, invalid scope, expired, revoked, stale epoch, unknown grant/session, wrong owner, capacity, request exhaustion, or unavailable-before-send | Exact V2 refusal class and provider calls zero | Remain Active; raise Andon; owner reconciliation until a separately admitted mapping exists | Collapse to Policy, invent InvalidWork/Unavailable, dispatch, retry |
| Pending, Conflict, `outcome-unknown-after-send`, OutcomeUnknown, Unavailable without zero-effect proof, HistoryGap, malformed/impossible reply, Unauthenticated, or Fenced | Authority/effect truth unavailable or contradictory | `FenceUncertain` once | Complete, Fail, redispatch, second authority request, fallback |
| Accepted evidence later becomes stale/expired/closed/substituted before dispatch | Exact current-state check fails; provider calls zero | Remain Active; raise Andon; owner reconciliation unless authority/effect truth is unknown, then `FenceUncertain` | Dispatch using cached decision or silent reauthorization |
| Settlement reply lost after possible send | Original settlement request retained | `OutcomeUnknown`; owner reconciliation only | Resend, second Fence, ReadyForReview inference |

Only the exact `policy-denied` class is the Moira packet's “Aegis policy
denial.” Other definitive V2 refusal classes must not be collapsed into it.
Telemetry, timeouts, log absence, model prose, or caller assertions never prove
zero effect, current authority, or owner state.

## Threat and instrumentation obligations

The Moira threat contract is directionally complete for Aegis custody. Later
qualification must independently kill substitutions of every tuple member,
V1 downgrade, cached/replayed decision, decision reuse across Prompt and Agora,
raw-client extraction, capability widening, deadline equality, expiry
reconstruction, and telemetry-as-authority.

Aegis observations may add only bounded content-free classes such as request,
accepted, exact refusal ordinal, not-sent, uncertain, stale-before-dispatch,
and reconciliation-required. Task, claim, decision, session, grant, principal,
provider, exact time, digest, and event correlation values are prohibited metric
labels. Observation loss, duplication, reordering, backpressure, or failure
cannot change the authority decision, settlement branch, or owner counters.

## Proof obligations handed to Daimon and later IV&V

1. Daimon receives only an independently validated private admission artifact;
   no Aegis client, grant, lease, or mutation handle crosses the boundary.
2. Provider-call evidence distinguishes zero, one, and unknown; telemetry cannot
   supply the count.
3. The exact accepted Aegis tuple and decision-input digest remain bound to the
   same Prompt operation and provider evidence returned by Daimon.
4. All pre-provider refusal classes remain distinct; no local retry, fallback,
   alternate provider, or repeated Aegis decision occurs.
5. Any mismatch, stale evidence, unknown effect, or unsupported class fails
   closed before provider effect and follows the table above.
6. Independent tests must prove the public surface cannot extract authority
   from Active or Fenced states and that V2-required clients never downgrade.

## Residuals and dissent

- Aegis V2 and its composer application profile remain design lineage, not a
  currently qualified deployed owner.
- Current Moira source retains an unconditional raw-client escape; the design
  forbids it, but runtime admission requires a versioned migration and
  compile-time/public-surface proof.
- Active+Andon can remain held through owner expiry because exact lookup and
  reconciliation are not implemented. This is containment, not permission for
  long-running work.
- Non-atomic cross-owner observation can orient but cannot reconcile authority
  or settlement truth.
- The full Heartbeat+Fail projection remains actually Blocked under
  `abc1c335...`; this narrow admission does not resolve or supersede it.

## Nonclaims

No Rune or TEST admission, Scry proof, Smith projection, semantic case, mutant,
owner call, fixture, model, provider effect, runtime API migration, integration,
Oculus delivery, ReadyForReview, Done, acceptance, rollout, or production
fitness was executed or established. The accountable Aegis owner retains the
ADMIT/REJECT/HOLD decision.
