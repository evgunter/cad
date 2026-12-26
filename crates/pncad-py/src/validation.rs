//! **What one validator finding says**, projected into the words a
//! Python caller branches on.
//!
//! The validator doors are the one place in this binding where a
//! single raise reports MANY refusals: `Body::validate*` answers
//! `Result<(), Vec<ValidationError>>`, and the exception carries the
//! whole vector. So the discriminant every other refusal projects as a
//! scalar attribute is a SEQUENCE here — one [`Finding`] per element,
//! in the kernel's own deterministic report order — and
//! `failure_count` is that sequence's length.
//!
//! Python-independent on purpose, like the rest of this crate's
//! payload projection: the words are minted by `crate::tags`, whose
//! matches are exhaustive and whose drift alarm therefore fires on the
//! default no-interpreter build, and this module is the shape they are
//! assembled into.
//!
//! **Every field is present on every finding**, `None` where the arm
//! carries nothing to fill it — the "no `getattr` trap" rule the
//! projected doors already keep.

use pncad::topo::{CensusContact, CensusSubject, EntityId, StaleDeclaration, ValidationError};

use crate::tags::{
    census_contact_tag, census_subject_tag, crossing_side_tag, entity_id_tag, ring_contact_tag,
    ring_pair_contact_tag, stale_declaration_tag, validation_error_tag,
};

/// One validator finding, as words.
///
/// The arena KEYS are not here and cannot be: Python holds an opaque
/// `Body` handle and no key crosses it. What crosses is the
/// discriminant a caller acts on — which arm refused, what it was
/// about, which coincidence it found, which declaration went
/// unwitnessed, how a ring meets its outer loop or another ring — and
/// the kernel's own `Display` prose on the joined message carries the
/// rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Finding {
    /// Which `ValidationError` arm refused.
    pub variant: &'static str,
    /// What a census refusal was ABOUT: `"entity"`, `"cell_of_pair"` or
    /// `"face_pair"`. `None` on every arm that carries no census subject.
    pub subject_kind: Option<&'static str>,
    /// The entity kind of what did not read, for an `"entity"` or a
    /// `"cell_of_pair"` subject. `None` for a `"face_pair"` subject, which
    /// is no one entity, and for every arm with no subject.
    pub entity_kind: Option<&'static str>,
    /// The kinds of the two cells of the pair the census was deciding, on
    /// each arm that names one it could not decide. `None` on every other.
    pub pair_kinds: Option<(&'static str, &'static str)>,
    /// Which coincidence the tier-3′ census found. `None` on every arm
    /// that reports no census contact.
    pub contact_kind: Option<&'static str>,
    /// An in-plane crossing's side verdict. `None` on every arm that
    /// reports no crossing, and on a crossing the rung did not reach.
    pub crossing_side: Option<&'static str>,
    /// Which declared record lost its witness. `None` on every arm
    /// that reports no unconfirmed declaration.
    pub stale_kind: Option<&'static str>,
    /// How a ring meets its face's own outer loop, or another ring of
    /// that face. `None` on every arm that reports no ring contact.
    pub ring_contact_kind: Option<&'static str>,
    /// An unresolved sign's volume bracket, `(lo, hi)` read outward
    /// (`ValidationError::VolumeSignUnresolved`'s `volume`), held as the
    /// two ends' bit patterns so a finding stays a value that compares
    /// and hashes. `None` on every other arm, and where the gate read no
    /// bracket end.
    pub volume: Option<[u64; 2]>,
}

/// Read one kernel finding into the words Python receives.
pub fn project(err: &ValidationError) -> Finding {
    let subject = census_subject(err);
    Finding {
        variant: validation_error_tag(err),
        subject_kind: subject.map(census_subject_tag),
        entity_kind: subject.and_then(subject_entity).map(entity_id_tag),
        pair_kinds: undecided_pair(err).map(|(a, b)| (entity_id_tag(&a), entity_id_tag(&b))),
        contact_kind: census_contact(err).map(census_contact_tag),
        crossing_side: census_contact(err).and_then(|contact| match contact {
            CensusContact::EdgeEdgeCross { side, .. } => side.as_ref().map(crossing_side_tag),
            _ => None,
        }),
        stale_kind: stale_declaration(err).map(stale_declaration_tag),
        ring_contact_kind: ring_contact_word(err),
        volume: match err {
            ValidationError::VolumeSignUnresolved {
                volume: Some((lo, hi)),
                ..
            } => Some([lo.to_bits(), hi.to_bits()]),
            _ => None,
        },
    }
}

/// The census subject an arm carries, if it carries one.
///
/// The wildcard is the kernel enum's own EXTRACT licence: a site that
/// picks one variant out and answers `None` to the rest is asking a
/// question, not mapping the enum onto a smaller vocabulary, and the
/// `_` arm IS the question. The site that classifies is
/// [`validation_error_tag`], which is exhaustive — so a kernel arm
/// added with a subject to carry stops this crate compiling there, in
/// front of the person who then decides what it projects here.
fn census_subject(err: &ValidationError) -> Option<&CensusSubject> {
    match err {
        ValidationError::CensusUnsupported { subject, .. }
        | ValidationError::CensusLaneUnsupported { subject } => Some(subject),
        _ => None,
    }
}

/// The entity a subject names, when what did not read is one entity: the
/// cell alone, or the cell of a pair it was read for.
fn subject_entity(subject: &CensusSubject) -> Option<&EntityId> {
    match subject {
        CensusSubject::Entity(entity) | CensusSubject::CellOfPair { cell: entity, .. } => {
            Some(entity)
        }
        CensusSubject::FacePair(_, _) => None,
    }
}

/// The two cells of the pair an arm says the census could not decide, if
/// it says so of a pair.
fn undecided_pair(err: &ValidationError) -> Option<(EntityId, EntityId)> {
    if let ValidationError::CensusEscalated { a, b, .. }
    | ValidationError::CensusUndecidable { a, b, .. } = err
    {
        return Some((*a, *b));
    }
    match *census_subject(err)? {
        CensusSubject::CellOfPair { a, b, .. } => Some((a, b)),
        CensusSubject::FacePair(a, b) => Some((EntityId::Face(a), EntityId::Face(b))),
        CensusSubject::Entity(_) => None,
    }
}

/// The coincidence an arm reports, if it reports one.
///
/// [`census_subject`]'s reading, at the other payload.
fn census_contact(err: &ValidationError) -> Option<&CensusContact> {
    match err {
        ValidationError::UnrecordedContact { contact, .. } => Some(contact),
        _ => None,
    }
}

/// The unconfirmed declaration an arm carries, if it carries one.
///
/// [`census_subject`]'s reading, at a third payload.
fn stale_declaration(err: &ValidationError) -> Option<&StaleDeclaration> {
    match err {
        ValidationError::StaleContactDeclaration { declaration } => Some(declaration),
        _ => None,
    }
}

/// The word for the contact a ring arm carries, if it carries one:
/// against the outer loop, or against another ring.
///
/// The undecided siblings (`RingContactEscalated`, `RingContactUnread`,
/// `RingPairContactEscalated`, `RingPairContactUnread`) carry no contact
/// to name: a separation not decided is no shape, so this answers
/// `None` there and the finding's word is the arm's.
fn ring_contact_word(err: &ValidationError) -> Option<&'static str> {
    match err {
        ValidationError::RingMeetsOuter { contact, .. } => Some(ring_contact_tag(contact)),
        ValidationError::RingMeetsRing { contact, .. } => Some(ring_pair_contact_tag(contact)),
        _ => None,
    }
}
