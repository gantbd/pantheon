# Daimon owner-seam projection v1 prior-art ledger

Date: 2026-11-21

## Smith order-book decision

The existing `workspace.smith` order book is useful outer scheduling prior art,
but it is not the owner-seam manifest and cannot own Vellum publication.

Exact evidence:

- `../rune/src/rust/smith/src/main.rs`, SHA-256
  `26446668027fb9ec9183223f34a964d0d09f7c5c4d9ca848fc53da5bdcd5610d`
  parses the closed `(smith NAME (craft RUNE (MATERIAL DESTINATION) ...)
  ...)` shape, validates the complete material set before output, renders and
  target-verifies all candidates in memory, rejects non-normal or duplicate
  destinations, stages all outputs, then renames them.
- `../rune/req/codegen-semantic-compatibility-decision.md`, SHA-256
  `8958d822f8d15578073c0e9a6f58f479c016b6eb807244a8b121501a652d0644`,
  explicitly retains cross-file crash atomicity and rollback after a
  commit-time filesystem race as unqualified capabilities.
- `../rune/req/codegen-semantic-baseline.md`, SHA-256
  `956bf5f2e373706e51d3c53480a48c0088ab888fc7cfabf7f0e82d88abaf18c2`,
  records the same full-set render/verify/stage behavior and nonclaim.
- `../rune/src/rust/smith/test/run_executable_target_refusal.sh`, SHA-256
  `03daa06e3389d01c8957b42d41711c72cb81a4e771263fabad2583ad69f15195`,
  exercises mixed-set refusal, staging cleanup, and successful order-book build.

Disposition:

- **Adopt** the outer order-book idea: one closed named set, validate all orders
  before preparation, reject unknown material and duplicate/unsafe
  destinations, and treat partial preparation as failure.
- **Adapt** an exact order-book digest only as optional, nonauthoritative
  prior-art evidence. It cannot affect ordering, coverage, destinations,
  authority, transformation, or disposition, and is never executed.
- **Reject** direct `smith build` as the owner-seam consumer or publisher. It
  accepts Rune/material/path orders, not obligation-to-owner-seam, Aegis,
  independent-oracle, telemetry, Vellum document, or crash-reconciliation law.
  It also stages and renames filesystem paths directly, while this design has no
  ambient path or write authority and requires Vellum ownership. Using its
  commit loop here would weaken both Smith and Vellum boundaries.

Smith remains the canonical Rune-to-controller projector. The owner-seam
adapter consumes admitted Smith lineage; it is neither a Smith target nor a
replacement compiler.

## Dendrite machine-machine evidence

The retained reconciliation at
`/tmp/dendrite-machine-machine-reconcile.sse`, SHA-256
`e4012ba283870e4f8d922e1ee98b0622cff8dc8dcc0fd96cc1d361aebdc22a45`,
classifies explicit cross-machine composition as an interaction candidate and
the existing Rune authoring/testing machines as current children. This supports
an adapter that consumes child receipts and produces a generic sealed proposal;
it does not authorize a parent saga or let source projection choose task state,
priority, settlement, acceptance, or rollout.

The canonical trigger fold still lacks several semantic-review routes, while
the dogfood trigger contains them. That is a corpus promotion gap and is not
used as authority for this design.

## Candidate manifest disposition

`design/projections/daimon-authority-refusal-fidelity-v2-owner-seam.manifest.json`,
SHA-256
`54840e216c8aa5fd2501aaf4149c7218a976b769117ef505f8a6bf7c8401bebd`,
is retained as useful source/obligation inventory only. Its ledger,
`design/evidence/daimon-authority-refusal-fidelity-v2-owner-seam-manifest-ledger.md`,
SHA-256
`f095cb3570a4a6b0284394ec9687858fb88b30ab1395e2ed556f5b04d871fa87`,
records the adversarial HOLD and corrections.

The inventory's 11 semantic rows, 36 source bindings, and reported 41/41 CODE
plus 31/31 TEST obligation coverage are inputs to a future exact manifest. They
do not yet meet the canonical schema because paths, symbols, destinations,
oracles, observations, transformation instances, Aegis truth, and Vellum owner
facts are not exact qualified identities. The three reported blockers therefore
remain real:

1. no qualified Aegis NotSent/OutcomeUnknown/Fenced owner classifier;
2. no qualified Hermes/Oculus observation sink contract; and
3. no implemented and independently qualified Pantheon/Vellum manifest
   consumer.

## Vellum owner boundary

The durable negative proof is
`design/evidence/vellum-revision-bound-change-set-owner-gap.md`, SHA-256
`9238e8aa4974c9eadf26de5c98dfaac8ac3637691c8083ba42f78ad9a35f5708`.
Current Vellum primitives cannot be composed into the required logical
owner-atomic, revision-bound, crash-reconcilable private multi-document
proposal without spanning separate owner calls.

The smallest design-only owner pair is:

- `design/runes/vellum-revision-bound-change-set-owner.machine.rune`, SHA-256
  `d860739b0e3d89708e841e3a91b94a7e999fae6f1baec09926166f0b343dade3`;
- `design/runes/vellum-revision-bound-change-set-owner-tests.machine.rune`,
  SHA-256
  `92d6b2b35e968691c958f23dc844c10d7c101e143f7aeaa4af5c1c1703e39555`.

The pair is admitted for design progression only against the independently
frozen certainty matrix
`design/evidence/vellum-change-set-operation-certainty-review-matrix.md`,
SHA-256 `bd28bd030bf19b029fb2e09c789b16bf85835748c0e5cf66ca5ba88924bc933c`.

Both are Scry-valid, Smith-compatible, and independently admitted as designs.
They remain unimplemented designs. The owner-seam adapter's Vellum success path
is categorically ineligible until this owner is projected, implemented, and
operationally qualified. Owner-atomic logical proposal/publication must never be restated as
atomic multi-document filesystem persistence; per-document persistence remains
separately reported.

