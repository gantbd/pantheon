//! Pure Stage-0 candidate-qualification waist for Smith-generated Rune controllers.
//!
//! This module evaluates exact controller obligations. It owns no journal,
//! effect, persistence, clock, filesystem, network, or parent transition.
//! A successful result identifies an eligible candidate; it does not advance
//! durable state, commit a journal entry, or emit a signal. The generated
//! controllers use a monotonic clock only for discarded diagnostic timing.
//! Durable ordering, freshness, deduplication, settlement, and every owner
//! effect remain obligations of the sovereign host boundary.

use std::panic::{AssertUnwindSafe, catch_unwind};

mod recursive_generated {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/design/generated/pantheon_recursive_frame_settlement.rs"
    ));
}

mod effect_generated {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/design/generated/pantheon_sovereign_effect_settlement.rs"
    ));
}

pub use effect_generated::{
    PantheonSovereignEffectSettlementSignal as SovereignEffectSignal,
    PantheonSovereignEffectSettlementState as SovereignEffectState,
};
pub use recursive_generated::{
    PantheonRecursiveFrameSettlementSignal as RecursiveFrameSignal,
    PantheonRecursiveFrameSettlementState as RecursiveFrameState,
};

use effect_generated::{
    PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE, PantheonSovereignEffectSettlementCandidate,
    PantheonSovereignEffectSettlementChooser, PantheonSovereignEffectSettlementEvaluator,
    PantheonSovereignEffectSettlementInvocation,
    PantheonSovereignEffectSettlementInvocationVerdict,
    PantheonSovereignEffectSettlementObservation, PantheonSovereignEffectSettlementObserver,
    PantheonSovereignEffectSettlementRefusal,
};
use recursive_generated::{
    PANTHEONRECURSIVEFRAMESETTLEMENT_LINEAGE, PantheonRecursiveFrameSettlementCandidate,
    PantheonRecursiveFrameSettlementChooser, PantheonRecursiveFrameSettlementEvaluator,
    PantheonRecursiveFrameSettlementInvocation, PantheonRecursiveFrameSettlementInvocationVerdict,
    PantheonRecursiveFrameSettlementObservation, PantheonRecursiveFrameSettlementObserver,
    PantheonRecursiveFrameSettlementRefusal,
};

/// Exact upper bound for the evidence consulted by one turn in the admitted
/// controller pair. A larger input refuses before controller evaluation.
pub const MAX_STAGE_ZERO_EVIDENCE: usize = 6;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StageZeroMachine {
    RecursiveFrame,
    SovereignEffect,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StageZeroState {
    RecursiveFrame(RecursiveFrameState),
    SovereignEffect(SovereignEffectState),
}

impl StageZeroState {
    pub const fn machine(self) -> StageZeroMachine {
        match self {
            Self::RecursiveFrame(_) => StageZeroMachine::RecursiveFrame,
            Self::SovereignEffect(_) => StageZeroMachine::SovereignEffect,
        }
    }

    pub const fn initial(machine: StageZeroMachine) -> Self {
        match machine {
            StageZeroMachine::RecursiveFrame => Self::RecursiveFrame(RecursiveFrameState::INITIAL),
            StageZeroMachine::SovereignEffect => {
                Self::SovereignEffect(SovereignEffectState::INITIAL)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StageZeroSignal {
    RecursiveFrame(RecursiveFrameSignal),
    SovereignEffect(SovereignEffectSignal),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StageZeroSelection {
    pub state: StageZeroState,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StageZeroLineage {
    pub source_sha256: &'static str,
    pub typed_ir_sha256: &'static str,
    pub smith_sha256: &'static str,
    pub target: &'static str,
    pub format_version: u32,
}

pub const fn canonical_lineage(machine: StageZeroMachine) -> StageZeroLineage {
    match machine {
        StageZeroMachine::RecursiveFrame => StageZeroLineage {
            source_sha256: PANTHEONRECURSIVEFRAMESETTLEMENT_LINEAGE.source_sha256,
            typed_ir_sha256: PANTHEONRECURSIVEFRAMESETTLEMENT_LINEAGE.typed_ir_sha256,
            smith_sha256: PANTHEONRECURSIVEFRAMESETTLEMENT_LINEAGE.smith_sha256,
            target: PANTHEONRECURSIVEFRAMESETTLEMENT_LINEAGE.target,
            format_version: PANTHEONRECURSIVEFRAMESETTLEMENT_LINEAGE.format_version,
        },
        StageZeroMachine::SovereignEffect => StageZeroLineage {
            source_sha256: PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE.source_sha256,
            typed_ir_sha256: PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE.typed_ir_sha256,
            smith_sha256: PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE.smith_sha256,
            target: PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE.target,
            format_version: PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE.format_version,
        },
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum StageZeroObligationKind {
    Precondition,
    Postcondition,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct StageZeroObligationKey {
    pub machine: &'static str,
    pub from: &'static str,
    pub to: &'static str,
    pub signal: &'static str,
    pub kind: StageZeroObligationKind,
    pub digest: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum StageZeroEvidenceVerdict {
    Satisfied,
    Denied,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct StageZeroEvidence {
    pub obligation: StageZeroObligationKey,
    pub verdict: StageZeroEvidenceVerdict,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StageZeroControllerRefusalKind {
    NoEligibleTransition,
    PreconditionDenied,
    InvokedMachineRefused,
    InvokedMachineUnknown,
    PostconditionDenied,
    CompelledCardinality,
    ChoiceRequired,
    SelectionNotEligible,
    InvalidGeneratedEdge,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StageZeroRefusal {
    MachineStateMismatch,
    MachineSelectionMismatch,
    LineageMismatch,
    EvidenceLimitExceeded {
        supplied: usize,
        maximum: usize,
    },
    DuplicateEvidence {
        digest: &'static str,
    },
    UnknownEvidence {
        digest: &'static str,
    },
    MissingEvidence {
        digest: &'static str,
    },
    MisboundEvidence {
        digest: &'static str,
    },
    UnexpectedEvidence {
        digest: &'static str,
    },
    UnexpectedSelection,
    Controller {
        kind: StageZeroControllerRefusalKind,
        identity: Option<&'static str>,
        eligible: Option<usize>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StageZeroTurnOutcome {
    EvaluatedCandidate {
        destination: StageZeroState,
        generated_signal: StageZeroSignal,
        authority: StageZeroCandidateAuthority,
    },
    Refused(StageZeroRefusal),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StageZeroCandidateAuthority {
    /// The candidate was evaluated from caller-supplied evidence. It is not a
    /// durable state, owner observation, journal commit, or emitted signal.
    NonAuthoritative,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StageZeroObservationOutcome {
    CandidateEvaluated,
    Refused,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StageZeroObservation {
    pub machine: StageZeroMachine,
    pub lineage: StageZeroLineage,
    pub outcome: StageZeroObservationOutcome,
    pub refusal: Option<StageZeroRefusal>,
    pub evaluated_obligations: usize,
    pub eligible_transitions: usize,
    pub candidate_capacity: usize,
    pub resource_error: bool,
    pub saturation: bool,
}

pub trait StageZeroObserver {
    fn observe(&mut self, observation: &StageZeroObservation);
}

impl StageZeroObserver for () {
    fn observe(&mut self, _observation: &StageZeroObservation) {}
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StageZeroEvaluationResult {
    pub machine: StageZeroMachine,
    pub lineage: StageZeroLineage,
    pub source_state: StageZeroState,
    /// Canonical identity for an admitted evidence set, or the supplied count
    /// for evidence refused at the bound. This does not authenticate evidence.
    pub evidence_set: StageZeroEvidenceSetIdentity,
    pub outcome: StageZeroTurnOutcome,
    pub observation: StageZeroObservation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StageZeroEvidenceSetIdentity {
    /// Canonically sorted entries. Populated only when `status` is
    /// `WithinBound`; an over-bound refusal deliberately carries no truncated
    /// or misleading partial identity.
    pub entries: [Option<StageZeroEvidence>; MAX_STAGE_ZERO_EVIDENCE],
    pub status: StageZeroEvidenceSetStatus,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StageZeroEvidenceSetStatus {
    WithinBound { len: usize },
    OverBound { supplied: usize, maximum: usize },
}

#[derive(Clone, Copy, Debug)]
pub struct StageZeroTurn<'a> {
    pub machine: StageZeroMachine,
    pub lineage: StageZeroLineage,
    pub state: StageZeroState,
    pub selection: Option<StageZeroSelection>,
    pub evidence: &'a [StageZeroEvidence],
}

/// Returns the exact obligations consulted when all edge predicates are true
/// and the supplied selection identifies the chosen eligible transition.
/// This is discovery only: it performs no owner action and records no turn.
pub fn describe_stage_zero_turn(
    machine: StageZeroMachine,
    state: StageZeroState,
    selection: Option<StageZeroSelection>,
) -> Result<Vec<StageZeroObligationKey>, StageZeroRefusal> {
    if state.machine() != machine {
        return Err(StageZeroRefusal::MachineStateMismatch);
    }
    validate_selection_machine(machine, selection)?;
    match state {
        StageZeroState::RecursiveFrame(state) => describe_recursive(state, selection),
        StageZeroState::SovereignEffect(state) => describe_effect(state, selection),
    }
}

pub fn evaluate_stage_zero_turn(
    turn: StageZeroTurn<'_>,
    observer: &mut impl StageZeroObserver,
) -> StageZeroEvaluationResult {
    let refusal = validate_turn(&turn);
    let (outcome, raw_observation) = if let Some(refusal) = refusal {
        (
            StageZeroTurnOutcome::Refused(refusal),
            RawObservation::default(),
        )
    } else {
        match turn.state {
            StageZeroState::RecursiveFrame(state) => evaluate_recursive(state, &turn),
            StageZeroState::SovereignEffect(state) => evaluate_effect(state, &turn),
        }
    };
    let refusal = match outcome {
        StageZeroTurnOutcome::EvaluatedCandidate { .. } => None,
        StageZeroTurnOutcome::Refused(refusal) => Some(refusal),
    };
    let observation = StageZeroObservation {
        machine: turn.machine,
        lineage: canonical_lineage(turn.machine),
        outcome: if refusal.is_some() {
            StageZeroObservationOutcome::Refused
        } else {
            StageZeroObservationOutcome::CandidateEvaluated
        },
        refusal,
        evaluated_obligations: raw_observation.evaluated_obligations,
        eligible_transitions: raw_observation.eligible_transitions,
        candidate_capacity: raw_observation.candidate_capacity,
        resource_error: raw_observation.resource_error,
        saturation: raw_observation.saturation,
    };
    let _ = catch_unwind(AssertUnwindSafe(|| observer.observe(&observation)));
    let evidence_set = evidence_set_identity(turn.evidence);
    StageZeroEvaluationResult {
        machine: turn.machine,
        lineage: canonical_lineage(turn.machine),
        source_state: turn.state,
        evidence_set,
        outcome,
        observation,
    }
}

fn evidence_set_identity(evidence: &[StageZeroEvidence]) -> StageZeroEvidenceSetIdentity {
    if evidence.len() > MAX_STAGE_ZERO_EVIDENCE {
        return StageZeroEvidenceSetIdentity {
            entries: [None; MAX_STAGE_ZERO_EVIDENCE],
            status: StageZeroEvidenceSetStatus::OverBound {
                supplied: evidence.len(),
                maximum: MAX_STAGE_ZERO_EVIDENCE,
            },
        };
    }
    let mut entries = [None; MAX_STAGE_ZERO_EVIDENCE];
    let len = evidence.len();
    for (slot, item) in entries[..len].iter_mut().zip(evidence.iter().copied()) {
        *slot = Some(item);
    }
    entries[..len].sort_unstable();
    StageZeroEvidenceSetIdentity {
        entries,
        status: StageZeroEvidenceSetStatus::WithinBound { len },
    }
}

fn validate_turn(turn: &StageZeroTurn<'_>) -> Option<StageZeroRefusal> {
    if turn.state.machine() != turn.machine {
        return Some(StageZeroRefusal::MachineStateMismatch);
    }
    if let Err(refusal) = validate_selection_machine(turn.machine, turn.selection) {
        return Some(refusal);
    }
    if turn.lineage != canonical_lineage(turn.machine) {
        return Some(StageZeroRefusal::LineageMismatch);
    }
    if turn.evidence.len() > MAX_STAGE_ZERO_EVIDENCE {
        return Some(StageZeroRefusal::EvidenceLimitExceeded {
            supplied: turn.evidence.len(),
            maximum: MAX_STAGE_ZERO_EVIDENCE,
        });
    }
    for (index, evidence) in turn.evidence.iter().enumerate() {
        if evidence.verdict == StageZeroEvidenceVerdict::Unknown {
            return Some(StageZeroRefusal::UnknownEvidence {
                digest: evidence.obligation.digest,
            });
        }
        if turn.evidence[..index]
            .iter()
            .any(|prior| prior.obligation.digest == evidence.obligation.digest)
        {
            return Some(StageZeroRefusal::DuplicateEvidence {
                digest: evidence.obligation.digest,
            });
        }
    }
    None
}

fn validate_selection_machine(
    machine: StageZeroMachine,
    selection: Option<StageZeroSelection>,
) -> Result<(), StageZeroRefusal> {
    let Some(selection) = selection else {
        return Ok(());
    };
    let matches = matches!(
        (machine, selection.state),
        (
            StageZeroMachine::RecursiveFrame,
            StageZeroState::RecursiveFrame(_),
        ) | (
            StageZeroMachine::SovereignEffect,
            StageZeroState::SovereignEffect(_),
        )
    );
    if matches {
        Ok(())
    } else {
        Err(StageZeroRefusal::MachineSelectionMismatch)
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct RawObservation {
    evaluated_obligations: usize,
    eligible_transitions: usize,
    candidate_capacity: usize,
    resource_error: bool,
    saturation: bool,
}

struct EvidenceEvaluator<'a> {
    evidence: &'a [StageZeroEvidence],
    used: [bool; MAX_STAGE_ZERO_EVIDENCE],
    fault: Option<StageZeroRefusal>,
}

impl<'a> EvidenceEvaluator<'a> {
    fn new(evidence: &'a [StageZeroEvidence]) -> Self {
        Self {
            evidence,
            used: [false; MAX_STAGE_ZERO_EVIDENCE],
            fault: None,
        }
    }

    fn evaluate(&mut self, key: StageZeroObligationKey) -> bool {
        let exact = self
            .evidence
            .iter()
            .enumerate()
            .find(|(_, evidence)| evidence.obligation == key);
        if let Some((index, evidence)) = exact {
            self.used[index] = true;
            return evidence.verdict == StageZeroEvidenceVerdict::Satisfied;
        }
        if self
            .evidence
            .iter()
            .any(|evidence| evidence.obligation.digest == key.digest)
        {
            self.fault
                .get_or_insert(StageZeroRefusal::MisboundEvidence { digest: key.digest });
        } else {
            self.fault
                .get_or_insert(StageZeroRefusal::MissingEvidence { digest: key.digest });
        }
        false
    }

    fn finish(mut self) -> Option<StageZeroRefusal> {
        if self.fault.is_none()
            && let Some(evidence) = self
                .evidence
                .iter()
                .enumerate()
                .find(|(index, _)| !self.used[*index])
                .map(|(_, evidence)| evidence)
        {
            self.fault = Some(StageZeroRefusal::UnexpectedEvidence {
                digest: evidence.obligation.digest,
            });
        }
        self.fault
    }
}

struct ObligationCollector {
    obligations: Vec<StageZeroObligationKey>,
}

impl ObligationCollector {
    fn new() -> Self {
        Self {
            obligations: Vec::with_capacity(MAX_STAGE_ZERO_EVIDENCE),
        }
    }

    fn record(&mut self, key: StageZeroObligationKey) -> bool {
        if !self.obligations.contains(&key) {
            self.obligations.push(key);
        }
        true
    }
}

struct RecursiveChooser {
    selection: Option<StageZeroSelection>,
    called: bool,
    matched: bool,
}

impl PantheonRecursiveFrameSettlementChooser for RecursiveChooser {
    fn choose(
        &mut self,
        _state: RecursiveFrameState,
        eligible: &[PantheonRecursiveFrameSettlementCandidate],
    ) -> Option<usize> {
        self.called = true;
        let Some(StageZeroSelection {
            state: StageZeroState::RecursiveFrame(state),
        }) = self.selection
        else {
            return None;
        };
        let selected = eligible
            .iter()
            .position(|candidate| candidate.state == state);
        self.matched = selected.is_some();
        selected
    }
}

struct EffectChooser {
    selection: Option<StageZeroSelection>,
    called: bool,
    matched: bool,
}

impl PantheonSovereignEffectSettlementChooser for EffectChooser {
    fn choose(
        &mut self,
        _state: SovereignEffectState,
        eligible: &[PantheonSovereignEffectSettlementCandidate],
    ) -> Option<usize> {
        self.called = true;
        let Some(StageZeroSelection {
            state: StageZeroState::SovereignEffect(state),
        }) = self.selection
        else {
            return None;
        };
        let selected = eligible
            .iter()
            .position(|candidate| candidate.state == state);
        self.matched = selected.is_some();
        selected
    }
}

struct RecursiveCapture(Option<RawObservation>);

impl PantheonRecursiveFrameSettlementObserver for RecursiveCapture {
    fn observe(&mut self, observation: &PantheonRecursiveFrameSettlementObservation) {
        self.0 = Some(RawObservation {
            evaluated_obligations: observation.evaluated_obligations,
            eligible_transitions: observation.eligible_transitions,
            candidate_capacity: observation.candidate_capacity,
            resource_error: observation.resource_error,
            saturation: observation.saturation,
        });
    }
}

struct EffectCapture(Option<RawObservation>);

impl PantheonSovereignEffectSettlementObserver for EffectCapture {
    fn observe(&mut self, observation: &PantheonSovereignEffectSettlementObservation) {
        self.0 = Some(RawObservation {
            evaluated_obligations: observation.evaluated_obligations,
            eligible_transitions: observation.eligible_transitions,
            candidate_capacity: observation.candidate_capacity,
            resource_error: observation.resource_error,
            saturation: observation.saturation,
        });
    }
}

fn recursive_key(
    obligation: &recursive_generated::PantheonRecursiveFrameSettlementObligation,
) -> StageZeroObligationKey {
    StageZeroObligationKey {
        machine: obligation.machine,
        from: obligation.from,
        to: obligation.to,
        signal: obligation.signal,
        kind: match obligation.kind {
            recursive_generated::PantheonRecursiveFrameSettlementObligationKind::Precondition => {
                StageZeroObligationKind::Precondition
            }
            recursive_generated::PantheonRecursiveFrameSettlementObligationKind::Postcondition => {
                StageZeroObligationKind::Postcondition
            }
        },
        digest: obligation.digest,
    }
}

fn effect_key(
    obligation: &effect_generated::PantheonSovereignEffectSettlementObligation,
) -> StageZeroObligationKey {
    StageZeroObligationKey {
        machine: obligation.machine,
        from: obligation.from,
        to: obligation.to,
        signal: obligation.signal,
        kind: match obligation.kind {
            effect_generated::PantheonSovereignEffectSettlementObligationKind::Precondition => {
                StageZeroObligationKind::Precondition
            }
            effect_generated::PantheonSovereignEffectSettlementObligationKind::Postcondition => {
                StageZeroObligationKind::Postcondition
            }
        },
        digest: obligation.digest,
    }
}

impl PantheonRecursiveFrameSettlementEvaluator for EvidenceEvaluator<'_> {
    fn evaluate(
        &mut self,
        obligation: &recursive_generated::PantheonRecursiveFrameSettlementObligation,
    ) -> bool {
        self.evaluate(recursive_key(obligation))
    }

    fn settle_invocation(
        &mut self,
        _invocation: &PantheonRecursiveFrameSettlementInvocation,
    ) -> PantheonRecursiveFrameSettlementInvocationVerdict {
        PantheonRecursiveFrameSettlementInvocationVerdict::Unknown
    }
}

impl PantheonSovereignEffectSettlementEvaluator for EvidenceEvaluator<'_> {
    fn evaluate(
        &mut self,
        obligation: &effect_generated::PantheonSovereignEffectSettlementObligation,
    ) -> bool {
        self.evaluate(effect_key(obligation))
    }

    fn settle_invocation(
        &mut self,
        _invocation: &PantheonSovereignEffectSettlementInvocation,
    ) -> PantheonSovereignEffectSettlementInvocationVerdict {
        PantheonSovereignEffectSettlementInvocationVerdict::Unknown
    }
}

impl PantheonRecursiveFrameSettlementEvaluator for ObligationCollector {
    fn evaluate(
        &mut self,
        obligation: &recursive_generated::PantheonRecursiveFrameSettlementObligation,
    ) -> bool {
        self.record(recursive_key(obligation))
    }
}

impl PantheonSovereignEffectSettlementEvaluator for ObligationCollector {
    fn evaluate(
        &mut self,
        obligation: &effect_generated::PantheonSovereignEffectSettlementObligation,
    ) -> bool {
        self.record(effect_key(obligation))
    }
}

fn describe_recursive(
    state: RecursiveFrameState,
    selection: Option<StageZeroSelection>,
) -> Result<Vec<StageZeroObligationKey>, StageZeroRefusal> {
    let mut evaluator = ObligationCollector::new();
    let mut chooser = RecursiveChooser {
        selection,
        called: false,
        matched: false,
    };
    let mut observer = RecursiveCapture(None);
    let result = state.advance(&mut evaluator, &mut chooser, &mut observer);
    validate_description_selection(selection, chooser.called, chooser.matched, &result)?;
    if evaluator.obligations.len() > MAX_STAGE_ZERO_EVIDENCE {
        return Err(StageZeroRefusal::EvidenceLimitExceeded {
            supplied: evaluator.obligations.len(),
            maximum: MAX_STAGE_ZERO_EVIDENCE,
        });
    }
    map_recursive_description_result(result)?;
    Ok(evaluator.obligations)
}

fn describe_effect(
    state: SovereignEffectState,
    selection: Option<StageZeroSelection>,
) -> Result<Vec<StageZeroObligationKey>, StageZeroRefusal> {
    let mut evaluator = ObligationCollector::new();
    let mut chooser = EffectChooser {
        selection,
        called: false,
        matched: false,
    };
    let mut observer = EffectCapture(None);
    let result = state.advance(&mut evaluator, &mut chooser, &mut observer);
    validate_description_selection(selection, chooser.called, chooser.matched, &result)?;
    if evaluator.obligations.len() > MAX_STAGE_ZERO_EVIDENCE {
        return Err(StageZeroRefusal::EvidenceLimitExceeded {
            supplied: evaluator.obligations.len(),
            maximum: MAX_STAGE_ZERO_EVIDENCE,
        });
    }
    map_effect_description_result(result)?;
    Ok(evaluator.obligations)
}

fn validate_description_selection<T, E>(
    selection: Option<StageZeroSelection>,
    called: bool,
    matched: bool,
    _result: &Result<T, E>,
) -> Result<(), StageZeroRefusal> {
    if selection.is_some() && !called {
        return Err(StageZeroRefusal::UnexpectedSelection);
    }
    if called && selection.is_some() && !matched {
        return Err(controller_refusal(
            StageZeroControllerRefusalKind::SelectionNotEligible,
            None,
            None,
        ));
    }
    Ok(())
}

fn evaluate_recursive(
    state: RecursiveFrameState,
    turn: &StageZeroTurn<'_>,
) -> (StageZeroTurnOutcome, RawObservation) {
    let mut evaluator = EvidenceEvaluator::new(turn.evidence);
    let mut chooser = RecursiveChooser {
        selection: turn.selection,
        called: false,
        matched: false,
    };
    let mut observer = RecursiveCapture(None);
    let result = state.advance(&mut evaluator, &mut chooser, &mut observer);
    let raw = observer.0.unwrap_or_default();
    if let Some(fault) = evaluator.finish() {
        return (StageZeroTurnOutcome::Refused(fault), raw);
    }
    if turn.selection.is_some() && !chooser.called {
        return (
            StageZeroTurnOutcome::Refused(StageZeroRefusal::UnexpectedSelection),
            raw,
        );
    }
    if chooser.called && turn.selection.is_some() && !chooser.matched {
        return (
            StageZeroTurnOutcome::Refused(controller_refusal(
                StageZeroControllerRefusalKind::SelectionNotEligible,
                None,
                None,
            )),
            raw,
        );
    }
    let outcome = match result {
        Ok(advanced) => StageZeroTurnOutcome::EvaluatedCandidate {
            destination: StageZeroState::RecursiveFrame(advanced.state),
            generated_signal: StageZeroSignal::RecursiveFrame(advanced.signal),
            authority: StageZeroCandidateAuthority::NonAuthoritative,
        },
        Err(refusal) => {
            StageZeroTurnOutcome::Refused(map_recursive_refusal(refusal, turn.selection.is_some()))
        }
    };
    (outcome, raw)
}

fn evaluate_effect(
    state: SovereignEffectState,
    turn: &StageZeroTurn<'_>,
) -> (StageZeroTurnOutcome, RawObservation) {
    let mut evaluator = EvidenceEvaluator::new(turn.evidence);
    let mut chooser = EffectChooser {
        selection: turn.selection,
        called: false,
        matched: false,
    };
    let mut observer = EffectCapture(None);
    let result = state.advance(&mut evaluator, &mut chooser, &mut observer);
    let raw = observer.0.unwrap_or_default();
    if let Some(fault) = evaluator.finish() {
        return (StageZeroTurnOutcome::Refused(fault), raw);
    }
    if turn.selection.is_some() && !chooser.called {
        return (
            StageZeroTurnOutcome::Refused(StageZeroRefusal::UnexpectedSelection),
            raw,
        );
    }
    if chooser.called && turn.selection.is_some() && !chooser.matched {
        return (
            StageZeroTurnOutcome::Refused(controller_refusal(
                StageZeroControllerRefusalKind::SelectionNotEligible,
                None,
                None,
            )),
            raw,
        );
    }
    let outcome = match result {
        Ok(advanced) => StageZeroTurnOutcome::EvaluatedCandidate {
            destination: StageZeroState::SovereignEffect(advanced.state),
            generated_signal: StageZeroSignal::SovereignEffect(advanced.signal),
            authority: StageZeroCandidateAuthority::NonAuthoritative,
        },
        Err(refusal) => {
            StageZeroTurnOutcome::Refused(map_effect_refusal(refusal, turn.selection.is_some()))
        }
    };
    (outcome, raw)
}

fn map_recursive_description_result(
    result: Result<
        recursive_generated::PantheonRecursiveFrameSettlementAdvanced,
        PantheonRecursiveFrameSettlementRefusal,
    >,
) -> Result<(), StageZeroRefusal> {
    match result {
        Ok(_) => Ok(()),
        Err(PantheonRecursiveFrameSettlementRefusal::ChoiceDeclined) => Err(controller_refusal(
            StageZeroControllerRefusalKind::ChoiceRequired,
            None,
            None,
        )),
        Err(refusal) => Err(map_recursive_refusal(refusal, false)),
    }
}

fn map_effect_description_result(
    result: Result<
        effect_generated::PantheonSovereignEffectSettlementAdvanced,
        PantheonSovereignEffectSettlementRefusal,
    >,
) -> Result<(), StageZeroRefusal> {
    match result {
        Ok(_) => Ok(()),
        Err(PantheonSovereignEffectSettlementRefusal::ChoiceDeclined) => Err(controller_refusal(
            StageZeroControllerRefusalKind::ChoiceRequired,
            None,
            None,
        )),
        Err(refusal) => Err(map_effect_refusal(refusal, false)),
    }
}

fn map_recursive_refusal(
    refusal: PantheonRecursiveFrameSettlementRefusal,
    selection_supplied: bool,
) -> StageZeroRefusal {
    use PantheonRecursiveFrameSettlementRefusal as Refusal;
    match refusal {
        Refusal::NoEligibleTransition => controller_refusal(
            StageZeroControllerRefusalKind::NoEligibleTransition,
            None,
            None,
        ),
        Refusal::PreconditionDenied { obligation_digest } => controller_refusal(
            StageZeroControllerRefusalKind::PreconditionDenied,
            Some(obligation_digest),
            None,
        ),
        Refusal::InvokedMachineRefused { invocation_digest } => controller_refusal(
            StageZeroControllerRefusalKind::InvokedMachineRefused,
            Some(invocation_digest),
            None,
        ),
        Refusal::InvokedMachineUnknown { invocation_digest } => controller_refusal(
            StageZeroControllerRefusalKind::InvokedMachineUnknown,
            Some(invocation_digest),
            None,
        ),
        Refusal::PostconditionDenied { obligation_digest } => controller_refusal(
            StageZeroControllerRefusalKind::PostconditionDenied,
            Some(obligation_digest),
            None,
        ),
        Refusal::CompelledCardinality { eligible } => controller_refusal(
            StageZeroControllerRefusalKind::CompelledCardinality,
            None,
            Some(eligible),
        ),
        Refusal::ChoiceDeclined => controller_refusal(
            if selection_supplied {
                StageZeroControllerRefusalKind::SelectionNotEligible
            } else {
                StageZeroControllerRefusalKind::ChoiceRequired
            },
            None,
            None,
        ),
        Refusal::ChoiceOutOfRange { eligible, .. } => controller_refusal(
            StageZeroControllerRefusalKind::SelectionNotEligible,
            None,
            Some(eligible),
        ),
        Refusal::InvalidGeneratedEdge => controller_refusal(
            StageZeroControllerRefusalKind::InvalidGeneratedEdge,
            None,
            None,
        ),
    }
}

fn map_effect_refusal(
    refusal: PantheonSovereignEffectSettlementRefusal,
    selection_supplied: bool,
) -> StageZeroRefusal {
    use PantheonSovereignEffectSettlementRefusal as Refusal;
    match refusal {
        Refusal::NoEligibleTransition => controller_refusal(
            StageZeroControllerRefusalKind::NoEligibleTransition,
            None,
            None,
        ),
        Refusal::PreconditionDenied { obligation_digest } => controller_refusal(
            StageZeroControllerRefusalKind::PreconditionDenied,
            Some(obligation_digest),
            None,
        ),
        Refusal::InvokedMachineRefused { invocation_digest } => controller_refusal(
            StageZeroControllerRefusalKind::InvokedMachineRefused,
            Some(invocation_digest),
            None,
        ),
        Refusal::InvokedMachineUnknown { invocation_digest } => controller_refusal(
            StageZeroControllerRefusalKind::InvokedMachineUnknown,
            Some(invocation_digest),
            None,
        ),
        Refusal::PostconditionDenied { obligation_digest } => controller_refusal(
            StageZeroControllerRefusalKind::PostconditionDenied,
            Some(obligation_digest),
            None,
        ),
        Refusal::CompelledCardinality { eligible } => controller_refusal(
            StageZeroControllerRefusalKind::CompelledCardinality,
            None,
            Some(eligible),
        ),
        Refusal::ChoiceDeclined => controller_refusal(
            if selection_supplied {
                StageZeroControllerRefusalKind::SelectionNotEligible
            } else {
                StageZeroControllerRefusalKind::ChoiceRequired
            },
            None,
            None,
        ),
        Refusal::ChoiceOutOfRange { eligible, .. } => controller_refusal(
            StageZeroControllerRefusalKind::SelectionNotEligible,
            None,
            Some(eligible),
        ),
        Refusal::InvalidGeneratedEdge => controller_refusal(
            StageZeroControllerRefusalKind::InvalidGeneratedEdge,
            None,
            None,
        ),
    }
}

const fn controller_refusal(
    kind: StageZeroControllerRefusalKind,
    identity: Option<&'static str>,
    eligible: Option<usize>,
) -> StageZeroRefusal {
    StageZeroRefusal::Controller {
        kind,
        identity,
        eligible,
    }
}
