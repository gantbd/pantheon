#[path = "support/stage_zero_scry_oracle.rs"]
mod oracle;

use oracle::{
    OracleActor, OracleEdge, OracleError, OracleErrorClass, OracleMutationAxis,
    OracleObligationKind, OracleOutcome, OracleRung, SCHEMA_SHA256, derive, sha256_prefixed,
};
use pantheon::deterministic::{
    RecursiveFrameSignal, RecursiveFrameState, SovereignEffectSignal, SovereignEffectState,
    StageZeroCandidateAuthority, StageZeroControllerRefusalKind, StageZeroEvidence,
    StageZeroEvidenceVerdict, StageZeroMachine, StageZeroObligationKey, StageZeroObligationKind,
    StageZeroRefusal, StageZeroSelection, StageZeroSignal, StageZeroState, StageZeroTurn,
    StageZeroTurnOutcome, canonical_lineage, describe_stage_zero_turn, evaluate_stage_zero_turn,
};

const RECURSIVE_IR: &[u8] =
    include_bytes!("../design/oracles/pantheon-recursive-frame-settlement.scry.ir");
const EFFECT_IR: &[u8] =
    include_bytes!("../design/oracles/pantheon-sovereign-effect-settlement.scry.ir");
const RECURSIVE_SOURCE: &[u8] =
    include_bytes!("../design/runes/pantheon-recursive-frame-settlement.machine.rune");
const EFFECT_SOURCE: &[u8] =
    include_bytes!("../design/runes/pantheon-sovereign-effect-settlement.machine.rune");
const RECURSIVE_CONTROLLER_SOURCE: &str =
    include_str!("../design/generated/pantheon_recursive_frame_settlement.rs");
const EFFECT_CONTROLLER_SOURCE: &str =
    include_str!("../design/generated/pantheon_sovereign_effect_settlement.rs");
const SCHEMA: &[u8] = include_bytes!("../design/contracts/scry-typed-ir-oracle-v1.md");
const MINIMAL_IR: &str = "(actor m (states s) (initial s) (events (event e)) (compass (intent \"i\") (values v) (outcomes \"o\")) (narrative (who x) (what x) (when x) (where x) (why x) (how x) (extent x) (examples x)) (rune-source x) (rungs (rung s compelled)) (postconditions (postcondition (state s) (\"o\"))) (transitions (transition (from s) (to s) (on e) (precondition \"p\"))))";

#[derive(Clone, Copy)]
struct Fixture {
    machine: StageZeroMachine,
    ir: &'static [u8],
    source: &'static [u8],
    expected_edges: usize,
}

const FIXTURES: [Fixture; 2] = [
    Fixture {
        machine: StageZeroMachine::RecursiveFrame,
        ir: RECURSIVE_IR,
        source: RECURSIVE_SOURCE,
        expected_edges: 11,
    },
    Fixture {
        machine: StageZeroMachine::SovereignEffect,
        ir: EFFECT_IR,
        source: EFFECT_SOURCE,
        expected_edges: 27,
    },
];

#[test]
fn canonical_scry_oracle_matches_controller_and_adapter_for_all_edges() {
    assert_eq!(sha256_prefixed(SCHEMA), SCHEMA_SHA256);
    let mut total_edges = 0usize;

    for fixture in FIXTURES {
        let lineage = canonical_lineage(fixture.machine);
        assert_eq!(sha256_prefixed(fixture.source), lineage.source_sha256);
        assert_eq!(sha256_prefixed(fixture.ir), lineage.typed_ir_sha256);

        let attempt = derive(fixture.ir, OracleMutationAxis::None);
        assert_eq!(attempt.observation.outcome, OracleOutcome::Derived);
        assert!(!attempt.observation.resource_error);
        assert!(!attempt.observation.saturation);
        assert_eq!(attempt.observation.error_class, None);
        let actor = attempt.result.expect("canonical Scry oracle");
        assert_actor_identity(fixture.machine, &actor);
        let edges = actor.edges().expect("bounded oracle edges");
        assert_eq!(edges.len(), fixture.expected_edges);
        assert_eq!(attempt.observation.transitions, fixture.expected_edges);
        assert_eq!(attempt.observation.states, actor.states.len());
        assert_eq!(
            attempt.observation.obligations,
            edge_obligation_count(&edges)
        );
        total_edges += edges.len();

        let controller_edges = materialize_controller_edges(fixture.machine, &actor);
        assert_controller_edge_sets_equal(&edges, &controller_edges);

        for edge in &edges {
            let source = state(fixture.machine, &edge.source);
            let destination = state(fixture.machine, &edge.destination);
            let selection = (edge.rung == OracleRung::Choose)
                .then_some(StageZeroSelection { state: destination });

            let direct = describe_stage_zero_turn(fixture.machine, source, selection)
                .expect("direct generated-controller discovery");
            assert_direct_obligations(edge, &direct);

            let evidence = oracle_evidence(edge);
            let result = evaluate_stage_zero_turn(
                StageZeroTurn {
                    machine: fixture.machine,
                    lineage,
                    state: source,
                    selection,
                    evidence: &evidence,
                },
                &mut (),
            );
            assert_eq!(result.source_state, source);
            match result.outcome {
                StageZeroTurnOutcome::EvaluatedCandidate {
                    destination: actual_destination,
                    generated_signal,
                    authority,
                } => {
                    assert_eq!(state_name(actual_destination), edge.destination);
                    assert_eq!(signal_name(generated_signal), edge.signal);
                    assert_eq!(authority, StageZeroCandidateAuthority::NonAuthoritative);
                }
                other => panic!("oracle-qualified edge refused: {other:?}"),
            }
        }

        assert_terminal_states_refuse(fixture.machine, &actor);
        assert_rung_behavior(fixture.machine, &actor, &edges);
    }
    assert_eq!(total_edges, 38);
}

#[test]
fn oracle_comparison_kills_isolated_semantic_mutations() {
    for fixture in FIXTURES {
        let actor = derive(fixture.ir, OracleMutationAxis::None)
            .result
            .expect("canonical oracle");
        let expected = actor.edges().expect("oracle edges");
        let observed = materialize_controller_edges(fixture.machine, &actor);
        assert!(controller_edge_sets_equal(&expected, &observed));

        let mut missing_edge = observed.clone();
        missing_edge.pop();

        let mut extra_edge = observed.clone();
        extra_edge.push(observed[0].clone());

        let mut terminal_edge = observed.clone();
        let terminal_state = actor.terminal_states()[0].clone();
        let mut injected = observed[0].clone();
        injected.source = upper_camel(&terminal_state);
        terminal_edge.push(injected);

        for (axis, mutated) in [
            (OracleMutationAxis::MissingEdge, missing_edge),
            (OracleMutationAxis::ExtraEdge, extra_edge),
            (OracleMutationAxis::TerminalEdge, terminal_edge),
        ] {
            assert!(
                !controller_edge_sets_equal(&expected, &mutated),
                "axis {axis:?}"
            );
        }

        for axis in [
            OracleMutationAxis::Source,
            OracleMutationAxis::Destination,
            OracleMutationAxis::Event,
            OracleMutationAxis::Rung,
            OracleMutationAxis::ObligationKind,
            OracleMutationAxis::Expression,
            OracleMutationAxis::Digest,
        ] {
            let mut mutated = expected.clone();
            mutate_edge(&mut mutated[0], axis);
            assert!(
                !controller_edge_sets_equal(&mutated, &observed),
                "axis {axis:?}"
            );
        }

        let mut controller_mutation = observed.clone();
        controller_mutation[0].obligations[0].from = "ControllerDrift";
        let controller_axis = OracleMutationAxis::Controller;
        assert!(
            !controller_edge_sets_equal(&expected, &controller_mutation),
            "axis {controller_axis:?}"
        );

        let mut adapter_mutation = observed.clone();
        adapter_mutation[0].signal.push_str("AdapterDrift");
        let adapter_axis = OracleMutationAxis::Adapter;
        assert!(
            !controller_edge_sets_equal(&expected, &adapter_mutation),
            "axis {adapter_axis:?}"
        );

        let mut fixture_bytes = fixture.ir.to_vec();
        let index = fixture_bytes
            .iter()
            .position(|byte| *byte == b'a')
            .expect("fixture contains atom");
        fixture_bytes[index] = b'b';
        assert_ne!(
            sha256_prefixed(&fixture_bytes),
            canonical_lineage(fixture.machine).typed_ir_sha256
        );
        assert_eq!(
            derive(&fixture_bytes, OracleMutationAxis::FixtureIdentity)
                .observation
                .mutation_axis,
            OracleMutationAxis::FixtureIdentity
        );
    }
}

#[test]
fn strengthened_sovereign_oracle_detects_authority_recovery_and_signal_mutations() {
    let canonical = derive(EFFECT_IR, OracleMutationAxis::None)
        .result
        .expect("canonical sovereign-effect IR")
        .edges()
        .expect("canonical sovereign-effect edges");
    let text = std::str::from_utf8(EFFECT_IR).expect("sovereign-effect IR is UTF-8");

    for needle in [
        "atomically re-observes and validates the exact owner-observed current principal standing",
        "pending phase is action-admission-unknown",
        "definitively proves the original operation was not admitted the decision remains unconsumed",
        "consumed-without-same-operation-admission",
        "ReplayHistoryLost do not prove absence",
        "signal-presence-confirmed's outcomes hold",
        "signal-readmission-confirmed's outcomes hold",
        "atomically binding the stable signal-obligation identity",
    ] {
        assert!(
            text.contains(needle),
            "missing canonical semantic axis: {needle}"
        );
        let mutated = text.replace(needle, "semantic-axis-removed");
        let changed = derive(mutated.as_bytes(), OracleMutationAxis::Expression)
            .result
            .expect("well-formed sovereign semantic mutation")
            .edges()
            .expect("mutated sovereign-effect edges");
        assert_ne!(
            changed, canonical,
            "oracle missed semantic mutation: {needle}"
        );
    }
}

#[test]
fn independent_parser_refuses_malformed_noncanonical_and_over_bound_inputs() {
    let oversized = vec![b'a'; 131_073];
    let attempt = derive(&oversized, OracleMutationAxis::FixtureIdentity);
    assert_eq!(attempt.result, Err(OracleError::FixtureTooLarge));
    assert!(attempt.observation.resource_error);
    assert!(attempt.observation.saturation);

    for (input, expected) in [
        (&b"(actor ; comment)"[..], OracleError::UnsupportedAtom),
        (&b"(actor a .)"[..], OracleError::UnsupportedAtom),
        (&b"(actor)(actor)"[..], OracleError::TrailingInput),
        (&b"(actor \"bad\\q\")"[..], OracleError::InvalidEscape),
        (
            &b"(actor \"unterminated)"[..],
            OracleError::UnterminatedString,
        ),
        (&b"(actor (states x)"[..], OracleError::UnterminatedList),
        (&b"(actor\0 x)"[..], OracleError::InvalidSyntax),
    ] {
        let attempt = derive(input, OracleMutationAxis::FixtureIdentity);
        assert_eq!(attempt.result, Err(expected), "input {input:?}");
        assert_eq!(attempt.observation.outcome, OracleOutcome::Refused);
        assert!(attempt.observation.error_class.is_some());
    }

    for mutated in [
        MINIMAL_IR.replacen("(states s)", "(states)", 1),
        MINIMAL_IR.replacen("(events (event e))", "(events)", 1),
        MINIMAL_IR.replacen(
            "(postconditions (postcondition (state s) (\"o\")))",
            "(postconditions)",
            1,
        ),
        MINIMAL_IR.replacen(
            "(transitions (transition (from s) (to s) (on e) (precondition \"p\")))",
            "(transitions)",
            1,
        ),
    ] {
        let attempt = derive(mutated.as_bytes(), OracleMutationAxis::FixtureIdentity);
        assert_eq!(attempt.result, Err(OracleError::MissingValue));
        assert_eq!(attempt.observation.outcome, OracleOutcome::Refused);
        assert_eq!(
            attempt.observation.error_class,
            Some(OracleErrorClass::Schema)
        );
        assert!(!attempt.observation.resource_error);
        assert!(!attempt.observation.saturation);
    }
}

#[test]
fn independent_parser_enforces_each_declared_resource_cardinality() {
    let deeply_nested = format!("{}a{}", "(".repeat(33), ")".repeat(33));
    let long_string = format!("(actor m \"{}\")", "a".repeat(8_193));
    let too_many_values = format!("(actor {})", "a ".repeat(4_097));
    for (input, expected) in [
        (deeply_nested, OracleError::DepthLimit),
        (long_string, OracleError::StringLimit),
        (too_many_values, OracleError::ValueLimit),
    ] {
        let attempt = derive(input.as_bytes(), OracleMutationAxis::FixtureIdentity);
        assert_eq!(attempt.result, Err(expected));
        assert_eq!(
            attempt.observation.error_class,
            Some(OracleErrorClass::ResourceLimit)
        );
        assert!(attempt.observation.resource_error);
        assert!(attempt.observation.saturation);
    }

    let states = (0..17)
        .map(|index| format!("s{index}"))
        .collect::<Vec<_>>()
        .join(" ");
    let events = (0..33)
        .map(|index| format!("(event e{index})"))
        .collect::<Vec<_>>()
        .join(" ");
    let postconditions = (0..17)
        .map(|index| format!("(postcondition (state s) (\"o{index}\"))"))
        .collect::<Vec<_>>()
        .join(" ");
    let transitions = (0..33)
        .map(|index| format!("(transition (from s) (to s) (on e) (precondition \"p{index}\"))"))
        .collect::<Vec<_>>()
        .join(" ");
    for (input, expected) in [
        (
            MINIMAL_IR.replacen("(states s)", &format!("(states {states})"), 1),
            OracleError::StateLimit,
        ),
        (
            MINIMAL_IR.replacen("(events (event e))", &format!("(events {events})"), 1),
            OracleError::EventLimit,
        ),
        (
            MINIMAL_IR.replacen(
                "(postconditions (postcondition (state s) (\"o\")))",
                &format!("(postconditions {postconditions})"),
                1,
            ),
            OracleError::PostconditionLimit,
        ),
        (
            MINIMAL_IR.replacen(
                "(transitions (transition (from s) (to s) (on e) (precondition \"p\")))",
                &format!("(transitions {transitions})"),
                1,
            ),
            OracleError::TransitionLimit,
        ),
    ] {
        assert!(input.len() < 49_152);
        let attempt = derive(input.as_bytes(), OracleMutationAxis::FixtureIdentity);
        assert_eq!(attempt.result, Err(expected));
        assert_eq!(
            attempt.observation.error_class,
            Some(OracleErrorClass::ResourceLimit)
        );
        assert!(attempt.observation.resource_error);
        assert!(attempt.observation.saturation);
    }
}

#[test]
fn independent_parser_refuses_derived_obligation_overflow_and_empty_precondition() {
    let original = std::str::from_utf8(RECURSIVE_IR).expect("fixture UTF-8");
    let pending_outcome = "the exact frame required child identities states cycles pending reasons and owner-linked resolutions remain bound and duplicate child creation is ineligible";
    let expanded_outcome = format!("{pending_outcome}{}", "\" \"x".repeat(64));
    let postconditions = original
        .find("\n (postconditions")
        .expect("authoritative postconditions section");
    let (prefix, authoritative) = original.split_at(postconditions);
    let obligation_overflow = format!(
        "{prefix}{}",
        authoritative.replacen(pending_outcome, &expanded_outcome, 1)
    );
    assert!(obligation_overflow.len() < 49_152);

    let attempt = derive(
        obligation_overflow.as_bytes(),
        OracleMutationAxis::Expression,
    );
    assert_eq!(attempt.result, Err(OracleError::ObligationLimit));
    assert_eq!(attempt.observation.outcome, OracleOutcome::Refused);
    assert_eq!(
        attempt.observation.error_class,
        Some(OracleErrorClass::ResourceLimit)
    );
    assert!(attempt.observation.resource_error);
    assert!(attempt.observation.saturation);

    let transitions = original
        .find("\n (transitions")
        .expect("authoritative transitions section");
    let (prefix, authoritative) = original.split_at(transitions);
    let first_precondition = "the exact admitted base-case predicate holds; well-founded rank is zero; no unresolved child obligation exists; the sovereign-effect law settles every owner action; and the bound return condition is exactly satisfied or refused by current owner-qualified evidence";
    let empty_precondition = format!(
        "{prefix}{}",
        authoritative.replacen(first_precondition, "", 1)
    );
    let attempt = derive(
        empty_precondition.as_bytes(),
        OracleMutationAxis::Expression,
    );
    assert_eq!(attempt.result, Err(OracleError::InvalidSection));
    assert_eq!(attempt.observation.outcome, OracleOutcome::Refused);
    assert_eq!(
        attempt.observation.error_class,
        Some(OracleErrorClass::Schema)
    );
}

#[test]
fn parser_rejects_duplicate_choice_destinations_without_controller_help() {
    let original = std::str::from_utf8(RECURSIVE_IR).expect("fixture UTF-8");
    let transitions = original
        .find("\n (transitions")
        .expect("authoritative transitions section");
    let (prefix, authoritative) = original.split_at(transitions);
    let mutated = format!(
        "{prefix}{}",
        authoritative.replacen("(to children-bound)", "(to leaf-qualified)", 1)
    );
    let attempt = derive(mutated.as_bytes(), OracleMutationAxis::Destination);
    assert_eq!(attempt.result, Err(OracleError::DuplicateDestination));
    assert_eq!(
        attempt.observation.mutation_axis,
        OracleMutationAxis::Destination
    );
}

fn assert_actor_identity(machine: StageZeroMachine, actor: &OracleActor) {
    assert_eq!(actor.machine, machine_name(machine));
    assert_eq!(
        state_name(StageZeroState::initial(machine)),
        actor.initial_name()
    );
    let observed_states: std::collections::BTreeSet<_> = actor
        .states
        .iter()
        .map(|state| upper_camel(state))
        .collect();
    let observed_events: std::collections::BTreeSet<_> = actor
        .events
        .iter()
        .map(|event| upper_camel(event))
        .collect();
    let observed_rungs: std::collections::BTreeSet<_> = actor
        .rungs
        .values()
        .map(|rung| match rung {
            OracleRung::Choose => "Choose".to_owned(),
            OracleRung::Compelled => "Compelled".to_owned(),
        })
        .collect();
    let source = controller_source(machine);
    assert_eq!(
        observed_states,
        generated_enum_variants(source, controller_enum_name(machine, "State"))
    );
    assert_eq!(
        observed_events,
        generated_enum_variants(source, controller_enum_name(machine, "Signal"))
    );
    assert_eq!(
        observed_rungs,
        generated_enum_variants(source, controller_enum_name(machine, "Rung"))
    );
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ControllerEdge {
    source: String,
    destination: String,
    signal: String,
    rung: OracleRung,
    obligations: Vec<StageZeroObligationKey>,
}

fn materialize_controller_edges(
    machine: StageZeroMachine,
    actor: &OracleActor,
) -> Vec<ControllerEdge> {
    let mut observed = Vec::new();
    for source_name in actor.states.iter().map(|name| upper_camel(name)) {
        let source = state(machine, &source_name);
        collect_controller_edge(machine, source, None, &source_name, &mut observed);
        for destination_name in actor.states.iter().map(|name| upper_camel(name)) {
            collect_controller_edge(
                machine,
                source,
                Some(StageZeroSelection {
                    state: state(machine, &destination_name),
                }),
                &source_name,
                &mut observed,
            );
        }
    }
    observed
}

fn collect_controller_edge(
    machine: StageZeroMachine,
    source: StageZeroState,
    selection: Option<StageZeroSelection>,
    source_name: &str,
    observed: &mut Vec<ControllerEdge>,
) {
    let Ok(obligations) = describe_stage_zero_turn(machine, source, selection) else {
        return;
    };
    let evidence: Vec<_> = obligations
        .iter()
        .copied()
        .map(|obligation| StageZeroEvidence {
            obligation,
            verdict: StageZeroEvidenceVerdict::Satisfied,
        })
        .collect();
    let result = evaluate_stage_zero_turn(
        StageZeroTurn {
            machine,
            lineage: canonical_lineage(machine),
            state: source,
            selection,
            evidence: &evidence,
        },
        &mut (),
    );
    let StageZeroTurnOutcome::EvaluatedCandidate {
        destination,
        generated_signal,
        authority: StageZeroCandidateAuthority::NonAuthoritative,
    } = result.outcome
    else {
        panic!("controller discovery succeeded but adapter refused: {result:?}");
    };
    observed.push(ControllerEdge {
        source: source_name.to_owned(),
        destination: state_name(destination),
        signal: signal_name(generated_signal),
        rung: if selection.is_some() {
            OracleRung::Choose
        } else {
            OracleRung::Compelled
        },
        obligations,
    });
}

fn assert_controller_edge_sets_equal(expected: &[OracleEdge], observed: &[ControllerEdge]) {
    assert!(controller_edge_sets_equal(expected, observed));
}

fn controller_edge_sets_equal(expected: &[OracleEdge], observed: &[ControllerEdge]) -> bool {
    observed.len() == expected.len()
        && expected.iter().all(|edge| {
            observed
                .iter()
                .filter(|candidate| controller_edge_matches(edge, candidate))
                .count()
                == 1
        })
        && observed.iter().all(|edge| {
            expected
                .iter()
                .any(|candidate| controller_edge_matches(candidate, edge))
        })
}

fn controller_edge_matches(expected: &OracleEdge, observed: &ControllerEdge) -> bool {
    expected.source == observed.source
        && expected.destination == observed.destination
        && expected.signal == observed.signal
        && expected.rung == observed.rung
        && direct_obligations_match(expected, &observed.obligations)
}

fn assert_direct_obligations(edge: &OracleEdge, direct: &[StageZeroObligationKey]) {
    assert!(direct_obligations_match(edge, direct));
    assert!(
        edge.obligations
            .iter()
            .all(|obligation| obligation.recompute_digest() == obligation.digest)
    );
}

fn direct_obligations_match(edge: &OracleEdge, direct: &[StageZeroObligationKey]) -> bool {
    direct.len() == edge.obligations.len()
        && direct
            .iter()
            .zip(&edge.obligations)
            .all(|(actual, expected)| {
                actual.machine == expected.machine
                    && actual.from == expected.from
                    && actual.to == expected.to
                    && actual.signal == expected.signal
                    && actual.digest == expected.digest
                    && actual.kind
                        == match expected.kind {
                            OracleObligationKind::Precondition => {
                                StageZeroObligationKind::Precondition
                            }
                            OracleObligationKind::Postcondition => {
                                StageZeroObligationKind::Postcondition
                            }
                        }
            })
}

fn oracle_evidence(edge: &OracleEdge) -> Vec<StageZeroEvidence> {
    edge.obligations
        .iter()
        .map(|obligation| StageZeroEvidence {
            obligation: StageZeroObligationKey {
                machine: leak(obligation.machine.clone()),
                from: leak(obligation.from.clone()),
                to: leak(obligation.to.clone()),
                signal: leak(obligation.signal.clone()),
                kind: match obligation.kind {
                    OracleObligationKind::Precondition => StageZeroObligationKind::Precondition,
                    OracleObligationKind::Postcondition => StageZeroObligationKind::Postcondition,
                },
                digest: leak(obligation.digest.clone()),
            },
            verdict: StageZeroEvidenceVerdict::Satisfied,
        })
        .collect()
}

fn assert_terminal_states_refuse(machine: StageZeroMachine, actor: &OracleActor) {
    for terminal in actor.terminal_states() {
        let state = state(machine, &terminal);
        let direct = describe_stage_zero_turn(machine, state, None);
        assert!(matches!(
            direct,
            Err(StageZeroRefusal::Controller {
                kind: StageZeroControllerRefusalKind::NoEligibleTransition,
                ..
            })
        ));
        let result = evaluate_stage_zero_turn(
            StageZeroTurn {
                machine,
                lineage: canonical_lineage(machine),
                state,
                selection: None,
                evidence: &[],
            },
            &mut (),
        );
        assert!(matches!(
            result.outcome,
            StageZeroTurnOutcome::Refused(StageZeroRefusal::Controller {
                kind: StageZeroControllerRefusalKind::NoEligibleTransition,
                ..
            })
        ));
    }
}

fn assert_rung_behavior(machine: StageZeroMachine, actor: &OracleActor, edges: &[OracleEdge]) {
    for (source, rung) in &actor.rungs {
        let source_name = upper_camel(source);
        let outgoing: Vec<_> = edges
            .iter()
            .filter(|edge| edge.source == source_name)
            .collect();
        match rung {
            OracleRung::Choose => {
                assert!(outgoing.len() > 1);
                let preconditions = outgoing[0]
                    .obligations
                    .iter()
                    .filter(|obligation| obligation.kind == OracleObligationKind::Precondition)
                    .cloned()
                    .collect::<Vec<_>>();
                let evidence = oracle_evidence(&OracleEdge {
                    obligations: preconditions,
                    ..outgoing[0].clone()
                });
                let source_state = state(machine, &source_name);
                let result = evaluate_stage_zero_turn(
                    StageZeroTurn {
                        machine,
                        lineage: canonical_lineage(machine),
                        state: source_state,
                        selection: None,
                        evidence: &evidence,
                    },
                    &mut (),
                );
                assert!(matches!(
                    result.outcome,
                    StageZeroTurnOutcome::Refused(StageZeroRefusal::Controller {
                        kind: StageZeroControllerRefusalKind::ChoiceRequired,
                        ..
                    })
                ));

                let ineligible = known_states(machine)
                    .into_iter()
                    .find(|candidate| {
                        outgoing
                            .iter()
                            .all(|edge| edge.destination.as_str() != *candidate)
                    })
                    .expect("one ineligible destination");
                let result = evaluate_stage_zero_turn(
                    StageZeroTurn {
                        machine,
                        lineage: canonical_lineage(machine),
                        state: source_state,
                        selection: Some(StageZeroSelection {
                            state: state(machine, ineligible),
                        }),
                        evidence: &evidence,
                    },
                    &mut (),
                );
                assert!(matches!(
                    result.outcome,
                    StageZeroTurnOutcome::Refused(StageZeroRefusal::Controller {
                        kind: StageZeroControllerRefusalKind::SelectionNotEligible,
                        ..
                    })
                ));
            }
            OracleRung::Compelled => {
                assert_eq!(outgoing.len(), 1);
                let edge = outgoing[0];
                let evidence = oracle_evidence(edge);
                let result = evaluate_stage_zero_turn(
                    StageZeroTurn {
                        machine,
                        lineage: canonical_lineage(machine),
                        state: state(machine, &edge.source),
                        selection: Some(StageZeroSelection {
                            state: state(machine, &edge.destination),
                        }),
                        evidence: &evidence,
                    },
                    &mut (),
                );
                assert_eq!(
                    result.outcome,
                    StageZeroTurnOutcome::Refused(StageZeroRefusal::UnexpectedSelection)
                );
            }
        }
    }
}

fn mutate_edge(edge: &mut OracleEdge, axis: OracleMutationAxis) {
    match axis {
        OracleMutationAxis::Source => edge.source.push_str("Mutated"),
        OracleMutationAxis::Destination => edge.destination.push_str("Mutated"),
        OracleMutationAxis::Event => edge.signal.push_str("Mutated"),
        OracleMutationAxis::Rung => {
            edge.rung = match edge.rung {
                OracleRung::Choose => OracleRung::Compelled,
                OracleRung::Compelled => OracleRung::Choose,
            }
        }
        OracleMutationAxis::ObligationKind => {
            edge.obligations[0].kind = match edge.obligations[0].kind {
                OracleObligationKind::Precondition => OracleObligationKind::Postcondition,
                OracleObligationKind::Postcondition => OracleObligationKind::Precondition,
            }
        }
        OracleMutationAxis::Expression => {
            edge.obligations[0].expression.push_str(" mutated");
            edge.obligations[0].digest = edge.obligations[0].recompute_digest();
        }
        OracleMutationAxis::Digest => edge.obligations[0].digest.push('0'),
        _ => panic!("unsupported mutation {axis:?}"),
    }
}

fn edge_obligation_count(edges: &[OracleEdge]) -> usize {
    edges.iter().map(|edge| edge.obligations.len()).sum()
}

fn leak(value: String) -> &'static str {
    Box::leak(value.into_boxed_str())
}

fn machine_name(machine: StageZeroMachine) -> &'static str {
    match machine {
        StageZeroMachine::RecursiveFrame => "pantheon-recursive-frame-settlement",
        StageZeroMachine::SovereignEffect => "pantheon-sovereign-effect-settlement",
    }
}

fn controller_source(machine: StageZeroMachine) -> &'static str {
    match machine {
        StageZeroMachine::RecursiveFrame => RECURSIVE_CONTROLLER_SOURCE,
        StageZeroMachine::SovereignEffect => EFFECT_CONTROLLER_SOURCE,
    }
}

fn controller_enum_name(machine: StageZeroMachine, kind: &str) -> &'static str {
    match (machine, kind) {
        (StageZeroMachine::RecursiveFrame, "State") => "PantheonRecursiveFrameSettlementState",
        (StageZeroMachine::RecursiveFrame, "Signal") => "PantheonRecursiveFrameSettlementSignal",
        (StageZeroMachine::RecursiveFrame, "Rung") => "PantheonRecursiveFrameSettlementRung",
        (StageZeroMachine::SovereignEffect, "State") => "PantheonSovereignEffectSettlementState",
        (StageZeroMachine::SovereignEffect, "Signal") => "PantheonSovereignEffectSettlementSignal",
        (StageZeroMachine::SovereignEffect, "Rung") => "PantheonSovereignEffectSettlementRung",
        _ => panic!("unknown controller enum {machine:?}:{kind}"),
    }
}

fn generated_enum_variants(source: &str, enum_name: &str) -> std::collections::BTreeSet<String> {
    let marker = format!("pub enum {enum_name} {{\n");
    let body = source
        .split_once(&marker)
        .unwrap_or_else(|| panic!("missing generated enum {enum_name}"))
        .1
        .split_once("\n}")
        .unwrap_or_else(|| panic!("unterminated generated enum {enum_name}"))
        .0;
    let variants: std::collections::BTreeSet<_> = body
        .lines()
        .map(str::trim)
        .map(|line| line.strip_suffix(',').expect("one generated enum variant"))
        .map(str::to_owned)
        .collect();
    assert!(!variants.is_empty());
    assert!(variants.iter().all(|variant| {
        variant
            .chars()
            .next()
            .is_some_and(|first| first.is_ascii_uppercase())
            && variant
                .chars()
                .all(|character| character.is_ascii_alphanumeric())
    }));
    variants
}

fn state(machine: StageZeroMachine, name: &str) -> StageZeroState {
    match (machine, name) {
        (StageZeroMachine::RecursiveFrame, "FrameAdmitted") => {
            StageZeroState::RecursiveFrame(RecursiveFrameState::FrameAdmitted)
        }
        (StageZeroMachine::RecursiveFrame, "LeafQualified") => {
            StageZeroState::RecursiveFrame(RecursiveFrameState::LeafQualified)
        }
        (StageZeroMachine::RecursiveFrame, "ChildrenBound") => {
            StageZeroState::RecursiveFrame(RecursiveFrameState::ChildrenBound)
        }
        (StageZeroMachine::RecursiveFrame, "ChildResultsCollected") => {
            StageZeroState::RecursiveFrame(RecursiveFrameState::ChildResultsCollected)
        }
        (StageZeroMachine::RecursiveFrame, "ReturnPrepared") => {
            StageZeroState::RecursiveFrame(RecursiveFrameState::ReturnPrepared)
        }
        (StageZeroMachine::RecursiveFrame, "ParentCommitObserved") => {
            StageZeroState::RecursiveFrame(RecursiveFrameState::ParentCommitObserved)
        }
        (StageZeroMachine::RecursiveFrame, "FrameReturned") => {
            StageZeroState::RecursiveFrame(RecursiveFrameState::FrameReturned)
        }
        (StageZeroMachine::RecursiveFrame, "FramePending") => {
            StageZeroState::RecursiveFrame(RecursiveFrameState::FramePending)
        }
        (StageZeroMachine::SovereignEffect, "EffectClassified") => {
            StageZeroState::SovereignEffect(SovereignEffectState::EffectClassified)
        }
        (StageZeroMachine::SovereignEffect, "OperationPrepared") => {
            StageZeroState::SovereignEffect(SovereignEffectState::OperationPrepared)
        }
        (StageZeroMachine::SovereignEffect, "EffectAuthorized") => {
            StageZeroState::SovereignEffect(SovereignEffectState::EffectAuthorized)
        }
        (StageZeroMachine::SovereignEffect, "AuthorityPending") => {
            StageZeroState::SovereignEffect(SovereignEffectState::AuthorityPending)
        }
        (StageZeroMachine::SovereignEffect, "ActionAdmitted") => {
            StageZeroState::SovereignEffect(SovereignEffectState::ActionAdmitted)
        }
        (StageZeroMachine::SovereignEffect, "OwnerResultObserved") => {
            StageZeroState::SovereignEffect(SovereignEffectState::OwnerResultObserved)
        }
        (StageZeroMachine::SovereignEffect, "TransitionCommitted") => {
            StageZeroState::SovereignEffect(SovereignEffectState::TransitionCommitted)
        }
        (StageZeroMachine::SovereignEffect, "EffectSettled") => {
            StageZeroState::SovereignEffect(SovereignEffectState::EffectSettled)
        }
        (StageZeroMachine::SovereignEffect, "EffectPending") => {
            StageZeroState::SovereignEffect(SovereignEffectState::EffectPending)
        }
        (StageZeroMachine::SovereignEffect, "SignalRecoveryOutstanding") => {
            StageZeroState::SovereignEffect(SovereignEffectState::SignalRecoveryOutstanding)
        }
        (StageZeroMachine::SovereignEffect, "SignalPresenceConfirmed") => {
            StageZeroState::SovereignEffect(SovereignEffectState::SignalPresenceConfirmed)
        }
        (StageZeroMachine::SovereignEffect, "SignalReadmissionConfirmed") => {
            StageZeroState::SovereignEffect(SovereignEffectState::SignalReadmissionConfirmed)
        }
        (StageZeroMachine::SovereignEffect, "EffectRefused") => {
            StageZeroState::SovereignEffect(SovereignEffectState::EffectRefused)
        }
        _ => panic!("unknown state {machine:?}:{name}"),
    }
}

fn state_name(state: StageZeroState) -> String {
    match state {
        StageZeroState::RecursiveFrame(state) => format!("{state:?}"),
        StageZeroState::SovereignEffect(state) => format!("{state:?}"),
    }
}

fn signal_name(signal: StageZeroSignal) -> String {
    match signal {
        StageZeroSignal::RecursiveFrame(signal) => format!("{signal:?}"),
        StageZeroSignal::SovereignEffect(signal) => format!("{signal:?}"),
    }
}

fn known_states(machine: StageZeroMachine) -> Vec<&'static str> {
    match machine {
        StageZeroMachine::RecursiveFrame => vec![
            "FrameAdmitted",
            "LeafQualified",
            "ChildrenBound",
            "ChildResultsCollected",
            "ReturnPrepared",
            "ParentCommitObserved",
            "FrameReturned",
            "FramePending",
        ],
        StageZeroMachine::SovereignEffect => vec![
            "EffectClassified",
            "OperationPrepared",
            "EffectAuthorized",
            "AuthorityPending",
            "ActionAdmitted",
            "OwnerResultObserved",
            "TransitionCommitted",
            "EffectSettled",
            "EffectPending",
            "SignalRecoveryOutstanding",
            "SignalPresenceConfirmed",
            "SignalReadmissionConfirmed",
            "EffectRefused",
        ],
    }
}

fn upper_camel(value: &str) -> String {
    value
        .split('-')
        .map(|segment| {
            let mut chars = segment.chars();
            chars
                .next()
                .map(|first| first.to_ascii_uppercase().to_string() + chars.as_str())
                .expect("validated segment")
        })
        .collect()
}

trait OracleInitialName {
    fn initial_name(&self) -> String;
}

impl OracleInitialName for OracleActor {
    fn initial_name(&self) -> String {
        upper_camel(&self.initial)
    }
}

// Keep the generated signal types linked into this independent comparison
// target so renaming one side cannot silently turn the debug-name checks into
// dead code.
const _: Option<RecursiveFrameSignal> = None;
const _: Option<SovereignEffectSignal> = None;
