# Aegis V2 minimum-seam accountable-owner admission

Disposition: **ADMIT DESIGN ONLY**.

This receipt records the accountable Aegis owner's disposition. It is not the
team recommendation, and it does not admit projection, implementation,
qualification, integration, runtime, deployment, or another owner's boundary.
The mechanical materializer did not make or verify the owner decision; owner
verification of this receipt remains a separate accountable act.

## Bound candidate and immutable inputs

| Artifact | SHA-256 |
|---|---|
| `design/evidence/aegis-v2-minimum-seam-design-admission-candidate.md` | `cf41338cf66b4607ae2a62ded8d3ba9a8b4e0916cfb0524e87ff88e3ef8ad818` |
| `design/runes/moira-minimum-breadth-safe-settlement.machine.rune` | `35e25c4766b8aa559fb4659dd35d483f49e1eb54d08810d371ccd0c330b7ad37` |
| `design/runes/moira-minimum-breadth-safe-settlement-tests.machine.rune` | `c9aad927e8f1fafec5ac2958766a0e7e3a811ed42c1faf5754aea771fe361b11` |
| `design/contracts/moira-minimum-breadth-safe-settlement-instrumentation.json` | `8dbfe434e2fb835129f452ffe472d5e003c96b3d3a9fd5c850c1d6bb8cbc80f8` |
| `design/evidence/moira-minimum-breadth-safe-settlement-test-oracle.json` | `73c0d5c6e23a199c4452bf962008d1ca48635998f9e4936bab0b1ca50f946611` |
| `design/evidence/moira-minimum-breadth-safe-settlement-threat-register.md` | `22b09460509038d2fbc843e7c07a0ff37c8660c20afc02a1363bc1f328dfd658` |
| `design/evidence/moira-minimum-breadth-safe-settlement-candidate.md` | `bc4eed1ae6d342e51eb2728128f6a061698702f73a6242333da272fdda768d4c` |

The materialization team reproduced every hash above byte-exact before writing
this receipt. The candidate remains review evidence; this document is the
distinct owner-admission record binding that evidence and these immutable
inputs. Hashes provide identity and lineage, not signatures or runtime proof.

## Admitted Aegis authority and custody rules

The design admits only one exact, non-transferable Aegis V2 decision for one
attempt, operation, scope, epoch, lease, owner, principal, session, provider,
deadline, input digest, and closed no-tool profile. An accepted decision makes
that exact dispatch eligible once. It does not grant settlement, publication,
retry, fallback, raw-client extraction, or ambient authority.

The following disposition table is authoritative for this admission:

| Aegis result | Required evidence | Admitted Moira disposition |
|---|---|---|
| Exact `policy-denied` | Definitive owner refusal and provider effect proven zero | `Fail(Policy, Terminal, "policy")` once |
| Any other definitive zero-effect Aegis refusal, including `NotSent` | Exact refusal evidence and provider effect proven zero | Remain Active; raise Andon; owner reconciliation unless a separate mapping is admitted |
| Authority or provider-effect truth unknown, contradictory, malformed, stale after possible effect, or otherwise unreconciled | Uncertainty is retained rather than inferred away | `FenceUncertain` once |

The design additionally requires:

- the deadline/lease invariant to refuse before Claim when invalid;
- exact retention of the owner-returned claim expiry without reconstruction;
- one attempt and one Aegis decision only, with no retry, fallback, silent
  reauthorization, downgrade, or alternate provider;
- no raw client, bearer grant, lease, worker, credential, or reusable authority
  to cross or escape the boundary, including from Active or Fenced states;
- no resend of Complete, Fail, or Fence after a lost settlement reply;
- a lost settlement reply to remain `OutcomeUnknown` under owner reconciliation,
  never inferred as `ReadyForReview`;
- `ReadyForReview` to be eligible only after a definitive owner Complete
  receipt; Aegis grants no authority for `Done`, acceptance, or rollout;
- V2-required clients never to downgrade or infer compatibility; and
- observations to remain content-free, bounded-cardinality, lossy,
  noncausal, privacy-preserving, and nonauthoritative.

## Authority boundary and next proof obligations

This admission belongs to the accountable Aegis design owner only. It neither
claims Moira implementation nor supplies Daimon refusal fidelity. Daimon must
later prove provider-call evidence as zero, one, or unknown; preserve exact
refusal classes; bind the same private admission tuple to the same Prompt and
provider result; and perform no local retry, fallback, or repeated Aegis
decision. Independent qualification must prove that Active and Fenced public
surfaces cannot extract authority and that the V2 profile cannot downgrade.

The full Heartbeat+Fail projection remains actually Blocked by
`design/evidence/moira-v2_1-owner-projection-route-blocked.md`, SHA-256
`abc1c335db5f02b66f11cb22d79a36d4d834aa67a7c6d55a89750cfad219c569`.
This narrow design admission does not resolve or supersede that block.

## Hard nonclaims

No Rune or TEST admission beyond the bound design identities, Scry proof,
Smith projection, semantic case, mutant, owner call, fixture, model, provider
effect, API migration, raw-client-removal proof, integration, runtime,
deployment, Oculus delivery, Chronos transition, `ReadyForReview`, `Done`,
acceptance, go/no-go, rollout, release, or production fitness was executed or
established. No Moira, Chronos, Daimon, Agora, Oculus, IV&V, sponsor, or other
owner concurrence is implied.

## Materialization and verification status

- Candidate and six immutable Moira inputs: hash-reproduced byte-exact.
- Receipt creation: mechanical, with no semantic delta from the accountable
  owner directive and bound candidate.
- Structural hygiene: Markdown structure reviewed mechanically.
- Diff hygiene: `git diff --check` passed after materialization.
- Accountable Aegis owner verification: **pending**; the owner must verify this
  receipt identity and explicitly accept or reject it without silent mutation.
