//! **How two regions of one carrier meet** ([`region_meeting`]): not at all, at
//! points, along edges, or in area ([`RegionMeets`]).
//!
//! A region is a face, or a line lying in one ([`CarrierRegion`]). The two are
//! ones a verdict already put on one carrier: two faces of an n-ary
//! union's members a merge glued, a kept face and the coincident face it
//! holds, or two regions one face lost ([`super::LostRegion`]). The door
//! never re-decides the carrier. It
//! does read the two faces' senses at one point, and refuses two of
//! opposite sense ([`OverlapRefusal::OppositeSenses`]): their sides of a
//! shared boundary are read about one normal, which that premise makes
//! the same.
//!
//! A point well inside both of two flat faces settles it ([`within_both`]).
//! Where there is none, their boundaries do.
//!
//! Each boundary edge of either face is cut where it meets the other
//! face's boundary, and at each end of the window of a boundary member
//! the pass could not read (the curve × face boundary pass, located,
//! [`geom_brep::curve_face::located`], which reads curve against curve
//! on any carrier). Each piece's middle is placed in the other face
//! through the kernel's one point dispatch (`face_placement`). A piece
//! strictly inside the other face is a witness: the face's area beside
//! it lies in the other's. Outside every window, a piece lying along the
//! other face's boundary is a witness where the two faces lie on one
//! side of it, read as the boolean's fate cuts read a direction against
//! a corner (`fate::corner_holds`), or, where its middle is within the
//! arc of a touch, by the touch ([`crate::touch_arc`]). A piece a window
//! reaches may hold a cut no reading placed, so only strictly inside is a
//! witness there.
//!
//! With no witness the regions share no area. Whether they touch is read on
//! the way: every meeting of one's boundary with the other's is a point of
//! both, and a piece whose middle lies on or inside the other lies in it
//! over a length. Two regions that touch and share no area meet at points
//! of both their boundaries, so nothing else is asked. A line has no side
//! and no area: its one edge is its boundary, and it meets a region at
//! points or along itself. What meets a line meets its edge or an end of it,
//! so the pass over that edge and its two ends reads all of it: along it
//! where the two share a run ([`geom_brep::curve_face::WithEdge`]).
//!
//! The witnesses are enough for this reason. Where two regions meet in
//! area, their meeting is bounded by boundary of one or the other; a
//! stretch of one face's boundary inside the other's region is a piece
//! some cut leaves strictly inside it, and a meeting bounded only by
//! boundary the two share has its sides read along that boundary. So a
//! vertex of one face strictly inside the other is never needed: the
//! pieces of its edges beside it are inside too, and are read. The pieces
//! of both faces are read, so a refusal at one piece does not stop the
//! search: the door says the most that some reading decides, and beside it
//! the refusal of a reading that might have said more ([`RegionMeeting`]).
//!
//! Every margin is decided through `k_stats` at the caller's band; one in
//! band refuses typed ([`OverlapRefusal`]), as does a face on a spline
//! carrier, whose trim is read on its chart.

mod pieces;

use std::sync::Arc;

use geom_brep::curve_face::{BoundaryRefusal, Located, OneCurve};
use geom_brep::curve_pair::{MeetKind, Meetings, Span};
use geom_core::ladder::{Evidence, climb_any};
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Real, Sign, Vec3};

use super::BooleanError;
use super::discard::LostRegion;
use super::fate::{corner_holds, departure};
use crate::body::Body;
use crate::contain::{CurvedPlacement, FaceContainment, placement_on_carrier};
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};
use crate::face_boundary::FaceBoundary;
use crate::face_normal::NormalAtError;
use crate::star::corner::{Holds, Leaving};
use crate::straight_edge::CarrierRead;
use crate::touch_arc::{self, Course, Facing, TouchUnsaid};

geom_core::decisions! {
    /// How two faces on one carrier overlap.
    pub enum OverlapRead {
        /// The two face one way.
        Senses,
        /// The two share area.
        SharesArea,
        /// Which of two cuts along an edge comes first.
        CutOrder,
        /// Some corner of the other face meets a piece of an edge.
        CornerMeets,
        /// Two parts have a point in common: a stretch of one's outline meets one
        /// of the other's, or lies inside the other.
        PartsMeet,
        /// The way from one loop of a part's outline to another has a length.
        WayBetween,
    }
}

/// **What [`region_meeting`] could not read.**
#[derive(Clone, Debug)]
pub enum OverlapRefusal {
    /// A face lies on a spline carrier: its trim is read on its chart,
    /// which this door does not read. An abort: no face of the pair is
    /// read.
    SplineCarrier {
        /// The face.
        face: FaceKey,
    },
    /// A face key that does not resolve in its body. An abort.
    StaleFace {
        /// The face.
        face: FaceKey,
    },
    /// The two faces face opposite ways where their carrier is read: the
    /// door's premise, one sense, does not hold. An abort.
    OppositeSenses,
    /// The two faces' senses read in band against each other. An abort:
    /// one sense is the door's premise, which every later reading needs.
    Senses(Indeterminate),
    /// A point's placement in a face refused: in band, or a reading of
    /// the containment door with no verdict. As the door states it
    /// (`ContainError::refusal`).
    Placement(super::ContainError),
    /// The boundary pass over an edge refused: a meeting in band, or a
    /// reading that could not run. Its member's window reached a piece
    /// read not strictly inside, or its reading faulted. As the pass
    /// states it ([`BoundaryRefusal::refusal`]).
    Meeting(BoundaryRefusal),
    /// A face's boundary could not be read as the boundary pass reads it.
    /// As the Boolean states it ([`BooleanError::refusal`]).
    Boundary(Arc<BooleanError>),
    /// Two corners' bounds read in band against each other. As the
    /// Boolean states it ([`BooleanError::refusal`]).
    Corner(Arc<BooleanError>),
    /// A face's outward normal at a point of its boundary could not be
    /// read. As the normal door states it ([`NormalAtError::refusal`]).
    Normal(NormalAtError),
    /// A reading the door has no verdict for. As the reading states it
    /// ([`OverlapUnread::refusal`]).
    Unread(OverlapUnread),
}

/// **A reading [`region_meeting`] has no verdict for**, each with its standing
/// to the door's search ([`Self::refusal`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlapUnread {
    /// A face with no boundary edge, so no point of its boundary reads
    /// the two faces' senses. An abort: every reading needs the senses.
    NoBoundaryEdge,
    /// The two faces' normals read square to each other where a verdict
    /// put both on one carrier. An abort: the door's premise contradicted.
    SquareNormals,
    /// A point of one face reads definitely off the other's carrier,
    /// which a verdict put both on. An abort: two readings contradict.
    OffCarrier,
    /// A curved face's region reading has no verdict for a point. A limit.
    RegionUnread,
    /// A face holding a lone vertex. A limit.
    LoneVertex,
    /// A boundary edge with no certified curve. A limit.
    UncertifiedEdge,
    /// A corner bound with no certified curve. A limit.
    UncertifiedBound,
    /// A boundary edge whose carrier places no parameter at a point. A
    /// limit.
    UnplacedParameter,
    /// A record past a face that resolves does not: a boundary
    /// half-edge's edge, its curve, its mate, or a vertex of it. An abort:
    /// a torn body, a kernel fault (row 4), one class at every such
    /// lookup.
    TornBoundary,
    /// Two corner bounds leave along one ray with no bend to part them.
    /// A limit.
    AlongOneRay,
    /// A piece's middle may lie within the arc of a touch, and no touch is
    /// decided to hold it. In band: a narrower band may decide it.
    TouchUndecided,
    /// A touch out of the faces' own plane holds a piece's middle. A limit.
    TouchOffPlane,
    /// A row says the face holds an accumulation face lying elsewhere. A
    /// limit.
    HeldElsewhere,
    /// An accumulation face a row says the face holds, on a carrier not
    /// read. A limit.
    HeldCarrierUnread,
}

impl OverlapUnread {
    /// What this reading is to the door's search for a witness
    /// ([`geom_core::ladder::Refusal`]), as each variant's docs state it.
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for a refusal of the whole query.
    pub const fn refusal(self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        use geom_core::ladder::{Aborts, Refusal};
        match self {
            Self::NoBoundaryEdge | Self::SquareNormals | Self::OffCarrier | Self::TornBoundary => {
                Err(Aborts)
            }
            Self::RegionUnread
            | Self::LoneVertex
            | Self::UncertifiedEdge
            | Self::UncertifiedBound
            | Self::UnplacedParameter
            | Self::AlongOneRay
            | Self::TouchOffPlane
            | Self::HeldElsewhere
            | Self::HeldCarrierUnread => Ok(Refusal::Limit),
            Self::TouchUndecided => Ok(Refusal::InBand),
        }
    }

    /// The reading in the refusal's words.
    const fn words(self) -> &'static str {
        match self {
            Self::NoBoundaryEdge => "a face with no boundary edge",
            Self::SquareNormals => {
                "the two faces' normals stand square to each other, so no one carrier holds both"
            }
            Self::OffCarrier => {
                "a point of one face lies definitely off the other's carrier, which a verdict \
                 put both on"
            }
            Self::RegionUnread => "the curved face's region reading has no verdict for the point",
            Self::LoneVertex => "a face with a loop that is a single point or not drawn yet",
            Self::UncertifiedEdge => "a boundary edge with no certified curve",
            Self::UncertifiedBound => "a corner bound with no certified curve",
            Self::UnplacedParameter => "a boundary edge whose carrier places no parameter",
            Self::TornBoundary => "a boundary record past a resolved face that does not resolve",
            Self::AlongOneRay => "two corner bounds leave along one ray with no bend to part them",
            Self::TouchUndecided => {
                "whether an edge touches the other face's boundary where the two run together"
            }
            Self::TouchOffPlane => "two edges that touch out of their faces' own plane",
            Self::HeldElsewhere => "a row says the face holds an accumulation face lying elsewhere",
            Self::HeldCarrierUnread => {
                "an accumulation face a row says the face holds, on a carrier not read"
            }
        }
    }
}

impl OverlapRefusal {
    /// What this refusal is to the door's search for a witness
    /// ([`geom_core::ladder::Refusal`]), as each variant's docs state it,
    /// delegating to each payload's own standing where it states one.
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for a refusal of the whole query (the
    /// variants' docs), and each payload's own aborts.
    pub(super) fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        use geom_core::ladder::Aborts;
        match self {
            Self::SplineCarrier { .. }
            | Self::StaleFace { .. }
            | Self::OppositeSenses
            | Self::Senses(_) => Err(Aborts),
            Self::Placement(e) => e.refusal(),
            Self::Meeting(e) => e.refusal(),
            Self::Normal(e) => e.refusal(),
            Self::Boundary(e) | Self::Corner(e) => e.refusal(),
            Self::Unread(u) => u.refusal(),
        }
    }

    /// Whether this is a margin in band, which the tolerance cannot decide and
    /// whose text ends in its own way out.
    #[must_use]
    pub fn in_band(&self) -> bool {
        matches!(self.refusal(), Ok(geom_core::ladder::Refusal::Margin(_)))
    }

    /// **A margin in band, as a reader of the two regions says it**: what is
    /// undecided of the one and the other, the margin, and the way out in terms
    /// of what the user can move, read at `at`. The reader names the two in
    /// front of it. `None` for every reason that is not one
    /// ([`Self::in_band`]).
    ///
    /// Its `Display` names the reading that stopped, for a caller of the door.
    #[must_use]
    pub fn undecided(&self, at: impl Into<geom_brep::recourse::ReadAt>) -> Option<String> {
        use crate::contain::{ContainDecision, ContainError, placement_ending, placement_subject};
        use crate::containment::{LoopDecision, placement_sized};
        use geom_brep::recourse::{End, RefusedArm, SizedPass, read_at};
        const MOVE: &str = "move one of the solids so that the outlines clearly part or coincide";
        let Ok(geom_core::ladder::Refusal::Margin(_)) = self.refusal() else {
            return None;
        };
        let at = at.into();
        let apart = |arm: RefusedArm<'_>| {
            End::Sized(placement_sized(MOVE, "distance", SizedPass::AnySign), arm).render(at)
        };
        Some(match self {
            Self::Placement(ContainError::Escalated {
                decision,
                escalation,
                diag,
            }) => match decision {
                Some(ContainDecision::Loop(LoopDecision::Boundary)) => diag
                    .undecided(
                        "whether a stretch of the one's outline lies on the other's",
                        apart(escalation.arm(diag)),
                    )
                    .to_string(),
                _ => diag
                    .undecided(
                        placement_subject(*decision),
                        placement_ending(*decision, *escalation, diag, at),
                    )
                    .to_string(),
            },
            Self::Placement(ContainError::Curved(e)) => read_at(e, Some(at)).to_string(),
            Self::Meeting(BoundaryRefusal::Escalated(diag)) => diag
                .undecided(
                    "whether a corner of the one lies on an edge of the other",
                    apart(RefusedArm::Undecided(diag)),
                )
                .to_string(),
            Self::Meeting(BoundaryRefusal::Met(
                MeetKind::Escalated(diag) | MeetKind::Touch(diag),
            )) => diag
                .undecided(
                    "whether an edge of the one meets an edge of the other",
                    apart(RefusedArm::Undecided(diag)),
                )
                .to_string(),
            Self::Normal(NormalAtError::Escalated { diag, .. }) => diag
                .undecided(
                    "which way a face points at its edge",
                    diag.ending(geom_core::COINCIDENCE_RECOURSE),
                )
                .to_string(),
            Self::Boundary(e) | Self::Corner(e) => read_at(e.as_ref(), Some(at)).to_string(),
            _ => self.render(at),
        })
    }

    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        use geom_brep::recourse::read_at;
        match self {
            Self::SplineCarrier { face } => write!(
                f,
                "face {face} lies on a spline carrier, whose trim the overlap door does not read"
            ),
            Self::StaleFace { face } => write!(f, "face {face} does not resolve"),
            Self::OppositeSenses => {
                write!(f, "the two faces face opposite ways on their one carrier")
            }
            Self::Senses(d) => write!(f, "the two faces' senses read in band: {d}"),
            Self::Placement(e) => write!(f, "placing a point in a face: {}", read_at(e, at)),
            Self::Meeting(r) => match r {
                BoundaryRefusal::Escalated(d) => {
                    write!(f, "a boundary vertex's place on an edge read in band: {d}")
                }
                BoundaryRefusal::Met(MeetKind::Escalated(d)) => {
                    write!(
                        f,
                        "an edge's meeting with a boundary edge read in band: {d}"
                    )
                }
                BoundaryRefusal::Met(MeetKind::Touch(d)) => {
                    write!(f, "an edge and a boundary edge meet in band: {d}")
                }
                BoundaryRefusal::Met(MeetKind::Unread(_)) => {
                    write!(f, "an edge's meeting with the boundary could not be read")
                }
                BoundaryRefusal::Met(MeetKind::Fault { what }) => {
                    write!(f, "the meeting table's kernel fault: {what}")
                }
            },
            Self::Boundary(e) => {
                write!(f, "reading a face's boundary: {}", read_at(e.as_ref(), at))
            }
            Self::Corner(e) => write!(
                f,
                "reading two corners against each other: {}",
                read_at(e.as_ref(), at)
            ),
            Self::Normal(e) => match e {
                NormalAtError::Escalated { diag, .. } => {
                    write!(f, "a face's normal at a point read in band: {diag}")
                }
                NormalAtError::OffSurface => write!(f, "a point lies off the face's surface"),
                NormalAtError::AtConeApex { .. } => {
                    write!(f, "a point at a cone's apex, where the face has no normal")
                }
                NormalAtError::SplineCrease { .. } | NormalAtError::SplineIrregular { .. } => {
                    write!(f, "a point where a spline face's chart has no one normal")
                }
            },
            Self::Unread(u) => write!(f, "no verdict: {}", u.words()),
        }
    }
}

geom_brep::ended_by_write!(OverlapRefusal);

impl core::error::Error for OverlapRefusal {}

/// **A region of a carrier**, for [`region_meeting`]: a face of a body, or a line
/// lying in one.
#[derive(Debug)]
pub struct CarrierRegion<'b, T: Real> {
    body: &'b Body<T>,
    cell: RegionCell,
    turned: bool,
}

impl<T: Real> Clone for CarrierRegion<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Real> Copy for CarrierRegion<'_, T> {}

/// The cell of its body that a [`CarrierRegion`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionCell {
    /// A face.
    Face(FaceKey),
    /// A line: the edge that lies along it.
    Line(EdgeKey),
}

impl<'b, T: Real> CarrierRegion<'b, T> {
    /// The region `cell` of `body` is. With `turned`, a face's sense is
    /// the other way from its body's, as a subtract's result holds the
    /// tool's faces: its region is the same, and its side of its own
    /// boundary, and its normal, turn.
    pub fn new(body: &'b Body<T>, cell: RegionCell, turned: bool) -> Self {
        Self { body, cell, turned }
    }

    /// The cell it is.
    #[must_use]
    pub fn cell(&self) -> RegionCell {
        self.cell
    }

    /// Face `face` of `body`, in its body's sense.
    pub fn face(body: &'b Body<T>, face: FaceKey) -> Self {
        Self::new(body, RegionCell::Face(face), false)
    }

    /// The face, with its body and whether it is read turned; `None` for a
    /// line.
    fn sided(self) -> Option<((&'b Body<T>, FaceKey), bool)> {
        match self.cell {
            RegionCell::Face(face) => Some(((self.body, face), self.turned)),
            RegionCell::Line(_) => None,
        }
    }
}

/// **How two regions that meet do**, the least first. Two that have no point
/// in common meet in none of these ways, so that is no way to name here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RegionMeets {
    /// They touch: at points at least.
    Points,
    /// They share a length of a boundary edge of one.
    Edges,
    /// They share area.
    Area,
}

/// **What [`region_meeting`] read of two regions.** It is asked a question
/// ([`Self::at_least`]) and shows no value to read past one: two regions of
/// which nothing was decided are not two that are apart.
#[derive(Clone, Debug)]
pub struct RegionMeeting {
    /// The most that some reading decides; `None` where none decides that
    /// they meet.
    pub(super) least: Option<RegionMeets>,
    /// The reading that might have said more and gave no verdict, the
    /// highest-ranked where several did
    /// ([`geom_core::ladder::Evidence`]).
    pub(super) undecided: Option<OverlapRefusal>,
}

impl RegionMeeting {
    /// Whether the regions meet at least as `how` says.
    ///
    /// # Errors
    ///
    /// Where no reading decides that they do and one gave no verdict.
    pub fn at_least(self, how: RegionMeets) -> Result<bool, OverlapRefusal> {
        match self.undecided {
            _ if self.least >= Some(how) => Ok(true),
            None => Ok(false),
            Some(refusal) => Err(refusal),
        }
    }
}

/// **Whether a point strictly inside one of two flat faces reads strictly
/// inside the other**, which shares area with it then, wherever their outlines
/// run. Two outlines within the band of each other say nothing of it: their
/// turns are read at a corner, over an arc's whole reach.
///
/// *Inside* is past the band of every loop of the face, its rings among them, so
/// a point in the other's hole or in the band of its rim shows nothing. One point
/// of each face is tried, and where neither shows it the outlines are read, by
/// which two faces with holes may share area all the same. A curved face offers
/// no point. A face that does not walk shows nothing here, and the outlines,
/// which walk it too, say why it is refused.
///
/// # Errors
///
/// A placement refused for the whole query.
///
/// That the two lie on one carrier is the caller's verdict and is not asked
/// here: the point is read in the other's plane, whichever side of it it is on.
fn within_both<T: geom_brep::ScalarLanes>(
    a: (&Body<T>, FaceKey),
    b: (&Body<T>, FaceKey),
    band: Band,
) -> Result<bool, OverlapRefusal> {
    for ((body, face), other) in [(a, b), (b, a)] {
        // question-mark: not-a-search — `place`'s aborts, and it hands them back alone.
        if let Ok(offered) = crate::stands::planar_interior_point(body, face, band)
            && let Some(q) = offered.at
        {
            match place(other, q, band) {
                Ok(FaceContainment::In) => return Ok(true),
                Err(why) if why.refusal().is_err() => return Err(why),
                _ => {}
            }
        }
    }
    Ok(false)
}

/// **How regions `a` and `b`, which a verdict put on one carrier, meet**
/// (module docs). The two may be of two bodies.
///
/// # Errors
///
/// A refusal of the whole query ([`OverlapRefusal`]): two faces of
/// opposite sense, a face on a spline carrier, a key that does not
/// resolve, or a kernel fault.
pub fn region_meeting<T: geom_brep::ScalarLanes>(
    a: CarrierRegion<'_, T>,
    b: CarrierRegion<'_, T>,
    band: Band,
) -> Result<RegionMeeting, OverlapRefusal> {
    for ((body, face), _) in [a, b].into_iter().filter_map(CarrierRegion::sided) {
        let f = body.face(face).ok_or(OverlapRefusal::StaleFace { face })?;
        if matches!(
            f.expect_described().kind(),
            geom::SurfaceKind::Nurbs | geom::SurfaceKind::Approx
        ) {
            return Err(OverlapRefusal::SplineCarrier { face });
        }
    }
    if let (Some((a, a_turned)), Some((b, b_turned))) = (a.sided(), b.sided()) {
        let turned = a_turned != b_turned;
        match one_sense(a, (b, turned), band) {
            // The sense is read at an edge of the first, whose outline is
            // whole. The other's will do as well.
            Err(OverlapRefusal::Unread(OverlapUnread::LoneVertex)) => {
                one_sense(b, (a, turned), band)?;
            }
            read => read?,
        }
    }
    let mut area = false;
    let read = geom_core::k_stats::step(
        "that they share area is said below, by one answer whichever reading showed it",
        || meeting(a, b, band),
        |read| {
            area = matches!(read, Ok(met) if met.least == Some(RegionMeets::Area));
            area
        },
    );
    if area {
        geom_core::k_stats::answered(OverlapRead::SharesArea, geom_core::Sign::Positive);
    }
    read
}

/// [`region_meeting`], its premises read.
fn meeting<T: geom_brep::ScalarLanes>(
    a: CarrierRegion<'_, T>,
    b: CarrierRegion<'_, T>,
    band: Band,
) -> Result<RegionMeeting, OverlapRefusal> {
    let mut search = geom_core::k_stats::OpenRuns::default();
    if let (Some((a, _)), Some((b, _))) = (a.sided(), b.sided())
        && search.hold(|| within_both(a, b, band))?
    {
        search.passed("the pair shares area");
        return Ok(RegionMeeting {
            least: Some(RegionMeets::Area),
            undecided: None,
        });
    }
    let read = outlines_meet(a, b, band);
    if matches!(&read, Ok(met) if met.undecided.is_none()) {
        search.passed("the outlines were read whole, and say how the two meet");
    } else {
        // Nothing says that they share no area, so a point left open might have.
        search.stands();
    }
    read
}

/// How `a` and `b` meet by their outlines ([`region_meeting`]).
fn outlines_meet<T: geom_brep::ScalarLanes>(
    a: CarrierRegion<'_, T>,
    b: CarrierRegion<'_, T>,
    band: Band,
) -> Result<RegionMeeting, OverlapRefusal> {
    let mut least = None;
    let mut kept = Evidence::default();
    for (x, y) in [(a, b), (b, a)] {
        // question-mark: not-a-search — read_boundary's `?` carries only refusals of the whole
        // query; its kept ones are in Evidence.
        read_boundary(x, y, band, &mut least, &mut kept, None)?;
        if least == Some(RegionMeets::Area) {
            return Ok(RegionMeeting {
                least,
                undecided: None,
            });
        }
    }
    Ok(RegionMeeting {
        least,
        undecided: kept.refusal(),
    })
}

/// **One stretch of the outline of a part of a region** ([`HeldPart`]).
#[derive(Clone, Debug)]
pub struct HeldStretch<T: Real> {
    /// The region's own edge that it lies on; `None` where it lies on the
    /// boundary of the face that holds the part.
    pub edge: Option<EdgeKey>,
    carrier: geom::Curve3<T>,
    span: (T, T),
}

impl<T: geom_brep::ScalarLanes> HeldStretch<T> {
    /// Its first end, a point between its ends, and its last.
    #[must_use]
    pub fn points(&self) -> [Point3<T>; 3] {
        let (t0, t1) = self.span;
        [t0, geom::mid_param(t0, t1), t1].map(|t| self.carrier.eval(t))
    }

    fn span(&self) -> Span<'_, T> {
        Span::new(&self.carrier, self.span)
    }

    /// Where `other` and it meet, `other` first.
    fn meets(&self, other: &Span<'_, T>, band: Band) -> Result<Meetings<T>, OverlapRefusal> {
        geom_brep::curve_pair::meet(other, &self.span(), band)
            .map_err(|r| OverlapRefusal::Meeting(BoundaryRefusal::of(r.fault)))
    }

    /// Whether `other` and it have a point in common.
    fn touches(&self, other: &Span<'_, T>, band: Band) -> Result<bool, OverlapRefusal> {
        let met = self.meets(other, band)?;
        match met.undecided {
            Some(fault) if !met.meets() => Err(OverlapRefusal::Meeting(BoundaryRefusal::of(fault))),
            _ => Ok(met.meets()),
        }
    }
}

/// **A piece of the part of a region that one face holds**, all of the part
/// where that is in one: its outline, where the face's area lies beside the
/// region's own boundary and where the region's lies beside the face's; and the
/// two themselves, which a point of it lies in both of. A line that a face was
/// parted along is all outline.
///
/// A region that several members' faces hold between them is one face where it
/// was lost, and what bordered or touched it did so over the part that one or
/// other of them holds.
/// [`pieces`] says how a part is told into these.
#[derive(Clone, Debug)]
pub struct HeldPart<T: Real> {
    stretches: Vec<HeldStretch<T>>,
    within: Vec<LostRegion<T>>,
    /// The outline of the other pieces that the face holds of the region.
    others: Vec<HeldStretch<T>>,
}

impl<T: geom_brep::ScalarLanes> HeldPart<T> {
    /// All of `region`.
    ///
    /// # Errors
    ///
    /// [`OverlapRefusal`] where its boundary cannot be read.
    pub fn whole(region: &LostRegion<T>) -> Result<Self, OverlapRefusal> {
        let body = region.body();
        let whole = |he| {
            let read = edge_span(body, he)?;
            Ok::<_, OverlapRefusal>(HeldStretch {
                edge: Some(half_edge(body, he)?.edge),
                carrier: read.curve,
                span: read.params,
            })
        };
        let stretches = boundary_of(region.region())?.into_iter().map(whole);
        stretches.collect::<Result<_, _>>().map(|stretches| Self {
            stretches,
            within: vec![region.clone()],
            others: Vec::new(),
        })
    }

    /// The part of `region` that `face` holds, both on one carrier
    /// ([`region_meeting`]'s premises), in its pieces.
    ///
    /// # Errors
    ///
    /// [`OverlapRefusal`] where a stretch of either's boundary gave no verdict:
    /// it might be outline.
    pub(super) fn of(
        region: &LostRegion<T>,
        face: &LostRegion<T>,
        band: Band,
    ) -> Result<Vec<Self>, OverlapRefusal> {
        let mut stretches = Vec::new();
        for (x, y, own) in [(region, face, true), (face, region, false)] {
            if !own && matches!(region.region().cell, RegionCell::Line(_)) {
                continue;
            }
            let mut held = Vec::new();
            let (mut least, mut kept) = (None, Evidence::default());
            let read = (x.region(), y.region());
            read_boundary(read.0, read.1, band, &mut least, &mut kept, Some(&mut held))?;
            if let Some(refusal) = kept.refusal() {
                return Err(refusal);
            }
            for (he, carrier, span) in held {
                let edge = half_edge(x.body(), he)?.edge;
                stretches.push(HeldStretch {
                    edge: own.then_some(edge),
                    carrier,
                    span,
                });
            }
        }
        let within = vec![region.clone(), face.clone()];
        let whole = Self {
            stretches,
            within,
            others: Vec::new(),
        };
        Ok(whole.in_pieces(band))
    }

    /// Its outline along edge `own` of the region.
    pub fn along(&self, own: EdgeKey) -> impl Iterator<Item = &HeldStretch<T>> {
        self.stretches.iter().filter(move |s| s.edge == Some(own))
    }

    /// Whether the two have a point in common: their outlines do, or one lies
    /// inside the other, a point of its outline in the region and in the face
    /// that holds the part.
    ///
    /// # Errors
    ///
    /// Where nothing says that they do and one reading gave no verdict.
    pub fn touches(&self, other: &Self, band: Band) -> Result<bool, OverlapRefusal> {
        let pairs = self
            .stretches
            .iter()
            .flat_map(|a| other.stretches.iter().map(move |b| Ask::Meet(a, b)));
        let inside = [(self, other), (other, self)]
            .into_iter()
            .flat_map(|(a, b)| a.stretches.iter().map(move |s| Ask::Inside(s, b)));
        any_says_they_meet(pairs.chain(inside), |ask| match ask {
            Ask::Meet(a, b) => b.touches(&a.span(), band),
            Ask::Inside(stretch, part) => part.holds(stretch.points()[1], band),
        })
    }

    /// Whether `q`, a point of the carrier off this part's outline, lies in it:
    /// strictly within each of what holds it, and in this piece of the part. A
    /// point on the boundary of both can lie beside the part, where the two run
    /// along one line on either side of it. Nothing lies in a line off its
    /// outline, which is all of it.
    fn holds(&self, q: Point3<T>, band: Band) -> Result<bool, OverlapRefusal> {
        // Each is asked: one that does not hold the point answers, past one
        // that gave no verdict.
        let mut unread = None;
        for region in &self.within {
            let RegionCell::Face(face) = region.region().cell else {
                return Ok(false);
            };
            match place((region.body(), face), q, band) {
                Ok(FaceContainment::In) => {}
                Ok(_) => return Ok(false),
                Err(refusal) => unread = unread.or(Some(refusal)),
            }
        }
        unread
            .map_or(Ok(true), Err)
            .map(|held| held && self.has_in_piece(q, band))
    }
}

/// One reading that says that two parts have a point in common
/// ([`HeldPart::touches`]).
enum Ask<'p, T: Real> {
    /// Whether a stretch of each meets the other's.
    Meet(&'p HeldStretch<T>, &'p HeldStretch<T>),
    /// Whether the middle of a stretch of one lies in the other.
    Inside(&'p HeldStretch<T>, &'p HeldPart<T>),
}

/// Whether some one of `asks` says that two parts have a point in common, as
/// `meets` reads each ([`Ask`]): the first yes answers, past one that gave no verdict.
fn any_says_they_meet<P>(
    asks: impl IntoIterator<Item = P>,
    meets: impl FnMut(P) -> Result<bool, OverlapRefusal>,
) -> Result<bool, OverlapRefusal> {
    // any-climb: pin — two_stretches_that_meet_answer_past_two_in_band
    climb_any(OverlapRead::PartsMeet, asks, meets, OverlapRefusal::refusal)
}

/// The middle of `a`'s first boundary edge, and a's and b's outward
/// normals there, which must face one way: their cosine levered at how
/// far `a`'s boundary reaches from that point, read from below, since a
/// definite sign is what is acted on.
fn one_sense<T: Decide>(
    a: (&Body<T>, FaceKey),
    (b, reversed): ((&Body<T>, FaceKey), bool),
    band: Band,
) -> Result<(), OverlapRefusal> {
    let boundary = loops(a)?;
    let Some(&he) = boundary.iter().flatten().next() else {
        return Err(OverlapRefusal::Unread(OverlapUnread::NoBoundaryEdge));
    };
    let CarrierRead {
        curve: carrier,
        params: (t0, t1),
    } = edge_span(a.0, he)?;
    let p = carrier.eval(geom::mid_param(t0, t1));
    // cover-reader: two-sided — face a's boundary reach from p, read from below, levers the cosine of the two faces' normals, and only Positive goes on: a looser cover lengthens only an exact kind's arm, which reads that one sign sooner, and never turns a refusal into the other
    let arm = crate::cover::boundary_reach_below(a.0, a.1, p).map_err(|why| {
        use crate::cover::BoundaryReachUnread as W;
        match why {
            W::StaleFace => OverlapRefusal::StaleFace { face: a.1 },
            W::LoneVertex => OverlapRefusal::Unread(OverlapUnread::LoneVertex),
            W::Uncertified => OverlapRefusal::Unread(OverlapUnread::UncertifiedEdge),
            W::NoEdge => OverlapRefusal::Unread(OverlapUnread::NoBoundaryEdge),
        }
    })?;
    let na = normal_at(a, p, band)?;
    let nb = turned(normal_at(b, p, band)?, reversed);
    match crate::validate::decide(OverlapRead::Senses, Margin::levered(na.dot(nb), arm), band) {
        Ok(Sign::Positive) => Ok(()),
        Ok(Sign::Negative) => Err(OverlapRefusal::OppositeSenses),
        Ok(Sign::Zero) => Err(OverlapRefusal::Unread(OverlapUnread::SquareNormals)),
        Err(diag) => Err(OverlapRefusal::Senses(diag.erased())),
    }
}

/// `n`, turned where `reversed`.
fn turned<T: Decide>(n: Vec3<T>, reversed: bool) -> Vec3<T> {
    if reversed { -n } else { n }
}

/// A face's corner as read `reversed`: the same sweep about the turned
/// normal is the other way round about this one.
fn as_read<T: Decide>((out, back): Corner<T>, reversed: bool) -> Corner<T> {
    if reversed { (back, out) } else { (out, back) }
}

/// Face `face`'s outward normal at `p`, a point of its carrier.
fn normal_at<T: Decide>(
    (body, face): (&Body<T>, FaceKey),
    p: Point3<T>,
    band: Band,
) -> Result<Vec3<T>, OverlapRefusal> {
    crate::face_normal::face_outward_normal_at(body, face, p, band)
        .map_err(OverlapRefusal::Normal)?
        .map(geom_brep::OutwardNormal::vec)
        .ok_or(OverlapRefusal::StaleFace { face })
}

/// Where point `q`, a point of the other face, lies against `face`: on
/// its carrier by the verdict that put both faces on one carrier, within
/// that verdict's band ([`crate::held::Held::settled`], as the census's
/// `meets_at` holds its probe), so the placement reads no on-plane
/// margin again, and a reading definitely off a curved face's carrier (a
/// planar face's placement never says so) contradicts the verdict
/// ([`OverlapUnread::OffCarrier`], an abort).
fn place<T: geom_brep::ScalarLanes>(
    (body, face): (&Body<T>, FaceKey),
    q: Point3<T>,
    band: Band,
) -> Result<FaceContainment, OverlapRefusal> {
    let held = crate::held::Held::settled(q);
    match placement_on_carrier(body, face, held, band).map(|(at, _, _)| at) {
        Ok(CurvedPlacement::Trim(Some(at))) => Ok(at),
        Ok(CurvedPlacement::Trim(None)) => Err(OverlapRefusal::Unread(OverlapUnread::RegionUnread)),
        Ok(CurvedPlacement::OffCarrier) => Err(OverlapRefusal::Unread(OverlapUnread::OffCarrier)),
        Err(e) => Err(OverlapRefusal::Placement(e)),
    }
}

/// An open corner at a point: swept counterclockwise about the face's
/// outward normal from its first bound to its second.
type Corner<T> = (Leaving<T>, Leaving<T>);

/// Each loop of `face`, as its edge half-edges in walk order. A face
/// with no outline, or one holding a point ring (a boundary point no
/// corner reading here places), is unread.
fn loops<T: Decide>(
    (body, face): (&Body<T>, FaceKey),
) -> Result<Vec<Vec<HalfEdgeKey>>, OverlapRefusal> {
    let lone = OverlapRefusal::Unread(OverlapUnread::LoneVertex);
    let f = body.face(face).ok_or(OverlapRefusal::StaleFace { face })?;
    let area = f.area_loops().map_err(|_| lone.clone())?;
    if !area.point_rings().is_empty() {
        return Err(lone);
    }
    Ok(area
        .cycles()
        .map(|(lp, _)| lp.cycle_loop().cycle())
        .collect())
}

/// The boundary of `region`, as half-edges: a face's loops ([`loops`]), and
/// a line's edge once.
fn boundary_of<T: Decide>(
    region: CarrierRegion<'_, T>,
) -> Result<Vec<HalfEdgeKey>, OverlapRefusal> {
    match region.cell {
        RegionCell::Face(face) => Ok(loops((region.body, face))?.concat()),
        RegionCell::Line(e) => region
            .body
            .get_edge(e)
            .map(|edge| vec![edge.he_plus])
            .ok_or(OverlapRefusal::Unread(OverlapUnread::TornBoundary)),
    }
}

/// The certified carrier and span of half-edge `he`'s edge.
fn edge_span<T: Decide>(body: &Body<T>, he: HalfEdgeKey) -> Result<CarrierRead<T>, OverlapRefusal> {
    let (curve, _) = edge_record(body, he)?;
    let edge = half_edge(body, he)?.edge;
    Ok(crate::straight_edge::carrier_read(body, edge, curve))
}

/// Half-edge `he`, one of a face's loops ([`loops`]): a miss is a torn
/// body ([`OverlapUnread::TornBoundary`]).
fn half_edge<T: Decide>(
    body: &Body<T>,
    he: HalfEdgeKey,
) -> Result<&crate::entity::HalfEdge, OverlapRefusal> {
    body.get_half_edge(he)
        .ok_or(OverlapRefusal::Unread(OverlapUnread::TornBoundary))
}

/// The certified curve of half-edge `he`'s edge, and the edge's record. A
/// record that does not resolve past a resolved face is a torn body
/// ([`OverlapUnread::TornBoundary`]); a curve with no certificate is
/// [`OverlapUnread::UncertifiedEdge`].
fn edge_record<T: Decide>(
    body: &Body<T>,
    he: HalfEdgeKey,
) -> Result<(&geom_brep::EdgeCurve<T>, &crate::entity::Edge), OverlapRefusal> {
    let edge = body.linked_edge(
        half_edge(body, he)?.edge,
        crate::entity::EntityId::HalfEdge(he),
        "edge",
    );
    let curve = edge
        .curve()
        .certified()
        .ok_or(OverlapRefusal::Unread(OverlapUnread::UncertifiedEdge))?;
    Ok((curve, edge.record()))
}

/// The corner of `face` at its vertex `v`: each, where its loops pass `v`
/// more than once.
fn vertex_corners<T: Decide>(
    (body, face): (&Body<T>, FaceKey),
    v: VertexKey,
) -> Result<Vec<Corner<T>>, OverlapRefusal> {
    // A bound whose records resolve and whose curve is certified, read
    // with no departure, is a bound the reach reading does not bound.
    let bound = |h: HalfEdgeKey| {
        edge_span(body, h)?;
        departure(body, h).ok_or(OverlapRefusal::Unread(OverlapUnread::UncertifiedBound))
    };
    let mut out = Vec::new();
    for cycle in loops((body, face))? {
        for (i, &he) in cycle.iter().enumerate() {
            if half_edge(body, he)?.start != v {
                continue;
            }
            let into = cycle[(i + cycle.len() - 1) % cycle.len()];
            let back = body
                .mate(into)
                .ok_or(OverlapRefusal::Unread(OverlapUnread::TornBoundary))?;
            out.push((bound(he)?, bound(back)?));
        }
    }
    Ok(out)
}

/// The corner of `face` at `p`, a point inside its boundary edge `e`: the
/// half-turn on the face's side of the edge, once per half-edge of the
/// face's loops along `e`.
fn edge_corners<T: Decide>(
    (body, face): (&Body<T>, FaceKey),
    e: EdgeKey,
    p: Point3<T>,
) -> Result<Vec<Corner<T>>, OverlapRefusal> {
    let mut out = Vec::new();
    for cycle in loops((body, face))? {
        for &he in &cycle {
            if half_edge(body, he)?.edge == e {
                out.push(half_plane(body, he, p)?);
            }
        }
    }
    Ok(out)
}

/// The half-turn on the left of half-edge `he` at `p`, a point inside its
/// edge: the edge's tangent there forward, then back, each with the
/// edge's curvature vector there.
///
/// `fate::leaving` reads the same at an edge's end, from the conic's own
/// departure there; this reads it at any point of the span, from the
/// carrier's derivatives, so the two do not share a home.
fn half_plane<T: Decide>(
    body: &Body<T>,
    he: HalfEdgeKey,
    p: Point3<T>,
) -> Result<Corner<T>, OverlapRefusal> {
    let (curve, edge) = edge_record(body, he)?;
    let key = half_edge(body, he)?.edge;
    let CarrierRead {
        curve: carrier,
        params: (t0, t1),
    } = crate::straight_edge::carrier_read(body, key, curve);
    let forward = edge.he_plus == he;
    let t = carrier
        .param_near(p, geom::mid_param(t0, t1))
        .ok_or(OverlapRefusal::Unread(OverlapUnread::UnplacedParameter))?;
    let d = carrier.deriv(t);
    let (u, speed) = (
        d.normalize(),
        geom::carrier_speed::speed_at_any(&carrier, t),
    );
    let unit = geom_core::UnitVec3::along(if forward { d } else { -d });
    let bend = match &carrier {
        geom::Curve3::Line(_) => Some(Vec3::new(T::zero(), T::zero(), T::zero())),
        geom::Curve3::Circle { .. } | geom::Curve3::Ellipse { .. } => {
            let dd = carrier.deriv2(t);
            Some((dd - u * dd.dot(u)) / speed.powi(2))
        }
        geom::Curve3::Spiric { .. } | geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_) => None,
    };
    // The piece from `p` to a vertex: the edge's start at `t0`, its end
    // at `t1`.
    let torn = || OverlapRefusal::Unread(OverlapUnread::TornBoundary);
    let (v0, v1) = body.edge_vertices(key).ok_or_else(torn)?;
    let vertex = |v| {
        body.get_vertex(v)
            .and_then(|d| body.get_point(d.point))
            .copied()
            .ok_or_else(torn)
    };
    let ends = (vertex(v0)?, vertex(v1)?);
    // cover-reader: refuses — each half's reach from the overlap point is read as bounds, and the half-plane side decides only where both bounds agree; the margin is monotone in the arm, so a bigger cover only turns agreement into a straddle, which refuses
    let reaches = crate::cover::halves_reach(&carrier, (t, (t0, t1)), p, ends);
    Ok(Leaving::halves(unit, bend, reaches, forward))
}

/// The corners of face `y` at `q`, where `at` places `q` on its
/// boundary; none for a point strictly inside or outside.
fn corners_at<T: Decide>(
    y: (&Body<T>, FaceKey),
    at: FaceContainment,
    q: Point3<T>,
) -> Result<Vec<Corner<T>>, OverlapRefusal> {
    match at {
        FaceContainment::OnVertex(v) => vertex_corners(y, v),
        FaceContainment::OnEdge(e) => edge_corners(y, e, q),
        FaceContainment::In | FaceContainment::Out => Ok(Vec::new()),
    }
}

/// **Whether two open corners at one point meet**, each swept
/// counterclockwise about `n` from its first bound to its second: one's
/// bound lies strictly inside the other, or the two share a first bound
/// or a second, read one order down where they leave along one ray.
/// Two corners that meet do one of these, since the ends of their
/// meeting are bounds of one lying inside or on the other.
fn corners_meet<T: Decide>(
    x: Corner<T>,
    y: Corner<T>,
    n: Vec3<T>,
    band: Band,
) -> Result<bool, OverlapRefusal> {
    for (d, first, corner) in [
        (y.0, true, x),
        (y.1, false, x),
        (x.0, true, y),
        (x.1, false, y),
    ] {
        match corner_holds(
            d.ray().placed_at(corner.0.reach().from()),
            corner,
            || Ok(false),
            n,
            band,
        )
        .map_err(|e| OverlapRefusal::Corner(Arc::new(e)))?
        {
            Holds::In => return Ok(true),
            Holds::Tied { along_out } if along_out == first => return Ok(true),
            Holds::Out | Holds::Tied { .. } => {}
            Holds::Along => {
                return Err(OverlapRefusal::Unread(OverlapUnread::AlongOneRay));
            }
        }
    }
    Ok(false)
}

impl From<TouchUnsaid> for OverlapRefusal {
    fn from(why: TouchUnsaid) -> Self {
        Self::Unread(match why {
            TouchUnsaid::Undecided => OverlapUnread::TouchUndecided,
            TouchUnsaid::Unbuilt => OverlapUnread::TouchOffPlane,
        })
    }
}

/// **How the piece of `x`'s boundary half-edge `he` about `q` meets
/// `y`**, where `q` is a point inside the piece, on its
/// `course`, that no cut of
/// `y`'s boundary reaches: by where `q` lies in `y`, and, where it lies on
/// `y`'s boundary and both are faces, by whether the two are on one side
/// of it. Inside an edge of `y`, that is read by the two edges' touch or by
/// the corners at `q` ([`touch_arc::reads`]). `boundary` is `y`'s, and
/// `located` how `he`'s edge was read against it. What is decided goes into
/// `least` before a refusal does.
///
/// The two share a length of an edge only where the edges are one curve:
/// within a touch's arc a point reads on both, and they meet at the touch.
fn piece_meets<T: geom_brep::ScalarLanes>(
    x: CarrierRegion<'_, T>,
    he: HalfEdgeKey,
    y: CarrierRegion<'_, T>,
    (boundary, located): (&FaceBoundary<'_, T>, &Located<T>),
    (course, q): (Course<T>, Point3<T>),
    band: Band,
    least: &mut Option<RegionMeets>,
) -> Result<(), OverlapRefusal> {
    // A line has no inside for a piece's middle to lie in. What meets it is
    // read before the pieces are: its meetings with its edge and ends, and a
    // run along the edge ([`read_boundary`]).
    let Some((y, y_turned)) = y.sided() else {
        return Ok(());
    };
    let at = place(y, q, band)?;
    let mut raise = |to: Option<RegionMeets>| *least = to.max(*least);
    let along = match at {
        FaceContainment::OnEdge(e) => {
            let i = (boundary.edges.iter().position(|b| b.key == e))
                .ok_or(OverlapRefusal::Unread(OverlapUnread::TornBoundary))?;
            Some((e, located.with_edge(i)))
        }
        _ => None,
    };
    let Some((x, x_turned)) = x.sided() else {
        raise(match (at, &along) {
            (FaceContainment::Out, _) => None,
            (FaceContainment::In, _) => Some(RegionMeets::Edges),
            (_, Some((_, met))) if met.curve != OneCurve::No => Some(RegionMeets::Edges),
            _ => Some(RegionMeets::Points),
        });
        return Ok(());
    };
    raise(match (at, &along) {
        (FaceContainment::Out, _) => None,
        (FaceContainment::In, _) => Some(RegionMeets::Area),
        (_, Some((_, met))) if met.curve != OneCurve::No => Some(RegionMeets::Edges),
        _ => Some(RegionMeets::Points),
    });
    let corners = || {
        let ys = corners_at(y, at, q)?;
        if ys.is_empty() {
            return Ok(false);
        }
        let n = turned(normal_at(x, q, band)?, x_turned);
        let mine = as_read(half_plane(x.0, he, q)?, x_turned);
        any_corner_meets(ys, |cy| corners_meet(mine, as_read(cy, y_turned), n, band))
    };
    let share = match along {
        None => corners()?,
        Some((e, met)) => {
            let sides = [(x.0, x.1, half_edge(x.0, he)?.edge), (y.0, y.1, e)];
            // The two turned as read face one way ([`one_sense`]).
            let facing = if x_turned == y_turned {
                Facing::Same
            } else {
                Facing::Opposite
            };
            let about = (normal_at(x, q, band)?, facing);
            let on_y = Course::of_edge(y.0, e, q, band)
                .ok_or(OverlapRefusal::Unread(OverlapUnread::UncertifiedEdge))?;
            touch_arc::reads(&met, sides, [&course, &on_y], about, band, corners)?
        }
    };
    if share {
        raise(Some(RegionMeets::Area));
    }
    Ok(())
}

/// **Whether any of `corners` meets the piece** ([`piece_meets`]'s
/// ladder, each corner read by `meets`; [`climb_any`]): every corner
/// meeting the piece says the same "a witness", so a corner read in band
/// refuses only where no later one meets it, each refusal kept by its standing
/// ([`OverlapRefusal::refusal`]).
fn any_corner_meets<C>(
    corners: impl IntoIterator<Item = C>,
    meets: impl FnMut(C) -> Result<bool, OverlapRefusal>,
) -> Result<bool, OverlapRefusal> {
    // any-climb: pin — a_corner_that_meets_answers_past_one_in_band
    climb_any(
        OverlapRead::CornerMeets,
        corners,
        meets,
        OverlapRefusal::refusal,
    )
}

/// Keeps a piece's refusal `r` in `kept` by its standing
/// ([`OverlapRefusal::refusal`]), ranked with every other piece's.
///
/// # Errors
///
/// `r`, where it refuses the whole query: the search stops on it.
fn keep_piece_refusal(
    kept: &mut Evidence<OverlapRefusal>,
    r: OverlapRefusal,
) -> Result<(), OverlapRefusal> {
    kept.keep_or_abort(r.refusal(), r)
}

/// A piece of a boundary half-edge: the half-edge, its carrier, and the
/// piece's span on it.
type HeldPiece<T> = (HalfEdgeKey, geom::Curve3<T>, (T, T));

/// Reads each piece of `x`'s boundary against `y` (module docs) into
/// `least`, and stops at a witness of area. A piece whose reading refused
/// is passed over, its refusal kept in `kept` by its standing
/// ([`OverlapRefusal::refusal`]), and one of the whole query refuses at
/// once, as does a boundary of `x` or `y` that cannot be read.
///
/// With `held`, reads every piece, and gives each beside which `y` holds area
/// of `x`; of a line, each that lies in `y`.
fn read_boundary<T: geom_brep::ScalarLanes>(
    x: CarrierRegion<'_, T>,
    y: CarrierRegion<'_, T>,
    band: Band,
    least: &mut Option<RegionMeets>,
    kept: &mut Evidence<OverlapRefusal>,
    mut held: Option<&mut Vec<HeldPiece<T>>>,
) -> Result<(), OverlapRefusal> {
    let holds = match x.cell {
        RegionCell::Face(_) => RegionMeets::Area,
        RegionCell::Line(_) => RegionMeets::Edges,
    };
    let boundary = match y.cell {
        RegionCell::Face(face) => {
            let read = crate::face_boundary::face_boundary(y.body, face)
                .map_err(|e| OverlapRefusal::Boundary(Arc::new(e.into())))?;
            if read.as_ref().is_some_and(|b| !b.lone.is_empty()) {
                return Err(OverlapRefusal::Unread(OverlapUnread::LoneVertex));
            }
            read
        }
        RegionCell::Line(e) => {
            boundary_of(y)?;
            crate::face_boundary::edge_boundary(y.body, e)
        }
    }
    .ok_or(OverlapRefusal::Unread(OverlapUnread::UncertifiedEdge))?;
    let mut keep = |r: OverlapRefusal| keep_piece_refusal(kept, r);
    for he in boundary_of(x)? {
        let edge = edge_span(x.body, he)?;
        let (carrier, (t0, t1), span) = (&edge.curve, edge.params, edge.span());
        let located = boundary.located(&span, band);
        if !located.meetings().is_empty() {
            *least = Some(RegionMeets::Points).max(*least);
        }
        if let RegionCell::Line(_) = y.cell
            && located.with_edge(0).curve == OneCurve::Run
        {
            *least = Some(RegionMeets::Edges).max(*least);
        }
        if let Some(fault) = located.fault() {
            keep(OverlapRefusal::Meeting(fault))?;
            continue;
        }
        // The ends sorted with the cuts, so a window's end at one is
        // one cut there.
        let mut cuts = [t0, t1].into_iter().chain(located.cuts()).collect();
        if let Err(r) = sort_params(&mut cuts, &span, band) {
            keep(r)?;
            continue;
        }
        for w in cuts.windows(2) {
            let t = geom::mid_param(w[0], w[1]);
            let q = carrier.eval(t);
            let undecided = located.undecided_over(&span, (w[0], w[1]), band);
            let mut piece = None;
            let read = match (&undecided, y.sided()) {
                // A piece a member's window reaches is a witness only
                // strictly inside `y`: its corner reading needs no cut of
                // `y`'s boundary reaching it.
                (Some(u), Some((y, _))) => match place(y, q, band) {
                    Ok(FaceContainment::In) => {
                        piece = Some(holds);
                        Ok(())
                    }
                    Ok(_) => Err(OverlapRefusal::Meeting(u.why)),
                    Err(r) => Err(r),
                },
                (Some(u), None) => Err(OverlapRefusal::Meeting(u.why)),
                (None, _) => {
                    let course = Course {
                        curve: carrier.clone(),
                        span: (t0, t1),
                        at: t,
                        stops: true,
                    };
                    let read = (&boundary, &located);
                    piece_meets(x, he, y, read, (course, q), band, &mut piece)
                }
            };
            *least = piece.max(*least);
            if let Some(held) = &mut held {
                if piece >= Some(holds) {
                    held.push((he, carrier.clone(), (w[0], w[1])));
                    continue;
                }
            } else if *least == Some(RegionMeets::Area) {
                return Ok(());
            }
            if let Err(r) = read {
                keep(r)?;
            }
        }
    }
    Ok(())
}

/// Which of two parameters of `span` comes first, as [`sort_params`] reads it.
fn cut_order<T: Decide>(
    (p, q): (T, T),
    span: &Span<'_, T>,
    band: Band,
) -> Result<Sign, Indeterminate> {
    let gap = Margin::metered_sup(p - q, span.speed_sup());
    crate::validate::decide(OverlapRead::CutOrder, gap, band).map_err(|diag| diag.erased())
}

/// `params` of `span` in ascending order, by decided differences: the
/// scalars carry no order of their own. Two that read equal are one cut,
/// so the differences are metred at the span's greatest speed, and the
/// arc between the two is no longer than the zero band. The converse is
/// not claimed: two kept apart may bound a piece shorter than the band.
/// Their order is the difference's sign, which any positive speed keeps,
/// and such a piece costs a placement and no answer, since a witness
/// rests on where the piece's middle point stands in `y`, past the band
/// from its boundary, and never on the piece's length.
fn sort_params<T: Decide>(
    params: &mut Vec<T>,
    span: &Span<'_, T>,
    band: Band,
) -> Result<(), OverlapRefusal> {
    let mut out: Vec<T> = Vec::with_capacity(params.len());
    'next: for &p in params.iter() {
        let mut at = out.len();
        for (i, &q) in out.iter().enumerate() {
            match cut_order((p, q), span, band) {
                Ok(Sign::Negative) => {
                    at = i;
                    break;
                }
                Ok(Sign::Zero) => continue 'next,
                Ok(Sign::Positive) => {}
                Err(diag) => {
                    return Err(OverlapRefusal::Meeting(BoundaryRefusal::Escalated(diag)));
                }
            }
        }
        out.insert(at, p);
    }
    *params = out;
    Ok(())
}

/// **The witness search ranks its pieces' refusals by their standing**
/// ([`keep_piece_refusal`]): a limit outranks a reading in band kept
/// before it, and a refusal of the whole query stops the search. Fed the
/// refusals directly, since no pair of faces a constructor builds
/// refuses two ways in one search.
#[cfg(test)]
#[allow(clippy::expect_used)]
mod piece_ranking {
    use geom_brep::curve_face::BoundaryRefusal;
    use geom_brep::curve_pair::MeetKind;
    use geom_core::ladder::Evidence;

    use super::{OverlapRefusal, OverlapUnread, keep_piece_refusal};

    fn in_band() -> OverlapRefusal {
        OverlapRefusal::Placement(super::super::ContainError::RayExhausted(
            crate::entity::LoopKey::default(),
        ))
    }

    fn unread() -> OverlapRefusal {
        OverlapRefusal::Unread(OverlapUnread::UnplacedParameter)
    }

    #[test]
    fn a_limit_outranks_in_band_and_a_fault_stops_the_search() {
        let mut kept = Evidence::default();
        keep_piece_refusal(&mut kept, in_band()).expect("in band is kept");
        keep_piece_refusal(&mut kept, unread()).expect("a limit is kept");
        assert!(
            matches!(kept.refusal(), Some(OverlapRefusal::Unread(_))),
            "a limit outranks the in-band reading kept before it"
        );
        let mut kept = Evidence::default();
        keep_piece_refusal(&mut kept, in_band()).expect("in band is kept");
        let fault =
            OverlapRefusal::Meeting(BoundaryRefusal::Met(MeetKind::Fault { what: "a misread" }));
        assert!(
            matches!(
                keep_piece_refusal(&mut kept, fault),
                Err(OverlapRefusal::Meeting(BoundaryRefusal::Met(
                    MeetKind::Fault { .. }
                )))
            ),
            "a kernel fault refuses the whole query: the search stops on it"
        );
        let mut kept = Evidence::default();
        keep_piece_refusal(&mut kept, in_band()).expect("in band is kept");
        let corner = |e| OverlapRefusal::Corner(std::sync::Arc::new(e));
        keep_piece_refusal(
            &mut kept,
            corner(crate::boolean::BooleanError::TangencyUnsupported),
        )
        .expect("a corner refusal the Boolean states a limit is kept");
        assert!(
            matches!(kept.refusal(), Some(OverlapRefusal::Corner(_))),
            "a corner limit outranks the in-band reading kept before it"
        );
        let fault = corner(crate::boolean::BooleanError::ClassificationInvariant { what: "t" });
        assert!(
            keep_piece_refusal(&mut Evidence::default(), fault).is_err(),
            "a corner refusal the Boolean states a kernel fault stops the search"
        );
        let contradiction = OverlapRefusal::Unread(OverlapUnread::OffCarrier);
        assert!(
            keep_piece_refusal(&mut Evidence::default(), contradiction).is_err(),
            "two readings that contradict stop the search"
        );
    }

    /// **Two stretches that meet answer past two read in band**, where two
    /// parts of lost regions are asked whether they touch
    /// ([`super::HeldPart::touches`]).
    #[test]
    fn two_stretches_that_meet_answer_past_two_in_band() {
        let read = |r: Vec<Result<bool, OverlapRefusal>>| super::any_says_they_meet(r, |r| r);
        assert!(matches!(read(vec![Err(in_band()), Ok(true)]), Ok(true)));
        assert!(
            matches!(
                read(vec![Err(in_band()), Ok(false)]),
                Err(OverlapRefusal::Placement(_))
            ),
            "with no two that meet, the two in band refuse"
        );
    }

    /// **A corner meeting the piece answers past a corner read in band**
    /// (`piece_meets` climbs `y`'s corners through
    /// [`super::any_corner_meets`]). The readings are fed to the
    /// production ladder through its reader.
    #[test]
    fn a_corner_that_meets_answers_past_one_in_band() {
        let read = |r: Vec<Result<bool, OverlapRefusal>>| super::any_corner_meets(r, |r| r);
        assert!(
            matches!(read(vec![Err(in_band()), Ok(true)]), Ok(true)),
            "a later corner that meets answers past an earlier one in band"
        );
        assert!(
            matches!(
                read(vec![Err(in_band()), Err(unread())]),
                Err(OverlapRefusal::Unread(_))
            ),
            "a limit outranks the corner in band read before it"
        );
        assert!(
            matches!(
                read(vec![Err(in_band()), Ok(false)]),
                Err(OverlapRefusal::Placement(_))
            ),
            "with no corner meeting the piece, the corner in band refuses"
        );
    }
}

/// **A face holding a point ring is unread** ([`crate::live`]): no corner
/// reading here places a point the boundary only touches.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod point_ring_rows {
    use super::*;
    use crate::live::point_loop_rows::{SHAPES, grow, ringed};

    #[test]
    fn a_face_with_a_point_ring_is_unread_as_one_holding_a_lone_vertex() {
        let (bare, face) = crate::test_support_fixtures::sphere_cap(0.5, geom_core::Tol::witness());
        assert_eq!(loops((&bare, face)).unwrap().len(), 1, "the premise");
        for shape in SHAPES {
            let mut body = bare.clone();
            let ring = ringed(&mut body, face, Point3::new(0.0, 0.8, -0.6));
            grow(&mut body, ring, shape);
            let got = loops((&body, face));
            assert!(
                matches!(got, Err(OverlapRefusal::Unread(OverlapUnread::LoneVertex))),
                "{shape:?}: {got:?}"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod slow_middle {
    use geom_core::ladder::Evidence;
    use geom_core::{Band, Point3, Tol};

    use super::{CarrierRegion, RegionMeets, read_boundary};
    use crate::boolean::holdings_rows::slow_edge;
    use crate::test_support::{brick, face_facing};

    /// **Two cuts of an edge are two wherever the edge is slow**: a
    /// brick's straight top edge carried by `x = s³ + 0.005 s`, all but
    /// stopped at its middle parameter, is crossed by a strip `100 ε`
    /// wide where it runs a hundred times as fast. The edge's piece
    /// inside the strip is a witness. Red where the cuts are metred at the
    /// middle's speed, which reads the two as one and the piece as none.
    #[test]
    fn a_strip_across_an_edge_slow_at_its_middle_is_witnessed() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let end = 1.005;
        let mut body = brick::<f64>((-end, end), (0.0, 1.0), (-1.0, 0.0), tol);
        slow_edge(
            &mut body,
            [Point3::new(-end, 0.0, 0.0), Point3::new(end, 0.0, 0.0)],
            0.005,
        );
        let strip = brick::<f64>(
            (0.125, 0.125 + 100.0 * tol.eps()),
            (-0.5, 0.5),
            (-1.0, 0.0),
            tol,
        );
        let x = face_facing(&body, 1.0);
        let y = face_facing(&strip, 1.0);
        let (mut least, mut kept) = (None, Evidence::default());
        let (x, y) = (
            CarrierRegion::face(&body, x),
            CarrierRegion::face(&strip, y),
        );
        let read = read_boundary(x, y, band, &mut least, &mut kept, None);
        assert!(read.is_ok(), "{read:?}");
        assert_eq!(least, Some(RegionMeets::Area), "{:?}", kept.refusal());
    }
}

#[cfg(test)]
#[path = "ladder_question_rows.rs"]
pub(super) mod ladder_question_rows;
