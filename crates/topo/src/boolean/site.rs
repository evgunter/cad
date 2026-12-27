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
//! A subtract whose tool's solids rest on each other or overlap cuts against the
//! tool's fused material (`nary::cut_by_material`); a refusal it raises
//! has its `B` side read back to the tool's keys
//! ([`BooleanError::read_back_b`]), so the operand is still the one the
//! caller handed in. A cell of the material that is not exactly one cell
//! of the tool (a face holding several, a seam, an edge a join made of
//! two, a vertex fused from two or minted at a crossing, a shell, solid,
//! loop or half-edge of a fused group, a cell the cut minted) is cited by
//! the null key, which names nothing in any body: the site says it
//! cannot name it rather than naming one of the cells it holds.

use super::{
    AskedReading, BooleanError, CarryRefusal, Cell, EndAtFace, NaryRefusal, Operand, RefusedRow,
    SectorRead,
};
use super::{CarveStep, EdgeInBand, SharedStarts};
use crate::carve::CarveError;
use crate::entity::{
    EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopKey, ShellKey, SolidKey, VertexKey,
};
use crate::lineage::LineageRows;
use crate::validate::ValidationError;
use geom_core::Point3;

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

/// The end of an edge a question is asked of, shared or to read back: the
/// one entity an [`AskedReading`] cites.
trait CitedEnd {
    /// The end, as borrowed.
    type End;
    /// It, where the question names one.
    fn end(self) -> Option<Self::End>;
}

impl<'a> CitedEnd for &'a AskedReading {
    type End = &'a EndAtFace;
    fn end(self) -> Option<&'a EndAtFace> {
        self.edge_end()
    }
}

impl<'a> CitedEnd for &'a mut AskedReading {
    type End = &'a mut EndAtFace;
    fn end(self) -> Option<&'a mut EndAtFace> {
        self.edge_end_mut()
    }
}

/// **Every key a [`BooleanError`] cites, with its side**: one table, read
/// by [`BooleanError::site`] over `&BooleanError` and by
/// [`BooleanError::read_back_b`] over `&mut BooleanError`, so the two
/// cannot disagree on a key's operand. `$c!(side, Kind, place)` is called
/// once per cited key, `Kind` an [`EntityId`] arm or `Cell`, `place` the
/// key as a place expression. Exhaustive with no catch-all arm, so a
/// variant added to the error says what it cites before it compiles.
macro_rules! each_cited {
    ($err:expr, $c:ident) => {
        match $err {
            BooleanError::CurvedBooleanUnsupported { operand, face, .. }
            | BooleanError::NormalAtConeApex { operand, face, .. }
            | BooleanError::VertexPairAtConeApex { operand, face }
            | BooleanError::VertexNearConeAxis { operand, face, .. }
            | BooleanError::ApexSection { operand, face, .. }
            | BooleanError::NormalAtSplineCrease { operand, face, .. }
            | BooleanError::PierceLeverUnread { operand, face, .. }
            | BooleanError::PointInFaceRefused { operand, face, .. }
            | BooleanError::FallbackExtentUnsupported { operand, face, .. }
            | BooleanError::SpheresMeet { operand, face, .. }
            | BooleanError::SlitFaceGlued { operand, face, .. }
            | BooleanError::CrossingNotStored { operand, face, .. } => $c!(*operand, Face, *face),
            BooleanError::RecordedEdgeUngluedFace {
                operand,
                face,
                other,
            } => {
                $c!(*operand, Face, *face);
                $c!(operand.other(), Face, *other);
            }
            BooleanError::JunctionEndUnread {
                operand,
                face,
                edge,
                ..
            }
            | BooleanError::CurvedPierceUnsupported {
                operand,
                face,
                edge,
                ..
            }
            | BooleanError::CrossingAtConeApex {
                operand,
                face,
                edge,
                ..
            } => {
                $c!(*operand, Edge, *edge);
                $c!(operand.other(), Face, *face);
            }
            BooleanError::CurvedPierceEscalated {
                operand,
                face,
                edge,
                asked,
            } => {
                $c!(*operand, Edge, *edge);
                $c!(operand.other(), Face, *face);
                if let Some(end) = CitedEnd::end(asked) {
                    $c!(end.operand, Vertex, end.vertex);
                    $c!(end.operand.other(), Face, end.face);
                }
            }
            // Of the decisions, an edge's end alone names what it is about
            // in an operand.
            BooleanError::Escalated(asked) => {
                if let Some(end) = CitedEnd::end(asked) {
                    $c!(end.operand, Vertex, end.vertex);
                    $c!(end.operand.other(), Face, end.face);
                }
            }
            BooleanError::EdgeCarrierUnsupported {
                operand,
                edge,
                face,
                face_of,
                ..
            }
            | BooleanError::SplineCrossingUnsettled {
                operand,
                edge,
                face,
                face_of,
                ..
            } => {
                $c!(*operand, Edge, *edge);
                $c!(*face_of, Face, *face);
            }
            BooleanError::PointSplitCarrierUnsupported { operand, edge }
            | BooleanError::GermEdgeCarrierUnsupported { operand, edge, .. }
            | BooleanError::NonMaximalFaces { operand, edge }
            | BooleanError::CrossingInsertion { operand, edge, .. } => {
                $c!(*operand, Edge, *edge)
            }
            BooleanError::ArcLoopContainmentUnsupported { operand, cause } => {
                $c!(*operand, Edge, cause.edge)
            }
            BooleanError::InsideOutOperand { operand, errors } => {
                for e in errors {
                    match e {
                        ValidationError::ShellWinding { shell, .. } => {
                            $c!(*operand, Shell, *shell)
                        }
                        ValidationError::NegativeVolume { solid }
                        | ValidationError::SliverInsideOut { solid } => {
                            $c!(*operand, Solid, *solid)
                        }
                        _ => {}
                    }
                }
            }
            BooleanError::CoplanarNeighbours {
                operand,
                faces: [f, g],
                ..
            }
            | BooleanError::TouchesItself {
                operand,
                faces: [f, g],
                ..
            }
            | BooleanError::JoinedRestUnread {
                operand,
                faces: [f, g],
                ..
            } => {
                $c!(*operand, Face, *f);
                $c!(*operand, Face, *g);
            }
            BooleanError::PoisonedCarrierDatum {
                pair: [(o, f), (p, g)],
                ..
            } => {
                $c!(*o, Face, *f);
                $c!(*p, Face, *g);
            }
            BooleanError::RimCuspArmUnbuilt { pair, .. } => {
                $c!(Operand::A, Face, pair.a);
                $c!(Operand::B, Face, pair.b);
            }
            BooleanError::RimOverlapArmUnbuilt {
                faces: [(a, _), (b, _)],
            } => {
                $c!(Operand::A, Face, *a);
                $c!(Operand::B, Face, *b);
            }
            BooleanError::HeldPierceUnbuilt {
                operand,
                face,
                pierced,
                ..
            } => {
                $c!(*operand, Face, *face);
                $c!(operand.other(), Face, *pierced);
            }
            BooleanError::CurvedPairUnsupported {
                operand,
                face,
                other_face,
                ..
            } => {
                $c!(*operand, Face, *face);
                $c!(operand.other(), Face, *other_face);
            }
            BooleanError::GermFrameUnsupported { a_face, b_face, .. }
            | BooleanError::GermSectionUnbuilt { a_face, b_face, .. }
            | BooleanError::GermSectionOpenConic { a_face, b_face, .. }
            | BooleanError::NodeUnbuilt { a_face, b_face, .. } => {
                $c!(Operand::A, Face, *a_face);
                $c!(Operand::B, Face, *b_face);
            }
            BooleanError::PairingMismatch { a_vertex, b_vertex }
            | BooleanError::CrossingsAlongAContactLine { a_vertex, b_vertex }
            | BooleanError::LineMaterialUnread {
                a_vertex, b_vertex, ..
            } => {
                $c!(Operand::A, Vertex, *a_vertex);
                $c!(Operand::B, Vertex, *b_vertex);
            }
            BooleanError::NonManifoldResult {
                a_vertex,
                b_vertices: [b, c],
            } => {
                $c!(Operand::A, Vertex, *a_vertex);
                $c!(Operand::B, Vertex, *b);
                $c!(Operand::B, Vertex, *c);
            }
            BooleanError::SharedVertexCrossings {
                operand,
                vertex,
                partners: [p, q],
                why,
            } => {
                $c!(*operand, Vertex, *vertex);
                $c!(operand.other(), Vertex, *p);
                match why {
                    SharedStarts::NoneClear => $c!(operand.other(), Vertex, *q),
                    // No choice was read, so the second partner repeats the first.
                    SharedStarts::TooMany { .. } => {}
                }
            }
            BooleanError::PinchRaysInAFace { operand, face } => {
                $c!(operand.other(), Face, *face)
            }
            BooleanError::VertexReadTwice {
                operand,
                vertex,
                reads,
                in_band,
            } => {
                $c!(*operand, Vertex, *vertex);
                for r in reads {
                    match r {
                        SectorRead::Pierce(f) => $c!(operand.other(), Face, *f),
                        SectorRead::Pair(v) => $c!(operand.other(), Vertex, *v),
                    }
                }
                if let Some(EdgeInBand { edge, face, .. }) = in_band {
                    $c!(*operand, HalfEdge, *edge);
                    if let Some(f) = face {
                        $c!(operand.other(), Face, *f);
                    }
                }
            }
            BooleanError::PartnerAlongFace {
                operand,
                vertex,
                face,
                partner,
                ..
            } => {
                $c!(*operand, Vertex, *vertex);
                $c!(operand.other(), Face, *face);
                $c!(operand.other(), Vertex, *partner);
            }
            // Its finding's own keys are read back beside this table
            // (`read_back_b`), and cited nowhere: they are on the two solids.
            BooleanError::JoinedTouchUnsettled {
                operand,
                solids: [s, t],
                faces: [f, g],
                ..
            } => {
                $c!(*operand, Face, *f);
                $c!(*operand, Face, *g);
                $c!(*operand, Solid, *s);
                $c!(*operand, Solid, *t);
            }
            BooleanError::SolidsOverlap {
                operand, solids, ..
            } => {
                for solid in solids {
                    $c!(*operand, Solid, *solid);
                }
            }
            BooleanError::ToolSeatUnread { cells: [c, d], .. } => {
                $c!(Operand::B, Cell, *c);
                $c!(Operand::B, Cell, *d);
            }
            BooleanError::CarryRefused { row, refusal } => match (row, refusal) {
                (
                    RefusedRow::Carried(operand) | RefusedRow::RingTie(operand),
                    CarryRefusal::Unmapped { cell, .. }
                    | CarryRefusal::DivisionUnread { cell, .. },
                ) => $c!(*operand, Cell, *cell),
                // A found row indexes the run's working set, a parted one
                // the result's records, and the other refusals' cells are
                // images in the result or cells the op minted.
                (
                    RefusedRow::Carried(_)
                    | RefusedRow::RingTie(_)
                    | RefusedRow::Found
                    | RefusedRow::PartingReread
                    | RefusedRow::PartingMerge,
                    _,
                ) => {}
            },
            // The section certificate reads A's faces against B's, so the
            // row's face and half-edge are operand A's.
            BooleanError::KnownRowUncertified {
                face, half_edge, ..
            } => {
                $c!(Operand::A, Face, *face);
                $c!(Operand::A, HalfEdge, *half_edge);
            }
            BooleanError::TornComponent { operand, shell }
            | BooleanError::ShellWitnessExhausted { operand, shell, .. }
            | BooleanError::CoincidentShell { operand, shell, .. } => {
                $c!(*operand, Shell, *shell)
            }
            BooleanError::Revert { operand, source } => match source {
                crate::revert::RevertError::CoincidentEdges { edges: [e, f], .. }
                | crate::revert::RevertError::CoincidentArcs { edges: [e, f], .. } => {
                    $c!(*operand, Edge, *e);
                    $c!(*operand, Edge, *f);
                }
            },
            BooleanError::SlitLineCrossed {
                operand,
                vertex,
                face,
                ..
            } => {
                $c!(*operand, Vertex, *vertex);
                $c!(*operand, Face, *face);
            }
            BooleanError::LineageRow { rows, key, .. } => match rows {
                LineageRows::EdgeDivisions(Some(operand)) | LineageRows::NullEdgeCopies(operand) => {
                    $c!(*operand, Cell, *key)
                }
                // A split's list, or a list over the combined body or the
                // result, whose keys are no operand's. A Boolean's join
                // keeps an edge copy list too, which the Boolean never
                // takes, so no refusal of it reaches here.
                LineageRows::EdgeDivisions(None)
                | LineageRows::VertexCopies
                | LineageRows::EdgeCopies
                | LineageRows::SectionChords
                | LineageRows::Fusions
                | LineageRows::Substitutions
                | LineageRows::FaceDivisions
                | LineageRows::ConeCopies => {}
            },
            BooleanError::Carve { step, error } => match (step, error) {
                (
                    CarveStep::Kept(operand),
                    CarveError::KeptStartsAtDropped { half_edge, vertex },
                ) => {
                    $c!(*operand, HalfEdge, *half_edge);
                    $c!(*operand, Vertex, *vertex);
                }
                (CarveStep::Kept(operand), CarveError::KeptSharesEdge { half_edge, edge }) => {
                    $c!(*operand, HalfEdge, *half_edge);
                    $c!(*operand, Edge, *edge);
                }
                (CarveStep::Kept(operand), CarveError::KeptLoopHoldsDropped { lone, vertex }) => {
                    $c!(*operand, Loop, *lone);
                    $c!(*operand, Vertex, *vertex);
                }
                // A count or an unresolved key, or a carve of the combined
                // body.
                (
                    CarveStep::Kept(_),
                    CarveError::NotOneSolid(_) | CarveError::Unresolved(_),
                )
                | (CarveStep::Combine | CarveStep::Fallback, _) => {}
            },
            // The payload names a question, a tolerance or an operand
            // whole, and no entity.
            BooleanError::Band(_)
            | BooleanError::CurvedSectorSideUnsupported { .. }
            | BooleanError::SeamUnspanned { .. }
            | BooleanError::SeamKindUnbuilt { .. }
            | BooleanError::TangencyUnsupported
            | BooleanError::InvalidInput { .. }
            | BooleanError::JoinPartnersTied
            | BooleanError::JoinPairsTied
            | BooleanError::ClassificationInvariant { .. }
            | BooleanError::JoinDesync { .. }
            | BooleanError::ZipCorrespondence { .. }
            | BooleanError::UnrepresentableResult
            // Keys with no operand: no raise site states whose they are.
            | BooleanError::NonFiniteSectorChord { .. }
            | BooleanError::UnderflowedSectorChord { .. }
            | BooleanError::Euler(_)
            | BooleanError::Join(_)
            | BooleanError::OneRecordUncertified { .. }
            | BooleanError::SplitLineage(_)
            | BooleanError::Containment(_)
            // Keys of the fuse's own operands: the fold's accumulation
            // and a solid carved out of B, or a face of their union.
            | BooleanError::ToolFuseRefused { .. }
            // Keys of the combined or result body, or section faces the
            // run minted.
            | BooleanError::JoinUndecided(_)
            | BooleanError::ClassUnheld { .. }
            | BooleanError::JoinCarrierUnsupported { .. }
            | BooleanError::EdgeUndescribed { .. }
            | BooleanError::MixedSeam { .. }
            | BooleanError::SeamOrientation { .. }
            | BooleanError::Merge(_)
            | BooleanError::ResultInvalid { .. }
            | BooleanError::GraftRecertify(_)
            | BooleanError::Pieces(_)
            | BooleanError::EdgeInFace { .. }
            | BooleanError::CurvedFaceClosesAcrossSlit { .. }
            | BooleanError::CutOutlineUndecided { .. }
            | BooleanError::SlitFaceClosesMidSlit { .. }
            | BooleanError::LineWedges { .. } => {}
        }
    };
}

/// A read-back of one body's keys to another's, per kind of cell: the key
/// of the one cell of the second a cell of the first is, or the null key
/// where it is several or none.
pub(crate) trait ReadBack {
    /// A face's key.
    fn back_face(&self, f: FaceKey) -> FaceKey;
    /// An edge's key.
    fn back_edge(&self, e: EdgeKey) -> EdgeKey;
    /// A vertex's key.
    fn back_vertex(&self, v: VertexKey) -> VertexKey;
    /// A solid's key.
    fn back_solid(&self, s: SolidKey) -> SolidKey;
    /// A shell's key.
    fn back_shell(&self, s: ShellKey) -> ShellKey;
    /// A loop's key.
    fn back_loop(&self, l: LoopKey) -> LoopKey;
    /// A half-edge's key.
    fn back_half_edge(&self, h: HalfEdgeKey) -> HalfEdgeKey;

    /// A cell's key.
    fn back_cell(&self, cell: Cell) -> Cell {
        match cell {
            Cell::Face(f) => Cell::Face(self.back_face(f)),
            Cell::Edge(e) => Cell::Edge(self.back_edge(e)),
            Cell::Vertex(v) => Cell::Vertex(self.back_vertex(v)),
        }
    }

    /// An entity's key.
    fn back_entity(&self, entity: EntityId) -> EntityId {
        match entity {
            EntityId::Solid(s) => EntityId::Solid(self.back_solid(s)),
            EntityId::Shell(s) => EntityId::Shell(self.back_shell(s)),
            EntityId::Face(f) => EntityId::Face(self.back_face(f)),
            EntityId::Loop(l) => EntityId::Loop(self.back_loop(l)),
            EntityId::HalfEdge(h) => EntityId::HalfEdge(self.back_half_edge(h)),
            EntityId::Edge(e) => EntityId::Edge(self.back_edge(e)),
            EntityId::Vertex(v) => EntityId::Vertex(self.back_vertex(v)),
        }
    }
}

impl BooleanError {
    /// **The operand entities this refusal cites**, each with the
    /// operand whose working copy its key indexes, in the payload's
    /// order, each once. Empty where the refusal cites none: a question
    /// with no place in its payload, an operand-wide or tolerance-wide
    /// fault, a refusal over keys of the result being built, or a payload
    /// whose keys carry no operand (`each_cited!` in this module is the
    /// table).
    #[must_use]
    pub fn site(&self) -> Vec<SiteEntry<Operand>> {
        let mut s = Site(Vec::new());
        macro_rules! cite {
            ($side:expr, Cell, $p:expr) => {
                s = s.cite($side, $p.entity())
            };
            ($side:expr, $kind:ident, $p:expr) => {
                s = s.cite($side, EntityId::$kind($p))
            };
        }
        each_cited!(self, cite);
        s.0
    }

    /// Every key this refusal cites on operand B, read back through
    /// `back`. One arm per kind the table cites, and no other, so a kind
    /// it comes to cite fails to compile here until it is read back.
    pub(super) fn read_back_b(&mut self, back: &impl ReadBack) {
        macro_rules! back {
            ($side:expr, Face, $p:expr) => {
                if $side == Operand::B {
                    $p = back.back_face($p)
                }
            };
            ($side:expr, Edge, $p:expr) => {
                if $side == Operand::B {
                    $p = back.back_edge($p)
                }
            };
            ($side:expr, Vertex, $p:expr) => {
                if $side == Operand::B {
                    $p = back.back_vertex($p)
                }
            };
            ($side:expr, Solid, $p:expr) => {
                if $side == Operand::B {
                    $p = back.back_solid($p)
                }
            };
            ($side:expr, Shell, $p:expr) => {
                if $side == Operand::B {
                    $p = back.back_shell($p)
                }
            };
            ($side:expr, Loop, $p:expr) => {
                if $side == Operand::B {
                    $p = back.back_loop($p)
                }
            };
            ($side:expr, HalfEdge, $p:expr) => {
                if $side == Operand::B {
                    $p = back.back_half_edge($p)
                }
            };
            ($side:expr, Cell, $p:expr) => {
                if $side == Operand::B {
                    $p = back.back_cell($p)
                }
            };
        }
        each_cited!(self, back);
        if let BooleanError::JoinedTouchUnsettled {
            operand: Operand::B,
            finding,
            ..
        } = self
        {
            crate::census::finding_solids::read_back(finding, back);
        }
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
            // The class's refusal is read in the members' own keys: the
            // face wearing the record read against in member `kept`, the
            // worst cell in member `member`.
            Self::Class {
                kept,
                member,
                error,
            } => match error.as_ref() {
                BooleanError::ClassUnheld { refusal } => {
                    Site(Vec::new())
                        .cite(NarySide::Member(*kept), EntityId::Face(refusal.kept))
                        .cite(NarySide::Member(*member), refusal.cell)
                        .0
                }
                error => tagged(error, NarySide::Member(*kept), NarySide::Member(*member)),
            },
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
            Self::ClassRelationsDisagree {
                a,
                face_a,
                b,
                face_b,
            } => {
                Site(Vec::new())
                    .cite(NarySide::Member(*a), EntityId::Face(*face_a))
                    .cite(NarySide::Member(*b), EntityId::Face(*face_b))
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
