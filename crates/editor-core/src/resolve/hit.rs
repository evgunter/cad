//! Hit-testing inversion (M4 PR 4 spec D4): arena key → [`StableName`]
//! over the M2 PR 6 mesh back-references.
//!
//! The picking chain: the GUI reads a mesh's back-refs
//! (`FacePatch::face`, `BoundaryPolyline::edge`/`start_vertex`/
//! `end_vertex`) to an arena key, then editor-core inverts key → name
//! against the SAME evaluation the mesh came from — the N4 table read
//! backwards. The GUI never sees an arena key: this module's answers
//! are names (plus typed errors), and the inversion is TOTAL for
//! every entity the evaluation exposes — an unnamed entity is an
//! emission bug surfaced loudly as [`UnnamedEntity`], never an
//! `Option::None` to swallow.
//!
//! Two refusals meet here because two things can go wrong, at two
//! places. The node's STANDING ([`NodeStanding`], read by
//! [`Evaluation::usable`]) is a fact about the evaluation — no result,
//! failed, poisoned — and settles whether there is a table at all; the
//! LOOKUP ([`lookup`]) reads that table and has one refusal of its own,
//! [`UnnamedEntity`]. The hit-test doors fold both into
//! [`HitTestError`]; a door that only looks names up carries the
//! lookup's refusal by itself, so its type says exactly what can
//! happen there.

use crate::say;
use crate::sentence;
use geom_core::Decide;
use topo::{EdgeKey, FaceKey, VertexKey};

use crate::eval::{Evaluation, NodeStanding};
use crate::names::{EntityKey, EntityRef, StableName};
use crate::node::RecipeNodeId;

/// **The lookup's one refusal**: the node evaluated, so its table
/// exists, and the table has no name for the entity. Naming emission
/// is total (N4), so this is a kernel bug, reported loudly and never
/// degraded to an `Option::None`.
///
/// It is its own type because it is the whole of what a name LOOKUP
/// can refuse. [`super::pick::NodePick::patch_names`] and
/// [`super::pick::NodePick::boundary_names`] name every drawn entity
/// by a table read, with the node's standing settled once for the
/// call, so their per-entity lane holds exactly this and no hit-test
/// arm; a reader of that lane handles one state, and the sentence it
/// forwards names a lookup, because that is what ran.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnnamedEntity {
    /// The queried node.
    pub node: RecipeNodeId,
    /// The unnamed entity.
    pub entity: EntityRef,
}

// LIB-DOORS F6: the entity kind renders through `EntityKind::noun`,
// never `Debug` — an arena key is editor-core-private (N4) and means
// nothing to a person — so the sentence names the kind and the body
// index and calls the violation what it is.
impl crate::spoken::Say for UnnamedEntity {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        say!(
            f,
            "name lookup: ",
            by.node(self.node),
            format_args!(
                "'s {} in output body {} evaluated but \
             has no name in its table — naming emission is total, so \
             this is a kernel bug",
                self.entity.key.kind().noun(),
                self.entity.body
            )
        )
    }
}

/// The sentence where no document is at hand: each node by its tag.
impl core::fmt::Display for UnnamedEntity {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl UnnamedEntity {
    /// **The refusal as the frame holding the evaluated document says it**:
    /// each node as `doc` holds it now ([`crate::Doc::spoken`]). The door
    /// reads an evaluation alone, so the refusal holds ids, never a label.
    #[must_use]
    pub fn spoken<P: crate::program::ProfilePayload>(
        &self,
        doc: &crate::doc::Doc<P>,
    ) -> crate::Sentence {
        crate::spoken::spoken_by(self, doc)
    }
}

impl core::error::Error for UnnamedEntity {}

/// Typed hit-test failure (closed; no silent lanes).
///
/// **Not `Copy` and not `Eq`**: [`HitTestError::Ambiguous`] carries the
/// tied hits, which is a `Vec` of float geometry. Equality is
/// field-wise, including the parameters and the points
/// ([`super::pick::PickHit`]), because what two refusals being equal
/// means here is that they name the same faces at the same places.
#[derive(Debug, Clone, PartialEq)]
pub enum HitTestError {
    /// The node has no value in this evaluation, so there is no table
    /// to invert.
    Standing(NodeStanding),
    /// The handed evaluation is of another document (DI3, A2a): the
    /// door is a statement about a value of `expected`, and an
    /// evaluation of `found` answers out of another document's name
    /// tables. Node ids are minted per document, so a twin recipe's
    /// evaluation answers every lookup — confidently, about other
    /// geometry — and the refusal comes before any table is read.
    EvaluationOfAnotherDocument {
        /// The document the door is a statement about.
        expected: crate::ident::DocumentId,
        /// The document the handed evaluation is of.
        found: crate::ident::DocumentId,
    },
    /// **The tie between FACES**: the front the band leaves unordered
    /// ([`super::pick::pick_front`]) names more than one face, so the
    /// geometry does not say which face the ray met and no second key
    /// invents one ([`super::pick::pick_face`]).
    ///
    /// Every hit here is TRUE — each is its own face's least crossing
    /// and a point of that face — and the list is complete: the box
    /// cull skips only candidates the band rule cannot keep, so every
    /// face of the tie is present. The list's order (the caller's
    /// target order, then face-arena order) is an order for a LIST and
    /// decides nothing.
    ///
    /// A front naming ONE face is not this: a ray across a triangle
    /// diagonal or an in-face shared edge answers that face, which is
    /// what keeps the refusal off the picks whose answer is clear.
    Ambiguous {
        /// The tied faces' hits, one per face, at least two.
        hits: Vec<super::pick::PickHit>,
    },
    /// THE BUG (spec D4): the node evaluated, but the entity has no
    /// name in its table — the lookup's own refusal, carried whole.
    Unnamed(UnnamedEntity),
    /// **The targets live in different spaces** (D10, Spaces): no ray
    /// in one set of coordinates meets both, and nothing in one space is
    /// ordered against another. A caller that draws each space
    /// somewhere says so ([`super::pick::PickTarget::drawn`]), and its
    /// targets are then read in the picture's coordinates.
    AcrossSpaces {
        /// One target's space.
        a: crate::VarId,
        /// Another's.
        b: crate::VarId,
    },
}

/// The node's standing, at the door that needed its table.
impl From<NodeStanding> for HitTestError {
    fn from(standing: NodeStanding) -> Self {
        Self::Standing(standing)
    }
}

/// The lookup's refusal, at the door that ran a hit test first.
impl From<UnnamedEntity> for HitTestError {
    fn from(unnamed: UnnamedEntity) -> Self {
        Self::Unnamed(unnamed)
    }
}

/// **The pairing predicate's finding, in this door's vocabulary.**
///
/// A2a's rule is one predicate (`ident::mispaired`) and one arm per
/// error type over it. The projection lives HERE, at the type that
/// owns the arm, so a door that runs the predicate writes `?` or
/// `m.into()` and no site re-spells which field goes where.
impl From<crate::ident::Mispaired> for HitTestError {
    fn from(m: crate::ident::Mispaired) -> Self {
        Self::EvaluationOfAnotherDocument {
            expected: m.expected,
            found: m.found,
        }
    }
}

// LIB-DOORS F6: the human-readable rendering a consumer prints instead
// of composing a sentence about somebody else's refusal. Each arm
// states the PROBLEM in this layer's vocabulary plus the recourse where
// a user has one. The `Standing` and `Unnamed` arms forward their
// payload's own sentence under this door's prefix: the hit test ran,
// and the node it needed had no table, or its lookup refused.
impl crate::spoken::Say for HitTestError {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Standing(standing) => {
                say!(f, "hit test: ", crate::spoken::Said(standing, by))
            }
            Self::EvaluationOfAnotherDocument { expected, found } => write!(
                f,
                "hit test: the evaluation is of document {found}, not \
                 of document {expected} — the index and the tables it \
                 is read against are of two documents"
            ),
            Self::Ambiguous { hits } => {
                f.write_str("hit test: the ray is tied between ")?;
                // A name does not say the node holding it, so two copies
                // of one body hold names alike: each face is said as it is
                // read there, and where that reads alike, with the node.
                let said: Vec<crate::Sentence> = hits
                    .iter()
                    .map(|hit| crate::sentence!(by.at(hit.node).name(&hit.name)))
                    .collect();
                let alike = said
                    .iter()
                    .enumerate()
                    .any(|(i, one)| said[i + 1..].contains(one));
                for (i, (hit, words)) in hits.iter().zip(&said).enumerate() {
                    if i > 0 {
                        f.write_str(if i + 1 == hits.len() { " and " } else { ", " })?;
                    }
                    f.append(words.clone());
                    if alike {
                        say!(f, " on ", by.node(hit.node))?;
                    }
                }
                write!(
                    f,
                    ", so the pick names {}. {}",
                    if hits.len() == 2 {
                        "neither"
                    } else {
                        "none of them"
                    },
                    crate::sentence::Recourse("aim away from the shared edge, or pick one of them")
                )
            }
            Self::Unnamed(unnamed) => {
                say!(f, "hit test: ", crate::spoken::Said(unnamed, by))
            }
            Self::AcrossSpaces { a, b } => say!(
                f,
                "hit test: the targets live in different spaces, ",
                by.space(*a),
                sentence!(
                    " and ",
                    by.space(*b),
                    format_args!(
                        ", and {}. {}",
                        crate::sentence::ONLY_A_PLACEMENT_RELATES_TWO_SPACES,
                        crate::sentence::Recourse("pick each space by itself")
                    )
                )
            ),
        }
    }
}

/// The sentence where no document is at hand: each node by its tag.
impl core::fmt::Display for HitTestError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl HitTestError {
    /// **The refusal as the frame holding the evaluated document says it**:
    /// each node as `doc` holds it now ([`crate::Doc::spoken`]), each
    /// name within the table `evaluation` holds it in
    /// ([`crate::Speaker::within`]). The door reads an evaluation alone,
    /// so the refusal holds ids, never a label.
    #[must_use]
    pub fn spoken<P: crate::program::ProfilePayload>(
        &self,
        doc: &crate::doc::Doc<P>,
        evaluation: &dyn crate::NameTables,
    ) -> crate::Sentence {
        crate::spoken::spoken_within(self, doc, evaluation)
    }
}

impl core::error::Error for HitTestError {}

/// One entity's name out of one node's table — the lookup itself,
/// with the node's standing already settled by [`Evaluation::usable`]
/// — or, for a closed edge's conventional vertex, the edge's name: a
/// pick there resolves to the edge (`names::resolves_as`).
///
/// # Errors
///
/// [`UnnamedEntity`], the lookup's one refusal.
pub(super) fn lookup<T: topo::AtRestPolicy + Decide>(
    eval: &Evaluation<T>,
    node: RecipeNodeId,
    entity: EntityRef,
) -> Result<&StableName, UnnamedEntity> {
    eval.entity_read(node, entity)
        .and_then(|(var, ent)| eval.table(var)?.name_of(&ent))
        .map(crate::names::resolves_as)
        .ok_or(UnnamedEntity { node, entity })
}

/// Inverts one entity of one node's value to its stable name — the
/// bidirectional table read (N4), total for every key the evaluation
/// exposes.
///
/// # Errors
///
/// [`HitTestError::Standing`] for a node with no value; an
/// evaluated-but-unnamed entity is the loud
/// [`HitTestError::Unnamed`] bug report.
pub fn entity_name<T: topo::AtRestPolicy + Decide>(
    eval: &Evaluation<T>,
    node: RecipeNodeId,
    entity: EntityRef,
) -> Result<&StableName, HitTestError> {
    eval.built(node)?;
    Ok(lookup(eval, node, entity)?)
}

/// [`entity_name`] for a face patch's back-reference.
///
/// # Errors
///
/// See [`entity_name`].
pub fn face_name<T: topo::AtRestPolicy + Decide>(
    eval: &Evaluation<T>,
    node: RecipeNodeId,
    body: u32,
    face: FaceKey,
) -> Result<&StableName, HitTestError> {
    entity_name(
        eval,
        node,
        EntityRef {
            body,
            key: EntityKey::Face(face),
        },
    )
}

/// [`entity_name`] for a boundary polyline's edge back-reference.
///
/// # Errors
///
/// See [`entity_name`].
pub fn edge_name<T: topo::AtRestPolicy + Decide>(
    eval: &Evaluation<T>,
    node: RecipeNodeId,
    body: u32,
    edge: EdgeKey,
) -> Result<&StableName, HitTestError> {
    entity_name(
        eval,
        node,
        EntityRef {
            body,
            key: EntityKey::Edge(edge),
        },
    )
}

/// [`entity_name`] for a polyline-endpoint vertex back-reference.
///
/// # Errors
///
/// See [`entity_name`].
pub fn vertex_name<T: topo::AtRestPolicy + Decide>(
    eval: &Evaluation<T>,
    node: RecipeNodeId,
    body: u32,
    vertex: VertexKey,
) -> Result<&StableName, HitTestError> {
    entity_name(
        eval,
        node,
        EntityRef {
            body,
            key: EntityKey::Vertex(vertex),
        },
    )
}

/// [`entity_name`] for a whole output body.
///
/// # Errors
///
/// See [`entity_name`].
pub fn body_name<T: topo::AtRestPolicy + Decide>(
    eval: &Evaluation<T>,
    node: RecipeNodeId,
    body: u32,
) -> Result<&StableName, HitTestError> {
    entity_name(
        eval,
        node,
        EntityRef {
            body,
            key: EntityKey::Body,
        },
    )
}
