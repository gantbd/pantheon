mod generated {
    #![allow(dead_code)]
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../design/generated/pantheon_verification_result_settlement.rs"
    ));
}

mod qualification_generated {
    #![allow(dead_code)]
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../design/generated/pantheon_verification_result_settlement_qualification.rs"
    ));
}

use generated::{
    PANTHEONVERIFICATIONRESULTSETTLEMENT_LINEAGE as LINEAGE,
    PantheonVerificationResultSettlementAdvanced as Advanced,
    PantheonVerificationResultSettlementCandidate as Candidate,
    PantheonVerificationResultSettlementChooser as Chooser,
    PantheonVerificationResultSettlementEvaluator as Evaluator,
    PantheonVerificationResultSettlementInvocation as Invocation,
    PantheonVerificationResultSettlementInvocationVerdict as InvocationVerdict,
    PantheonVerificationResultSettlementObligation as Obligation,
    PantheonVerificationResultSettlementObligationKind as ObligationKind,
    PantheonVerificationResultSettlementObservation as Observation,
    PantheonVerificationResultSettlementObserver as Observer,
    PantheonVerificationResultSettlementRefusal as Refusal,
    PantheonVerificationResultSettlementSignal as Signal,
    PantheonVerificationResultSettlementState as State,
};
use qualification_generated::{
    PANTHEONVERIFICATIONRESULTSETTLEMENTQUALIFICATION_LINEAGE as QLINEAGE,
    PantheonVerificationResultSettlementQualificationAdvanced as QAdvanced,
    PantheonVerificationResultSettlementQualificationCandidate as QCandidate,
    PantheonVerificationResultSettlementQualificationChooser as QChooser,
    PantheonVerificationResultSettlementQualificationEvaluator as QEvaluator,
    PantheonVerificationResultSettlementQualificationInvocation as QInvocation,
    PantheonVerificationResultSettlementQualificationInvocationVerdict as QInvocationVerdict,
    PantheonVerificationResultSettlementQualificationObligation as QObligation,
    PantheonVerificationResultSettlementQualificationObligationKind as QObligationKind,
    PantheonVerificationResultSettlementQualificationObservation as QObservation,
    PantheonVerificationResultSettlementQualificationObserver as QObserver,
    PantheonVerificationResultSettlementQualificationRefusal as QRefusal,
    PantheonVerificationResultSettlementQualificationSignal as QSignal,
    PantheonVerificationResultSettlementQualificationState as QState,
};

struct ExactSignal(&'static str);

impl Evaluator for ExactSignal {
    fn evaluate(&mut self, obligation: &Obligation) -> bool {
        obligation.kind == ObligationKind::Postcondition || obligation.signal == self.0
    }

    fn settle_invocation(&mut self, _: &Invocation) -> InvocationVerdict {
        panic!("the settlement child has no nested invocation")
    }
}

struct NoChoice;

impl Chooser for NoChoice {
    fn choose(&mut self, _: State, _: &[Candidate]) -> Option<usize> {
        panic!("an exact signal must leave one eligible transition")
    }
}

#[derive(Default)]
struct Observed(Vec<Observation>);

impl Observer for Observed {
    fn observe(&mut self, observation: &Observation) {
        self.0.push(*observation);
    }
}

fn signal_name(signal: Signal) -> &'static str {
    match signal {
        Signal::ExactExecutionReconciled => "ExactExecutionReconciled",
        Signal::ExactPublicationReconciled => "ExactPublicationReconciled",
        Signal::PublicationAbsenceReconciled => "PublicationAbsenceReconciled",
        Signal::VerificationEffectPrepared => "VerificationEffectPrepared",
        Signal::VerificationExecutionIncomplete => "VerificationExecutionIncomplete",
        Signal::VerificationExecutionUnknown => "VerificationExecutionUnknown",
        Signal::VerificationOwnersObserved => "VerificationOwnersObserved",
        Signal::VerificationPublicationUnknown => "VerificationPublicationUnknown",
        Signal::VerificationRequestRefused => "VerificationRequestRefused",
        Signal::VerificationResultRecorded => "VerificationResultRecorded",
        Signal::VerificationRetryPrepared => "VerificationRetryPrepared",
    }
}

fn advance(state: State, signal: Signal) -> Result<Advanced, Refusal> {
    state.advance(
        &mut ExactSignal(signal_name(signal)),
        &mut NoChoice,
        &mut Observed::default(),
    )
}

struct QExactSignal(&'static str);

impl QEvaluator for QExactSignal {
    fn evaluate(&mut self, obligation: &QObligation) -> bool {
        obligation.kind == QObligationKind::Postcondition || obligation.signal == self.0
    }

    fn settle_invocation(&mut self, _: &QInvocation) -> QInvocationVerdict {
        panic!("the qualification machine has no nested invocation")
    }
}

struct QNoChoice;

impl QChooser for QNoChoice {
    fn choose(&mut self, _: QState, _: &[QCandidate]) -> Option<usize> {
        panic!("the qualification machine has one compelled edge per proof stage")
    }
}

struct QObserved;

impl QObserver for QObserved {
    fn observe(&mut self, _: &QObservation) {}
}

fn qualification_signal_name(signal: QSignal) -> &'static str {
    match signal {
        QSignal::DefinitiveTransitionProofRecorded => "DefinitiveTransitionProofRecorded",
        QSignal::ExecutionUncertaintyProofRecorded => "ExecutionUncertaintyProofRecorded",
        QSignal::IncompletionProofRecorded => "IncompletionProofRecorded",
        QSignal::ObservationProofRecorded => "ObservationProofRecorded",
        QSignal::PublicationUncertaintyProofRecorded => "PublicationUncertaintyProofRecorded",
        QSignal::QualificationCompleted => "QualificationCompleted",
        QSignal::RefusalProofRecorded => "RefusalProofRecorded",
    }
}

fn qualify(state: QState, signal: QSignal) -> Result<QAdvanced, QRefusal> {
    state.advance(
        &mut QExactSignal(qualification_signal_name(signal)),
        &mut QNoChoice,
        &mut QObserved,
    )
}

#[test]
fn definitive_owner_evidence_reaches_recorded_without_task_settlement() {
    let prepared = advance(State::INITIAL, Signal::VerificationEffectPrepared).unwrap();
    assert_eq!(prepared.state, State::EffectPrepared);
    let observed = advance(prepared.state, Signal::VerificationOwnersObserved).unwrap();
    assert_eq!(observed.state, State::OwnerFactsObserved);
    let recorded = advance(observed.state, Signal::VerificationResultRecorded).unwrap();
    assert_eq!(recorded.state, State::ResultRecorded);
    assert_eq!(recorded.lineage, &LINEAGE);
    assert_eq!(
        advance(recorded.state, Signal::VerificationResultRecorded),
        Err(Refusal::NoEligibleTransition)
    );
}

#[test]
fn cancelled_or_timed_out_execution_requires_an_explicit_fresh_effect() {
    let prepared = advance(State::INITIAL, Signal::VerificationEffectPrepared).unwrap();
    let incomplete = advance(prepared.state, Signal::VerificationExecutionIncomplete).unwrap();
    assert_eq!(incomplete.state, State::ExecutionIncomplete);
    assert!(matches!(
        advance(incomplete.state, Signal::VerificationOwnersObserved),
        Err(Refusal::PreconditionDenied { .. })
    ));
    let retried = advance(incomplete.state, Signal::VerificationRetryPrepared).unwrap();
    assert_eq!(retried.state, State::EffectPrepared);
}

#[test]
fn uncertain_execution_can_only_reconcile_the_existing_execution() {
    let prepared = advance(State::INITIAL, Signal::VerificationEffectPrepared).unwrap();
    let unknown = advance(prepared.state, Signal::VerificationExecutionUnknown).unwrap();
    assert_eq!(unknown.state, State::ExecutionUnknown);
    assert!(matches!(
        advance(unknown.state, Signal::VerificationRetryPrepared),
        Err(Refusal::PreconditionDenied { .. })
    ));
    let reconciled = advance(unknown.state, Signal::ExactExecutionReconciled).unwrap();
    assert_eq!(reconciled.state, State::OwnerFactsObserved);
}

#[test]
fn lost_publication_reply_requires_exact_presence_or_absence() {
    let prepared = advance(State::INITIAL, Signal::VerificationEffectPrepared).unwrap();
    let observed = advance(prepared.state, Signal::VerificationOwnersObserved).unwrap();
    let unknown = advance(observed.state, Signal::VerificationPublicationUnknown).unwrap();
    assert_eq!(unknown.state, State::PublicationUnknown);

    let found = advance(unknown.state, Signal::ExactPublicationReconciled).unwrap();
    assert_eq!(found.state, State::ResultRecorded);

    let absent = advance(unknown.state, Signal::PublicationAbsenceReconciled).unwrap();
    assert_eq!(absent.state, State::OwnerFactsObserved);
}

#[test]
fn invalid_candidate_refuses_without_an_effect() {
    let refused = advance(State::INITIAL, Signal::VerificationRequestRefused).unwrap();
    assert_eq!(refused.state, State::Refused);
    assert!(matches!(
        advance(refused.state, Signal::VerificationEffectPrepared),
        Err(Refusal::NoEligibleTransition)
    ));
}

#[test]
fn observations_are_content_free_and_bound_to_the_generated_lineage() {
    let mut observed = Observed::default();
    let result = State::INITIAL.advance(
        &mut ExactSignal("VerificationEffectPrepared"),
        &mut NoChoice,
        &mut observed,
    );
    assert!(result.is_ok());
    assert_eq!(observed.0.len(), 1);
    assert_eq!(observed.0[0].lineage, &LINEAGE);
    assert_eq!(observed.0[0].evaluated_obligations, 3);
    assert_eq!(observed.0[0].eligible_transitions, 1);
    assert!(!observed.0[0].resource_error);
    assert!(!observed.0[0].saturation);
}

#[test]
fn canonical_qualification_fsm_compels_every_structural_proof_in_order() {
    assert_eq!(LINEAGE.target, "rust");
    assert_eq!(QLINEAGE.target, "rust");

    let prepared = advance(State::INITIAL, Signal::VerificationEffectPrepared).unwrap();
    let observed = advance(prepared.state, Signal::VerificationOwnersObserved).unwrap();
    let recorded = advance(observed.state, Signal::VerificationResultRecorded).unwrap();
    assert_eq!(recorded.state, State::ResultRecorded);
    assert_eq!(recorded.lineage, &LINEAGE);
    assert_eq!(
        advance(recorded.state, Signal::VerificationResultRecorded),
        Err(Refusal::NoEligibleTransition)
    );
    let mut qualification =
        qualify(QState::INITIAL, QSignal::DefinitiveTransitionProofRecorded).unwrap();
    assert_eq!(qualification.state, QState::DefinitiveTransitionProven);

    let prepared = advance(State::INITIAL, Signal::VerificationEffectPrepared).unwrap();
    let incomplete = advance(prepared.state, Signal::VerificationExecutionIncomplete).unwrap();
    assert!(matches!(
        advance(incomplete.state, Signal::VerificationOwnersObserved),
        Err(Refusal::PreconditionDenied { .. })
    ));
    assert_eq!(
        advance(incomplete.state, Signal::VerificationRetryPrepared)
            .unwrap()
            .state,
        State::EffectPrepared
    );
    qualification = qualify(qualification.state, QSignal::IncompletionProofRecorded).unwrap();
    assert_eq!(qualification.state, QState::IncompletionProven);

    let prepared = advance(State::INITIAL, Signal::VerificationEffectPrepared).unwrap();
    let unknown = advance(prepared.state, Signal::VerificationExecutionUnknown).unwrap();
    assert!(matches!(
        advance(unknown.state, Signal::VerificationRetryPrepared),
        Err(Refusal::PreconditionDenied { .. })
    ));
    assert_eq!(
        advance(unknown.state, Signal::ExactExecutionReconciled)
            .unwrap()
            .state,
        State::OwnerFactsObserved
    );
    qualification = qualify(
        qualification.state,
        QSignal::ExecutionUncertaintyProofRecorded,
    )
    .unwrap();
    assert_eq!(qualification.state, QState::ExecutionUncertaintyProven);

    let prepared = advance(State::INITIAL, Signal::VerificationEffectPrepared).unwrap();
    let observed = advance(prepared.state, Signal::VerificationOwnersObserved).unwrap();
    let unknown = advance(observed.state, Signal::VerificationPublicationUnknown).unwrap();
    assert_eq!(
        advance(unknown.state, Signal::ExactPublicationReconciled)
            .unwrap()
            .state,
        State::ResultRecorded
    );
    assert_eq!(
        advance(unknown.state, Signal::PublicationAbsenceReconciled)
            .unwrap()
            .state,
        State::OwnerFactsObserved
    );
    qualification = qualify(
        qualification.state,
        QSignal::PublicationUncertaintyProofRecorded,
    )
    .unwrap();
    assert_eq!(qualification.state, QState::PublicationUncertaintyProven);

    let refused = advance(State::INITIAL, Signal::VerificationRequestRefused).unwrap();
    assert_eq!(refused.state, State::Refused);
    assert_eq!(
        advance(refused.state, Signal::VerificationEffectPrepared),
        Err(Refusal::NoEligibleTransition)
    );
    qualification = qualify(qualification.state, QSignal::RefusalProofRecorded).unwrap();
    assert_eq!(qualification.state, QState::RefusalProven);

    let mut observations = Observed::default();
    State::INITIAL
        .advance(
            &mut ExactSignal("VerificationEffectPrepared"),
            &mut NoChoice,
            &mut observations,
        )
        .unwrap();
    assert_eq!(observations.0.len(), 1);
    assert_eq!(observations.0[0].lineage, &LINEAGE);
    assert_eq!(observations.0[0].evaluated_obligations, 3);
    assert_eq!(observations.0[0].eligible_transitions, 1);
    assert!(!observations.0[0].resource_error);
    assert!(!observations.0[0].saturation);
    qualification = qualify(qualification.state, QSignal::ObservationProofRecorded).unwrap();
    assert_eq!(qualification.state, QState::ObservationProven);

    qualification = qualify(qualification.state, QSignal::QualificationCompleted).unwrap();
    assert_eq!(qualification.state, QState::QualificationComplete);
    assert_eq!(qualification.lineage, &QLINEAGE);
    assert_eq!(
        qualify(qualification.state, QSignal::QualificationCompleted),
        Err(QRefusal::NoEligibleTransition)
    );
}
