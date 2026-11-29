# Dendrite perspective capability audit — 2026-11-28

## Scope and authority

This is a read-only audit of the current isolated Dendrite owner at
`http://127.0.0.1:4501/mcp` and its canonical Rune corpus. It records advertised
capability and exact current content identities; it does not select an ensemble,
grant authority, mutate the corpus, or claim that a named body was consumed.

The canonical invocation path is:

1. `bootstrap` for the consumer-neutral operating loop and boundary;
2. `list_loads` to establish a ready `load_id`;
3. `content_identity` to retain its exact SHA-256 provenance;
4. `describe` or `query_surface` at caller-selected `ambient`, `activated`, or
   `reference` depth;
5. `list_fold_rules` and `query_fold` when selection must follow authored
   context tags; and
6. `reconcile_observations` after consequential use.

`tellus.sme-plan.v1` composes the existing fold, exact surfaces, content
identities, and orthogonality lattice. Its output is advisory evidence, not
stakeholder equity, independence, approval, authority, or proof.

## Current advertised perspectives

| Need | Exact current perspective | Current identity | Authored routing | Audit disposition |
|---|---|---|---|---|
| Workspace history, archaeology, and internal prior art | `rune/sme/historian` | `sha256:2f6aa9894a0b3a9efaa26441cabce4d6edb5f623191de5661f7cdd2aa06ed75c` | `evaluating-prior-art`, `reviewing-implementation-history` | Explicitly supported. The body distinguishes primary records, chronology, supersession, fact, interpretation, and honest absence. |
| Divergent idea generation and inspiration | `rune/sme/creativity` | `sha256:3ffa26ca05c3696d985c1b7982b3297846e1efebb406d536643f7c3ad64e70c4` | `creative-exploration` | Explicitly supported. The body separates bounded divergence from convergence and preserves minority options. |
| Strategy and commitment | `rune/sme/strategy` | `sha256:e83981178e27d563e136cdb7eed3a9f04887a4af68d94f5625bf3c43c563e16a` | `strategy-decision` | Explicitly supported for direction, tradeoffs, foreclosed alternatives, and feedback-driven revision. |
| Foresight and moving-premise review | `rune/sme/vision` | `sha256:28e4d9e2723da5819ca930ec49870ce3e1312755526ee0230e3a048d8f80c63d` | none in the current `rune/sme/triggers` fold | The perspective is ready and directly retrievable, but automatic context-tag routing is absent. |
| Emerging technology and standards maturity | `rune/sme/trend-analysis` | `sha256:cbfa4fbb1baf5a43a6421e4603169782ee4ef9cf94109146d1ed0316ef727fa2` | none in the current `rune/sme/triggers` fold | The perspective is ready and directly retrievable, but automatic context-tag routing is absent. It distinguishes adopt-now, watch, and not-relevant. |
| External prior art, current primary sources, standards, and comparable approaches | `rune/sme/researcher` | `sha256:eaf81a059b79cadc2dc7522fdfddbf020a4f7fb93732093c18f809d08e4f3984` | `evaluating-prior-art`, `grounding-ambient-sme` | Explicitly supported as a multi-source systematic search using current primary documentation, standards, papers, and source code, with disconfirming evidence and honest negative findings. |
| Grounded SME retrieval | `query_fold` + `query_surface`/`describe`, or bounded `tellus.sme-plan.v1` | exact fold, grounding, surface, and lattice digests are returned | authored tags from `list_fold_rules`; no aliases | Explicitly supported. The live Stage0 request for `access-control-decision` returned a complete/current identity-and-security ensemble with orthogonality and sufficient-role evidence. |

## Missing or ambiguous modes

- There is no single advertised `state-of-the-art` or `comparable-systems`
  perspective. `researcher` covers the rigorous survey method and current
  primary sources; `trend-analysis` covers maturity. Treating their combination
  as a named mode would be a consumer choice, not an existing Dendrite alias.
- `vision` and `trend-analysis` are ready corpus bodies but are not selected by
  the current fold. Direct retrieval is available; automatic activation is a
  routing gap.
- `search_narrative` is explicitly documented as a stub. It must not be used to
  claim whole-corpus survey capability.
- Dendrite returns grounding and provenance; it does not perform web research,
  inspect repository history, choose the right ensemble, or establish semantic
  adequacy for the consumer.

## Live Stage0 correction

The original successor request selected identity, security, test-harness, and
live-verification roles. Each fold and surface resolved, but the current Axon
concern lattice refused an unregistered
`(test-environment, synchronization-and-lifecycle)` pair. The aggregate 503 was
therefore a truthful fail-closed composition result, not an unavailable
Dendrite service.

The bounded ignition request now uses only `access-control-decision`; the
existing lattice proves `rune:identity` and `rune:security` orthogonal and
sufficient. Broader lattice coverage remains non-critical-path corpus debt.
