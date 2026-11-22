# Daimon minimum-seam dispatch evidence — accountable-owner admission

Disposition: **ADMIT DESIGN ONLY / HOLD PROJECTION AND RUNTIME**.

This receipt records the accountable Daimon owner's disposition. It is
deliberately distinct from the team's candidate and recommendation. The
materialization team exercised no semantic or admission authority and made no
design change; it reproduced the bound identities and recorded the supplied
owner decision.

## Bound candidate and canonical artifacts

| Artifact | SHA-256 |
|---|---|
| `design/evidence/daimon-minimum-seam-dispatch-evidence-admission-candidate.md` | `208022a314394c093f6071f8057f3b4857cbca5b2f9825e25481be0a6ca5e4b5` |
| `design/runes/daimon-minimum-seam-dispatch-evidence.machine.rune` | `1b4b3dc28a8ff72a3653f000fb093652890fbf5a3b21f244167336a6b556cd29` |
| `design/runes/daimon-minimum-seam-dispatch-evidence-tests.machine.rune` | `1689514351e4f3bac7713fab5f5064f9b339c7687cddcad5a2bbaf0b63925b71` |
| `design/contracts/daimon-minimum-seam-dispatch-evidence-instrumentation.json` | `117d474b21f04d2091d7256fdf0c77743f3141754c3d27750ac640e36bf3bd57` |
| `design/evidence/daimon-minimum-seam-dispatch-evidence-threat-register.md` | `4d596c60567190ee1cad2ffab5206c196909f733d23250b8da499166e799fe7b` |

## Immutable parent custody

| Owner evidence | SHA-256 |
|---|---|
| `design/runes/moira-minimum-breadth-safe-settlement.machine.rune` | `35e25c4766b8aa559fb4659dd35d483f49e1eb54d08810d371ccd0c330b7ad37` |
| `design/runes/moira-minimum-breadth-safe-settlement-tests.machine.rune` | `c9aad927e8f1fafec5ac2958766a0e7e3a811ed42c1faf5754aea771fe361b11` |
| `design/contracts/moira-minimum-breadth-safe-settlement-instrumentation.json` | `8dbfe434e2fb835129f452ffe472d5e003c96b3d3a9fd5c850c1d6bb8cbc80f8` |
| `design/evidence/moira-minimum-breadth-safe-settlement-test-oracle.json` | `73c0d5c6e23a199c4452bf962008d1ca48635998f9e4936bab0b1ca50f946611` |
| `design/evidence/moira-minimum-breadth-safe-settlement-threat-register.md` | `22b09460509038d2fbc843e7c07a0ff37c8660c20afc02a1363bc1f328dfd658` |
| `design/evidence/moira-minimum-breadth-safe-settlement-candidate.md` | `bc4eed1ae6d342e51eb2728128f6a061698702f73a6242333da272fdda768d4c` |
| `design/evidence/aegis-v2-minimum-seam-owner-admission.md` | `7cf9c84ae320038e28f0df145123ae8dfc5c39d50965ba09dd2b8b2678d25e1e` |
| `design/evidence/moira-v2_1-owner-projection-route-blocked.md` | `abc1c335db5f02b66f11cb22d79a36d4d834aa67a7c6d55a89750cfad219c569` |

All identities above were reproduced byte-exact immediately before receipt
materialization. The hashes establish custody and lineage, not a cryptographic
signature, executable proof, or another owner's concurrence.

## Authoritative design disposition

The following rules are admitted for Daimon design only:

1. Only typed, definitive `Completed`, `Failed`, `Cancelled`, and `TimedOut`
   provider outcomes preserve terminal settlement truth.
2. `NotSent` exists only when a typed transport-owner receipt proves no start
   and a direct owner-verifiable ledger proves `provider_calls = 0` for the
   exact operation.
3. A started call, predispatch provenance loss, adapter collapse, ambiguous
   launch, ambiguous effect, contradictory evidence, impossible reply, or
   missing terminal provenance becomes `OutcomeUnknown` and requires
   `FenceUncertain`.
4. Error strings, status text, caller-selected enums, timeouts, metrics, and
   nearby legacy refusal classes never establish a semantic class.
5. No current runtime authority exists to turn a zero-effect refusal into
   Moira `Fail`; that requires separately qualified execution of this contract
   and the parent owner contract.
6. Retry severity is descriptive only. No retry, fallback, resend, alternative
   provider, raw client, port extraction, or settlement authority is granted.
7. Telemetry is bounded-cardinality, privacy-preserving, lossy, noncausal, and
   nonauthoritative. Owner receipts and direct provider ledgers remain the
   semantic source of truth.

The admitted child receipt may carry typed stage, disposition, call-count
certainty, effect certainty, and opaque evidence identities. It grants no
Chronos transition, Moira settlement, acceptance, or human rollout authority.

## Projection and runtime hold

Projection and runtime remain ineligible. Admission does not prove:

- an executable typed adapter or runner;
- V2 capability negotiation or downgrade resistance in the current daemon;
- an owner-verifiable `NotSent` path at the public boundary;
- removal of raw-client or raw-port escape;
- independent semantic cases, call-ledger fixtures, or mutant kills;
- Hestia readiness, provider conformance, or a local-model execution;
- Moira settlement, Agora publication, Chronos `ReadyForReview`, or Oculus
  observation delivery.

The broader Heartbeat+Fail route remains actually Blocked under
`abc1c335db5f02b66f11cb22d79a36d4d834aa67a7c6d55a89750cfad219c569`.

## Reproduction lineage

The admitted contract derives from, without modifying:

- Daimon refusal decision table
  `2f46cdf4c27c32413925132b6da1101b16083be341668c8bcf50a9341583dd13`;
- Daimon V2 target Rune
  `c7a6fb381e16ef287d1e78750a6fc946c78dd9a71e441850de5341c290fc4330`;
- Daimon V2 TEST Rune
  `87c4053c2ed8301e1f3465f9cc1367ee4948413e6b0a67d0e1f298f6a0ffa1c9`;
- Daimon V2 review
  `f66d7dc34ffd92ff409b1bd1c73f587c2aa32acdeb26334cf5154b042a13c747`;
- private exact-source Scry IR identities CODE
  `3a2aa7cf9f1d06b3867ad244663854ca7e8dce76960687a3e9cd7bf83a6b5dbe`
  and TEST
  `46c2442623ebda15e1b89839fffe168b8d21ad4a99f2014b9101d9e92ea0640d`.

Private IR identities are reproducibility evidence only and are not published
or treated as durable source artifacts.

## Authority and custody statement

- Accountable disposition authority: Daimon component owner, through the
  admitted director → supervisor → bounded-team chain.
- Materialization authority: mechanical receipt creation and hash reproduction
  only.
- Custody: repository design evidence; immutable identities must be reproduced
  before any later review.
- Cross-owner effect: none. Moira, Aegis, Hestia, Chronos, Agora, Oculus, IV&V,
  sponsor, and rollout decisions are not inferred.

## Hard nonclaims

No semantic change, CODE design, projection, generated Rust, handwritten glue,
provider call, Hestia call, Aegis decision, Moira owner call, integration,
runtime, deployment, model execution, task mutation, Chronos status, Agora
publication, Oculus delivery, production fitness, go/no-go, or rollout occurred
or is claimed by this receipt.

## Materialization verification

- Bound candidate and canonical artifacts: reproduced byte-exact.
- Immutable Moira and authoritative Aegis owner receipts: reproduced
  byte-exact.
- Semantic delta from supplied owner disposition: none.
- Structural hygiene: Markdown headings and tables mechanically reviewed.
- Diff hygiene: `git diff --check` required after materialization.

The next transition, if program arbitration accepts this owner receipt, is a
separate projection-plan admission. This receipt itself authorizes no
projection or runtime work.
