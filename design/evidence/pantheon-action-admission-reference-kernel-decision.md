# Action-admission reference-kernel decision

## Decision

Pantheon will first qualify a bounded, effect-free action-admission reference
kernel. The kernel is executable conformance evidence for an owner profile; it
is not a production action owner, authority owner, durable store, or generic
effects framework. A production component qualifies only when its sovereign
action owner implements the same atomic semantics itself or demonstrates an
owner-qualified transaction with equivalent semantics.

The reference kernel admits one exact operation by atomically consuming one
operation-bound inert authority decision, or returns the exact prior admission.
It revalidates the current authority facts before a new admission, preserves
prior truth after later revocation, rejects identity or byte substitution, and
supports exact recovery as present, absent-and-unconsumed, contract violation,
or temporarily unavailable. It performs no sovereign action.

Outcome precedence is part of the contract: immutable executing-profile
ownership is checked first; owner-qualified exact prior truth wins second; any
other definitive structural, identity, consumption, capacity, revision, owner,
or available authority mismatch refuses next; only an otherwise valid request
with one or more unavailable current authority facts may pend; a new admission
is last. The authority binding covers the complete versioned prepared-operation
context, including artifact lineage, challenge, named authority, human-gate and
admission owners, their contracts, explicitly unwithdrawn disposition, and the
decision contract—not a caller-selected field subset. The executing profile
must itself be the named admission owner for new admission, replay, presence,
absence, contract-violation, and unavailable-observation results.

## Precedent and observed gap

- Aegis issues and retains scoped session-local decisions, but the retained
  decision is not consumed atomically with a sovereign owner's action admission
  and is not currently bound to the owner's operation identity and canonical
  bytes.
- Vellum and Daimon have useful operation identity, replay, and recovery
  machinery, but authorization and owner admission remain separate calls.
- The canonical sovereign-effect Rune forbids composing those separate calls
  into pseudo-atomicity. The action owner must own the linearization point.

## Options considered

### Extend Aegis to admit sovereign actions

Pros: one central revocation and decision-consumption service; fewer immediate
component changes.

Cons: Aegis would impersonate Vellum, Daimon, and other action owners; it cannot
atomically commit their operation registries without a distributed transaction;
centralization expands blast radius and recreates the owner-boundary leak.

Disposition: rejected.

### Implement the profile directly in the first production action owner

Pros: correct ownership and a direct path to production value.

Cons: without a small executable oracle, component persistence, protocol, and
business behavior obscure the invariant and make semantic drift more expensive
to diagnose.

Disposition: required next, after the reference profile qualifies.

### Qualify a Pantheon reference kernel, then require owner profiles

Pros: cheapest executable proof; backend-invariant test oracle; makes the
linearization, replay, recovery, and refusal law independently reviewable;
avoids changing any component before the law is stable.

Cons: it is not operational functionality and cannot prove persistence,
cryptographic authenticity, availability, or integration correctness.

Disposition: recommended and selected.

## Ownership and nonclaims

The kernel's fixture identities and authority facts are opaque values. They do
not prescribe UUIDs, strings, signatures, clocks, policy formats, or component
protocols. A production profile must authenticate and observe those facts
through its actual owners. The reference kernel does not grant authority,
perform an action, persist data, settle a Chronos task, satisfy a human gate,
or authorize rollout. Its in-memory atomic step is a semantic oracle only. Its
qualification uses an independently authored expected-trace manifest, required
semantic mutants, staged-publication crash cuts, and faulted instrumentation;
generated controller agreement alone is insufficient.

## First production follow-on

After qualification, select one existing owner operation whose registry already
has exact replay and recovery semantics. The owner—not Pantheon and not Aegis—
must add the decision-consumption/admission linearization point. Vellum durable
save is the current leading candidate, subject to owner and security review.
