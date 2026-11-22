# Daimon authority-refusal fidelity private projection packet

Status: exact CODE and TEST Runes are structurally proven; direct Smith
controller buffers compile; Pantheon's exact-existing-source route is typed
`refused`; target Daimon mapping is incomplete; production projection and
publication are withheld.

No Rust was written into Pantheon or Daimon. The Smith outputs and compiled
libraries exist only as private `/tmp` buffers for this run and are not an
implementation patch.

## Canonical inputs and direct deterministic proof

| Artifact | SHA-256 | Result |
| --- | --- | --- |
| `design/runes/daimon-authority-refusal-fidelity.machine.rune` | `e11ab4abc6481a0ce29f7c3e649a3c8bd6acd27fe32dcf2051fd900d4679e859` | `smith fmt --check` PASS; Scry PASS; Rust compatibility `complete`, `unsupported=[]` |
| CODE Scry IR | `59d1a3e3a76e572952db305c412f2156ef0871232cbb7aecd4fd6a84e655893e` | closed typed IR |
| private CODE Smith buffer | `1f40abc6218b58208acbf4d295ce4d8d5f3082b505fe8203eaa6ce233d729e99` | 1,384 lines, 82,616 bytes; `rustc --crate-type lib` PASS |
| `design/runes/daimon-authority-refusal-fidelity-tests.machine.rune` | `bf71b5328d88a47a2ba86ae3052d806188c2394b98df3905ca65d4b8b1e8c81c` | `smith fmt --check` PASS; Scry PASS; Rust compatibility `complete`, `unsupported=[]` |
| TEST Scry IR | `82f5988c3d22e5c4dc9f270cca071a4eb9ab4ed962e3d9df44f18d56a5c1a2a5` | closed typed IR |
| private TEST Smith buffer | `f00bf3161173d87b7263982dbe77e08a8836f1d8353302b405bf4ae0ec0598bd` | 1,938 lines, 119,594 bytes; `rustc --crate-type lib` PASS |

The compiled private library hashes were
`415e38780c8096ca64af8af8a02c4e98bd8b66db8dc919043dabb4477289f359`
and
`295042d322358dfd7282c63b8ee765f43523460c80c0afeb9cbc264d3328c462`.
They prove only that Smith's generic controller projection compiles. They do
not implement Daimon host, protocol, wire, agent, client, tests, or effects.

## Pantheon Rune-author disposition

The capability probe
`design/requests/daimon-authority-refusal-fidelity-exact-source.rune-author.json`
has SHA-256
`562639bf8348ddcab2198b7ea4c0055debe81981bc095eb8cdd614a6a1746ac3`.
It binds both exact existing sources and asks the Pantheon-owned Rune-author
boundary to preserve them rather than reconstruct a weaker topology.

Pantheon made one bounded request through `rune.author.v1` and returned an owner
refusal:

- status: `refused`, `complete=false`
- machine state: `author_refusal_returned`
- path: `$.exact_sources`
- reason: `unknown field`
- adapter errors: `0`; owner requests: `1`
- response SHA-256:
  `917e1a8b0374dad7c8058dcf6ab312128eb8ed1ad4ba5f58fb80cc153e0dfbc9`
- `oculus_published=false`

This is the correct result. Rune-author version one accepts structured topology
JSON but cannot accept exact existing source, structural refs, or
`epistemic-tier`. Reconstructing these machines through that dialect would
erase canonical semantics. The private direct Scry/Smith buffers are retained
as diagnostic projection evidence, not relabelled as a Pantheon-qualified
packet or published through Vellum.

## Semantic diff against current Daimon

Current target identities:

| Boundary | SHA-256 |
| --- | --- |
| Aegis adapter | `60888205506095f07dc5617f348fe3ea506ea69636983e8a9556c44d1dda1128` |
| host | `94037809565ac6e16d82e83bbcaa669c5021fdbb69274718184d68345dbed5b2` |
| service | `777984f8cbff3656bb1dda0b8daf2983208944f5e7fa08e64d7515f5243725cb` |
| agent service | `513bb3f21d8ca2725cf166b489f07bf1ce6f6586985bf3bb05e434aa80a951ca` |
| model protocol | `22ddbcdbcb84b9a8f06bbefefd694e58174ec18f1b818680a69390c6c9e94d64` |
| agent protocol | `b7fa1cf575d22579701f02950f6b5d8b2634111272b9a8f33ad10399ac40ecec` |
| model wire | `b19695ef8a7093c1911d445ab566ab2f3ec795806f44e11eb5120c72104bbdc5` |
| agent wire | `3a9786ed9f00fd8fb29d4df60ace8819878c0e065c8732da05d510d53ee10fa8` |
| client | `65e8c587ad389e47336db0376babc6a8bbc9e1018bd4f9b56017e77f538d22eb` |

The target is not semantically mappable yet:

| Canonical safe class | Current target behavior | Disposition |
| --- | --- | --- |
| `principal-mismatch` | Protocols have a principal variant, but adapter principal/context mismatch becomes host `Denied` | incomplete |
| `authority-context-mismatch` | No distinct host/protocol/agent class | missing |
| `policy-denied` | Represented only by generic `AuthorityDenied`, shared with other causes | conflated |
| `invalid-request-or-scope` | Other Aegis refusals and impossible accepted replies become `Denied`; agent fallback becomes `InvalidInput` | conflated |
| `expired` | Host `Expired` reaches model and agent `AuthorityExpired` | preserved |
| `revoked` | No distinct Daimon authority class | missing |
| `stale-epoch` | No distinct Daimon authority class | missing |
| `unknown-grant-or-session` | Authority-session/grant loss is not distinct from Daimon service-session absence | missing/conflated |
| `wrong-owner` | No distinct Daimon authority class | missing |
| `capacity` | Generic protocol capacity exists, but Aegis authority capacity is mapped to `Denied` | conflated |
| `identity-or-request-exhaustion` | Model `Exhausted` exists; agent mapping converts it to `Capacity`; authority exhaustion is not retained | conflated |
| `unavailable-before-send` | Host `Unavailable` exists but service maps it to `AuthorityDenied` | collapsed |
| `outcome-unknown-after-send` | Adapter converts every transport error to `Unavailable`, then service converts it to `AuthorityDenied`; execution outcome-unknown is a different concept | collapsed |
| `invalid-or-impossible-reply` | Unexpected Aegis accepted/refused replies become `Denied` or `Unavailable` | collapsed |
| `fenced` | No public host/protocol/agent refusal class | missing |

Exact loss points are current code, not inference:

- `../daimon/crates/daimon-host/src/lib.rs:35-40` exposes only `Denied`,
  `Expired`, and `Unavailable`.
- `../daimon/adapters/daimon-aegis/src/lib.rs:42-65` maps every transport
  error to `Unavailable`, preserves only Aegis `Expired`, and maps every other
  reply to `Denied`; lines 76-80 also map principal or authority-context
  mismatch to `Denied`.
- `../daimon/crates/daimon-service/src/lib.rs:466-472` collapses host
  `Denied | Unavailable` into protocol `AuthorityDenied`.
- `../daimon/crates/daimon-service/src/agent.rs:2117-2129` collapses multiple
  model refusals again and sends every unmatched class to `InvalidInput`.
- `../daimon/crates/daimon-protocol/src/lib.rs:518-541` and
  `../daimon/crates/daimon-protocol/src/agent.rs:358-381` lack most canonical
  authority distinctions.
- Model wire tags `0..20` and agent wire tags `0..20` are currently allocated
  in `../daimon/crates/daimon-wire/src/lib.rs:895-945` and
  `../daimon/crates/daimon-wire/src/agent.rs:1235-1285`. The design requires
  them to remain byte-stable and requires unique append-only allocation for new
  variants; no allocation has yet been owner-approved.

## Provider-call-zero oracle

The current service ordering is favorable: authority admission occurs at
`../daimon/crates/daimon-service/src/lib.rs:209-212`, attempt validation at
213-215, preparation at 226-233, and the provider call only at 250. A
definitive pre-dispatch authority refusal therefore cannot reach the provider
in the current control flow.

However, the current tests do not prove the required full refusal matrix.
`service_behavior.rs` observes one provider call followed by a later denied
replay, proving no *second* call, not `provider_call=0` for an initially denied
attempt. The canonical TEST Rune requires a direct zero-call oracle for every
safe class, both protocol families, replay, malformed/unknown tags, and every
collapse mutant. That test projection does not yet exist in Daimon.

## Withholding decision and next admissible work

Disposition: `PROJECTION_WITHHELD_INCOMPLETE_TARGET_MAPPING`.

Do not apply either private Smith buffer to Daimon. The buffers are controllers,
not owner integration, and current target algebras cannot preserve fourteen of
the fifteen required distinctions end to end. A safe next packet requires:

1. Aegis and Daimon owners agree the closed safe taxonomy and recovery posture.
2. Existing model/agent wire tag ledgers are frozen and new tags allocated
   append-only.
3. Owner CODE and TEST Runes define exact host, adapter, protocol, wire, agent,
   client, and provider-call-zero projections.
4. Smith forges the resulting Rust and test candidates; no Rust is hand
   authored.
5. Independent mutants prove every collapse, fallback, tag drift, retry, and
   provider invocation is detected before any Vellum change-set or sibling
   mutation is proposed.
6. Pantheon gains a qualified exact-existing-source route and a revision-bound
   derived-artifact proposal route, or the human sponsor explicitly admits a
   bounded alternative without weakening semantic preservation.

## Nonclaims

- No Daimon file, wire tag, test, or runtime was changed.
- No Pantheon-qualified source-preserving projection packet was produced.
- Direct Smith compatibility and compilable controller buffers do not prove an
  implementation mapping, owner effect, provider containment, live process,
  or production readiness.
- The favorable provider ordering is not the required exhaustive zero-call
  test evidence.
- No Vellum publication, Chronos transition, human acceptance, go/no-go, or
  rollout occurred.
