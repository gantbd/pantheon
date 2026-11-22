use pantheon::deterministic::{
    MAX_STAGE_ZERO_EVIDENCE, RecursiveFrameSignal, RecursiveFrameState, SovereignEffectSignal,
    SovereignEffectState, StageZeroCandidateAuthority, StageZeroControllerRefusalKind,
    StageZeroEvidence, StageZeroEvidenceSetStatus, StageZeroEvidenceVerdict, StageZeroLineage,
    StageZeroMachine, StageZeroObligationKey, StageZeroObligationKind, StageZeroObserver,
    StageZeroRefusal, StageZeroSelection, StageZeroSignal, StageZeroState, StageZeroTurn,
    StageZeroTurnOutcome, canonical_lineage, describe_stage_zero_turn, evaluate_stage_zero_turn,
};

fn satisfied(keys: &[StageZeroObligationKey]) -> Vec<StageZeroEvidence> {
    keys.iter()
        .copied()
        .map(|obligation| StageZeroEvidence {
            obligation,
            verdict: StageZeroEvidenceVerdict::Satisfied,
        })
        .collect()
}

fn recursive_leaf_selection() -> StageZeroSelection {
    StageZeroSelection {
        state: StageZeroState::RecursiveFrame(RecursiveFrameState::LeafQualified),
    }
}

fn effect_pure_selection() -> StageZeroSelection {
    StageZeroSelection {
        state: StageZeroState::SovereignEffect(SovereignEffectState::TransitionCommitted),
    }
}

fn recursive_leaf_turn(evidence: &[StageZeroEvidence]) -> StageZeroTurn<'_> {
    StageZeroTurn {
        machine: StageZeroMachine::RecursiveFrame,
        lineage: canonical_lineage(StageZeroMachine::RecursiveFrame),
        state: StageZeroState::RecursiveFrame(RecursiveFrameState::INITIAL),
        selection: Some(recursive_leaf_selection()),
        evidence,
    }
}

#[test]
fn every_admitted_controller_edge_returns_its_non_authoritative_candidate() {
    let recursive = [
        (
            RecursiveFrameState::FrameAdmitted,
            RecursiveFrameState::LeafQualified,
            RecursiveFrameSignal::LeafQualified,
            true,
        ),
        (
            RecursiveFrameState::FrameAdmitted,
            RecursiveFrameState::ChildrenBound,
            RecursiveFrameSignal::RefinementBound,
            true,
        ),
        (
            RecursiveFrameState::LeafQualified,
            RecursiveFrameState::ReturnPrepared,
            RecursiveFrameSignal::ReturnPrepared,
            false,
        ),
        (
            RecursiveFrameState::ChildrenBound,
            RecursiveFrameState::ChildResultsCollected,
            RecursiveFrameSignal::ChildrenCollected,
            true,
        ),
        (
            RecursiveFrameState::ChildrenBound,
            RecursiveFrameState::FramePending,
            RecursiveFrameSignal::FrameHeld,
            true,
        ),
        (
            RecursiveFrameState::ChildResultsCollected,
            RecursiveFrameState::ReturnPrepared,
            RecursiveFrameSignal::ReturnPrepared,
            true,
        ),
        (
            RecursiveFrameState::ChildResultsCollected,
            RecursiveFrameState::FramePending,
            RecursiveFrameSignal::FrameHeld,
            true,
        ),
        (
            RecursiveFrameState::ReturnPrepared,
            RecursiveFrameState::ParentCommitObserved,
            RecursiveFrameSignal::ParentCommitObserved,
            true,
        ),
        (
            RecursiveFrameState::ReturnPrepared,
            RecursiveFrameState::FramePending,
            RecursiveFrameSignal::FrameHeld,
            true,
        ),
        (
            RecursiveFrameState::ParentCommitObserved,
            RecursiveFrameState::FrameReturned,
            RecursiveFrameSignal::FrameReturned,
            false,
        ),
        (
            RecursiveFrameState::FramePending,
            RecursiveFrameState::FrameAdmitted,
            RecursiveFrameSignal::FrameRebound,
            false,
        ),
    ];
    for (source, destination, signal, choose) in recursive {
        let source = StageZeroState::RecursiveFrame(source);
        let destination = StageZeroState::RecursiveFrame(destination);
        let generated_signal = StageZeroSignal::RecursiveFrame(signal);
        let expected = StageZeroSelection { state: destination };
        let selection = choose.then_some(expected);
        let keys = describe_stage_zero_turn(StageZeroMachine::RecursiveFrame, source, selection)
            .expect("recursive edge obligations");
        let evidence = satisfied(&keys);
        let receipt = evaluate_stage_zero_turn(
            StageZeroTurn {
                machine: StageZeroMachine::RecursiveFrame,
                lineage: canonical_lineage(StageZeroMachine::RecursiveFrame),
                state: source,
                selection,
                evidence: &evidence,
            },
            &mut (),
        );
        assert_eq!(
            receipt.outcome,
            StageZeroTurnOutcome::EvaluatedCandidate {
                destination,
                generated_signal,
                authority: StageZeroCandidateAuthority::NonAuthoritative,
            },
            "recursive edge {source:?}"
        );
    }

    let effect = [
        (
            SovereignEffectState::EffectClassified,
            SovereignEffectState::TransitionCommitted,
            SovereignEffectSignal::PureTransitionCommitted,
            true,
        ),
        (
            SovereignEffectState::EffectClassified,
            SovereignEffectState::OperationPrepared,
            SovereignEffectSignal::OperationPrepared,
            true,
        ),
        (
            SovereignEffectState::OperationPrepared,
            SovereignEffectState::EffectAuthorized,
            SovereignEffectSignal::EffectAuthorized,
            true,
        ),
        (
            SovereignEffectState::OperationPrepared,
            SovereignEffectState::AuthorityPending,
            SovereignEffectSignal::AuthorityHeld,
            true,
        ),
        (
            SovereignEffectState::OperationPrepared,
            SovereignEffectState::EffectRefused,
            SovereignEffectSignal::EffectRefused,
            true,
        ),
        (
            SovereignEffectState::AuthorityPending,
            SovereignEffectState::EffectAuthorized,
            SovereignEffectSignal::EffectAuthorized,
            true,
        ),
        (
            SovereignEffectState::AuthorityPending,
            SovereignEffectState::EffectRefused,
            SovereignEffectSignal::EffectRefused,
            true,
        ),
        (
            SovereignEffectState::EffectAuthorized,
            SovereignEffectState::AuthorityPending,
            SovereignEffectSignal::AuthorityHeld,
            true,
        ),
        (
            SovereignEffectState::EffectAuthorized,
            SovereignEffectState::EffectRefused,
            SovereignEffectSignal::EffectRefused,
            true,
        ),
        (
            SovereignEffectState::EffectAuthorized,
            SovereignEffectState::EffectPending,
            SovereignEffectSignal::EffectHeld,
            true,
        ),
        (
            SovereignEffectState::EffectAuthorized,
            SovereignEffectState::ActionAdmitted,
            SovereignEffectSignal::ActionAdmitted,
            true,
        ),
        (
            SovereignEffectState::ActionAdmitted,
            SovereignEffectState::OwnerResultObserved,
            SovereignEffectSignal::OwnerResultObserved,
            true,
        ),
        (
            SovereignEffectState::ActionAdmitted,
            SovereignEffectState::EffectPending,
            SovereignEffectSignal::EffectHeld,
            true,
        ),
        (
            SovereignEffectState::OwnerResultObserved,
            SovereignEffectState::TransitionCommitted,
            SovereignEffectSignal::TransitionCommitObserved,
            true,
        ),
        (
            SovereignEffectState::OwnerResultObserved,
            SovereignEffectState::EffectRefused,
            SovereignEffectSignal::EffectRefused,
            true,
        ),
        (
            SovereignEffectState::OwnerResultObserved,
            SovereignEffectState::EffectPending,
            SovereignEffectSignal::EffectHeld,
            true,
        ),
        (
            SovereignEffectState::TransitionCommitted,
            SovereignEffectState::EffectSettled,
            SovereignEffectSignal::EffectSettled,
            true,
        ),
        (
            SovereignEffectState::TransitionCommitted,
            SovereignEffectState::SignalRecoveryOutstanding,
            SovereignEffectSignal::SignalRecoveryHeld,
            true,
        ),
        (
            SovereignEffectState::SignalRecoveryOutstanding,
            SovereignEffectState::SignalPresenceConfirmed,
            SovereignEffectSignal::SignalReconciled,
            true,
        ),
        (
            SovereignEffectState::SignalRecoveryOutstanding,
            SovereignEffectState::SignalReadmissionConfirmed,
            SovereignEffectSignal::SignalReadmitted,
            true,
        ),
        (
            SovereignEffectState::SignalPresenceConfirmed,
            SovereignEffectState::EffectSettled,
            SovereignEffectSignal::EffectSettled,
            false,
        ),
        (
            SovereignEffectState::SignalReadmissionConfirmed,
            SovereignEffectState::EffectSettled,
            SovereignEffectSignal::EffectSettled,
            false,
        ),
        (
            SovereignEffectState::EffectPending,
            SovereignEffectState::AuthorityPending,
            SovereignEffectSignal::AuthorityHeld,
            true,
        ),
        (
            SovereignEffectState::EffectPending,
            SovereignEffectState::ActionAdmitted,
            SovereignEffectSignal::ActionAdmitted,
            true,
        ),
        (
            SovereignEffectState::EffectPending,
            SovereignEffectState::EffectRefused,
            SovereignEffectSignal::EffectRefused,
            true,
        ),
        (
            SovereignEffectState::EffectPending,
            SovereignEffectState::OwnerResultObserved,
            SovereignEffectSignal::OwnerResultReconciled,
            true,
        ),
        (
            SovereignEffectState::EffectPending,
            SovereignEffectState::TransitionCommitted,
            SovereignEffectSignal::TransitionCommitObserved,
            true,
        ),
    ];
    for (source, destination, signal, choose) in effect {
        let source = StageZeroState::SovereignEffect(source);
        let destination = StageZeroState::SovereignEffect(destination);
        let generated_signal = StageZeroSignal::SovereignEffect(signal);
        let expected = StageZeroSelection { state: destination };
        let selection = choose.then_some(expected);
        let keys = describe_stage_zero_turn(StageZeroMachine::SovereignEffect, source, selection)
            .expect("effect edge obligations");
        let evidence = satisfied(&keys);
        let receipt = evaluate_stage_zero_turn(
            StageZeroTurn {
                machine: StageZeroMachine::SovereignEffect,
                lineage: canonical_lineage(StageZeroMachine::SovereignEffect),
                state: source,
                selection,
                evidence: &evidence,
            },
            &mut (),
        );
        assert_eq!(
            receipt.outcome,
            StageZeroTurnOutcome::EvaluatedCandidate {
                destination,
                generated_signal,
                authority: StageZeroCandidateAuthority::NonAuthoritative,
            },
            "effect edge {source:?}"
        );
    }
}

#[test]
fn exact_recursive_turn_returns_only_a_non_authoritative_candidate() {
    let keys = describe_stage_zero_turn(
        StageZeroMachine::RecursiveFrame,
        StageZeroState::RecursiveFrame(RecursiveFrameState::INITIAL),
        Some(recursive_leaf_selection()),
    )
    .expect("canonical recursive leaf obligations");
    let evidence = satisfied(&keys);
    let first = evaluate_stage_zero_turn(recursive_leaf_turn(&evidence), &mut ());
    assert_eq!(
        first.outcome,
        StageZeroTurnOutcome::EvaluatedCandidate {
            destination: StageZeroState::RecursiveFrame(RecursiveFrameState::LeafQualified),
            generated_signal: StageZeroSignal::RecursiveFrame(RecursiveFrameSignal::LeafQualified),
            authority: StageZeroCandidateAuthority::NonAuthoritative,
        }
    );
    assert_eq!(first.observation.evaluated_obligations, keys.len());

    let next_state = StageZeroState::RecursiveFrame(RecursiveFrameState::LeafQualified);
    let next_keys = describe_stage_zero_turn(StageZeroMachine::RecursiveFrame, next_state, None)
        .expect("canonical recursive successor obligations");
    let next_evidence = satisfied(&next_keys);
    let independently_evaluated = evaluate_stage_zero_turn(
        StageZeroTurn {
            machine: StageZeroMachine::RecursiveFrame,
            lineage: canonical_lineage(StageZeroMachine::RecursiveFrame),
            state: next_state,
            selection: None,
            evidence: &next_evidence,
        },
        &mut (),
    );
    assert_eq!(
        independently_evaluated.outcome,
        StageZeroTurnOutcome::EvaluatedCandidate {
            destination: StageZeroState::RecursiveFrame(RecursiveFrameState::ReturnPrepared),
            generated_signal: StageZeroSignal::RecursiveFrame(RecursiveFrameSignal::ReturnPrepared),
            authority: StageZeroCandidateAuthority::NonAuthoritative,
        }
    );
}

#[test]
fn sovereign_effect_evaluation_does_not_claim_owner_commit() {
    let keys = describe_stage_zero_turn(
        StageZeroMachine::SovereignEffect,
        StageZeroState::SovereignEffect(SovereignEffectState::INITIAL),
        Some(effect_pure_selection()),
    )
    .expect("canonical pure-effect obligations");
    let evidence = satisfied(&keys);
    let receipt = evaluate_stage_zero_turn(
        StageZeroTurn {
            machine: StageZeroMachine::SovereignEffect,
            lineage: canonical_lineage(StageZeroMachine::SovereignEffect),
            state: StageZeroState::SovereignEffect(SovereignEffectState::INITIAL),
            selection: Some(effect_pure_selection()),
            evidence: &evidence,
        },
        &mut (),
    );
    assert_eq!(
        receipt.outcome,
        StageZeroTurnOutcome::EvaluatedCandidate {
            destination: StageZeroState::SovereignEffect(SovereignEffectState::TransitionCommitted),
            generated_signal: StageZeroSignal::SovereignEffect(
                SovereignEffectSignal::PureTransitionCommitted
            ),
            authority: StageZeroCandidateAuthority::NonAuthoritative,
        }
    );
}

#[test]
fn evidence_boundary_refuses_unknown_duplicate_missing_misbound_and_extra() {
    let keys = describe_stage_zero_turn(
        StageZeroMachine::RecursiveFrame,
        StageZeroState::RecursiveFrame(RecursiveFrameState::INITIAL),
        Some(recursive_leaf_selection()),
    )
    .expect("canonical obligations");

    let mut unknown = satisfied(&keys);
    unknown[0].verdict = StageZeroEvidenceVerdict::Unknown;
    let receipt = evaluate_stage_zero_turn(recursive_leaf_turn(&unknown), &mut ());
    assert_eq!(
        receipt.outcome,
        StageZeroTurnOutcome::Refused(StageZeroRefusal::UnknownEvidence {
            digest: keys[0].digest
        })
    );

    let duplicate = [
        StageZeroEvidence {
            obligation: keys[0],
            verdict: StageZeroEvidenceVerdict::Satisfied,
        },
        StageZeroEvidence {
            obligation: keys[0],
            verdict: StageZeroEvidenceVerdict::Denied,
        },
    ];
    let receipt = evaluate_stage_zero_turn(recursive_leaf_turn(&duplicate), &mut ());
    assert_eq!(
        receipt.outcome,
        StageZeroTurnOutcome::Refused(StageZeroRefusal::DuplicateEvidence {
            digest: keys[0].digest
        })
    );

    let mut missing = satisfied(&keys);
    let removed = missing.remove(0);
    let receipt = evaluate_stage_zero_turn(recursive_leaf_turn(&missing), &mut ());
    assert_eq!(
        receipt.outcome,
        StageZeroTurnOutcome::Refused(StageZeroRefusal::MissingEvidence {
            digest: removed.obligation.digest
        })
    );

    let mut misbound = satisfied(&keys);
    misbound[0].obligation.to = "NotTheCanonicalDestination";
    let receipt = evaluate_stage_zero_turn(recursive_leaf_turn(&misbound), &mut ());
    assert_eq!(
        receipt.outcome,
        StageZeroTurnOutcome::Refused(StageZeroRefusal::MisboundEvidence {
            digest: keys[0].digest
        })
    );

    let mut extra = satisfied(&keys);
    extra.push(StageZeroEvidence {
        obligation: StageZeroObligationKey {
            machine: "pantheon-recursive-frame-settlement",
            from: "FrameAdmitted",
            to: "Invented",
            signal: "Invented",
            kind: StageZeroObligationKind::Precondition,
            digest: "sha256:extra-evidence-is-not-canonical",
        },
        verdict: StageZeroEvidenceVerdict::Satisfied,
    });
    let receipt = evaluate_stage_zero_turn(recursive_leaf_turn(&extra), &mut ());
    assert_eq!(
        receipt.outcome,
        StageZeroTurnOutcome::Refused(StageZeroRefusal::UnexpectedEvidence {
            digest: "sha256:extra-evidence-is-not-canonical"
        })
    );
}

#[test]
fn lineage_selection_and_capacity_are_fail_closed() {
    let keys = describe_stage_zero_turn(
        StageZeroMachine::RecursiveFrame,
        StageZeroState::RecursiveFrame(RecursiveFrameState::INITIAL),
        Some(recursive_leaf_selection()),
    )
    .expect("canonical obligations");
    let evidence = satisfied(&keys);

    let mut stale_lineage = canonical_lineage(StageZeroMachine::RecursiveFrame);
    stale_lineage.source_sha256 = "sha256:stale";
    let receipt = evaluate_stage_zero_turn(
        StageZeroTurn {
            lineage: stale_lineage,
            ..recursive_leaf_turn(&evidence)
        },
        &mut (),
    );
    assert_eq!(
        receipt.outcome,
        StageZeroTurnOutcome::Refused(StageZeroRefusal::LineageMismatch)
    );

    let receipt = evaluate_stage_zero_turn(
        StageZeroTurn {
            selection: Some(effect_pure_selection()),
            ..recursive_leaf_turn(&evidence)
        },
        &mut (),
    );
    assert_eq!(
        receipt.outcome,
        StageZeroTurnOutcome::Refused(StageZeroRefusal::MachineSelectionMismatch)
    );

    let repeated = [StageZeroEvidence {
        obligation: keys[0],
        verdict: StageZeroEvidenceVerdict::Satisfied,
    }; MAX_STAGE_ZERO_EVIDENCE + 1];
    let receipt = evaluate_stage_zero_turn(recursive_leaf_turn(&repeated), &mut ());
    assert_eq!(
        receipt.outcome,
        StageZeroTurnOutcome::Refused(StageZeroRefusal::EvidenceLimitExceeded {
            supplied: MAX_STAGE_ZERO_EVIDENCE + 1,
            maximum: MAX_STAGE_ZERO_EVIDENCE,
        })
    );
    assert_eq!(
        receipt.evidence_set.status,
        StageZeroEvidenceSetStatus::OverBound {
            supplied: MAX_STAGE_ZERO_EVIDENCE + 1,
            maximum: MAX_STAGE_ZERO_EVIDENCE,
        }
    );
    assert!(receipt.evidence_set.entries.iter().all(Option::is_none));
}

#[test]
fn denied_predicates_and_unnecessary_selection_remain_typed_refusals() {
    let keys = describe_stage_zero_turn(
        StageZeroMachine::RecursiveFrame,
        StageZeroState::RecursiveFrame(RecursiveFrameState::INITIAL),
        Some(recursive_leaf_selection()),
    )
    .expect("canonical obligations");
    let denied: Vec<_> = keys
        .iter()
        .filter(|key| key.kind == StageZeroObligationKind::Precondition)
        .copied()
        .map(|obligation| StageZeroEvidence {
            obligation,
            verdict: StageZeroEvidenceVerdict::Denied,
        })
        .collect();
    let receipt = evaluate_stage_zero_turn(
        StageZeroTurn {
            selection: None,
            ..recursive_leaf_turn(&denied)
        },
        &mut (),
    );
    assert!(matches!(
        receipt.outcome,
        StageZeroTurnOutcome::Refused(StageZeroRefusal::Controller {
            kind: StageZeroControllerRefusalKind::PreconditionDenied,
            ..
        })
    ));

    let state = StageZeroState::RecursiveFrame(RecursiveFrameState::LeafQualified);
    let single_keys = describe_stage_zero_turn(StageZeroMachine::RecursiveFrame, state, None)
        .expect("single compelled successor obligations");
    let single_evidence = satisfied(&single_keys);
    let receipt = evaluate_stage_zero_turn(
        StageZeroTurn {
            machine: StageZeroMachine::RecursiveFrame,
            lineage: canonical_lineage(StageZeroMachine::RecursiveFrame),
            state,
            selection: Some(StageZeroSelection {
                state: StageZeroState::RecursiveFrame(RecursiveFrameState::ReturnPrepared),
            }),
            evidence: &single_evidence,
        },
        &mut (),
    );
    assert_eq!(
        receipt.outcome,
        StageZeroTurnOutcome::Refused(StageZeroRefusal::UnexpectedSelection)
    );
}

struct PanickingObserver;

impl StageZeroObserver for PanickingObserver {
    fn observe(&mut self, _observation: &pantheon::deterministic::StageZeroObservation) {
        panic!("diagnostic observer failure");
    }
}

#[test]
fn observer_failure_cannot_change_the_semantic_candidate_result() {
    let keys = describe_stage_zero_turn(
        StageZeroMachine::SovereignEffect,
        StageZeroState::SovereignEffect(SovereignEffectState::INITIAL),
        Some(effect_pure_selection()),
    )
    .expect("canonical obligations");
    let evidence = satisfied(&keys);
    let turn = StageZeroTurn {
        machine: StageZeroMachine::SovereignEffect,
        lineage: canonical_lineage(StageZeroMachine::SovereignEffect),
        state: StageZeroState::SovereignEffect(SovereignEffectState::INITIAL),
        selection: Some(effect_pure_selection()),
        evidence: &evidence,
    };
    let silent = evaluate_stage_zero_turn(turn, &mut ());
    let panicking = evaluate_stage_zero_turn(turn, &mut PanickingObserver);
    assert_eq!(silent.machine, panicking.machine);
    assert_eq!(silent.lineage, panicking.lineage);
    assert_eq!(silent.source_state, panicking.source_state);
    assert_eq!(silent.outcome, panicking.outcome);
}

#[test]
fn canonical_lineages_are_distinct_and_versioned() {
    let recursive = canonical_lineage(StageZeroMachine::RecursiveFrame);
    let effect = canonical_lineage(StageZeroMachine::SovereignEffect);
    assert_ne!(recursive.source_sha256, effect.source_sha256);
    assert_ne!(recursive.typed_ir_sha256, effect.typed_ir_sha256);
    assert_eq!(recursive.target, "rust");
    assert_eq!(effect.target, "rust");
    assert_eq!(recursive.format_version, 1);
    assert_eq!(effect.format_version, 1);
    let _: StageZeroLineage = recursive;
}
