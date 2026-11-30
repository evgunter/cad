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
//!
//! **One exception: a subtract whose tool's solids rest on each other.**
//! The cut runs against the tool's fused material
//! (`nary::cut_by_material`), and a refusal it raises keeps the
//! material's keys on its `B` side, which are not the tool's: `Through`
//! reads them back on the built path only.

use super::{BooleanError, CarryRefusal, Cell, NaryRefusal, Operand, RefusedRow, SectorRead};
use super::{CarveStep, SharedStarts};
use crate::carve::CarveError;
use crate::entity::EntityId;
use crate::lineage::LineageRows;
use crate::validate::ValidationError;
use geom_core::Point3;

fn of_cell(cell: Cell) -> EntityId {
    match cell {
        Cell::Vertex(v) => EntityId::Vertex(v),
        Cell::Edge(e) => EntityId::Edge(e),
        Cell::Face(f) => EntityId::Face(f),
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
    pub key: EntityId,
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
    fn cite(self, side: S, key: EntityId) -> Self {
        self.push(SiteEntry {
            side,
            key,
            point: None,
        })
    }

    /// `entry`, unless an entry with no point already cites its entity
    /// and it carries none either.
    fn push(mut self, entry: SiteEntry<S>) -> Self {
        let held = entry.point.is_none()
            && self
                .0
                .iter()
                .any(|e| e.point.is_none() && e.side == entry.side && e.key == entry.key);
        if !held {
            self.0.push(entry);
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
        use EntityId::{Edge, Face, HalfEdge, Shell, Solid, Vertex};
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
                errors.iter().fold(s, |s, e| match e {
                    ValidationError::ShellWinding { shell, .. } => s.cite(*operand, Shell(*shell)),
                    ValidationError::NegativeVolume { solid }
                    | ValidationError::SliverInsideOut { solid } => s.cite(*operand, Solid(*solid)),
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
                match in_band {
                    Some(b) => {
                        let s = s.cite(*operand, HalfEdge(b.edge));
                        match b.face {
                            Some(f) => s.cite(other, Face(f)),
                            None => s,
                        }
                    }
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
            } => s.cite(Operand::B, of_cell(*c)).cite(Operand::B, of_cell(*d)),
            Self::CarryRefused { row, refusal } => match (row, refusal) {
                (
                    RefusedRow::Carried(operand) | RefusedRow::RingTie(operand),
                    CarryRefusal::Unmapped { cell, .. },
                ) => s.cite(*operand, of_cell(*cell)),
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
            Self::LineageRow { rows, key, .. } => match rows {
                LineageRows::EdgeDivisions(Some(operand)) | LineageRows::NullEdgeCopies(operand) => {
                    s.cite(*operand, of_cell(*key))
                }
                // A split's list, or a list over the combined body or the
                // result, whose keys are no operand's.
                LineageRows::EdgeDivisions(None)
                | LineageRows::Fusions
                | LineageRows::Substitutions
                | LineageRows::FaceDivisions
                | LineageRows::ConeCopies => s,
            },
            Self::Carve { step, error } => match (step, error) {
                (
                    CarveStep::Kept(operand),
                    CarveError::KeptStartsAtDropped { half_edge, vertex },
                ) => s
                    .cite(*operand, HalfEdge(*half_edge))
                    .cite(*operand, Vertex(*vertex)),
                (CarveStep::Kept(operand), CarveError::KeptSharesEdge { half_edge, edge }) => s
                    .cite(*operand, HalfEdge(*half_edge))
                    .cite(*operand, Edge(*edge)),
                (CarveStep::Kept(operand), CarveError::KeptLoopHoldsDropped { lone, vertex }) => s
                    .cite(*operand, EntityId::Loop(*lone))
                    .cite(*operand, Vertex(*vertex)),
                // A count or an unresolved key, or a carve of the combined
                // body.
                (
                    CarveStep::Kept(_),
                    CarveError::NotOneSolid(_) | CarveError::Unresolved(_),
                )
                | (CarveStep::Combine | CarveStep::Fallback, _) => s,
            },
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
            | Self::Join(_)
            | Self::OneRecordUncertified { .. }
            | Self::SplitLineage(_)
            | Self::Containment(_)
            // Keys of the fuse's own operands: the fold's accumulation
            // and a solid carved out of B, or a face of their union.
            | Self::ToolFuseRefused { .. }
            // Keys of the combined or result body, or section faces the
            // run minted.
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
    /// member it joins. A member's box read is that member's alone: its
    /// refusal is a `ClassificationInvariant` today, which cites nothing,
    /// and an operand tag one cited would index that member. Empty for an
    /// arity refusal, which cites no member's entity.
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
                    s.push(SiteEntry {
                        side: match e.side {
                            Operand::A => a,
                            Operand::B => b,
                        },
                        key: e.key,
                        point: e.point,
                    })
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
                    .cite(before(*member), EntityId::Face(*face))
                    .cite(NarySide::Member(*member), EntityId::Face(*joining))
                    .0
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::{NarySide, Operand};
    use crate::boolean::{BooleanError, NaryRefusal};
    use crate::entity::{EntityId, FaceKey};
    use slotmap::KeyData;

    fn face(n: u64) -> FaceKey {
        FaceKey::from(KeyData::from_ffi(n | (1 << 32)))
    }

    /// A refusal citing one face of each operand.
    fn pair() -> Box<BooleanError> {
        Box::new(BooleanError::GermFrameUnsupported {
            a_face: face(1),
            a_kind: geom::SurfaceKind::Cone,
            b_face: face(2),
            b_kind: geom::SurfaceKind::Torus,
        })
    }

    fn cited(refusal: &NaryRefusal) -> Vec<(NarySide, EntityId)> {
        refusal.site().iter().map(|e| (e.side, e.key)).collect()
    }

    /// **A step's operand A is the fold's body before it**: member 0 at
    /// the step joining member 1, the accumulation from the step joining
    /// member 2 on; a judgement's are its two members, a box read's its
    /// one member, and disagreeing verdicts cite the accumulation's face
    /// and the joining member's.
    #[test]
    fn each_side_of_an_nary_refusal_is_tagged_by_whose_body_it_indexes() {
        use NarySide::{Accumulated, Member};
        let (a, b) = (EntityId::Face(face(1)), EntityId::Face(face(2)));
        for (refusal, want) in [
            (
                NaryRefusal::Step {
                    member: 1,
                    error: pair(),
                },
                vec![(Member(0), a), (Member(1), b)],
            ),
            (
                NaryRefusal::Step {
                    member: 2,
                    error: pair(),
                },
                vec![(Accumulated { before: 2 }, a), (Member(2), b)],
            ),
            (
                NaryRefusal::Step {
                    member: 4,
                    error: pair(),
                },
                vec![(Accumulated { before: 4 }, a), (Member(4), b)],
            ),
            (
                NaryRefusal::Judgement {
                    a: 3,
                    b: 1,
                    error: pair(),
                },
                vec![(Member(3), a), (Member(1), b)],
            ),
            (
                NaryRefusal::Hull {
                    member: 2,
                    error: pair(),
                },
                vec![(Member(2), a), (Member(2), b)],
            ),
            (
                NaryRefusal::VerdictsDisagree {
                    member: 3,
                    face: face(1),
                    joining: face(2),
                },
                vec![(Accumulated { before: 3 }, a), (Member(3), b)],
            ),
            (
                NaryRefusal::VerdictsDisagree {
                    member: 1,
                    face: face(1),
                    joining: face(2),
                },
                vec![(Member(0), a), (Member(1), b)],
            ),
            (NaryRefusal::Arity { members: 1 }, vec![]),
        ] {
            assert_eq!(cited(&refusal), want, "{refusal:?}");
        }
        assert_eq!(
            pair().site().iter().map(|e| e.side).collect::<Vec<_>>(),
            [Operand::A, Operand::B],
            "the pair refusal cites A's face, then B's"
        );
    }
}
