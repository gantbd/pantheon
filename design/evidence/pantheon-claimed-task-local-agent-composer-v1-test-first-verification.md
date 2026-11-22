# Claimed-task local-agent composer V1 TEST-first verification

Date: 2026-11-21  
Disposition: independent TEST evidence frozen for later comparison; current runtime ineligible; no CODE, admission, or rollout claim

## Basis and late pre-freeze input

The initially admitted basis was the parent settlement Rune SHA-256 `82f4f4021bf1096a3ef7b27923ff8af232c46825376beb066e6784bf5c415a37`, its TEST SHA-256 `1a1b48a54bef709c88eb0247b68e9170f1087b616b05ca16c9e7f58af886826f`, supplied DESIGN identities `3baa8d5eadbda62419dbe26ec6ac56171595f9e4045c84e447dbafd718b0cf93` and `0e384fe4b9c54c5b7f3cf0f4706cf94e961cb9d04b154dd6714eb04bd1c596f7`, and the stated live facts.

Before TEST freeze, an independently authored public-interface packet was supplied as shared basis. It was read in full and conformed to without alteration or hidden inference:

| Public artifact | SHA-256 |
|---|---|
| `ComposerWalkingSkeletonPublicInterfaceV1.json` | `67806e153d69d4c471fac0bd3c9f4f1ae0f2ed1244f916088eac89eff12e1d1c` |
| `ComposerWalkingSkeletonPublicInstrumentationV1.json` | `8f7cc0030e758d228c3ad676f434bd1aa6ba129a8f68a021b8d41c9f5aa237e9` |
| `interface-ledger.md` | `325de6c50290ca740c4c9d3a3f958b0c3d68a4b3840299a1302526e34bd577f4` |
| `freeze-manifest.json` | `8f56208e74a83384f98ad25f8cf0a3bb9beae252800736966332fc4a1ba77bd3` |

This late input corrected the TEST packet inventory to the exact 25-field `ExecutionPacketV1`, removed an invented claim operation-ID requirement, fixed publication body/framing, and replaced the draft telemetry format with the public canonical envelope.

## TEST-owned required public facts and forbidden inputs

This is verification evidence only, not a CODE-facing manifest.

Required public facts are: exact Open dependency-ready claim precondition; retained-worker `claim_and_bind` and replay evidence; Running attempt identity; private lease custody; required future typed retained-worker heartbeat and failed-settlement extensions; exact 25-field packet and canonical framing; qualified Hestia observation as nonauthority; separate Aegis request/decision evidence joins; typed Daimon Execute/Inspect/result families with one Execute, empty tools and zero tool-call budget; fixed 31-byte Agora publication plus matching Accepted observation; Complete only after accepted publication; typed Fail for definitive noncompletion; FenceUncertain for uncertainty; owner-issued correlations; canonical content-free instrumentation; human acceptance and rollout outside the machine.

Forbidden TEST inputs are composer CODE source/IR/controller/generated output or prior CODE review; caller executable/config/environment/path/endpoints; subprocess or new-process commands; CLI/TUI control; raw JSON/stdout as owner evidence; prompt/output/task/body/private context content; raw grants/leases/handles; Resume/tools/proposal execution; telemetry as authority; hidden expected counts/order/verdicts from an implementation.

## Frozen TEST artifacts

| Artifact | SHA-256 |
|---|---|
| `design/runes/pantheon-claimed-task-local-agent-composer-v1-tests.machine.rune` | `8b8bdc17004423787805cd39a5f4d0833652b863bdf2495aab51cabfe54625e7` |
| Private Scry typed IR `/private/tmp/pantheon-composer-v1-tests.ir` | `c6a8e63da9a564ca734af627f7ae4166d1f641d9ee0aa5e080849979024b5412` |
| Private compatibility record | `41934c8340e2d991c946f0a54c7981e7be8cb37ac5108ffae9d427d2bb240794` |
| Private Smith-generated Rust controller | `8164e98997ce994f8ce3b305c1e155caf58caad6dcc5fd6144fbb5e57176d59e` |
| Standalone Rust rlib | `9f280f9ee06c90016de787516d40ad71ecf9b874705cf5b077fba0b55652ec8d` |
| Standalone Rust test binary | `8190004ec91d6aaa3cb8a2a6272d63360891f7a3d042eaecbe7f47750c14a15d` |
| Standalone test output | `df166913f47ff1f04202cae9b31df67ed272d692d99a0023a8117dc3029100dd` |
| `design/contracts/pantheon-claimed-task-local-agent-composer-v1-instrumentation.md` | `c67fbb73cd22a77ee3390b684e8e870bc44ffad09f0d7f61080e061b6b6bd161` |
| `design/evidence/pantheon-claimed-task-local-agent-composer-v1-threat-register.md` | `b47517db74430efbce9506f8ec4ef002731279e2c9ce49f2e5d8105263ed4885` |
| `design/evidence/pantheon-claimed-task-local-agent-composer-v1-corpus.json` | `9dc5e4074484984060907235eaee898b9884f6b4efdc1e950ae794972f0e430f` |

## Tool and executable verification

Scry SHA-256 was `23a89c6d1695dec0ad4d0ea46f5c7f99362978c808b99a45a3b22bbb0a0b54df`; Smith was `e7c493cf532bb6f5531fb952fba3d5c4cf857686c661555fadb6eefbc366928a`. `smith fmt --check`, Scry, and Smith Rust compatibility completed with `unsupported: []`. Smith generated the private Rust controller; no Rust was handwritten or edited in the repository. `rustc 1.95.0 (59807616e 2026-04-14)` compiled it as a standalone library and test binary.

The generated controller contains no embedded Rust unit cases, so its `0 passed; 0 failed` run proves structural compilation only. It does not execute the JSON corpus. The corpus separately passed JSON parsing, schema, terminal-enum, and exact 20-counter-vector validation. This limitation and the missing owner seams require `inconclusive`, never pass.

`git diff --check` passed for the authored artifacts, and prohibited interactive/process terms were absent from the final TEST evidence except as explicit prohibitions.

## Current result and required owner work

Current result is `runtime_ineligible`, terminal `test-inconclusive`, with zero owner effects. Moira `TrustedWorker` lacks the typed heartbeat method that privately retains the active lease and lacks the typed failed-settlement extension mapping Failed/Cancelled/TimedOut to Chronos Fail. The qualified production telemetry sink and Oculus are also unavailable. Raw Chronos access is not an acceptable substitute. No runnable functional or threat row may be reported passed until those owner seams are independently qualified.

## Independence and contamination attestation

The author did not open or read the composer CODE Rune, its IR, generated controller/CODE, prior CODE review body, or any Rust implementation of the composer. The existing composer TEST was read because it was the authorized revision target. Owner API sources and the independently frozen public packet were read as expressly allowed. Repository discovery exposed file names and isolated search lines only; they were not treated as CODE authority or an oracle.

The private TEST controller, corpus, mutants, expected counters, verdict rules, threats, instrumentation oracle, and this verification record are forbidden CODE inputs. A separate architecture author owns any CODE-facing manifest.

## Exact nonclaims

This tranche does not claim composer CODE existence or conformance; owner-extension availability; semantic execution of corpus rows; a live claim/model call/publication/settlement; ReadyForReview; Agora durability; telemetry durability/export/alert/SLO; Oculus visibility; restart/load/availability/performance or side-channel qualification; cryptographic proof; production security; human acceptance; Done; go/no-go; rollout; release; or production fitness. Artifact hashes are identities, not signatures or authority.
