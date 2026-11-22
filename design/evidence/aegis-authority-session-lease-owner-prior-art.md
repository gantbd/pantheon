# Aegis authority-session lease owner prior-art record

This is a bounded, read-only archaeology record for the Aegis lease-owner Rune.
Pies and Engram remain historical evidence, not current authority. The canonical
contract is Pantheon-owned Rune source.

## Adopted lessons

- `../engram/COMPONENT_ARCHITECTURE.md`, SHA-256
  `8dba61455f64bafd9e699d2f1c12064e983f2037c3df14ebb556287ee87b1677`,
  lines 144-189: a component owns closed command and refusal algebras; evidence
  joins cannot turn uncertainty into success; capability only attenuates;
  protocol envelopes carry version, invocation, correlation, principal
  reference, version witness, deadline, budget, scope, and safe trace context;
  matching replay observes prior truth while changed input conflicts. The Rune
  adopts these as exact compatibility, identity, budget, refusal, and replay
  laws rather than as a universal shared protocol.
- The same Engram source, lines 282-291 and 367-387: cross-component work is a
  saga of attributable owner receipts; unknown outcomes remain fenced; readiness
  evidence includes compatibility, recovery, STRIDE/LINDDUN, RED/USE/golden
  signals, budgets, identity rules, nonclaims, properties, faults, replay, and
  golden fixtures. These become qualification requirements. Hermes delivery is
  not promoted into Aegis authority.
- `../engram/TODO.md`, SHA-256
  `4be36739f83f479b2dd377f4921da3cab6cc0580b4c463f29d18480e2fced30e`,
  lines 14-19: `{incarnation, seq}` detects restart, regression, and gaps without
  pretending to prevent all loss. The Rune transfers the stronger identity
  shape: authority incarnation plus session generation plus contract version
  must prevent raw-handle reuse from colliding. The archived poll-ladder and
  FileActor implementation are not adopted.
- `../pies/arch/adr/0161-effect-bounds-compose-and-attenuate-sig-subset-bound-is-completeness-bounds-pervade-the-supervisor-lattice-and-the-acp.md`,
  SHA-256
  `a5d07bf7aae45e26af594414f1f23afaafe9b6544aacdb4b79ff359572011645`,
  lines 9-46: authority must attenuate under composition and delegation; a child
  cannot amplify its parent's capability. The Rune applies this to exact
  no-widening grant scope and treats every session grant as nonportable.
- `../pies/arch/spec/tool/toolchain.threat.md`, SHA-256
  `b9b661e6f7cdc4f9c01bda3e1c6e80c74deb1bfc5c0511b009c04a096656c841`,
  lines 82-100: proof tooling itself has lexical, path, substitution, resource,
  and supply-chain threats even where structural proofs are sound. The test Rune
  therefore binds exact Rune/Scry/Smith lineage and retains toolchain hardening
  as an explicit nonclaim; a successful Scry run is not runtime security proof.
- `../pies/arch/adr/0222-sessions-are-the-thread-the-svid-is-the-identity-agents-are-turn-fresh-and-inherit-the-session-svid.md`,
  SHA-256
  `d3559a92891ec08e99904591bd7d1234d240e4b5e79f43dcc300de13f1eb4f87`,
  lines 13-36: durable routing identity belongs to the session rather than an
  ephemeral worker process. Aegis adopts only the separation of session identity
  from process identity. It does not adopt Pies' JWT-SVID shape, issuer, agent
  inheritance, or claim that a signed identity document itself grants authority.
- `../engram/apps/engram/lib/engram/folder_trust.ex`, SHA-256
  `b64b442efeec1bdd55a21a751abce3457ddbabba293c83eb8e955a555671b30a`,
  lines 3-31 and 65-93: an untrusted input cannot modify the registry that grants
  its own trust, and malformed registry state decodes to no authority. The Rune
  transfers the no-self-authorize and total fail-closed decode laws; it rejects
  Engram's path registry and JSON representation as Aegis semantics.
- `../engram/apps/engram/lib/engram/observation.ex`, SHA-256
  `b9c85a0d5b559266d85ec7d2449b4bb3a08a0b52b58ba8003dacf85f6b5001a3`,
  lines 3-12, 23-40, and 46-110: derived observations remain projections unless
  explicitly promoted, and externally decoded kinds use a closed vocabulary with
  a total fallback rather than minting atoms. Aegis transfers closed refusal and
  observation vocabularies plus the rule that a diagnostic cannot become owner
  truth. It does not adopt Engram's content hashes, severity policy, or storage
  lifecycle.

## Rejected transfers

- No archived implementation, adapter, handle format, prompt, deployment value,
  or retry policy becomes current Aegis authority.
- Engram's `FileActor` incarnation sequence is evidence for an identity pattern,
  not a direct session protocol. Aegis still owns its identity algebra and must
  qualify collision resistance and restart behavior.
- Pies' substrate-identity-chain and bilateral federation audits were reviewed
  but not adopted: their projection/federation identities solve different
  domains, and importing their categorical or byte-identical bilateral laws
  would add metaphor and coordination policy without strengthening the bounded
  Aegis lease invariant.
- Pies' effect-bound theorem does not itself prove runtime enforcement. The Rune
  requires both static no-widening design and runtime owner tests.
- Hermes or Oculus availability cannot determine session, grant, decision, or
  close truth. Projection failure is typed delivery debt only.
- Holofractal, categorical, and thermodynamic analogies are not evidence and do
  not appear in the owner contract.

## Dendrite and Pantheon evidence status

The governing tranche already exercised Pantheon's authenticated Tellus/Dendrite
path and received typed `Refused(401)` and `OutcomeUnknown(WouldBlock)` results;
no SME output was invented. This slice preserves the already established
identity, security, distributed-systems, test-harness, and operations review
roles. A fresh Dendrite result remains desirable but unavailable until the
credential and bounded observation route is repaired.

## Chronos candidates, not owner-state mutations

- Publish Aegis lease/close compatibility facts through an owner-retained client
  route, including contract digest, authority incarnation, session generation,
  deadline, remaining request budget, close disposition, and grant destruction.
- Replace raw-handle-derived context and decision identities with nonbearer
  incarnation-aware identities and bind accepted decisions to exact resources.
- Add append-only refusal and lease wire fixtures plus transport crash-cut tests.
- Add an atomic Aegis source outbox; qualify Hermes delivery separately; do not
  claim Oculus publication until the sovereign Oculus runtime exists.
- Repair Pantheon Tellus/Dendrite credentials and bounded read-only observation.
