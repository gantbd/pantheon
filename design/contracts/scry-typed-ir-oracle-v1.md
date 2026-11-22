# Scry typed-IR oracle schema v1

Status: bounded qualification contract for Pantheon Stage-0 only  
Scope: the exact `pantheon-recursive-frame-settlement` and `pantheon-sovereign-effect-settlement` Scry artifacts  
Nonclaim: this contract does not prove that Scry correctly interprets Rune meaning

## Purpose

This document defines the complete S-expression subset accepted by Pantheon's independent Stage-0 oracle. The parser must be implemented independently of Rune `shared::ir`, Smith, generated controllers, and Pantheon's adapter. The fresh fixture bytes must first equal fresh Scry output and match the typed-IR lineage embedded by Smith.

Contract identity label: `scry-typed-ir-oracle-v1`  
Digest contract label: `framed-obligation-sha256-v1`  
Observation contract label: `stage-zero-oracle-observation-v1`

## Lexical grammar

The complete input is UTF-8 and contains exactly one list form followed only by ASCII whitespace.

```text
document = whitespace* actor whitespace* EOF
actor    = "(" whitespace* "actor" whitespace+ atom
           (whitespace+ value)* whitespace* ")"
list     = "(" whitespace*
           (value (whitespace+ value)*)?
           whitespace* ")"
value    = atom | string | list
```

ASCII whitespace is space, tab, carriage return, or line feed. Comments, quote shorthand, dotted pairs, byte strings, character forms, vectors, numeric interpretation, multiple top-level forms, NUL bytes, and non-whitespace trailing bytes are forbidden.

Atoms are nonempty ASCII tokens containing only letters, digits, `_`, `-`, `.`, `:`, `/`, `+`, or `?`. Atoms remain strings; the parser performs no numeric or boolean coercion.

Strings begin and end with `"`. Unescaped control bytes are forbidden. The only escapes are `\\`, `\"`, `\n`, `\r`, `\t`, and `\b`. Escape decoding occurs before schema validation and digest framing. Malformed or unterminated escapes and strings refuse.

## Resource contract

The parser refuses when any limit would be exceeded:

| Dimension | Maximum |
|---|---:|
| bytes per fixture | 49,152 |
| nesting depth | 32 |
| atoms plus strings | 4,096 |
| decoded bytes per string | 8,192 |
| states | 16 |
| events | 32 |
| transitions | 32 |
| postcondition states | 16 |
| derived obligations | 96 |
| candidate or edge allocation | 32 |

All counters and length calculations use checked arithmetic. A limit refusal is distinct from malformed syntax or semantic-schema refusal.

## Closed actor schema

The root is exactly:

```text
(actor MACHINE SECTION...)
```

`MACHINE` is one atom. The following sections occur exactly once in this exact order, and no other top-level section is accepted:

1. `(states STATE+)`
2. `(initial STATE)`
3. `(events (event EVENT)+)`
4. `(compass (intent STRING) (values ATOM+) (outcomes STRING+))`
5. `(narrative NARRATIVE-CLAUSE+)`
6. `(rune-source VALUE)`
7. `(rungs (rung STATE RUNG)+)`
8. `(postconditions POSTCONDITION+)`
9. `(transitions TRANSITION+)`

`compass`, `narrative`, and `rune-source` are completely parsed and bounded but do not contribute oracle expectations. Compass clauses are exactly `intent`, `values`, and `outcomes` in that order with no trailing values beyond their declared arity. Narrative contains exactly these clauses, once each and in this order: `who`, `what`, `when`, `where`, `why`, `how`, `extent`, `examples`; each has at least one atom or string. `rune-source` contains exactly one fully parsed value.

## Semantic sections

State and event names are unique. `initial` names one declared state. The declared event set equals the transition event set exactly in both directions.

Each rung is exactly:

```text
(rung STATE compelled)
(rung STATE choose)
```

Each state with outgoing transitions has exactly one rung. Terminal states have no rung. A `choose` state has unique transition destinations. A `compelled` state has exactly one outgoing transition.

Each postcondition is exactly:

```text
(postcondition (state STATE) (STRING+))
```

There is exactly one postcondition per declared state, including terminal states. State references are valid. Outcome order is preserved. Duplicate, empty, unknown, or trailing clauses refuse.

Each transition is exactly:

```text
(transition
  (from STATE)
  (to STATE)
  (on EVENT)
  (precondition STRING))
```

All four clauses occur once in that order. Source, destination, and event references are declared. Transition order is preserved. Duplicate edges, clauses, unknown clauses, missing clauses, empty preconditions, and trailing content refuse.

The admitted pair contains exactly 21 transitions: 11 recursive-frame transitions and 10 sovereign-effect transitions. This count is evidence, not a parser shortcut; exact fixture identity and full set comparison remain mandatory.

## Oracle derivation

For each selected transition, the expected evaluated obligation set is:

1. every outgoing transition precondition from the selected source state, in typed-IR transition order; then
2. every postcondition outcome of the selected destination state, in typed-IR outcome order.

Each public obligation key carries the machine and UpperCamelCase source, destination, and event names, plus kind and digest. UpperCamelCase conversion independently splits the normalized atom at `-`, rejects empty segments, uppercases the first ASCII letter of each segment, and preserves remaining ASCII letters or digits.

## Framed obligation digest v1

For each of these six decoded normalized UTF-8 values, in order:

1. machine atom;
2. source-state atom;
3. destination-state atom;
4. event atom;
5. literal `precondition` or `postcondition`;
6. decoded expression string;

append the unsigned 64-bit big-endian byte length followed by the exact UTF-8 bytes. SHA-256 the concatenation and render lowercase hexadecimal prefixed with `sha256:`.

Serialized S-expression lexemes, quoting, whitespace, source paths, and un-decoded escape bytes never enter the digest.

## Exact comparison and mutation contract

Qualification requires bidirectional equality of machine, state, event, rung, edge, obligation, destination, and generated-signal sets between the oracle and direct controller discovery, followed by adapter evaluation against the frozen oracle expectations.

Tests cover every declared state, terminal `NoEligibleTransition`, choose and compelled behavior, ineligible selection, duplicate choice destinations, and isolated mutations of fixture identity, source, destination, event, rung, obligation kind, expression, digest, missing edge, extra edge, terminal edge, controller result, and adapter mapping. Expected truth is never regenerated from a mutated value.

## Observation contract

A bounded observation may contain only contract/tool/fixture/oracle/test identities, closed stage and outcome labels, state/edge/obligation/case counts, one closed mutation-axis label, duration, resource-error, saturation, and closed error class. It contains no source or IR bytes, expressions, paths, generated code, evaluator evidence, or arbitrary error prose. Host aggregation is diagnostic and cannot change a verdict.
