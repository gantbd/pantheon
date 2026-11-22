# Composition-root machine-machine ledger

Date: 2026-11-21

## Decision

Compose the existing Rune and Dendrite machines as separately owned children. The
`pantheon-claimed-task-composition-root` is only the missing interaction law: it
retains the pre-start Chronos worker, admits exact child-contract receipts,
invokes the claimed-task parent, absorbs its generated settlement without
reinterpretation, and drains owner authority. It is not a replacement authoring,
development, task-agent, testing, grounding, or publication monolith.

This is design evidence only. It does not establish that the current Pantheon
runtime executes the composition, that Dendrite chose the design, or that any
production projection is authorized.

## Exact corpus evidence

The configured Dendrite corpus is declared by
`../dendrite/dendrite.config.rune`, SHA-256
`fb4cad982298982faee3ca4d57b5c661779e6ddceab42d3bb9242a390f84b50d`.
Its watcher roots include `rune/fsm` and `dendrite/fsm`; its configured tools
include Rune loader, resolver, lattice checker, Smith, and fold checker.

Relevant canonical Rune/Dendrite machines inspected read-only:

| Candidate | SHA-256 | Disposition | Reason |
| --- | --- | --- | --- |
| `../rune/fsm/rune-authoring.machine.rune` | `55133d7d2a57bbabcad145174bed4582a43ca391e7cc68f48df9dcf37a5fd15a` | Adopt | Converts reviewed Rosetta/topology into a typed candidate; missing law becomes typed questions; Scry/Smith failures emit no admitted bytes; publication remains separately owned. |
| `../rune/fsm/rune-loader.machine.rune` | `c600aae9a9002eb3e6876820aadb25f5d20da708612ac0dc34c2f644de3cdd43` | Adopt | Resolves the exact transitive reference closure, rejects cycles/unresolved refs, and never returns a partial index. |
| `../rune/fsm/native-smith-admission.machine.rune` | `9f4173e4eea3fb86d503aa8c923ad12f67316eee719ece9024c45d5026a9f85b` | Adapt | Exact candidate/tool/provenance and human gates are useful for a later bounded projection tranche; its specific native-target admission journey is not runtime composition law. |
| `../rune/fsm/ensemble-generator.machine.rune` | `ce8db2b1a498e7ef025d73da839efad2abb4ed2d956ea68efa683af05e2f45d0` | Adapt | Useful for assembling stakeholder review; an ensemble verdict cannot substitute for owner receipts or executable-machine proof. |
| `../dendrite/fsm/load-session.machine.rune` | `a4890db6246979dcc67f61569ea80f6dd0d2ccb96301a7dafd6b45090dd97e23` | Adopt | Gives every load its own supervised identity and typed lifecycle; corpus availability is not silently inferred. |
| `../dendrite/fsm/corpus-reconciliation.machine.rune` | `547dd609a99c77362b78ec6b9529db0fbc0fc920c8c244df537a2a52c2cc4b29` | Adopt | Classifies bounded observations against frozen identities without mutating or semantically overclaiming the corpus. |
| `../dendrite/fsm/rune-watcher.machine.rune` | `08efd9ac8e0e68eef3fddacd1ab7dcb15263d778c77c337b5c72226d475ef652` | Adapt | Useful corpus freshness prior art, but it explicitly does not decide acceptance/publication and does not discover newly added files after bootstrap in this version. |

Two stronger dogfood candidates are visible through the live Dendrite surface
but are not canonical files in the available workspaces:

| Live candidate | Content digest | Disposition | Evidence and limit |
| --- | --- | --- | --- |
| `dogfood/rune-authoring-semantic-settlement` | `0052285882ba67006cc3ba86f56599de996b83778e7ecf60063bbd415df42f1e` | Adapt/review | Adds an explicit `semantic-settlement-reviewed` state between Scry validation and projection. Describe response `/tmp/dendrite-semantic-settlement.sse`, SHA-256 `d69adcdd66444126ff3eebbc9bf41d8b8051d51b80cde75f9901528ecdc7a97b`. Useful stronger precedent, but not canonical authority until reconciled and promoted. |
| `dogfood/rune-semantic-review-trigger` | `f211be5e83ea9baf33c17b7e68cf31750e59ee07f1757ce59973991f068d9a5b` | Adapt/review | Routes the full semantic-review cohorts missing from the canonical trigger. Query response `/tmp/dendrite-semantic-review-trigger.sse`, SHA-256 `9c972a0ad5757c0414b742f14710b1f6ac104c4ed9168f6f024abac1f48f9aef`. It explains a routing gap but cannot silently replace the canonical fold. |

The live Dendrite API does not disclose source paths for those load IDs, and no
matching source file is present in the available workspaces. Their response and
content digests are exact, but filesystem provenance cannot be independently
reconstructed here. That limitation prevents promotion or load-bearing use.

Rejected interpretations:

- Dendrite availability or an SME recommendation is not execution authority.
- A shared digest, successful load, or Smith compatibility result is not semantic
  adequacy, runtime qualification, publication, human acceptance, or rollout.
- Recursive authoring machinery cannot certify itself. Independent CODE/TEST
  machines, owner receipts, IV&V, and the accountable human gate remain separate.
- Development lifecycle machines are not runtime dependencies of the claimed-task
  composition root. Their exact results may be evidence inputs, but the root does
  not import or replay their semantics.

## Live reconciliation evidence and bypass

Request
`design/requests/machine-machine-corpus-reconciliation.json`, SHA-256
`46c170e5d886f2ad6a05f0cc72c22f6d60464eae1d8eb58fa0e22e0b56903970`,
was run against the live Dendrite corpus by the managing director. The reported
result classified:

- `rune/fsm/bounded-agent-development` as covered and active;
- `rune/fsm/rune-authoring`, `rune/fsm/task-agent-journey`,
  `rune/fsm/instrumented-tdd`, and
  `dendrite/fsm/corpus-reconciliation` as current but inactive routing gaps; and
- the explicit cross-machine composition law as an
  `interaction-candidate` / `unmapped-interaction-practice`.

The exact private SSE response is retained at
`/tmp/dendrite-machine-machine-reconcile.sse`, SHA-256
`e4012ba283870e4f8d922e1ee98b0622cff8dc8dcc0fd96cc1d361aebdc22a45`
(10,274 bytes). It is private run evidence, not a canonical corpus artifact.
Direct Dendrite MCP was a disclosed read-only fallback after Pantheon Tellus
returned typed HTTP 503 / `invalid_reply`; no mutation and no SME result were
invented. Read-only inspection of the exact registered corpus is therefore a
disclosed bypass of the failed Tellus adapter, not a claim that that adapter
worked here.

The canonical `rune/sme/triggers` fold in that response has digest
`88e4aa16f24cc451010c2c1b8a99383bc19e3ff4f155e2a482a72871c5a239fb`.
It routes `formal-methods` but returns no routes for
`reviewing-fsm-semantics`, `owner-contract-design`, or
`supervising-child-sagas`. The dogfood trigger above carries those cohorts.
This is a promotion/reconciliation gap, not evidence that the relevant FSM and
SME content is absent.

## Fold into the target mapping

The existing generic `NativeHost` supplies one useful primitive but not the
composition:

- `cli/src/native_host.rs`, SHA-256
  `c1cee41ac6848d5a39e380f5d62dfa644b7f71b7cd58f82db9d47cc4ad94e13e`,
  retains a managed Chronos worker before the host loop and projects only bounded
  status.
- `cli/src/main.rs`, SHA-256
  `c8cd99832129a4aaa7879db1e0aecfe074fc38ba56956058c4ebea843878e454`,
  starts that host but exposes no admitted parent controller, typed owner-client
  bundle, or child-compatibility gate.

Therefore the smallest missing law is the CODE/TEST pair:

- `design/runes/pantheon-claimed-task-composition-root.machine.rune`
- `design/runes/pantheon-claimed-task-composition-root-tests.machine.rune`

It composes the already admitted claimed-task parent and separately owned child
contracts. Current Aegis V1 and current Daimon refusal fidelity remain hard
runtime blockers. No generic host method, Dendrite classification, or local
compatibility result may override them.

