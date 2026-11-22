# Minimum-spine projection candidate — no-semantic-delta ledger

Date: 2026-11-21

Disposition: mechanical correction for accountable Moira re-review. This
ledger does not admit design, projection, implementation, qualification,
integration, runtime, or rollout.

## Bound owner receipts

| Owner receipt | SHA-256 |
|---|---|
| `design/evidence/aegis-v2-minimum-seam-owner-admission.md` | `7cf9c84ae320038e28f0df145123ae8dfc5c39d50965ba09dd2b8b2678d25e1e` |
| `design/evidence/daimon-minimum-seam-dispatch-evidence-owner-admission.md` | `e5c8c6602f38f2e647ef3445c3dc2585d8c5670fd4bbd4d3e302e74da2c21c56` |

Both hashes reproduced byte-exact before the correction. The receipts are now
first-class closed-manifest inputs rather than inferred concurrence from their
candidate packets.

## Exact mechanical delta

The prior candidate identities were:

| Artifact | Prior SHA-256 | Corrected SHA-256 |
|---|---|---|
| CODE Rune | `b8e15997c9eff210096c59b884455bbccf21c63c17f5760d3dcb7c0d3acacf8b` | `66f0e878e49ed0a9e4ec3894f7edd50d3c6a014a2a49275aa97984c0b72441b3` |
| TEST Rune | `15506d7b228ff644275d66fef0ed6e4ee8d7d415128f6b4d506b2ef128c407b7` | `8aeb85658fee09506f31a001c0032a466d9e9b35a4575d0c86e9c45ad5c7d9c7` |
| CODE Scry IR | `5ed0634e0ee4e79c917ce5a5959b14ce4b9cc668e5451713d7364a1bd3be2b12` | `95b8ed436f070e49a188df007cbcf7642c8f4de1308461995cbc692ce357b9c8` |
| TEST Scry IR | `7b5e052eda04635ac2fbaf1378a8e64127e5639170464205c4e713be425ae695` | `66ed4c27ab9ab0f1f4b584a7945478e3c2a5eb1d6600c34b78bfbb9f3bfd006b` |
| Instrumentation | `d56bec99a01d5076d96d157e463b621d0d91c0eedb1b806e9f2931651ba5bbb9` | `109264e593a9960d12613718d74c1fe8d4e25c92c1514458bc74c9109538409f` |
| Qualification oracle | `6c4e074ac805f8537cf112a19200c64c84a707833a2ab70b329ae74c4480f45f` | `1d53f91d543a3d03705f56893554fc3bf64e361e61b9e45c9f9898579111a428` |
| Threat register | `58778c91c468eb37aabd74418064077e9ce43badd5d31f854a199e7caf703b0d` | `f8f36cb51f67c211cfb96f72bb6322dd93f0f4595290ab6c34047b1cef70c21e` |
| Closed manifest | `677a2096e7b915b7321023f28263254bbacb5322ccf5066646c8f3baedfd8166` | `e996918d54e116a827236e79065174547d709b79d234fe1b05a83fdafd149b61` |

Only these already-owner-admitted facts were made explicit:

1. Aegis and Daimon accountable owner receipts are immutable inputs.
2. Deadline arithmetic uses one owner `EngineTime` domain and requires
   `checked_add(attempt_deadline, safety_margin) < retained_owner_expires_at`.
   Equality, overflow, mixed clocks, missing expiry, converted expiry, or
   reconstructed expiry refuses before Claim.
3. The complete owner-admitted settlement table is literal:
   - `Completed -> Complete`;
   - `Failed -> Fail(Execution, Retry, execution)`;
   - `Cancelled -> Fail(Policy, Terminal, policy)`;
   - `TimedOut -> Fail(ResourceUnavailable, Retry, resource-unavailable)`;
   - exact Aegis policy denial plus proven zero effect ->
     `Fail(Policy, Terminal, policy)`;
   - owner-proven unavailable/not-ready or direct-ledger `NotSent` with zero
     calls -> `Fail(ResourceUnavailable, Retry, resource-unavailable)`;
   - typed invalid work plus zero effect ->
     `Fail(InvalidWork, Terminal, invalid-work)`;
   - unclassified zero-effect refusal -> Active + Andon + owner reconciliation;
   - unknown authority/effect -> `FenceUncertain`;
   - lost Complete/Fail/Fence reply -> `OutcomeUnknown`, no resend, owner
     reconciliation.
4. Five distinct negative fixture/mutant pairs were added for settlement
   mapping collapse, unclassified-to-Fail, inferred zero effect, accountable
   owner-receipt substitution, and cross-owner correlation substitution.

The original 16 fixtures and 16 mutants remain unchanged. The corrected suite
declares 21 fixtures and 21 mutants. None was executed.

## Explicit non-delta statement

No new semantic class, owner authority, transition, retry, fallback, raw-client
surface, Heartbeat operation, long-running lease, compiler feature, projection
route, provider behavior, settlement authority, Chronos status, or rollout
right was introduced. The correction only makes existing accountable-owner
decisions total, mechanically checkable, and substitution-resistant in the
composed design candidate.

The full Heartbeat+Fail route remains Blocked under
`abc1c335db5f02b66f11cb22d79a36d4d834aa67a7c6d55a89750cfad219c569`.
Hestia remains `owner_unavailable`; Chronos remains `not_ready`.

## Hard nonclaims

No fixture or mutant execution, Smith projection, compatibility proof,
generated adapter/runner, provider call, owner call, integration, runtime,
Oculus delivery, Chronos mutation, readiness, deployment, or rollout occurred.
