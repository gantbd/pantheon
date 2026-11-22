# Managing Director operating-model prior-art record

This is a bounded, read-only archaeology record for the canonical Managing
Director operating-model Rune. Pies and Engram remain historical evidence, not
current authority. The active machine remains Pantheon-owned.

## Exact sources and adopted lessons

- `../pies/arch/sketch/0036-supervisor-as-thread.md`, SHA-256
  `63688cbf44beb30a0b4c2e4451b2593fcf0c4e703eb7c20d1b5a171370bbda4b`,
  lines 55-72 and 101-127: the long-running supervisor anchors context,
  dispatches one or many workers, folds their attributable results, and is not
  itself a worker. This strengthens the existing Managing Director/director
  anti-IC invariant; it does not introduce a new role.
- The same Pies source, lines 367-394: worker prose is attacker-controlled
  input; structured extraction or trust-tiering is required before folding it
  into supervisor judgment. This is already represented by immutable worker
  tuples, typed receipts, owner review, model-fit evidence, and the rule that a
  worker cannot self-accept. The archived V1 explicitly held full mitigation,
  so Pantheon does not overclaim that prompt delimiting alone solves it.
- `../pies/lang/rune/rune.md`, SHA-256
  `f44917c3c88c410e293d201fe7690db5f1719fd9420ebca6805725d4bc04cfdd`,
  lines 115-137: human-only gates remain role-typed, effects are FSM
  correctness, and child capability must attenuate under the supervisor
  lattice. This directly supports nonportable least-authority delegation and
  the rule that direct Andon voice grants no tools or decision authority.
- `../pies/arch/sketch/0434-auxiliary-observability-tier-discipline.md`,
  SHA-256
  `91f51b7e968628c1f7fe259c18c51c4333eadd38434227b2a20b926a8153bebb`,
  lines 11-32 and 103-118: primary owner evidence and auxiliary projections are
  distinct tiers. Pantheon adopts only the structural lesson: owner receipt or
  transactional outbox is semantic evidence; Hermes/Oculus export is an
  auxiliary projection whose failure becomes typed instrumentation debt and
  cannot change authority or work outcome.
- `../engram/COMPONENT_ARCHITECTURE.md`, SHA-256
  `8dba61455f64bafd9e699d2f1c12064e983f2037c3df14ebb556287ee87b1677`,
  lines 145-162, 182-189, and 282-291: evidence joins cannot turn uncertainty
  into success; capability only attenuates; matching replay observes prior
  truth; prompts carry no authority; cross-component work is a saga of
  attributable receipts; unknown outcomes stay fenced. These are preserved in
  Andon, worker recovery, authority recovery, and human-gate semantics.
- `../engram/axioms/quantum.md`, SHA-256
  `a8f27dd1c8ecb628b193c154acda8122cb08eb0141a5d532a4ccf1ecf0118581`,
  lines 3-23: holofractal uniformity is a designed structural discipline, while
  literal thermodynamic/fractal claims and unproved categorical language remain
  conjecture. The machine now states that nonclaim explicitly.

## Dendrite/Tellus evidence

Pantheon's authenticated `tellus-sme-plan` path was exercised against the two
workspace-local endpoints found for this run. The first returned typed
`Refused(401)` (stale credential); the second returned typed `OutcomeUnknown`
with `WouldBlock`. No SME result was invented or incorporated. Independent
Aegis and Daimon director evidence already established a design-review roster
covering network, distributed-systems, identity, security,
test-harness-engineering, and live-verification with
`all_orthogonal=false`; it remains advisory-only.

## Non-adoptions and follow-ons

- No archived implementation, prompt, naming scheme, or thermodynamic analogy
  became current Pantheon authority.
- Pies' explicit worker-output injection hold is useful security follow-on work,
  but expanding it here would displace the operating-model critical path. It
  should be captured in Chronos as structured worker-result/quarantine policy.
- The typed Tellus refusal/outcome-unknown results are operational friction:
  service credential rotation and bounded read-only re-observation need a
  Chronos follow-on. They do not weaken or block Scry proof of the machine.
