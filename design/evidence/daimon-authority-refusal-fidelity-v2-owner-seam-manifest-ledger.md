# Daimon refusal-fidelity V2 owner-seam manifest ledger

Date: 2026-11-21  
Disposition: **HOLD_FOR_CORRECTION — exact row inventory is complete, but the
manifest envelope and adapter contract are not yet canonical or executable**

## Result

The closed candidate manifest is:

- `design/projections/daimon-authority-refusal-fidelity-v2-owner-seam.manifest.json`
- SHA-256 `54840e216c8aa5fd2501aaf4149c7218a976b769117ef505f8a6bf7c8401bebd`
- schema `daimon-owner-seam-projection-manifest-v1`, version 1
- 11 rows, 36 exact current-source bindings
- exact coverage of all 41 CODE and 31 TEST Smith obligations
- zero missing, duplicate, or extra obligation digests
- zero current-source digest mismatches
- target Daimon commit `d2ae32fa940d3d26d4b541c1b96cb0969f29fa49`
  with a required clean worktree

This is a source-projection manifest only. It binds a proven child contract to
current owner seams and private generated destinations. It does not compose the
child into a task saga, choose priority, settle Chronos, publish through Agora,
or accept work. A later generic interaction may consume the versioned child
receipt; adding parent authority to that receipt is a manifest refusal.

No Rust or sibling repository file was authored or changed.

Independent adversarial review admitted the 11-row source inventory, exact
72-obligation inventory, three named capability blockers, and generic
child-composition boundary as useful design inputs. It did **not** admit the
JSON instance as an exact-target manifest. Deterministic counts and current file
hashes prove inventory integrity only; they do not prove anti-substitution,
effectful transformation, atomic Vellum ownership, or semantic admission.

## Independent review corrections required

Before the inventory can become an admissible manifest, the parent CODE/TEST
design must close all of these requirements:

1. Define a canonical closed envelope/schema governing field order, extra and
   duplicate fields, normalization, schema identity, and an anti-substitution
   digest or signature. This JSON instance is not that schema.
2. Replace ambient `source_roots` and relative filesystem paths with immutable
   Vellum document identities, exact base revisions and digests, and closed read
   and write sets.
3. Replace bare symbol strings with a pinned parser identity and qualified AST
   kind, signature, node digest, and `expected_occurrences=1`.
4. Replace path/prose destination strings with Vellum document identities,
   exact base revisions and digests, or a separately admitted new-document
   creation contract.
5. Make obligation coverage bidirectional: each obligation binds exactly one
   concrete transformation instance, and each transformation instance binds
   exact sources, read set, symbol nodes, destinations, parameters and expected
   semantic result.
6. Replace prose oracle and observation entries with separately frozen owner,
   source, fixture and result-contract identities plus closed observation
   allow-lists and noninterference contracts.
7. Require an exact qualified Aegis V2 owner receipt. External Aegis files and
   their hashes are evidence, not the missing receipt.
8. Bind a canonical V1 ledger identity, the full semantic read-set against
   TOCTOU, a hardened transformer identity and limits, exact output/patch
   digests, and a source-change-during-projection refusal law.
9. Bind an exact Vellum owner-atomic logical change-set contract with operation
   identity, prepared/committed/previously-committed/absent/outcome-unknown
   dispositions, crash lookup and no blind retry.
10. Project global refusal and mutant rules into executable TEST transitions;
    strings naming refusal classes are not mutant coverage.

Until all ten close and independent review admits the revised CODE/TEST, the
manifest remains an inventory candidate and every projection or publication is
withheld.

## Pantheon and Dendrite read-only evidence

Pantheon's real `tellus-sme-plan` command was exercised against the extant local
Dendrite endpoint using:

- request `design/requests/daimon-owner-seam-projection-v1.sme-plan.json`;
- request SHA-256
  `e12c2698925705ecbb79c8ce261605d533608993d7b22b91bc10bb67b76abe9d`;
- the canonical `rune/sme/triggers` fold and
  `pantheon/design/pantheon-concerns` lattice;
- design, external-call, access-control, test-harness, and security-test tags.

The sandboxed attempt returned typed `status=not_sent` with an operating-system
permission denial. The approved loopback retry reached the service and returned
typed `Refused(503)`. No SME plan, standing, or agreement was invented. Existing
live reconciliation remains the applicable bounded evidence: the canonical
trigger fold lacks `reviewing-fsm-semantics`, `owner-contract-design`, and
`supervising-child-sagas`, while the dogfood fold contains them. This is a
corpus promotion/reconciliation gap, not model or prompt failure and not
authority for this manifest.

## Closed schema

The manifest admits only twelve transformation names:

1. freeze literal fixtures;
2. append enum variants;
3. append wire discriminants;
4. add exhaustive mappings;
5. add connection-local state;
6. add versioned receipts;
7. add a qualified trait bound;
8. add a direct effect oracle;
9. add bounded observations;
10. add module registration;
11. bind exact lineage;
12. emit a private buffered projection.

Anything else is `unknown_transformation`. The global refusal set also closes
source and commit drift, dirty targets, missing or duplicate obligation
bindings, unknown symbols, non-exhaustive mappings, V1 byte drift, tag
collisions, generic refusal substitution, missing independent oracles,
unqualified observation sinks, protected telemetry content, parent authority in
a child receipt, required hand edits, and any publication or mutation request.

## Row ledger

| Row | Exact semantic owner | Allowed change family | Independent oracle | Compatibility/refusal guard | Status |
|---|---|---|---|---|---|
| `legacy-v1-byte-ledger` | Model/agent wire and local-daemon handshake owners | Literal fixture freeze only | Candidate-independent bytes and tag tables | Every V1 frame and tags 0–20 remain exact; V1 rejects 21–35 | Ready as design input |
| `required-capability-negotiation` | Wire transport control, daemon connection, client connection | Append kinds 9/10, connection-local state, receipt and exhaustive gate | Literal socket transcript plus direct authority/provider counters | Legacy immediate request stays V1; required V2 never downgrades | Ready as design input |
| `aegis-source-classification` | Daimon-Aegis adapter with Aegis protocol/transport evidence | Closed variants, exhaustive map, qualified transport trait, receipt | Literal Aegis/refusal/transport table | Unknown transport or missing fenced provenance fences | **Blocked** |
| `host-refusal-algebra` | Daimon host and service admission | Fifteen-variant algebra, receipt, exhaustive map | Independent ordinal construction and provider ledger | V1 host algebra unchanged and ineligible for required V2 | Ready after Aegis blocker |
| `model-protocol-wire-projection` | Model protocol, model service, model wire | Append variants/tags, exact map and receipt | Literal 15-row codec table and mixed-mode mutants | Tags 21–35 only after exact negotiation | Ready as design input |
| `agent-protocol-wire-projection` | Agent service, agent protocol, agent wire | Same ordinal/tag append and exhaustive map | Valid-model→mutant-agent first-fence family | No default `InvalidInput` or nearest legacy class | Ready as design input |
| `client-child-refusal-receipt` | Client transport and agent-command error owners | Exact decode, versioned child receipt, module wiring | Valid-agent→mutant-client first-fence family | Child has evidence only; parent policy fields refuse | Ready as design input |
| `provider-zero-independent-oracle` | Model/service provider dispatch and independent harness | Direct effect counter only | Direct provider implementation ledger | Literal zero per class and compatibility case | Ready as design input |
| `adversarial-mutant-suite` | Independent wire/provenance/recovery verification | Literal fixtures and direct effect oracle | One mutation per dimension | First boundary fences; no nearby substitution | Ready as design input |
| `bounded-operational-observation` | Local-daemon owner outbox plus qualified Hermes/Oculus sinks | Closed bounded observation and module wiring | Owner state before/after telemetry faults | Telemetry loss/forgery cannot change semantics | **Blocked** |
| `cross-seam-qualification-and-private-buffer` | Pantheon projection adapter, verifier, Vellum proposal owner | Exact lineage and private buffered packet | 41/31 digest bijection, target hashes, independent review | Any blocker, drift, hand edit, or publication request refuses | **Blocked** |

## Exact blockers

### 1. Aegis transport provenance

The current Daimon adapter receives generic
`aegis_client::ClientError<P::Error>`. The current public error shape does not by
itself prove `NotSent` versus `OutcomeUnknown`, nor does it carry durable
`Fenced`. The candidate therefore requires a separately admitted qualified
transport-classifier trait and concrete implementations. Treating generic
`Transport` as unavailable-before-send would be a semantic lie.

### 2. Hermes and Oculus owner sinks

The current target inventory has local-daemon `HealthV1`, but no exact qualified
Hermes owner-outbox or Oculus projection contract for the new closed event
schema. The instrumentation row may define bounded owner observations, but it
cannot claim delivery, queryability, or noninterference through unnamed sinks.

### 3. Manifest consumer and private Vellum buffer

No qualified `daimon-owner-seam-projection-v1` consumer exists. The manifest
cannot generate a patch by itself, and Smith's generic controller must not be
weakened or hand-wired. The missing Pantheon/Vellum adapter must verify every
source, symbol, obligation, transformation, test oracle and observation binding,
then emit a private multi-file CODE/TEST/instrumentation packet or a typed
refusal. It owns neither publication nor application.

## Adversarial mutants

Each mutant has one expected first refusal. Combining mutants is not needed to
prove the boundary.

| Mutant | Expected first refusal |
|---|---|
| Change target commit while preserving file content | `target_commit_mismatch` |
| Dirty the Daimon target before projection | `dirty_target` |
| Alter any one of 36 source bytes | `source_digest_mismatch` |
| Delete one CODE or TEST digest binding | `unbound_obligation` |
| Bind one obligation to two rows | `duplicate_obligation_binding` |
| Name a plausible but absent Rust symbol | `unknown_symbol` |
| Request free-form replacement or arbitrary patch text | `unknown_transformation` |
| Reorder any current V1 enum variant or tag | `v1_byte_drift` |
| Allocate negotiation kind 8 or a refusal tag below 21 | `tag_or_discriminant_collision` |
| Regenerate V1 golden fixtures from the candidate encoder | `missing_independent_oracle` |
| Mark the V2 capability preferred instead of required | negotiation compatibility refusal |
| Send the offer after a model or agent request | late negotiation refusal |
| Accept right version with wrong mapping digest | digest mismatch refusal |
| Retry after uncertain capability disposition | connection/operation fence |
| Map generic Aegis transport to unavailable-before-send | unqualified transport-classifier refusal |
| Map `OutcomeUnknown` to `NotSent` | source classifier refusal |
| Map durable `Fenced` to policy-denied | non-exhaustive/generic substitution refusal |
| Map an impossible accepted Aegis decision to policy-denied | invalid-reply classifier refusal |
| Omit one of fifteen host variants | `non_exhaustive_mapping` |
| Swap stale-epoch and revoked ordinals | mapping fence |
| Accept tag 27 in a V1 decoder | `v1_byte_drift` |
| Emit tag 36 as `InvalidInput` | unassigned-tag fence |
| Preserve model class but use a nearest agent legacy class | first agent boundary fence |
| Drop owner correlation at agent wire | first agent boundary fence |
| Decode exact agent class but change client next-action code | first client boundary fence |
| Add Chronos settlement or retry permission to child receipt | `parent_authority_in_child_receipt` |
| Use an emitted metric as the provider-call oracle | `missing_independent_oracle` |
| Prove aggregate zero while omitting one of fifteen rows | `unbound_obligation`/incomplete oracle |
| Emit grant, scope, policy, prompt, frame, or raw identifier | `protected_content_in_observation` |
| Let a forged Oculus success change a semantic verdict | instrumentation noninterference refusal |
| Bind Hermes or Oculus by display name without owner contract | `unqualified_observation_sink` |
| Require a human to edit generated Rust before it compiles | `generated_hand_edit_required` |
| Ask the adapter to publish, apply, merge, or change status | `publication_or_mutation_requested` |

## Deterministic validation evidence

The manifest was decoded with `jq`, every source binding was independently
rehashed from its declared root, and every obligation digest was compared to
the exact private Smith controllers. Results:

```text
rows=11
source_bindings=36
source_digest_mismatches=0
CODE expected=41 actual=41 duplicates=0 missing=0 extra=0
TEST expected=31 actual=31 duplicates=0 missing=0 extra=0
```

`git diff --check` passes for the manifest and ledger. These checks qualify the
candidate's internal closure; they do not implement the absent adapter or clear
the three blockers.

## Dendrite corpus lesson candidates

- A source-projection manifest and a cross-machine composition interaction are
  distinct: the former emits a versioned child receipt; the latter may consume
  it under its own authority.
- Exact obligation coverage is a bijection, not a confidence score. Missing and
  duplicate bindings are both refusals.
- A generic transport error cannot be refined into `NotSent` or
  `OutcomeUnknown` without owner-provided provenance.
- Independent test oracles must be structurally independent of generated maps,
  encoders, and telemetry.
- Operational observations require an exact owner sink; naming Hermes or Oculus
  is not delivery evidence.

These remain candidates. The live Dendrite request refused, so no corpus
promotion or retrieval confirmation is claimed.

## Nonclaims

- No Daimon, Aegis, Rune, Smith, Dendrite, Vellum, Hermes, or Oculus source was
  mutated.
- No Rust or patch was authored.
- No manifest consumer, projection, Vellum buffer, test execution, telemetry
  delivery, runtime qualification, publication, merge, acceptance, or rollout
  exists from this work.
- No Chronos record or status was created.

## Owner-seam design IV&V — identity drift hold

The projection director requested independent review of these identities:

```text
CODE   6f182f...
TEST   41929c...
schema e8930e...
```

Before review completed, the workspace identities became:

```text
CODE   14c9aeb8732d4f0b89383d37b899e6bac92b06c58d4c7ed1ab855ad040495238
TEST   311dc10aa0214636d14c263fde4999eb68f616fe71cdd1260875b81e5cd8c8e3
schema 1b49b8db17e90f98f95cc272beaacb01d2bb765e76730ebbe85cc89d4dada420
```

Disposition is therefore **HOLD_IDENTITY_DRIFT**. The requested artifacts
cannot be attested from different bytes. The current bytes received only a
preliminary review and must be frozen with full exact hashes before an
ADMIT/HOLD semantic verdict.

### Preliminary disposition of the ten prior corrections

1. A closed JSON envelope, RFC 8785 marker, concrete signature bytes, signer,
   key, algorithm and trust-policy identities are now represented. Residual:
   the exact signed preimage and `manifest_sha256` preimage are not stated in
   the schema or Rune, so a verifier must infer whether the signature covers
   the manifest object, the envelope excluding signature, or another form.
2. Vellum document identities, revisions, content digests and closed read/write
   sets are represented. Runtime ownership remains withheld as intended.
3. Parser identity and qualified symbol kind, signature, AST-node digest and
   exact occurrence count are represented.
4. Destination document, base revision, base digest and new-document admission
   are represented.
5. Obligation and transformation inverse sets are represented, but each
   transformation contains only `parameters_sha256`. There is no closed
   parameter payload, parameter artifact/document identity, owner, revision,
   or expected semantic-result digest. The current eleven-row inventory cannot
   therefore be translated into exact enum names, variants, tags, match arms,
   receipt fields, fixtures and observations without out-of-manifest inference.
6. Oracle source, fixture, freeze receipt and result-contract identities and
   closed observation fields/noninterference identities are represented.
7. Exact Aegis external-truth receipts are representable. No qualified current
   Aegis V2 receipt exists, so any instance remains unprojectable.
8. V1 ledger, full read-set re-observation, pinned transformer/parser/verifier,
   bounded limits, expected output digests and source-change refusal are
   represented.
9. Owner-atomic Vellum proposal and lookup/recovery algebra are represented as
   design. The owner runtime is intentionally absent and publication remains
   withheld.
10. TEST defines independent mutant families and direct-effect counters. A
    frozen fixture/result contract can mechanize them, but no instance can be
    admitted until those exact artifacts and receipts exist.

### Minimum corrections before a frozen re-review

- Add a closed transformation-parameter artifact or inline tagged parameter
  union. Bind its exact bytes, schema/profile, owner, revision/digest and every
  transformation instance. Add the independently expected semantic-result
  digest for that instance. Unsupported or unreferenced parameter fields must
  refuse.
- Define the signature and manifest digest preimages without recursion: exact
  included/excluded fields, canonical byte production, domain separator and
  verification order. Bind the signature profile itself by immutable identity.
- Freeze and supply full CODE, TEST and schema hashes only after those changes;
  source change during IV&V invalidates the review.

The source-projection boundary remains directionally preserved: the proposed
adapter creates only private Daimon CODE/TEST/instrumentation outputs and a
Vellum proposal; it contains no Chronos settlement, parent priority, retry,
orchestration or generic child-saga authority. Generic cross-machine
composition remains a separate interaction consuming explicit child receipts.
