# Claimed-task composition design evidence

Date: 2026-11-21

Disposition: **READY for design/composition progression; NOT READY for runtime
activation, production projection, publication, acceptance, or rollout.**

## Result

The minimal production-composition design is now represented by canonical CODE
and TEST machines. The parent retains the full operational saga; the root adds
only pre-start authority custody, typed owner-client composition, exact child
compatibility, generated child-result absorption, and symmetric drain.

The current generic host cannot execute this admitted composition. It retains a
Chronos worker, but it has no private parent controller, typed owner-client
bundle, compatibility gate, or public/internal method that drives the parent
claim/admission/dispatch/publication/settlement sequence. The new composition
root is therefore a target mapping, not a claim about current runtime behavior.

## Canonical machines and deterministic proof

| Artifact | Source SHA-256 | Scry IR SHA-256 | Smith Rust compatibility |
| --- | --- | --- | --- |
| `design/runes/pantheon-claimed-task-local-agent-settlement.machine.rune` | `68c973089468baf69cb7bb41594dbb8c0208be60449fe001541b19ab90508878` | `521ce1dbfdfe82b4861942795f499c8772ab6db875569d17dfb92f75dba481bd` | `complete`, `unsupported=[]`; response SHA-256 `76005f29d53e98f55e2c73159b8ffab4fe4efd90291b0a20370df93831d0596b` |
| `design/runes/pantheon-claimed-task-local-agent-settlement-tests.machine.rune` | `6e5824b881e5669fcfed1eb02706d86ad9a0e5867a97de1197ede89146e2f4bd` | `d326f9886d8e0d944b5875ac361cb4ae63e4f2bcd6a792530617e10a584daf34` | `complete`, `unsupported=[]`; response SHA-256 `b2a151ae61dac82637339fba66cef7096aabf2cd7d8dc62ca1421d8c8778be1c` |
| `design/runes/pantheon-claimed-task-composition-root.machine.rune` | `31a2854baab344505ddaddf94f2ae27b4d1a5ea8684880d873122482876d6b63` | `2bb4ae058343c5a8df03d76e39f8f952460df22b670a2995d786334c171a6119` | `complete`, `unsupported=[]`; response SHA-256 `3879fcfa04a96296ab3310601e629f083cdbe84780ce4ca1cb09c3922108458b` |
| `design/runes/pantheon-claimed-task-composition-root-tests.machine.rune` | `658a8ee68ea7ea916babc8fc9ccb5376298c37fe72b0f64319768c12edb4c35f` | `d94c05351711ea59c2c79238b6438c12dd6a4ab9969019ab5a1bd952a16fb180` | `complete`, `unsupported=[]`; response SHA-256 `4a2707060d4c4536e855c4038b7552ed2c7a7b661f311fc38defaebf3c890bac` |

Tool identities:

- Scry SHA-256
  `23a89c6d1695dec0ad4d0ea46f5c7f99362978c808b99a45a3b22bbb0a0b54df`
- Smith SHA-256
  `e7c493cf532bb6f5531fb952fba3d5c4cf857686c661555fadb6eefbc366928a`

Commands used:

```text
../rune/bin/smith fmt <each canonical machine>
../rune/bin/scry <machine> > <private /tmp IR>
../rune/bin/smith compatibility --target rust --scry ../rune/bin/scry <machine>
```

Formatting changed only the two newly authored composition-root files. All four
Scry invocations passed. Compatibility was read-only; Smith did not emit or
materialize production Rust.

An adversarial lifecycle pass also closed three target-mapping holes before the
final hashes above were bound: definite owner-client startup refusal after
worker retention now drains instead of abandoning authority; uncertain startup
fences instead of blind rollback; and an idle eligible or definitively settled
root can drain. A long-running root may rearm after durable result handoff, but
Andon additionally requires an accountable release receipt and prior operations
can never be redispatched.

## Child law and review gates

The parent and composition-root CODE/TEST pairs now require exact qualified
lineage for both:

- `aegis-v2-owner-mapping` / tests, source identities
  `b54aecead1782b7e9a212d1e01b10e462cec7487b3c00fe4604a29725d1ea667`
  and
  `7f9598094da712e87e326011dfe944c20429c1bcb5e80c99123567b15bf8fa83`;
- `daimon-authority-refusal-fidelity-v2-target` / tests, source identities
  `c7a6fb381e16ef287d1e78750a6fc946c78dd9a71e441850de5341c290fc4330`
  and
  `87c4053c2ed8301e1f3465f9cc1367ee4948413e6b0a67d0e1f298f6a0ffa1c9`.

Review outcomes:

- Aegis independent re-review: **READY at design/composition-contract layer**;
  no remaining lease/close composition blocker. Runtime/application readiness,
  crash cuts, projection, and activation remain withheld.
- Daimon V2 independent adversarial re-review: **ADMIT for design progression**
  after adding model-to-agent and agent-to-client semantic-fence transitions
  and independent mutants. Runtime, implementation, and rollout remain
  unclaimed.
- Earlier refusal-fidelity and Moira review admitted the parent for design
  progression after its bootstrap, identity, heartbeat, Andon, agenda, Agora,
  and current-runtime-ineligibility gaps were corrected. The exact review trail
  is retained in
  `design/evidence/trusted-worker-task-agent-refusal-review.md`.

## Pantheon Rune-author result

Pantheon was asked to preserve the four exact canonical sources rather than
reconstruct a weaker subset:

- request:
  `design/requests/pantheon-claimed-task-composition-exact-source.rune-author.json`,
  SHA-256
  `25718772364c54f2b4ec72dc751ed47b3eec31167753b652bd884d693892fcf0`;
- exact response:
  `design/evidence/pantheon-claimed-task-composition-rune-author-response.json`,
  SHA-256
  `7d17d5d97618d3856ac11400223e361a3d31864a37cd9e11c27ee7df09cfb2a9`.

The owner returned typed `refused`, `complete=false`, state
`author_refusal_returned`, path `$.exact_sources`, reason `unknown field`, with
one request, zero adapter errors, and no Oculus publication. This is the honest
result: `rune.author.v1` still cannot preserve exact existing source,
structural refs, or `epistemic-tier`. The older structured request files under
`design/requests/pantheon-claimed-task-local-agent-settlement*.rune-author.json`
are diagnostic representable-subset probes and are superseded for canonical
qualification by this exact-source refusal plus direct Scry/compatibility
evidence.

## Dendrite machine-machine finding

The adoption and rejection ledger is
`design/evidence/pantheon-composition-root-machine-machine-ledger.md`, SHA-256
`b23c331bbbef8d494d2f785505d1cdbf38e5054474abf0080c413b8bfd99ac5b`.
The live reconciliation proves the useful existing authoring, development,
task-agent, testing, and reconciliation machines are separate children. It
classifies only the cross-machine receipt/refusal/authority interaction as
missing. The composition root fills that interaction instead of replacing the
children.

The same live evidence exposed a canonical trigger-routing gap and stronger
dogfood candidates. Those candidates remain adapt/review inputs because their
source paths are not disclosed or reconstructable from the available
workspaces; they are not silently promoted.

## Current blockers and nonclaims

1. Current Aegis V1 is categorically ineligible; the V2 owner mapping is a
   design, not a qualified deployed owner.
2. Current Daimon runtime collapses refusal meaning; the admitted V2 target is
   not implemented or deployed.
3. `NativeHost` has custody but no admitted composer/controller implementation.
4. Pantheon Rune-author has no exact-existing-source input, so the canonical
   machines cannot yet traverse that owner boundary losslessly.
5. The Tellus adapter returned typed HTTP 503 / `invalid_reply`; direct
   read-only Dendrite MCP was a disclosed fallback.
6. No Vellum change set was proposed because there is no generated artifact to
   publish and no admitted exact-source route. No canonical or derived artifact
   was mutated after IV&V.
7. No Chronos status was forged. Discovered routing, publication, runtime, and
   qualification gaps are evidence candidates until the Chronos owner accepts
   them.
8. No provider call, task mutation, Agora publication, production code
   generation, runtime activation, human acceptance, go/no-go, or rollout
   occurred in this tranche.

