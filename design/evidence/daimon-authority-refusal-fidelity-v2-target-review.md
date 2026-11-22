# Daimon authority-refusal-fidelity V2 target review

Date: 2026-11-21  
Scope: design-only additive target mapping; no Rust mutation or rollout

## Disposition

The paired CODE and TEST Runes are **projection-ready as a design input only**
after independent review identified and correction closed missing failure edges
from model projection to agent fencing and from agent projection to client
fencing. Smith compatibility is evidence that the Rune semantics are
projectable, not evidence that current Daimon satisfies them.

The current Daimon target remains ineligible: only `expired` survives the full
path today, the host exposes only `Denied`, `Expired`, and `Unavailable`, and
downstream service/agent mappings collapse additional distinctions.

Independent adversarial review initially returned `HOLD_FOR_CORRECTION` because
the CODE machine had no legal semantic-fence edge for a failure first detected
after a valid model projection or after a valid agent projection. The corrected
CODE adds both edges; the TEST machine independently drives both boundary
families. Re-review returned **ADMIT for design progression only**, with no
runtime, implementation, production projection, or rollout acceptance.

## Canonical artifacts and results

| Artifact | SHA-256 | Result |
|---|---|---|
| `design/runes/daimon-authority-refusal-fidelity-v2-target.machine.rune` | `c7a6fb381e16ef287d1e78750a6fc946c78dd9a71e441850de5341c290fc4330` | `smith fmt --check` PASS; Scry PASS; Smith Rust compatibility `complete`, `unsupported=[]` |
| CODE Scry IR, private `/tmp/daimon-v2-code.ir` | `0779841f2891c9cdd9a3024e5b919196f5f9b3bb524de25daa57b8a7781fc924` | exact-source parse result; not published |
| `design/runes/daimon-authority-refusal-fidelity-v2-target-tests.machine.rune` | `87c4053c2ed8301e1f3465f9cc1367ee4948413e6b0a67d0e1f298f6a0ffa1c9` | `smith fmt --check` PASS; Scry PASS; Smith Rust compatibility `complete`, `unsupported=[]` |
| TEST Scry IR, private `/tmp/daimon-v2-test.ir` | `890f513ef3699220987286caf3c1c771b2bba5c5692dc24e173bd74a737947eb` | exact-source parse result; not published |

Commands used:

```text
../rune/bin/smith fmt <CODE-or-TEST>
../rune/bin/smith fmt --check <CODE-or-TEST>
../rune/bin/scry <CODE-or-TEST>
../rune/bin/smith compatibility <CODE-or-TEST> --target rust --scry ../rune/bin/scry
git diff --check -- <CODE> <TEST>
```

No `smith compile` was run and no Rust was generated or edited.

## Smallest additive design

The existing server-first `DAIMONW1` session-opened frame is immutable. A V2
client offers the exact `authority-refusal-fidelity-v2` capability only after
that frame and before any authority-bearing request. New `DAIMONW1`
transport-control frame kinds 9 and 10 carry the offer and disposition before
either a `DAIMONW1` model request or a `DAIMONA2` agent request. A legacy client
sends its existing request immediately and follows the identical V1 path.

The offer is required, not preferred, and binds the session, component family,
version, exact mapping digest, and operation identity. Missing support, a
legacy-peer close, any mismatch, or an uncertain negotiation is a compatibility
refusal/fence with `authority_request=0` and `provider_call=0`. There is no
automatic V1 fallback.

Live Dendrite reconciliation classifies the missing cross-machine composition
law as an `interaction-candidate`, while rune-authoring, task-agent journey,
instrumented TDD, and corpus reconciliation are current but inactive routing
gaps under bounded-agent-development. The V2 target therefore stops at a
versioned exact child receipt/refusal. It deliberately contains no parent-saga
transition, priority, settlement, or orchestration authority; a generic future
composition interaction may consume the evidence without being hardcoded here.

The model and agent refusal families append the same authority-specific tags:

| Tag | Canonical class |
|---:|---|
| 21 | principal-mismatch |
| 22 | authority-context-mismatch |
| 23 | policy-denied |
| 24 | invalid-request-or-scope |
| 25 | expired |
| 26 | revoked |
| 27 | stale-epoch |
| 28 | unknown-grant-or-session |
| 29 | wrong-owner |
| 30 | capacity |
| 31 | identity-or-request-exhaustion |
| 32 | unavailable-before-send |
| 33 | outcome-unknown-after-send |
| 34 | invalid-or-impossible-reply |
| 35 | fenced |

Existing tags 0 through 20 retain their exact current bytes and meanings. A V1
decoder must reject 21 through 35. A V2 decoder may use them only on an exactly
negotiated connection. `OutcomeUnknownAfterSend` fences the original authority
operation and never grants retry permission.

## Current-source evidence that shaped the design

- `../daimon/crates/daimon-wire/src/lib.rs` uses the fixed magic `DAIMONW1`,
  server-first `SESSION_OPENED` kind 3, and already allocates kinds 1 through 8.
- `../daimon/crates/daimon-local-daemon/src/unix.rs` writes the session-opened
  frame immediately after authentication and before reading requests.
- `../daimon/crates/daimon-wire/src/lib.rs` maps model refusals to tags 0 through
  20; `src/agent.rs` independently uses `DAIMONA2` and maps agent refusals to
  tags 0 through 20. The V2 negotiation is therefore transport control, not an
  agent application frame.
- `../daimon/adapters/daimon-aegis/src/lib.rs` currently maps every Aegis client
  transport error to `Unavailable`, preserves only `Expired`, and maps every
  other accepted or refused outcome to `Denied`.
- Aegis protocol already distinguishes `UnknownSession`, `UnknownGrant`,
  `GrantOwnedByAnotherSession`, `InvalidScope`, `StaleEpoch`, `Capacity`,
  `Exhausted`, `Revoked`, `Expired`, `NotAuthorized`, and `InvalidInput`.

## Threat and mutant obligations

The TEST Rune requires independent literal fixtures rather than importing the
implementation's mapping table. It covers tag collisions and swaps, unknown and
truncated frames, trailing bytes, mixed V1/V2 mode, wrong session/family/version/
digest/operation, duplicate or late negotiation, provenance substitution,
impossible accepted Aegis decisions, negotiation uncertainty, and every
provider-call-zero row. It separately starts from a valid model projection and
mutates the agent layer, then starts from a valid agent projection and mutates
the client layer, proving the first detecting boundary has a legal semantic
fence. Telemetry drop, duplication, delay, reorder, and forgery must not affect
semantic outcomes.

## Corpus lessons suitable for Dendrite

1. Append-only wire tags are necessary but insufficient: the semantic profile
   must be negotiated before a peer can safely emit or interpret them.
2. When an old handshake is server-first and byte-contractual, a post-handshake
   pre-request required-capability exchange is a smaller additive seam than
   changing the handshake or inferring peer support.
3. A required semantic capability must never be expressed as a preference.
   Missing, mismatched, or uncertain support refuses before effects; downgrade
   is semantic loss, not compatibility.
4. Transport `NotSent` and `OutcomeUnknown` belong in different lattice cells.
   Only the former may support a future separately governed re-offer; neither
   permits a provider call during initial authority handling.
5. Roundtrip tests that share the implementation mapping are not independent
   proof. Literal tag fixtures, a direct provider ledger, and one-mutant-per-
   dimension tests are required.
6. Cross-machine composition is a generic interaction over exact child receipts,
   not a reason to make each child machine a monolith. Child contracts must
   expose sufficient provenance while refusing parent-saga authority.

These are proposed corpus lessons only. They have not been written to or
confirmed through Dendrite because the live SME-plan registry remains typed
`sme_plan_unavailable`; no corpus-ingestion claim is made.

## Proposed Chronos friction candidates

These are candidates, not forged task records or statuses:

- Add a qualified protocol-capability negotiation primitive reusable by Daimon
  model and agent connections without changing legacy handshakes.
- Add a checked append-only tag ledger and golden-byte compatibility oracle for
  every Daimon wire family.
- Preserve Aegis local-client `NotSent`, `OutcomeUnknown`, codec, owner, and
  fenced dispositions through the public client/adapter boundary.
- Add an independent provider-call ledger fixture available to refusal tests.
- Repair the live Dendrite registry/content readiness path so admitted formal
  design lessons can be retrieved and confirmed through Pantheon.
- Qualify a Vellum exact-source publication route for existing canonical Runes;
  the current Rune-author request dialect cannot carry refs or epistemic tier.

## Nonclaims

- No production Daimon code was changed.
- No Rust was generated.
- No real process demonstrated V2 negotiation or all fifteen mappings.
- No Vellum publication occurred.
- No Dendrite corpus update was confirmed.
- No Chronos task or status was created.
- No human acceptance, go/no-go, or rollout decision is implied.
