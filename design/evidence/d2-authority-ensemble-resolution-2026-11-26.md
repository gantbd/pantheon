# D2 authority-ensemble resolution packet

Status: **DIRECTOR ROUTING COMPLETE; D2 HOLD PRESERVED**

This is an authority-routing artifact, not a D2 implementation artifact. It
does not appoint an owner, decide seed membership, assign a seed ID, bind a
Q1-Q6 target, select a structural offset, choose coordinate arithmetic,
materialize a seed or coordinate manifest, or state a denominator.

## External composition-evidence boundary

This Pantheon document is **external composition evidence only**. Pantheon does
not own Rune's D2 policy, sponsor admission, TEST concurrence, adversarial
concurrence, reseal, or qualification verdict. No wording in this document can
appoint a Rune owner or admit a Rune artifact. Only an attributable Rune-side
receipt can adopt the routing and identities proposed here.

Any authoritative Rune admission using this work MUST bind the complete source
receipt below, not a short hash, branch name, copied table, or unbound path:

| Receipt field | Exact value |
|---|---|
| Repository | `https://github.com/gantbd/pantheon.git` |
| Pantheon commit | `3b1605adc198dbba6671826994659cc813222b13` |
| Path | `design/evidence/d2-authority-ensemble-resolution-2026-11-26.md` |
| File SHA-256 at that commit | `89f4a14097cbcc36e1220c188f25da350b4b5370cab9bd3a27525bb94df97a42` |
| Attributable author | `Brian G. <gantbd@users.noreply.github.com>` |
| Authoring receipt identity | `pantheon-d2-authority-ensemble-director-2026-11-26-v1` |

Commit `3b1605a` is an artifact-only child of **local Pantheon `main`** at
`74069da48473d5703a917ab89021729cb32149e3`. It is not based on the stale
`origin/main` value `88c6d6faace65260777550e015fe1b2cd96a888a`, and no ancestry or freshness
claim is made about that remote-tracking ref. This corrective amendment remains
artifact-only relative to the same local-main base. The Rune rereview must bind
the correction as part of its disposition while retaining the exact source
receipt above.

## Do we have the right ensemble?

**No, not in the current D2 materialization record.** Rune commit
`46379a4c89ecc4db51105ea16fd3e5777ee3dd30` contains a materializer and a
separate computational closure verifier. Those two roles can establish source
custody and repeat a computation. They cannot supply the policy or format
authority that their own ANDON correctly reports absent.

The right ensemble is the finite set of seats below. It becomes sufficient
only when every accountable seat has an attributable identity and the required
receipt. A role label in this packet is a routing target, not an appointment.
The ensemble director coordinates the packet and has no vote on membership,
target applicability, boundaries, or coordinate law.

## Frozen inputs and mechanical reconciliation

| Input | Exact identity | What it establishes | What it does not establish |
|---|---|---|---|
| Sponsor receipt | Rune `8cbc9fc077b1a567a79ade4695edf99f4454ee7a` | D2-SD-01 `B`, D2-SD-02 `A`, D2-SD-03 `A`, and D2-SD-04 `A`; D2 remains HOLD | Any literal membership, target, offset, coordinate, or denominator payload |
| D2 materialization record | Rune `46379a4c89ecc4db51105ea16fd3e5777ee3dd30` | A proposed successor closure and the three exact authority stops | Admission authority or completion of `INDEPENDENT-VERIFY` |
| Rune source basis | `7adc088bbdca599b153d0b3f132c7e21b61b6815` | Source objects against which custody facts can be checked | Seed membership, expected semantics, verdicts, or later execution policy |
| Original sealed SQ0 | `796571a9b93318c7d92584906abf2c9f8e09c9bb` | Historical identity that must remain unchanged | A reconstructed D2 ledger |

An independent read-only reconciliation, separate from Rune's checked-in
materializer and verifier, checked the literal row file from `46379a4` against
source objects at `7adc088`: row grammar, path-byte ordering, uniqueness, every
source SHA-256, every source byte length, row-file byte length, and row-file
digest all matched. The mechanically reconciled facts are:

| Fact | Result |
|---|---:|
| Root entries reported by the frozen path decision | 13 |
| Source-bound flat rows | 163 |
| Row-file bytes | 21,436 |
| Row-file SHA-256 | `a6b007e03a765b11c1b52f79afe1a4384467022fc9a42bba47ba0f578872f931` |
| Rows at most 65,536 bytes | 128 |
| Rows above 65,536 bytes | 35 |

This reconciliation establishes custody consistency for the 163 proposed
rows. It does not promote a materializer, compiler, candidate, parser, or this
director packet into membership, boundary, semantic, verdict, or sponsor
authority. No denominator follows from these facts.

The target meanings are source facts from `campaigns.json` at `7adc088`:

| Target | Frozen target meaning |
|---|---|
| Q1 | `parser-lowerer-semantic-ir-codec-id` |
| Q2 | `symbol-stream-step-runword-complete-observation` |
| Q3 | `smith-custody-roundtrip-report-hard-refusal` |
| Q4 | `rftb-project-decode-reencode-id-output-pair` |
| Q5 | `source-through-ir-execution-projection` |
| Q6 | `canonical-test-machines-instrumentation-inert` |

These names define the available target vocabulary. They do not decide which
closure row applies to which target.

## Dendrite-grounded ensemble check

The Dendrite-addressable Rune grounding corpus was routed through
`rune/sme/triggers.fold.rune` for `stating-a-design-decision`,
`data-model-decision`, `security-test-design`, `test-oracle-design`,
`adversarial-security-validation`, `formal-methods`, and
`reviewing-ensemble-convergence`. The fold returned eight distinct lenses.
Exact grounding-byte identities were retained so a stable role name is not
mistaken for stable content.

| Grounding lens | SHA-256 | Constraint applied here |
|---|---|---|
| rigor | `b8e7ed77da7769c2c1b539ebee0385aadb1d2c66db6690235a2166ec98e86897` | Unknown and untested conditions stay visible; conclusions remain scoped to examined identities |
| data | `75c6acd4f367ebc35aa187ea9ef4a04266796d2c49ae2b22e661a021370d2673` | Meaning, correction authority, provenance, ordering, and consumer invariants need explicit owners |
| security | `38318e39003f6ee8f459fdfa487f28274a3f3352604020855dbdd31101a16083` | Missing authority fails closed; security-relevant choices remain attributable |
| security.stride | `fdd171c22e995525f1b5be8ff167a2e8f007fb87c72f326d20530d605c5e6313` | Spoofed owner identity, tampered rows, repudiable decisions, resource exhaustion, and authority escalation require explicit countermeasures |
| tester | `2ae0f3b2ef4fcb62fa4da8eac238084a1e9e1726881fc67f9853b8d738b215d3` | Oracles derive from contracts, not current output; the exact untested denominator must remain nameable |
| adversarial-tester | `35b8982fcd305c3749355917b29dac5393feae326b2cf8f6fa95bdc64215a322` | Reviewer is distinct from author/implementer; unavailable or ambiguous attempts are inconclusive, never pass |
| formal-methods | `cf04063645323ad0c4a1c6509d108188b2792a1086d8661e2e37a7c9f74fa2c7` | Collision termination and category laws need exact properties, assumptions, and a certificate or counterexample |
| auditor | `87109e8cd6c328222633dcbdb569d32f7237451b651036bbde2720280110b694` | Audit compares field-level facts to the exact approved baseline; it measures and does not remediate |

The ensemble-composition grounding itself has SHA-256
`a18b323eef46adeacf20f79be494c968d140cd6e6dc7d1d541ec5207cabf23fc`.
Its controlling constraint is that convergence counts only across genuinely
independent concerns and dissent remains durable.

## Finite ownership matrix

`UNASSIGNED` means the current evidence contains no attributable appointment.
Mu must appoint the accountable policy/format authorities identified below;
experts may then author receipts inside the already approved direction.

| Seat | Accountable identity now | Exact deliverable | Decision class | Independence constraint |
|---|---|---|---|---|
| E0 D2 authority-ensemble director | `Brian G. <gantbd@users.noreply.github.com>` under receipt `pantheon-d2-authority-ensemble-director-2026-11-26-v1`, bound to the exact Pantheon source receipt above | Maintain this matrix, collect receipts, preserve dissent and HOLD | Mechanical coordination | No substantive authority and no vote; Rune must explicitly adopt the external receipt |
| E1 D2 qualification-scope owner | `UNASSIGNED` | One 163-row membership proposal: literal `ADMITTED` or `EXCLUDED` with reason; stable ID for each admitted row | Policy proposal requiring Mu freeze | Not materializer, compiler, candidate, or parser |
| E2 Q1 target owner | `UNASSIGNED` | Literal Q1 applicability concurrence for every admitted seed | Target-domain policy requiring Mu freeze | Independent of E1; no inference from file shape or tool output |
| E3 Q2 target owner | `UNASSIGNED` | Literal Q2 applicability concurrence for every admitted seed | Target-domain policy requiring Mu freeze | Same |
| E4 Q3 target owner | `UNASSIGNED` | Literal Q3 applicability concurrence for every admitted seed | Target-domain policy requiring Mu freeze | Same |
| E5 Q4 target owner | `UNASSIGNED` | Literal Q4 applicability concurrence for every admitted seed | Target-domain policy requiring Mu freeze | Same |
| E6 Q5 target owner | `UNASSIGNED` | Literal Q5 applicability concurrence only | Target-domain policy requiring Mu freeze | Supplies no D2 execution binding; SP-2 does not apply to D2 |
| E7 Q6 target owner | `UNASSIGNED` | Literal Q6 applicability concurrence for every admitted seed | Target-domain policy requiring Mu freeze | Independent of canonical TEST execution evidence |
| E8 Rune-machine source format owner | `UNASSIGNED` | Literal sorted unique in-range offsets or `[]` for the 3 rows assigned F-RUNE | Format fact under appointed authority | Cannot use candidate/compiler/parser output as boundary authority |
| E9 OCaml-source format owner | `UNASSIGNED` | Literal sorted unique in-range offsets or `[]` for the 1 row assigned F-OCAML | Format fact under appointed authority | Same; compiler tokenization is not authority |
| E10 semantic-IR S-expression format owner | `UNASSIGNED` | Literal sorted unique in-range offsets or `[]` for the 4 rows assigned F-IR | Format fact under appointed authority | Same; Scry/Smith output is not authority |
| E11 P1 case-JSON format owner | `UNASSIGNED` | Literal sorted unique in-range offsets or `[]` for the 3 rows assigned F-P1-JSON | Format fact under appointed authority | Same |
| E12 P2P7 chunks-JSON format owner | `UNASSIGNED` | Literal sorted unique in-range offsets or `[]` for the 1 row assigned F-CHUNKS | Format fact under appointed authority | Same |
| E13 P2P7 stream-wire format owner | `UNASSIGNED` | Literal sorted unique in-range offsets or `[]` for the 11 rows assigned F-STREAM | Format fact under appointed authority | Same; decoder behavior is not authority |
| E14 P2P7 evidence-word format owner | `UNASSIGNED` | Literal sorted unique in-range offsets or `[]` for the 11 rows assigned F-WORD | Format fact under appointed authority | Same; decoder behavior is not authority |
| E15 P2P7 expected-success JSON format owner | `UNASSIGNED` | Literal sorted unique in-range offsets or `[]` for the 1 row assigned F-EXPECTED | Format fact under appointed authority | Same |
| E16 coordinate-PRF cryptography owner | `UNASSIGNED` | Proposed exact domain/preimage framing, digest expansion, integer decoding, eligible range, retry counter, exhaustion bound, and known-answer vectors | Construction proposal requiring Mu freeze | Distinct from materializer and candidate |
| E17 coordinate algebra owner | `UNASSIGNED` | Proposed category distinctness, cross-category overlap/dedup, origin retention, seed/target/category/offset/operator order, and zero-based index law | Construction proposal requiring Mu freeze | Distinct from E16 and materializer |
| E18 coordinate data-contract owner | `UNASSIGNED` | Exact law-packet byte grammar, canonical encoding, version, law digest preimage, and refusal rules for malformed/unknown fields | Mechanical contract after policy choices | Cannot choose policy through serialization defaults |
| E19 formal-methods verifier | `UNASSIGNED` | Independent termination and boundedness proof/counterexample; check that the law produces exactly 4,096 distinct digest offsets when the eligible range permits it, otherwise a typed refusal | Independent verification | Not E16/E17/E18 and not tool author acting as sole reviewer |
| E20 TEST reviewer | `UNASSIGNED` | Complete row-by-row review of membership, targets, all 35 boundary receipts, and coordinate-law properties | Independent verification | Not any authoring seat or materializer |
| E21 adversarial reviewer | `UNASSIGNED` | Attempts identity spoofing, row substitution/omission, offset range/order faults, collision exhaustion, category overlap faults, index discontinuity, and no-op misclassification | Independent falsification | Not E20 and not any authoring seat |
| E22 Qualification Sponsor / Director | Receipt gives the role, not appointments for E1-E21 | Freeze the three irreducible Mu packets below; later G-D2-3 admission remains separate | Mu | Cannot substitute for TEST/adversarial receipts |

One person may cover multiple target seats only if the appointment explicitly
states that shared ownership and the later convergence record does not count
those seats as independent corroboration. No format-author seat may be merged
with E20 or E21 for the rows it owns. Duplicate bytes at different paths still
need a decision covering each path; one receipt may cover several paths only
when it lists every path, digest, byte length, and literal offset set.

## Large-candidate routing matrix

This matrix assigns every greater-than-65,536-byte row to exactly one format
authority seat. `Offsets` remains `PENDING`; neither an inferred boundary nor a
blank field means `[]`.

| # | Format seat | Bytes | SHA-256 | Source path | Offsets |
|---:|---|---:|---|---|---|
| 1 | F-RUNE / E8 | 91,928 | `3fc3c1cb68b9f45e705c6c97ad22cd55792349b855111764464950e478919e74` | `fsm/rune-finite-input-result-oracle-test.machine.rune` | `PENDING` |
| 2 | F-RUNE / E8 | 1,895,331 | `bafd8d1d353eb722a0b3187be31f8823ba9b6588ba3be7f983ce7531b082036a` | `fsm/rune-p2p7-smith-custody-test-v1.machine.rune` | `PENDING` |
| 3 | F-OCAML / E9 | 147,448 | `d6c65f22c97834401ce4d152a575b07962459f62ebd9f63d015f5f07d72de629` | `src/ocaml/scry.ml` | `PENDING` |
| 4 | F-IR / E10 | 105,398 | `4c58b8c4824c00eb522fb36807e06c9c1d284658d3a5e8169e326e710c5d8043` | `src/ocaml/test/fixtures/finite-input-p0/expected/rune-finite-input-result-oracle-test.semantic-ir.sexp` | `PENDING` |
| 5 | F-IR / E10 | 2,891,009 | `c64f068bb551cbe45ce1f3c911c9c2a4c5b8fd05ecbf6c2b013699d8e75e2048` | `src/ocaml/test/fixtures/finite-input-p0/expected/rune-p2p7-smith-custody-test-v1.semantic-ir.sexp` | `PENDING` |
| 6 | F-P1-JSON / E11 | 1,595,790 | `704500527ff002fe8b5237724d2f1a7eb1864bf8a9eea9afefa4552902a53b6c` | `src/ocaml/test/fixtures/finite-input-p1/decoder-cases.json` | `PENDING` |
| 7 | F-P1-JSON / E11 | 79,107 | `19f7e18ca2f9cf209b7e311031dffcb95b80ef7e2d16291a0d145a22943ec131` | `src/ocaml/test/fixtures/finite-input-p1/runword-cases.json` | `PENDING` |
| 8 | F-P1-JSON / E11 | 3,909,425 | `b525c7c22c94c3c4b498dc8660aa42288b82a93e02b453c9321e5f3d9fc3feb8` | `src/ocaml/test/fixtures/finite-input-p1/step-cases.json` | `PENDING` |
| 9 | F-CHUNKS / E12 | 360,997 | `a90174399fa054874344df2e7f0cdbb94acfd910c77cb4ef3cdb90c197d73e81` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/evidence/chunks.json` | `PENDING` |
| 10 | F-STREAM / E13 | 185,325 | `83b673ffd816faa27aa4b8f410de13310162c830ee68bbd4a59bec5be72a691e` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/evidence/raw-evidence-stream.bin` | `PENDING` |
| 11 | F-WORD / E14 | 160,275 | `314634fdde9493782ced86b64da335c40264e8181922c9325d27aedabd268b31` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/evidence/raw-evidence-word.bin` | `PENDING` |
| 12 | F-STREAM / E13 | 185,390 | `554beb58293119fadc0f7d5a02cf6a742743e76f92080dfa816b9a0f00e2eea7` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/bound-ir-transport.stream.bin` | `PENDING` |
| 13 | F-WORD / E14 | 160,330 | `f2cb25a48c6a22c89f8c12823b2098e8ee17fa560dd45c0752f77da5796e0a50` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/bound-ir-transport.word.bin` | `PENDING` |
| 14 | F-STREAM / E13 | 185,357 | `21b92c3c9b4d2e1ffcdf214ce4c1258a23e578366e7eda29fa4d9a7646c73227` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/candidate-expected-report-injection.stream.bin` | `PENDING` |
| 15 | F-WORD / E14 | 160,302 | `3ffb0a0befdaf7addfea851efacbe8112cd0cb80aaa1153c8ef4768571c2a6aa` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/candidate-expected-report-injection.word.bin` | `PENDING` |
| 16 | F-STREAM / E13 | 185,349 | `ecee49fa661389adea9135ccc66b8ab6ad932b4a80f914aff0425014928ea721` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/host-authority-project-true.stream.bin` | `PENDING` |
| 17 | F-WORD / E14 | 160,294 | `ea41b91319284101f8f3d031d4d527f262a92211d6125b4c4d81e459f0d34820` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/host-authority-project-true.word.bin` | `PENDING` |
| 18 | F-STREAM / E13 | 185,277 | `dc2bcd528f64d98c8d249c545628285914661d8a76de0582c8f411f87ff217a8` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/omission-input-cost.stream.bin` | `PENDING` |
| 19 | F-WORD / E14 | 160,232 | `b198bf06adae48f04753296743005243bb4b95802296ea0495bb85e0b0558ca5` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/omission-input-cost.word.bin` | `PENDING` |
| 20 | F-STREAM / E13 | 185,325 | `877969aaac908f090b67cf7ac86041ff46ed3f6f685f909e4e2c7bd995939ee1` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/overflow-u64-cost.stream.bin` | `PENDING` |
| 21 | F-WORD / E14 | 160,275 | `732a8b4c5d3ab2c5b253a7912887a3f4c2b5f60379a4db2f9fe6358f17e13cef` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/overflow-u64-cost.word.bin` | `PENDING` |
| 22 | F-STREAM / E13 | 185,325 | `3c6fbfedaa8af9d08e4c1918386d14b221d6b4fd85ff7a9f715cf5e2f51738d8` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/reorder-input-fields.stream.bin` | `PENDING` |
| 23 | F-WORD / E14 | 160,275 | `4a0a911b10bd00f07ef50cd900bc8b629d82638974023d55de052005e13c0e47` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/reorder-input-fields.word.bin` | `PENDING` |
| 24 | F-STREAM / E13 | 185,325 | `29cc0d1c85c9e9f846de1f34208680774897421ce595fad76cdcb6cae918610d` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/stage0-digest-claim-mismatch.stream.bin` | `PENDING` |
| 25 | F-WORD / E14 | 160,275 | `f21e3c17a92706fd045214817d5abceb1252d83b3d75385ac5a11025e0b648d4` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/stage0-digest-claim-mismatch.word.bin` | `PENDING` |
| 26 | F-STREAM / E13 | 185,273 | `6a8bad809e7c94a806a72f83fd74a6a80fa924c97983fb0a5a7bc40b9ec11bf5` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/stage0-digest-missing.stream.bin` | `PENDING` |
| 27 | F-WORD / E14 | 160,228 | `8b4b6b548d0d0a8f515ca5ab610ec30ad5653534ba72d2544d35b8aa461248d1` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/stage0-digest-missing.word.bin` | `PENDING` |
| 28 | F-STREAM / E13 | 185,325 | `124a4d9a3fee41c08db8b76b5d163f3c924a790feb955599629c1bd4dadb45e9` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/stage0-law-substituted.stream.bin` | `PENDING` |
| 29 | F-WORD / E14 | 160,275 | `ba021561a6ccee6b3738b5c633422aa8c7ff69e7f77c2098498060c5d50b7cb6` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/stage0-law-substituted.word.bin` | `PENDING` |
| 30 | F-STREAM / E13 | 185,325 | `308c2df88de01436cdacd3a7187bc64b886f2541b2ee8450d19fe43e9a999c50` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/substitution-ir-under-code-identity.stream.bin` | `PENDING` |
| 31 | F-WORD / E14 | 160,275 | `0fd9bba1469ac333ca8572411c38cd91243dfe0891ef388cc93c7bf1502cdb93` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/mutants/substitution-ir-under-code-identity.word.bin` | `PENDING` |
| 32 | F-IR / E10 | 2,891,009 | `c64f068bb551cbe45ce1f3c911c9c2a4c5b8fd05ecbf6c2b013699d8e75e2048` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/p0/rune-p2p7-smith-custody-test-v1.semantic-ir.sexp` | `PENDING` |
| 33 | F-EXPECTED / E15 | 1,473,287 | `76007b1584c2f7e81642c623d65a2b91994d7facddfce0b9ed2d1e51e3e458a0` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/p1/expected-success.json` | `PENDING` |
| 34 | F-RUNE / E8 | 1,895,331 | `bafd8d1d353eb722a0b3187be31f8823ba9b6588ba3be7f983ce7531b082036a` | `src/ocaml/test/fixtures/finite-input-p2p7-freeze/source/rune-p2p7-smith-custody-test-v1.machine.rune` | `PENDING` |
| 35 | F-IR / E10 | 95,934 | `94aaafd2cb5534062e6f3fb1a806e7298c9fa14bb790402d88fe13ec57b2d3b5` | `src/ocaml/test/fixtures/finite-input-p2p8-freeze/p0/rune-p2p8-rftb-test-v1.semantic-ir.sexp` | `PENDING` |

The format-family allocation is therefore finite: F-RUNE 3, F-OCAML 1,
F-IR 4, F-P1-JSON 3, F-CHUNKS 1, F-STREAM 11, F-WORD 11, and F-EXPECTED 1;
total 35.

## Exact coordinate-law packet ownership

E16-E19 must deliver one reviewable packet with every field below present.
There is no implementation default. An absent field or an expert disagreement
returns the packet to Mu/HOLD.

| Law field | Proposal owner | Independent check | Mu choice? |
|---|---|---|---|
| ASCII domain and exact byte preimage, including seed identity/digest, counter framing, byte order, lengths, separators, and version | E16 + E18 | E19 known-answer vectors and ambiguity check | Yes; changes selected offsets |
| Digest/PRF expansion and integer decoding width/endianness | E16 | E19 vectors | Yes |
| Eligible range for small/large seeds and treatment of empty or too-small ranges | E16 + E17 | E19 boundedness check | Yes |
| Collision retry counter, retry preimage, maximum attempts, exhaustion proof, and typed terminal disposition | E16 | E19 certificate/counterexample | Yes |
| Distinctness inside the 4,096 digest category and behavior when 4,096 distinct offsets are impossible | E17 | E19 proof | Yes |
| Distinctness/overlap across F/L/S/D categories, deduplication, and retained origin set | E17 | E20/E21 | Yes |
| Target, campaign, seed, category, numeric offset, origin, and operator order | E17 + E18 | E20 exact-order review | Yes |
| Zero-based row ordinal and denominator case-index assignment, including continuity and refusal | E17 + E18 | E19/E20 | Yes |
| `SET00`/`SETFF` no-op representation and exactly one of `NOOP_INCLUDED` or `NOOP_EXCLUDED` | E17 proposes | E20/E21 test both branches | **Yes, irreducible campaign-scope policy** |
| Canonical law-packet bytes, version, digest preimage, and unknown-field refusal | E18 | E20 byte-for-byte reproduction | No after all policy fields are frozen; this is mechanical serialization |

Operator spelling/order remains `XOR01`, `XOR80`, `SET00`, `SETFF` unless Mu
explicitly supersedes the approved D2 precedent. This packet may state proposed
laws and vectors, but it must not emit coordinate rows or a denominator in this
tranche.

## Facts experts can close versus choices requiring Mu

| Scope | Experts may close without a new policy choice | Must remain Mu |
|---|---|---|
| 163-row custody | Recheck path, digest, length, order, uniqueness, and row-file digest against `7adc088` | Whether each row is admitted or excluded; each admitted row's stable ID and Q1-Q6 applicability |
| 35 large candidates | Confirm byte identity/range; appointed format owner can author literal offsets or explicit `[]`; TEST/adversarial reviewers can verify the receipt | Appointment of each accountable format owner; later admission of exact receipts |
| Coordinate law | Experts can propose exact bytes, produce vectors, prove termination/bounds, and find counterexamples | Selection of the coordinate construction and its no-op/overlap/order/index consequences |
| Serialization | E18 can mechanically encode already frozen choices and reject ambiguity | No serializer may choose a missing semantic value by default |
| Review | TEST and adversarial seats can concur, dissent, or report inconclusive | Sponsor may not convert inconclusive into pass; later G-D2-3 admits exact artifact identities only after complete concurrence |

## Three irreducible Mu freezes

The unresolved sponsor surface is reduced to exactly three packets. Each must
be an attributable, digest-bound receipt; `approve direction` is insufficient.

1. **MU-D2-01 — exact membership and target packet.** Appoint E1-E7 and freeze
   the complete 163-row admitted/excluded decisions, exclusion reasons, stable
   IDs, and literal Q1-Q6 target sets. Q5 target applicability does not create
   a D2 execution policy.
2. **MU-D2-02 — format-owner appointment packet.** Appoint attributable
   identities to E8-E15, bind the exact format-family/path allocation above,
   and require per-path decision references with literal offsets or explicit
   `[]`. This freeze appoints authority; it does not allow a compiler,
   candidate, parser, or materializer to become that authority.
3. **MU-D2-03 — exact coordinate-law and review-authority packet.** Appoint
   attributable identities for **E16, E17, E18, E19, E20, and E21**; freeze the
   complete E16-E18 law packet, including the explicit no-op disposition; bind
   E19's exact proof certificate or smallest addressable counterexample; and
   bind separate E20 TEST and E21 adversarial receipts. Each review receipt
   must identify the reviewed law bytes/digest, reviewer identity, scope,
   result, limitations, and durable dissent. Any dissent or inconclusive result
   remains bound and keeps D2 HOLD unless resolved by a new attributable review;
   Mu cannot erase or reinterpret it as concurrence. This one packet is still
   MU-D2-03, not a fourth Mu freeze. It does not admit future coordinate rows or
   state their count.

Everything else is delegated Boolean authoring, reconciliation, or review
inside these freezes. If Mu changes any approved direction from receipt
`8cbc9fc`, the affected scope returns to Maybe/Mu and needs a superseding
sponsor receipt.

## Gate and claim disposition

| Gate or claim | Disposition after this packet |
|---|---|
| `MATERIALIZE` | Still partial: closure custody facts only |
| `INDEPENDENT-VERIFY` | Still partial: no complete named TEST and adversarial concurrence |
| `SPONSOR-ADMIT` | Not started |
| `RESEAL-REBIND` | Not started |
| Seed manifest | Not created |
| Coordinate law | Not frozen |
| Coordinate manifest | Not created |
| Denominator | Not claimed |
| Qualification credit | Zero |
| D2 | **HOLD** |

Disposition: **RETURN FOR INDEPENDENT REREVIEW.** Rereview must check the E0
source receipt, the local-main base statement, all E16-E21 appointments, the
E19 proof/counterexample binding, and the separate E20/E21 receipts and dissent
rules before recommending any Rune-side adoption.

No compiler change, parser change, candidate execution, seed/coordinate
manifest, or denominator claim is authorized by this artifact.
