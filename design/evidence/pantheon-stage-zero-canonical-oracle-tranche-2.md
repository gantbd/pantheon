# Pantheon Stage-0 canonical oracle — Tranche 2 evidence

Date: 2026-11-21  
Accountable sponsor: human user  
Disposition: **bounded child qualification complete; independent semantic, schema, and security/operations review passed.** No parent transition, adoption, rollout, or production-readiness decision is implied.

## BLUF

Pantheon now has an independently implemented, resource-bounded parser and
obligation oracle for the exact Scry typed IR of the recursive-frame and
sovereign-effect machines. It does not import Rune `shared::ir`, `lexpr`,
Smith, a generated controller, Pantheon's adapter, or controller discovery.

For every generated controller state, the test probes both no selection and
every possible destination selection, materializes every successful direct
controller/adapter candidate, and compares that complete set bidirectionally
with the independent oracle. The current pair contains 21 edges. Generated
Rust state, signal, and rung enum membership is independently parsed and
compared with the Scry-derived sets, so an extra unreachable generated variant
also fails qualification.

The first implementation was blocked by independent review because it could
swallow an obligation-limit error and report `Derived`. The repaired result
propagates every derivation error, checks the 96-obligation ceiling before
allocating the next obligation, and returns a typed resource refusal with
`resource_error` and `saturation`. Five further schema/claim mismatches found
by the ensemble were repaired rather than waived.

## Frozen identities

| Artifact | SHA-256 |
|---|---|
| canonical-oracle Rune | `2ccf0a81c512678b599fd8ddcc18f6988b9239dec77218227e872b49d0ca3354` |
| canonical-oracle fresh Scry IR | `c011c5e62cd2632ca97413072ea3aa89f8be93ccef13a520992b3fd8b4b22585` |
| Scry typed-IR schema contract | `9bd17b4b0451ec43578f8e2685f5c36dd778c90086a61ab6749420c0f88531e4` |
| independent oracle parser | `e2143e79161e7f9f199b11dc074456c7c9f210654a4478d1089cc54b55bbb174` |
| canonical-oracle tests | `535b8f487833f6d00dfe729bba5945875f279835663516dbb5105a28b6800ca9` |
| Stage-0 adapter | `6d2cae53e2eeaf51291b929024068240537270f7646c994524a5506e43af0637` |
| focused oracle executable | `7c730d960acd6d5d0a2a16b28e8f815b7bdb33ffaef8b671ea1e6ff3150ab43c` |
| Scry executable | `23a89c6d1695dec0ad4d0ea46f5c7f99362978c808b99a45a3b22bbb0a0b54df` |
| Smith executable | `e7c493cf532bb6f5531fb952fba3d5c4cf857686c661555fadb6eefbc366928a` |

Exact admitted machine lineages:

| Machine | canonical Rune | fresh/check-in Scry IR | Smith Rust |
|---|---|---|---|
| recursive frame | `a7c92e73cdb8e64e62fd579df2c1f5710b12e64e49a639baf1603c8161386a91` | `faaf134af15b5cd6870001b8f6082abc2edff43d357a71237e44b6890d84671f` | `e729eabb0e9452694ba22540ece773c56f30fc6a345cbd8ce2ac57f6b6de67ed` |
| sovereign effect | `26a6208205320fe65eaefaf4c02db60d4abe639b6ac44b47e58bc7843037238a` | `6d00168e9847939bff6e9497632aa1363102271d0a1f784fbb7182c1e8262524` | `e9770c693e075322f1683f0054ad52246db6fb6209f7ea588d5a1c323ec54b08` |

Both machine sources pass `smith fmt --check`; fresh Scry output is byte-for-byte
equal to each retained fixture; Smith Rust compatibility is `complete` with
`unsupported: []`. The canonical-oracle machine has the same Scry and Smith
compatibility disposition.

Toolchain: `rustc 1.95.0 (59807616e 2026-04-14)`, aarch64 Apple Darwin,
LLVM 22.1.2.

## Executable evidence

The focused oracle executable passed 7/7 tests in 0.02 seconds. The unchanged
candidate-evaluator executable passed 8/8 regression tests in 0.00 seconds.
`cargo clippy -p pantheon --test stage_zero_canonical_oracle -- -D warnings`
passed. `git diff --check` passed.

Coverage includes:

- all 21 admitted Scry edges and every generated source-state × selection
  combination;
- exact bidirectional state, event/signal, rung, edge, ordered obligation,
  digest, destination, and generated-signal comparisons;
- terminal, choose, compelled, ineligible-selection, and duplicate-choice
  behavior;
- fixture, source, destination, event, rung, obligation-kind, expression,
  digest, missing-edge, extra-edge, terminal-edge, controller-result, and
  adapter-result mutations;
- malformed input, comments, dotted-pair syntax, NUL, malformed escapes,
  multiple forms, trailing input, and empty preconditions;
- all declared resource dimensions: 49,152-byte fixture, depth 32, 4,096
  atoms/strings, 8,192-byte decoded string, 16 states, 32 events, 32
  transitions/candidates, 16 postcondition states, and 96 derived obligations;
- distinct schema versus resource error classes and content-minimal,
  non-authoritative observations.

The two admitted fixtures are 31,664 and 31,941 bytes, leaving 17,488 and
17,211 bytes of fixture headroom respectively.

## Independent-review findings incorporated

The ensemble rejected the first implementation and identified these concrete
defects or overclaims:

1. derived obligation-limit errors were swallowed;
2. empty transition preconditions were accepted;
3. standalone `.` could enter through `rune-source` despite the dotted-pair
   prohibition;
4. empty required sections were mislabeled as resource saturation;
5. UpperCamel validation disagreed with the published ASCII rule;
6. observations exposed two counts outside the closed telemetry whitelist;
7. state/event membership and controller-edge comparison were not truly
   bidirectional;
8. cursor, depth, section, and observation arithmetic was not literally
   checked, and the string bound was tested only after appending the first
   over-limit byte.

All eight were repaired. The oracle author did not adjudicate its own result.
Three independent reviewers bound their final dispositions to the frozen FSM,
schema, parser, test, adapter, and manifest hashes:

- semantic IV&V: **PASS**, no high/critical semantic defect remains;
- typed-IR/schema stewardship: **PASS**, complete contract conformance;
- security/operations IV&V: **PASS**, no high/critical resource, authority,
  dependency, effect, or observation leakage remains.

Each reviewer independently ran the focused suite and lint or confirmed their
results. The semantic reviewer rebuilt the same source and passed 7/7 tests,
but the linked executable had a different hash. This is expected evidence that
bit-for-bit Rust/link reproducibility has not been established; the exact
source boundary and behavior are qualified, not reproducible-binary identity.

## Instrumentation

The oracle emits a bounded diagnostic observation containing exact contract
and fixture identities, closed outcome/mutation/error labels, state, edge, and
obligation counts, duration, resource-error, and saturation. It contains no
source or IR bytes, expressions, paths, generated code, evaluator evidence, or
arbitrary error prose. The observations support request/rate/error/duration and
resource/saturation analysis but grant no transition or owner authority.

Host-level RED/USE/golden-signal aggregation remains outside this child and is
not claimed complete.

## Pantheon dogfood and friction

`make qualify-rune-author-review` passed the live Pantheon-owned concern
lattice → authenticated Tellus review cohorts → exact Rune-author private
projection path. The sandboxed attempt first refused local TCP subscription and
the Mix filesystem lock; the explicitly authorized run passed, classifying the
first result as harness-environment friction rather than a product failure.

Headless Pantheon returned typed `not_sent` outcomes when observing the
retained Chronos service directory because no live owner endpoint was
available. The Makefile exposes `run` and exact-session `attach` but no bounded
`status`/service-discovery operation. This is retained as a non-critical-path
roadmap candidate in the deterministic-core friction record; no Chronos status
or priority was invented.

## Dendrite corpus reconciliation

This tranche now supplies evidence for a corpus doctrine that Tranche 1
deliberately deferred:

> Deterministic candidate evaluation is not authoritative settlement. A
> candidate carries exact lineage, source, destination, generated signal, and
> evaluated evidence identity, but only the sovereign owner may authorize,
> durably commit, re-observe owner-native truth, and issue a continuation
> receipt. Agreement among projections does not grant that authority.

The live Dendrite/Tellus/Rune-author private-projection path passes, but
Pantheon's bounded headless surface does not expose an owner-qualified Rune
corpus publication command. The doctrine is therefore retained here as a
publication proposal rather than written through raw sibling-repository or
shell authority. It must be dispositioned no later than the next QBR if an
owner-qualified publication path has not landed.

## Nonclaims and remaining work

This tranche qualifies only the two-controller non-authoritative Stage-0
candidate evaluator against admitted Scry typed IR. It does not prove that
Scry correctly interprets Rune meaning. It does not implement a sovereign host,
durable journal, owner effect, signal publication, continuation receipt,
parent compiler/supervisor parity, production composition, adoption, or
rollout.

The next compelled child is the sovereign host contract: authenticated current
position → exact candidate evaluation → Aegis/owner settlement as applicable →
durable commit → owner-native re-observation → versioned receipt. The parent
`rune-compiler-supervisor-semantic-parity` work remains open.
