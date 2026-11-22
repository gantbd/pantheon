# Vellum revision-bound change-set owner gap

Date: 2026-11-21

## Executive decision

The required Vellum owner does not currently exist. It cannot be safely
composed from the existing snapshot, workspace-edit, and durable-save
primitives. Treat `workspace.changeset.propose.v1` as a legitimate owner gap
and keep the Daimon owner-seam adapter's proposal/publication transition
withheld until the new owner contract is projected and independently
qualified.

The smallest required contract is now canonical as paired CODE and TEST Runes.
It owns a coherent immutable multi-document base, a private revision-bound
proposal, independent candidate freeze, explicit human publication authority,
one all-or-none logical Vellum publication, and exact uncertain-outcome lookup.
It deliberately does **not** claim atomic multi-file host persistence.

## Pantheon interface evidence

The real headless Pantheon catalogue was exercised with:

```text
target/debug/pantheon agent-tools
```

It reports `workspace.snapshot.v1` as an operation-specific, default-denied
Vellum tool and reports the separate `workspace.changeset.propose.v1` surface
as `surface_not_admissible`. The registered gap says the missing surface is a
bounded revision-bound multi-document and derived-artifact proposal port with
diff, conflict, validation, atomic publication, uncertain-write lookup,
candidate freeze, authority transition, and owner receipts. The exact source
is `cli/src/capabilities.rs`, lines 622-626, SHA-256
`a65e167e36f2f5181f6641000afdc528cee31c2975a0ad78acbf6c8ce89adadb`.

Catalogue presence grants no authority, and this observation did not contact
or mutate a Vellum workspace.

## Existing Vellum primitives

The sibling Vellum repository was inspected read-only.

| Primitive | Exact evidence | What it proves | Boundary |
| --- | --- | --- | --- |
| Single-document snapshot | `../vellum/host/vellum-workspace/src/lib.rs`, lines 1053-1073, file SHA-256 `a14a2e6ed35773da28557e8e3235463a58113442af16a5a2c6da25c1915908ed` | One exact retained document can be captured with version and bytes. | It does not capture a closed multi-document dependency set under one generation. |
| Atomic in-memory workspace edit | `../vellum/protocol/vellum-protocol/src/lib.rs`, lines 441-471, file SHA-256 `9a1d6eb6d1a112454d45b4162155160e096ef0d24154721447c85403f5d0e0e5`; `../vellum/host/vellum-workspace/src/lib.rs`, lines 1075-1115 | Existing retained documents can be revision-checked and changed through one engine prepare/commit and linked history group. The receipt binds workspace generation and successor snapshots. | The protocol explicitly makes no filesystem-persistence or cross-document-durability claim. The operation is not private proposal custody, candidate freeze, new-destination admission, or durable multi-document lookup. |
| Two-document conformance test | `../vellum/service/vellum-service/tests/service.rs`, lines 186-250, file SHA-256 `8410de4e17ab745b5faa567f005fb0939962655a46d8690099af19da0be9afb4` | Two document buffers change atomically in memory and replay returns prior truth. | Both host files deliberately remain unchanged after the accepted edit. |
| Durable operation lookup | `../vellum/applications/vellum-daemon/tests/daemon.rs`, lines 1188-1329, file SHA-256 `5ef30327fe2edd6120c857e18e759490e5a86b9171fc510fa8fcf3473ee4e3c7` | A lost single-document durable-effect reply can be looked up after restart under the same operation and exact intent, without a second write; changed intent conflicts. | The intent is one `ReplaceDocumentAndSave`, not one private multi-file proposal or all-or-none logical change-set publication. |
| Vellum release law | `../vellum/v1-release-gates.md`, lines 38-44, file SHA-256 `ef0b135ea54ab7c28095846b289876215b9e8acca12b2363554e24ddd2b2ae7d` | Exact-revision proposals, declared dependencies, atomic local multi-edit, explicit conflicts, and honest persistence outcomes are intended Vellum law. | It states directly that atomic in-memory publication is not atomic multi-file disk persistence. |

## Why composition is unsafe

Calling the existing operations in sequence would create a new, weaker protocol
outside every current owner:

1. Repeated single-document snapshots can observe mixed workspace generations.
   An unchanged schema, configuration, manifest, or other semantic dependency
   can drift between reads without appearing in the write set.
2. `WorkspaceEdit` covers retained existing documents and logical memory
   publication. Separate admission is required for a generated destination.
   Admission followed by edit, or edit followed by admission, exposes a partial
   crash and visibility window.
3. Saving each edited document separately provides per-document durable truth,
   not one all-or-none multi-document disposition. A later save refusal cannot
   erase an accepted dirty edit, and a crash can leave a mixture of persisted,
   pending, failed, or unknown destinations.
4. The durable lookup owner can reconcile its exact single-document intent. It
   cannot truthfully synthesize one receipt for a series of snapshot, admission,
   edit, and save calls owned by different operations.
5. None of the current calls owns private proposal custody, independent IV&V
   freeze, destruction of designer mutation authority, or an exact human
   approval bound to the frozen candidate.

Consequently, orchestration cannot manufacture the missing atomic boundary.
Doing so would convert cross-call ordering into pseudo-atomicity, treat a
history gap as absence, and risk blind replay after `OutcomeUnknown`.

## Canonical design sources

| Artifact | SHA-256 | Validation |
| --- | --- | --- |
| `design/runes/vellum-revision-bound-change-set-owner.machine.rune` | `d860739b0e3d89708e841e3a91b94a7e999fae6f1baec09926166f0b343dade3` | `smith fmt --check` PASS; Scry PASS; Smith Rust compatibility `complete`, `unsupported=[]` |
| `design/runes/vellum-revision-bound-change-set-owner-tests.machine.rune` | `92d6b2b35e968691c958f23dc844c10d7c101e143f7aeaa4af5c1c1703e39555` | `smith fmt --check` PASS; Scry PASS; Smith Rust compatibility `complete`, `unsupported=[]` |
| independent certainty oracle `design/evidence/vellum-change-set-operation-certainty-review-matrix.md` | `bd28bd030bf19b029fb2e09c789b16bf85835748c0e5cf66ca5ba88924bc933c` | Frozen reviewer-owned direct-counter and disposition oracle; exact identity is bound by the TEST Rune and was not edited by the owner-contract author |
| private CODE Scry IR `/tmp/vellum-change-set-owner-v6.ir` | `c9ad59e9f87df16b3ef67ba3aade3efa379d4e0b3ff8486ed071675f1c49d0c5` | Successful typed lowering; private temporary evidence, not a repository artifact |
| private TEST Scry IR `/tmp/vellum-change-set-owner-tests-v6.ir` | `f5f4d72c556c692a2b0d184faab9752faba24b7f27ff796e3a0370539366ea48` | Successful typed lowering; private temporary evidence, not a repository artifact |
| private CODE compatibility receipt `/tmp/vellum-change-set-owner-v6.compat` | `6a4ac02180afb90d99b7fa9510eb9d31da0656d5d5fca61e528517a61662fb40` | Read-only Rust target inspection, status `complete`, no unsupported obligation |
| private TEST compatibility receipt `/tmp/vellum-change-set-owner-tests-v6.compat` | `1a5c0c091aa448cb39088dde08ff245e0b87d68ed44ed51592ebe03fa4ba9efc` | Read-only Rust target inspection, status `complete`, no unsupported obligation |

`git diff --check` passes for the paired Rune sources. No Rust or sibling Vellum
source was changed.

The CODE machine distinguishes two layers:

- **logical publication:** every declared Vellum destination becomes visible
  under one successor owner generation and one durable operation receipt, or
  none does; and
- **host persistence:** each destination retains an explicit persisted,
  pending, partial, failed, conflict, or unknown disposition. Logical
  publication never upgrades those dispositions into an atomic filesystem
  claim.

The corrected owner contract also distinguishes proposal access from later
publication. A qualified operation-identity provider allocates and durably
persists a caller-reserved, owner-scoped, collision-resistant, non-bearer and
nonauthoritative identity before transmission. Vellum atomically admits first
use only by binding the canonical proposal input digest. `NotSent` proves zero
proposal bytes crossed and causes no Vellum lookup or mutation;
`OutcomeUnknown` fences the original identity and input. Read-only lookup may
recover exact `Complete`, authorize one same-identity same-input retransmission
only after qualified complete-history `DefinitivelyAbsent`, refuse conflict, or
remain fenced for incomplete history. Every actual initial send or qualified
absent retry requires a distinct fresh Aegis V2 decision bound to the exact
operation, input, resource, owner vector, deadline, and remaining budget.
Logical artifact eligibility revocation is atomic owner truth; physical cleanup
completion, partial failure, or uncertainty remains separate evidence.

Proposal custody and publication now use distinct caller-reserved operation
identities, allocation receipts, and canonical input digests. Proposal
`OutcomeUnknown` retains caller allocation and explicitly unknown Vellum
admission; only exact `Complete` proves owner admission. Both phases enumerate
initial `Accepted`, `NotSent`, `OutcomeUnknown`, and definite owner refusal;
the one authorized post-`NotSent` resend enumerates those same four outcomes;
and a qualified-absence retry separately enumerates accepted, not-sent,
unknown, and definite-refusal outcomes. Publication lookup additionally keeps
conflict, pending, unavailable, history-gap, malformed, contradictory, and
unauthenticated results distinct. Independent TEST traces require separate
per-branch send, retry, lookup, Aegis-decision, owner-mutation, receipt, and
logical-successor counters. Every actual publication send or retry receives a
fresh Aegis V2 decision bound to the publication action, resource, operation,
input, human approval, candidate, owner vector, deadline, and budget.

The third certainty correction makes every pre-transport refusal an explicit
CODE path rather than a prose implication. Proposal and publication each have
separate typed reservation and initial-Aegis refusal paths, plus fresh-Aegis
refusal paths after initial `NotSent` and qualified `DefinitivelyAbsent`.
Every path fixes the full direct counter vector `reserve`, `decision`, `allow`,
`send`, `crossed`, `record`, `lookup`, `retry`, `revoke`, and `cleanup`; a
refused retry increments `decision` but never `allow`, `send`, `crossed`, or
`retry`. Invalid or unpersisted reservation has `reserve=0`; duplicate, reuse,
collision, or cross-phase substitution preserves the original allocation at
`reserve=1` while every other counter remains zero. The TEST Rune independently
enumerates every denial class at every phase and stage. CODE observation
separately exposes bounded Aegis decision,
allow, and refusal counters and cannot fold an Aegis refusal into transport or
Vellum owner refusal.

The TEST machine independently requires coherent closed read sets, canonical
identity and alias attacks, changed and unchanged dependency drift, creation,
replacement and deletion, private proposal atomicity, candidate immutability,
human approval binding, all crash cuts, `NotSent` versus `OutcomeUnknown`, exact
lookup and replay algebra, independent diff reconstruction, telemetry
noninterference, STRIDE/LINDDUN review, and mutants that would conflate logical
publication with persistence.

## Dendrite-grounded prior art

The live Dendrite archaeology already retained in
`design/evidence/dendrite-machine-machine-assessment.md` was reused rather than
inventing another generic meta-machine. Exact registered identities are:

| Dendrite artifact | SHA-256 | Use here |
| --- | --- | --- |
| `rune/fsm/bounded-agent-development` | `88833c7cfeaf56f85e943637a455460394b014e2444a50467516ee30c3553d15` | Outer accountable design/projection journey and human gates |
| `rune/fsm/rune-authoring` | `55133d7d2a57bbabcad145174bed4582a43ca391e7cc68f48df9dcf37a5fd15a` | Canonical CODE/TEST source and Scry/Smith lineage discipline |
| `rune/fsm/instrumented-tdd` | `d9d0592e8a1e620d92e8146964a5c5163a6b3994c5103c1e8c674aee28f72dca` | Independent oracle, RED/USE/golden signals, pathway evidence, adversarial checks |
| `rune/fsm/threat-model` | `af39a38e5c0e91d4bcd47c6d342217000747b1138dad7c2e02389abd75773c9c` | STRIDE/LINDDUN and owner-boundary challenge |

Those machines govern the work around this domain contract; they do not replace
the Vellum owner law or prove its implementation.

## Proposed Chronos item

This is a proposed item only. No Chronos owner state, priority, assignment, or
status was forged.

- **Title:** Project and qualify Vellum revision-bound change-set owner
- **Suggested status:** `backlog`
- **Suggested owner:** Vellum component director, with independent storage,
  security, filesystem, protocol, and operations reviewers
- **Blocked relation:** blocks any Daimon owner-seam transition that hands a
  private generated multi-file candidate to
  `workspace.changeset.propose.v1`
- **Resolution evidence:** exact implementation lineage from the admitted CODE
  and TEST Runes; qualified service and wire contract; coherent snapshot and
  alias tests; real-journal crash matrix; exact operation lookup after restart;
  observer noninterference; Pantheon catalogue changes from
  `surface_not_admissible` only after independent admission
- **Non-critical-path discoveries:** a future filesystem transaction profile
  may be evaluated separately on hosts that can prove it, but it must not delay
  or weaken the logical Vellum owner and must never be inferred on unsupported
  hosts.

## Nonclaims and hold

This tranche proves a legitimate design boundary and structural tool
compatibility only. It does not establish:

- a Vellum implementation, service, public client, wire frame, storage schema,
  UI, or agent tool;
- runtime semantic correctness, crash durability, filesystem atomicity,
  availability, performance, capacity, security hardening, or production
  readiness;
- a generated patch, applied change-set, source mutation, proposal publication,
  human acceptance, merge, deployment, go/no-go, or rollout;
- that Smith compatibility is code generation or semantic implementation proof;
  or
- that a private `/tmp` IR or compatibility receipt is durable publication
  evidence.

The owner-seam adapter may bind this exact Rune pair as a design dependency.
Its Vellum proposal/publication path remains **WITHHELD** until the owner is
projected, independently qualified, and exposed through an admitted Vellum and
Pantheon surface.
