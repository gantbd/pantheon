# Dendrite machine-machine assessment

Date: 2026-11-21

## Executive decision

Do not create an Aegis-specific meta-machine. Use
`rune/fsm/bounded-agent-development` as the accountable outer development
journey and compose separately owned authoring, verification, compiler-admission,
audit, and corpus-learning machines through exact child receipts. The Aegis V2
CODE and TEST Runes remain the domain contract and independent oracle.

The live reconciliation identifies one legitimate residual gap: generic
cross-machine child-state, receipt, refusal, and authority composition is an
`interaction-candidate`. That gap belongs in a reusable Pantheon/Moira
composition law, not in an Aegis-specific lifecycle. A digest-bound composition
manifest is sufficient for the bounded Aegis V2 design/projection tranche; a
generic executable composition machine is warranted only where the runtime must
supervise those child sagas directly.

## Live Dendrite evidence and disclosed bypass

Pantheon's shipped Tellus boundary was exercised before using the lower-level
corpus interface:

1. the sandboxed `pantheon tellus-sme-plan` call returned typed
   `NotSent(Operation not permitted)`;
2. the same read-only call with loopback permission reached the extant service
   at `127.0.0.1:64832` and returned typed `Refused(503)` with
   `complete=false`; and
3. no SME plan, role answer, or successful Tellus result was invented.

Because the Pantheon/Tellus surface refused, the assessment used Dendrite's
documented MCP interface directly and read-only. The bypass called only
`list_loads`, `describe`, `content_identity`, `query_fold`, and
`reconcile_observations`. It did not call `load`, `reload`, `unload`, corpus
publication, or any other mutation operation. The live registry reported every
artifact below `ready`; each returned live digest matched the exact workspace
bytes.

This is an explicit operational bypass of a failed presentation/adapter path,
not a claim that Tellus succeeded or that direct MCP should replace the
Pantheon-owned surface.

## Exact live artifacts and dispositions

| Live load ID | Live SHA-256 | Disposition | Aegis V2 use |
| --- | --- | --- | --- |
| `rune/fsm/bounded-agent-development` | `88833c7cfeaf56f85e943637a455460394b014e2444a50467516ee30c3553d15` | **Adopt** | Outer task journey. It already owns task and human accountability, ensemble-fit review, canonical design admission, Scry proof, fail-closed Smith projection, Vellum-owned proposal/publication reconciliation, candidate freeze, independent verification, and human acceptance. The Aegis V2 machines are child contracts, not a replacement parent. |
| `rune/fsm/rune-authoring` | `55133d7d2a57bbabcad145174bed4582a43ca391e7cc68f48df9dcf37a5fd15a` | **Adapt** | Preserve typed questions, reviewed Rosetta, deterministic lowering, Scry lineage, private Smith preparation, and zero publication authority. Add or qualify an exact-existing-canonical-source route; never reconstruct an authored Rune as a parallel JSON authority or infer missing semantics. |
| `rune/fsm/instrumented-tdd` | `d9d0592e8a1e620d92e8146964a5c5163a6b3994c5103c1e8c674aee28f72dca` | **Adopt** | Independent verification child: red oracle, implementation, instrumentation, pathway capture, validation, live verification, adversarial challenge, and finding triage. Bind `aegis-v2-owner-mapping-tests` as the independent oracle; generated CODE is never its own oracle. |
| `rune/fsm/native-smith-admission` | `9f4173e4eea3fb86d503aa8c923ad12f67316eee719ece9024c45d5026a9f85b` | **Adapt** | Treat a current admitted Smith binary/target receipt as a prerequisite. Re-enter its clean candidate, parity, provenance, transparency, and human-admission journey only when the Smith candidate or target identity changes. Repeating its arm64 native-target lifecycle inside every Aegis change would duplicate the outer journey. |
| `rune/fsm/audit-cycle` | `fc13c2e354d43c7ffbf6dec6049c44e35238a7fb9e8eff7bd4760e70604fdf33` | **Adapt** | Post-delivery recurring control: scan target/current artifacts, compare, triage, investigate, close or disclose, record, and restart. It measures and records drift; it neither implements a fix nor blocks the first bounded projection merely because a standing future cycle exists. |
| `dendrite/fsm/corpus-reconciliation` | `547dd609a99c77362b78ec6b9529db0fbc0fc920c8c244df537a2a52c2cc4b29` | **Adopt** | After every material slice, compare consequential observations with exact current machine, fold, and grounding identities before claiming corpus adequacy. Its deterministic identity/routing result never edits the corpus and explicitly leaves semantic adequacy caller-attested. |
| `../rune/req/pies-machine-reconciliation.md` | `3a450067e839277e362b7bd6bf81333309275e0bcdaf3575f76e4d9dc6fbf94c` | **Reject as executable authority; retain as prior art** | Keep its inventory, compare, keep/merge/supersede/translate/refuse, threat, test, and instrumentation discipline. It is a requirements record, not a machine. The live Dendrite reconciliation machine is the stronger current executable boundary. |

The exact Rune sources supporting the first five live IDs are under
`../rune/fsm/`; the reconciliation source is
`../dendrite/fsm/corpus-reconciliation.machine.rune`. Live
`content_identity` evidence, rather than filename similarity, establishes the
identities in the table.

## Reconciliation result

The bounded live request is
`design/requests/machine-machine-corpus-reconciliation.json`, SHA-256
`46c170e5d886f2ad6a05f0cc72c22f6d60464eae1d8eb58fa0e22e0b56903970`.
The exact private SSE response is
`/tmp/dendrite-machine-machine-reconcile.sse`, SHA-256
`e4012ba283870e4f8d922e1ee98b0622cff8dc8dcc0fd96cc1d361aebdc22a45`
(10,274 bytes).

The live Dendrite reconciliation classified:

- `rune/fsm/bounded-agent-development` as current, active, and covered;
- `rune/fsm/rune-authoring`, `rune/fsm/task-agent-journey`,
  `rune/fsm/instrumented-tdd`, and
  `dendrite/fsm/corpus-reconciliation` as current but inactive routing gaps;
  and
- the proposed cross-machine composition law as an
  `interaction-candidate` / `unmapped-interaction-practice`.

These are identity, reachability, and routing classifications over the exact
served corpus. They do not prove that the proposed composition is semantically
adequate. The request itself attests those bounded meanings, and accountable
design and human review remain separate.

## Trigger-fold promotion gap

A focused live `query_fold` comparison found a second, narrower corpus gap.
The canonical `rune/sme/triggers` fold, SHA-256
`88e4aa16f24cc451010c2c1b8a99383bc19e3ff4f155e2a482a72871c5a239fb`,
returns an empty role set for each of:

- `reviewing-fsm-semantics`;
- `owner-contract-design`; and
- `supervising-child-sagas`.

The live dogfood fold `dogfood/rune-semantic-review-trigger`, SHA-256
`f211be5e83ea9baf33c17b7e68cf31750e59ee07f1757ce59973991f068d9a5b`,
contains the intended cohorts:

| Tag | Dogfood roles |
| --- | --- |
| `reviewing-fsm-semantics` | `formal-methods`, `rigor`, `auditor`, `tester`, `architecture`, `observability`, `security`, `pdca-sdca` |
| `owner-contract-design` | `architecture`, `data`, `security` |
| `supervising-child-sagas` | `distributed-systems`, `formal-methods`, `security`, `observability`, `convergence`, `rigor` |

This is a promotion/reconciliation gap, not permission to replace the canonical
fold automatically. The dogfood rules and exact grounding identities are useful
evidence for an accountable canonical-fold review. Until that review settles,
the canonical empty route remains authoritative and must be reported honestly;
the dogfood cohort may be selected only under its separately identified
dogfood boundary.

## Generic activity-machine exclusions

Four additional live Rune machines provide useful instructional shapes but are
too weak to govern this authority/evidence pipeline and should not be composed
into its critical path:

| Machine | SHA-256 | Disposition |
| --- | --- | --- |
| `rune/fsm/develop` | `5668442dd849b6448a9fd1abe7ed66ec4d4bd82a18fd8cbcff52a8a769bd4c26` | Retain as a generic requirements-to-validation teaching/activity frame. Reject it as the Aegis delivery parent because it lacks exact sovereign owners, typed uncertainty, immutable lineage, publication separation, IV&V, and human acceptance law. |
| `rune/fsm/gap-analysis` | `c45c138b4fb7e367f3b9ada9d46abb6227f7cbf0fb5af6b68e7b9d53e7e706d3` | Retain for bounded discovery and action planning. It may produce candidate work, but it cannot admit authority, a projection, a workspace mutation, or completion evidence. |
| `rune/fsm/convergence` | `93fe1674028a18a8ac9904130a1d78084f2f3a52d19db89214485a7c26912a17` | Retain for facilitated perspective synthesis. Its consensus-seeking result cannot replace stakeholder equity, owner receipts, dissent, machine proof, or sponsor authority. |
| `rune/fsm/refinement` | `15bef05a01855b8e86ca27fa04c73da320ed99151bac0bf33f947234e4c1d7f8` | Retain for criteria-driven local improvement after a governing contract exists. It cannot reopen or weaken the Aegis owner law, select authority, or substitute for the exact CODE/TEST and bounded-agent-development machines. |

These exclusions prevent attractive generic workflow language from flattening
the stronger domain and owner semantics already present in
`bounded-agent-development`, the Aegis V2 pair, and their exact child contracts.

## Composition recommendation

For the Aegis V2 tranche, bind one composition manifest to:

1. the exact Chronos task/attempt and accountable sponsor;
2. the admitted `bounded-agent-development` parent identity;
3. the Aegis V2 CODE and TEST Rune source and Scry IR identities;
4. the relevant `rune-authoring` result or typed exact-source capability
   refusal;
5. the current admitted Smith candidate/target receipt;
6. the selected `instrumented-tdd` state and independent oracle receipt;
7. the Vellum proposal/publication identity and frozen candidate identity;
8. the Dendrite reconciliation request/result identities; and
9. later `audit-cycle` findings as separately owned follow-on evidence.

Child success, refusal, inconclusive evidence, and outcome uncertainty must
remain typed and owner-attributable. A parent may consume a qualified receipt;
it may not reinterpret child refusal as success, flatten uncertainty, inherit
the child's authority, or replay the child's effect.

If a manifest cannot express the needed runtime supervision, evolve the generic
Pantheon/Moira machine-machine composition law identified by Dendrite. Do not
fork the same law into Aegis, Daimon, Agora, or every future component.

## Nonclaims

- No Aegis, Rune, Dendrite, Tellus, Moira, Chronos, Vellum, Smith, or Pantheon
  implementation was changed.
- No Rune corpus file, Dendrite registry entry, fold route, SME grounding, or
  owner state was created, edited, reloaded, unloaded, or published.
- The direct MCP bypass does not establish Pantheon/Tellus parity, successful
  SME routing, stakeholder equity, model independence, or an approved ensemble.
- Live registration and matching SHA-256 identities prove exact served content,
  not semantic adequacy, runtime enforcement, implementation correctness, or
  production readiness.
- Scry acceptance or Smith compatibility does not by itself admit a projection,
  workspace mutation, test pass, human acceptance, deployment, go/no-go, or
  rollout.
- `native-smith-admission` has not been re-executed for this Aegis slice; this
  assessment only identifies its proper prerequisite role.
- `instrumented-tdd`, the Aegis V2 independent test manifest, real store/socket
  crash cuts, threat tests, and observer-invariance checks have not been
  executed by this archaeology pass.
- The generic interaction candidate has been identified, not proven complete or
  implemented. Avoiding a new Aegis-specific meta-machine does not erase that
  reusable composition gap.
