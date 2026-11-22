#![allow(dead_code)]

#[path = "support/stage_zero_scry_oracle.rs"]
mod oracle;

mod generated {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/design/generated/pantheon_sovereign_effect_settlement_qualification.rs"
    ));
}

use generated::{
    PANTHEONSOVEREIGNEFFECTSETTLEMENTQUALIFICATION_LINEAGE as LINEAGE,
    PantheonSovereignEffectSettlementQualificationCandidate as Candidate,
    PantheonSovereignEffectSettlementQualificationChooser as Chooser,
    PantheonSovereignEffectSettlementQualificationEvaluator as Evaluator,
    PantheonSovereignEffectSettlementQualificationInvocation as Invocation,
    PantheonSovereignEffectSettlementQualificationInvocationVerdict as InvocationVerdict,
    PantheonSovereignEffectSettlementQualificationObservation as Observation,
    PantheonSovereignEffectSettlementQualificationObserver as Observer,
    PantheonSovereignEffectSettlementQualificationSignal as Signal,
    PantheonSovereignEffectSettlementQualificationState as State,
};
use oracle::{OracleMutationAxis, OracleOutcome, derive, sha256_prefixed};

const SOURCE: &[u8] = include_bytes!(
    "../design/runes/pantheon-sovereign-effect-settlement-qualification.machine.rune"
);
const IR: &[u8] =
    include_bytes!("../design/oracles/pantheon-sovereign-effect-settlement-qualification.scry.ir");

struct Satisfied;

impl Evaluator for Satisfied {
    fn evaluate(
        &mut self,
        _: &generated::PantheonSovereignEffectSettlementQualificationObligation,
    ) -> bool {
        true
    }

    fn settle_invocation(&mut self, _: &Invocation) -> InvocationVerdict {
        InvocationVerdict::Succeeded
    }
}

struct Select {
    state: State,
    signal: Signal,
}

impl Chooser for Select {
    fn choose(&mut self, _: State, eligible: &[Candidate]) -> Option<usize> {
        eligible
            .iter()
            .position(|candidate| candidate.state == self.state && candidate.signal == self.signal)
    }
}

struct Ignore;

impl Observer for Ignore {
    fn observe(&mut self, _: &Observation) {}
}

#[test]
fn exact_qualification_lineage_and_every_declared_edge_execute() {
    assert_eq!(sha256_prefixed(SOURCE), LINEAGE.source_sha256);
    assert_eq!(sha256_prefixed(IR), LINEAGE.typed_ir_sha256);

    let attempt = derive(IR, OracleMutationAxis::None);
    assert_eq!(attempt.observation.outcome, OracleOutcome::Derived);
    assert!(!attempt.observation.resource_error);
    assert!(!attempt.observation.saturation);
    let actor = attempt.result.expect("qualification typed IR");
    let edges = actor.edges().expect("bounded qualification edges");
    assert_eq!(edges.len(), 19);

    for edge in edges {
        let source = state(&edge.source);
        let expected_state = state(&edge.destination);
        let expected_signal = signal(&edge.signal);
        let advanced = source
            .advance(
                &mut Satisfied,
                &mut Select {
                    state: expected_state,
                    signal: expected_signal,
                },
                &mut Ignore,
            )
            .unwrap_or_else(|refusal| panic!("qualified edge {edge:?} refused: {refusal:?}"));
        assert_eq!(advanced.state, expected_state, "edge {edge:?}");
        assert_eq!(advanced.signal, expected_signal, "edge {edge:?}");
        assert_eq!(advanced.lineage, &LINEAGE, "edge {edge:?}");
    }
}

#[test]
fn qualification_oracle_is_sensitive_to_each_strengthened_semantic_axis() {
    let canonical = derive(IR, OracleMutationAxis::None)
        .result
        .expect("canonical qualification IR")
        .edges()
        .expect("canonical qualification edges");
    let text = std::str::from_utf8(IR).expect("qualification IR is UTF-8");

    for needle in [
        "owner-native current principal standing human-gate applicability gate-owner contract and unwithdrawn disposition",
        "lost admission reply exact presence returns action-admitted exact absence with unconsumed decision and zero action returns authority-pending",
        "parallel same-source same-destination distinct recovery edges",
        "ReplayHistoryLost treated as absence",
        "full immutable signal envelope",
        "observer state changing a verdict",
    ] {
        assert!(
            text.contains(needle),
            "missing required semantic axis: {needle}"
        );
        let mutated = text.replace(needle, "semantic-axis-removed");
        let changed = derive(mutated.as_bytes(), OracleMutationAxis::Expression)
            .result
            .expect("well-formed semantic mutation")
            .edges()
            .expect("mutated qualification edges");
        assert_ne!(
            changed, canonical,
            "oracle missed semantic mutation: {needle}"
        );
    }
}

fn state(name: &str) -> State {
    match name {
        "SuiteReceived" => State::SuiteReceived,
        "SuiteBound" => State::SuiteBound,
        "AuthorityPathsProven" => State::AuthorityPathsProven,
        "SignalPathsProven" => State::SignalPathsProven,
        "AdversarialRecoveryProven" => State::AdversarialRecoveryProven,
        "ObservationContractProven" => State::ObservationContractProven,
        "QualificationReturnPrepared" => State::QualificationReturnPrepared,
        "QualificationPending" => State::QualificationPending,
        "QualificationRefused" => State::QualificationRefused,
        _ => panic!("unknown qualification state {name}"),
    }
}

fn signal(name: &str) -> Signal {
    match name {
        "AdversarialRecoveryProven" => Signal::AdversarialRecoveryProven,
        "AuthorityPathsProven" => Signal::AuthorityPathsProven,
        "ObservationContractProven" => Signal::ObservationContractProven,
        "QualificationHeld" => Signal::QualificationHeld,
        "QualificationRebound" => Signal::QualificationRebound,
        "QualificationRefused" => Signal::QualificationRefused,
        "QualificationReturnPrepared" => Signal::QualificationReturnPrepared,
        "SignalPathsProven" => Signal::SignalPathsProven,
        "SuiteBound" => Signal::SuiteBound,
        _ => panic!("unknown qualification signal {name}"),
    }
}
