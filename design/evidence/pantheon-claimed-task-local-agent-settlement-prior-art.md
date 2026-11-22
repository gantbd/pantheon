# Claimed-task local-agent settlement prior art

Status: read-only design evidence; not runtime qualification

This archaeology was bounded to invariants that materially constrain the
composition from a retained Chronos worker through Aegis, Daimon, Agora, and
back to Chronos. Pies and Engram remain archives and implementation precedent;
Rune is the canonical design source.

## Pies findings

| Source | Exact provenance | Disposition | Transfer into Pantheon |
|---|---|---|---|
| Frontend fungibility and owner verbs | `../pies/arch/adr/0103-the-frontend-is-fungible-projections-out-verbs-in.md`, SHA-256 `5aa1c56424b87d2ecbcfb88e519a5d37552c7006fb07f34c70631e6136796d3a`, lines 11 and 21-38 | Adopt, narrowed | Presentation is never owner truth; owner projections flow out and closed typed verbs flow in. Transport and UI are replaceable below the vocabulary. Pantheon therefore composes owner clients and receipts rather than mutating component state or treating Agora/TUI state as Chronos truth. |
| Traceable projection and exact invalidation | `../pies/arch/adr/0220-projections-are-lossy-but-traceable-the-rosetta-is-a-cacheable-trace-valid-while-the-source-is-unchanged.md`, SHA-256 `fe42650d16682737991123713081ac00cccf010bd8c3b76d8acc0178dfbdb30e`, lines 15-26 and 30-38 | Adopt | Every derived artifact or cached review must bind canonical source identity. Any source change invalidates the derived evidence loudly; no partial or probable cache validity. This supports exact receipt/source hashes and forbids stale author packets. |
| Smith remains a projector | `../pies/arch/adr/0261-smith-stays-pure-projector-realm-gt-play-is-runtime-for-projected-runes-scry-vectors-toward-operator-plan-the-toolchains-single-responsibility-invariant.md`, SHA-256 `47286a883fc336a33260bb7a4d767b31587f53a60b5bc92bc42e0d4ccdd5c4ae`, lines 15-50 and 52-70 | Adopt the invariant; reject its project-specific runtime name | Smith may validate compatibility and project a proven Rune, but it does not execute the production composition. Pantheon and sovereign owners are the runtime. This tranche therefore generated no Rust. |
| Cofree-factorization theorem proposal | `../pies/arch/adr/0358-smith-functor-t6-projection-morphisms-must-factor-through-cofree-extract.md`, SHA-256 `fcfb6cdd3f5ff66e751910df7fed5680b0c6340da84ab7c4751b5f8eb7bf11d1`, status and deferrals at lines 89-100 and 127-149 | Reject as a load-bearing production premise | The document explicitly defers its runtime prover and production promotion. It is inspirational for future projection proofs, but cannot qualify this composition or substitute for present Scry/Smith and owner receipts. |

The Pies rule “ordered verb log is canonical” is not transferred literally.
For Pantheon, each sovereign owner retains its own durable truth; Hermes is an
event bus and evidence carrier, not a universal semantic log that can overrule
Chronos, Aegis, Daimon, or Agora.

## Engram findings

| Source | Exact provenance | Disposition | Transfer into Pantheon |
|---|---|---|---|
| One work cube, many lossy lenses | `../engram/docs/architecture/projection-lens.md`, SHA-256 `1e04246c356a42c84d99bf64700c3b1bacf7cfb2734c12b0d29f729349787e45`, lines 9-18 | Adopt | Agenda, dashboard, board, and other surfaces must project the same owner facts rather than maintain parallel status. A Moira approval-agenda claim therefore requires an owner receipt; otherwise the machine reports presentation debt. |
| Pure projection, one engine, stateless receivers | `../engram/apps/engram/lib/engram/projection.ex`, SHA-256 `3cef329c923559884917da521177a9dc1f95ed6ca2c7e0740e7e95013fc19a34`, lines 1-8 | Adopt | Oculus/UI projections remain pure consumers. Their failure, loss, delay, or duplication cannot change admission, effect, or settlement truth. |
| Unresolved edges remain explicit ghosts | same source, lines 60-84; tests in `../engram/apps/engram/test/engram/projection_test.exs`, SHA-256 `535c0b8bd01be5c219e120c8e06029c4735819eb4dba8cd09b786a98d0ae3889`, lines 4-26 | Adopt semantically | Missing cross-owner evidence is retained as an explicit unresolved edge rather than dropped or rebound to a similar object. The Pantheon machine refuses stale, evicted, ambiguous, or substituted joins and names the responsible owner edge. |

Engram's graph grouping and visual layout details are not transferred. They are
presentation choices, not authority or settlement law.

## Resulting design constraints

The canonical CODE and TEST Runes incorporate the archive findings as follows:

1. Owner projections are read-only facts; typed owner verbs are the only effect
   path.
2. Every cross-owner join binds exact source and receipt identities; missing
   evidence stays visible and cannot be guessed.
3. Smith compatibility is evidence, not execution or rollout authority.
4. Hermes and Oculus are non-controlling evidence projections.
5. Human-facing board and agenda surfaces are projections of Chronos/Moira owner
   facts, never parallel status stores.
6. Archive agreement does not qualify current Aegis V1, current Daimon refusal
   mappings, production Rust, runtime availability, human acceptance, Done, or
   rollout.

## Friction and backlog candidates

- Pantheon Rune-author accepts structured topology but cannot encode canonical
  `ref depends-on` or `epistemic-tier`; exact-source authoring remains an owner
  route gap. A mechanically derived request is diagnostic scaffolding only.
- The running Tellus/Dendrite request for this design returned typed
  `invalid_reply`; no SME verdict was invented.
- Current Aegis V1 lacks the lease/close/resource-bound evidence required by the
  parent Rune, and current Daimon mappings collapse required refusal classes.
- No sovereign Oculus publication claim is permitted until its owner runtime is
  available and independently observed.
- Chronos task state was not mutated because no retained trusted-worker claim
  route was available to this design worker.
