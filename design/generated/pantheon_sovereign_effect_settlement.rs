// @rune:context — carried by smith (ADR-0150 lens). Residual, not behaviour.
// (compass (intent "settle one classified transition as pure evaluation or one sovereign owner effect through a single reusable prepare authorize act observe commit and signal law without embedding owner-specific policy in the invariant spine") (values owner-preservation least-authority idempotency uncertainty-honesty replay-stability) (outcomes "every governed transition is explicitly classified as evaluation-only or owner-effectful with its sovereign owner and bounded action" "evaluation-only governed transitions produce no owner effect beyond their exact transition-journal commit" "every owner-effectful governed transition durably prepares one operation identity and complete authority context before an inert single-use authority decision then atomically consumes that decision with same-operation action admission observes owner-native action truth commits once and emits only from the confirmed commit" "unavailable ambiguous disputed inconclusive or owner-classified nonterminal authority retains the same prepared operation in authority-pending with no action while definitive denial refuses and fresh exact authority resumes the same operation" "authority-decision issue is inert; exactly one named action-admission owner linearizes current principal standing gate applicability disposition policy revocation decision consumption and same-operation action admission through one owner-qualified atomic admit-or-return-prior primitive; any bound change before that point denies while later revocation does not retroactively cancel an already-admitted action and prevents new admission under the stale epoch" "unknown owner action or commit outcomes are reconciled by exact identity before retry" "every confirmed transition commit atomically binds one stable signal obligation including owner schema codec payload digest immutable creation time and exact bytes or an immutable reconstruction snapshot; unknown refused unavailable or history-lost delivery remains a nonblocking recovery obligation and cannot repeat owner action or transition commit" "definitive refusal no-effect success abnormal effect and unknown remain distinct" "the protocol's own classification is keyed by exact source and destination edge rather than emitted signal: effect-classified to transition-committed is a transition-journal primitive owner effect; effect-classified to operation-prepared is an operation-registry primitive owner effect; operation-prepared to effect-authorized is an authority-owner inert decision issue-or-return-prior effect; operation-prepared to authority-pending is an existing settlement-journal primitive owner effect; operation-prepared to effect-refused is a result-journal primitive owner effect; authority-pending to effect-authorized is uniformly an authority-owner same-identity decision issue-or-return-prior effect and prior truth does not downgrade that classification; authority-pending to effect-refused is a result-journal primitive owner effect; effect-authorized to authority-pending is an existing settlement-journal primitive owner effect with definitive zero-action evidence; effect-authorized to effect-refused is a result-journal primitive owner effect with definitive zero-action evidence; effect-authorized to effect-pending is a settlement-journal primitive owner effect because action admission or action may have occurred; effect-authorized to action-admitted is one action-admission-owner effect that atomically consumes the decision and admits or returns prior truth for the same operation; action-admitted to owner-result-observed is evaluation-only owner lookup; action-admitted to effect-pending is a settlement-journal primitive owner effect that retains unknown admitted-action truth without retry; owner-result-observed to transition-committed is a transition-journal primitive owner effect; owner-result-observed to effect-refused is a result-journal primitive owner effect; owner-result-observed to effect-pending is a settlement-journal primitive owner effect; transition-committed to effect-settled is a signal-owner effect; transition-committed to signal-recovery-outstanding is conservatively a signal-owner effect because admission or delivery may have occurred; signal-recovery-outstanding to signal-presence-confirmed is evaluation-only owner lookup; signal-recovery-outstanding to signal-readmission-confirmed is a signal-owner same-identity admit-or-return-prior effect after owner-proven absence; signal-presence-confirmed to effect-settled and signal-readmission-confirmed to effect-settled are evaluation-only deterministic folds; effect-pending to authority-pending is evaluation-only owner lookup followed by retaining proven zero-action pre-action truth; effect-pending to action-admitted is evaluation-only admission-owner lookup; effect-pending to effect-refused is a result-journal primitive owner effect for a definitive atomicity or identity violation; effect-pending to owner-result-observed is phase-qualified evaluation-only owner lookup; effect-pending to transition-committed is evaluation-only transition-commit lookup and performs no new commit" "the operation registry transition journal result journal settlement journal authority owner action-admission owner and signal owner each expose an exact atomic admit-or-return-prior-truth primitive as the well-founded Bool base case; each primitive has one accountable owner or an owner-qualified proven atomic transaction and no cross-owner pseudo-atomic composition is admitted; those primitives are not recursively mediated by the protocol whose durable state they make possible" "owner-specific timeouts retries measurements and policies remain bound parameters rather than invariant branches"))
// (narrative (who "the transition evaluator, sovereign action owner, authority owner, Aegis where human consequence applies, durable transition owner, signal owner, and independent verifier") (what "the reusable transition-effect classification settlement and recovery law") (when "for every transition that evaluates or writes durable state") (where "the transition journal, sovereign owner operation registry, authority boundary, and diagnostic evidence surfaces") (why "an unspecified effect boundary permits duplicate action stale authority false completion and lost-signal ambiguity") (how "classify the edge; for pure evaluation commit without owner action; otherwise prepare exact identity, validate current authority and challenge, act once, re-observe owner truth, commit one transition, and emit or recover the original signal from that commit") (extent "one transition attempt and exact owner operation plus the explicitly classified journal and signal primitives that form its well-founded base; no component API retry count timeout threshold human-gate policy business disposition acceptance or rollout; no claim that an unqualified primitive is trustworthy") (examples "a pure eligibility edge commits without mutation" "a Vellum publication is prepared and observed under one operation identity" "a lost commit reply is re-observed before signal recovery"))
// @rune:end

// Generated by smith from the typed IR of pantheon-sovereign-effect-settlement.rune. Do not edit by hand.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PantheonSovereignEffectSettlementState {
    EffectClassified,
    OperationPrepared,
    EffectAuthorized,
    AuthorityPending,
    ActionAdmitted,
    OwnerResultObserved,
    TransitionCommitted,
    EffectSettled,
    EffectPending,
    SignalRecoveryOutstanding,
    SignalPresenceConfirmed,
    SignalReadmissionConfirmed,
    EffectRefused,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PantheonSovereignEffectSettlementSignal {
    ActionAdmitted,
    AuthorityHeld,
    EffectAuthorized,
    EffectHeld,
    EffectRefused,
    EffectSettled,
    OperationPrepared,
    OwnerResultObserved,
    OwnerResultReconciled,
    PureTransitionCommitted,
    SignalReadmitted,
    SignalReconciled,
    SignalRecoveryHeld,
    TransitionCommitObserved,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PantheonSovereignEffectSettlementRung {
    Compelled,
    Choose,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PantheonSovereignEffectSettlementObligationKind {
    Precondition,
    Postcondition,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PantheonSovereignEffectSettlementObligation {
    pub machine: &'static str,
    pub from: &'static str,
    pub to: &'static str,
    pub signal: &'static str,
    pub kind: PantheonSovereignEffectSettlementObligationKind,
    pub digest: &'static str,
    pub expression: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PantheonSovereignEffectSettlementInvocation {
    pub machine: &'static str,
    pub from: &'static str,
    pub to: &'static str,
    pub signal: &'static str,
    pub child: &'static str,
    pub digest: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PantheonSovereignEffectSettlementInvocationVerdict {
    Succeeded,
    Refused,
    Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PantheonSovereignEffectSettlementCandidate {
    edge: usize,
    pub state: PantheonSovereignEffectSettlementState,
    pub signal: PantheonSovereignEffectSettlementSignal,
}
pub trait PantheonSovereignEffectSettlementEvaluator {
    fn evaluate(
        &mut self,
        obligation: &PantheonSovereignEffectSettlementObligation,
    ) -> bool;
    fn settle_invocation(
        &mut self,
        _invocation: &PantheonSovereignEffectSettlementInvocation,
    ) -> PantheonSovereignEffectSettlementInvocationVerdict {
        PantheonSovereignEffectSettlementInvocationVerdict::Unknown
    }
}
pub trait PantheonSovereignEffectSettlementChooser {
    fn choose(
        &mut self,
        state: PantheonSovereignEffectSettlementState,
        eligible: &[PantheonSovereignEffectSettlementCandidate],
    ) -> Option<usize>;
}
pub trait PantheonSovereignEffectSettlementObserver {
    fn observe(&mut self, observation: &PantheonSovereignEffectSettlementObservation);
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PantheonSovereignEffectSettlementLineage {
    pub source_sha256: &'static str,
    pub typed_ir_sha256: &'static str,
    pub smith_sha256: &'static str,
    pub target: &'static str,
    pub format_version: u32,
}
pub const PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE: PantheonSovereignEffectSettlementLineage = PantheonSovereignEffectSettlementLineage {
    source_sha256: "sha256:ed08ff8babbde2bdfdddab5547cc2c2fcbb3cf2bf96db5fb269f8df6e473db2a",
    typed_ir_sha256: "sha256:05df33fd5707c0140847615913669d389cd6690de33d7cc0b9a8e4e84c70621e",
    smith_sha256: "sha256:e7c493cf532bb6f5531fb952fba3d5c4cf857686c661555fadb6eefbc366928a",
    target: "rust",
    format_version: 1u32,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PantheonSovereignEffectSettlementRefusal {
    NoEligibleTransition,
    PreconditionDenied { obligation_digest: &'static str },
    InvokedMachineRefused { invocation_digest: &'static str },
    InvokedMachineUnknown { invocation_digest: &'static str },
    PostconditionDenied { obligation_digest: &'static str },
    CompelledCardinality { eligible: usize },
    ChoiceDeclined,
    ChoiceOutOfRange { selected: usize, eligible: usize },
    InvalidGeneratedEdge,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PantheonSovereignEffectSettlementObservationOutcome {
    Advanced,
    NoEligibleTransition,
    PreconditionDenied,
    InvokedMachineRefused,
    InvokedMachineUnknown,
    PostconditionDenied,
    CompelledCardinality,
    ChoiceDeclined,
    ChoiceOutOfRange,
    InvalidGeneratedEdge,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PantheonSovereignEffectSettlementObservation {
    pub lineage: &'static PantheonSovereignEffectSettlementLineage,
    pub outcome: PantheonSovereignEffectSettlementObservationOutcome,
    pub obligation_digest: Option<&'static str>,
    pub duration_nanos: u64,
    pub evaluated_obligations: usize,
    pub eligible_transitions: usize,
    pub candidate_capacity: usize,
    pub resource_error: bool,
    pub saturation: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PantheonSovereignEffectSettlementAdvanced {
    pub state: PantheonSovereignEffectSettlementState,
    pub signal: PantheonSovereignEffectSettlementSignal,
    pub lineage: &'static PantheonSovereignEffectSettlementLineage,
}
impl PantheonSovereignEffectSettlementState {
    pub const INITIAL: Self = Self::EffectClassified;
    pub fn advance<E, C, O>(
        self,
        evaluator: &mut E,
        chooser: &mut C,
        observer: &mut O,
    ) -> Result<
        PantheonSovereignEffectSettlementAdvanced,
        PantheonSovereignEffectSettlementRefusal,
    >
    where
        E: PantheonSovereignEffectSettlementEvaluator,
        C: PantheonSovereignEffectSettlementChooser,
        O: PantheonSovereignEffectSettlementObserver,
    {
        let started = std::time::Instant::now();
        let mut evaluated_obligations = 0usize;
        let mut eligible_transitions = 0usize;
        let mut candidate_capacity = 0usize;
        let result = self
            .advance_inner(
                evaluator,
                chooser,
                &mut evaluated_obligations,
                &mut eligible_transitions,
                &mut candidate_capacity,
            );
        let (outcome, obligation_digest) = match result {
            Ok(_) => {
                (PantheonSovereignEffectSettlementObservationOutcome::Advanced, None)
            }
            Err(PantheonSovereignEffectSettlementRefusal::NoEligibleTransition) => {
                (
                    PantheonSovereignEffectSettlementObservationOutcome::NoEligibleTransition,
                    None,
                )
            }
            Err(
                PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                    obligation_digest,
                },
            ) => {
                (
                    PantheonSovereignEffectSettlementObservationOutcome::PreconditionDenied,
                    Some(obligation_digest),
                )
            }
            Err(
                PantheonSovereignEffectSettlementRefusal::InvokedMachineRefused {
                    invocation_digest,
                },
            ) => {
                (
                    PantheonSovereignEffectSettlementObservationOutcome::InvokedMachineRefused,
                    Some(invocation_digest),
                )
            }
            Err(
                PantheonSovereignEffectSettlementRefusal::InvokedMachineUnknown {
                    invocation_digest,
                },
            ) => {
                (
                    PantheonSovereignEffectSettlementObservationOutcome::InvokedMachineUnknown,
                    Some(invocation_digest),
                )
            }
            Err(
                PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                    obligation_digest,
                },
            ) => {
                (
                    PantheonSovereignEffectSettlementObservationOutcome::PostconditionDenied,
                    Some(obligation_digest),
                )
            }
            Err(
                PantheonSovereignEffectSettlementRefusal::CompelledCardinality { .. },
            ) => {
                (
                    PantheonSovereignEffectSettlementObservationOutcome::CompelledCardinality,
                    None,
                )
            }
            Err(PantheonSovereignEffectSettlementRefusal::ChoiceDeclined) => {
                (
                    PantheonSovereignEffectSettlementObservationOutcome::ChoiceDeclined,
                    None,
                )
            }
            Err(PantheonSovereignEffectSettlementRefusal::ChoiceOutOfRange { .. }) => {
                (
                    PantheonSovereignEffectSettlementObservationOutcome::ChoiceOutOfRange,
                    None,
                )
            }
            Err(PantheonSovereignEffectSettlementRefusal::InvalidGeneratedEdge) => {
                (
                    PantheonSovereignEffectSettlementObservationOutcome::InvalidGeneratedEdge,
                    None,
                )
            }
        };
        let observation = PantheonSovereignEffectSettlementObservation {
            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
            outcome,
            obligation_digest,
            duration_nanos: u64::try_from(started.elapsed().as_nanos())
                .unwrap_or(u64::MAX),
            evaluated_obligations,
            eligible_transitions,
            candidate_capacity,
            resource_error: false,
            saturation: false,
        };
        let _ = std::panic::catch_unwind(
            std::panic::AssertUnwindSafe(|| {
                observer.observe(&observation);
            }),
        );
        result
    }
    fn advance_inner<E, C>(
        self,
        evaluator: &mut E,
        chooser: &mut C,
        evaluated_obligations: &mut usize,
        eligible_transitions: &mut usize,
        candidate_capacity: &mut usize,
    ) -> Result<
        PantheonSovereignEffectSettlementAdvanced,
        PantheonSovereignEffectSettlementRefusal,
    >
    where
        E: PantheonSovereignEffectSettlementEvaluator,
        C: PantheonSovereignEffectSettlementChooser,
    {
        match self {
            Self::EffectClassified => {
                let rung = PantheonSovereignEffectSettlementRung::Choose;
                let mut eligible: Vec<PantheonSovereignEffectSettlementCandidate> = Vec::new();
                let mut first_refusal: Option<
                    PantheonSovereignEffectSettlementRefusal,
                > = None;
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(EffectClassified),
                            to: stringify!(TransitionCommitted),
                            signal: stringify!(PureTransitionCommitted),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:ac25bd33fd919d8c3655ad159572201fe7a010fa05f7f83bc9c4323fe02d4741",
                            expression: "the reviewed classification is evaluation-only; the complete current transition checkpoint and edge predicate hold; no sovereign owner action durable external write or human disposition is performed; one authoritative transition commit atomically binds its stable signal-obligation identity signal owner schema and codec versions canonical payload digest immutable creation time and exact bytes or immutable reconstruction snapshot; and the exact commit and signal envelope are durably re-observed",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:ac25bd33fd919d8c3655ad159572201fe7a010fa05f7f83bc9c4323fe02d4741",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 0usize,
                                state: Self::TransitionCommitted,
                                signal: PantheonSovereignEffectSettlementSignal::PureTransitionCommitted,
                            });
                    }
                }
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(EffectClassified),
                            to: stringify!(OperationPrepared),
                            signal: stringify!(OperationPrepared),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:d3670e86b527af7130c2db19422bc9bc496874a0d56126b6283ae3008f9e788c",
                            expression: "the reviewed classification is owner-effectful and names one sovereign owner bounded action authenticated session handle artifact lineage authority human-gate and action-admission owners contract versions authority scope challenge purpose expected input observation contract transition identity initial owner-observed fence and recovery route; the action-admission contract names one owner-qualified atomic consume-decision-and-admit-same-operation-or-return-prior primitive rather than composing a distributed pseudo-transaction; the exact operation identity and canonical bytes are durably prepared before action; caller-supplied principal or authority claims are excluded",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:d3670e86b527af7130c2db19422bc9bc496874a0d56126b6283ae3008f9e788c",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 1usize,
                                state: Self::OperationPrepared,
                                signal: PantheonSovereignEffectSettlementSignal::OperationPrepared,
                            });
                    }
                }
                *eligible_transitions = eligible.len();
                *candidate_capacity = eligible.capacity();
                if eligible.is_empty() {
                    return Err(
                        first_refusal
                            .unwrap_or(
                                PantheonSovereignEffectSettlementRefusal::NoEligibleTransition,
                            ),
                    );
                }
                let selected = if eligible.len() == 1 {
                    0
                } else {
                    match rung {
                        PantheonSovereignEffectSettlementRung::Compelled => {
                            return Err(PantheonSovereignEffectSettlementRefusal::CompelledCardinality {
                                eligible: eligible.len(),
                            });
                        }
                        PantheonSovereignEffectSettlementRung::Choose => {
                            match chooser.choose(self, &eligible) {
                                Some(index) if index < eligible.len() => index,
                                Some(index) => {
                                    return Err(PantheonSovereignEffectSettlementRefusal::ChoiceOutOfRange {
                                        selected: index,
                                        eligible: eligible.len(),
                                    });
                                }
                                None => {
                                    return Err(
                                        PantheonSovereignEffectSettlementRefusal::ChoiceDeclined,
                                    );
                                }
                            }
                        }
                    }
                };
                match eligible[selected].edge {
                    0usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(EffectClassified),
                                to: stringify!(TransitionCommitted),
                                signal: stringify!(PureTransitionCommitted),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:7e1ac9eb0a04ba79ff38bb092954fdaf64f1e89a2fef46aa32843c568400e974",
                                expression: "the authoritative transition journal binds source destination edge operation result checkpoint commit identity stable signal-obligation identity signal owner schema and codec versions canonical payload digest immutable creation time and exact bytes or an immutable snapshot sufficient to reconstruct them exactly once",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:7e1ac9eb0a04ba79ff38bb092954fdaf64f1e89a2fef46aa32843c568400e974",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::TransitionCommitted,
                            signal: PantheonSovereignEffectSettlementSignal::PureTransitionCommitted,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    1usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(EffectClassified),
                                to: stringify!(OperationPrepared),
                                signal: stringify!(OperationPrepared),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:4a2a6c49a6d286919f791e52e1ddd44e2f390a7274ba26aebd3357b6c4eeca8b",
                                expression: "one operation identity and canonical bytes bind cycle edge transition sovereign owner bounded action authenticated session handle artifact lineage named authority human-gate and action-admission owners contract versions authority scope challenge purpose expected inputs initial owner-observed fence and recovery route without accepting a caller-supplied principal as current truth",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:4a2a6c49a6d286919f791e52e1ddd44e2f390a7274ba26aebd3357b6c4eeca8b",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::OperationPrepared,
                            signal: PantheonSovereignEffectSettlementSignal::OperationPrepared,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    _ => {
                        Err(
                            PantheonSovereignEffectSettlementRefusal::InvalidGeneratedEdge,
                        )
                    }
                }
            }
            Self::OperationPrepared => {
                let rung = PantheonSovereignEffectSettlementRung::Choose;
                let mut eligible: Vec<PantheonSovereignEffectSettlementCandidate> = Vec::new();
                let mut first_refusal: Option<
                    PantheonSovereignEffectSettlementRefusal,
                > = None;
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(OperationPrepared),
                            to: stringify!(EffectAuthorized),
                            signal: stringify!(EffectAuthorized),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:e9c048871626cead8d63181539e2497fba0e47bf765ba4026890e411d400c5b0",
                            expression: "operation-prepared's outcomes hold; the governing intent revision checkpoint owner-observed current principal standing scope inputs operation identity authenticated session artifact named authority human-gate and action-admission owners contract versions and owner-observed fence remain current; human-gate applicability is owner-determined with unknown treated as applicable; Aegis supplies non-bearer current-principal standing and challenge-mechanics evidence while the accountable human gate owner supplies its current applicability contract and an exact approve disposition for every applicable gate; the authority owner checks the exact operation principal standing session artifact scope policy revocation epoch fence challenge gate applicability gate-owner contract and disposition evidence and issues or returns prior truth for one inert nontransferable single-use decision bound to the named action-admission owner; issue is not the revocation linearization point or action authority; the decision is consumable only through the bound action-admission primitive for this operation and is never caller authority; and no required fact or decision result is unavailable ambiguous disputed inconclusive denied owner-classified as nonapproval or changed",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:e9c048871626cead8d63181539e2497fba0e47bf765ba4026890e411d400c5b0",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 2usize,
                                state: Self::EffectAuthorized,
                                signal: PantheonSovereignEffectSettlementSignal::EffectAuthorized,
                            });
                    }
                }
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(OperationPrepared),
                            to: stringify!(AuthorityPending),
                            signal: stringify!(AuthorityHeld),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:caced3f408ee609eb33f614c7ecc9689315d1cecde54ede8816619d70560901e",
                            expression: "operation-prepared's outcomes hold; a required current principal standing scope session policy revocation fence human-gate applicability challenge substantive human disposition or authority-decision issue or prior-truth fact is unavailable ambiguous disputed inconclusive or owner-classified as a nonterminal defer rather than definitively denied; the same operation and canonical bytes any allocated decision identity known consumption state resolution owner and safe next observation are retained in the existing operation registry or settlement journal; and no sovereign action replacement operation transition commit or signal occurs",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:caced3f408ee609eb33f614c7ecc9689315d1cecde54ede8816619d70560901e",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 3usize,
                                state: Self::AuthorityPending,
                                signal: PantheonSovereignEffectSettlementSignal::AuthorityHeld,
                            });
                    }
                }
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(OperationPrepared),
                            to: stringify!(EffectRefused),
                            signal: stringify!(EffectRefused),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:7f331e0f05c8ab807e0a3d6e7013de4e4b930b2564f4c82378af56416e0fe7ad",
                            expression: "operation-prepared's outcomes hold; the authority owner action owner or accountable human gate owner returns a definitive denial rejection expired session revoked epoch stale fence scope mismatch changed artifact or other closed incompatibility; no unresolved fact could make that local authorization succeed; and no sovereign action transition commit or advancing signal occurs",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:7f331e0f05c8ab807e0a3d6e7013de4e4b930b2564f4c82378af56416e0fe7ad",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 4usize,
                                state: Self::EffectRefused,
                                signal: PantheonSovereignEffectSettlementSignal::EffectRefused,
                            });
                    }
                }
                *eligible_transitions = eligible.len();
                *candidate_capacity = eligible.capacity();
                if eligible.is_empty() {
                    return Err(
                        first_refusal
                            .unwrap_or(
                                PantheonSovereignEffectSettlementRefusal::NoEligibleTransition,
                            ),
                    );
                }
                let selected = if eligible.len() == 1 {
                    0
                } else {
                    match rung {
                        PantheonSovereignEffectSettlementRung::Compelled => {
                            return Err(PantheonSovereignEffectSettlementRefusal::CompelledCardinality {
                                eligible: eligible.len(),
                            });
                        }
                        PantheonSovereignEffectSettlementRung::Choose => {
                            match chooser.choose(self, &eligible) {
                                Some(index) if index < eligible.len() => index,
                                Some(index) => {
                                    return Err(PantheonSovereignEffectSettlementRefusal::ChoiceOutOfRange {
                                        selected: index,
                                        eligible: eligible.len(),
                                    });
                                }
                                None => {
                                    return Err(
                                        PantheonSovereignEffectSettlementRefusal::ChoiceDeclined,
                                    );
                                }
                            }
                        }
                    }
                };
                match eligible[selected].edge {
                    2usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(OperationPrepared),
                                to: stringify!(EffectAuthorized),
                                signal: stringify!(EffectAuthorized),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:b20635c07263e7aebccb11c8f127735c4e4a3b350fb85ecea0f4b71aeaaafc37",
                                expression: "one inert authority-owner decision identity binds the exact prepared operation owner-observed principal and standing evidence session artifact scope challenge current human-gate applicability gate-owner contract and disposition evidence policy revocation epoch fence named action-admission owner and decision contract for later single-use atomic consumption; it is not action admission or bearer authority",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:b20635c07263e7aebccb11c8f127735c4e4a3b350fb85ecea0f4b71aeaaafc37",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::EffectAuthorized,
                            signal: PantheonSovereignEffectSettlementSignal::EffectAuthorized,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    3usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(OperationPrepared),
                                to: stringify!(AuthorityPending),
                                signal: stringify!(AuthorityHeld),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:2a68068554f1855adf9bfd49a4965318d05c925555d79bcf204aada6f5315e18",
                                expression: "the prepared operation authenticated session artifact lineage named authority human-gate and action-admission owners contract versions scope challenge initial fence current known authority facts applicable human-gate question any allocated authority-decision identity known consumption and admission state recovery-ownership state resolution owner and safe next owner-native observation are retained while sovereign action is prohibited",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:2a68068554f1855adf9bfd49a4965318d05c925555d79bcf204aada6f5315e18",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::AuthorityPending,
                            signal: PantheonSovereignEffectSettlementSignal::AuthorityHeld,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    4usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(OperationPrepared),
                                to: stringify!(EffectRefused),
                                signal: stringify!(EffectRefused),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:5d63bf203ff010c136e2231f8463d2ecc274a2b72802d491c22c0626e94262f9",
                                expression: "the exact refusal no-effect abnormal result or stale authorization remains attributable and no transition signal claims advancement",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:5d63bf203ff010c136e2231f8463d2ecc274a2b72802d491c22c0626e94262f9",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::EffectRefused,
                            signal: PantheonSovereignEffectSettlementSignal::EffectRefused,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    _ => {
                        Err(
                            PantheonSovereignEffectSettlementRefusal::InvalidGeneratedEdge,
                        )
                    }
                }
            }
            Self::EffectAuthorized => {
                let rung = PantheonSovereignEffectSettlementRung::Choose;
                let mut eligible: Vec<PantheonSovereignEffectSettlementCandidate> = Vec::new();
                let mut first_refusal: Option<
                    PantheonSovereignEffectSettlementRefusal,
                > = None;
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(EffectAuthorized),
                            to: stringify!(AuthorityPending),
                            signal: stringify!(AuthorityHeld),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:0156fbb2206bbc841499d7657db8b040f6b288c0ac57884053f4a67a83df5b8b",
                            expression: "effect-authorized's outcomes hold; the action owner cannot establish the exact authority decision validation or single-use consumption result because it is unavailable ambiguous disputed or inconclusive; owner-native evidence definitively proves that no sovereign action admission or action occurred; the same operation canonical bytes decision identity known consumption state resolution owner and safe authority-owner lookup are retained; and no replacement decision operation action transition commit or signal occurs",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:0156fbb2206bbc841499d7657db8b040f6b288c0ac57884053f4a67a83df5b8b",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 7usize,
                                state: Self::AuthorityPending,
                                signal: PantheonSovereignEffectSettlementSignal::AuthorityHeld,
                            });
                    }
                }
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(EffectAuthorized),
                            to: stringify!(EffectRefused),
                            signal: stringify!(EffectRefused),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:012b65e14f415ec34f3c44731c536a6d53b91038119dda8b0e92b996ba3e5b1e",
                            expression: "effect-authorized's outcomes hold; the action-admission owner definitively proves the authority decision is expired or that owner-observed principal standing session gate applicability gate-owner contract approval disposition policy revocation fence operation artifact scope decision or named owner changed is mismatched substituted transferred already consumed by another operation or owner or is otherwise invalid before action-admission linearization; owner-native evidence proves no decision consumption sovereign action admission or action occurred; and no transition commit advancing signal or parent disposition is inferred",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:012b65e14f415ec34f3c44731c536a6d53b91038119dda8b0e92b996ba3e5b1e",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 8usize,
                                state: Self::EffectRefused,
                                signal: PantheonSovereignEffectSettlementSignal::EffectRefused,
                            });
                    }
                }
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(EffectAuthorized),
                            to: stringify!(EffectPending),
                            signal: stringify!(EffectHeld),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:f572de7a971271767596ae3d51578740d77c833bb24b7d40fac7c85e4ad62c1f",
                            expression: "effect-authorized's outcomes hold; the named action-admission owner's atomic consume-decision-and-admit-same-operation-or-return-prior primitive or the admitted action may have taken effect but its exact result is unavailable ambiguous stale disputed conflicting or unknown; zero action cannot be definitively proved; the original operation canonical bytes decision identity possible admission and action effects action-admission-unknown phase reconciliation owner and safe owner-native admission lookup are durably retained; and no decision consumption action admission sovereign action transition commit or signal is retried",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:f572de7a971271767596ae3d51578740d77c833bb24b7d40fac7c85e4ad62c1f",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 9usize,
                                state: Self::EffectPending,
                                signal: PantheonSovereignEffectSettlementSignal::EffectHeld,
                            });
                    }
                }
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(EffectAuthorized),
                            to: stringify!(ActionAdmitted),
                            signal: stringify!(ActionAdmitted),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:c527499b65b393b7aab1b663f841f42c283de74d1ec711ca7e30e90db9f80f36",
                            expression: "effect-authorized's outcomes hold; one named action-admission owner atomically re-observes and validates the exact owner-observed current principal standing session policy revocation epoch fence challenge current human-gate applicability gate-owner contract and unwithdrawn disposition operation artifact scope decision and named action owner consumes the decision and admits or returns prior truth for the prepared action under that same operation identity; unknown gate applicability is treated as applicable and pending rather than admitted; any principal standing gate applicability disposition contract session policy revocation fence operation artifact scope or owner change before admission denies or returns to the typed pre-action frontier; this atomic action admission is the revocation linearization point, so later revocation cannot retroactively cancel the already-admitted action and prevents new admission under the stale epoch; the primitive has one accountable owner or an owner-qualified proven atomic transaction and is not a cross-owner read-then-write composition; the decision is not a caller bearer capability; the admitted operation may be executed at most once by its sovereign owner; and no owner-result transition commit or signal is inferred",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:c527499b65b393b7aab1b663f841f42c283de74d1ec711ca7e30e90db9f80f36",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 10usize,
                                state: Self::ActionAdmitted,
                                signal: PantheonSovereignEffectSettlementSignal::ActionAdmitted,
                            });
                    }
                }
                *eligible_transitions = eligible.len();
                *candidate_capacity = eligible.capacity();
                if eligible.is_empty() {
                    return Err(
                        first_refusal
                            .unwrap_or(
                                PantheonSovereignEffectSettlementRefusal::NoEligibleTransition,
                            ),
                    );
                }
                let selected = if eligible.len() == 1 {
                    0
                } else {
                    match rung {
                        PantheonSovereignEffectSettlementRung::Compelled => {
                            return Err(PantheonSovereignEffectSettlementRefusal::CompelledCardinality {
                                eligible: eligible.len(),
                            });
                        }
                        PantheonSovereignEffectSettlementRung::Choose => {
                            match chooser.choose(self, &eligible) {
                                Some(index) if index < eligible.len() => index,
                                Some(index) => {
                                    return Err(PantheonSovereignEffectSettlementRefusal::ChoiceOutOfRange {
                                        selected: index,
                                        eligible: eligible.len(),
                                    });
                                }
                                None => {
                                    return Err(
                                        PantheonSovereignEffectSettlementRefusal::ChoiceDeclined,
                                    );
                                }
                            }
                        }
                    }
                };
                match eligible[selected].edge {
                    7usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(EffectAuthorized),
                                to: stringify!(AuthorityPending),
                                signal: stringify!(AuthorityHeld),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:77a85a08f99d2e1e70c68d4f352c7fad30a9dda35cec65685f9d9901a24f2fce",
                                expression: "the prepared operation authenticated session artifact lineage named authority human-gate and action-admission owners contract versions scope challenge initial fence current known authority facts applicable human-gate question any allocated authority-decision identity known consumption and admission state recovery-ownership state resolution owner and safe next owner-native observation are retained while sovereign action is prohibited",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:77a85a08f99d2e1e70c68d4f352c7fad30a9dda35cec65685f9d9901a24f2fce",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::AuthorityPending,
                            signal: PantheonSovereignEffectSettlementSignal::AuthorityHeld,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    8usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(EffectAuthorized),
                                to: stringify!(EffectRefused),
                                signal: stringify!(EffectRefused),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:4cfbc759cacc0fce0f02827b2010e7ec879c7a2264fd893f8cf63439b8f234b6",
                                expression: "the exact refusal no-effect abnormal result or stale authorization remains attributable and no transition signal claims advancement",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:4cfbc759cacc0fce0f02827b2010e7ec879c7a2264fd893f8cf63439b8f234b6",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::EffectRefused,
                            signal: PantheonSovereignEffectSettlementSignal::EffectRefused,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    9usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(EffectAuthorized),
                                to: stringify!(EffectPending),
                                signal: stringify!(EffectHeld),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:48fed81b04217e4a54ed297ffb2c4bf060c0c4d723db585a773eb4e034b53dad",
                                expression: "the prepared operation source transition possible effects known observations typed pending phase and owner-linked reconciliation remain exact and any dependent retry is ineligible; pending phase is action-admission-unknown admitted-action-result-unknown or transition-commit-unknown",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:48fed81b04217e4a54ed297ffb2c4bf060c0c4d723db585a773eb4e034b53dad",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::EffectPending,
                            signal: PantheonSovereignEffectSettlementSignal::EffectHeld,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    10usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(EffectAuthorized),
                                to: stringify!(ActionAdmitted),
                                signal: stringify!(ActionAdmitted),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:5280e6aa8b0611a8870f62acbd883ad52c07fabb3fb7c59a4728d98d655f665c",
                                expression: "the exact authority decision is consumed and the original operation is durably admitted once by the named action-admission owner at the revocation linearization point",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:5280e6aa8b0611a8870f62acbd883ad52c07fabb3fb7c59a4728d98d655f665c",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::ActionAdmitted,
                            signal: PantheonSovereignEffectSettlementSignal::ActionAdmitted,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    _ => {
                        Err(
                            PantheonSovereignEffectSettlementRefusal::InvalidGeneratedEdge,
                        )
                    }
                }
            }
            Self::AuthorityPending => {
                let rung = PantheonSovereignEffectSettlementRung::Choose;
                let mut eligible: Vec<PantheonSovereignEffectSettlementCandidate> = Vec::new();
                let mut first_refusal: Option<
                    PantheonSovereignEffectSettlementRefusal,
                > = None;
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(AuthorityPending),
                            to: stringify!(EffectAuthorized),
                            signal: stringify!(EffectAuthorized),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:7c42f276389e933e7155e81364614caf202e6003b508f7e4612468bdd1fea9fb",
                            expression: "authority-pending's outcomes hold; fresh owner-native observation proves the original governing intent revision checkpoint standing scope inputs artifact operation identity authenticated session named authority human-gate and action-admission owners contract versions policy revocation epoch and every applicable human-gate fact remain exact; either the original fence remains current or the operation owner atomically claims or transfers recovery ownership fences the prior incarnation and returns an owner-native adoption proof without rewriting operation bytes or granting action authority; Aegis supplies only non-bearer identity and challenge evidence; the accountable human gate owner supplies each substantive approve disposition; and the authority owner issues or returns prior truth for the same inert nontransferable single-use operation-bound decision; this edge is uniformly classified as an authority-owner effect even when prior truth is returned; no caller or prior observation is bearer authority; and no action occurs on this edge",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:7c42f276389e933e7155e81364614caf202e6003b508f7e4612468bdd1fea9fb",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 5usize,
                                state: Self::EffectAuthorized,
                                signal: PantheonSovereignEffectSettlementSignal::EffectAuthorized,
                            });
                    }
                }
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(AuthorityPending),
                            to: stringify!(EffectRefused),
                            signal: stringify!(EffectRefused),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:89bc132acba74241a7fa598efd43fbb5c597736bdb8613096179ceed5e678e50",
                            expression: "authority-pending's outcomes hold; fresh owner-native observation definitively proves denial rejection expiry revocation stale or conflicting fence scope mismatch changed artifact an owner-classified definitive local refusal disposition or another closed authorization incompatibility for the original operation; a defer remains authority-pending unless the accountable gate owner's admitted contract explicitly classifies that exact disposition as terminal for this attempt; no sovereign action transition commit or advancing signal occurs; and the exact resolution remains local evidence rather than parent or business refusal",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:89bc132acba74241a7fa598efd43fbb5c597736bdb8613096179ceed5e678e50",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 6usize,
                                state: Self::EffectRefused,
                                signal: PantheonSovereignEffectSettlementSignal::EffectRefused,
                            });
                    }
                }
                *eligible_transitions = eligible.len();
                *candidate_capacity = eligible.capacity();
                if eligible.is_empty() {
                    return Err(
                        first_refusal
                            .unwrap_or(
                                PantheonSovereignEffectSettlementRefusal::NoEligibleTransition,
                            ),
                    );
                }
                let selected = if eligible.len() == 1 {
                    0
                } else {
                    match rung {
                        PantheonSovereignEffectSettlementRung::Compelled => {
                            return Err(PantheonSovereignEffectSettlementRefusal::CompelledCardinality {
                                eligible: eligible.len(),
                            });
                        }
                        PantheonSovereignEffectSettlementRung::Choose => {
                            match chooser.choose(self, &eligible) {
                                Some(index) if index < eligible.len() => index,
                                Some(index) => {
                                    return Err(PantheonSovereignEffectSettlementRefusal::ChoiceOutOfRange {
                                        selected: index,
                                        eligible: eligible.len(),
                                    });
                                }
                                None => {
                                    return Err(
                                        PantheonSovereignEffectSettlementRefusal::ChoiceDeclined,
                                    );
                                }
                            }
                        }
                    }
                };
                match eligible[selected].edge {
                    5usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(AuthorityPending),
                                to: stringify!(EffectAuthorized),
                                signal: stringify!(EffectAuthorized),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:c68b02173d161f02c505021b44f19c953d61973f7be9094fe380bde770869950",
                                expression: "one inert authority-owner decision identity binds the exact prepared operation owner-observed principal and standing evidence session artifact scope challenge current human-gate applicability gate-owner contract and disposition evidence policy revocation epoch fence named action-admission owner and decision contract for later single-use atomic consumption; it is not action admission or bearer authority",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:c68b02173d161f02c505021b44f19c953d61973f7be9094fe380bde770869950",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::EffectAuthorized,
                            signal: PantheonSovereignEffectSettlementSignal::EffectAuthorized,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    6usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(AuthorityPending),
                                to: stringify!(EffectRefused),
                                signal: stringify!(EffectRefused),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:de46b99570c04815384623f9cc9abac4bd1b83805aa41d4a260f338550c5951f",
                                expression: "the exact refusal no-effect abnormal result or stale authorization remains attributable and no transition signal claims advancement",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:de46b99570c04815384623f9cc9abac4bd1b83805aa41d4a260f338550c5951f",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::EffectRefused,
                            signal: PantheonSovereignEffectSettlementSignal::EffectRefused,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    _ => {
                        Err(
                            PantheonSovereignEffectSettlementRefusal::InvalidGeneratedEdge,
                        )
                    }
                }
            }
            Self::ActionAdmitted => {
                let rung = PantheonSovereignEffectSettlementRung::Choose;
                let mut eligible: Vec<PantheonSovereignEffectSettlementCandidate> = Vec::new();
                let mut first_refusal: Option<
                    PantheonSovereignEffectSettlementRefusal,
                > = None;
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(ActionAdmitted),
                            to: stringify!(OwnerResultObserved),
                            signal: stringify!(OwnerResultObserved),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:2a65d794eb66b591b2e453721e67e1338851063c4380e7af4b3d4eddfbbf1eb4",
                            expression: "action-admitted's outcomes hold; owner-native read-only observation of the exact original admitted operation yields definitive success refusal no-effect or abnormal-effect under the retained action-admission identity; no action decision consumption admission transition commit or signal is repeated; and the result remains distinct from transition advancement",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:2a65d794eb66b591b2e453721e67e1338851063c4380e7af4b3d4eddfbbf1eb4",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 11usize,
                                state: Self::OwnerResultObserved,
                                signal: PantheonSovereignEffectSettlementSignal::OwnerResultObserved,
                            });
                    }
                }
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(ActionAdmitted),
                            to: stringify!(EffectPending),
                            signal: stringify!(EffectHeld),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:00417cee6ec1353eb771dda7c6135a8885332f53938397fe9cfa0ce22780f42b",
                            expression: "action-admitted's outcomes hold; the exact admitted action result is unavailable ambiguous stale disputed conflicting or unknown; its operation admission decision consumption possible effects admitted-action-result-unknown phase result owner and safe lookup are durably retained; and no action admission action transition commit signal or successor authority is retried",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:00417cee6ec1353eb771dda7c6135a8885332f53938397fe9cfa0ce22780f42b",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 12usize,
                                state: Self::EffectPending,
                                signal: PantheonSovereignEffectSettlementSignal::EffectHeld,
                            });
                    }
                }
                *eligible_transitions = eligible.len();
                *candidate_capacity = eligible.capacity();
                if eligible.is_empty() {
                    return Err(
                        first_refusal
                            .unwrap_or(
                                PantheonSovereignEffectSettlementRefusal::NoEligibleTransition,
                            ),
                    );
                }
                let selected = if eligible.len() == 1 {
                    0
                } else {
                    match rung {
                        PantheonSovereignEffectSettlementRung::Compelled => {
                            return Err(PantheonSovereignEffectSettlementRefusal::CompelledCardinality {
                                eligible: eligible.len(),
                            });
                        }
                        PantheonSovereignEffectSettlementRung::Choose => {
                            match chooser.choose(self, &eligible) {
                                Some(index) if index < eligible.len() => index,
                                Some(index) => {
                                    return Err(PantheonSovereignEffectSettlementRefusal::ChoiceOutOfRange {
                                        selected: index,
                                        eligible: eligible.len(),
                                    });
                                }
                                None => {
                                    return Err(
                                        PantheonSovereignEffectSettlementRefusal::ChoiceDeclined,
                                    );
                                }
                            }
                        }
                    }
                };
                match eligible[selected].edge {
                    11usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(ActionAdmitted),
                                to: stringify!(OwnerResultObserved),
                                signal: stringify!(OwnerResultObserved),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:8d2e57f766a7d1e1ce70e6763b50e41725ed06849b885df3176baeb879edd2a4",
                                expression: "the exact operation yields definitive success definitive refusal definitive no-effect abnormal effect or unknown without caller reinterpretation",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:8d2e57f766a7d1e1ce70e6763b50e41725ed06849b885df3176baeb879edd2a4",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::OwnerResultObserved,
                            signal: PantheonSovereignEffectSettlementSignal::OwnerResultObserved,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    12usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(ActionAdmitted),
                                to: stringify!(EffectPending),
                                signal: stringify!(EffectHeld),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:56a87935f6ff597d5a5be84cfffb08db415db9d7d0803d6b884d2c7cc0da5f91",
                                expression: "the prepared operation source transition possible effects known observations typed pending phase and owner-linked reconciliation remain exact and any dependent retry is ineligible; pending phase is action-admission-unknown admitted-action-result-unknown or transition-commit-unknown",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:56a87935f6ff597d5a5be84cfffb08db415db9d7d0803d6b884d2c7cc0da5f91",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::EffectPending,
                            signal: PantheonSovereignEffectSettlementSignal::EffectHeld,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    _ => {
                        Err(
                            PantheonSovereignEffectSettlementRefusal::InvalidGeneratedEdge,
                        )
                    }
                }
            }
            Self::OwnerResultObserved => {
                let rung = PantheonSovereignEffectSettlementRung::Choose;
                let mut eligible: Vec<PantheonSovereignEffectSettlementCandidate> = Vec::new();
                let mut first_refusal: Option<
                    PantheonSovereignEffectSettlementRefusal,
                > = None;
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(OwnerResultObserved),
                            to: stringify!(TransitionCommitted),
                            signal: stringify!(TransitionCommitObserved),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:dae58fafdf4c84228da5b6119081150afdbdf903b9a466e46e7b51c9585dd2ff",
                            expression: "the exact owner result satisfies the selected edge; the full checkpoint and source state remain current at commit time; the transition owner commits exactly once against that source and operation identity while atomically binding the stable signal-obligation identity signal owner schema and codec versions canonical payload digest immutable creation time and exact bytes or immutable reconstruction snapshot; the exact commit and signal envelope are re-observed; and an unknown commit reply is re-observed before any retry or signal",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:dae58fafdf4c84228da5b6119081150afdbdf903b9a466e46e7b51c9585dd2ff",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 13usize,
                                state: Self::TransitionCommitted,
                                signal: PantheonSovereignEffectSettlementSignal::TransitionCommitObserved,
                            });
                    }
                }
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(OwnerResultObserved),
                            to: stringify!(EffectRefused),
                            signal: stringify!(EffectRefused),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:112b978bf11822ad4d2c38baf9f92e5ca5bf7653721790be067fbbed9720ed56",
                            expression: "the owner result is a definitive refusal no-effect abnormal effect or success that does not satisfy the exact selected edge; no business or parent terminal disposition is inferred; and no advancing transition signal emits",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:112b978bf11822ad4d2c38baf9f92e5ca5bf7653721790be067fbbed9720ed56",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 14usize,
                                state: Self::EffectRefused,
                                signal: PantheonSovereignEffectSettlementSignal::EffectRefused,
                            });
                    }
                }
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(OwnerResultObserved),
                            to: stringify!(EffectPending),
                            signal: stringify!(EffectHeld),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:5f91a6a7611f1a15a7534bedb720c97e9571b7de67ec5e4090391f352ee0b15e",
                            expression: "the exact owner result is retained but the subsequent transition commit result is unknown stale or conflicting; exact operation transition source possible commit effect transition-commit-unknown phase and reconciliation owner are durably retained; and dependent commit retry signal or successor authority remains ineligible",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:5f91a6a7611f1a15a7534bedb720c97e9571b7de67ec5e4090391f352ee0b15e",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 15usize,
                                state: Self::EffectPending,
                                signal: PantheonSovereignEffectSettlementSignal::EffectHeld,
                            });
                    }
                }
                *eligible_transitions = eligible.len();
                *candidate_capacity = eligible.capacity();
                if eligible.is_empty() {
                    return Err(
                        first_refusal
                            .unwrap_or(
                                PantheonSovereignEffectSettlementRefusal::NoEligibleTransition,
                            ),
                    );
                }
                let selected = if eligible.len() == 1 {
                    0
                } else {
                    match rung {
                        PantheonSovereignEffectSettlementRung::Compelled => {
                            return Err(PantheonSovereignEffectSettlementRefusal::CompelledCardinality {
                                eligible: eligible.len(),
                            });
                        }
                        PantheonSovereignEffectSettlementRung::Choose => {
                            match chooser.choose(self, &eligible) {
                                Some(index) if index < eligible.len() => index,
                                Some(index) => {
                                    return Err(PantheonSovereignEffectSettlementRefusal::ChoiceOutOfRange {
                                        selected: index,
                                        eligible: eligible.len(),
                                    });
                                }
                                None => {
                                    return Err(
                                        PantheonSovereignEffectSettlementRefusal::ChoiceDeclined,
                                    );
                                }
                            }
                        }
                    }
                };
                match eligible[selected].edge {
                    13usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(OwnerResultObserved),
                                to: stringify!(TransitionCommitted),
                                signal: stringify!(TransitionCommitObserved),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:87c42113347134909a7eb422d1ff805539cefefc4b2f729e01c73ae4e65b9081",
                                expression: "the authoritative transition journal binds source destination edge operation result checkpoint commit identity stable signal-obligation identity signal owner schema and codec versions canonical payload digest immutable creation time and exact bytes or an immutable snapshot sufficient to reconstruct them exactly once",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:87c42113347134909a7eb422d1ff805539cefefc4b2f729e01c73ae4e65b9081",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::TransitionCommitted,
                            signal: PantheonSovereignEffectSettlementSignal::TransitionCommitObserved,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    14usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(OwnerResultObserved),
                                to: stringify!(EffectRefused),
                                signal: stringify!(EffectRefused),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:b87722aa657c1aa833c42024f87ab65009c10fa1a92aa798ee567e6062e8fbce",
                                expression: "the exact refusal no-effect abnormal result or stale authorization remains attributable and no transition signal claims advancement",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:b87722aa657c1aa833c42024f87ab65009c10fa1a92aa798ee567e6062e8fbce",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::EffectRefused,
                            signal: PantheonSovereignEffectSettlementSignal::EffectRefused,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    15usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(OwnerResultObserved),
                                to: stringify!(EffectPending),
                                signal: stringify!(EffectHeld),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:9dbeeabdb281d3d4eea4c8dda1b50d0b3fed698c9725e5b2d5087e92dc05152c",
                                expression: "the prepared operation source transition possible effects known observations typed pending phase and owner-linked reconciliation remain exact and any dependent retry is ineligible; pending phase is action-admission-unknown admitted-action-result-unknown or transition-commit-unknown",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:9dbeeabdb281d3d4eea4c8dda1b50d0b3fed698c9725e5b2d5087e92dc05152c",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::EffectPending,
                            signal: PantheonSovereignEffectSettlementSignal::EffectHeld,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    _ => {
                        Err(
                            PantheonSovereignEffectSettlementRefusal::InvalidGeneratedEdge,
                        )
                    }
                }
            }
            Self::TransitionCommitted => {
                let rung = PantheonSovereignEffectSettlementRung::Choose;
                let mut eligible: Vec<PantheonSovereignEffectSettlementCandidate> = Vec::new();
                let mut first_refusal: Option<
                    PantheonSovereignEffectSettlementRefusal,
                > = None;
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(TransitionCommitted),
                            to: stringify!(EffectSettled),
                            signal: stringify!(EffectSettled),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:3386374e23a87ebf60e3d7bf37b258480656c462f1011db7b0470aeceda77239",
                            expression: "transition-committed's outcomes hold; the exact transition commit stable signal-obligation identity signal owner schema and codec versions payload digest immutable creation time and exact bytes or immutable reconstruction snapshot are owner-natively re-observed; the signal owner atomically admits or returns prior truth for the exact same identity and canonical bytes; owner-native observation definitively confirms delivery or prior-equivalent settlement; and no signal failure can change the committed transition or cause another owner action or transition commit",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:3386374e23a87ebf60e3d7bf37b258480656c462f1011db7b0470aeceda77239",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 16usize,
                                state: Self::EffectSettled,
                                signal: PantheonSovereignEffectSettlementSignal::EffectSettled,
                            });
                    }
                }
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(TransitionCommitted),
                            to: stringify!(SignalRecoveryOutstanding),
                            signal: stringify!(SignalRecoveryHeld),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:52e6898505975e000b01fb573f63fd32bb49669bf2929ce4ef0cfe7643095fc7",
                            expression: "transition-committed's outcomes hold; the stable signal-obligation identity signal owner schema and codec versions canonical payload digest immutable creation time and exact signal bytes or immutable reconstruction snapshot derive only from the confirmed commit; a signal-owner admission or delivery may have occurred but its result or subsequent lookup is unavailable refused unknown or history-lost rather than definitively confirmed; timeout telemetry compaction and Hermes ReplayHistoryLost do not prove absence; the exact known facts safe owner-native lookup and escalation owner are retained while current outstanding age is derived only as diagnostic observation; the committed transition remains advanced; and no owner action transition commit rollback or replacement signal identity occurs",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:52e6898505975e000b01fb573f63fd32bb49669bf2929ce4ef0cfe7643095fc7",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 17usize,
                                state: Self::SignalRecoveryOutstanding,
                                signal: PantheonSovereignEffectSettlementSignal::SignalRecoveryHeld,
                            });
                    }
                }
                *eligible_transitions = eligible.len();
                *candidate_capacity = eligible.capacity();
                if eligible.is_empty() {
                    return Err(
                        first_refusal
                            .unwrap_or(
                                PantheonSovereignEffectSettlementRefusal::NoEligibleTransition,
                            ),
                    );
                }
                let selected = if eligible.len() == 1 {
                    0
                } else {
                    match rung {
                        PantheonSovereignEffectSettlementRung::Compelled => {
                            return Err(PantheonSovereignEffectSettlementRefusal::CompelledCardinality {
                                eligible: eligible.len(),
                            });
                        }
                        PantheonSovereignEffectSettlementRung::Choose => {
                            match chooser.choose(self, &eligible) {
                                Some(index) if index < eligible.len() => index,
                                Some(index) => {
                                    return Err(PantheonSovereignEffectSettlementRefusal::ChoiceOutOfRange {
                                        selected: index,
                                        eligible: eligible.len(),
                                    });
                                }
                                None => {
                                    return Err(
                                        PantheonSovereignEffectSettlementRefusal::ChoiceDeclined,
                                    );
                                }
                            }
                        }
                    }
                };
                match eligible[selected].edge {
                    16usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(TransitionCommitted),
                                to: stringify!(EffectSettled),
                                signal: stringify!(EffectSettled),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:947702f9df02c945400b2b942af340f8a6ae6fa7f28cefb152c184c96606b31c",
                                expression: "one recognizable signal identity derives only from the exact confirmed commit and replay cannot create another transition or effect",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:947702f9df02c945400b2b942af340f8a6ae6fa7f28cefb152c184c96606b31c",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::EffectSettled,
                            signal: PantheonSovereignEffectSettlementSignal::EffectSettled,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    17usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(TransitionCommitted),
                                to: stringify!(SignalRecoveryOutstanding),
                                signal: stringify!(SignalRecoveryHeld),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:9ed4c670235bb99b3d08d0b72b684d3372e13e8a1dae92fa0aacf83d9e7008cd",
                                expression: "the exact confirmed commit stable signal-obligation identity immutable signal bytes immutable obligation-creation time signal owner schema and codec versions payload digest known delivery facts safe owner-native lookup and escalation owner are retained while the transition remains advanced",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:9ed4c670235bb99b3d08d0b72b684d3372e13e8a1dae92fa0aacf83d9e7008cd",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::SignalRecoveryOutstanding,
                            signal: PantheonSovereignEffectSettlementSignal::SignalRecoveryHeld,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    _ => {
                        Err(
                            PantheonSovereignEffectSettlementRefusal::InvalidGeneratedEdge,
                        )
                    }
                }
            }
            Self::EffectPending => {
                let rung = PantheonSovereignEffectSettlementRung::Choose;
                let mut eligible: Vec<PantheonSovereignEffectSettlementCandidate> = Vec::new();
                let mut first_refusal: Option<
                    PantheonSovereignEffectSettlementRefusal,
                > = None;
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(EffectPending),
                            to: stringify!(AuthorityPending),
                            signal: stringify!(AuthorityHeld),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:10e803850ab0230d7ed24255b21e3de6f87910fd440a5e73ececcc32749ec443",
                            expression: "effect-pending's outcomes hold; the pending phase is action-admission-unknown; owner-native lookup under the admitted consistency contract definitively proves the original operation was not admitted the decision remains unconsumed and no action occurred; the same operation canonical bytes authority context decision identity and recovery ownership are retained; fresh principal standing gate applicability disposition policy revocation fence and all other authority facts must be revalidated from authority-pending before any admission; and no decision issue consumption action admission action transition commit or signal occurs on this edge",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:10e803850ab0230d7ed24255b21e3de6f87910fd440a5e73ececcc32749ec443",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 22usize,
                                state: Self::AuthorityPending,
                                signal: PantheonSovereignEffectSettlementSignal::AuthorityHeld,
                            });
                    }
                }
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(EffectPending),
                            to: stringify!(ActionAdmitted),
                            signal: stringify!(ActionAdmitted),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:9864c48286a504b3e5e69521a037843b49ce7fe63915bc14d6d2eec10d06c9ae",
                            expression: "effect-pending's outcomes hold; the pending phase is action-admission-unknown or admitted-action-result-unknown; owner-native read-only lookup confirms the exact original operation was admitted under the bound decision action-admission owner fence and canonical bytes; mutable reply metadata is excluded; result truth remains unclaimed on this edge; and no decision consumption admission action transition commit or signal is repeated",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:9864c48286a504b3e5e69521a037843b49ce7fe63915bc14d6d2eec10d06c9ae",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 23usize,
                                state: Self::ActionAdmitted,
                                signal: PantheonSovereignEffectSettlementSignal::ActionAdmitted,
                            });
                    }
                }
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(EffectPending),
                            to: stringify!(EffectRefused),
                            signal: stringify!(EffectRefused),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:955ec924b2d7d0cbc07aa57f0ddea949fb308d371e764aa3af15e473e3e910fb",
                            expression: "effect-pending's outcomes hold; owner-native lookup definitively proves decision-consumed-without-same-operation-admission admission under changed bytes identity owner or fence multiple admission or another closed violation of the atomic admission contract; no unresolved fact could make that local contract valid; the exact counterexample and remediation owner are retained; and no decision admission action transition commit signal parent disposition or rollout is retried or inferred",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:955ec924b2d7d0cbc07aa57f0ddea949fb308d371e764aa3af15e473e3e910fb",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 24usize,
                                state: Self::EffectRefused,
                                signal: PantheonSovereignEffectSettlementSignal::EffectRefused,
                            });
                    }
                }
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(EffectPending),
                            to: stringify!(OwnerResultObserved),
                            signal: stringify!(OwnerResultReconciled),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:99e744c43a92586723cdc480838b99516dcf8e0af1fc7ca22da93a95ebfd9085",
                            expression: "effect-pending's outcomes hold; either the pending phase is admitted-action-result-unknown with the exact original admission already confirmed or the pending phase is transition-commit-unknown with the definitive owner result retained and the transition journal proves the exact commit absent; owner-native read-only lookup of the exact retained admitted operation yields or reaffirms a definitive current result; action-admission-unknown cannot use this edge and must first resolve to authority-pending action-admitted or effect-refused; a found commit must use transition-commit recovery and an unknown commit remains pending; no decision consumption admission or owner action occurs; and the result returns to commit or refusal evaluation under the current checkpoint",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:99e744c43a92586723cdc480838b99516dcf8e0af1fc7ca22da93a95ebfd9085",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 25usize,
                                state: Self::OwnerResultObserved,
                                signal: PantheonSovereignEffectSettlementSignal::OwnerResultReconciled,
                            });
                    }
                }
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(EffectPending),
                            to: stringify!(TransitionCommitted),
                            signal: stringify!(TransitionCommitObserved),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:ff973f9b289eff72e49b29a9547793be9b9500b9a88cb4ecc2896c086d282234",
                            expression: "effect-pending's outcomes hold; the pending phase is transition-commit-unknown; owner-native lookup of the exact retained transition identity proves the original commit already occurred with the retained source edge operation and result; action-admission-unknown and admitted-action-result-unknown cannot use this edge; no new commit admission or owner action occurs; and signal recovery uses the original identity",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:ff973f9b289eff72e49b29a9547793be9b9500b9a88cb4ecc2896c086d282234",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 26usize,
                                state: Self::TransitionCommitted,
                                signal: PantheonSovereignEffectSettlementSignal::TransitionCommitObserved,
                            });
                    }
                }
                *eligible_transitions = eligible.len();
                *candidate_capacity = eligible.capacity();
                if eligible.is_empty() {
                    return Err(
                        first_refusal
                            .unwrap_or(
                                PantheonSovereignEffectSettlementRefusal::NoEligibleTransition,
                            ),
                    );
                }
                let selected = if eligible.len() == 1 {
                    0
                } else {
                    match rung {
                        PantheonSovereignEffectSettlementRung::Compelled => {
                            return Err(PantheonSovereignEffectSettlementRefusal::CompelledCardinality {
                                eligible: eligible.len(),
                            });
                        }
                        PantheonSovereignEffectSettlementRung::Choose => {
                            match chooser.choose(self, &eligible) {
                                Some(index) if index < eligible.len() => index,
                                Some(index) => {
                                    return Err(PantheonSovereignEffectSettlementRefusal::ChoiceOutOfRange {
                                        selected: index,
                                        eligible: eligible.len(),
                                    });
                                }
                                None => {
                                    return Err(
                                        PantheonSovereignEffectSettlementRefusal::ChoiceDeclined,
                                    );
                                }
                            }
                        }
                    }
                };
                match eligible[selected].edge {
                    22usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(EffectPending),
                                to: stringify!(AuthorityPending),
                                signal: stringify!(AuthorityHeld),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:3836bb047f1633fe8c6eb0878dff60d1d8a4fdb167d48af6aa5694a1a78a243a",
                                expression: "the prepared operation authenticated session artifact lineage named authority human-gate and action-admission owners contract versions scope challenge initial fence current known authority facts applicable human-gate question any allocated authority-decision identity known consumption and admission state recovery-ownership state resolution owner and safe next owner-native observation are retained while sovereign action is prohibited",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:3836bb047f1633fe8c6eb0878dff60d1d8a4fdb167d48af6aa5694a1a78a243a",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::AuthorityPending,
                            signal: PantheonSovereignEffectSettlementSignal::AuthorityHeld,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    23usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(EffectPending),
                                to: stringify!(ActionAdmitted),
                                signal: stringify!(ActionAdmitted),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:a755348c5ab59932f7dd9e234a5db5fcf3c6b19831ed69c94b6d1314ecca5fd6",
                                expression: "the exact authority decision is consumed and the original operation is durably admitted once by the named action-admission owner at the revocation linearization point",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:a755348c5ab59932f7dd9e234a5db5fcf3c6b19831ed69c94b6d1314ecca5fd6",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::ActionAdmitted,
                            signal: PantheonSovereignEffectSettlementSignal::ActionAdmitted,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    24usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(EffectPending),
                                to: stringify!(EffectRefused),
                                signal: stringify!(EffectRefused),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:7f37c2fd1aeede6a12aaa894a67a209b80b2420ac2214bfdcd4ea3a357a640fc",
                                expression: "the exact refusal no-effect abnormal result or stale authorization remains attributable and no transition signal claims advancement",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:7f37c2fd1aeede6a12aaa894a67a209b80b2420ac2214bfdcd4ea3a357a640fc",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::EffectRefused,
                            signal: PantheonSovereignEffectSettlementSignal::EffectRefused,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    25usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(EffectPending),
                                to: stringify!(OwnerResultObserved),
                                signal: stringify!(OwnerResultReconciled),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:d2aa9e9b3a9f07a4058ecbc152ff369c37a179d0ec4a2cf2d88ba011b19c193d",
                                expression: "the exact operation yields definitive success definitive refusal definitive no-effect abnormal effect or unknown without caller reinterpretation",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:d2aa9e9b3a9f07a4058ecbc152ff369c37a179d0ec4a2cf2d88ba011b19c193d",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::OwnerResultObserved,
                            signal: PantheonSovereignEffectSettlementSignal::OwnerResultReconciled,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    26usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(EffectPending),
                                to: stringify!(TransitionCommitted),
                                signal: stringify!(TransitionCommitObserved),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:e73a95510801eece471cc868b4dbb50e8499bc7934afd853c8e309d2e1b7145d",
                                expression: "the authoritative transition journal binds source destination edge operation result checkpoint commit identity stable signal-obligation identity signal owner schema and codec versions canonical payload digest immutable creation time and exact bytes or an immutable snapshot sufficient to reconstruct them exactly once",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:e73a95510801eece471cc868b4dbb50e8499bc7934afd853c8e309d2e1b7145d",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::TransitionCommitted,
                            signal: PantheonSovereignEffectSettlementSignal::TransitionCommitObserved,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    _ => {
                        Err(
                            PantheonSovereignEffectSettlementRefusal::InvalidGeneratedEdge,
                        )
                    }
                }
            }
            Self::SignalRecoveryOutstanding => {
                let rung = PantheonSovereignEffectSettlementRung::Choose;
                let mut eligible: Vec<PantheonSovereignEffectSettlementCandidate> = Vec::new();
                let mut first_refusal: Option<
                    PantheonSovereignEffectSettlementRefusal,
                > = None;
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(SignalRecoveryOutstanding),
                            to: stringify!(SignalPresenceConfirmed),
                            signal: stringify!(SignalReconciled),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:9b1b7941acebebd4fe1e2ff242965d6ff871c001bbd835a426396601663faa0c",
                            expression: "signal-recovery-outstanding's outcomes hold; owner-native read-only lookup confirms the exact original signal identity owner schema and codec versions payload digest and canonical bytes already settled; mutable delivery metadata is excluded from canonical truth; no signal admission sovereign action transition commit rollback or new signal identity occurs; and the lookup result is retained as prior-equivalent settlement",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:9b1b7941acebebd4fe1e2ff242965d6ff871c001bbd835a426396601663faa0c",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 18usize,
                                state: Self::SignalPresenceConfirmed,
                                signal: PantheonSovereignEffectSettlementSignal::SignalReconciled,
                            });
                    }
                }
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(SignalRecoveryOutstanding),
                            to: stringify!(SignalReadmissionConfirmed),
                            signal: stringify!(SignalReadmitted),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:4b4db14c116bcee6b40c98528e8f204be820da3f2d14ff1307bd1224f8800509",
                            expression: "signal-recovery-outstanding's outcomes hold; the signal owner's admitted consistency and retention contract definitively proves the exact original identity absent without relying on timeout telemetry compaction or ReplayHistoryLost; the stable identity owner schema and codec versions payload digest immutable creation time and canonical bytes exactly match the confirmed commit; the signal owner atomically admits or returns prior truth for that unchanged envelope and confirms settlement; mutable delivery metadata is excluded; and no sovereign action transition commit rollback replacement operation or new signal identity occurs",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:4b4db14c116bcee6b40c98528e8f204be820da3f2d14ff1307bd1224f8800509",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 19usize,
                                state: Self::SignalReadmissionConfirmed,
                                signal: PantheonSovereignEffectSettlementSignal::SignalReadmitted,
                            });
                    }
                }
                *eligible_transitions = eligible.len();
                *candidate_capacity = eligible.capacity();
                if eligible.is_empty() {
                    return Err(
                        first_refusal
                            .unwrap_or(
                                PantheonSovereignEffectSettlementRefusal::NoEligibleTransition,
                            ),
                    );
                }
                let selected = if eligible.len() == 1 {
                    0
                } else {
                    match rung {
                        PantheonSovereignEffectSettlementRung::Compelled => {
                            return Err(PantheonSovereignEffectSettlementRefusal::CompelledCardinality {
                                eligible: eligible.len(),
                            });
                        }
                        PantheonSovereignEffectSettlementRung::Choose => {
                            match chooser.choose(self, &eligible) {
                                Some(index) if index < eligible.len() => index,
                                Some(index) => {
                                    return Err(PantheonSovereignEffectSettlementRefusal::ChoiceOutOfRange {
                                        selected: index,
                                        eligible: eligible.len(),
                                    });
                                }
                                None => {
                                    return Err(
                                        PantheonSovereignEffectSettlementRefusal::ChoiceDeclined,
                                    );
                                }
                            }
                        }
                    }
                };
                match eligible[selected].edge {
                    18usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(SignalRecoveryOutstanding),
                                to: stringify!(SignalPresenceConfirmed),
                                signal: stringify!(SignalReconciled),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:b0fae89f1858a73be1b5b43fad5314dcc3da3d4f09bbdf7173cefb58c388297b",
                                expression: "the exact original signal identity and canonical bytes are confirmed present without mutation",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:b0fae89f1858a73be1b5b43fad5314dcc3da3d4f09bbdf7173cefb58c388297b",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::SignalPresenceConfirmed,
                            signal: PantheonSovereignEffectSettlementSignal::SignalReconciled,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    19usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(SignalRecoveryOutstanding),
                                to: stringify!(SignalReadmissionConfirmed),
                                signal: stringify!(SignalReadmitted),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:ab263a3b6735df8a645de9b86092e1d839c965c70f84235fae332b150198bc7f",
                                expression: "the exact original signal identity and canonical bytes are confirmed admitted once after proven absence",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:ab263a3b6735df8a645de9b86092e1d839c965c70f84235fae332b150198bc7f",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::SignalReadmissionConfirmed,
                            signal: PantheonSovereignEffectSettlementSignal::SignalReadmitted,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    _ => {
                        Err(
                            PantheonSovereignEffectSettlementRefusal::InvalidGeneratedEdge,
                        )
                    }
                }
            }
            Self::SignalPresenceConfirmed => {
                let rung = PantheonSovereignEffectSettlementRung::Compelled;
                let mut eligible: Vec<PantheonSovereignEffectSettlementCandidate> = Vec::new();
                let mut first_refusal: Option<
                    PantheonSovereignEffectSettlementRefusal,
                > = None;
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(SignalPresenceConfirmed),
                            to: stringify!(EffectSettled),
                            signal: stringify!(EffectSettled),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:616aeec58b923e958de2b96f67450947593adbd55cc5eaf6075533c8e5b7e9d2",
                            expression: "signal-presence-confirmed's outcomes hold; the retained exact signal identity canonical bytes and prior-equivalent owner proof remain unchanged; no signal admission owner action transition commit rollback or authority occurs; and the common effect-settled projection preserves the original commit and obligation identity",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:616aeec58b923e958de2b96f67450947593adbd55cc5eaf6075533c8e5b7e9d2",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 20usize,
                                state: Self::EffectSettled,
                                signal: PantheonSovereignEffectSettlementSignal::EffectSettled,
                            });
                    }
                }
                *eligible_transitions = eligible.len();
                *candidate_capacity = eligible.capacity();
                if eligible.is_empty() {
                    return Err(
                        first_refusal
                            .unwrap_or(
                                PantheonSovereignEffectSettlementRefusal::NoEligibleTransition,
                            ),
                    );
                }
                let selected = if eligible.len() == 1 {
                    0
                } else {
                    match rung {
                        PantheonSovereignEffectSettlementRung::Compelled => {
                            return Err(PantheonSovereignEffectSettlementRefusal::CompelledCardinality {
                                eligible: eligible.len(),
                            });
                        }
                        PantheonSovereignEffectSettlementRung::Choose => {
                            match chooser.choose(self, &eligible) {
                                Some(index) if index < eligible.len() => index,
                                Some(index) => {
                                    return Err(PantheonSovereignEffectSettlementRefusal::ChoiceOutOfRange {
                                        selected: index,
                                        eligible: eligible.len(),
                                    });
                                }
                                None => {
                                    return Err(
                                        PantheonSovereignEffectSettlementRefusal::ChoiceDeclined,
                                    );
                                }
                            }
                        }
                    }
                };
                match eligible[selected].edge {
                    20usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(SignalPresenceConfirmed),
                                to: stringify!(EffectSettled),
                                signal: stringify!(EffectSettled),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:f5e1f4f0004d0618b092f159cac1f23da51274fb13a04834980260f13273d7d0",
                                expression: "one recognizable signal identity derives only from the exact confirmed commit and replay cannot create another transition or effect",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:f5e1f4f0004d0618b092f159cac1f23da51274fb13a04834980260f13273d7d0",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::EffectSettled,
                            signal: PantheonSovereignEffectSettlementSignal::EffectSettled,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    _ => {
                        Err(
                            PantheonSovereignEffectSettlementRefusal::InvalidGeneratedEdge,
                        )
                    }
                }
            }
            Self::SignalReadmissionConfirmed => {
                let rung = PantheonSovereignEffectSettlementRung::Compelled;
                let mut eligible: Vec<PantheonSovereignEffectSettlementCandidate> = Vec::new();
                let mut first_refusal: Option<
                    PantheonSovereignEffectSettlementRefusal,
                > = None;
                {
                    let mut eligible_transition = true;
                    {
                        let obligation = PantheonSovereignEffectSettlementObligation {
                            machine: "pantheon-sovereign-effect-settlement",
                            from: stringify!(SignalReadmissionConfirmed),
                            to: stringify!(EffectSettled),
                            signal: stringify!(EffectSettled),
                            kind: PantheonSovereignEffectSettlementObligationKind::Precondition,
                            digest: "sha256:1ede3e0712e03d635fe3b0873300f5f7f8f8c1aecc0f5c2ef3ead4049e234c84",
                            expression: "signal-readmission-confirmed's outcomes hold; the retained exact signal identity canonical bytes and owner admission proof remain unchanged; no second signal admission owner action transition commit rollback or authority occurs; and the common effect-settled projection preserves the original commit and obligation identity",
                        };
                        *evaluated_obligations = evaluated_obligations.saturating_add(1);
                        if !evaluator.evaluate(&obligation) {
                            eligible_transition = false;
                            if first_refusal.is_none() {
                                first_refusal = Some(PantheonSovereignEffectSettlementRefusal::PreconditionDenied {
                                    obligation_digest: "sha256:1ede3e0712e03d635fe3b0873300f5f7f8f8c1aecc0f5c2ef3ead4049e234c84",
                                });
                            }
                        }
                    }
                    if eligible_transition {
                        eligible
                            .push(PantheonSovereignEffectSettlementCandidate {
                                edge: 21usize,
                                state: Self::EffectSettled,
                                signal: PantheonSovereignEffectSettlementSignal::EffectSettled,
                            });
                    }
                }
                *eligible_transitions = eligible.len();
                *candidate_capacity = eligible.capacity();
                if eligible.is_empty() {
                    return Err(
                        first_refusal
                            .unwrap_or(
                                PantheonSovereignEffectSettlementRefusal::NoEligibleTransition,
                            ),
                    );
                }
                let selected = if eligible.len() == 1 {
                    0
                } else {
                    match rung {
                        PantheonSovereignEffectSettlementRung::Compelled => {
                            return Err(PantheonSovereignEffectSettlementRefusal::CompelledCardinality {
                                eligible: eligible.len(),
                            });
                        }
                        PantheonSovereignEffectSettlementRung::Choose => {
                            match chooser.choose(self, &eligible) {
                                Some(index) if index < eligible.len() => index,
                                Some(index) => {
                                    return Err(PantheonSovereignEffectSettlementRefusal::ChoiceOutOfRange {
                                        selected: index,
                                        eligible: eligible.len(),
                                    });
                                }
                                None => {
                                    return Err(
                                        PantheonSovereignEffectSettlementRefusal::ChoiceDeclined,
                                    );
                                }
                            }
                        }
                    }
                };
                match eligible[selected].edge {
                    21usize => {
                        {
                            let obligation = PantheonSovereignEffectSettlementObligation {
                                machine: "pantheon-sovereign-effect-settlement",
                                from: stringify!(SignalReadmissionConfirmed),
                                to: stringify!(EffectSettled),
                                signal: stringify!(EffectSettled),
                                kind: PantheonSovereignEffectSettlementObligationKind::Postcondition,
                                digest: "sha256:348c78e1b017c98c7c8e866bf2a744d248a635a9ae6ddaf4311ba54eab81c87a",
                                expression: "one recognizable signal identity derives only from the exact confirmed commit and replay cannot create another transition or effect",
                            };
                            *evaluated_obligations = evaluated_obligations
                                .saturating_add(1);
                            if !evaluator.evaluate(&obligation) {
                                return Err(PantheonSovereignEffectSettlementRefusal::PostconditionDenied {
                                    obligation_digest: "sha256:348c78e1b017c98c7c8e866bf2a744d248a635a9ae6ddaf4311ba54eab81c87a",
                                });
                            }
                        }
                        Ok(PantheonSovereignEffectSettlementAdvanced {
                            state: Self::EffectSettled,
                            signal: PantheonSovereignEffectSettlementSignal::EffectSettled,
                            lineage: &PANTHEONSOVEREIGNEFFECTSETTLEMENT_LINEAGE,
                        })
                    }
                    _ => {
                        Err(
                            PantheonSovereignEffectSettlementRefusal::InvalidGeneratedEdge,
                        )
                    }
                }
            }
            _ => Err(PantheonSovereignEffectSettlementRefusal::NoEligibleTransition),
        }
    }
}
