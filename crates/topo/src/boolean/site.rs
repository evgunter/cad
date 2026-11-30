//! **Where a refusal stands**: the entities a [`BooleanError`] cites, in
//! the keys of the body each lies in ([`BooleanError::site`]), and the
//! same for an n-ary run's refusal, each key tagged by the member or
//! accumulation it indexes ([`NaryRefusal::site`]).
//!
//! A key indexes its operand's working copy, which shares the input's
//! key for every entity the run has not minted: a vertex the sweep
//! minted on an edge, or a null edge, names nothing in the input, and a
//! reader that translates the site says so rather than dropping it.
//! Keys of the result the run was building are no operand's and are
//! not cited. A point rides beside a key only where the entity alone
//! does not say where; no refusal carries one today, so each answers
//! `None`.

use super::SharedStarts;
use super::{BooleanError, CarryRefusal, Cell, NaryRefusal, Operand, RefusedRow, SectorRead};
use crate::entity::{EdgeKey, FaceKey, ShellKey, VertexKey};
use crate::validate::ValidationError;
use geom_core::Point3;

/// One entity a refusal cites.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SiteKey {
    /// A face.
    Face(FaceKey),
    /// An edge.
    Edge(EdgeKey),
    /// A vertex.
    Vertex(VertexKey),
    /// A shell, where the refusal is about a shell as a whole.
    Shell(ShellKey),
}

impl From<Cell> for SiteKey {
    fn from(cell: Cell) -> Self {
        match cell {
            Cell::Vertex(v) => Self::Vertex(v),
            Cell::Edge(e) => Self::Edge(e),
            Cell::Face(f) => Self::Face(f),
        }
    }
}

/// A cited entity, the side whose body its key indexes, and a point on
/// it in the operands' computing frame where the entity alone does not
/// say where.
#[derive(Clone, Copy, Debug)]
pub struct SiteEntry<S> {
    /// Whose body the key indexes.
    pub side: S,
    /// The entity.
    pub key: SiteKey,
    /// A point on the entity.
    pub point: Option<Point3<f64>>,
}

/// The side of an n-ary run a key indexes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NarySide {
    /// The member at this index of the run's list.
    Member(usize),
    /// The fold's body before it joined member `before` (at least 2):
    /// the union, intersection or difference of members `0..before`,
    /// operand A of that step. Before member 1 the fold holds member 0
    /// itself, which is [`Self::Member`]`(0)`.
    Accumulated {
        /// The member the step joins.
        before: usize,
    },
}

/// Entries in citing order, each entity once.
struct Site<S>(Vec<SiteEntry<S>>);

impl<S: PartialEq> Site<S> {
    fn cite(mut self, side: S, key: SiteKey) -> Self {
        if !self.0.iter().any(|e| e.side == side && e.key == key) {
            self.0.push(SiteEntry {
                side,
                key,
                point: None,
            });
        }
        self
    }
}

impl BooleanError {
    /// **The operand entities this refusal cites**, each with the
    /// operand whose working copy its key indexes, in the payload's
    /// order, each once. Empty where the refusal cites none: a question
    /// with no place in its payload, an operand-wide or tolerance-wide
    /// fault, a refusal over keys of the result being built, or a payload
    /// whose keys carry no operand. Exhaustive with no catch-all arm, so
    /// an arm added to the error says what it cites before it compiles.
    #[must_use]
    pub fn site(&self) -> Vec<SiteEntry<Operand>> {
        use SiteKey::{Edge, Face, Shell, Vertex};
        let s = Site(Vec::new());
        match self {
            Self::CurvedBooleanUnsupported { operand, face, .. }
            | Self::DegenerateTorus { operand, face, .. }
            | Self::NormalAtConeApex { operand, face, .. }
            | Self::VertexPairAtConeApex { operand, face }
            | Self::VertexNearConeAxis { operand, face, .. }
            | Self::ApexSection { operand, face, .. }
            | Self::NormalAtSplineCrease { operand, face, .. }
            | Self::PierceLeverUnread { operand, face, .. }
            | Self::PointInFaceRefused { operand, face, .. }
            | Self::NurbsExtentUnsupported { operand, face }
            | Self::FallbackExtentUnsupported { operand, face, .. }
            | Self::SpheresMeet { operand, face, .. }
            | Self::SlitFaceGlued { operand, face, .. } => s.cite(*operand, Face(*face)),
            Self::JunctionEndUnread {
                operand,
                face,
                edge,
                ..
            }
            | Self::CurvedPierceUnsupported {
                operand,
                face,
                edge,
                ..
            }
            | Self::CurvedPierceEscalated {
                operand,
                face,
                edge,
                ..
            }
            | Self::CrossingAtConeApex {
                operand,
                face,
                edge,
                ..
            } => s
                .cite(*operand, Edge(*edge))
                .cite(operand.other(), Face(*face)),
            Self::EdgeCarrierUnsupported {
                operand,
                edge,
                face,
                face_of,
                ..
            }
            | Self::SplineCrossingUnsettled {
                operand,
                edge,
                face,
                face_of,
                ..
            } => s.cite(*operand, Edge(*edge)).cite(*face_of, Face(*face)),
            Self::PointSplitCarrierUnsupported { operand, edge }
            | Self::GermEdgeCarrierUnsupported { operand, edge, .. }
            | Self::NonMaximalFaces { operand, edge }
            | Self::CrossingInsertion { operand, edge, .. } => s.cite(*operand, Edge(*edge)),
            Self::ArcLoopContainmentUnsupported { operand, cause } => {
                s.cite(*operand, Edge(cause.edge))
            }
            Self::InsideOutOperand { operand, errors } => {
                // A solid-wide finding has no entity smaller than the
                // operand; a shell's winding names its shell.
                errors.iter().fold(s, |s, e| match e {
                    ValidationError::ShellWinding { shell, .. } => s.cite(*operand, Shell(*shell)),
                    _ => s,
                })
            }
            Self::CoplanarNeighbours {
                operand,
                faces: [f, g],
                ..
            }
            | Self::TouchesItself {
                operand,
                faces: [f, g],
                ..
            } => s.cite(*operand, Face(*f)).cite(*operand, Face(*g)),
            Self::PoisonedCarrierDatum {
                pair: [(o, f), (p, g)],
                ..
            } => s.cite(*o, Face(*f)).cite(*p, Face(*g)),
            Self::RimCuspArmUnbuilt { pair, .. } => s
                .cite(Operand::A, Face(pair.a))
                .cite(Operand::B, Face(pair.b)),
            Self::RimOverlapArmUnbuilt {
                faces: [(a, _), (b, _)],
            } => s.cite(Operand::A, Face(*a)).cite(Operand::B, Face(*b)),
            Self::HeldPierceUnbuilt {
                operand,
                face,
                pierced,
                ..
            } => s
                .cite(*operand, Face(*face))
                .cite(operand.other(), Face(*pierced)),
            Self::CurvedPairUnsupported {
                operand,
                face,
                other_face,
                ..
            } => s
                .cite(*operand, Face(*face))
                .cite(operand.other(), Face(*other_face)),
            Self::GermFrameUnsupported { a_face, b_face, .. }
            | Self::GermSectionUnbuilt { a_face, b_face, .. }
            | Self::GermSectionOpenConic { a_face, b_face, .. }
            | Self::NodeUnbuilt { a_face, b_face, .. } => s
                .cite(Operand::A, Face(*a_face))
                .cite(Operand::B, Face(*b_face)),
            Self::PairingMismatch { a_vertex, b_vertex }
            | Self::CrossingsAlongAContactLine { a_vertex, b_vertex }
            | Self::LineMaterialUnread {
                a_vertex, b_vertex, ..
            } => s
                .cite(Operand::A, Vertex(*a_vertex))
                .cite(Operand::B, Vertex(*b_vertex)),
            Self::NonManifoldResult {
                a_vertex,
                b_vertices: [b, c],
            } => s
                .cite(Operand::A, Vertex(*a_vertex))
                .cite(Operand::B, Vertex(*b))
                .cite(Operand::B, Vertex(*c)),
            Self::SharedVertexCrossings {
                operand,
                vertex,
                partners: [p, q],
                why,
            } => {
                let s = s
                    .cite(*operand, Vertex(*vertex))
                    .cite(operand.other(), Vertex(*p));
                match why {
                    SharedStarts::NoneClear => s.cite(operand.other(), Vertex(*q)),
                    // No choice was read, so the second partner repeats the first.
                    SharedStarts::TooMany { .. } => s,
                }
            }
            Self::PinchRaysInAFace { operand, face } => s.cite(operand.other(), Face(*face)),
            Self::VertexReadTwice {
                operand,
                vertex,
                reads,
                in_band,
            } => {
                let other = operand.other();
                let s = reads.iter().fold(s.cite(*operand, Vertex(*vertex)), |s, r| match r {
                    SectorRead::Pierce(f) => s.cite(other, Face(*f)),
                    SectorRead::Pair(v) => s.cite(other, Vertex(*v)),
                });
                // The in-band edge leaves the cited vertex, which says
                // where it is; its key is a half-edge, no site key.
                match in_band.and_then(|b| b.face) {
                    Some(f) => s.cite(other, Face(f)),
                    None => s,
                }
            }
            Self::PartnerAlongFace {
                operand,
                vertex,
                face,
                partner,
                ..
            } => s
                .cite(*operand, Vertex(*vertex))
                .cite(operand.other(), Face(*face))
                .cite(operand.other(), Vertex(*partner)),
            Self::ToolSeatUnread {
                cells: [c, d],
                ..
            } => s.cite(Operand::B, (*c).into()).cite(Operand::B, (*d).into()),
            Self::CarryRefused { row, refusal } => match (row, refusal) {
                (
                    RefusedRow::Carried(operand) | RefusedRow::RingTie(operand),
                    CarryRefusal::Unmapped { cell, .. },
                ) => s.cite(*operand, (*cell).into()),
                // A found row indexes the run's working set, and the other
                // refusals' cells are images in the result or cells the op
                // minted.
                (RefusedRow::Carried(_) | RefusedRow::RingTie(_) | RefusedRow::Found, _) => s,
            },
            Self::TornComponent { operand, shell }
            | Self::ShellWitnessExhausted { operand, shell, .. }
            | Self::CoincidentShell { operand, shell, .. } => s.cite(*operand, Shell(*shell)),
            Self::Revert { operand, source } => match source {
                crate::revert::RevertError::CoincidentEdges { edges: [e, f], .. } => {
                    s.cite(*operand, Edge(*e)).cite(*operand, Edge(*f))
                }
            },
            Self::SlitLineCrossed {
                operand,
                vertex,
                face,
                ..
            } => s.cite(*operand, Vertex(*vertex)).cite(*operand, Face(*face)),
            // The payload names a question, a tolerance or an operand
            // whole, and no entity.
            Self::Band(_)
            | Self::CurvedSectorSideUnsupported { .. }
            | Self::Escalated { .. }
            | Self::TangencyUnsupported
            | Self::InvalidInput { .. }
            | Self::JoinPartnersTied
            | Self::JoinPairsTied
            | Self::ClassificationInvariant { .. }
            | Self::JoinDesync { .. }
            | Self::ZipCorrespondence { .. }
            | Self::UnrepresentableResult
            // Keys with no operand: no raise site states whose they are.
            | Self::NonFiniteSectorChord { .. }
            | Self::UnderflowedSectorChord { .. }
            | Self::Euler(_)
            | Self::OneRecordUncertified { .. }
            | Self::SplitLineage(_)
            | Self::LineageRow { .. }
            | Self::Containment(_)
            | Self::Carve { .. }
            // Keys of the fuse's own operands: the fold's accumulation
            // and a solid carved out of B, or a face of their union.
            | Self::ToolFuseRefused { .. }
            // Keys of the combined or result body.
            | Self::Join(_)
            | Self::JoinUndecided(_)
            | Self::JoinCarrierUnsupported { .. }
            | Self::EdgeUndescribed { .. }
            | Self::MixedSeam { .. }
            | Self::SeamOrientation { .. }
            | Self::Merge(_)
            | Self::ResultInvalid { .. }
            | Self::GraftRecertify(_)
            | Self::Pieces(_)
            | Self::EdgeInFace { .. }
            | Self::CurvedFaceClosesAcrossSlit { .. }
            | Self::CutOutlineUndecided { .. }
            | Self::SlitFaceClosesMidSlit { .. }
            | Self::LineWedges { .. } => s,
        }
        .0
    }
}

impl NaryRefusal {
    /// **The entities this refusal cites**, each tagged by the member or
    /// accumulation whose body its key indexes: a judgement's operands
    /// are its two members; a step's are the fold's body before it
    /// ([`NarySide::Accumulated`], or member 0 at the first step) and the
    /// member it joins; a member's box read is that member's alone, both
    /// operand tags of its refusal indexing it. Empty for an arity
    /// refusal, which cites no member's entity.
    #[must_use]
    pub fn site(&self) -> Vec<SiteEntry<NarySide>> {
        let before = |member: usize| match member {
            1 => NarySide::Member(0),
            _ => NarySide::Accumulated { before: member },
        };
        let tagged = |error: &BooleanError, a: NarySide, b: NarySide| {
            error
                .site()
                .into_iter()
                .fold(Site(Vec::new()), |s, e| {
                    let side = match e.side {
                        Operand::A => a,
                        Operand::B => b,
                    };
                    s.cite(side, e.key)
                })
                .0
        };
        match self {
            Self::Arity { .. } => Vec::new(),
            Self::Hull { member, error } => {
                tagged(error, NarySide::Member(*member), NarySide::Member(*member))
            }
            Self::Judgement { a, b, error } => {
                tagged(error, NarySide::Member(*a), NarySide::Member(*b))
            }
            Self::Step { member, error } => {
                tagged(error, before(*member), NarySide::Member(*member))
            }
            Self::VerdictsDisagree {
                member,
                face,
                joining,
            } => {
                Site(Vec::new())
                    .cite(before(*member), SiteKey::Face(*face))
                    .cite(NarySide::Member(*member), SiteKey::Face(*joining))
                    .0
            }
        }
    }
}
