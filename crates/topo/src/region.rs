//! **What the region readings share**: the skeleton
//! [`crate::sphere_region`], [`crate::torus_region`] and
//! [`crate::ruled_region`] read a trimmed curved face with. The skeleton
//! gathers the boundary, reads the point against it first, walks the
//! paths and reads each leg to its closest crossing; a door supplies only
//! its surface's legs ([`Legs`], and [`Paths`] for a roster of them) and
//! its own rows. Where a leg meets an edge is read once for every door
//! ([`meetings`]): the leg's course is asked first whether the edge stands
//! clear of it ([`Leg::clear_of`]: a straight leg answers of a line edge
//! from the band's top, a round one of a circle edge by the distance
//! between the two circles, and either of any edge by the region the edge
//! can occupy), and any other pair is read by the co-surface arm: the edge
//! against the leg's plane or the surface square to the face along it, or
//! the leg against the edge's plane, as the arm's direction table fixes,
//! and the root then on both section curves. A spline edge is crossed by the curve × face
//! table's ring composite, the table's own arm at the door's scalar.
//!
//! # Co-surface carriers
//!
//! A leg and an edge of one face lie on one surface, so their gap is
//! zero in the model, and a reading of it reads only the construction's
//! rounding. Where they meet is instead a crossing of the leg's plane, or
//! for a parallel leg whose plane does not hold the face's normals, of the
//! surface square to the face along it. Either cuts the surface in the leg
//! and a few other curves (a cylinder's meridian plane in two rulings, a
//! cone's in four half-generators, a torus's planes in two circles), so a
//! root of the edge against it is a meeting where it lies on the leg's own
//! curve
//! ([`Section`](geom_brep::curve_pair::on_surface::Section)). A leg read across an edge's plane crosses the
//! surface's section by that plane, and how far along the leg the edge
//! may be from there is the meeting's reach. That is `geom_brep`'s co-surface arm
//! ([`geom_brep::curve_pair::on_surface`]), which builds every leg from
//! the surface record and chart coordinates ([`SurfaceCurve`]), and the
//! query is read onto the surface first ([`QueryFoot`]): every leg and
//! corner is built from the query's chart coordinates, never from a point
//! off the surface.

use std::sync::OnceLock;

use geom_brep::curve_pair::on_surface::{
    Charted, FamilyRefusal, MeetRefusal, MeetingReach, Met, OnSurface, Reached, Shape, SurfaceCurve,
};
use geom_core::k_stats::decide_whether_positive;
use geom_core::solved::{Reach, decide_reaching_signed};
use geom_core::{Band, Decide, Indeterminate, Margin, Point2, Point3, Sign, Vec3};

use crate::Uncrossable;
use crate::UncrossableCarrier;
use crate::body::Body;
use crate::containment::{ConicArc, ConicArcError, ConicHit, ConicRows};
use crate::entity::{EdgeKey, FaceKey, LoopKey};
use crate::pieced_arc::{ArcHit, ArcRefusal, ArcRows, PiecedArc};
use crate::ray_walk::{self, Crossings, RayFault};
use crate::read_as::ReadAs;
use crate::solid_contain::PointInSolidError;
use crate::spline_arc::SplineArc;
use crate::stands::Strict;
use crate::validate::decide;

/// Where along each edge an aimed path's target lies, as shares of its
/// span.
pub(crate) const TARGET_SHARES: [geom_core::Lit; 3] = [
    geom_core::lit!(0.5),
    geom_core::lit!(0.25),
    geom_core::lit!(0.75),
];

/// Why a region reading gave no answer. Each door that reads a region
/// names the face it read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum RegionRefusal {
    /// The point is in the band of a boundary edge; or no path decided,
    /// and the first one set aside read in band.
    Escalated(Indeterminate),
    /// The point is left unplaced: no path of the walk settled
    /// ([`crate::ray_walk::NoRaySettled`]; each grazed or gave nothing to
    /// read), or an ellipse arc's own reading did not place it
    /// ([`circle_edge_hit`]). The walk reads the face's whole boundary, so
    /// its subject is the face, not one of its loops.
    RayExhausted,
    /// A boundary arc winds definitely past a whole turn, which bounds
    /// no region.
    WoundPastPeriod,
    /// The boundary reading of an edge on its own carrier ran out of depth
    /// or budget before it placed the point: no reading in the band, and
    /// no path starts from a point it has not placed.
    Unreadable(Uncrossable),
    /// A spline edge of the boundary crosses a path where the kernel
    /// could not place the crossing along the edge for every point it
    /// could stand at ([`geom_brep::roots::Unsettled::Reach`]): the walk
    /// bounded no reach for it, or its reach held the span's end, a
    /// crease or another root, against which its candidates read apart.
    /// No reading of it carries a margin, so it is never read in band;
    /// every path met such a crossing or settled nothing.
    CrossingUnread {
        /// The edge's loop.
        r#loop: LoopKey,
        /// The edge.
        edge: EdgeKey,
    },
}

impl ray_walk::AttemptRefusal for RegionRefusal {
    fn ending(&self) -> geom_core::k_stats::AttemptEnd {
        ray_walk::ending_of(self.refusal())
    }
}

impl RegionRefusal {
    /// **This refusal's standing** ([`geom_core::ladder::Refusal`]): its
    /// image's in the point-in-solid door ([`Self::of_face`],
    /// [`PointInSolidError::refusal`]), derived, so the two cannot part.
    /// An escalation by its margin and a walk no path of which settled in
    /// band (`[failure.taxonomy]` row 1(b)); an edge whose boundary
    /// reading ran out of depth or budget, a limit, as the door's
    /// `EdgeCarrierUnsupported` is (row 2, a bound on the work); a spline
    /// crossing the kernel could not place, unsettled as
    /// `geom_brep::roots::Unsettled::Reach` stands; and an arc wound past
    /// a turn, a corrupt face, an abort (row 4). The face
    /// the image names does not move its standing.
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for [`Self::WoundPastPeriod`].
    fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        self.of_face(FaceKey::default()).refusal()
    }

    /// The refusal as the point-in-solid door states it, for a point on
    /// `face`'s carrier: a region walk no path of which settled is that
    /// face's ([`PointInSolidError::RegionRayExhausted`]) — not the solid's
    /// own sweep, whose exhaustion says the point is off the solid's
    /// boundary.
    pub(crate) fn of_face(self, face: FaceKey) -> PointInSolidError {
        match self {
            Self::Escalated(diag) => PointInSolidError::Escalated { face, diag },
            Self::RayExhausted => PointInSolidError::RegionRayExhausted { face },
            Self::WoundPastPeriod => PointInSolidError::CorruptFace { face },
            Self::Unreadable(cause) => PointInSolidError::EdgeCarrierUnsupported { face, cause },
            Self::CrossingUnread { r#loop, edge } => {
                PointInSolidError::SplineCrossingUnread { face, r#loop, edge }
            }
        }
    }
}

/// **Whether `p` is on the circle arc `circle` over `(t0, t1)`**, read on
/// the arc's own carrier ([`ConicArc::hit`]): on the arc or within the
/// band of one of its ends is `true`; in the band of it refuses.
///
/// # Errors
///
/// [`RegionRefusal::Escalated`] in band; [`RegionRefusal::WoundPastPeriod`]
/// for an arc wound past a turn; [`RegionRefusal::RayExhausted`] where the
/// reading leaves `p` unplaced, no path starting from it: an ellipse's
/// span walk past its budget, under a foot the carrier reads `p` on and
/// the span's ends read past, where the end rule reads an end first. A
/// circle's foot is its nearest point, so its span walk never runs.
pub(crate) fn circle_edge_hit<N: geom_core::decision::Names, T: geom::StoresFoot>(
    circle: &geom::Curve3<T>,
    turn: Option<&geom_brep::SpanTurn<T>>,
    rows: ConicRows<N>,
    p: Point3<T>,
    band: Band,
) -> Result<bool, RegionRefusal> {
    let k = match ConicArc::of(circle, turn, rows, band) {
        Ok(Some(k)) => k,
        Err(ConicArcError::Escalated(e)) => return Err(RegionRefusal::Escalated(e.diag)),
        Ok(None) | Err(ConicArcError::WoundPastPeriod) => {
            return Err(RegionRefusal::WoundPastPeriod);
        }
    };
    match k
        .hit(p, band)
        .map_err(|e| RegionRefusal::Escalated(e.diag))?
    {
        ConicHit::On(_) | ConicHit::End => Ok(true),
        ConicHit::Off => Ok(false),
        ConicHit::Unsettled => Err(RegionRefusal::RayExhausted),
    }
}

/// **Whether `p` is on `edge`, an arc its carrier reads piece by piece**
/// (`arc`, [`PiecedArc::contact`]): on the arc or within the band of one
/// of its ends is `true`; in the band of it refuses, and a reading that
/// runs out of depth or budget names the edge as one it cannot cross,
/// on `carrier`: a limit of that one edge's reading, the door's
/// `EdgeCarrierUnsupported`. [`circle_edge_hit`] folds its own unplaced
/// reading into the walk's exhaustion instead.
///
/// # Errors
///
/// [`RegionRefusal::Escalated`] in band; [`RegionRefusal::Unreadable`]
/// where the pieces outlast the depth or the budget.
pub(crate) fn pieced_edge_hit<N: geom_core::decision::Names, T: Decide>(
    arc: &impl PiecedArc<T>,
    edge: &RegionEdge<T>,
    (rows, carrier): (ArcRows<N>, UncrossableCarrier),
    p: Point3<T>,
    band: Band,
) -> Result<bool, RegionRefusal> {
    match arc.contact(p, rows, band) {
        Ok(ArcHit::On(_) | ArcHit::End) => Ok(true),
        Ok(ArcHit::Off) => Ok(false),
        Err(ArcRefusal::Escalated(diag)) => Err(RegionRefusal::Escalated(diag)),
        Err(ArcRefusal::Unsettled) => Err(edge.uncrossable(carrier)),
    }
}

/// **Whether `p` is on `edge`, a spline arc on `spline`**, read piece by
/// piece on `rows` ([`pieced_edge_hit`]). A span with no piece cut (an
/// end no single point at an enclosure scalar) is a span the reading
/// cannot cross.
///
/// # Errors
///
/// As [`pieced_edge_hit`]; [`RegionRefusal::Unreadable`] for a span with
/// no piece cut.
pub(crate) fn spline_edge_hit<N: geom_core::decision::Names, T: Decide>(
    spline: &std::sync::Arc<geom::NurbsCurve3<T>>,
    edge: &RegionEdge<T>,
    rows: ArcRows<N>,
    p: Point3<T>,
    band: Band,
) -> Result<bool, RegionRefusal> {
    match SplineArc::new(spline, (edge.t0, edge.t1)) {
        Some(pieces) => pieced_edge_hit(&pieces, edge, (rows, SPLINE_ARC), p, band),
        None => Err(edge.uncrossable(SPLINE_ARC)),
    }
}

/// The carrier a spline edge's refusal names: a spline arc, at the pieced
/// reader ([`spline_edge_hit`]) and the ring composite's limits
/// ([`meetings`]) alike.
const SPLINE_ARC: UncrossableCarrier = UncrossableCarrier::Spline;

/// A path's reason to be set aside.
pub(crate) type Fault = RayFault<RegionRefusal>;

/// **An undecided margin about one path, setting it aside: the one site a
/// path files one.** One reading in band, or one whose reach holds two
/// answers. A looser band moves the second too, so both set the path aside
/// with their margin kept ([`RayFault::InBand`]'s third kind), and the walk
/// reads its next path.
pub(crate) fn in_band(diag: Indeterminate) -> Fault {
    RayFault::InBand(RegionRefusal::Escalated(diag))
}

/// **The unsigned angle between the unit vectors `a` and `b`**, in
/// `[0, π]`: `2·atan2(|a − b|, |a + b|)`, both arguments norms, so no
/// cut lies anywhere on it and an enclosure of it is as tight at `π` as
/// at `0`.
pub(crate) fn between<T: Decide>(a: Vec3<T>, b: Vec3<T>) -> T {
    // atan2: turn — the angle between two directions, atan2(cross, dot)
    (a - b).norm().atan2((a + b).norm()) * T::from_f64(2.0)
}

/// A crossing as the verdict reads it at the closest: the path's unit
/// heading there and the face's side of the edge (`N × τ`).
pub(crate) struct Hit<T: geom_core::Real> {
    pub(crate) heading: Vec3<T>,
    pub(crate) face_side: Vec3<T>,
}

/// **Whether a path's start is in the face**, read at its closest
/// crossing: the heading against the face's side there, a sine levered by
/// `lever`, under `rows = (order, cross)`. Leaving the face (`Negative`)
/// puts the start in it.
///
/// # Errors
///
/// A path that meets nothing gives nothing to read
/// ([`RayFault::Unread`]); a tie, a sideless closest crossing or a
/// tangential one grazes; an in-band one sets the path aside. An unread
/// crossing ([`UnreadMeeting`]) that is the closest, or is not told apart
/// from it, gives its own fault.
pub(crate) fn side_at_closest_as<N: geom_core::Names, T: Decide>(
    crossings: Along<T>,
    (order, cross): (N, N),
    lever: T,
    band: Band,
) -> Result<bool, Fault> {
    let hit = crossings
        .closest(order, band, |why, hit, closest| match (closest, hit, why) {
            (Err(fault), _, _) | (_, Err(fault), _) => *fault,
            (Ok(_), Ok(_), Some(why)) => in_band(why),
            (Ok(_), Ok(_), None) => RayFault::Graze,
        })?
        .ok_or(RayFault::Unread)??;
    match decide(
        cross,
        Margin::of(lever * hit.heading.dot(hit.face_side)),
        band,
    )
    .map_err(|e| in_band(N::erase(e)))?
    {
        Sign::Negative => Ok(true),
        Sign::Positive => Ok(false),
        Sign::Zero => Err(RayFault::Graze),
    }
}

/// Where a leg crosses an edge: the crossing's point and its reach, the edge's
/// parameter there, and whether it lies within the band of an end of the
/// edge, where no side is read. On the value channel ([`geom_core::Real::Value`]): a
/// path's reading decides, and a spline edge's crossing is a proposal,
/// with no `T` ([`CoMeeting`](geom_brep::curve_pair::on_surface::CoMeeting)).
pub(crate) type Landing<T> = (
    Reached<<T as geom_core::Real>::Value>,
    <T as geom_core::Real>::Value,
    bool,
);

/// **A meeting an edge may have with a leg, its reading in band**: the
/// point it stands at and how far from it, on the value channel, and the
/// fault its reading makes. Every point it could stand at is within its
/// reach, so a path reads past it where it is decided farther than the
/// path's closest crossing ([`Along`]).
#[derive(Debug)]
pub(crate) struct UnreadMeeting<T: geom_core::Real> {
    pub(crate) at: (Point3<T::Value>, Option<MeetingReach<T::Value>>),
    fault: Fault,
}

/// **What a leg and an edge read of each other** ([`meetings`]).
pub(crate) type LegReading<T> = (Vec<Landing<T>>, Vec<UnreadMeeting<T>>);

/// **What a path has met so far**: its crossings, and the record of each
/// crossing reading that refused over windows ([`meetings`]), off the log until
/// the path ends. [`settled`] makes it, and says where those records go.
pub(crate) struct PathMet<V: geom_core::Real> {
    /// Each crossing's hit, or its own fault where it is unread
    /// ([`UnreadMeeting`]).
    along: Along<V>,
    /// The windowed readings' records.
    windowed: Vec<geom_core::k_stats::Detached>,
}

impl<V: geom_core::Real> PathMet<V> {
    /// What `read` answers, its record held where it refuses over windows and
    /// left nothing open outside them, and in place anywhere else. An end of the
    /// edge that a found meeting may or may not hold is outside them
    /// ([`MeetRefusal::Windows::open_end`]): no window and no meeting speaks for
    /// it, so what was left open of it stays, whatever the path comes to.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, home: a crossing reading's record, held for the path's answer where it refuses over windows alone and spliced in place anywhere else"
    )]
    fn held<R, T: Decide>(
        &mut self,
        read: impl FnOnce() -> Result<R, MeetRefusal<T>>,
    ) -> Result<R, MeetRefusal<T>> {
        let (read, log) = geom_core::k_stats::detached(read);
        if matches!(
            read,
            Err(MeetRefusal::Windows {
                open_end: false,
                ..
            })
        ) {
            self.windowed.push(log);
        } else {
            geom_core::k_stats::splice(log);
        }
        read
    }
}

/// **A path's reading, with what its windows left open settled by its answer.**
///
/// A crossing reading that refuses over windows says that every meeting it did
/// not find lies in one of them. What it left undecided is of two kinds:
/// - what stands in a window. A path that answers has passed over each window:
///   decided off the leg, or off its own section, for every point the window
///   holds, or offered as an unread meeting and decided farther than the
///   closest crossing by more than its reach ([`Crossings::closest`]);
/// - the side of the leg's section that a meeting it found lies on
///   ([`geom_brep::curve_pair::on_surface::MeetSide::Unread`]). [`meetings`]
///   offers that meeting as unread, or drops it off the leg, and the path has
///   passed over it as over a window.
///
/// So the answer is every member's whatever stands in either, and it rests on
/// none of what they left open. An end left open outside every window is
/// neither, and [`PathMet::held`] never holds it. A path that does not answer keeps
/// it all. What any other reading left open, the leg's own among them, stays
/// whichever way the path went.
///
/// # Errors
///
/// `path`'s.
fn settled<V, R>(path: impl FnOnce(&mut PathMet<V>) -> Result<R, Fault>) -> Result<R, Fault>
where
    V: Decide,
{
    let mut met = PathMet {
        along: Along::new(),
        windowed: Vec::new(),
    };
    let read = path(&mut met);
    for log in met.windowed {
        if read.is_ok() {
            geom_core::k_stats::supersede(
                log,
                "every window is decided off the leg or farther than the closest crossing",
            );
        } else {
            geom_core::k_stats::splice(log);
        }
    }
    read
}

/// [`meetings`] of one edge alone, as a path that reads no other.
#[cfg(test)]
pub(crate) fn meetings_alone<T: geom_brep::ScalarLanes, D: Legs<T>>(
    door: &D,
    edge: &RegionEdge<T>,
    leg: &Leg<T, D::Course>,
    band: Band,
) -> Result<LegReading<T>, Fault> {
    settled(|met| meetings(door, edge, leg, met, band))
}

/// **A path's crossings**: each one's hit, or its own fault where it is
/// unread ([`UnreadMeeting`]).
type Along<T> = Crossings<T, Result<Hit<T>, Fault>>;

/// **A query read onto its surface**: its chart coordinates and its point
/// on the surface. A leg's locus is built from the coordinates (C5), so
/// every leg lies on the surface wherever the query lies off it; a circle
/// leg's parametrisation starts at the point
/// ([`geom_brep::curve_pair::on_surface::SurfaceCurve::starting_at`]), and
/// a ruling, whose origin is its locus, at the coordinates. The boundary
/// pre-pass reads the point. A query point's foot is read off it
/// ([`QueryFoot::read`]): off the chart's singular readings, the foot
/// read in closed form on no chart; on them, the chart's own point. A
/// station of the chart is its own foot ([`QueryFoot::of_chart`]): its
/// coordinates and their evaluation.
#[derive(Clone, Copy, Debug)]
pub(crate) struct QueryFoot<T: geom_core::Real> {
    uv: Point2<T>,
    at: Point3<T>,
}

impl<T: Decide> QueryFoot<T> {
    /// `p`'s foot on `surface`: its coordinates read through its chart
    /// ([`geom::Surface::chart_point`]) once, and its point read in closed
    /// form on no chart ([`geom::Surface::foot`]), so a pre-pass reading
    /// `p` at the band's zero answers the same on every frame. The chart's
    /// round trip `eval(uv)` lands within rounding of that point, but in
    /// rounding that depends on the frame.
    ///
    /// Where the chart reads `p` singular, its own point stands: the
    /// coordinates there are a convention the chart chose (a cone's nappe
    /// undecided within the band of its apex plane, a point within the
    /// band of an axis or a tube circle), and the closed form may choose
    /// otherwise: the cone's foot takes the nappe by the raw sign of
    /// `p`'s height, the opening nappe's chart the decided one. Reading
    /// the chart's point there keeps the pre-pass and the legs on one
    /// foot. The same stands where `p` has no foot in closed form, which no
    /// door's kind is: a spheroid's chart point is not its foot, so a door
    /// for one brings a foot of its own.
    ///
    /// # Panics
    ///
    /// On a surface with no closed chart inversion: every region door
    /// reads an analytic surface.
    pub(crate) fn read(surface: &geom::Surface<T>, p: Point3<T>, band: Band) -> Self {
        let Ok(chart) = surface.chart_point(p, band) else {
            unreachable!("a region door reads an analytic surface")
        };
        let foot = if chart.singular {
            None
        } else {
            surface.foot(p)
        };
        foot.map_or_else(
            || Self::of_chart(surface, chart.uv),
            |at| Self { uv: chart.uv, at },
        )
    }

    /// The point at chart coordinates `uv` on `surface`, `eval(uv)`: a
    /// corner a door sets from two feet's coordinates, a singular reading's
    /// chart point ([`Self::read`]), or a station of the chart read at its
    /// own coordinates
    /// ([`crate::torus_region::TorusFaceRegion::contains_at_chart`]).
    pub(crate) fn of_chart(surface: &geom::Surface<T>, uv: Point2<T>) -> Self {
        Self {
            uv,
            at: surface.eval(uv.x, uv.y),
        }
    }

    /// The chart coordinates.
    pub(crate) fn uv(&self) -> Point2<T> {
        self.uv
    }

    /// The point of the surface.
    pub(crate) fn at(&self) -> Point3<T> {
        self.at
    }
}

/// **The parallel a path aims at through `target`**, by `target`'s second
/// chart coordinate alone ([`geom::Surface::chart_second`]): a corner on the
/// query's own crossing leg takes nothing else of it, so an azimuth of
/// `target`'s that is in band is not on the path's record.
///
/// # Panics
///
/// As [`QueryFoot::read`].
pub(crate) fn level<T: Decide>(surface: &geom::Surface<T>, target: Point3<T>, band: Band) -> T {
    let Ok(v) = surface.chart_second(target, band) else {
        unreachable!("a region door reads an analytic surface")
    };
    v
}

/// **Where `leg` meets `edge`**: each meeting's point and its reach, the
/// edge's parameter there, and whether it lies within the band of an end
/// of the edge ([`Landing`]): the co-surface arm's reading of the pair
/// ([`OnSurface::meet`]), one curve across the other's plane, or the edge
/// across the surface square to the face along the leg, as its
/// direction table fixes, each meeting kept where it lies on both curves'
/// sections of what they are read across
/// ([`Section`](geom_brep::curve_pair::on_surface::Section)) and placed on
/// the edge's span, a searched crossing's section decided for every point
/// within its reach. Where along the leg each landing lies, its leg's end
/// included, is the skeleton's to read, with the same reach
/// ([`Leg::place`]): the leg is read across an edge's plane round its
/// whole turn. An edge in the leg's plane, or in that surface,
/// on the leg's own curve (a shared run) is no crossing: the leg runs
/// along it where it reaches it ([`Leg::along`]).
///
/// A stretch the reading could not read is no landing: it sets the path
/// aside on its margin, or as a graze where it has none, and a fault
/// among the windows is a kernel fault ([`set_aside_unless`]).
///
/// **Only what may lie on the leg counts against it.** What the edge is
/// read across cuts the surface in the leg's circle and others, and an edge
/// that touches or ends on another of them is nowhere near the leg. So a
/// window with a reading in band, a tangency or a crease in it is no
/// meeting where all of it is decided off the leg's own section, or past
/// the leg's end (a first leg ends at its corner short of a vertex every
/// edge's root lies in band of); and a touch decided off the pair is none
/// ([`Met::Touch`]). One on the leg, or not decided off it, is unread where
/// it stands: a closer crossing answers past it.
///
/// A window's root past the leg's end, or at an open one, is dropped
/// before its section is asked, every point of the window alike: an open
/// end is where the leg stops on its surface's
/// axis (a sheet's or a cone's apex), and there no curve of the section is
/// told from another, so asking first would graze a path its end already
/// settles. A root the section cannot tell anywhere short of the end
/// grazes.
///
/// # Errors
///
/// A reading in band, a component in band, a touch, a tangency, or a section
/// left open over a meeting's reach ([`in_band`]) sets the path aside as an
/// [`UnreadMeeting`], but where it stands off the leg; a
/// limit of the ring composite's, a crossing it held with no
/// reach it could bound among them, blocks it on the edge
/// ([`RayFault::Blocked`]). A meeting the section reads on its bound at
/// both bounds of its reach is unsided, and grazes. No landing is read
/// off a refusal.
///
/// An edge decided clear of the leg ([`Leg::clear_of`]) has no landing and
/// no unread meeting, and is asked nothing more.
pub(crate) fn meetings<T: geom_brep::ScalarLanes, D: Legs<T>>(
    door: &D,
    edge: &RegionEdge<T>,
    leg: &Leg<T, D::Course>,
    met: &mut PathMet<T::Value>,
    band: Band,
) -> Result<LegReading<T>, Fault> {
    use geom_brep::curve_face::CrossWhy;
    use geom_brep::curve_pair::MeetFault;
    use geom_brep::curve_pair::on_surface::{MeetSide, OnEdge};
    use geom_brep::roots::Unsettled;
    if leg.clear_of(edge, D::COMPONENT, band) {
        return Ok((Vec::new(), Vec::new()));
    }
    let curve = leg.course.curve();
    let on_leg = |section, y: Point3<T>, reach: Option<T>| -> Result<bool, Fault> {
        on_section(
            curve
                .section_side_as(section, y, reach.map(Reach::of), D::COMPONENT, band)
                .map_err(in_band)?,
        )
    };
    // A point decided past the leg's end, or at an open one, before its
    // section is asked: where the leg stops (a sheet's or a cone's apex)
    // no curve of the section is told from another.
    let values = leg.values();
    let off_leg = |y, reach| off_leg(&values, y, reach, D::AT, band);
    // An edge in the surface it is read across, the leg's plane or the one
    // square to the face along it: run along where it lies on the leg's
    // own curve, read at its middle.
    let in_plane = |section| -> Result<LegReading<T>, Fault> {
        if on_leg(section, edge.at(geom::mid_param(edge.t0, edge.t1)), None)? {
            leg.along(edge, D::AT, band)?;
        }
        Ok((Vec::new(), Vec::new()))
    };
    let on = OnSurface::edge(door.charted().key(), &edge.carrier, (edge.t0, edge.t1));
    // The leg's whole course: where it ends is the path's reading alone
    // ([`Leg::place`]).
    let span = || leg.course.span();
    let mut unread = Vec::new();
    let meetings = match met.held(|| on.meet(&curve, span, D::COMPONENT, band)) {
        Ok(Met::InPlane(section)) => return in_plane(section),
        // A touch not decided off the pair is a graze where it stands: a
        // closer crossing answers past it.
        Ok(Met::Touch(touch)) => {
            let at = touch.at.into_parts();
            if !off_leg(at.0, at.1) {
                let fault = match touch.side {
                    MeetSide::Own | MeetSide::Shared => RayFault::Graze,
                    MeetSide::Unread(why) => in_band(why),
                };
                unread.push(UnreadMeeting { at, fault });
            }
            return Ok((Vec::new(), unread));
        }
        Ok(Met::Meets(meetings)) => meetings,
        Err(MeetRefusal::Windows {
            across,
            found,
            windows,
            open_end: _,
        }) => {
            set_aside_unless(&windows, |w| match (&across, w.why) {
                // A reading in band, of an edge's end or of a touch, or a
                // tangency or a crease the reading did not resolve: no
                // meeting where it is off the leg's own section of what the
                // edge is read across, or off the leg, at every point it
                // could stand at, and otherwise one the path places and
                // does not read.
                // The window holds them all (the ring composite's at an
                // end it could not place is the end's run, past the band's
                // escalation into the edge), so it is read with a reach that covers it,
                // never at its middle alone. Where it lies along the leg is
                // where the edge's foot may be, which what the surface
                // leaves of the edge's stand moves.
                (
                    Some(square),
                    CrossWhy::Method {
                        fault:
                            MeetFault::Escalated(_)
                            | MeetFault::Touch(_)
                            | MeetFault::Unsettled(Unsettled::Tangency | Unsettled::Crease),
                        ..
                    }
                    | CrossWhy::End { .. },
                ) => {
                    let (y, reach) = window_middle(edge, w.window);
                    let mid = geom::mid_param(w.window.0, w.window.1);
                    let run = edge.carrier.deriv(mid).map(T::without_tangent);
                    let middle = y.map(T::without_tangent);
                    let foot = square.reach(middle, run, reach.without_tangent());
                    let at = (middle, Some(MeetingReach::Space(foot)));
                    if !off_leg(at.0, at.1) {
                        let fault = match on_leg(square.section(), y, Some(reach)) {
                            Ok(false) => return Ok(true),
                            Ok(true) => match w.why {
                                CrossWhy::End { diag, .. }
                                | CrossWhy::Method {
                                    fault: MeetFault::Escalated(diag) | MeetFault::Touch(diag),
                                    ..
                                } => in_band(diag),
                                _ => RayFault::Graze,
                            },
                            Err(fault) => fault,
                        };
                        unread.push(UnreadMeeting { at, fault });
                    }
                    Ok(true)
                }
                // A crossing the kernel could not place along the edge for
                // every point it could stand at: no reading of it carries a
                // margin, and another path may miss the edge there.
                (
                    _,
                    CrossWhy::Method {
                        fault: MeetFault::Unsettled(Unsettled::Reach),
                        ..
                    },
                ) => Err(RayFault::Blocked(RegionRefusal::CrossingUnread {
                    r#loop: edge.r#loop,
                    edge: edge.edge,
                })),
                // The ring composite's limits (a piece at the floor, a
                // budget run out, a located crossing off the surface, a
                // form it cannot build or ends whose sides its count
                // contradicts) block the path on the edge: no other path
                // reads the edge better. A tangency or a crease grazes
                // and a meeting in band sets the path aside on its margin,
                // below.
                (
                    _,
                    CrossWhy::Method {
                        door: geom_brep::curve_face::Door::SplineComposite,
                        fault:
                            fault @ (MeetFault::Unsupported { .. }
                            | MeetFault::SurfaceUnread { .. }
                            | MeetFault::Unsettled(_)),
                    },
                ) if !matches!(
                    fault,
                    MeetFault::Unsettled(Unsettled::Tangency | Unsettled::Crease)
                ) =>
                {
                    Err(RayFault::Blocked(edge.uncrossable(SPLINE_ARC)))
                }
                _ => Ok(false),
            })?;
            found
        }
        Err(MeetRefusal::Place(diag) | MeetRefusal::Grazes(diag)) => return Err(in_band(diag)),
        // The leg is all but a point, or enclosed too loosely to build a
        // surface square to the face along it, as over a box a leg of any
        // size may be. The refusal hands on no margin, so the path grazes.
        Err(MeetRefusal::NoSquare) => return Err(RayFault::Graze),
        Err(MeetRefusal::Unsolved) => unreachable!(
            "a leg is a line or a circle, its crossing of an edge's plane is solved, and a \
             meeting an end holds is on a span with ends"
        ),
        // A spiric edge off any torus: how far it stands off its surface
        // is not read, so no path reads it.
        Err(MeetRefusal::NoTorus) => {
            return Err(RayFault::Blocked(
                edge.uncrossable(UncrossableCarrier::Spiric),
            ));
        }
        Err(MeetRefusal::OffRecord { edge, curve }) => unreachable!(
            "a region door keys its edges and charts its legs from one record: the edge's \
             {edge:?}, the leg's {curve:?}"
        ),
    };
    let mut out = Vec::with_capacity(meetings.len());
    for m in meetings {
        // A root the section could not tell from its other curve
        // (an axis point), or read in band (one whose reach holds the axis
        // and a side of it), is no meeting where it stands off the leg for
        // every point within its reach. Anywhere else the path places it
        // and does not read it: the first grazes and the second is in band.
        let fault = match m.side {
            MeetSide::Own => None,
            MeetSide::Shared => Some(RayFault::Graze),
            MeetSide::Unread(why) => Some(in_band(why)),
        };
        if let Some(fault) = fault {
            let at = m.at.into_parts();
            if !off_leg(at.0, at.1) {
                unread.push(UnreadMeeting { at, fault });
            }
            continue;
        }
        let (t, sideless) = match m.on_edge {
            OnEdge::Inside { t } => (t, false),
            OnEdge::End(geom_brep::curve_pair::SpanEnd::Start) => (edge.t0.without_tangent(), true),
            OnEdge::End(geom_brep::curve_pair::SpanEnd::Stop) => (edge.t1.without_tangent(), true),
        };
        out.push((m.at, t, sideless));
    }
    Ok((out, unread))
}

/// [`meetings`]'s landings, or the first unread meeting's fault: one edge
/// alone, where nothing closer can pass over it. The edge is crossed
/// whatever its cover shows: a row's edge may stand off its surface, where
/// a cover clears it of every leg.
#[cfg(test)]
pub(crate) fn landings<T: geom_brep::ScalarLanes, D: Legs<T>>(
    door: &D,
    edge: &RegionEdge<T>,
    leg: &Leg<T, D::Course>,
    band: Band,
) -> Result<Vec<Landing<T>>, Fault> {
    settled(|met| {
        let (landings, unread) = meetings(door, &uncovered(edge), leg, met, band)?;
        match unread.into_iter().next() {
            Some(unread) => Err(unread.fault),
            None => Ok(landings),
        }
    })
}

/// Asks each of `points`, which `contains` places alone, beside each other
/// one of them, and that it answers as it does alone. How many of the pairs
/// the joined path ([`Path::Joined`]) itself read.
#[cfg(test)]
pub(crate) fn joined_as_alone<D: Paths<f64>>(
    what: &str,
    (door, points): (&D, &[Point3<f64>]),
    contains: impl Fn(Point3<f64>, &[Placed<f64>]) -> Result<Option<bool>, RegionRefusal>,
    band: Band,
) -> usize {
    let place = |&at: &Point3<f64>| {
        let got = contains(at, &[]);
        assert!(matches!(got, Ok(Some(_))), "{what}: {at:?} alone: {got:?}");
        let side = Strict::of_inside(got == Ok(Some(true)));
        Placed { at, side }
    };
    let alone: Vec<_> = points.iter().map(place).collect();
    let mut joined = 0;
    for own in &alone {
        for &placed in &alone {
            let beside = contains(own.at, &[placed]);
            let want = Ok(Some(own.side == Strict::In));
            assert_eq!(beside, want, "{what}: {:?} beside {:?}", own.at, placed.at);
            let foot = QueryFoot::read(door.charted().surface(), own.at, band);
            joined += usize::from(read_path(door, foot, Path::Joined(placed), band).is_ok());
        }
    }
    joined
}

/// `edge` with no cover to read, which every leg is crossed with.
#[cfg(test)]
pub(crate) fn uncovered<T: Decide>(edge: &RegionEdge<T>) -> RegionEdge<T> {
    RegionEdge {
        covered: None.into(),
        ..edge.clone()
    }
}

/// **Whether an edge stands past the band on one side of a leg's plane,
/// all along the leg**: then the two do not cross. `false` where that is
/// not decided. The edge is a line and the leg straight, so along the edge
/// both its offset from the plane and its place along the leg are affine,
/// and each is given at the edge's two ends; the leg runs from `0` to
/// `end`, or without one.
///
/// Both ends past the band on one side say it of the whole edge, and an
/// edge square to the leg, all of it at one place, is read by that alone.
/// Else its stretch beside the leg, from the leg's start to its end and the
/// band past each, is one piece, and the offset is least and greatest at
/// that piece's two ends. An edge that lies off the leg altogether has no
/// such stretch, and its nearer end is read for it: it does not cross the
/// leg, so either answer is true. At `Interval` each cut is an enclosure,
/// and the offset is read over all of it, so the stretch is taken from
/// outside.
///
/// Either definite sign of an offset is used, and a zero says nothing here, so
/// at `Sym` no proof of one is asked ([`Margin::zero_as_read`]).
fn one_side_along<N: geom_core::Names, T: Decide>(
    offset: [T; 2],
    place: [T; 2],
    end: Option<T>,
    row: N,
    band: Band,
) -> bool {
    // from_f64: owed(from-f64-sites-the-split-left-on-the-bare-door) — a band: its top, the
    // length the reading allows past each end of the leg
    let past = T::from_f64(band.escalate());
    let far = end.unwrap_or(place[0].max(place[1])) + past;
    let side = |offset| decide(row, Margin::of(offset).zero_as_read(), band);
    let one_side = |[a, b]: [T; 2]| {
        let first = side(a)?;
        Ok::<_, N::Escalation>(first != Sign::Zero && side(b)? == first)
    };
    // The offset where the edge is at `place`, or at its end nearer there.
    let at = |s: T| {
        let f = (s - place[0]) / (place[1] - place[0]);
        offset[0] + (offset[1] - offset[0]) * f.max(T::zero()).min(T::one())
    };
    decided_clear(|| {
        matches!(one_side(offset), Ok(true))
            || matches!(one_side([T::zero() - past, far].map(at)), Ok(true))
    })
}

/// **What `clear` decides of an edge beside a leg, its undecided readings
/// superseded** ([`Course::clear_of`]).
///
/// What is undecided here decides nothing: the pair is then read by its
/// crossing, which answers it, a graze included, or refuses on its own
/// margin. So the escalations are superseded, and what was decided stays on
/// every record, `Sym`'s included. `k_stats::trial` is for a run whose
/// decisions are nobody's, and would drop an answer's own.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, superseded: the crossing reading past an edge not decided clear"
)]
fn decided_clear(clear: impl FnOnce() -> bool) -> bool {
    geom_core::k_stats::sealed(clear).superseded()
}

/// **Whether an edge `apart` metres or farther from a leg is decided clear of
/// it**: past twice the band. The distance is the margin, and the band is
/// padded by its own top ([`Band::padded`]), so the margin scales with the
/// model.
///
/// **Why twice.** An edge stands at most the band off the surface, so its
/// foot, which bounds the face, may lie that much nearer the leg than the
/// edge does. And a leg slips through a corner only where the next edge is
/// decided past it, its end more than the band to the other side. Two ends
/// at one vertex are at most twice the band apart, so this edge's end would
/// stand less than the band to its own side, and it is at most the band off
/// the surface: less than twice the band from the leg, and whatever bounds
/// its distance from below says so. No such edge is called clear.
///
/// **What it assumes** is of the edges: every edge of the region stands at
/// most the band's top off its surface, with its ends at most that far from
/// their vertices. Two suppliers give it: for a body built at the run's band,
/// that band; and for the finer one of `cell_region::placement_band`, the
/// edges' certified errors (`EdgeErrors::of` there), the greatest of which is
/// its top. Crossing an edge assumes nothing of the kind, since it reads the
/// edge's foot. So at a band finer than an edge's stand, an edge that bounds
/// the face can be cleared of a leg that crosses its foot, and the side read
/// is wrong
/// (`work/inside/the-solid-doors-take-a-band-beside-the-tolerance-it-comes-from.md`).
///
/// **`apart` bounds the distance from below**, and its positive sign alone is
/// used, so it is decided as a bound ([`Margin::hull_bound`]): at `Sym` no
/// reading of it asks for a proof. A floor that reads zero says nothing, and
/// costs the crossing it would have saved and no more, where the proof of
/// that zero expands a hull's maxima and roots to show only that. What it
/// risks: over a box a bound may stay undecided where a proof would decide,
/// and the leaf is then refused as parted
/// (`work/sect/a-clearance-bound-over-a-box-may-refuse-a-leaf-that-a-proof-would-certify.md`).
///
/// **Which edges are passed over is on no record.** Every edge is asked under
/// one name, so the signs do not say which one was shown clear. They need not:
/// a path is an attempt of [`ray_walk::walk`], whose record is the side it
/// answers and none of its readings, and that side is decided at every member
/// whichever edges the path crossed to it.
fn past_twice_the_band<N: geom_core::Names, V: Decide>(apart: V, row: N, band: Band) -> bool {
    let Ok(padded) = band.padded(band.escalate()) else {
        return false;
    };
    let apart = Margin::of(apart).hull_bound();
    decided_clear(|| matches!(decide(row, apart, padded), Ok(Sign::Positive)))
}

/// **Whether a point, every point within `reach` of it alike, is decided
/// off the leg** ([`Leg::place`]): behind its start, past its end, or at
/// an open end. A reading that does not decide it, a straddle included,
/// is not off the leg.
fn off_leg<N: geom_core::decision::Names, V: Decide>(
    values: &Leg<V, Places<V>>,
    y: Point3<V>,
    reach: Option<MeetingReach<V>>,
    at: N,
    band: Band,
) -> bool {
    matches!(values.place(y, reach, at, band), Ok(None))
}

/// **A window's middle on the edge, and its reach**: an upper bound on
/// the edge's length from the middle to either end of the window
/// ([`geom::carrier_speed::length_hi`]), so every point of the window is
/// within it, however far the window runs along the edge.
fn window_middle<T: Decide>(edge: &RegionEdge<T>, (t0, t1): (T, T)) -> (Point3<T>, T) {
    let mid = geom::mid_param(t0, t1);
    let length = |a, b| geom::carrier_speed::length_hi(&edge.carrier, a, b);
    (edge.at(mid), length(t0, mid).max(length(mid, t1)))
}

/// **A crossing reading's windows, as a path's fault**: a fault among
/// them is a kernel fault and panics, whatever else stands; otherwise
/// every window `skip` passes is no meeting, and the first other sets the
/// path aside on its margin, or as a graze where it has none.
///
/// # Errors
///
/// The first window `skip` does not pass; `skip`'s own refusal.
///
/// # Panics
///
/// On a window that is a fault ([`geom_brep::curve_face::CrossWhy::fault`]).
fn set_aside_unless<T: Decide>(
    windows: &[geom_brep::curve_face::Undecided<T, geom_brep::curve_face::CrossWhy>],
    mut skip: impl FnMut(
        &geom_brep::curve_face::Undecided<T, geom_brep::curve_face::CrossWhy>,
    ) -> Result<bool, Fault>,
) -> Result<(), Fault> {
    if let Some(fault) = windows.iter().find_map(|w| w.why.fault()) {
        unreachable!("a region door's crossing reading is a kernel fault: {fault}");
    }
    for w in windows {
        if !skip(w)? {
            return Err(w.why.diag().map_or(RayFault::Graze, in_band));
        }
    }
    Ok(())
}

/// Whether a root lies on the leg's own section of the plane or surface it
/// is read on ([`SurfaceCurve::section_side_as`]): one the reading cannot
/// tell from another curve of it grazes.
fn on_section(section: Sign) -> Result<bool, Fault> {
    match section {
        Sign::Positive => Ok(true),
        Sign::Negative => Ok(false),
        Sign::Zero => Err(RayFault::Graze),
    }
}

/// **A leg's curve on the door's surface**: the arm builds it from the
/// surface record and a foot's chart coordinates, and a door asks only
/// for the families its surface has. A circle family's member through a
/// point on its own axis (a cone's apex, a sphere's pole) is a point, so
/// that path gives no ray (`Unread`); one the band leaves open is in band
/// about this path alone.
pub(crate) fn built<T: Decide>(
    curve: Result<SurfaceCurve<T>, FamilyRefusal>,
) -> Result<SurfaceCurve<T>, Fault> {
    match curve {
        Ok(curve) => Ok(curve),
        // A point circle, one with no plane (a normal with no direction,
        // a seam not finite), or one whose radius is past the range: the
        // path gives no ray.
        Err(
            FamilyRefusal::PointCircle { .. }
            | FamilyRefusal::NoFrame { .. }
            | FamilyRefusal::Size { .. },
        ) => Err(RayFault::Unread),
        Err(FamilyRefusal::Escalated { diag, .. }) => Err(in_band(diag)),
        Err(FamilyRefusal::NoSuchFamily(refused)) => {
            unreachable!("a region door builds only its surface's families: {refused:?}")
        }
    }
}

/// One boundary edge of a region over its certified span `[t0, t1]`,
/// on its certified carrier, of a kind its door admits ([`boundary`]).
#[derive(Clone, Debug)]
pub(crate) struct RegionEdge<T: geom_core::Real> {
    pub(crate) edge: EdgeKey,
    /// The loop the edge bounds.
    pub(crate) r#loop: LoopKey,
    /// The surface cycle the edge is on, its index in
    /// [`crate::surface_boundary::surface_cycles`]'s order.
    pub(crate) cycle: usize,
    pub(crate) carrier: geom::Curve3<T>,
    pub(crate) t0: T,
    pub(crate) t1: T,
    /// The turn of `[t0, t1]` on a periodic carrier, as the edge's mint
    /// decided it ([`geom_brep::SpanTurn`]), the interval and extent a conic
    /// reading reads; `None` on a line or a spline.
    pub(crate) turn: Option<geom_brep::SpanTurn<T>>,
    /// Whether the loop runs `t0 → t1` (its `he_plus`).
    pub(crate) forward: bool,
    /// Whether the edge is one of a slit's two edges ([`mark_slits`]):
    /// the face lies on both sides of the pair, so it bounds no area and
    /// a path crosses it without leaving the face. Read by the boundary
    /// pre-pass, never offered as a crossing. Marked by [`boundary`]; a
    /// region built by hand from edges marks its own.
    pub(crate) slit: bool,
    /// The region the edge can occupy, read once ([`RegionEdge::span_cover`]).
    pub(crate) covered: OnceLock<Option<geom::cover::Cover<T::Value>>>,
}

impl<T: Decide> RegionEdge<T> {
    /// The refusal of a reading that cannot cross this edge on its
    /// `carrier`.
    pub(crate) fn uncrossable(&self, carrier: UncrossableCarrier) -> RegionRefusal {
        RegionRefusal::Unreadable(Uncrossable {
            r#loop: self.r#loop,
            edge: self.edge,
            carrier,
        })
    }

    /// **The region the edge can occupy**, its carrier's cover over its span
    /// ([`crate::cover::arc_cover`]) on the value channel, where a path is
    /// read: the carrier is what a crossing reads, so the cover is of it
    /// and not of the vertices. `None` where the carrier has none.
    fn span_cover(&self) -> Option<&geom::cover::Cover<T::Value>> {
        let read = || {
            let span = (self.t0.without_tangent(), self.t1.without_tangent());
            // cover-reader: prunes — an edge the cover says is clear of a leg is not crossed with it, so a bigger cover leaves more edges to the crossing and gives no answer another side; one with no cover is crossed
            crate::cover::arc_cover(&*self.carrier.value_view(), span).ok()
        };
        self.covered.get_or_init(read).as_ref()
    }

    pub(crate) fn at(&self, t: T) -> Point3<T> {
        self.carrier.eval(t)
    }

    /// The loop's unit traversal direction at `t`.
    pub(crate) fn traversal(&self, t: T) -> Vec3<T> {
        traversal(&self.carrier, self.forward, t)
    }

    /// [`Self::traversal`] on the value channel.
    pub(crate) fn traversal_value(&self, t: T::Value) -> Vec3<T::Value> {
        traversal(&self.carrier.value_view(), self.forward, t)
    }
}

/// The unit direction `carrier` is traversed at `t`, along its
/// parameter where `forward`.
fn traversal<T: Decide>(carrier: &geom::Curve3<T>, forward: bool, t: T) -> Vec3<T> {
    let d = carrier.deriv(t).normalize();
    if forward { d } else { -d }
}

/// **`face`'s boundary**: its surface boundary
/// ([`crate::surface_boundary::surface_cycles`]), each edge on its
/// certified carrier, cycle by cycle in walk order, each edge naming its
/// cycle ([`RegionEdge::cycle`]). An edge the face lies on both sides of
/// (a seam, a wrap edge, a spur) is no boundary of it and the walk turns
/// through it; none for a face that covers its surface. A slit's two
/// edges are kept, marked ([`mark_slits`]), for the boundary pre-pass.
/// `None` where a
/// carrier's kind of any edge of its loops is not one of `admits`, or
/// where such an edge has no certified curve and is no placeholder
/// ([`crate::null::is_placeholder`]): that is a gap in the boundary no
/// reading may step over. A placeholder in a loop with extent is left
/// out; a loop of them alone is a point loop
/// ([`crate::FaceView::area_loops`]).
///
/// # Errors
///
/// [`PointInSolidError::CorruptFace`] for a key that does not resolve or
/// a surface boundary that does not walk; a face with no outline as
/// [`crate::NoOutline`] reads it ([`crate::solid_contain::no_outline`]).
///
/// # Panics
///
/// Where a boundary edge's curve does not resolve (D2 row 4): a torn
/// curve is not null scaffolding. The links hold at rest and, on the
/// reduction's working copies, by [`crate::live::OPERATORS_KEEP_LINKS`].
///
/// It is read as `A` takes the body.
pub(crate) fn boundary<A: ReadAs<T, At: Decide>, T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    admits: &[geom::CurveKind],
) -> Result<Option<Vec<RegionEdge<A::At>>>, PointInSolidError> {
    let corrupt = || PointInSolidError::CorruptFace { face };
    let f = body.face(face).ok_or_else(corrupt)?;
    let area = f.area_loops().map_err(crate::solid_contain::no_outline)?;
    let mut null = Vec::new();
    for (lp, _) in area.cycles() {
        for crate::live::EdgeMember { edge, .. } in lp.cycle_loop().edges() {
            let edge_key = edge.key();
            let Some(curve) = edge.certified() else {
                if crate::null::is_placeholder(body, edge_key) {
                    null.push(edge_key);
                    continue;
                }
                return Ok(None);
            };
            if !admits.contains(&curve.carrier().kind()) {
                return Ok(None);
            }
        }
    }
    let cycles = crate::surface_boundary::surface_cycles(body, face).map_err(|_| corrupt())?;
    let mut edges = Vec::new();
    for (cycle, members) in cycles.iter().enumerate() {
        for &he in members {
            let h = body.get_half_edge(he).ok_or_else(corrupt)?;
            if null.contains(&h.edge) {
                continue;
            }
            let edge = body.linked_edge(h.edge, crate::entity::EntityId::HalfEdge(he), "edge");
            let Some(curve) = edge.certified() else {
                unreachable!("every edge of the face's loops was read certified above")
            };
            let (t0, t1) = A::span(curve.params());
            edges.push(RegionEdge {
                edge: h.edge,
                r#loop: h.parent_loop,
                cycle,
                carrier: A::curve(curve.carrier()).into_owned(),
                t0,
                t1,
                turn: curve.turn().copied().map(A::turn),
                forward: he == edge.record().he_plus,
                slit: false,
                covered: OnceLock::new(),
            });
        }
    }
    mark_slits(&mut edges);
    Ok(Some(edges))
}

/// **Marks each slit's two edges** ([`RegionEdge::slit`]): two edges of
/// one surface cycle, one carrier and one span by content
/// ([`geom::Curve3::same_content_by`]), run opposite ways. The face lies
/// along `N × τ` of each, so on both sides of the pair: every path meets
/// the two at one point each time, one crossing leaving the face and the
/// other entering it, and the face's side is the same on either side of
/// the pair. Within one cycle, so a cut by cycles
/// ([`Region::keep_cycles`]) keeps or drops a pair whole.
///
/// Each value is compared on the value channel
/// ([`geom_core::Real::without_tangent`]), where a path's crossings are
/// placed and ordered: the same stated value
/// ([`geom_core::Real::same_value`]: one `f64`'s bits, one enclosure) or
/// one plain constant. So a dual pairs as its value part does. At `Sym`
/// no value is the same as another, so a slit is not paired there and
/// its tie grazes as any tie does
/// (`work/inside/a-slit-is-not-paired-at-the-symbolic-scalar.md`). Two
/// carriers not stated alike are not paired, whatever their loci.
pub(crate) fn mark_slits<T: Decide>(edges: &mut [RegionEdge<T>]) {
    let same = |a: T, b: T| {
        let (a, b) = (a.without_tangent(), b.without_tangent());
        use geom_core::spline::SpanLocate;
        geom_core::Real::same_value(a, b)
            || matches!((SpanLocate::plain_constant(a), SpanLocate::plain_constant(b)), (Some(x), Some(y)) if x == y)
    };
    let twins = |a: &RegionEdge<T>, b: &RegionEdge<T>| {
        a.cycle == b.cycle
            && a.forward != b.forward
            && same(a.t0, b.t0)
            && same(a.t1, b.t1)
            && a.carrier.same_content_by(&b.carrier, same)
    };
    for i in 0..edges.len() {
        if edges[i].slit {
            continue;
        }
        if let Some(j) =
            (i + 1..edges.len()).find(|&j| !edges[j].slit && twins(&edges[i], &edges[j]))
        {
            edges[i].slit = true;
            edges[j].slit = true;
        }
    }
}

/// Whether every edge of the boundary is a slit's ([`RegionEdge::slit`]),
/// an empty boundary included: the face then covers its surface less its
/// slits, and a point off them is in it.
pub(crate) fn slits_only<T: geom_core::Real>(edges: &[RegionEdge<T>]) -> bool {
    edges.iter().all(|e| e.slit)
}

/// Three points of every edge, in walk order, at [`TARGET_SHARES`] of
/// its span: the aimed paths' targets. A slit's points are kept, so the
/// schedule is the same with or without its slits marked.
pub(crate) fn targets<T: Decide>(edges: &[RegionEdge<T>]) -> impl Iterator<Item = Point3<T>> + '_ {
    edges.iter().flat_map(|edge| {
        TARGET_SHARES
            .into_iter()
            .map(|share| edge.at(edge.t0 + (edge.t1 - edge.t0) * T::lit(share)))
    })
}

/// **A trimmed curved face's region**, as the skeleton reads it: its
/// boundary and, per edge, the boundary reading on the edge's own
/// carrier.
pub(crate) trait Region<T: Decide> {
    /// The face's boundary ([`boundary`]).
    fn edges(&self) -> &[RegionEdge<T>];

    /// The face's boundary, to cut ([`Region::keep_cycles`]).
    fn edges_mut(&mut self) -> &mut Vec<RegionEdge<T>>;

    /// **The region the surface cycles `keep` bound alone**: the boundary
    /// less every edge of another cycle ([`RegionEdge::cycle`]), the one
    /// cut a reading of a face against some of its cycles takes
    /// ([`crate::contain::CycleSides`]).
    #[must_use]
    fn keep_cycles(mut self, keep: &[usize]) -> Self
    where
        Self: Sized,
    {
        self.edges_mut().retain(|e| keep.contains(&e.cycle));
        self
    }

    /// Whether `p` is on `edge`, or within the band of one of its ends,
    /// read on the edge's own carrier.
    ///
    /// # Errors
    ///
    /// In the band of the edge, or a reading that cannot place `p`.
    fn on_edge(
        &self,
        edge: &RegionEdge<T>,
        p: Point3<T>,
        band: Band,
    ) -> Result<bool, RegionRefusal>;

    /// **The boundary pre-pass**: whether `p` is on an edge, read edge by
    /// edge in walk order before any path. A crossing's place along a
    /// path is no measure of `p`'s distance from the edge it crosses, so
    /// the paths never answer it.
    ///
    /// Any edge holding `p` answers, whatever an earlier edge read
    /// ([`geom_core::ladder::climb_any`]). An edge read in band is kept by
    /// its standing ([`RegionRefusal::refusal`]), and refuses only where no
    /// edge holds `p`. The record holds the answer alone, under `question`.
    ///
    /// # Errors
    ///
    /// The kept refusal the ladder ranks first, or an edge's abort.
    fn on_boundary(
        &self,
        question: impl geom_core::decision::Names,
        p: Point3<T>,
        band: Band,
    ) -> Result<bool, RegionRefusal> {
        // any-climb: pin — an_edge_holding_the_point_answers_past_one_in_band
        geom_core::ladder::climb_any(
            question,
            self.edges(),
            |edge| self.on_edge(edge, p, band),
            RegionRefusal::refusal,
        )
    }
}

/// **Where points lie along a leg's course**: the line or circle it runs
/// along from its start at place `0`, places measured in metres along it.
pub(crate) trait Placing<T: Decide> {
    /// Where `y`, a point on the course, lies along it, on the row
    /// `at`: `Some(place)` ahead of the start, `None` behind it. The
    /// point is read alone, with no reach: its one production caller is
    /// [`Placing::reach`], for an edge's own ends; a crossing is placed
    /// with its reach ([`Leg::place`]).
    ///
    /// # Errors
    ///
    /// A crossing at the start grazes; an in-band one sets the path aside.
    fn place<N: geom_core::decision::Names>(
        &self,
        y: Point3<T>,
        at: N,
        band: Band,
    ) -> Result<Option<T>, Fault>;

    /// Where `y`, an end of an edge lying along the course, lies along
    /// it: as a crossing does ([`Placing::place`]), unless the course
    /// says otherwise.
    ///
    /// # Errors
    ///
    /// As [`Placing::place`]'s.
    fn reach<N: geom_core::decision::Names>(
        &self,
        y: Point3<T>,
        at: N,
        band: Band,
    ) -> Result<Option<T>, Fault> {
        self.place(y, at, band)
    }

    /// The unit direction of travel at `y`.
    fn heading(&self, y: Point3<T>) -> Vec3<T>;
}

/// **A leg's course** ([`Placing`]), as a curve on the door's surface.
pub(crate) trait Course<T: Decide>: Placing<T> {
    /// The course's places on the value channel ([`geom_core::Real::Value`]): a
    /// crossing a search proposed holds no `T`, and is placed along the
    /// leg there ([`meetings`]).
    fn values(&self) -> Places<T::Value>;

    /// The course as a curve on the door's surface: its carrier, its
    /// plane and its section of it ([`SurfaceCurve`]).
    fn curve(&self) -> SurfaceCurve<T>;

    /// The span of the course's carrier from a leg's start round its
    /// whole turn, whose start is no end of it
    /// ([`geom_brep::curve_pair::Span::endless`]): where a bounded leg
    /// ends is the path's own reading ([`Leg::place`]).
    fn span(&self) -> ((T, T), bool);

    /// **Whether `edge` is decided clear of the leg along the course to
    /// `end`** (without one, its whole run), on `row`: no point of it is on
    /// the leg or within the band of it, and on a round course within twice
    /// the band ([`past_twice_the_band`]). `false` where that is not decided,
    /// and for a course that has no such reading: the crossing is then read.
    fn clear_of<N: geom_core::Names>(
        &self,
        _edge: &RegionEdge<T>,
        _end: Option<T>,
        _row: N,
        _band: Band,
    ) -> bool {
        false
    }
}

/// Where a bounded leg stops: its place along the leg, the row a place
/// is read against it on, and whether the leg runs up to it and not onto
/// it (`open`): a cone's apex, where every generator meets and nothing
/// carries a side across, so a meeting there is no crossing of the leg.
/// A corner is closed: the path turns there.
#[derive(Clone, Copy, geom_core::MapScalar)]
pub(crate) struct End<T: geom_core::Real> {
    pub(crate) place: T,
    pub(crate) row: geom_core::Predicate,
    pub(crate) open: bool,
}

/// One leg of a path along its course `C`, ending at `end` where it is
/// bounded.
#[derive(Clone, Copy)]
pub(crate) struct Leg<T: geom_core::Real, C> {
    pub(crate) course: C,
    pub(crate) end: Option<End<T>>,
}

impl<T: Decide, C: Course<T>> Leg<T, C> {
    /// **Whether `edge` is decided clear of the leg**, on `row`: no point of
    /// it is on the leg or within the band of it. By its course's own closed
    /// form ([`Course::clear_of`]), or by the region the edge can occupy
    /// ([`RegionEdge::span_cover`]) standing farther from the leg than twice the
    /// band ([`Places::apart`], [`past_twice_the_band`]). `false` where
    /// neither decides it: the crossing is then read.
    pub(crate) fn clear_of<N: geom_core::Names>(
        &self,
        edge: &RegionEdge<T>,
        row: N,
        band: Band,
    ) -> bool {
        let end = self.end.map(|end| end.place);
        self.course.clear_of(edge, end, row, band)
            || edge.span_cover().is_some_and(|cover| {
                let end = end.map(T::without_tangent);
                past_twice_the_band(self.course.values().apart(cover, end), row, band)
            })
    }

    /// The leg on the value channel: its course by [`Course::values`]
    /// (a second type parameter, which the projection's derive refuses),
    /// its end by its projection.
    pub(crate) fn values(&self) -> Leg<T::Value, Places<T::Value>> {
        Leg {
            course: self.course.values(),
            end: self
                .end
                .map(|end| geom_core::scalar_map::MapScalar::projected(&end)),
        }
    }
}

impl<T: Decide, C: Placing<T>> Leg<T, C> {
    /// A leg running its whole course.
    pub(crate) fn whole(course: C) -> Self {
        Self { course, end: None }
    }

    /// Whether a place ahead of the start lies short of the leg's end,
    /// every place within `image` of `s` alike ([`Spread`]). A place at an
    /// open end is not on the leg ([`End::open`]).
    ///
    /// # Errors
    ///
    /// A place at a closed end grazes; an in-band one, or one whose
    /// image straddles the end, sets the path aside.
    fn short_of_end(&self, s: T, image: Option<T>, band: Band) -> Result<bool, Fault> {
        let Some(end) = self.end else {
            return Ok(true);
        };
        let image = image.map(Reach::of);
        let row = geom_core::Handed(end.row);
        let short = end.place - s;
        // At an open end `Zero` and `Negative` answer alike, off the leg.
        if end.open {
            return decide_whether_positive(row, Margin::of(short), image, band).map_err(in_band);
        }
        match decide_reaching_signed(row, short, image, band).map_err(in_band)? {
            Sign::Positive => Ok(true),
            Sign::Negative => Ok(false),
            Sign::Zero => Err(RayFault::Graze),
        }
    }

    /// **An edge lying along the leg's own course**: the leg runs along
    /// it if it reaches it, which grazes. A leg reaches every point of its
    /// course from its start to its end; neither end of the edge is the
    /// leg's start, which the boundary pre-pass placed off the edge.
    ///
    /// # Errors
    ///
    /// The leg reaching the edge grazes; an in-band reading sets the path
    /// aside.
    pub(crate) fn along<N: geom_core::decision::Names>(
        &self,
        edge: &RegionEdge<T>,
        at: N,
        band: Band,
    ) -> Result<(), Fault> {
        let mut behind = 0;
        let mut past = 0;
        for t in [edge.t0, edge.t1] {
            let Some(s) = self.course.reach(edge.at(t), at, band)? else {
                behind += 1;
                continue;
            };
            if self.short_of_end(s, None, band)? {
                return Err(RayFault::Graze);
            }
            past += 1;
        }
        if behind == 2 || past == 2 {
            Ok(())
        } else {
            Err(RayFault::Graze)
        }
    }
}

/// **Where along a leg a meeting could stand**: its point's place, and
/// the image of its reach on the course about it, every place within it
/// one the meeting could stand at (`None`: the place alone).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Spread<T> {
    pub(crate) place: T,
    pub(crate) image: Option<T>,
}

impl<T: Decide> Leg<T, Places<T>> {
    /// **Where the landing at `y`, within `reach` of every point it could
    /// stand at, lies along the leg**, on the row `at`: its [`Spread`]
    /// ahead of the start and short of the end, `None` off the leg. The
    /// start and the end are each decided at both bounds of the spread
    /// ([`decide_reaching_signed`]).
    ///
    /// # Errors
    ///
    /// A graze or an in-band reading sets the path aside; so does a
    /// spread that straddles the start or the end ([`in_band`]).
    pub(crate) fn place<N: geom_core::decision::Names>(
        &self,
        y: Point3<T>,
        reach: Option<MeetingReach<T>>,
        at: N,
        band: Band,
    ) -> Result<Option<Spread<T>>, Fault> {
        let Some(spread) = self.course.spread(y, reach, at, band)? else {
            return Ok(None);
        };
        Ok(self
            .short_of_end(spread.place, spread.image, band)?
            .then_some(spread))
    }
}

/// **A region read along legs**: where a leg meets the boundary, and the
/// face's side there.
pub(crate) trait Legs<T: Decide>: Region<T> {
    type Course: Course<T> + Copy;

    /// The decisions this door's legs are read under.
    type Row: geom_core::Decision;

    /// The row a crossing's place along a leg is read on.
    const AT: Self::Row;

    /// The rows the closest crossing is read under: `(order, cross)`.
    const SIDE_ROWS: (Self::Row, Self::Row);
    /// The walk's question ([`ray_walk::walk`]): whether a point off the
    /// boundary is in the face.
    const READ: Self::Row;

    /// The row that says which curve of a leg's plane, or of the surface
    /// square to the face along the leg, a root lies on
    /// ([`Section`](geom_brep::curve_pair::on_surface::Section)), and an
    /// edge's offset from the plane: anywhere on an edge parallel to it,
    /// and beside a ruling leg a line edge's at its two ends and at the two
    /// ends of its stretch along the leg; and a circle edge's distance from a
    /// round leg, on the band padded by its own top ([`Course::clear_of`]).
    const COMPONENT: Self::Row;

    /// The lever of the closest crossing's sine.
    fn lever(&self) -> T;

    /// The face's surface record, its key and surface: every leg is
    /// charted on it ([`SurfaceCurve`]), every edge keyed by it
    /// ([`OnSurface::edge`]), and a query's foot read in its chart
    /// ([`QueryFoot`]).
    fn charted(&self) -> &Charted<T>;

    /// The face's unit outward normal at `y`.
    fn outward(&self, y: Point3<T>) -> Vec3<T>;

    /// [`Legs::outward`] on the value channel, read the same way on the
    /// face's data without its tangent.
    fn outward_value(&self, y: Point3<T::Value>) -> Vec3<T::Value>;
}

/// **A surface's two families of legs** ([`Paths`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LegFamily {
    /// Its circles about the axis.
    Parallels,
    /// The curves that cross them: meridians, rulings, or the great circles
    /// through a sphere's query.
    Crossing,
}

/// **A point whose side of a region's boundary an earlier reading of the
/// same region answered**: a point off the boundary, and its side.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Placed<T: geom_core::Real> {
    pub(crate) at: Point3<T>,
    pub(crate) side: Strict,
}

/// A path to read: a leg from `p`, or two through a corner.
#[derive(Clone, Copy)]
pub(crate) enum Path<T: geom_core::Real> {
    /// To a point already placed, by the crossing family's leg to a corner
    /// and the parallel through both: `p` is on that point's side where
    /// the parallel passes the point ([`Places::passes`]: a cone's corner is
    /// on `p`'s nappe, wherever the point is) and every edge is decided clear
    /// of both legs ([`Leg::clear_of`]), and the path reads nothing
    /// otherwise. No edge is crossed for it. Which points are placed decides
    /// which path answers, so whether `p` is answered or refused, and what a
    /// refusal names, can depend on them; the side of an answer does not.
    Joined(Placed<T>),
    /// `p`'s leg of the `family`, run `forward` or back.
    Single { family: LegFamily, forward: bool },
    /// A first leg from `p`, of the family `first`, to a corner, then the
    /// other family's leg through the corner, which passes `target`.
    Aimed {
        target: Point3<T>,
        first: LegFamily,
        first_forward: bool,
        then_forward: bool,
    },
}

/// **A region read along paths of legs**: a surface's two families of
/// curves through a point, its parallels and one other.
pub(crate) trait Paths<T: Decide>: Legs<T> {
    /// The families in the order `p`'s own legs are read in: the one an
    /// edge is read across at the least cost first.
    fn families(&self) -> [LegFamily; 2] {
        [LegFamily::Parallels, LegFamily::Crossing]
    }

    /// `p`'s own leg of a family ([`Path::Single`]).
    ///
    /// # Errors
    ///
    /// A leg the door cannot frame sets the path aside.
    fn single(
        &self,
        p: QueryFoot<T>,
        family: LegFamily,
        forward: bool,
        band: Band,
    ) -> Result<Leg<T, Self::Course>, Fault>;

    /// An aimed path's legs ([`Path::Aimed`]): the first, whose end is
    /// its corner, where the second starts; and the second, built only
    /// where the first leg leaves the path undecided.
    ///
    /// # Errors
    ///
    /// A leg the door cannot frame sets the path aside.
    #[allow(clippy::too_many_arguments)] // one path's spec, unpacked
    #[allow(clippy::type_complexity)] // the first course, its corner, the second leg
    fn aimed(
        &self,
        p: QueryFoot<T>,
        target: Point3<T>,
        first: LegFamily,
        first_forward: bool,
        then_forward: bool,
        band: Band,
    ) -> Result<
        (
            Self::Course,
            End<T>,
            impl FnOnce() -> Result<Leg<T, Self::Course>, Fault>,
        ),
        Fault,
    >;
}

/// **The path walk** ([`ray_walk::walk`]): the paths to the points already
/// `placed` ([`Path::Joined`]), then `p`'s own legs, a family at a time
/// ([`Paths::families`]), each forward and back, then, at every target
/// ([`targets`]), the aimed paths turning at a corner on either family
/// first, each with its legs run each way. Whether `p` is in the face: by
/// its closest crossing's side, or by a placed point's, which rests on the
/// reading that placed it.
///
/// # Errors
///
/// [`RegionRefusal::RayExhausted`] where no path settled, or the first
/// in-band one's refusal.
pub(crate) fn walk<T: geom_brep::ScalarLanes, D: Paths<T>>(
    door: &D,
    p: QueryFoot<T>,
    placed: &[Placed<T>],
    band: Band,
) -> Result<bool, RegionRefusal> {
    ray_walk::walk(
        D::READ,
        joined(placed).chain(schedule(door)),
        |path| read_path(door, p, path, band).map(Strict::of_inside),
        || RegionRefusal::RayExhausted,
    )
    .map(|side| side == Strict::In)
}

/// The paths to the points already `placed`, the latest first.
pub(crate) fn joined<T: Decide>(placed: &[Placed<T>]) -> impl Iterator<Item = Path<T>> + '_ {
    placed.iter().rev().copied().map(Path::Joined)
}

/// The paths [`walk`] tries past those, in order.
pub(crate) fn schedule<T: geom_brep::ScalarLanes, D: Paths<T>>(
    door: &D,
) -> impl Iterator<Item = Path<T>> + '_ {
    let both = [(true, true), (true, false), (false, true), (false, false)];
    let singles = door
        .families()
        .into_iter()
        .flat_map(|family| [true, false].map(|forward| Path::Single { family, forward }));
    let aimed = targets(door.edges()).flat_map(move |target| {
        [LegFamily::Parallels, LegFamily::Crossing]
            .into_iter()
            .flat_map(move |first| {
                both.map(move |(first_forward, then_forward)| Path::Aimed {
                    target,
                    first,
                    first_forward,
                    then_forward,
                })
            })
    });
    singles.chain(aimed)
}

/// One path from `p`: whether `p` is in the face.
pub(crate) fn read_path<T: geom_brep::ScalarLanes, D: Paths<T>>(
    door: &D,
    p: QueryFoot<T>,
    path: Path<T>,
    band: Band,
) -> Result<bool, Fault> {
    match path {
        Path::Joined(Placed { at, side }) => {
            // The parallel runs its whole circle, so it passes the point
            // whichever way it runs.
            let (course, corner, then) =
                door.aimed(p, at, LegFamily::Crossing, true, true, band)?;
            let clear = |leg: &Leg<T, D::Course>| {
                let mut edges = door.edges().iter().filter(|edge| !edge.slit);
                edges.all(|edge| leg.clear_of(edge, D::COMPONENT, band))
            };
            let first = Leg {
                course,
                end: Some(corner),
            };
            let then = then()?;
            let there = at.map(T::without_tangent);
            if then.course.values().passes(there, band) && clear(&first) && clear(&then) {
                Ok(side == Strict::In)
            } else {
                Err(RayFault::Unread)
            }
        }
        Path::Single { family, forward } => {
            read_leg(door, &door.single(p, family, forward, band)?, band)
        }
        Path::Aimed {
            target,
            first,
            first_forward,
            then_forward,
        } => {
            let (first, corner, then) =
                door.aimed(p, target, first, first_forward, then_forward, band)?;
            let first = Leg {
                course: first,
                end: Some(corner),
            };
            // A crossing before the corner is closer than any past it,
            // so the second leg is read only where the first meets
            // nothing, and its crossings are ordered among themselves by
            // their places along it.
            settled(|met| {
                if !offer(door, &first, met, band)? {
                    offer(door, &then()?, met, band)?;
                }
                side(door, met, band)
            })
        }
    }
}

/// A path of the one leg `leg`: whether its start is in the face.
pub(crate) fn read_leg<T: geom_brep::ScalarLanes, D: Legs<T>>(
    door: &D,
    leg: &Leg<T, D::Course>,
    band: Band,
) -> Result<bool, Fault> {
    settled(|met| {
        offer(door, leg, met, band)?;
        side(door, met, band)
    })
}

/// A path's verdict at the closest of the crossings it met, which it takes. A
/// path meeting no edge lies wholly on one side. An unread meeting decided
/// farther than the closest crossing changes nothing the path reads.
fn side<T: Decide, D: Legs<T>>(
    door: &D,
    met: &mut PathMet<T::Value>,
    band: Band,
) -> Result<bool, Fault> {
    let along = core::mem::replace(&mut met.along, Along::new());
    side_at_closest_as(along, D::SIDE_ROWS, door.lever().without_tangent(), band)
}

/// **The crossing offer**: every crossing of `leg` with the boundary but
/// its slits ([`RegionEdge::slit`]), edge by edge, at its spread along the
/// leg ([`Leg::place`]). Each edge's landings are all read
/// ([`meetings`]) before any of them is placed. An unread meeting is offered
/// at its place with its fault. Whether one was offered.
fn offer<T: geom_brep::ScalarLanes, D: Legs<T>>(
    door: &D,
    leg: &Leg<T, D::Course>,
    met: &mut PathMet<T::Value>,
    band: Band,
) -> Result<bool, Fault> {
    let mut offered = false;
    // A path's crossings are placed and ordered on the value channel
    // ([`Landing`]).
    let values = leg.values();
    for edge in door.edges().iter().filter(|edge| !edge.slit) {
        let (landings, unread) = meetings(door, edge, leg, met, band)?;
        for UnreadMeeting {
            at: (y, reach),
            fault,
        } in unread
        {
            // Off the leg it is none ([`meetings`]); one whose place the start
            // does not decide is the path's own fault.
            let Ok(Some(spread)) = values.course.spread(y, reach, D::AT, band) else {
                return Err(fault);
            };
            met.along
                .push_reaching(spread.place, spread.image, Err(fault), false);
            offered = true;
        }
        for (at, t, sideless) in landings {
            let (y, reach) = at.into_parts();
            let Some(spread) = values.place(y, reach, D::AT, band)? else {
                continue;
            };
            // The heading and the face's side are read at the point and
            // the edge's parameter alone, and stand for the whole reach.
            // An edge read across the leg's plane, or the sphere square to
            // the face along it: the side's sign is the edge's side of that
            // surface, which stands along the face's normals on the leg, or
            // within one in 8 of them, and which the crossing's door proved
            // one-signed over its bracket. From the root to where the foot
            // crosses the edge does not turn along the leg
            // ([`geom_brep::curve_pair::on_surface::Square::reach`]).
            //
            // A leg read across the edge's plane: the sine at which the two
            // cross keeps its sign from the root to the edge's own crossing.
            // A parallel crosses a meridian square, and a Villarceau circle
            // at `r/R` wherever they meet. A spiric runs along a leg only
            // where the leg's height over the spiric's plane is extreme,
            // and the sine goes as the root of the depth under that. The
            // root is `d` deep, past the edge's stand `m`
            // ([`OnSurface::meet`]), and the edge's crossing `d + m < 2d`
            // at most, so the root's sine is `1/√2` of it or more.
            met.along.push_reaching(
                spread.place,
                spread.image,
                Ok(Hit {
                    heading: values.course.heading(y),
                    face_side: door.outward_value(y).cross(edge.traversal_value(t)),
                }),
                sideless,
            );
            offered = true;
        }
    }
    Ok(offered)
}

/// A leg round a circle of the door's surface ([`SurfaceCurve`]), from
/// its start at the circle's `θ = 0`, the foot it was built through,
/// along increasing `θ`, the circle's own parameter.
#[derive(Clone, Copy)]
pub(crate) struct Round<T: geom_core::Real> {
    curve: SurfaceCurve<T>,
    circle: geom::Circle<T>,
}

impl<T: Decide> Round<T> {
    /// **The leg round `curve`**, a circle the arm built on the door's
    /// surface from a foot ([`QueryFoot`]), starting at that foot.
    pub(crate) fn on(curve: SurfaceCurve<T>) -> Self {
        let Shape::Circle(circle) = curve.shape() else {
            unreachable!("a round leg runs on a circle")
        };
        Self { curve, circle }
    }

    /// The arc length from the start round to `y` ([`Places::Round`]).
    pub(crate) fn arc(&self, y: Point3<T>) -> T {
        arc(&self.circle, y)
    }
}

/// The angle round `circle` between the start and `y`, a point of the
/// circle, the shorter way, in `[0, π]` ([`between`]).
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn swept<T: Decide>(circle: &geom::Circle<T>, y: Point3<T>) -> T {
    let w = y - circle.frame().origin();
    between(w.normalize(), circle.u_ref())
}

/// The arc length from the start round `circle` to `y`, a point of the
/// circle, in `[0, 2π·radius)`: the shorter way where `y` lies ahead of
/// the start's diameter, the longer way where it lies behind.
fn arc<T: Decide>(circle: &geom::Circle<T>, y: Point3<T>) -> T {
    let s = swept(circle, y);
    let turn = geom::conic_period::<T>().length();
    circle.radius() * (T::zero() - ahead(circle, y)).select_le_zero(s, turn - s)
}

/// The height of `y` across the start's diameter of `circle`, positive
/// ahead of it: which way round from the start `y` lies.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn ahead<T: Decide>(circle: &geom::Circle<T>, y: Point3<T>) -> T {
    (y - circle.frame().origin()).dot(circle.v_ref())
}

/// The line through `circle`'s centre, square to its plane.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn axis_of<T: Decide>(circle: &geom::Circle<T>) -> geom::Line<T> {
    geom::Line {
        origin: circle.frame().origin(),
        dir: circle.frame().axis_unit(),
    }
}

/// **A course's places at any scalar** ([`Placing`]): round a circle
/// ([`Round`]) or along a line ([`Line`]), each read as its course reads
/// it. [`Course::values`] gives a course's on the value channel.
#[derive(Clone, Copy)]
pub(crate) enum Places<T: geom_core::Real> {
    /// Round a circle, places arc lengths in `[0, 2π·radius)`.
    Round(geom::Circle<T>),
    /// Along a line, places metres along its unit direction.
    Line(geom::Line<T>),
}

impl<T: Decide> Places<T> {
    /// `curve`'s circle or line, on the value channel.
    fn values_of(curve: &geom::Curve3<T>) -> Places<T::Value> {
        match &*curve.value_view() {
            geom::Curve3::Circle(circle) => Places::Round(*circle),
            geom::Curve3::Line(line) => Places::Line(*line),
            _ => unreachable!("a leg runs round a circle or along a line"),
        }
    }
}

impl<T: Decide> Places<T> {
    /// **Where `y`, a crossing on the course within `reach` of every
    /// point it could stand at (`None`: `y` alone), lies along it**, on the
    /// row `at`: its place and the reach's image on the course, each bound
    /// decided through one door ([`decide_reaching_signed`]).
    ///
    /// - Along a line the place is the height along it and the image is
    ///   the reach. Behind the start is off the course; at it, a graze.
    /// - Round a circle an arc of it is its own image. Of radius `R`, a
    ///   point within `a` in space of one on it is at
    ///   most `asin(a/R)` round from it, under `a/(R − a)`, so the image is
    ///   `R·a/(R − a)`. That needs `a` short of `R`: `R ± a` is the radius
    ///   read at the reach's two bounds, and where they do not both read
    ///   past the band the leg is a point at this band, which grazes as
    ///   its start does. The start is decided on the shorter way's arc,
    ///   `|R·swept|`, at both bounds of the image; it is never negative, so
    ///   a `Negative` there is only ever the lower bound's, beside a
    ///   `Positive`: the straddle. The way round, ahead of the start's
    ///   diameter or behind it, is decided with the reach too, the point's
    ///   height across that diameter moving by at most the reach, so a
    ///   point and its true place are on one side of the start's
    ///   antipode, where the image bounds them; a point alone takes its
    ///   side by its sign, as [`arc`] does. A point near the start within
    ///   its reach of that diameter thus comes back at the place `π·R`
    ///   with an image of nearly `π·R`: its spread is nearly the whole
    ///   turn, so whatever else is on the circle reads within it.
    ///
    /// # Errors
    ///
    /// A graze or an in-band reading sets the path aside; so does a
    /// spread that straddles the start ([`in_band`]).
    fn spread<N: geom_core::decision::Names>(
        &self,
        y: Point3<T>,
        reach: Option<MeetingReach<T>>,
        at: N,
        band: Band,
    ) -> Result<Option<Spread<T>>, Fault> {
        let decide = |value, reach: Option<T>| {
            decide_reaching_signed(at, value, reach.map(Reach::of), band).map_err(in_band)
        };
        match self {
            Self::Round(circle) => {
                let radius = circle.radius();
                let image = match reach {
                    None => None,
                    Some(MeetingReach::Arc(reach)) => Some(reach),
                    Some(MeetingReach::Space(reach)) => match decide(radius, Some(reach))? {
                        Sign::Positive => Some(radius * reach / (radius - reach)),
                        Sign::Zero | Sign::Negative => return Err(RayFault::Graze),
                    },
                };
                let s = swept(circle, y);
                match decide((radius * s).abs(), image)? {
                    Sign::Positive => {}
                    Sign::Zero | Sign::Negative => return Err(RayFault::Graze),
                }
                let (place, image) = match (reach, image) {
                    (Some(MeetingReach::Space(reach)), Some(image)) => {
                        // Within its reach of the start's diameter, a point
                        // and its true place may lie on two sides of the
                        // antipode: the spread is then the half turn,
                        // covering both ways round. Selected, not decided,
                        // as `arc` selects its way round.
                        let half = radius * geom::conic_period::<T>().length()
                            / T::lit(geom_core::lit!(2.0));
                        let across = ahead(circle, y).abs() - reach;
                        (
                            across.select_le_zero(half, arc(circle, y)),
                            Some(across.select_le_zero(image + (half - radius * s), image)),
                        )
                    }
                    _ => (arc(circle, y), image),
                };
                Ok(Some(Spread { place, image }))
            }
            Self::Line(line) => {
                let s = line.height(y);
                let reach = reach.map(MeetingReach::in_space);
                match decide(s, reach)? {
                    Sign::Positive => Ok(Some(Spread {
                        place: s,
                        image: reach,
                    })),
                    Sign::Negative => Ok(None),
                    Sign::Zero => Err(RayFault::Graze),
                }
            }
        }
    }
}

impl<T: geom::StoresFoot> Places<T> {
    /// **Whether the whole circle or line is decided to pass `y`**: `y` is
    /// on it ([`geom::Curve3::on_carrier`]). `false` where that is not
    /// decided, the reading superseded ([`decided_clear`]).
    fn passes(&self, y: Point3<T>, band: Band) -> bool {
        let carrier = match self {
            Self::Round(circle) => geom::Curve3::Circle(*circle),
            Self::Line(line) => geom::Curve3::Line(*line),
        };
        decided_clear(|| {
            let on = carrier.on_carrier(y, T::zero(), band);
            matches!(on, Ok(geom::OnCarrier::On { .. }))
        })
    }
}

impl<T: Decide> Places<T> {
    /// **How far the region `cover` stands from the leg along this course**,
    /// from below: from the whole circle, whatever `end` the leg has, or
    /// from the line, from the leg's start on and up to `end`.
    fn apart(&self, cover: &geom::cover::Cover<T>, end: Option<T>) -> T {
        use geom::cover::{Around, Core};
        match self {
            Self::Round(circle) => {
                let axis = axis_of(circle);
                let radius = circle.radius();
                cover.nearest_about(&Around::Circle(Core { axis, radius }))
            }
            Self::Line(line) => {
                let (from, to) = cover.range_along(line.origin, line.dir.get());
                let beside = cover.nearest_about(&Around::Line(*line));
                let past = beside.max(T::zero() - to);
                end.map_or(past, |end| past.max(from - end))
            }
        }
    }
}

impl<T: Decide> Placing<T> for Places<T> {
    /// [`Places::spread`]'s place, for `y` alone.
    fn place<N: geom_core::decision::Names>(
        &self,
        y: Point3<T>,
        at: N,
        band: Band,
    ) -> Result<Option<T>, Fault> {
        Ok(self.spread(y, None, at, band)?.map(|spread| spread.place))
    }

    /// Round a circle, read without a decision: a circle has no behind,
    /// so every point of it is ahead of the start. A leg round its whole
    /// circle runs along an edge on it wherever the edge lies. A bounded
    /// leg (a first leg to its corner, a sheet's meridian to its apex)
    /// decides each end of such an edge against its own end
    /// ([`Leg::short_of_end`]). An edge's end at the leg's start reads
    /// `0`, short of the end, so the leg grazes, or a whole turn, past it;
    /// both are true of an edge that ends at the start.
    fn reach<N: geom_core::decision::Names>(
        &self,
        y: Point3<T>,
        at: N,
        band: Band,
    ) -> Result<Option<T>, Fault> {
        match self {
            Self::Round(circle) => Ok(Some(arc(circle, y))),
            Self::Line(_) => self.place(y, at, band),
        }
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn heading(&self, y: Point3<T>) -> Vec3<T> {
        match self {
            Self::Round(circle) => circle.axis().cross(y - circle.frame().origin()).normalize(),
            Self::Line(line) => line.dir.get(),
        }
    }
}

/// Places round the circle ([`Places::Round`]).
impl<T: Decide> Placing<T> for Round<T> {
    fn place<N: geom_core::decision::Names>(
        &self,
        y: Point3<T>,
        at: N,
        band: Band,
    ) -> Result<Option<T>, Fault> {
        Places::Round(self.circle).place(y, at, band)
    }

    fn reach<N: geom_core::decision::Names>(
        &self,
        y: Point3<T>,
        at: N,
        band: Band,
    ) -> Result<Option<T>, Fault> {
        Places::Round(self.circle).reach(y, at, band)
    }

    fn heading(&self, y: Point3<T>) -> Vec3<T> {
        Places::Round(self.circle).heading(y)
    }
}

impl<T: Decide> Course<T> for Round<T> {
    fn values(&self) -> Places<T::Value> {
        Places::values_of(&geom::Curve3::Circle(self.circle))
    }

    fn curve(&self) -> SurfaceCurve<T> {
        self.curve
    }

    fn span(&self) -> ((T, T), bool) {
        ((T::zero(), geom::conic_period::<T>().length()), true)
    }

    /// A circle edge about the leg's own axis, by the distance between the
    /// two circles ([`circles_apart`]), whatever `end` the leg has: clear past
    /// twice the band ([`past_twice_the_band`]).
    ///
    /// A leg's plane cannot say it by a torus's top or bottom circle: there
    /// a parallel well off another lies in its plane to second order, and
    /// would be read as running along it.
    fn clear_of<N: geom_core::Names>(
        &self,
        edge: &RegionEdge<T>,
        _end: Option<T>,
        row: N,
        band: Band,
    ) -> bool {
        let geom::Curve3::Circle(edge) = &*edge.carrier.value_view() else {
            return false;
        };
        let Places::Round(leg) = self.values() else {
            unreachable!("a round leg's places are round")
        };
        past_twice_the_band(circles_apart(&leg, edge), row, band)
    }
}

/// **The distance between two circles, from below**, sharp where they share
/// an axis: every point of `b` is this far or farther from `a`. It says
/// nothing, by being negative, of circles about axes far apart.
///
/// Turn `b` onto `a`'s axis about its own centre, the shorter way, and slide
/// it square to that axis until the two share it. A point of it moves by at
/// most its radius times `2·sin(θ/2) ≤ √2·sin θ`, `θ ≤ π/2` the angle turned,
/// and then by how far its centre stood off the axis. Two circles about one
/// axis are as far apart as their radii and their heights together say. For
/// `√2` the reading has 3/2, over it and exact.
fn circles_apart<V: Decide>(a: &geom::Circle<V>, b: &geom::Circle<V>) -> V {
    let (about, other) = (axis_of(a), axis_of(b));
    let axis = about.dir.get();
    let between = other.origin - about.origin;
    let height = between.dot(axis);
    let aside = (between - axis * height).norm();
    let tilt = axis.cross(other.dir.get()).norm();
    let wider = b.radius() - a.radius();
    (wider.powi(2) + height.powi(2)).sqrt()
        - aside
        - V::lit(geom_core::lit!(1.5)) * b.radius() * tilt
}

/// A leg along a ruling of the door's surface ([`SurfaceCurve`]), from
/// the foot it was built at, places metres along its unit direction.
#[derive(Clone, Copy)]
pub(crate) struct Line<T: geom_core::Real> {
    curve: SurfaceCurve<T>,
    line: geom::Line<T>,
}

impl<T: Decide> Line<T> {
    /// **The leg along `curve`**, a ruling the arm built on the door's
    /// surface from a foot ([`QueryFoot`]), starting at that foot.
    pub(crate) fn on(curve: SurfaceCurve<T>) -> Self {
        let Shape::Line(line) = curve.shape() else {
            unreachable!("a line leg runs on a ruling")
        };
        Self { curve, line }
    }
}

/// Places along the line ([`Places::Line`]).
impl<T: Decide> Placing<T> for Line<T> {
    fn place<N: geom_core::decision::Names>(
        &self,
        y: Point3<T>,
        at: N,
        band: Band,
    ) -> Result<Option<T>, Fault> {
        Places::Line(self.line).place(y, at, band)
    }

    fn heading(&self, y: Point3<T>) -> Vec3<T> {
        Places::Line(self.line).heading(y)
    }
}

impl<T: Decide> Course<T> for Line<T> {
    fn values(&self) -> Places<T::Value> {
        Places::values_of(&geom::Curve3::Line(self.line))
    }

    fn curve(&self) -> SurfaceCurve<T> {
        self.curve
    }

    /// The direction table reads every edge across a ruling's plane
    /// ([`geom_brep::curve_pair::on_surface::direction`]): a ruling meets
    /// no spiric edge.
    fn span(&self) -> ((T, T), bool) {
        unreachable!("a ruling is read only across its own plane")
    }

    /// A line edge that stands on one side of the ruling's plane all along
    /// the leg ([`one_side_along`]), read of the edge as stored, a line
    /// within its error of a ruling. The run's origin lies in the plane.
    fn clear_of<N: geom_core::Names>(
        &self,
        edge: &RegionEdge<T>,
        end: Option<T>,
        row: N,
        band: Band,
    ) -> bool {
        if edge.carrier.as_line().is_none() {
            return false;
        }
        let (_, normal) = self.curve.plane();
        let ends = [edge.t0, edge.t1].map(|t| edge.at(t) - self.line.origin);
        let offset = ends.map(|w| w.dot(normal));
        let place = ends.map(|w| w.dot(self.line.dir.get()));
        one_side_along(offset, place, end, row, band)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod beside_rows {
    use geom_core::{Band, Decide, Interval, Real};

    use super::one_side_along;

    /// **An edge is beside a leg only where no point of it along the leg
    /// comes within the band of the leg's plane, or past it.** Each row is
    /// an edge's two offsets, its two places, the leg's end, the answer, and
    /// a wrong reading it is red under; `ε` is the band's top.
    fn beside<T: Decide>() {
        let e = 1e-9;
        let band = Band::new(0.5 * e, e).unwrap();
        let rows = [
            (
                "behind the leg, meeting its line far back",
                [10.0 * e, 0.0],
                [0.0, -1.0],
                None,
                true,
                "the leg's start not read",
            ),
            (
                "ahead, meeting it past the corner",
                [10.0 * e, 0.0],
                [0.0, 1.0],
                Some(0.5),
                true,
                "the leg's corner not read",
            ),
            (
                "ahead, within the band at the corner",
                [10.0 * e, 0.0],
                [0.0, 1.0],
                Some(0.95),
                false,
                "an offset read by its sign",
            ),
            (
                "ahead, meeting it, no corner",
                [10.0 * e, 0.0],
                [0.0, 1.0],
                None,
                false,
                "the stretch read at its start alone",
            ),
            (
                "crossing before the corner",
                [10.0 * e, -10.0 * e],
                [0.0, 1.0],
                Some(0.8),
                false,
                "the stretch read at either end alone",
            ),
            (
                "crossing past the corner",
                [10.0 * e, -10.0 * e],
                [0.0, 1.0],
                Some(0.3),
                true,
                "the leg's corner not read",
            ),
            (
                "the same, stored end for end",
                [-10.0 * e, 10.0 * e],
                [1.0, 0.0],
                Some(0.3),
                true,
                "the leg's corner not read",
            ),
            (
                "on the other side",
                [-10.0 * e, 10.0 * e],
                [0.0, 1.0],
                Some(0.3),
                true,
                "one side of the plane read alone",
            ),
            (
                "steep, crossing at the corner",
                [1.0, -1.0],
                [0.0, 1.0],
                Some(0.5),
                false,
                "the stretch read at either end alone",
            ),
            (
                "steep, crossing a band and a half past it",
                [1.0, -1.0],
                [0.0, 1.0],
                Some(0.5 - 1.5 * e),
                false,
                "the stretch stopped at the corner",
            ),
            (
                "steep, crossing three past it",
                [1.0, -1.0],
                [0.0, 1.0],
                Some(0.5 - 3.0 * e),
                true,
                "the leg's corner not read",
            ),
            (
                "steeper, crossing half a band behind the start",
                [10.0, -10.0],
                [-1.0, 1.0 - e],
                None,
                false,
                "the stretch stopped at the start",
            ),
            (
                "square to the leg, across it",
                [1.0, -1.0],
                [0.5, 0.5],
                None,
                false,
                "one end of the edge read alone",
            ),
            (
                "square to the leg, beside it",
                [1.0, 2.0],
                [0.5, 0.5],
                None,
                true,
                "the edge's own ends not read, at Interval",
            ),
            (
                "behind the leg whole, its nearer end on the leg's line",
                [0.0, 1.0],
                [-1.0, -2.0],
                None,
                false,
                "its farther end read alone",
            ),
            (
                "behind the leg whole, crossing its line there",
                [1.0, -1.0],
                [-1.0, -2.0],
                None,
                true,
                "the leg's start not read",
            ),
            (
                "on the leg",
                [0.0, 0.0],
                [0.2, 0.4],
                None,
                false,
                "two offsets that agree on zero taken for a side",
            ),
        ];
        for (what, offset, place, end, want, red) in rows {
            let at = T::from_f64;
            let got = one_side_along(
                offset.map(at),
                place.map(at),
                end.map(at),
                geom_core::test_support::StandIn::Reading,
                band,
            );
            assert_eq!(
                got,
                want,
                "{what}, at {}; red under {red}",
                <T as Real>::NAME
            );
        }
    }

    #[test]
    fn an_edge_is_beside_a_leg_only_clear_of_it_all_along() {
        beside::<f64>();
        beside::<Interval>();
    }
}

/// `face` with null scaffolding added to its outer loop: a null edge
/// fanned out of the vertex its first half-edge leaves.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(crate) fn with_null_edge(body: &mut Body<f64>, face: FaceKey) {
    let outer = body.get_face(face).unwrap().outer;
    let crate::entity::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary
    else {
        unreachable!("the fixture's outer loop is a cycle")
    };
    body.mev_null(
        crate::construction::MevSite::Fan {
            he1: first,
            he2: first,
        },
        crate::construction::NewVertexSide::Above,
    )
    .unwrap();
}

/// `body`'s one null edge with its far end (its minus half's start)
/// moved to a new point `to`: a gap in the boundary, no placeholder.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(crate) fn part_null_edge(body: &mut Body<f64>, to: Point3<f64>) {
    let nulls: Vec<_> = body
        .edge_views()
        .filter(|e| e.curve().null_scaffold().is_some())
        .map(crate::live::EdgeView::key)
        .collect();
    assert_eq!(nulls.len(), 1, "the fixture holds one null edge");
    let null = nulls[0];
    let far = body
        .get_half_edge(body.get_edge(null).unwrap().he_minus)
        .unwrap()
        .start;
    let moved = body.add_point(to);
    body.get_vertex_mut(far).unwrap().point = moved;
}

/// A fixture edge's turn over `(t0, t1)`, at each scalar a fixture is
/// built at: a unit circle's arc over that interval, certified, whose
/// interval and extent are what a conic reading of the fixture reads (its
/// own carrier supplies the rest).
macro_rules! fixture_turns {
    ($($name:ident: $t:ty),*) => {$(
        #[cfg(test)]
        pub(crate) fn $name(t0: f64, t1: f64) -> Option<geom_brep::SpanTurn<$t>> {
            let lift = <$t as geom_core::Real>::from_f64;
            let band = Band::new(1e-9, 1e-8).ok()?;
            let circle = geom::Curve3::circle(Point3::new(lift(0.0), lift(0.0), lift(0.0)), Vec3::new(lift(0.0), lift(0.0), lift(1.0)), geom_core::Size::fixture(lift(1.0)), Vec3::new(lift(1.0), lift(0.0), lift(0.0)));
            let (t0, t1) = (lift(t0), lift(t1));
            let spec = geom_brep::EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(circle.clone()), t0, t1)?;
            let (start, end) = (circle.eval(t0), circle.eval(t1));
            geom_brep::EdgeCurve::certify(
                spec,
                start,
                end,
                |_| Err(crate::SurfaceMiss::Stale),
                geom_brep::ReachBounds::exact(geom_brep::ExtentBall::of_covered(circle.cover().as_ref().ok()).lever()),
                band,
                geom_brep::NurbsLane::certified(),
            )
            .ok()?
            .turn()
            .copied()
        }
    )*};
}

fixture_turns!(fixture_turn: f64, fixture_turn_interval: geom_core::Interval);

/// `edge`, a circle arc, carried on the rational quadratic that is
/// exactly that arc ([`fixture_spline_of_conic`]).
#[cfg(test)]
pub(crate) fn fixture_spline_of_arc(edge: &RegionEdge<f64>) -> RegionEdge<f64> {
    RegionEdge {
        carrier: fixture_spline_of_conic(&edge.carrier, (edge.t0, edge.t1)),
        t0: 0.0,
        t1: 1.0,
        turn: None,
        covered: OnceLock::new(),
        ..edge.clone()
    }
}

/// **The rational quadratic that is exactly a circle's or an ellipse's arc
/// over `(t0, t1)`**: one segment per quarter turn or less, run the arc's
/// way over `[0, 1]`.
#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
pub(crate) fn fixture_spline_of_conic(
    conic: &geom::Curve3<f64>,
    (t0, t1): (f64, f64),
) -> geom::Curve3<f64> {
    let Some(frame) = conic.frame() else {
        unreachable!("a fixture arc is a conic's")
    };
    let centre = frame.origin();
    let sweep = t1 - t0;
    let segments = (sweep / core::f64::consts::FRAC_PI_2).ceil().max(1.0);
    let half = sweep / segments / 2.0;
    let (mut control, mut weights) = (vec![conic.eval(t0)], vec![1.0]);
    let mut knots = vec![0.0; 3];
    for k in 0..segments as usize {
        let k = k as f64;
        let middle = conic.eval(t0 + (2.0 * k + 1.0) * half);
        control.push(centre + (middle - centre) / half.cos());
        weights.push(half.cos());
        control.push(conic.eval(t0 + (2.0 * k + 2.0) * half));
        weights.push(1.0);
        knots.extend([(k + 1.0) / segments; 2]);
    }
    knots.push(1.0);
    let knots = geom_core::spline::KnotVector::clamped(knots, 2).unwrap();
    let spline = geom::NurbsCurve3::new(knots, control, weights).unwrap();
    geom::Curve3::Nurbs(std::sync::Arc::new(spline))
}

/// **A door's answer as a frame pin compares it**: the answer itself,
/// or its refusal's predicate ([`geom_core::UNNAMED_PREDICATE`] for a
/// refusal that names none), so two frames agree where they refuse alike.
#[cfg(test)]
pub(crate) fn refusal_class(
    r: Result<Option<bool>, RegionRefusal>,
) -> Result<Option<bool>, geom_core::Predicate> {
    r.map_err(|e| match e {
        RegionRefusal::Escalated(diag) => diag.predicate,
        _ => geom_core::UNNAMED_PREDICATE,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use core::f64::consts::{FRAC_PI_2, PI};
    use slotmap::KeyData;

    fn b() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    const AT: geom_core::test_support::StandIn = geom_core::test_support::StandIn::Reading;

    /// **An end left open outside every window stays with a path that answers**
    /// ([`PathMet::held`]): no window and no meeting speaks for it. The same
    /// refusal with no such end leaves nothing. Red where a windowed reading is
    /// held whatever it left open outside its windows.
    #[test]
    fn an_end_left_open_outside_every_window_stays_on_the_record() {
        let left = |open_end: bool| {
            let bracket = geom_core::k_stats::Bracket::open();
            let read = settled(|met: &mut PathMet<f64>| {
                let refused = met.held::<(), f64>(|| {
                    let _ = decide(AT, Margin::of(5e-9), b()).unwrap_err();
                    Err(MeetRefusal::Windows {
                        across: None,
                        found: Vec::new(),
                        windows: Vec::new(),
                        open_end,
                    })
                });
                assert!(matches!(refused, Err(MeetRefusal::Windows { .. })));
                Ok(())
            });
            assert!(read.is_ok());
            bracket.finish().escalations.len()
        };
        assert_eq!([true, false].map(left), [1, 0]);
    }

    /// **A whole circle or line passes a point where its distance from it,
    /// spelled by hand, is decided zero**: a height and a radial defect
    /// about a slanted circle, and the part of an offset square to a line.
    #[test]
    fn a_leg_passes_a_point_as_its_distance_spelled_by_hand_does() {
        let band = b();
        let axis = Vec3::new(0.3, -0.5, 0.8).normalize();
        let u = axis.cross(Vec3::unit_x()).normalize();
        let out = u * 0.7_f64.cos() + axis.cross(u) * 0.7_f64.sin();
        for r in [1e-2, 1.0, 1e2] {
            let o = Point3::new(0.3 * r, -0.2 * r, 0.7 * r);
            let circle =
                geom::Circle::new(geom::Frame::new(o, axis, u), geom_core::Size::fixture(r));
            let line = geom::Line {
                origin: o + axis * r,
                dir: geom_core::UnitVec3::squared(out),
            };
            for lean in [0.0_f64, 0.8, core::f64::consts::FRAC_PI_2] {
                for (zeros, passes) in [(0.0, true), (0.5, true), (5.0, false), (40.0, false)] {
                    let by = zeros * band.zero();
                    let at = format!("r {r}, lean {lean}, {zeros} zeros off");
                    let y = o + out * r + (out * lean.cos() + axis * lean.sin()) * by;
                    let height = (y - o).dot(axis);
                    let radial = ((y - o) - axis * height).norm() - r;
                    assert_eq!(height.hypot(radial) <= band.zero(), passes, "{at}");
                    assert_eq!(Places::Round(circle).passes(y, band), passes, "{at}");
                    let aside = out.cross(axis) * lean.cos() + axis * lean.sin();
                    let y = line.origin + out * r + aside * by;
                    let w = y - line.origin;
                    let off = (w - out * w.dot(out)).norm();
                    assert_eq!(off <= band.zero(), passes, "a line: {at}");
                    assert_eq!(Places::Line(line).passes(y, band), passes, "a line: {at}");
                }
            }
        }
    }

    /// **What pairs as a slit** ([`mark_slits`]): two edges of one cycle,
    /// one carrier and one span, run opposite ways. Run the same way, on
    /// another cycle, over another span, or on a carrier stated otherwise
    /// they are not paired, and a third copy of a pair is left over.
    #[test]
    fn a_slit_is_two_edges_of_one_cycle_one_carrier_and_span_run_opposite_ways() {
        let circle = |r: f64| {
            geom::Curve3::circle(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                geom_core::Size::fixture(r),
                Vec3::new(1.0, 0.0, 0.0),
            )
        };
        let twin = |e: &RegionEdge<f64>, f: fn(&mut RegionEdge<f64>)| {
            let mut t = e.clone();
            t.forward = !e.forward;
            f(&mut t);
            t
        };
        let a = edge(circle(1.0), (0.5, 2.0));
        let marked = |mut edges: Vec<RegionEdge<f64>>| {
            mark_slits(&mut edges);
            edges.iter().map(|e| e.slit).collect::<Vec<_>>()
        };
        assert_eq!(
            marked(vec![a.clone(), twin(&a, |_| {})]),
            [true, true],
            "a slit"
        );
        assert_eq!(
            marked(vec![a.clone(), twin(&a, |t| t.forward = !t.forward)]),
            [false, false],
            "run the same way"
        );
        assert_eq!(
            marked(vec![a.clone(), twin(&a, |t| t.cycle = 1)]),
            [false, false],
            "on another cycle"
        );
        assert_eq!(
            marked(vec![a.clone(), twin(&a, |t| t.t1 = 2.5)]),
            [false, false],
            "over another span"
        );
        assert_eq!(
            marked(vec![a.clone(), {
                let mut t = twin(&a, |_| {});
                t.carrier = circle(1.5);
                t
            }]),
            [false, false],
            "on another carrier"
        );
        assert_eq!(
            marked(vec![a.clone(), twin(&a, |_| {}), a.clone()]),
            [true, true, false],
            "a third copy"
        );
    }

    /// **[`super::circles_apart`] is never over the distance between two
    /// circles, and is that distance where they share an axis**, however the
    /// second's axis is turned, a half turn among them, and its centre moved.
    /// The distance is the least from 720 points of the second to the first.
    ///
    /// Three poses more spend a turn whole: the second circle's nearest point
    /// comes toward the first along the very way that the turn moves it.
    #[test]
    fn two_circles_are_never_nearer_than_they_are_said_to_be() {
        let circle = |centre: Point3<f64>, axis: Vec3<f64>, radius: f64| {
            let aside = Vec3::new(0.0, 1.0, 0.0);
            geom::Circle::new(
                geom::Frame::new(centre, axis, aside),
                geom_core::Size::fixture(radius),
            )
        };
        let up = Vec3::new(0.0, 0.0, 1.0);
        let a = circle(Point3::origin(), up, 1.0);
        let whole = [0.3, 0.6, 0.9].map(|turn: f64| {
            let radius = 1.0 + 1.2 * geom_core::Real::tan(0.5 * turn);
            (turn, (0.0, 1.2, radius))
        });
        let mut poses = whole.to_vec();
        for turn in [0.0, 1e-8, 1e-3, 0.4, 1.2, 0.5 * PI, 2.8, PI - 1e-3, PI] {
            for place in [
                (0.0, 0.0, 1.01),
                (0.0, 0.3, 1.0),
                (0.0, -0.2, 0.7),
                (0.05, 0.3, 1.2),
                (0.4, 0.0, 0.5),
            ] {
                poses.push((turn, place));
            }
        }
        for (turn, (aside, height, radius)) in poses {
            let (sin, cos) = geom_core::Real::sin_cos(turn);
            let b = circle(
                Point3::new(aside, 0.0, height),
                Vec3::new(sin, 0.0, cos),
                radius,
            );
            let least = (0..720)
                .map(|k| {
                    let y = geom::Curve3::Circle(b).eval(PI * f64::from(k) / 360.0);
                    (y.x.hypot(y.y) - 1.0).hypot(y.z)
                })
                .fold(f64::INFINITY, f64::min);
            let said = super::circles_apart(&a, &b);
            let what = (turn, aside, height, radius);
            assert!(said <= least + 1e-12, "{what:?}: {said} over {least}");
            if aside == 0.0 && (turn == 0.0 || turn == PI) {
                assert!((said - least).abs() < 1e-12, "{what:?}: {said}, {least}");
            }
        }
    }

    /// **A clearance read by distance builds no normal form at a symbolic
    /// scalar**, whatever it reads: a parallel and a ruling of a cylinder whose
    /// radius and station are parameters, beside circles, splines and a line
    /// edge that lie on the leg, in the band, and clear of it. Each answers as
    /// at `f64`. What a cover's distance costs to prove zero grows with the
    /// cover, and the answer is a crossing spared at most.
    ///
    /// Mutant: the clearance, or an edge's side of a ruling, decided as a value,
    /// whose zeros each ask the identity test.
    #[test]
    fn a_clearance_builds_no_normal_form_at_a_symbolic_scalar() {
        use geom_core::sym::{ParamSymbol, SymBudget, profile, with_session};
        use geom_core::{Interval, Real, Sym};

        /// What each question answers, on a cylinder of `radius` about `z`
        /// from a point at height `z`, over rims at heights `k` of the
        /// band's tops over it.
        fn asked<T: geom_brep::ScalarLanes + geom::StoresFoot>(
            radius: T,
            z: T,
        ) -> Vec<(&'static str, f64, bool)> {
            let c = geom_core::test_support::fixture::<T>;
            let up = Vec3::new(c(0.0), c(0.0), c(1.0));
            let aside = Vec3::new(c(1.0), c(0.0), c(0.0));
            let cylinder = geom::Surface::Cylinder {
                frame: geom::Frame::new(Point3::new(c(0.0), c(0.0), c(0.0)), up, aside),
                radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
            };
            let charted = Charted::record(Default::default(), &cylinder);
            let foot = Point2::new(c(0.0), z);
            let round = Round::on(built(SurfaceCurve::parallel(&charted, foot, true)).unwrap());
            let line = Line::on(built(SurfaceCurve::ruling(&charted, foot, true, true)).unwrap());
            let knots = geom_core::spline::KnotVector::bezier(2, (0.0, 1.0)).unwrap();
            let knots = geom_core::spline::Knots::from(knots);
            let mut answers = Vec::new();
            for k in [0.0, 0.5, 1.5, 4.0, 1e6] {
                let height = z + c(k * b().escalate());
                let on = |carrier, (t0, t1): (f64, f64)| RegionEdge {
                    edge: EdgeKey::from(KeyData::from_ffi(1)),
                    r#loop: LoopKey::default(),
                    cycle: 0,
                    carrier,
                    t0: c(t0),
                    t1: c(t1),
                    turn: None,
                    forward: true,
                    slit: false,
                    covered: Default::default(),
                };
                let rim = geom::Curve3::circle(
                    Point3::new(c(0.0), c(0.0), height),
                    up,
                    geom_core::Size::fixture(radius),
                    aside,
                );
                // Beside the ruling, as far as the rim is over the parallel.
                let beside = Point3::new(radius, c(k * b().escalate()), z);
                let ruling = geom::Curve3::line(beside, geom_core::UnitVec3::exact_z());
                // Tangent to the rim at its middle.
                let spline = geom::Curve3::Nurbs(std::sync::Arc::new(
                    geom::NurbsCurve3::new(
                        knots.fixture_at(c),
                        [-0.5, 0.0, 0.5]
                            .map(|y| Point3::new(radius, c(y), height))
                            .to_vec(),
                        vec![c(1.0); 3],
                    )
                    .unwrap(),
                ));
                for (what, edge) in [
                    ("rim", on(rim, (-0.5, 0.5))),
                    ("spline", on(spline, (0.0, 1.0))),
                    ("ruling", on(ruling, (-1.0, 2.0))),
                ] {
                    let round = leg_of(round).clear_of(&edge, AT, b());
                    answers.push((what, k, round));
                    let line = leg_of(line).clear_of(&edge, AT, b());
                    answers.push((what, k, line));
                }
            }
            answers
        }
        /// The leg that runs its whole course.
        fn leg_of<T: geom_core::Real, C>(course: C) -> Leg<T, C> {
            Leg { course, end: None }
        }

        let plain = asked(1.25_f64, 0.5);
        for clear in [true, false] {
            for what in ["rim", "spline", "ruling"] {
                let mut of = plain.iter().filter(|(of, ..)| *of == what);
                assert!(of.any(|(.., got)| *got == clear), "{what}: none is {clear}");
            }
        }
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 16,
        };
        let ((symbolic, profile), _) = with_session(budget, || {
            let over = |name, x: f64| {
                let symbol = ParamSymbol::new(test_utils::symbol_id(name));
                Sym::param_over(symbol, Interval::from_f64(x), x, x)
            };
            let (radius, z) = (over("clearance_radius", 1.25), over("clearance_z", 0.5));
            profile::start_profile();
            let got = asked::<Sym<Interval>>(radius, z);
            (got, profile::take_profile())
        });
        assert_eq!(symbolic, plain);
        assert_eq!(
            profile.walk_ledger(),
            "",
            "a clearance asked for a normal form"
        );
    }

    /// A leg ending at `end`, or running its whole course.
    fn leg<C>(course: C, end: Option<f64>) -> Leg<f64, C> {
        Leg {
            course,
            end: end.map(|place| End {
                place,
                row: geom_core::test_support::StandIn::Reading.erased(),
                open: false,
            }),
        }
    }

    fn edge(carrier: geom::Curve3<f64>, (t0, t1): (f64, f64)) -> RegionEdge<f64> {
        RegionEdge {
            edge: EdgeKey::from(KeyData::from_ffi(1)),
            r#loop: LoopKey::default(),
            cycle: 0,
            carrier,
            t0,
            t1,
            turn: fixture_turn(t0, t1),
            forward: true,
            slit: false,
            covered: Default::default(),
        }
    }

    /// The `x` axis from the origin, the line every line row runs on: a
    /// ruling of the unit cylinder about the `x` axis through `(0, 1, 0)`.
    fn x_line() -> Line<f64> {
        let cylinder = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, -1.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        Line::on(
            built(SurfaceCurve::ruling(
                &Charted::record(Default::default(), &cylinder),
                Point2::new(0.0, 0.0),
                true,
                true,
            ))
            .unwrap(),
        )
    }

    /// The segment `[x0, x1]` of the `x` axis.
    fn x_segment(x0: f64, x1: f64) -> RegionEdge<f64> {
        let carrier = geom::Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
        edge(carrier, (x0, x1))
    }

    /// The unit circle about `z`, run from `x` toward `y`: the parallel
    /// at height `0` of the unit cylinder about `z`.
    fn unit_round() -> Round<f64> {
        let cylinder = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        Round::on(
            built(SurfaceCurve::parallel(
                &Charted::record(Default::default(), &cylinder),
                Point2::new(0.0, 0.0),
                true,
            ))
            .unwrap(),
        )
    }

    /// The arc of [`unit_round`]'s circle over `[t0, t1]`.
    fn unit_arc(t0: f64, t1: f64) -> RegionEdge<f64> {
        let carrier = geom::Curve3::circle(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        edge(carrier, (t0, t1))
    }

    /// **A landing is placed ahead of the start and short of the end**:
    /// on a line leg ending at `1`, a landing at `0.5` is placed, one
    /// behind the start or past the end is off the leg, and one at the
    /// end grazes. Round a circle the place is the arc length ahead,
    /// `3π/2` for a landing a quarter turn behind the start.
    #[test]
    fn a_landing_is_placed_short_of_the_legs_end() {
        let line = leg(x_line(), Some(1.0)).values();
        let at = |x: f64| line.place(Point3::new(x, 0.0, 0.0), None, AT, b());
        assert!(
            matches!(at(0.5), Ok(Some(s)) if s.place == 0.5 && s.image.is_none()),
            "short of the end"
        );
        assert!(matches!(at(-0.5), Ok(None)), "behind the start");
        assert!(matches!(at(1.5), Ok(None)), "past the end");
        assert!(matches!(at(1.0), Err(RayFault::Graze)), "at the end");
        let round = leg(unit_round(), None).values();
        let s = round.place(Point3::new(0.0, -1.0, 0.0), None, AT, b());
        assert!(
            matches!(s, Ok(Some(s)) if (s.place - 1.5 * PI).abs() < 1e-12),
            "a quarter turn behind is three quarters ahead: {s:?}"
        );
    }

    /// **A point is off the leg only where every point within its reach
    /// is** ([`off_leg`]): on a line leg ending at `1`, a point `1.5e-8`
    /// past the end with a reach of `10⁻⁸` straddles the end and is not
    /// off; with no reach it is; `5e-8` past it is off either way, and
    /// one `1.5e-8` behind the start with that reach is not. Mutant: the
    /// reader drops the reach.
    #[test]
    fn a_point_is_off_the_leg_only_where_its_reach_is() {
        let line = leg(x_line(), Some(1.0)).values();
        let off = |x: f64, reach| off_leg(&line, Point3::new(x, 0.0, 0.0), reach, AT, b());
        assert!(
            !off(1.0 + 1.5e-8, Some(MeetingReach::Space(1e-8))),
            "straddles the end"
        );
        assert!(off(1.0 + 1.5e-8, None), "the point alone is past it");
        assert!(
            off(1.0 + 5e-8, Some(MeetingReach::Space(1e-8))),
            "past it within its reach"
        );
        assert!(
            !off(-1.5e-8, Some(MeetingReach::Space(1e-8))),
            "straddles the start"
        );
    }

    /// **A window's middle is read with the window's reach**
    /// ([`window_middle`]): a window `2e-8` wide on a segment along the
    /// leg, `0.4e-8` past its end, has its middle `1.4e-8` past, decided
    /// off the leg alone, and its near end in the end's zero band. Its
    /// reach is the segment's length from the middle to an end, half its
    /// width: with it the window straddles the end, and is not off the
    /// leg.
    #[test]
    fn a_windows_middle_is_read_with_its_reach() {
        let line = leg(x_line(), Some(1.0)).values();
        let segment = x_segment(0.0, 2.0);
        let (y, reach) = window_middle(&segment, (1.0 + 0.4e-8, 1.0 + 2.4e-8));
        assert!((0.99e-8..2e-8).contains(&reach), "the reach: {reach:e}");
        assert!(
            !off_leg(&line, y, Some(MeetingReach::Space(reach)), AT, b()),
            "with its reach"
        );
        assert!(off_leg(&line, y, None, AT, b()), "the middle alone");
    }

    /// **An open end is read off the leg at the farthest candidate alone**
    /// ([`Leg::short_of_end`]): a landing 20 nm short of an open end, within
    /// 20 nm of what it stands for, may be at the end or 40 nm short of it.
    /// It is set aside, and not off the leg. Within 0.5 nm of the end at its
    /// farthest it is off. Red where the nearest candidate is read there.
    #[test]
    fn a_landing_short_of_an_open_end_for_its_reach_is_not_off_the_leg() {
        let mut line = leg(x_line(), Some(1.0)).values();
        if let Some(end) = &mut line.end {
            end.open = true;
        }
        let read = |short: f64, reach: f64| {
            let y = Point3::new(1.0 - short, 0.0, 0.0);
            line.place(y, Some(MeetingReach::Space(reach)), AT, b())
        };
        let got = read(2e-8, 2e-8);
        assert!(matches!(got, Err(RayFault::InBand(_))), "{got:?}");
        assert!(matches!(read(0.0, 5e-10), Ok(None)));
    }

    /// **A landing in the band past an open end is off the leg**, as one at the
    /// end and one well past it are, with no reach and within one that keeps it
    /// there, at `f64` and over a box. One in the band short of the end is
    /// undecided. Red where the question is taken to tell the end from what is
    /// past it.
    #[test]
    fn a_landing_in_band_past_an_open_end_is_off_the_leg() {
        fn reads<T: Decide>(at: impl Fn(f64) -> T) {
            let leg = Leg {
                course: Places::Line(geom::Line {
                    origin: Point3::origin(),
                    dir: geom_core::UnitVec3::exact_x(),
                }),
                end: Some(End {
                    place: at(1.0),
                    row: AT.erased(),
                    open: true,
                }),
            };
            for reach in [None, Some(1e-10)] {
                let reach = reach.map(|r| MeetingReach::Space(at(r)));
                let read = |past: f64| {
                    let y = Point3::new(at(1.0 + past), at(0.0), at(0.0));
                    leg.place(y, reach, AT, b())
                };
                for past in [0.0, 5e-9, 3e-8] {
                    assert!(matches!(read(past), Ok(None)), "{past:e} past, {reach:?}");
                }
                assert!(matches!(read(-5e-9), Err(RayFault::InBand(_))), "{reach:?}");
                assert!(matches!(read(-3e-8), Ok(Some(_))), "{reach:?}");
            }
        }
        reads::<f64>(|x| x);
        reads(<geom_core::Interval as geom_core::Real>::from_f64);
    }

    /// **A landing by an open end is split for its reach where it stands past
    /// the end, and is a sliver where it stands short of it**: 3 nm past,
    /// within 4.5 nm, it may be on the leg or off it, and within 3 nm it is
    /// off or at the end, which are alike there. 3 nm short, no reach tells it
    /// from the end. Red where the first is final, as it is where the question
    /// is taken to tell the end from what is past it.
    #[test]
    fn a_landing_past_an_open_end_is_split_and_one_short_of_it_is_a_sliver() {
        use geom_core::{Interval, Real as _};
        let at = |x: f64| Interval::from_f64(x);
        let leg = Leg {
            course: Places::Line(geom::Line {
                origin: Point3::origin(),
                dir: geom_core::UnitVec3::exact_x(),
            }),
            end: Some(End {
                place: at(1.0),
                row: AT.erased(),
                open: true,
            }),
        };
        let read = |past: f64, reach: f64| {
            let y = Point3::new(at(1.0 + past), at(0.0), at(0.0));
            match leg.place(y, Some(MeetingReach::Space(at(reach))), AT, b()) {
                Ok(on) => Ok(on.is_some()),
                Err(RayFault::InBand(RegionRefusal::Escalated(d))) => Err(d.terminal_sliver),
                Err(other) => unreachable!("{other:?}"),
            }
        };
        assert_eq!(read(3e-9, 4.5e-9), Err(false));
        assert_eq!(read(3e-9, 3e-9), Ok(false));
        assert_eq!(read(-3e-9, 4.5e-9), Err(true));
        assert_eq!(read(-3e-9, 3e-9), Err(true));
    }

    /// **A landing whose reach shares its parameter is split, and decided
    /// on a narrower box**, at `Sym`: a landing at `x` whose reach is `x/2`.
    /// At every member the nearest candidate stands `x/2` ahead of the start.
    /// Over `[24, 60]` nm the reach is read at its most, 30 nm, and the
    /// landing at its least, 24 nm: refused, and not finally. Over
    /// `[30, 33]` nm it is on the leg. Red where the refusal is final.
    #[test]
    fn a_landing_that_shares_a_parameter_with_its_reach_is_split() {
        use geom_core::sym::{ParamSymbol, SymBudget, SymRules, with_session_rules};
        use geom_core::{Interval, Real as _, Sym};
        type S = Sym<Interval>;
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 64,
        };
        let read = |lo: f64, hi: f64| {
            with_session_rules(budget, SymRules::shipped(), || {
                let over = Interval::from_bounds(lo, hi);
                let x = S::param_over(ParamSymbol::new(1), over, lo, hi);
                let leg = Leg {
                    course: Places::Line(geom::Line {
                        origin: Point3::origin(),
                        dir: geom_core::UnitVec3::exact_x(),
                    }),
                    end: None,
                };
                let y = Point3::new(x, S::zero(), S::zero());
                let reach = MeetingReach::Space(x * S::from_f64(0.5));
                match leg.place(y, Some(reach), AT, b()) {
                    Ok(on) => Ok(on.is_some()),
                    Err(RayFault::InBand(RegionRefusal::Escalated(d))) => Err(d.terminal_sliver),
                    Err(other) => unreachable!("{other:?}"),
                }
            })
            .0
        };
        assert_eq!(read(2.4e-8, 6e-8), Err(false));
        assert_eq!(read(3e-8, 3.3e-8), Ok(true));
    }

    /// **A landing in band for its reach is no final refusal** (E6): over a
    /// box, a landing 13.1 nm ahead of the leg's start, or short of its
    /// end, within 10 nm of what it stands for. A smaller box's reach is
    /// smaller, and with none it is on the leg. Its own place 5 nm from
    /// either is in band at every reach, and is final. Red where the reach
    /// is entered as a value.
    #[test]
    fn a_landing_in_band_for_its_reach_is_not_final() {
        use geom_core::{Interval, Real as _};
        let iv = Interval::from_f64;
        let line = geom::Line {
            origin: Point3::origin(),
            dir: geom_core::UnitVec3::exact_x(),
        };
        let ends = |end: Option<f64>| Leg {
            course: Places::Line(line),
            end: end.map(|place| End {
                place: iv(place),
                row: geom_core::test_support::StandIn::Reading.erased(),
                open: false,
            }),
        };
        for (at, reach, end, terminal) in [
            (1.31e-8, 1e-8, None, false),
            (5e-9, 1e-9, None, true),
            (0.5, 1e-8, Some(0.5 + 1.31e-8), false),
            (0.5, 1e-9, Some(0.5 + 5e-9), true),
        ] {
            let y = Point3::new(iv(at), iv(0.0), iv(0.0));
            let got = ends(end).place(y, Some(MeetingReach::Space(iv(reach))), AT, b());
            assert!(
                matches!(&got, Err(RayFault::InBand(RegionRefusal::Escalated(d))) if d.terminal_sliver == terminal),
                "{at:e} within {reach:e}, end {end:?}: {got:?}"
            );
        }
    }

    /// **A point and its true place across the start's antipode are read
    /// on the half turn that holds both.** On the unit circle leg from
    /// `(1, 0, 0)`, a point `1e-13` ahead of the antipode and `10⁻⁶` off
    /// the leg's plane stands for a true point `10⁻⁶` past the antipode,
    /// whose place is `π + 10⁻⁶`. A leg ending `2e-8` short of that true
    /// place is not read past by the point's way round alone: the
    /// reading is in band. Mutant: the way round taken by the point's
    /// sign alone, which reads the end short. This pins the selection of
    /// the half turn, not its widened image: beside the antipode the
    /// half turn's two ways round agree to within the band, and the
    /// image is pinned beside the start
    /// (`a_point_beside_the_start_within_its_reach_of_the_diameter_spreads_both_ways`).
    #[test]
    fn a_candidate_across_the_antipode_is_read_on_the_half_turn() {
        let (c, d) = (1e-6_f64, 1e-6_f64);
        let truth = Point3::new(-d.cos(), -d.sin(), 0.0);
        let y = Point3::new(-1.0, 1e-13, c);
        let a = (y - truth).norm();
        let round = leg(unit_round(), Some(PI + d - 2e-8)).values();
        assert!(
            matches!(round.place(truth, None, AT, b()), Ok(None)),
            "the true point alone is past the end"
        );
        let got = round.place(y, Some(MeetingReach::Space(a)), AT, b());
        assert!(
            matches!(got, Err(RayFault::InBand(_))),
            "the point with its reach: {got:?}"
        );
    }

    /// **Within its reach of the start's diameter, beside the start, a
    /// point's spread holds both ways round.** On the unit circle leg from
    /// `(1, 0, 0)`, a true point `5.5e-5` behind the start (its place
    /// `2π − 5.5e-5`) is read at a point `9.8e-4` from it, off the leg's
    /// plane and within a reach of `10⁻³`: the point's 3D angle from the
    /// start clears the image, so the start is decided, and its height
    /// across the start's diameter is inside the reach, so its side of
    /// the diameter is not. The spread is the half turn widened to both
    /// ways round, and holds the true place. Mutant: the half turn taken
    /// with the bare image, which puts the place at `π ± 10⁻³`.
    #[test]
    fn a_point_beside_the_start_within_its_reach_of_the_diameter_spreads_both_ways() {
        let theta = 6.283_130_466_938_616_f64;
        let truth = Point3::new(theta.cos(), theta.sin(), 0.0);
        let y = Point3::new(
            0.999_847_208_263_231_5,
            -0.000_781_867_460_941_187_3,
            0.000_637_974_739_848_277_2,
        );
        let a = 1e-3;
        assert!((y - truth).norm() <= a, "the point is within its reach");
        let round = leg(unit_round(), None).values();
        let got = round.place(y, Some(MeetingReach::Space(a)), AT, b());
        assert!(
            matches!(got, Ok(Some(Spread { place, image: Some(image) }))
                if (theta - place).abs() <= image),
            "the spread {got:?} holds the true place {theta}"
        );
    }

    /// **A window round most of a turn is read with the reach its arc
    /// gives**: a window over `5°..355°` of the unit circle, its middle
    /// half a turn from its ends, is not decided off a leg ending at
    /// `1 rad`, a point of the window at `0.5 rad` being on it. Mutant: the
    /// window's chord as its reach, `0.17`, which decides it off.
    #[test]
    fn a_window_round_most_of_a_turn_is_not_decided_off_the_leg() {
        let e = unit_arc(0.0, 2.0 * PI);
        let (y, reach) = window_middle(&e, (5f64.to_radians(), 355f64.to_radians()));
        let round = leg(unit_round(), Some(1.0)).values();
        assert!(matches!(round.place(e.at(0.5), None, AT, b()), Ok(Some(_))));
        assert!(
            !off_leg(&round, y, Some(MeetingReach::Space(reach)), AT, b()),
            "reach {reach:e}"
        );
    }

    /// **A circle leg read against a reach not short of its radius**: a
    /// radius of `3e-10` and a reach of `2e-10`, both in the band's zero,
    /// is a point at this band and grazes, as its start does with no
    /// reach; a reach of `3` on the unit circle straddles the radius, in
    /// band. Neither panics. Mutant: the radius's reading declared
    /// positive.
    #[test]
    fn a_reach_not_short_of_the_radius_grazes_or_is_in_band() {
        let round = |r: f64| {
            let geom::Curve3::Circle(circle) = geom::Curve3::circle(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                geom_core::Size::fixture(r),
                Vec3::new(1.0, 0.0, 0.0),
            ) else {
                unreachable!("a circle")
            };
            Leg {
                course: Places::Round(circle),
                end: None,
            }
        };
        let tiny = round(3e-10);
        let y = Point3::new(0.0, 3e-10, 0.0);
        assert!(matches!(tiny.place(y, None, AT, b()), Err(RayFault::Graze)));
        assert!(matches!(
            tiny.place(y, Some(MeetingReach::Space(2e-10)), AT, b()),
            Err(RayFault::Graze)
        ));
        let unit = round(1.0);
        let got = unit.place(
            Point3::new(0.0, 1.0, 0.0),
            Some(MeetingReach::Space(3.0)),
            AT,
            b(),
        );
        assert!(matches!(got, Err(RayFault::InBand(_))), "{got:?}");
    }

    /// **At an open end `Negative` beside `Zero` is off the leg**: on a
    /// line leg ending open at `1`, a place `1.05e-8` past it with a reach
    /// of `10⁻⁸` reads its near bound `Negative` and its far bound `Zero`, both
    /// off the leg at an open end, so it is off the leg; at a closed end
    /// the same is undecided over the two. Red where the open end is asked
    /// to tell the end from what is past it.
    #[test]
    fn at_an_open_end_negative_beside_zero_is_off_the_leg() {
        let ending = |open| {
            Leg {
                course: x_line(),
                end: Some(End {
                    place: 1.0,
                    row: geom_core::test_support::StandIn::Reading.erased(),
                    open,
                }),
            }
            .values()
        };
        let y = Point3::new(1.0 + 1.05e-8, 0.0, 0.0);
        assert!(matches!(
            ending(true).place(y, Some(MeetingReach::Space(1e-8)), AT, b()),
            Ok(None)
        ));
        assert!(matches!(
            ending(false).place(y, Some(MeetingReach::Space(1e-8)), AT, b()),
            Err(RayFault::InBand(_))
        ));
    }

    /// **A line leg runs along an edge on its line only where it reaches
    /// it**: an edge wholly behind the start, or wholly past the end, is
    /// never reached; one inside the leg, one with an end at the leg's
    /// end, and one reaching from behind the start past the end are run
    /// along, which grazes. A leg with no end reaches every edge ahead.
    #[test]
    fn a_line_leg_runs_along_an_edge_only_where_it_reaches_it() {
        let bounded = leg(x_line(), Some(1.0));
        let along = |l: &Leg<f64, Line<f64>>, x0, x1| l.along(&x_segment(x0, x1), AT, b());
        assert!(along(&bounded, -3.0, -2.0).is_ok(), "wholly behind");
        assert!(along(&bounded, 2.0, 3.0).is_ok(), "wholly past");
        for (x0, x1, what) in [
            (0.25, 0.75, "inside"),
            (1.0, 2.0, "from the end"),
            (-1.0, 2.0, "across the leg"),
        ] {
            assert!(
                matches!(along(&bounded, x0, x1), Err(RayFault::Graze)),
                "{what}"
            );
        }
        let whole = leg(x_line(), None);
        assert!(along(&whole, -3.0, -2.0).is_ok(), "behind a whole leg");
        assert!(
            matches!(along(&whole, 2.0, 3.0), Err(RayFault::Graze)),
            "ahead of a whole leg"
        );
    }

    /// **A leg round a circle reads an edge on its circle by arc
    /// length**: a quarter-turn leg does not reach the arc over
    /// `[π, 3π/2]`, which lies past its end going round (its end at
    /// `3π/2` is a quarter turn behind the start, three quarters ahead),
    /// and runs along the arc over `[π/8, π/4]`. A whole turn runs along
    /// every arc of its circle.
    #[test]
    fn a_round_leg_reads_an_edge_on_its_circle_by_arc_length() {
        let quarter = leg(unit_round(), Some(FRAC_PI_2));
        assert!(
            quarter.along(&unit_arc(PI, 1.5 * PI), AT, b()).is_ok(),
            "past the end"
        );
        assert!(
            matches!(
                quarter.along(&unit_arc(PI / 8.0, PI / 4.0), AT, b()),
                Err(RayFault::Graze)
            ),
            "inside"
        );
        assert!(
            matches!(
                leg(unit_round(), None).along(&unit_arc(PI, 1.5 * PI), AT, b()),
                Err(RayFault::Graze)
            ),
            "a whole turn"
        );
    }

    /// A region whose edges read as `read` says, by the edge's cycle:
    /// the production [`Region::on_boundary`] over stubbed edge readings.
    struct Stubbed {
        edges: Vec<RegionEdge<f64>>,
        read: fn(usize) -> Result<bool, RegionRefusal>,
    }

    impl Region<f64> for Stubbed {
        fn edges(&self) -> &[RegionEdge<f64>] {
            &self.edges
        }
        fn edges_mut(&mut self) -> &mut Vec<RegionEdge<f64>> {
            &mut self.edges
        }
        fn on_edge(
            &self,
            edge: &RegionEdge<f64>,
            _: Point3<f64>,
            _: Band,
        ) -> Result<bool, RegionRefusal> {
            (self.read)(edge.cycle)
        }
    }

    fn in_band() -> Indeterminate {
        Indeterminate {
            margin: geom_core::MarginDiag::value(5e-9),
            band: b(),
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        }
    }

    /// **An edge holding the point answers past an edge in band**
    /// ([`Region::on_boundary`], `Any`), and an abort stops the climb.
    /// Two edges, read in order: the first in band, the second holding
    /// `p`, answers `true`; a first-refusal loop refused with the first's
    /// escalation. A wound-past-a-period edge ahead aborts whatever
    /// follows (`RegionRefusal::refusal`'s row 4), and two edges in band
    /// refuse with the escalation.
    #[test]
    fn an_edge_holding_the_point_answers_past_one_in_band() {
        let two = |read| Stubbed {
            edges: [0, 1]
                .map(|cycle| RegionEdge {
                    cycle,
                    ..x_segment(0.0, 1.0)
                })
                .into(),
            read,
        };
        let p = Point3::new(0.5, 0.0, 0.0);
        let kept_then_on: fn(usize) -> _ = |i| {
            if i == 0 {
                Err(RegionRefusal::Escalated(in_band()))
            } else {
                Ok(true)
            }
        };
        assert_eq!(
            two(kept_then_on).on_boundary(geom_core::test_support::StandIn::Reading, p, b()),
            Ok(true)
        );
        let abort_then_on: fn(usize) -> _ = |i| {
            if i == 0 {
                Err(RegionRefusal::WoundPastPeriod)
            } else {
                Ok(true)
            }
        };
        assert_eq!(
            two(abort_then_on).on_boundary(geom_core::test_support::StandIn::Reading, p, b()),
            Err(RegionRefusal::WoundPastPeriod)
        );
        let both_kept: fn(usize) -> _ = |_| Err(RegionRefusal::Escalated(in_band()));
        assert!(matches!(
            two(both_kept).on_boundary(geom_core::test_support::StandIn::Reading, p, b()),
            Err(RegionRefusal::Escalated(_))
        ));
    }
}

/// [`RegionRefusal::refusal`] as each variant's image in the point-in-solid
/// door stands (QML T4).
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod standing_rows {
    use geom_core::ladder::{Aborts, Refusal};
    use geom_core::{Band, Indeterminate, MarginDiag};

    use super::RegionRefusal;

    /// **Every variant stands as its point-in-solid image does**
    /// ([`RegionRefusal::refusal`]), the expected standing a `match` with
    /// no wildcard: changing a standing, or adding a variant without one
    /// here, goes red.
    #[test]
    fn a_region_refusal_stands_as_its_point_in_loop_image() {
        let diag = Indeterminate {
            margin: MarginDiag::value(5e-9),
            band: Band::new(1e-9, 1e-8).unwrap(),
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        let every = [
            RegionRefusal::Escalated(diag),
            RegionRefusal::RayExhausted,
            RegionRefusal::WoundPastPeriod,
            RegionRefusal::Unreadable(crate::test_support_samples::uncrossable()),
            RegionRefusal::CrossingUnread {
                r#loop: crate::entity::LoopKey::default(),
                edge: crate::entity::EdgeKey::default(),
            },
        ];
        for e in every {
            let want = match e {
                RegionRefusal::Escalated(diag) => Ok(Refusal::Margin(diag)),
                RegionRefusal::RayExhausted => Ok(Refusal::InBand),
                RegionRefusal::Unreadable(_) => Ok(Refusal::Limit),
                RegionRefusal::CrossingUnread { .. } => Ok(Refusal::Unsettled),
                RegionRefusal::WoundPastPeriod => Err(Aborts),
            };
            assert_eq!(e.refusal(), want, "{e:?}");
        }
    }
}
