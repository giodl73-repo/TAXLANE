//! Deterministic, non-mutating review-control records for ANCHOR.
//!
//! This crate carries caller-supplied content digests. It neither hashes nor
//! authenticates external records and it grants no fixed-point or policy
//! authority.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

const MAX_IDENTIFIER_BYTES: usize = 128;
const MAX_EVIDENCE: usize = 1_024;
const MAX_FINDINGS: usize = 1_024;
const MAX_DISSENTS: usize = 1_024;
const MAX_ROLES: usize = 128;
const MAX_ASSURANCE: usize = 32;
const MAX_REFERENCES: usize = 128;

/// A bounded, opaque controlled identifier.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Identifier(String);

impl Identifier {
    /// Validates an identifier without assigning meaning to it.
    ///
    /// # Errors
    ///
    /// Returns [`InputError::InvalidIdentifier`] when the value is empty,
    /// oversized, non-ASCII, or outside the exact identifier alphabet.
    pub fn new(value: impl Into<String>) -> Result<Self, InputError> {
        let value = value.into();
        if value.is_empty() || value.len() > MAX_IDENTIFIER_BYTES {
            return Err(InputError::InvalidIdentifier);
        }
        if !value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-' | b':' | b'/')
        }) {
            return Err(InputError::InvalidIdentifier);
        }
        Ok(Self(value))
    }

    /// Returns the opaque identifier bytes as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A syntactically validated, caller-supplied SHA-256 identity.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Digest256(String);

impl Digest256 {
    /// Accepts exactly 64 lower-case hexadecimal ASCII characters.
    ///
    /// # Errors
    ///
    /// Returns [`InputError::InvalidDigest`] for every other representation.
    pub fn new(value: impl Into<String>) -> Result<Self, InputError> {
        let value = value.into();
        if value.len() != 64
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(InputError::InvalidDigest);
        }
        Ok(Self(value))
    }

    /// Returns the caller-supplied digest text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The exact predecessor half of an immutable record chain.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Predecessor {
    /// Prior stable record identity.
    pub id: Identifier,
    /// Prior externally computed content digest.
    pub digest: Digest256,
    /// Prior record version.
    pub version: u64,
}

/// Stable identity, digest, version, and optional predecessor for one record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecordBinding {
    /// Stable record identity.
    pub id: Identifier,
    /// Digest of the externally canonical payload excluding this binding.
    pub digest: Digest256,
    /// Positive record version.
    pub version: u64,
    /// Exact prior record, when this is a successor.
    pub predecessor: Option<Predecessor>,
}

impl RecordBinding {
    fn validate(&self) -> Result<(), InputError> {
        if self.version == 0 {
            return Err(InputError::InvalidVersion);
        }
        if let Some(prior) = &self.predecessor
            && (prior.version == 0 || self.id == prior.id || self.version <= prior.version)
        {
            return Err(InputError::InvalidPredecessor);
        }
        Ok(())
    }
}

/// Independently frozen applicability for a review generation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReviewPolicy {
    /// Policy record custody.
    pub binding: RecordBinding,
    /// Exact required role identifiers.
    pub required_roles: Vec<Identifier>,
    /// Exact required assurance gate identifiers.
    pub required_assurance: Vec<Identifier>,
    /// Exact expected evidence-method identifiers.
    pub expected_evidence_methods: Vec<Identifier>,
    /// Frozen role-corpus version.
    pub role_corpus_version: u64,
}

/// Frozen subject and the policy against which it must be reviewed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FrozenSubject {
    /// Subject identity.
    pub id: Identifier,
    /// Accountable producer identity.
    pub producer_id: Identifier,
    /// Frozen subject digest.
    pub digest: Digest256,
    /// Frozen context digest.
    pub context_digest: Digest256,
    /// Monotone review generation.
    pub generation: u64,
    /// Exact policy record identity.
    pub policy_id: Identifier,
    /// Exact policy digest.
    pub policy_digest: Digest256,
    /// Exact policy version.
    pub policy_version: u64,
}

/// Truthful evidence lifecycle states.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EvidenceState {
    /// Method planned but not executed.
    Planned,
    /// Required evidence absent.
    Absent,
    /// Executed without an accepted result.
    Executed,
    /// Current accepted pass result.
    Passed,
    /// Executed failure.
    Failed,
    /// Invalidated by changed input or context.
    Stale,
    /// Conflicting evidence remains open.
    Conflicted,
    /// Explicitly held.
    Held,
    /// Explicitly rejected.
    Rejected,
    /// Retained non-current predecessor.
    Superseded,
}

/// One digest-bound evidence record without product payload.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EvidenceRecord {
    /// Record custody.
    pub binding: RecordBinding,
    /// Frozen subject identity.
    pub subject_id: Identifier,
    /// Frozen subject digest.
    pub subject_digest: Digest256,
    /// Frozen context digest.
    pub context_digest: Digest256,
    /// Evidence method identity.
    pub method_id: Identifier,
    /// Truthful evidence state.
    pub state: EvidenceState,
}

/// Finding severity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Severity {
    /// Non-waivable protected-boundary failure.
    Critical,
    /// Convergence-blocking defect.
    Major,
    /// Bounded defect requiring explicit disposition.
    Minor,
    /// Presentation-only defect.
    Editorial,
}

/// Finding lifecycle disposition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FindingDisposition {
    /// Not yet dispositioned.
    Open,
    /// Corrected with retained evidence.
    Remediated,
    /// Deferred under complete controlled closure.
    Deferred,
    /// Explicit bounded risk; never valid for critical or major severity.
    AcceptedRisk,
    /// Rejected branch.
    Rejected,
}

/// A complete, context-bound review finding.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Finding {
    /// Record custody.
    pub binding: RecordBinding,
    /// Frozen subject identity.
    pub subject_id: Identifier,
    /// Frozen subject digest.
    pub subject_digest: Digest256,
    /// Frozen context digest.
    pub context_digest: Digest256,
    /// Frozen subject generation.
    pub generation: u64,
    /// Review-policy digest.
    pub policy_digest: Digest256,
    /// Responsible review role.
    pub role_id: Identifier,
    /// Severity.
    pub severity: Severity,
    /// Affected controlled claim.
    pub claim_id: Identifier,
    /// Exact evidence references.
    pub evidence_ids: Vec<Identifier>,
    /// Current disposition.
    pub disposition: FindingDisposition,
    /// Accountable owner, when required.
    pub owner: Option<Identifier>,
    /// Controlled remediation destination, when required.
    pub destination: Option<Identifier>,
    /// External closure-condition reference, when required.
    pub closure_control_id: Option<Identifier>,
    /// Whether the finding author is independent of the producer.
    pub independent: bool,
    /// Retained dissent references.
    pub dissent_ids: Vec<Identifier>,
}

/// A role or assurance vote.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Vote {
    /// The lane passes within its authority.
    Pass,
    /// The lane holds convergence.
    Hold,
    /// The lane rejects the reviewed branch.
    Reject,
}

/// One independently identified role decision.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoleDecision {
    /// Decision custody.
    pub binding: RecordBinding,
    /// Required role identity.
    pub role_id: Identifier,
    /// Independent reviewer identity.
    pub reviewer_id: Identifier,
    /// Policy digest.
    pub policy_digest: Digest256,
    /// Frozen subject identity.
    pub subject_id: Identifier,
    /// Frozen subject digest.
    pub subject_digest: Digest256,
    /// Frozen context digest.
    pub context_digest: Digest256,
    /// Frozen generation.
    pub generation: u64,
    /// Lane vote.
    pub vote: Vote,
}

/// One independently identified assurance decision.
pub type AssuranceDecision = RoleDecision;

/// Non-authoritative result returned by the evaluator.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReviewDisposition {
    /// All review controls pass; external acceptance is still required.
    PassRecommended,
    /// The review remains held.
    Hold,
    /// The reviewed branch is rejected.
    Reject,
}

/// Input-only proof that external stage governance accepted an earlier review.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AcceptanceReceipt {
    /// Receipt custody.
    pub binding: RecordBinding,
    /// Exact accepted decision binding.
    pub accepted_decision: RecordBinding,
    /// External stage-controller role.
    pub stage_controller_id: Identifier,
}

/// Complete bounded prior-state view used for append-preserving successors.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PriorReviewSnapshot {
    /// Prior review-decision custody.
    pub decision_binding: RecordBinding,
    /// Prior non-authoritative review result.
    pub disposition: ReviewDisposition,
    /// Prior subject identity.
    pub subject_id: Identifier,
    /// Prior subject digest.
    pub subject_digest: Digest256,
    /// Prior context digest.
    pub context_digest: Digest256,
    /// Prior policy digest.
    pub policy_digest: Digest256,
    /// External acceptance, only when it exists.
    pub acceptance: Option<AcceptanceReceipt>,
    /// Exact prior finding bindings.
    pub findings: Vec<RecordBinding>,
    /// Exact prior deferred-finding bindings.
    pub defers: Vec<RecordBinding>,
    /// Exact prior dissent bindings.
    pub dissents: Vec<RecordBinding>,
}

/// Complete current review input.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReviewPacket {
    /// Packet custody.
    pub binding: RecordBinding,
    /// Frozen subject.
    pub subject: FrozenSubject,
    /// Independently frozen applicability.
    pub policy: ReviewPolicy,
    /// Current evidence records.
    pub evidence: Vec<EvidenceRecord>,
    /// Current findings.
    pub findings: Vec<Finding>,
    /// Current role decisions.
    pub role_decisions: Vec<RoleDecision>,
    /// Current assurance decisions.
    pub assurance_decisions: Vec<AssuranceDecision>,
    /// Current dissent bindings.
    pub dissents: Vec<RecordBinding>,
    /// Optional complete prior snapshot.
    pub prior: Option<PriorReviewSnapshot>,
}

/// Stable, deterministic convergence blockers.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum BlockerCode {
    /// A configured cardinality bound was exceeded.
    BoundExceeded,
    /// A record binding or predecessor chain is invalid.
    InvalidBinding,
    /// Policy and frozen subject do not match.
    PolicyMismatch,
    /// A subject, context, policy, or generation bond is stale.
    StaleBond,
    /// Duplicate controlled identity.
    DuplicateIdentity,
    /// Required or supplied role sets differ.
    RoleSetMismatch,
    /// Required or supplied assurance sets differ.
    AssuranceSetMismatch,
    /// Expected and supplied evidence methods differ.
    EvidenceSetMismatch,
    /// Reviewer and producer identities conflict.
    SelfApproval,
    /// Evidence is not current and passing.
    EvidenceHeld,
    /// Evidence explicitly failed or was rejected.
    EvidenceRejected,
    /// A required vote holds.
    VoteHeld,
    /// A required vote rejects.
    VoteRejected,
    /// Finding custody or defer closure is incomplete.
    IncompleteFinding,
    /// A critical or major finding remains unresolved.
    OpenSevereFinding,
    /// A finding explicitly rejects the reviewed branch.
    FindingRejected,
    /// Prior accepted history is missing, mismatched, or not append-preserved.
    HistoryMismatch,
}

/// A non-authoritative, digest-bound review recommendation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReviewDecision {
    /// Prospective decision custody supplied by the caller.
    pub binding: RecordBinding,
    /// Review result; never stage acceptance.
    pub disposition: ReviewDisposition,
    /// Frozen subject digest.
    pub subject_digest: Digest256,
    /// Frozen context digest.
    pub context_digest: Digest256,
    /// Frozen policy digest.
    pub policy_digest: Digest256,
    /// Exact prior external acceptance when this is a successor recommendation.
    pub predecessor_acceptance: Option<RecordBinding>,
    /// Sorted, de-duplicated blockers.
    pub blockers: Vec<BlockerCode>,
    /// Sorted finding bindings.
    pub findings: Vec<RecordBinding>,
    /// Sorted dissent bindings.
    pub dissents: Vec<RecordBinding>,
}

/// Input validation failures that occur before convergence evaluation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InputError {
    /// Identifier shape is outside the exact grammar or bound.
    InvalidIdentifier,
    /// Digest shape is not exactly lower-case SHA-256 text.
    InvalidDigest,
    /// A record version is zero.
    InvalidVersion,
    /// A predecessor relation is non-monotone or reuses identity.
    InvalidPredecessor,
}

impl fmt::Display for InputError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidIdentifier => "invalid identifier",
            Self::InvalidDigest => "invalid digest",
            Self::InvalidVersion => "invalid version",
            Self::InvalidPredecessor => "invalid predecessor",
        })
    }
}

impl std::error::Error for InputError {}

/// Evaluates a packet without mutating it or creating stage authority.
#[must_use]
pub fn evaluate(packet: &ReviewPacket, decision_binding: RecordBinding) -> ReviewDecision {
    let mut blockers = Vec::new();
    validate_bounds(packet, &mut blockers);
    if !blockers.is_empty() {
        return ReviewDecision {
            binding: decision_binding,
            disposition: ReviewDisposition::Hold,
            subject_digest: packet.subject.digest.clone(),
            context_digest: packet.subject.context_digest.clone(),
            policy_digest: packet.policy.binding.digest.clone(),
            predecessor_acceptance: None,
            blockers,
            findings: Vec::new(),
            dissents: Vec::new(),
        };
    }
    validate_bindings(packet, &decision_binding, &mut blockers);
    validate_policy(packet, &mut blockers);
    validate_evidence(packet, &mut blockers);
    validate_votes(packet, &mut blockers);
    validate_findings(packet, &mut blockers);
    validate_history(packet, &decision_binding, &mut blockers);
    blockers.sort_unstable();
    blockers.dedup();

    let disposition = if blockers.iter().any(|blocker| {
        matches!(
            blocker,
            BlockerCode::EvidenceRejected
                | BlockerCode::VoteRejected
                | BlockerCode::FindingRejected
                | BlockerCode::SelfApproval
        )
    }) {
        ReviewDisposition::Reject
    } else if blockers.is_empty() {
        ReviewDisposition::PassRecommended
    } else {
        ReviewDisposition::Hold
    };

    let mut findings: Vec<_> = packet
        .findings
        .iter()
        .map(|finding| finding.binding.clone())
        .collect();
    findings.sort_by(|left, right| left.id.cmp(&right.id));
    let mut dissents = packet.dissents.clone();
    dissents.sort_by(|left, right| left.id.cmp(&right.id));
    let history_valid = !blockers.contains(&BlockerCode::HistoryMismatch);

    ReviewDecision {
        binding: decision_binding,
        disposition,
        subject_digest: packet.subject.digest.clone(),
        context_digest: packet.subject.context_digest.clone(),
        policy_digest: packet.policy.binding.digest.clone(),
        predecessor_acceptance: packet
            .prior
            .as_ref()
            .filter(|prior| {
                prior.disposition == ReviewDisposition::PassRecommended && history_valid
            })
            .and_then(|prior| prior.acceptance.as_ref())
            .map(|receipt| receipt.binding.clone()),
        blockers,
        findings,
        dissents,
    }
}

fn validate_bounds(packet: &ReviewPacket, blockers: &mut Vec<BlockerCode>) {
    if packet.evidence.len() > MAX_EVIDENCE
        || packet.findings.len() > MAX_FINDINGS
        || packet.dissents.len() > MAX_DISSENTS
        || packet.role_decisions.len() > MAX_ROLES
        || packet.assurance_decisions.len() > MAX_ASSURANCE
        || packet.policy.required_roles.len() > MAX_ROLES
        || packet.policy.required_assurance.len() > MAX_ASSURANCE
        || packet.policy.expected_evidence_methods.len() > MAX_EVIDENCE
        || packet.findings.iter().any(|finding| {
            finding.evidence_ids.len() > MAX_REFERENCES
                || finding.dissent_ids.len() > MAX_REFERENCES
        })
    {
        blockers.push(BlockerCode::BoundExceeded);
    }
    if let Some(prior) = &packet.prior
        && (prior.findings.len() > MAX_FINDINGS
            || prior.defers.len() > MAX_FINDINGS
            || prior.dissents.len() > MAX_DISSENTS)
    {
        blockers.push(BlockerCode::BoundExceeded);
    }
}

fn validate_bindings(
    packet: &ReviewPacket,
    decision_binding: &RecordBinding,
    blockers: &mut Vec<BlockerCode>,
) {
    let current_bindings = packet
        .evidence
        .iter()
        .map(|row| &row.binding)
        .chain(packet.findings.iter().map(|row| &row.binding))
        .chain(packet.role_decisions.iter().map(|row| &row.binding))
        .chain(packet.assurance_decisions.iter().map(|row| &row.binding))
        .chain(packet.dissents.iter())
        .collect::<Vec<_>>();
    let mut invalid = packet.binding.validate().is_err()
        || packet.policy.binding.validate().is_err()
        || decision_binding.validate().is_err();
    invalid |= current_bindings.iter().any(|row| row.validate().is_err());
    if invalid {
        blockers.push(BlockerCode::InvalidBinding);
    }
    let mut ids = BTreeSet::new();
    for binding in [&packet.binding, &packet.policy.binding, decision_binding]
        .into_iter()
        .chain(current_bindings)
    {
        if !ids.insert(&binding.id) {
            blockers.push(BlockerCode::DuplicateIdentity);
        }
    }
}

fn validate_policy(packet: &ReviewPacket, blockers: &mut Vec<BlockerCode>) {
    if packet.subject.policy_id != packet.policy.binding.id
        || packet.subject.policy_digest != packet.policy.binding.digest
        || packet.subject.policy_version != packet.policy.binding.version
        || packet.subject.generation == 0
        || packet.policy.role_corpus_version == 0
    {
        blockers.push(BlockerCode::PolicyMismatch);
    }

    let required_roles = exact_policy_set(&packet.policy.required_roles);
    let supplied_role_ids: Vec<_> = packet
        .role_decisions
        .iter()
        .map(|decision| decision.role_id.clone())
        .collect();
    let supplied_roles = unique_map(&supplied_role_ids);
    if required_roles.is_none() || required_roles != supplied_roles {
        blockers.push(BlockerCode::RoleSetMismatch);
    }

    let required_assurance = exact_policy_set(&packet.policy.required_assurance);
    let supplied_assurance_ids: Vec<_> = packet
        .assurance_decisions
        .iter()
        .map(|decision| decision.role_id.clone())
        .collect();
    let supplied_assurance = unique_map(&supplied_assurance_ids);
    if required_assurance.is_none() || required_assurance != supplied_assurance {
        blockers.push(BlockerCode::AssuranceSetMismatch);
    }
}

fn validate_evidence(packet: &ReviewPacket, blockers: &mut Vec<BlockerCode>) {
    let mut by_method = BTreeMap::<&Identifier, Vec<&EvidenceRecord>>::new();
    for evidence in &packet.evidence {
        by_method
            .entry(&evidence.method_id)
            .or_default()
            .push(evidence);
        if evidence.subject_id != packet.subject.id
            || evidence.subject_digest != packet.subject.digest
            || evidence.context_digest != packet.subject.context_digest
        {
            blockers.push(BlockerCode::StaleBond);
        }
    }
    let expected = exact_policy_set(&packet.policy.expected_evidence_methods);
    let supplied: Vec<_> = by_method.keys().map(|id| (*id).clone()).collect();
    if expected.is_none() || expected != unique_map(&supplied) {
        blockers.push(BlockerCode::EvidenceSetMismatch);
    }
    for rows in by_method.values() {
        if rows.len() != 1 {
            blockers.push(BlockerCode::DuplicateIdentity);
        }
        for row in rows {
            match row.state {
                EvidenceState::Passed => {}
                EvidenceState::Failed | EvidenceState::Rejected => {
                    blockers.push(BlockerCode::EvidenceRejected);
                }
                EvidenceState::Planned
                | EvidenceState::Absent
                | EvidenceState::Executed
                | EvidenceState::Stale
                | EvidenceState::Conflicted
                | EvidenceState::Held
                | EvidenceState::Superseded => blockers.push(BlockerCode::EvidenceHeld),
            }
        }
    }
}

fn validate_votes(packet: &ReviewPacket, blockers: &mut Vec<BlockerCode>) {
    for decision in packet
        .role_decisions
        .iter()
        .chain(packet.assurance_decisions.iter())
    {
        if decision.reviewer_id == packet.subject.producer_id {
            blockers.push(BlockerCode::SelfApproval);
        }
        if decision.policy_digest != packet.policy.binding.digest
            || decision.subject_id != packet.subject.id
            || decision.subject_digest != packet.subject.digest
            || decision.context_digest != packet.subject.context_digest
            || decision.generation != packet.subject.generation
        {
            blockers.push(BlockerCode::StaleBond);
        }
        match decision.vote {
            Vote::Pass => {}
            Vote::Hold => blockers.push(BlockerCode::VoteHeld),
            Vote::Reject => blockers.push(BlockerCode::VoteRejected),
        }
    }
}

fn validate_findings(packet: &ReviewPacket, blockers: &mut Vec<BlockerCode>) {
    let evidence_ids = packet
        .evidence
        .iter()
        .map(|item| &item.binding.id)
        .collect::<BTreeSet<_>>();
    let dissent_ids = packet
        .dissents
        .iter()
        .map(|item| &item.id)
        .collect::<BTreeSet<_>>();
    let required_roles = packet.policy.required_roles.iter().collect::<BTreeSet<_>>();
    for finding in &packet.findings {
        let historical = is_historical_finding(packet, finding);
        if finding.subject_id != packet.subject.id
            || finding.subject_digest != packet.subject.digest
            || finding.context_digest != packet.subject.context_digest
            || finding.generation != packet.subject.generation
            || finding.policy_digest != packet.policy.binding.digest
        {
            blockers.push(BlockerCode::StaleBond);
        }
        if !finding.independent
            || finding.evidence_ids.is_empty()
            || !finding
                .evidence_ids
                .iter()
                .all(|id| evidence_ids.contains(id))
            || !finding
                .dissent_ids
                .iter()
                .all(|id| dissent_ids.contains(id))
            || !required_roles.contains(&finding.role_id)
            || (!historical && finding.disposition == FindingDisposition::Open)
        {
            blockers.push(BlockerCode::IncompleteFinding);
        }
        let needs_closure = matches!(
            finding.disposition,
            FindingDisposition::Deferred | FindingDisposition::AcceptedRisk
        );
        if !historical
            && needs_closure
            && (finding.owner.is_none()
                || finding.destination.is_none()
                || finding.closure_control_id.is_none())
        {
            blockers.push(BlockerCode::IncompleteFinding);
        }
        if !historical
            && matches!(finding.severity, Severity::Critical | Severity::Major)
            && !matches!(finding.disposition, FindingDisposition::Remediated)
        {
            blockers.push(BlockerCode::OpenSevereFinding);
        }
        if !historical && finding.disposition == FindingDisposition::Rejected {
            blockers.push(BlockerCode::FindingRejected);
        }
    }
}

fn is_historical_finding(packet: &ReviewPacket, finding: &Finding) -> bool {
    let Some(prior) = &packet.prior else {
        return false;
    };
    if !prior
        .findings
        .iter()
        .chain(&prior.defers)
        .any(|binding| binding == &finding.binding)
    {
        return false;
    }
    packet.findings.iter().any(|successor| {
        successor.binding.predecessor.as_ref().is_some_and(|link| {
            link.id == finding.binding.id
                && link.digest == finding.binding.digest
                && link.version == finding.binding.version
        }) && successor.subject_id == finding.subject_id
            && successor.subject_digest == finding.subject_digest
            && successor.context_digest == finding.context_digest
            && successor.generation == finding.generation
            && successor.policy_digest == finding.policy_digest
            && successor.role_id == finding.role_id
            && successor.severity == finding.severity
            && successor.claim_id == finding.claim_id
    })
}

fn validate_history(
    packet: &ReviewPacket,
    decision_binding: &RecordBinding,
    blockers: &mut Vec<BlockerCode>,
) {
    let Some(prior) = &packet.prior else {
        if decision_binding.predecessor.is_some() {
            blockers.push(BlockerCode::HistoryMismatch);
        }
        return;
    };
    let Some(predecessor) = &decision_binding.predecessor else {
        blockers.push(BlockerCode::HistoryMismatch);
        return;
    };
    let prior_bindings = prior
        .findings
        .iter()
        .chain(&prior.defers)
        .chain(&prior.dissents);
    let mut prior_ids = BTreeSet::new();
    if prior.decision_binding.validate().is_err()
        || prior_bindings
            .into_iter()
            .any(|item| item.validate().is_err() || !prior_ids.insert(&item.id))
        || prior.acceptance.as_ref().is_some_and(|receipt| {
            receipt.binding.validate().is_err()
                || receipt.accepted_decision.validate().is_err()
                || receipt.stage_controller_id == packet.subject.producer_id
                || packet
                    .role_decisions
                    .iter()
                    .chain(&packet.assurance_decisions)
                    .any(|decision| decision.reviewer_id == receipt.stage_controller_id)
        })
        || predecessor.id != prior.decision_binding.id
        || predecessor.digest != prior.decision_binding.digest
        || predecessor.version != prior.decision_binding.version
        || prior.subject_id != packet.subject.id
        || prior.subject_digest != packet.subject.digest
        || prior.context_digest != packet.subject.context_digest
        || prior.policy_digest != packet.policy.binding.digest
    {
        blockers.push(BlockerCode::HistoryMismatch);
    }
    if prior.disposition == ReviewDisposition::PassRecommended {
        let Some(receipt) = &prior.acceptance else {
            blockers.push(BlockerCode::HistoryMismatch);
            return;
        };
        if receipt.accepted_decision != prior.decision_binding {
            blockers.push(BlockerCode::HistoryMismatch);
        }
    } else if prior.acceptance.is_some() {
        blockers.push(BlockerCode::HistoryMismatch);
    }
    let current_findings: Vec<_> = packet
        .findings
        .iter()
        .map(|finding| &finding.binding)
        .collect();
    let current_dissents: Vec<_> = packet.dissents.iter().collect();
    if prior
        .findings
        .iter()
        .chain(prior.defers.iter())
        .any(|binding| !current_findings.contains(&binding))
        || prior
            .dissents
            .iter()
            .any(|binding| !current_dissents.contains(&binding))
    {
        blockers.push(BlockerCode::HistoryMismatch);
    }
}

fn unique_map(values: &[Identifier]) -> Option<BTreeSet<&Identifier>> {
    let mut map = BTreeSet::new();
    for value in values {
        if !map.insert(value) {
            return None;
        }
    }
    Some(map)
}

fn exact_policy_set(values: &[Identifier]) -> Option<BTreeSet<&Identifier>> {
    if values.is_empty() || !values.windows(2).all(|pair| pair[0] < pair[1]) {
        return None;
    }
    unique_map(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(value: &str) -> Identifier {
        match Identifier::new(value) {
            Ok(identifier) => identifier,
            Err(error) => panic!("fixture identifier must be valid: {error}"),
        }
    }

    fn digest(character: char) -> Digest256 {
        match Digest256::new(character.to_string().repeat(64)) {
            Ok(value) => value,
            Err(error) => panic!("fixture digest must be valid: {error}"),
        }
    }

    fn binding(name: &str) -> RecordBinding {
        RecordBinding {
            id: id(name),
            digest: digest('a'),
            version: 1,
            predecessor: None,
        }
    }

    fn packet(state: EvidenceState) -> ReviewPacket {
        let policy = ReviewPolicy {
            binding: binding("policy:1"),
            required_roles: vec![id("role:review")],
            required_assurance: vec![id("gate:privacy")],
            expected_evidence_methods: vec![id("method:test")],
            role_corpus_version: 1,
        };
        let subject = FrozenSubject {
            id: id("subject:1"),
            producer_id: id("producer:1"),
            digest: digest('b'),
            context_digest: digest('c'),
            generation: 1,
            policy_id: policy.binding.id.clone(),
            policy_digest: policy.binding.digest.clone(),
            policy_version: policy.binding.version,
        };
        let decision = RoleDecision {
            binding: binding("decision:role:1"),
            role_id: id("role:review"),
            reviewer_id: id("reviewer:1"),
            policy_digest: policy.binding.digest.clone(),
            subject_id: subject.id.clone(),
            subject_digest: subject.digest.clone(),
            context_digest: subject.context_digest.clone(),
            generation: subject.generation,
            vote: Vote::Pass,
        };
        let assurance = RoleDecision {
            binding: binding("decision:gate:1"),
            role_id: id("gate:privacy"),
            reviewer_id: id("reviewer:2"),
            policy_digest: policy.binding.digest.clone(),
            subject_id: subject.id.clone(),
            subject_digest: subject.digest.clone(),
            context_digest: subject.context_digest.clone(),
            generation: subject.generation,
            vote: Vote::Pass,
        };
        ReviewPacket {
            binding: binding("packet:1"),
            subject: subject.clone(),
            policy,
            evidence: vec![EvidenceRecord {
                binding: binding("evidence:1"),
                subject_id: subject.id,
                subject_digest: subject.digest,
                context_digest: subject.context_digest,
                method_id: id("method:test"),
                state,
            }],
            findings: Vec::new(),
            role_decisions: vec![decision],
            assurance_decisions: vec![assurance],
            dissents: Vec::new(),
            prior: None,
        }
    }

    fn minor_finding(name: &str) -> Finding {
        Finding {
            binding: binding(name),
            subject_id: id("subject:1"),
            subject_digest: digest('b'),
            context_digest: digest('c'),
            generation: 1,
            policy_digest: digest('a'),
            role_id: id("role:review"),
            severity: Severity::Minor,
            claim_id: id("claim:1"),
            evidence_ids: vec![id("evidence:1")],
            disposition: FindingDisposition::Remediated,
            owner: Some(id("owner:1")),
            destination: Some(id("destination:1")),
            closure_control_id: Some(id("closure:1")),
            independent: true,
            dissent_ids: Vec::new(),
        }
    }

    #[test]
    fn complete_packet_recommends_pass_without_accepting() {
        let decision = evaluate(&packet(EvidenceState::Passed), binding("review:1"));
        assert_eq!(decision.disposition, ReviewDisposition::PassRecommended);
        assert!(decision.blockers.is_empty());
        assert!(decision.predecessor_acceptance.is_none());
    }

    #[test]
    fn every_non_pass_state_blocks() {
        let cases = [
            (EvidenceState::Planned, ReviewDisposition::Hold),
            (EvidenceState::Absent, ReviewDisposition::Hold),
            (EvidenceState::Executed, ReviewDisposition::Hold),
            (EvidenceState::Failed, ReviewDisposition::Reject),
            (EvidenceState::Stale, ReviewDisposition::Hold),
            (EvidenceState::Conflicted, ReviewDisposition::Hold),
            (EvidenceState::Held, ReviewDisposition::Hold),
            (EvidenceState::Rejected, ReviewDisposition::Reject),
            (EvidenceState::Superseded, ReviewDisposition::Hold),
        ];
        for (state, expected) in cases {
            assert_eq!(
                evaluate(&packet(state), binding("review:1")).disposition,
                expected
            );
        }
    }

    #[test]
    fn context_only_replay_holds() {
        let mut candidate = packet(EvidenceState::Passed);
        candidate.role_decisions[0].context_digest = digest('d');
        let decision = evaluate(&candidate, binding("review:1"));
        assert_eq!(decision.disposition, ReviewDisposition::Hold);
        assert!(decision.blockers.contains(&BlockerCode::StaleBond));
    }

    #[test]
    fn self_approval_rejects() {
        let mut candidate = packet(EvidenceState::Passed);
        candidate.role_decisions[0].reviewer_id = candidate.subject.producer_id.clone();
        assert_eq!(
            evaluate(&candidate, binding("review:1")).disposition,
            ReviewDisposition::Reject
        );
    }

    #[test]
    fn identifier_and_digest_boundaries_fail_closed() {
        assert!(Identifier::new("").is_err());
        assert!(Identifier::new("contains space").is_err());
        assert!(Identifier::new("x".repeat(129)).is_err());
        assert!(Digest256::new("a".repeat(63)).is_err());
        assert!(Digest256::new("A".repeat(64)).is_err());
        assert!(Digest256::new("g".repeat(64)).is_err());
    }

    #[test]
    fn contract_matrix_blocks_empty_and_mixed_evidence() {
        let mut empty = packet(EvidenceState::Passed);
        empty.policy.required_roles.clear();
        empty.policy.required_assurance.clear();
        empty.policy.expected_evidence_methods.clear();
        empty.role_decisions.clear();
        empty.assurance_decisions.clear();
        empty.evidence.clear();
        assert_eq!(
            evaluate(&empty, binding("review:empty")).disposition,
            ReviewDisposition::Hold
        );

        let mut mixed = packet(EvidenceState::Passed);
        let mut failed = mixed.evidence[0].clone();
        failed.binding = binding("evidence:failed");
        failed.state = EvidenceState::Failed;
        mixed.evidence.push(failed);
        assert_eq!(
            evaluate(&mixed, binding("review:mixed")).disposition,
            ReviewDisposition::Reject
        );

        let mut oversized = packet(EvidenceState::Passed);
        oversized.evidence = vec![oversized.evidence[0].clone(); MAX_EVIDENCE + 1];
        let decision = evaluate(&oversized, binding("review:oversized"));
        assert_eq!(decision.disposition, ReviewDisposition::Hold);
        assert_eq!(decision.blockers, vec![BlockerCode::BoundExceeded]);
        assert!(decision.findings.is_empty());
    }

    #[test]
    fn property_cases_are_permutation_deterministic() {
        let mut left = packet(EvidenceState::Passed);
        left.findings = vec![minor_finding("finding:b"), minor_finding("finding:a")];
        let mut right = left.clone();
        right.findings.reverse();
        assert_eq!(
            evaluate(&left, binding("review:property")),
            evaluate(&right, binding("review:property"))
        );
    }

    #[test]
    fn model_cases_require_exact_accepted_history() {
        let prior_decision = binding("review:prior");
        let mut candidate = packet(EvidenceState::Passed);
        candidate.prior = Some(PriorReviewSnapshot {
            decision_binding: prior_decision.clone(),
            disposition: ReviewDisposition::PassRecommended,
            subject_id: id("subject:1"),
            subject_digest: digest('b'),
            context_digest: digest('c'),
            policy_digest: digest('a'),
            acceptance: Some(AcceptanceReceipt {
                binding: binding("acceptance:prior"),
                accepted_decision: prior_decision.clone(),
                stage_controller_id: id("controller:stage"),
            }),
            findings: Vec::new(),
            defers: Vec::new(),
            dissents: Vec::new(),
        });
        let successor = RecordBinding {
            id: id("review:successor"),
            digest: digest('f'),
            version: 2,
            predecessor: Some(Predecessor {
                id: prior_decision.id,
                digest: prior_decision.digest,
                version: prior_decision.version,
            }),
        };
        assert_eq!(
            evaluate(&candidate, successor.clone()).disposition,
            ReviewDisposition::PassRecommended
        );
        candidate.prior.as_mut().unwrap().context_digest = digest('d');
        assert!(
            evaluate(&candidate, successor)
                .blockers
                .contains(&BlockerCode::HistoryMismatch)
        );
    }

    #[test]
    fn model_cases_retain_and_remediate_historical_finding() {
        let prior_decision = binding("review:prior-finding");
        let mut old = minor_finding("finding:old");
        old.severity = Severity::Major;
        old.disposition = FindingDisposition::Open;
        let mut remediated = old.clone();
        remediated.binding = RecordBinding {
            id: id("finding:remediated"),
            digest: digest('f'),
            version: 2,
            predecessor: Some(Predecessor {
                id: old.binding.id.clone(),
                digest: old.binding.digest.clone(),
                version: old.binding.version,
            }),
        };
        remediated.disposition = FindingDisposition::Remediated;
        let mut candidate = packet(EvidenceState::Passed);
        candidate.findings = vec![old.clone(), remediated];
        candidate.prior = Some(PriorReviewSnapshot {
            decision_binding: prior_decision.clone(),
            disposition: ReviewDisposition::Hold,
            subject_id: id("subject:1"),
            subject_digest: digest('b'),
            context_digest: digest('c'),
            policy_digest: digest('a'),
            acceptance: None,
            findings: vec![old.binding],
            defers: Vec::new(),
            dissents: Vec::new(),
        });
        let successor = RecordBinding {
            id: id("review:successor-finding"),
            digest: digest('e'),
            version: 2,
            predecessor: Some(Predecessor {
                id: prior_decision.id,
                digest: prior_decision.digest,
                version: prior_decision.version,
            }),
        };
        assert_eq!(
            evaluate(&candidate, successor).disposition,
            ReviewDisposition::PassRecommended
        );
    }

    #[test]
    fn adversarial_cases_block_open_or_orphan_findings() {
        let mut candidate = packet(EvidenceState::Passed);
        let mut finding = minor_finding("finding:attack");
        finding.disposition = FindingDisposition::Open;
        finding.evidence_ids = vec![id("evidence:missing")];
        candidate.findings.push(finding);
        let decision = evaluate(&candidate, binding("review:attack"));
        assert_eq!(decision.disposition, ReviewDisposition::Hold);
        assert!(decision.blockers.contains(&BlockerCode::IncompleteFinding));

        let mut fake_history = packet(EvidenceState::Passed);
        let mut open = minor_finding("finding:open-critical");
        open.severity = Severity::Critical;
        open.disposition = FindingDisposition::Open;
        let mut fake_successor = minor_finding("finding:fake-successor");
        fake_successor.binding = RecordBinding {
            id: id("finding:fake-successor"),
            digest: digest('f'),
            version: 2,
            predecessor: Some(Predecessor {
                id: open.binding.id.clone(),
                digest: open.binding.digest.clone(),
                version: open.binding.version,
            }),
        };
        fake_successor.severity = Severity::Critical;
        fake_history.findings = vec![open, fake_successor];
        assert!(
            evaluate(&fake_history, binding("review:fake-history"))
                .blockers
                .contains(&BlockerCode::OpenSevereFinding)
        );
    }

    #[test]
    fn static_surface_has_no_io_or_unsafe_escape() {
        let production = include_str!("lib.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap_or("");
        for prohibited in [
            "unsafe {",
            "std::fs",
            "std::net",
            "std::env",
            "std::process",
            "std::thread",
            "unwrap(",
            "expect(",
            "todo!",
            "unimplemented!",
        ] {
            assert!(!production.contains(prohibited), "found {prohibited}");
        }
    }

    #[test]
    fn no_authority_surface_returns_review_only() {
        let decision = evaluate(&packet(EvidenceState::Passed), binding("review:surface"));
        assert_eq!(decision.disposition, ReviewDisposition::PassRecommended);
        assert!(decision.predecessor_acceptance.is_none());
        let production = include_str!("lib.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap_or("");
        for prohibited in [
            "pub fn release",
            "pub fn accept",
            "pub fn mutate",
            "pub fn emit",
        ] {
            assert!(!production.contains(prohibited), "found {prohibited}");
        }
    }
}
