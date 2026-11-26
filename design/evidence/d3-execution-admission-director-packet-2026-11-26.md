# D3 execution-admission director packet

Status: **CANDIDATE PACKET ONLY — RETURN FOR INDEPENDENT REVIEW — D3 / Q2 /
Q5 UNEXECUTED AND HOLD**

This is external composition evidence prepared by Pantheon. It is not a Rune
admission, an executable harness, an execution receipt, or a qualification
verdict. It changes no compiler, materializer, candidate, adapter, oracle, or
sealed Rune object. No command in this document is authorized to run until the
open Mu decisions and independent-review gates below are closed by
attributable, digest-bound receipts.

## 1. FSM-first controlling lifecycle

The only lawful transition order for this tranche is:

```text
materialization-evidence-bound
  -> packet-candidate-authored
  -> independent-packet-review
  -> Mu-execution-freeze
  -> harness-materialize-only
  -> independent-harness-review
  -> execution-admitted
  -> Q2-execute
  -> independent-aggregate
  -> later-verdict-review
```

The current state is `packet-candidate-authored`. Every later state is closed.
Failure, absence, dissent, timeout, signal, truncation, identity mismatch,
partial output, restoration failure, or unavailable evidence transitions to
`HOLD`, never to pass or a semantic refusal. `Q5` has no transition to execute
in this version. This packet cannot move itself to `Mu-execution-freeze`.

## 2. Exact upstream custody

All bindings are to Git objects, full digests, byte counts, and paths. A short
commit name in prose is descriptive only.

| Object | Exact binding | Use and limit |
|---|---|---|
| Sponsor receipt | Rune commit `8cbc9fc077b1a567a79ade4695edf99f4454ee7a`; path `req/security-qualification-m1-d2-d3-sponsor-approval-receipt-2026-11-26.md`; blob `1cf1019be5c1804fffdaf8d373ca286c0eb5926f`; 5,840 bytes; SHA-256 `193811634b317fd4656cd300ff5188de429e5cb3b06dc125b3e675914a300ed2` | Freezes `SP-1=A`, `SP-2=B`, `D3-DEC-1=B`, `D3-DEC-2=A direction`, `D3-DEC-3=B`, `D3-DEC-4=A`; grants no execution |
| D3 design packet | Rune commit `4f5bcfc0c35391496e0f586dacefad34be67fd9b`; tree `2fd6581a62a9705104e820ed27b06836fae20301`; path `req/security-qualification-d3-sponsor-decision.md`; blob `1f5820fafc2c2a1788bc2e56f9d9774ac8ffe5fd`; 22,404 bytes; SHA-256 `bf44479d2889651a3bb972c7601e1483f46a9fc1f6ed99097e6266acb2f4aade` | Design precedent; no generator or execution authority |
| Reviewed brief | Rune commit `0271c43aa90f6a9f25c7c2feb3b3b451003b6ba1`; tree `612941f57785e641b5867f3cfd13c63c952a8b68`; path `req/security-qualification-m1-d2-d3-sponsor-decision-brief-2026-11-26.md`; blob `0880ec391ee8809ac813df1ebb03c7bdbbd3165d`; 24,522 bytes; SHA-256 `e42c482a3abd8ad68fde45eb8da6d814762120ac01ffc65c2646371fe7824c4a` | Incorporates the campaign decisions without merging evidence |
| Remediated D3 materialization release | Rune commit `011bf11f8d925e8a85980329300a2d5780436dd0`; parent `5e72a048eec6e6b83038b83ca6d59a29a56b4620`; tree `abbbc008740a6d8e6063a29b850fdd6e68a26035` | Materialization and independent-audit evidence only |
| Frozen query language | At `011bf11`, `src/ocaml/test/fixtures/security-qualification-v1/d3-boolean-v1/query-schema.json`; blob `30d4a733edb59fedca6b1a047153ce20bf09c47b`; 4,290 bytes; SHA-256 `204f5b3092bb0afad5390f9b94720e2b3f04f32740423a56df1f45c8316bc54c` | Validates external enumeration records; supplies no expected result |
| Generator receipt | At `011bf11`, `src/ocaml/test/fixtures/security-qualification-v1/d3-boolean-v1/GENERATOR-MATERIALIZATION-RECEIPT.json`; blob `d1b0394cdf67d53bbea64ede4916a42abb33f440`; 6,948 bytes; SHA-256 `5bf9434bc3bdf148b779ee305009fb8352e8776d6f72cb5f4382c66fd9d2d35d` | Generator-owned receipt; not independent proof |
| Independent release evidence | At `011bf11`, `src/ocaml/test/fixtures/security-qualification-v1/d3-boolean-v1/INDEPENDENT-AUDIT-RECEIPT.json`; blob `acc947f716a012db1a03d4e53018320592e206ca`; 4,436 bytes; SHA-256 `2f3a5df783c24c059a572a5e252e413be7df712f10e3f832daf39d53e487914f` | Independently reports the complete population and preserved nonexecution |
| Authority verification | At `011bf11`, `src/ocaml/test/fixtures/security-qualification-v1/d3-boolean-v1/AUTHORITY-BINDING-RECEIPT.json`; blob `d3cf9b491b7b37a8af18c2ff2ca8f5b1a286dd71`; 2,122 bytes; SHA-256 `e2c10686448459afcbb29edb3709cc2212e1d3244d77f9ae5048e74c57851907` | Verifies sponsor/brief/packet objects; status remains HOLD |

The independent receipt fixes 150,000 rows, 134,226,301 bytes, row SHA-256
`afbc5e62541981add7009179d011cff75477804047100a24a7fae29006de56b7`,
74,309 unique query inputs, maximum multiplicity 5,000, zero discarded rows,
90,000 `FrozenSymbolic0To4` rows, and 60,000 `StructuralPath` rows. It also
fixes `candidateInvoked=false`, `q2Executed=false`, `q5Executed=false`, and
`qualificationVerdict=HOLD`. Those facts survive this packet.

## 3. Q2 concrete executable identity

The only proposed Q2 semantic executable is the already released Rune public
P1 `Step`/`RunWord` implementation. This is a byte binding, not permission to
invoke it:

| Field | Exact value |
|---|---|
| Executable role | `Q2 Rune Step/RunWord semantic candidate` |
| Path at release | `src/ocaml/_build/default/p1/finite_input_p1.exe` |
| Bytes | `3,068,240` |
| SHA-256 | `367ef6936bf849b916bd81cf922de8423af0cc33303e0edd62076bbea4214f4a` |
| Independent release reference | `evidence/p1-candidate-evidence-v1.txt` at Rune `011bf11`, field `candidate-binary-sha256` |
| CLI source | `src/ocaml/p1/finite_input_p1.ml` at `011bf11`; blob `909582ca63d660e5f4e65d6253a6eee7ceedb1aa`; 8,505 bytes; SHA-256 `ab6ec40f07dc434bd2b421f64a635cd051a30af8b554e64940a031f0b419738f` |
| Semantic source | `src/ocaml/p1/finite_input_reference.ml` at `011bf11`; blob `6ba4298ad98ae2120af66c3a14d729c09b1894b5`; 20,903 bytes; SHA-256 `3ac34bb93db9b0a04d62569fd4dee229bb86b41c9c2d7d671f245f538ac902c6` |
| Stage-zero law | `req/finite-input-design-v1.md` at `011bf11`; blob `0c3cdd801f30517d96017ccefa068f9baccf67e2`; 24,287 bytes; SHA-256 `12dda96d35df5b2325a500552d6ee817fdc2d32da1c1cdf7fdebef651724ba0a` |
| Machine/IR registry | `src/ocaml/test/fixtures/finite-input-p1/INPUTS.json` at `011bf11`; blob `becabdd06b37d51c7026f31a60095d622156eab3`; 41,352 bytes; SHA-256 `0cb83e06aed1636d9d21008ce7ce745c35bbbaeb3acf4491208ed3101bed2108` |

This does not reuse the D1 Ruby adapter and does not import a D1 execution
receipt. A later D3 harness must verify the executable, law, selected IR, and
all source/IR/semantic-IR identities before each shard. A byte mismatch is a
pre-invocation HOLD.

## 4. Closed D3 Q2 adapter grammar

The proposed adapter ID is `rune-d3-q2-step-adapter-v1`. Its implementation is
absent and MUST be materialized only after Mu freezes this packet or a
superseding packet. It is transport-only and must add no semantic defaults.

Per case, argv is exactly:

```text
finite_input_p1.exe step --stage0-law LAW_PATH --ir EXACT_IR_PATH
```

`stdin` is one UTF-8 JSON object followed by LF. Object key order and keys are
exactly `snapshot,event`. The closed request grammar is:

```json
{
  "snapshot": {
    "state": "<row.state>",
    "phase": "Running",
    "cursor": 0,
    "streamHex": ["<event payload for OnSymbol, otherwise absent>"],
    "outputs": [],
    "cost": "0",
    "budget": "<row.budget.literal as canonical unsigned decimal>"
  },
  "event": {
    "kind": "OnEnd"
  }
}
```

For non-`OnEnd` rows, `event` is exactly
`{"kind":"OnSymbol","type":row.event.nominalType,"payloadHex":row.event.payloadHex}`
and `snapshot.streamHex` is the one-element array containing that same
`payloadHex`. `OnEnd` uses `streamHex: []`. Extra keys, alternate numeric
spellings, JSON arrays at the top level, non-LF suffix bytes, and a second JSON
value are adapter refusals before candidate invocation.

The executable's stdout object is captured without interpretation and must
have exactly these keys in this order:
`kind,reason,state,phase,phaseBytesHex,cursor,outputs,cost,remainingBudget,charged,selectedOrdinal`.
The adapter records raw stdout bytes in addition to a separately decoded
transport-shape receipt. Candidate exit status `0` is process completion only,
not semantic success.

## 5. Total 150,000-case mapping and correlation

For every canonical row `R` in the independently audited row stream, the
mapping is a total mechanical function:

1. revalidate the canonical row and its existing `caseId` under the exact
   query schema and case-ID law from the remediated materialization;
2. select the exact IR path by `R.machine` and require all three row identity
   fields to equal the frozen registry;
3. construct exactly one standalone `Step` request using section 4;
4. set `sequenceIndex=0`, `sequenceLength=1`, and
   `operation=StandaloneStep`;
5. set `correlationId = SHA256("rune-d3-q2-correlation-v1\\0" ||
   lowercase-ASCII(R.caseId))`;
6. set `requestSha256` to SHA-256 of the exact stdin bytes and bind
   `ordinal`, `caseId`, `correlationId`, executable digest, law digest, IR
   digest, request digest, and later raw capture digests in one receipt row.

The ordered mapping ledger must contain exactly 150,000 rows in materialized
ordinal order, one unique `caseId` and `correlationId` per row, no gaps, no
extras, and no reordering. Its byte count and SHA-256 are deliberately absent
until the harness-only materialization gate; this packet must not fabricate
them.

This mapping exercises the standalone-Step total boundary only. It does **not**
turn `query.symbolicLength`, `query.endPlacement`, or a `StructuralPath` role
into a provenance-valid multi-step path, and it earns no structural-path,
cumulative-budget, RunWord, accepted-path, or universal coverage credit. The
released rows do not contain enough frozen information to choose such a
sequence without a new semantic construction. That missing construction is
Mu andon `MU-D3-EXEC-01`, not an adapter default.

## 6. Authority, comparator, and oracle surface

Every one of the 150,000 mappings is exactly:

```text
authorityRef.kind = ExternalCaptureOnly
capturedFields = caseId, ordinal, correlationId, sequenceIndex,
  sequenceLength, operation, executableSha256, lawSha256, irSha256,
  semanticIrId, requestSha256, stdinBytes, stdoutBytes, stdoutSha256,
  stderrBytes, stderrSha256, processExitKind, exitStatus, signalNumber,
  watchdogExpired, elapsedMonotonicTicks, maxRssBytes, outputTruncated,
  restorationStatus, cleanRerunStatus
clean effect = EVIDENCE_ONLY_NONCLAIM
anomaly effect = HOLD_PENDING_CANONICAL_CONVERSION
```

`ExternalCaptureOnly` has no expectation, comparator, semantic evaluation,
verdict, mutant-closure, admission, retry, or permission authority. Candidate,
generator, adapter, decoded stdout, and aggregation output may not promote it.

The exact comparator/oracle selector registry for this packet is the empty
array `[]`. Comparator executable count is zero; canonical TEST selector count
is zero; literal-oracle selector count is zero. Therefore semantic pass/fail
count and qualification credit are both zero. Any later `OracleExpected`
conversion requires a separately frozen case-by-case map binding an exact
authority-map object, exact selector, expected bytes, comparator executable
and codecs, restoration evidence, and independent review. Free prose or a
nearest existing P1 case is not a selector.

## 7. Q5 is deliberately absent

The Q5 namespace is exactly empty. Q5 adapter count, executable count,
invocation count, receipt count, comparator count, and credit are all zero.
No shell pipeline, D1 transport, Q2 output, Scry validation receipt, or Smith
projection receipt may substitute for Q5. `SP-2=B` is an ownership decision,
not an executable surface.

Consequently, D3 remains HOLD for every Q5 claim and makes no universal Q5,
source-through-IR, projection, differential, or Q2/Q5 agreement claim.

## 8. Watchdog, output, and resource envelope

These caps are proposed safety ceilings, not performance acceptance criteria:

| Limit | Exact proposed value | On breach |
|---|---:|---|
| Candidate processes | one child; no grandchildren | kill process group; HOLD |
| Per-case monotonic watchdog | 5,000,000,000 ns | `watchdogExpired=true`; HOLD; no semantic result |
| Grace after TERM | 250,000,000 ns, then KILL | record both actions; HOLD |
| stdin | 2,097,152 bytes | pre-invocation HOLD |
| selected IR | 4,194,304 bytes and regular-file identity check | pre-invocation HOLD |
| stdout | 1,048,576 bytes | retain capped prefix and full observed count; HOLD |
| stderr | 65,536 bytes | retain capped prefix and full observed count; HOLD |
| output files | zero; private directory inventory must stay empty | HOLD and restore |
| address space | 536,870,912 bytes | HOLD |
| resident set | 268,435,456 bytes observed ceiling | HOLD |
| CPU time | 2 seconds per case | HOLD |
| open descriptors | 32 | HOLD |
| filesystem writes | private per-case directory only; expected file count zero | HOLD |
| network | none | HOLD |
| environment | closed allowlist: locale, timezone `UTC`, and loader variables from an independently bound runtime manifest | unknown or inherited variable is pre-invocation HOLD |

The runtime/OS mechanism that proves process, network, memory, CPU, descriptor,
and write confinement is not yet bound. That is `ANDON-D3-EXEC-RESOURCE-01`;
the numeric caps alone are not enforcement evidence.

## 9. Interruption, restoration, and fault handling

- Inputs, executable, law, IRs, materialization receipts, and mapping ledger
  are opened read-only, identity-checked before and after each shard, and never
  restored by overwriting source custody.
- Each case uses a fresh `0700` directory. The harness writes an append-only
  prepared record and fsyncs it before invocation, then an append-only terminal
  record after capture. A terminal record is valid only when raw streams,
  inventories, and identity rechecks are complete.
- Interruption leaves the current case `INCOMPLETE_HOLD`. Resume may skip only
  case IDs with one valid terminal record under the exact run-manifest digest.
  It may not reinterpret partial bytes. Duplicate terminal records are HOLD.
- Timeout, signal, nonzero exit, malformed/trailing/oversized output, adapter
  refusal, identity drift, missing evidence, and resource breach are harness
  faults, not canonical Rune refusal reasons.
- After any fault, kill the process group, seal the partial inventory, remove
  only the known private case directory, independently prove the source and
  run-root inventories restored, and perform one separately labelled clean
  rerun only if the later Mu freeze authorizes rerun. The first receipt remains
  immutable and correlated.
- Restoration failure stops the entire campaign. Partial completion earns no
  denominator, coverage, or qualification claim.

## 10. Evidence chain and trusted receipts

The later harness must emit, in order, immutable SHA-256-linked receipts for:

1. upstream authority objects and materialization receipts;
2. executable/law/IR/runtime identity and confinement proof;
3. complete 150,000-row mapping-ledger materialization and an independent
   byte-for-byte reproduction;
4. pre-run admission naming the exact manifest, caps, owners, expiry, and zero
   prior invocations;
5. per-case prepared and terminal capture records;
6. interruption/restoration and clean-rerun records where applicable;
7. shard manifests and a complete ordered campaign manifest;
8. independent aggregation over raw receipts; and
9. a later, separate Mu verdict receipt, if any.

"Trusted" means an attributable identity appointed for the exact role, a
canonical receipt schema, the exact signed bytes, key ID/algorithm, trust root,
validity interval, revocation status, previous-receipt digest, and verification
receipt. SHA-256 alone is identity, not a signature. The required Q2 execution
owner, harness custodian, confinement owner, key custodian/attestor,
restoration reviewer, and independent aggregator are all `UNASSIGNED` here.
No receipt authored by the generator, candidate, adapter, or execution owner
may count as independent aggregation.

The independent aggregator may check completeness, ordering, identity,
correlation, capture integrity, cap events, and restoration only. With the
empty oracle registry it must report `EVIDENCE_ONLY_NONCLAIM`, zero semantic
passes/failures, zero qualification credit, and D3 HOLD. It may not derive an
expected result from population frequencies or candidate agreement.

## 11. Irreducible Mu decisions and andons

| ID | Required attributable freeze or evidence | Why this packet does not guess |
|---|---|---|
| `MU-D3-EXEC-01` | Choose and freeze either (A) the one-standalone-Step mapping above with explicit zero symbolic/structural/RunWord credit, or (B) a new complete per-row multi-step/RunWord construction including prefix events, snapshots, stream bytes, End placement, cumulative budgets, and exact claim revision | Released rows freeze a state/event/local budget but not a provenance-valid sequence |
| `MU-D3-EXEC-02` | Appoint Q2 execution, harness custody, resource-confinement, attestation, restoration-review, and independent-aggregation identities; bind separation rules | Role labels are not appointments |
| `MU-D3-EXEC-03` | Freeze the exact operational caps and rerun policy, or supersede them with exact values and rationale | Safety ceilings and rerun authority are consequential operational policy |
| `MU-D3-EXEC-04` | Decide whether an all-`ExternalCaptureOnly`, zero-credit Q2 observation campaign is worth executing | Sponsor approval of D3 generation did not authorize a non-gating execution spend |
| `ANDON-D3-EXEC-HARNESS-01` | Materialize the exact adapter, mapping ledger, schemas, negative corpus, and two independent reproductions | They do not exist in the reviewed release and are forbidden before freeze |
| `ANDON-D3-EXEC-RESOURCE-01` | Bind and independently test the OS/runtime confinement mechanism | Numeric caps without enforcement are prose |
| `ANDON-D3-EXEC-TRUST-01` | Provision exact signing/trust-root/revocation identities and verify test receipts | Hashes are not trusted receipts |
| `ANDON-D3-Q5-01` | Keep Q5 absent in this version; any future Q5 requires a separate full SP-2 Boolean packet | No universal Q5 executable surface exists |

Any choice that adds an oracle, semantic comparator, Q5, multi-step path
meaning, cumulative budget law, retry, or qualification credit is outside this
packet and returns that scope to Maybe/Mu.

## 12. Gate disposition

| Gate or claim | Disposition |
|---|---|
| D3 materialization | Independently reported at Rune `011bf11`; not execution |
| Execution packet | Candidate external packet only |
| Q2 executable | Exact proposed bytes bound; uninvoked |
| Q2 adapter/harness | Absent |
| 150,000 mapping | Total mechanical rule proposed; ledger absent; zero path/RunWord credit |
| Oracle/comparator | Empty registry |
| Q5 | Empty namespace; HOLD |
| Candidate invocations | `0` |
| Q2 invocations | `0` |
| Q5 invocations | `0` |
| Qualification credit | `0` |
| D3 verdict | **HOLD** |

Disposition: **RETURN FOR INDEPENDENT REVIEW.** Review must verify every Git
object and digest, reproduce the total mapping rule without invoking Q2, test
that the empty oracle/Q5 registries cannot be promoted, challenge cap and
restoration semantics, and return all dissent. No push, Rune mutation,
compiler change, harness materialization, candidate invocation, or execution
is authorized by this artifact.
