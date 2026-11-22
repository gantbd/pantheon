# Daimon minimum-seam dispatch evidence contract — admission candidate

Date: 2026-11-21  
Disposition requested: **ADMIT DESIGN ONLY**

## Purpose

This packet turns the admitted refusal-fidelity decision table into one
canonical, provenance-preserving dispatch evidence contract for the first
breadth proof. It does not implement the contract or authorize projection,
provider dispatch, integration, runtime, or rollout.

## Immutable inputs

- Moira FSM `35e25c4766b8aa559fb4659dd35d483f49e1eb54d08810d371ccd0c330b7ad37`
- Moira TEST `c9aad927e8f1fafec5ac2958766a0e7e3a811ed42c1faf5754aea771fe361b11`
- Moira instrumentation `8dbfe434e2fb835129f452ffe472d5e003c96b3d3a9fd5c850c1d6bb8cbc80f8`
- Moira oracle `73c0d5c6e23a199c4452bf962008d1ca48635998f9e4936bab0b1ca50f946611`
- Moira threat register `22b09460509038d2fbc843e7c07a0ff37c8660c20afc02a1363bc1f328dfd658`
- Moira owner packet `bc4eed1ae6d342e51eb2728128f6a061698702f73a6242333da272fdda768d4c`
- Aegis V2 packet `cf41338cf66b4607ae2a62ded8d3ba9a8b4e0916cfb0524e87ff88e3ef8ad818`
- Daimon reviewed decision table `2f46cdf4c27c32413925132b6da1101b16083be341668c8bcf50a9341583dd13`
- Bound Daimon V2 CODE Rune `c7a6fb381e16ef287d1e78750a6fc946c78dd9a71e441850de5341c290fc4330`
- Bound Daimon V2 TEST Rune `87c4053c2ed8301e1f3465f9cc1367ee4948413e6b0a67d0e1f298f6a0ffa1c9`
- Bound Daimon V2 review `f66d7dc34ffd92ff409b1bd1c73f587c2aa32acdeb26334cf5154b042a13c747`
- Full Heartbeat+Fail Blocked receipt `abc1c335db5f02b66f11cb22d79a36d4d834aa67a7c6d55a89750cfad219c569`

## Candidate artifacts

| Artifact | SHA-256 | Validation |
|---|---|---|
| `design/runes/daimon-minimum-seam-dispatch-evidence.machine.rune` | `1b4b3dc28a8ff72a3653f000fb093652890fbf5a3b21f244167336a6b556cd29` | `smith fmt --check` PASS; Scry PASS |
| CODE Scry IR, private `/tmp/daimon-minimum-seam-dispatch-evidence.ir` | `3a2aa7cf9f1d06b3867ad244663854ca7e8dce76960687a3e9cd7bf83a6b5dbe` | exact-source parse output; not published |
| `design/runes/daimon-minimum-seam-dispatch-evidence-tests.machine.rune` | `1689514351e4f3bac7713fab5f5064f9b339c7687cddcad5a2bbaf0b63925b71` | `smith fmt --check` PASS; Scry PASS |
| TEST Scry IR, private `/tmp/daimon-minimum-seam-dispatch-evidence-tests.ir` | `46c2442623ebda15e1b89839fffe168b8d21ad4a99f2014b9101d9e92ea0640d` | exact-source parse output; not published |
| `design/contracts/daimon-minimum-seam-dispatch-evidence-instrumentation.json` | `117d474b21f04d2091d7256fdf0c77743f3141754c3d27750ac640e36bf3bd57` | JSON validation PASS |
| `design/evidence/daimon-minimum-seam-dispatch-evidence-threat-register.md` | `4d596c60567190ee1cad2ffab5206c196909f733d23250b8da499166e799fe7b` | design review input |

No compatibility, Smith projection, Rust compilation, semantic test, or runtime
claim is included; those are later gates.

## Admitted semantic shape

The owner contract preserves these facts monadically through every boundary:

1. exact authority decision and receipt;
2. exact stage: authority, readiness, predispatch, started, terminal, settlement,
   or client observation;
3. provider calls: `zero-owner-proven`, `one-started`, or honest `unknown`;
4. effect certainty: `absent`, `definitive`, or `unknown`;
5. typed refusal class without text or caller inference;
6. definitive `Completed`, `Failed`, `Cancelled`, or `TimedOut` without collapse;
7. immutable operation, execution, attempt, invocation, result, and owner-receipt
   correlations.

`NotSent` exists only when a typed transport-owner receipt and direct ledger
prove no provider call started. Any ambiguity, provenance loss, impossible
reply, contradictory receipt, or possible started effect becomes
`OutcomeUnknown` and `FenceUncertain`. There is no retry, fallback, resend, raw
client extraction, or Daimon settlement authority.

## Proof obligations before projection admission

- Reproduce every immutable parent and owner-source identity.
- Bind a closed manifest and exact V2 mapping/profile digest.
- Derive TEST and instrumentation before any CODE projection.
- Use independent literal fixtures; never import implementation mappings.
- Prove all admitted predispatch rows with direct zero-call owner ledgers.
- Prove a started call cannot become `NotSent` under transport loss.
- Prove all four definitive terminal classes and all identity correlations.
- Kill bounded ambiguity, replay, duplicate, late, mixed-version, wrong-stage,
  wrong-count, and raw-client mutants.
- Prove observation drop, duplication, delay, reorder, and forgery cannot change
  owner truth.
- Fail closed with zero output on unsupported source, construct, digest, or
  qualification evidence.

## Owner-source reality and residuals

Current owner hashes remain:

- Daimon protocol `22ddbcdbcb84b9a8f06bbefefd694e58174ec18f1b818680a69390c6c9e94d64`
- Daimon client `65e8c587ad389e47336db0376babc6a8bbc9e1018bd4f9b56017e77f538d22eb`
- Daimon service `777984f8cbff3656bb1dda0b8daf2983208944f5e7fa08e64d7515f5243725cb`
- Daimon model service `e8295f1cddcd823d2fbfd3c4d1290f443f18284ea251496bd6af9a30d7fb78a8`
- Daimon host `94037809565ac6e16d82e83bbcaa669c5021fdbb69274718184d68345dbed5b2`
- Daimon Aegis adapter `60888205506095f07dc5617f348fe3ea506ea69636983e8a9556c44d1dda1128`
- Daimon local daemon `d7230e37bb6d5bf8c6d8e542f9e141429727e3691efbed23c757170f85025370`
- Hestia protocol `97a56fc0bc999db7a17df36c6dcb4125686bad43c910f584bcbda94fbd056641`

Current Daimon is runtime-ineligible because authority and client surfaces
collapse distinctions, raw ports are extractable, and the public model path
cannot prove `NotSent` versus started effect. Current Hestia readiness proves an
endpoint observation only, not model conformance or work success. These are
proof obligations, not reasons to weaken the contract.

## Instrumentation and economics

RED, USE, golden, and cost signals are content-free, bounded-cardinality,
lossy, noncausal, and nonauthoritative. Direct owner receipts and provider
ledgers are the only semantic proof.

Digest checks, literal fixture generation, call-ledger comparisons, mutation
execution, and receipt assembly are deterministic or low-inference mechanical
work suitable for a constrained local model after Hestia readiness is
owner-proven. Hestia remains `owner_unavailable`; no local-model execution or
savings claim exists. Semantic admission, unknown-effect disposition, and
security acceptance remain accountable-owner and independent-IV&V work.

## Nonclaims

- No Smith/Forge projection, Rust, adapter, runner, protocol, daemon, provider,
  Hestia, Aegis, Moira, Chronos, Agora, or Oculus runtime was changed.
- No semantic case, mutant, provider ledger, process, fixture, or model ran.
- Scry success proves parseability, not executable semantics.
- No implementation, integration, breadth-run readiness, task mutation,
  production, human go/no-go, or rollout is claimed.

## Requested owner disposition

Admit the five-artifact contract for design only, or return exact semantic
corrections. If admitted, the next program gate is independent projection-plan
admission against these immutable identities; implementation remains
unauthorized until that separate gate.
