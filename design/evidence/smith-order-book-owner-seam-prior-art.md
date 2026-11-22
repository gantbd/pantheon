# Smith order-book prior art for the owner-seam adapter

Date: 2026-11-21

## Executive decision

Adopt Smith's **closed direction, semantic compatibility, complete in-memory
preparation, and pre-commit staging disciplines** as prior art. Do not use
`smith build` or `workspace.smith` as the Daimon owner-seam adapter, Vellum
proposal owner, independent oracle, authority gate, or publication mechanism.

In particular, Smith does not provide atomic multi-output commit. It stages all
candidates before the first effect, then commits with sequential filesystem
renames. The accepted decision and current threat model explicitly retain
cross-file crash atomicity and rollback after a commit-time race as nonclaims.
Calling this atomic output commit would weaken both Smith and the Vellum owner
contract.

No Smith extension is required or proposed. Smith should continue to produce
exact projection bytes and compatibility/provenance evidence. The bounded
owner-seam adapter maps already admitted semantics to an exact owner target in
private buffers, and the separately owned Vellum surface controls proposal and
logical publication.

## Accepted architectural law

| Source | SHA-256 | Applicable law |
| --- | --- | --- |
| Pies ADR-0203, `../pies/arch/adr/0203-the-deterministic-rail-is-closed-scry-and-smith-reject-what-they-cannot-deterministically-handle-skip-not-math-is-bool.md` | `dc4350f851e16ab8aa0c0662fedd91597f47b9921a6da09d38e4d86477e9aee1` | Scry and Smith use a closed schema, reject unknown or unsupported semantics, never silently skip, and never convert warnings/defaults into proof. |
| Pies ADR-0216, `../pies/arch/adr/0216-the-forge-smith-make-boundary-forge-brackets-smith-smith-owns-codegen-make-is-the-macro-surface.md` | `bee179c3eb3bd4db18db2aa662ae5148e8d2e5f4ed95c2b92213e79571230f05` | Smith owns code generation; Forge brackets and orders it; Make is convenience only. Smith should not absorb publication or owner orchestration. |
| Pies ADR-0218, `../pies/arch/adr/0218-the-rune-is-material-blind-target-selection-is-direction-to-smith-forge-stocks-the-materials-craft-to-ivo-is-the-rail.md` | `74959d236eddca3e7f5fad1839638edb35b71a1809a3e8c41351d6cce53de326` | A Rune remains material-blind. The order book gives Smith declarative craft direction; unstocked material is a skip-not refusal. |
| Historical Pies order book, `../pies/workspace.smith` | `b9850fa182e05b8b44f1200c6cf991561aed38a8f79e3f9b63ac7f06f58c87c8` | Concrete prior art for `(smith NAME (craft RUNE (MATERIAL DESTINATION) ...))`; it is archive evidence, not Pantheon owner authority. |

Current Rune decisions strengthen the same boundary:

- `../rune/req/codegen-semantic-compatibility-decision.md`, SHA-256
  `8958d822f8d15578073c0e9a6f58f479c016b6eb807244a8b121501a652d0644`,
  requires `smith build` to check semantic compatibility, render and
  target-verify the full set in memory, and stage every candidate before the
  first rename. It explicitly does not claim cross-file crash atomicity or
  rollback after a commit-time filesystem race.
- `../rune/req/codegen-semantic-baseline.md`, SHA-256
  `956bf5f2e373706e51d3c53480a48c0088ab888fc7cfabf7f0e82d88abaf18c2`,
  preserves source/IR/compiler lineage, zero-byte refusal, complete pre-commit
  candidate preparation, and the same cross-file nonclaim.
- `../rune/req/smith-rust-semantic-parity-threat-model.md`, SHA-256
  `555a48a3459c34ab894c1149ce2a1640c47f8ee17a3b73027ef2a5249770bfd3`,
  requires target verification and staging before stdout or destination
  commit, while explicitly withholding cross-file crash and rollback claims.
- `../rune/fsm/native-smith-admission.machine.rune`, SHA-256
  `9f4173e4eea3fb86d503aa8c923ad12f67316eee719ece9024c45d5026a9f85b`,
  supplies the stronger candidate, provenance, transparency and human
  admission path for a Smith target. It does not make an order book a source
  publication owner.

## Current implementation and test evidence

The inspected Smith implementation is
`../rune/src/rust/smith/src/main.rs`, SHA-256
`26446668027fb9ec9183223f34a964d0d09f7c5c4d9ca848fc53da5bdcd5610d`.

| Behavior | Exact implementation | Assessment |
| --- | --- | --- |
| Declarative order set | Lines 910-967 and 1149-1195 parse one named book of `craft` forms; unrecognized order heads, malformed output pairs and crafts without outputs refuse. | **Adopt the closed explicit-selection pattern.** Do not treat this unversioned path grammar as the owner-seam manifest. |
| Compatibility before output | Lines 969-1001 validate every order's target and semantic compatibility before rendering or writing. Unstocked material refuses. | **Adopt directly as Smith evidence.** Compatibility is a necessary compiler gate, not target-owner semantic proof. |
| Complete preparation and target verification | Lines 1003-1060 render the complete candidate set in memory and invoke the target-specific verification path before filesystem effects. | **Adopt the prepare-all-before-effect pattern.** The owner-seam adapter must additionally prove exact AST mapping, bidirectional obligation coverage and independent oracles. |
| Unsafe lexical destination refusal | Lines 1040-1052 require nonempty relative paths containing only normal components. | **Adopt as a minimum lexical check.** It does not establish a canonical Vellum document identity, root containment after resolution, symlink/hardlink/case/Unicode equivalence, repository revision, or destination admission. |
| Duplicate destination refusal | Lines 1062-1070 reject duplicate prepared `PathBuf` destinations before staging. | **Adopt the uniqueness invariant.** Vellum must apply it over canonical owner document identities, not caller path spelling. |
| All-candidate staging | Lines 1072-1116 create every parent, create-new a sibling temporary, write and `sync_all` each file, and remove all staged files if preparation or staging fails. | **Adopt the no-visible-output-before-complete-staging discipline.** Reject its ambient filesystem effects for the bounded adapter. |
| Commit | Lines 1118-1140 remove staged entries one at a time and rename each temporary to its destination. On a later rename failure, only still-staged temporaries are removed. Earlier renames remain visible. | **Reject any atomic-output claim.** There is no cross-file transaction, rollback, durable operation journal, exact lookup, or `OutcomeUnknown` reconciliation. |

The current public-path test is
`../rune/src/rust/smith/test/run_executable_target_refusal.sh`, SHA-256
`03daa06e3389d01c8957b42d41711c72cb81a4e771263fabad2583ad69f15195`.
Its lines 76-87 prove mixed semantic refusal leaves no partial material set;
lines 89-107 prove a staging failure exposes and retains no candidate bytes;
and lines 109-126 prove a no-fault qualified multi-output build completes and
leaves no staging residue. It does not inject a failure between sequential
renames and therefore does not prove atomic commit or rollback.

This assessment inspected the exact current source and test but did not rerun
the broader Smith suite. No test result is invented.

## Adopt, adapt, reject

| Concern | Disposition | Owner-seam use |
| --- | --- | --- |
| Closed declarative craft selection | **Adopt pattern** | Require a closed, versioned owner-seam manifest whose exact entries are selected before work. Do not reuse ambient rune/material/path tuples as authority. |
| Skip-not unknown or unsupported input | **Adopt** | Unknown fields, transformation kinds, target obligations or materials refuse; no silent omission or best effort. |
| Source/Scry/IR/Smith compatibility and provenance | **Adopt** | Bind exact admitted source, IR, tool, target and compatibility receipt. Preserve Smith's refusal; never repair it in the adapter. |
| Prepare and target-verify the full output set before effects | **Adopt** | Derive total private buffers, prove every admitted obligation maps exactly once, and refuse partial coverage before proposal. |
| Duplicate and relative-normal destination checks | **Adopt as lower bound** | Re-evaluate uniqueness and safety using immutable Vellum document identities and canonical owner policy. Lexical paths alone grant nothing. |
| Staging every candidate before commit | **Adopt discipline, not filesystem mechanism** | Keep private immutable Vellum buffers until independent verification and candidate freeze. Do not create sibling temporary files from the adapter. |
| Sequential rename as atomic output commit | **Reject** | It is explicitly non-atomic across files and has no crash reconciliation. Vellum alone may own all-or-none logical publication under the new qualified contract. |
| Ambient manifest-relative filesystem reads and writes | **Reject** | The current build joins rune and output paths to the manifest root, creates directories, opens temporary files and renames destinations. The bounded adapter accepts only owner-resolved immutable document identities and private buffers. |
| `workspace.smith` as owner-seam AST mapping | **Reject** | Material plus destination does not bind owner types, symbols, seams, transformation kinds, V1 ledgers, exact source revisions or bidirectional semantic coverage. |
| Smith-generated tests as independent oracle | **Reject** | Generator self-agreement is not IV&V. The TEST Rune and independently implemented oracle remain separately owned. |
| Smith as Aegis/Vellum/human authority | **Reject** | Compatibility, successful code generation, staging, or rename confers no authority, proposal custody, approval, acceptance, merge, deployment or rollout. |
| Expanding Smith to close these owner gaps | **Reject** | The gaps belong to the bounded owner-seam adapter and sovereign Vellum change-set owner. Smith remains the unweakened projection compiler. |

## Exact boundary for the adapter

The owner-seam path may consume only a qualified Smith result whose exact Rune,
Scry IR, Smith artifact, compatibility profile and output bytes are bound in the
closed manifest. It may reuse the order-book ideas of explicit total direction,
skip-not compatibility, complete preparation, destination uniqueness and
pre-effect staging. It must independently add:

- an immutable Vellum workspace snapshot and canonical document read/write set;
- exact repository revision, source digest and unique symbol/owner-seam
  resolution;
- a closed, bidirectional obligation-to-AST mapping with no arbitrary template,
  callback, executable manifest content or ambient path;
- independently authored CODE, TEST and instrumentation oracles;
- exact Aegis authority evidence and a human publication gate;
- private candidate freeze and destruction of designer mutation authority; and
- Vellum-owned proposal, all-or-none logical publication, durable operation
  receipt, `NotSent`/`OutcomeUnknown`, and exact lookup reconciliation.

These are not missing Smith features. They are different owner contracts.

## Nonclaims

This prior-art assessment does not:

- extend, weaken, patch, build or qualify Smith;
- prove current Smith tests pass, cross-file crash atomicity, rollback,
  filesystem durability, root confinement or alias safety;
- make `workspace.smith` a canonical Pantheon manifest or Vellum proposal;
- validate the current Daimon owner-seam adapter draft;
- create a Vellum operation, source edit, generated patch, publication,
  acceptance, deployment, go/no-go or rollout; or
- authorize any agent to invoke `smith build` against a source workspace.

The safe conclusion is deliberately narrow: use Smith's proven pre-commit
discipline and exact evidence, then stop. The owner-seam adapter and Vellum own
the remaining semantics without changing Smith.
