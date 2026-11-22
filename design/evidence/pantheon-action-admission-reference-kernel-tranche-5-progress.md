# Tranche 5 progress — action-admission reference profile

Status: **projection-qualified; runtime owner-kernel qualification pending**.

## Executive result

Pantheon now supervises a Smith-forged action-admission reference machine and a
separate qualification machine. The direct hand-written Rust implementation was
rejected and removed. The surviving Rust files are exact private projections
returned by Pantheon's digest-pinned Rune Author → Scry → Smith → rustc path.

This is meaningful movement at the design/compiler boundary, not completion of
Tranche 5. No production action owner implements the atomic primitive yet, and
the independently authored trace manifest has not executed against a contentful
owner implementation. No production, acceptance, go/no-go, or rollout claim is
made.

## Director decision

Retain the reference-profile strategy, with Pantheon as supervisor and Smith as
the code authority. Do not restore a parallel hand-coded kernel. The next IC
work must be admitted through Pantheon and must either:

1. project the complete executable semantics through an existing Smith-admitted
   target; or
2. implement the same profile inside one real sovereign action owner, with the
   owner adapter and verification work delegated through Pantheon and reviewed
   against the reference machine.

The current bounded native Smith candidate is not a substitute: it admits only
compelled states with zero or one outgoing edge and at most 64 evidence bits,
while this owner profile has a real outcome partition. Weakening the machine to
fit that experiment is forbidden.

## Pantheon-supervised evidence

Both private transactions returned `projection_qualified`, `complete: true`,
Smith compatibility `complete`, and `unsupported: []`.

| Artifact | SHA-256 |
|---|---|
| reference Rune | `ce39148b5e5157df8d70132b90f8f063a32a98f4323c4b251c8e8de4ff996ef6` |
| reference Scry IR | `2869c1d10081f75fa0db3d32b03cf6476e0303f41ba89027ca49d5121f4d114e` |
| reference Smith Rust | `46e8b28081f2b2b93e7b26ef1cacde43ad41d711d4207be6fd94928e0846ed17` |
| qualification Rune | `638beb68a9717283be6ece1343083e73825147834acfe040763f134c58f7edf3` |
| qualification Scry IR | `1dca382658054a59972cb3babbcf05a3199e8fe984cebf323a5596b15c24a06d` |
| qualification Smith Rust | `0fb40879ffed7b3c33ea57d9f546fa33cff5c211605195fc05da5ad13fd3f12d` |
| independent trace manifest | `b83a74f82ac26cdbf8c8858db012a622696a56fde5dcabb893a8b622d073351f` |

The structured Rune Author requests are retained as reproducible private work
packets. Their canonical candidates equal Smith's canonical formatter output,
and their typed-IR identities equal the original exact Scry projections.

## Ensemble and grounding

The distributed-recovery, identity/security, and oracle/verification C&C
reviewers independently reached READY after requiring:

- total, mutually exclusive outcome precedence;
- immutable executing-profile ownership on admission, replay, and every
  observation result;
- complete prepared-operation, artifact, challenge, gate, owner, contract, and
  unwithdrawn-disposition binding;
- old-or-complete-new staged-publication crash cuts;
- an independent expected-trace manifest and required semantic mutants; and
- disabled, enabled, backpressured, and faulted observer noninterference.

Pantheon/Tellus selected network, distributed-systems, identity, security,
test-harness-engineering, and live-verification expertise. The cohort reported
`all_orthogonal=false`, so it remains advisory rather than independent proof.
The Pantheon-owned Rune Author capability review also passed after projection.

## Remaining work packets

1. **Supervisor route:** add an owner-qualified exact-source Smith projection
   preparation surface to Pantheon; do not re-author an already canonical Rune
   through a lossy or inferential path.
2. **First owner profile:** select one real action owner—Vellum durable save is
   the leading candidate—and have its owner implement the atomic
   consume-decision/admit-or-return-prior linearization without moving the
   sovereign action into Pantheon or Aegis.
3. **Independent verification:** execute every manifest trace, semantic mutant,
   crash cut, algebraic property, and telemetry-fault mode against that owner
   profile and compare it with the Smith-generated reference controller.
4. **Artifact publication:** provide Vellum's revision-bound derived-artifact
   change-set proposal and exact lookup path so buffered Smith output can land
   without shell materialization.
5. **Chronos admission:** once a live owner-qualified task mutation route is
   available, admit these work packets with explicit dependencies and priority;
   do not infer either from this evidence document.

## Nonclaims

Target verification proves the generated controllers compile and retain their
declared structural obligations. It does not prove that prose preconditions are
true, that an external evaluator is correct, that a durable registry is atomic,
that Aegis decisions are cryptographically authentic, or that a component is
ready for production. Those claims remain ineligible until the owner profile
and independent qualification execute.
