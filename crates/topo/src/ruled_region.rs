//! **A cylinder or cone face's region, read from its boundary edges** —
//! the one reading both point doors take of such a face: the ray lane's
//! hit test and boundary pre-pass ([`crate::solid_contain`]) and the
//! pierce arm's landing test
//! ([`crate::contain::curved_face_containment`]). It is
//! [`crate::torus_region`]'s method on the two ruled quadrics, and their
//! easy case: every edge of such a face is a line, a circle or a planar
//! section, which lies in a plane, or a spline, which is crossed piece by
//! piece.
//!
//! An elliptic cylinder's face is read on the circular cylinder it is the
//! stretch of ([`Stretched`]), so everything below is of the image but the
//! boundary reading.
//!
//! # Method: the closest crossing along a path of rulings and parallels
//!
//! A cylinder's rulings are its lines parallel to the axis, a cone's are
//! its generators through the apex, and both surfaces' parallels are
//! their circles about the axis. The face is the side of its loops to
//! their left under its OUTWARD normal `N` (the implicit gradient with
//! the face's sense folded in), so at a point of an edge's interior with
//! traversal tangent `τ` the face lies along `N × τ`. The closest crossing
//! carries that reference to the query:
//!
//! 1. Walk a PATH from `p`: along its ruling either way, or round its
//!    parallel either way; or, where none settles, a ruling then a
//!    parallel (or the mirror) through a corner, aimed at a point of the
//!    boundary. Beside points already placed in the same region, a path to
//!    one of them that every edge stands clear of comes first
//!    ([`region::Path::Joined`]). A cone's generator toward the apex ENDS there: past it the
//!    line runs on the other nappe, which a path reaches only through the
//!    apex, and nothing about a face's side carries across that point.
//! 2. A line edge beside a ruling leg is read first for standing on one
//!    side of the leg's plane all along the leg
//!    ([`region::Course::clear_of`]): two rulings of a cone cross at its
//!    apex at a small angle, where no crossing's place is told, and an edge
//!    that stands clear crosses nothing. So is a parallel beside a parallel
//!    leg, by the distance between the two, and any edge by the region it
//!    can occupy, clear of the leg by more than twice the band
//!    ([`region::Leg::clear_of`]). Every other edge meets a leg where
//!    it crosses a surface through the leg square to the face
//!    ([`region::meetings`]), so an edge that stands off the face is met
//!    where its foot meets the leg. For a cylinder's parallel that is the
//!    parallel's plane, which cuts the surface in it alone; for a cone's it
//!    is the sphere about the apex, which cuts the cone in the parallel and
//!    its mirror on the other nappe (on a cone slender enough that its
//!    parallels' planes are all but square to it, the plane, what it leaves
//!    of the edge's stand held in the meeting's reach). A ruling's is
//!    its plane, through the axis, which cuts a cylinder in two rulings,
//!    the leg's and the opposite one, and a cone in two lines through the
//!    apex, each a generator on either nappe: four half-generators, of
//!    which the leg runs on one. So a root counts where it lies on the
//!    leg's own half-plane and nappe, read through the chart's channels. A
//!    cone's apex lies on every generator, and a generator toward it ends
//!    there ([`region::End::open`]), so a root at the apex
//!    is no crossing of it. A root within the band of an edge's end reads
//!    no side there. The legs start at `p`'s foot ([`region::QueryFoot`]).
//! 3. At the closest crossing along the path, the leg's heading against
//!    `N × τ` says whether the path leaves the face there (so `p` is in
//!    it) or enters it.
//!
//! An edge lying on a leg's own line or circle — the leg runs along it —
//! grazes where the leg reaches it.
//!
//! The paths read every loop of the face at once, rings included. An
//! edge both of whose sides are the face (a seam) is no boundary of it
//! and is left out, and a slit's two edges ([`region::mark_slits`]) are
//! read by the boundary pass alone, no path crossing them. Nothing is read in the chart: no azimuth window, no
//! height range, no period.
//!
//! # The apex
//!
//! The apex is a point like any other. A `p` within the band's zero of it
//! is read from it, along the generators aimed at the boundary's points
//! on both nappes. A `p` on a nappe on which no edge of the face lies is
//! outside the face: the face is bounded, so a part of it on that nappe
//! would have a boundary there, and every path from `p` stays on its
//! nappe. A spline edge may run on either nappe or through the apex onto
//! both, so it is read piece by piece, each off `p`'s nappe where it rises
//! no farther than the band's zero onto it: what lies there is the apex to
//! `p`, whose own nappe is decided.
//!
//! # The boundary first
//!
//! Before any path, `p` is read against every edge on its own carrier
//! ([`crate::region::circle_edge_hit`] for a circle or an ellipse,
//! [`crate::ray_walk::on_segment`] for a line,
//! [`crate::region::spline_edge_hit`] for a spline): on an edge, or within the
//! band of one of its ends, is the point on the boundary ([`None`]); in
//! the band of one refuses.
//!
//! # Grazing
//!
//! Past that, every reading is about one path ([`crate::ray_walk`]): a
//! closest crossing at a vertex, a tie with the closest crossing, a
//! crossing at the path's start or within the band of its corner or its
//! end, a tangency of a leg with an edge, a root or a component in
//! band, or a leg running along an edge grazes; a path that meets no edge gives nothing to read; and the next
//! is tried.
//!
//! # Predicates (meters)
//!
//! - `RuledRegionRead::Frame`: `p`'s distance from a cylinder's axis,
//!   on which every azimuth names a foot, or its foot's from a cone's
//!   apex, which reads `p` from the apex where it is `Zero`.
//! - `RuledRegionRead::Nappe`: which side of a cone's apex a point lies
//!   along the axis — `p`'s, a generator's target, a conic edge's middle,
//!   a line edge's end.
//! - `RuledRegionRead::SplineNappe`: how far onto `p`'s nappe a spline
//!   edge's piece rises over the apex, less the band's zero and
//!   escalation, so `Negative` says no farther than the zero.
//! - `RuledRegionRead::At`: a crossing's place along its leg, or an end
//!   of an edge on the leg's line, from the leg's start: arc length on a
//!   parallel, metres on a ruling.
//! - `RuledRegionRead::End`: a place along a leg against its end — a
//!   first leg's corner, or a generator's end at the apex.
//! - `RuledRegionRead::Corner`: an aimed ruling's run to its corner,
//!   which says the side of `p` the target's parallel lies.
//! - `RuledRegionRead::Order`: two crossings' places along the path.
//! - `RuledRegionRead::Cross`: the sine between the leg and the edge's
//!   face side at the closest crossing, at the face's scale.
//! - `RuledRegionRead::Component`: which of the curves a leg's square
//!   surface cuts from the face a root lies on, and an edge's offset from
//!   the leg's plane: anywhere on an edge parallel to it, and beside a
//!   ruling leg a line edge's at its two ends and at the two ends of its
//!   stretch along the leg; and a parallel's distance from a
//!   parallel leg, on the band padded by its own top.
//! - `curve_face_pose_*` and `curve_face_cross_*`: the roots, the
//!   plane door's class and their places (the curve × face pose's and
//!   crossing's rows).
//! - `RuledRegionRead::ArcSpan`, `ArcStraddle`, `Edge`, `EdgeLength` and
//!   the `Spline*` rows but `SplineNappe`: the boundary readings' rows.
//!
//! # Which bound makes each verdict sound
//!
//! A verdict is read only off a path whose every decision is definite;
//! every `Zero` below abandons the path and is never read as an answer,
//! and so does an edge on the leg's own line or circle. Where a leg meets
//! an edge is the crossing reading's root, sound under its own rows, on the
//! curve the component reads. That a line edge does not meet a ruling leg
//! at all is the component's offset, sound by the band's top: along the
//! edge the offset is affine, so past the band on one side at both ends of
//! a stretch it is past it on that side between them.
//!
//! - **at, end, corner, order**: positions along the path, in metres.
//! - **cross**: a sine times the face's scale (the cylinder's radius, a
//!   bound on the cone face's reach from its apex), the displacement the
//!   crossing angle buys within that scale of the crossing.

use geom_core::{Band, Decide, Margin, Point3, Sign, Vec3};

use geom_brep::curve_pair::on_surface::{Charted, SurfaceCurve};

use crate::body::Body;
use crate::containment::ConicRows;
use crate::entity::FaceKey;
use crate::ray_walk::{self, RayFault, SegmentRows};
use crate::read_as::{AsStored, ReadAs};
use crate::region::{
    self, End, Fault, LegFamily, Legs, Line, Paths, QueryFoot, Region, RegionEdge, RegionRefusal,
    Round, circle_edge_hit, in_band, spline_edge_hit, targets,
};
use crate::solid_contain::PointInSolidError;
use crate::spline_arc::SplineArc;
use crate::stands::Strict;
use crate::validate::decide;

geom_core::decisions! {
    /// Where a point lies against a cylinder or cone face's boundary, in
    /// its chart.
    pub enum RuledRegionRead {
        /// A point is on the face's boundary, asked of every edge together.
        OnBoundary,
        /// Whether a point off the boundary is in the face, whichever ray
        /// read it.
        Read,
        /// The point is at a leg's end.
        End,
        /// The point stands off the axis, so its azimuth is one.
        Frame,
        /// The point is on the face's nappe.
        Nappe,
        /// How far onto the point's nappe a spline edge's piece rises over
        /// the apex, less the band's zero and escalation.
        SplineNappe,
        /// A leg meets a boundary corner.
        Corner,
        /// The point is on an edge.
        At,
        /// A leg crosses an edge.
        Component,
        /// Which of two crossings comes first.
        Order,
        /// Which way a leg crosses an edge.
        Cross,
        /// A straight edge has a length.
        EdgeLength,
        /// The point is on a straight edge.
        Edge,
        /// A conic edge's span holds the point.
        ArcSpan,
        /// A conic span's two readings disagree.
        ArcStraddle,
        /// A conic edge winds past a whole turn.
        ArcWound,
        /// The point is an end of a spline edge.
        SplineEnd,
        /// The point is clear of a piece of a spline edge.
        SplineClear,
        /// The point is on a spline edge.
        SplineOn,
        /// A piece of a spline edge is a point within the band.
        SplineLeaf,
    }
}

/// A conic edge's boundary reading's rows (module docs).
const BOUNDARY: ConicRows<RuledRegionRead> = crate::rows::RULED_REGION_CONIC;

/// A line edge's boundary reading's rows ([`ray_walk::on_segment`]).
const LINE: SegmentRows<RuledRegionRead> = crate::rows::RULED_REGION_LINE;

/// The surface a ruled face lies on.
#[derive(Clone, Copy, Debug)]
enum Ruled<T: geom_core::Real> {
    /// Rulings parallel to the axis, at `radius` from it.
    Cylinder {
        origin: Point3<T>,
        axis: Vec3<T>,
        radius: T,
        u_ref: Vec3<T>,
        /// The frame the fields are read from, held as stored.
        frame: geom::Frame<T>,
    },
    /// Generators through `apex` at `slope` off the axis.
    Cone {
        apex: Point3<T>,
        axis: Vec3<T>,
        slope: geom::ConeSlope<T>,
        u_ref: Vec3<T>,
        /// The frame the fields are read from, held as stored.
        frame: geom::Frame<T>,
    },
}

impl<T: Decide> Ruled<T> {
    /// The point the axis frame is measured from: the cylinder's origin,
    /// the cone's apex.
    fn base(&self) -> Point3<T> {
        match *self {
            Self::Cylinder { origin, .. } => origin,
            Self::Cone { apex, .. } => apex,
        }
    }

    fn axis(&self) -> Vec3<T> {
        match *self {
            Self::Cylinder { axis, .. } | Self::Cone { axis, .. } => axis,
        }
    }

    fn u_ref(&self) -> Vec3<T> {
        match *self {
            Self::Cylinder { u_ref, .. } | Self::Cone { u_ref, .. } => u_ref,
        }
    }

    /// The surface's frame, as it is stored.
    fn frame(&self) -> geom::Frame<T> {
        match *self {
            Self::Cylinder { frame, .. } | Self::Cone { frame, .. } => frame,
        }
    }

    /// A cylinder's or a cone's own fields, or `None` on any other
    /// surface.
    fn of(surface: &geom::Surface<T>) -> Option<Self> {
        Some(match *surface {
            geom::Surface::Cylinder { frame, radius } => {
                let (origin, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                Self::Cylinder {
                    origin,
                    axis,
                    radius: radius.get(),
                    u_ref,
                    frame,
                }
            }
            geom::Surface::Cone(cone) => {
                let frame = cone.held_frame();
                let slope = cone.slope();
                let (apex, axis, u_ref) = (cone.apex(), frame.axis(), frame.u_ref());
                Self::Cone {
                    apex,
                    axis,
                    slope,
                    u_ref,
                    frame,
                }
            }
            _ => return None,
        })
    }
}

/// **An elliptic cylinder's face, read on the round wall it is the
/// stretch of** ([`geom_brep::RoundWall`]): the region's surface and edges
/// are the image's, and `own` holds each edge's own carrier.
///
/// The stretch keeps which side of an edge a point is on, so the paths are
/// walked on the image, where the parallels are circles. It does not keep
/// distance, so whether the point is on an edge is read on the wall, on
/// the edge's own carrier; every other coincidence a path decides (a
/// crossing at a vertex, a tie, a graze) only sets that path aside.
#[derive(Clone, Debug)]
struct Stretched<T: geom_core::Real> {
    wall: geom_brep::RoundWall<T>,
    own: std::collections::BTreeMap<crate::entity::EdgeKey, geom::Curve3<T>>,
}

impl<T: Decide> Stretched<T> {
    /// `edges` taken to their images on `wall`, their own carriers kept;
    /// `None` where one's image is not read on `band`.
    fn of(wall: geom_brep::RoundWall<T>, edges: &mut [Edge<T>], band: Band) -> Option<Self> {
        let mut own = std::collections::BTreeMap::new();
        for e in edges {
            let image = wall.curve(&e.carrier, band)?;
            own.insert(e.edge, core::mem::replace(&mut e.carrier, image));
            e.covered = Default::default();
        }
        Some(Self { wall, own })
    }
}

/// A trimmed cylinder or cone face's boundary: every edge of every loop,
/// each with the direction its loop traverses it.
#[derive(Clone, Debug)]
pub(crate) struct RuledFaceRegion<T: geom_core::Real> {
    /// The face's surface record, its key and surface: every leg is
    /// charted on it and every edge keyed by it.
    charted: Charted<T>,
    /// The record's surface's own fields ([`Ruled::of`]).
    surface: Ruled<T>,
    /// The face's sense bit: `false` points its outward normal at the
    /// axis.
    sense: geom_brep::FaceSense,
    /// The face's reach: the cylinder's radius, or the cone face's ball
    /// about the apex. Its scale is the lever of the crossing's sine.
    reach: RuledReach<T>,
    edges: Vec<Edge<T>>,
    /// Where the face's own surface is an elliptic cylinder.
    stretched: Option<Stretched<T>>,
}

#[cfg(test)]
impl RuledFaceRegion<f64> {
    /// The region on `surface`, a cylinder or a cone, that `edges` bound, a
    /// cone's within `scale` of its apex.
    #[allow(clippy::unwrap_used)]
    pub(crate) fn fixture(surface: &geom::Surface<f64>, edges: Vec<Edge<f64>>, scale: f64) -> Self {
        let charted = Charted::record(Default::default(), surface);
        let surface = Ruled::of(surface).unwrap();
        let reach = match surface {
            Ruled::Cylinder { radius, .. } => RuledReach::Radius(radius),
            Ruled::Cone { apex, .. } => {
                RuledReach::Apex(geom_brep::ExtentBall::fixture(apex, scale))
            }
        };
        Self {
            charted,
            surface,
            sense: geom_brep::FaceSense::ALONG,
            reach,
            edges,
            stretched: None,
        }
    }
}

/// **A ruled face's reach** ([`RuledFaceRegion`]): the cylinder's
/// radius, or the ball about the cone's apex holding the face, out to
/// its boundary edges' covers' far distance from the apex, never under
/// it.
#[derive(Clone, Copy, Debug)]
pub(crate) enum RuledReach<T: geom_core::Real> {
    /// A wall's radius.
    Radius(T),
    /// A cone face's ball about the apex.
    Apex(geom_brep::ExtentBall<T>),
}

impl<T: geom_core::Real> RuledReach<T> {
    /// The face's scale: the wall's radius, or the apex ball's radius.
    pub(crate) fn scale(self) -> T {
        match self {
            Self::Radius(r) => r,
            Self::Apex(ball) => ball.radius(),
        }
    }
}

/// One boundary edge: a line, a circle, an ellipse or a spline.
type Edge<T> = RegionEdge<T>;

/// The edge kinds the region reads, on a cylinder and on a cone.
const ADMITS: [geom::CurveKind; 4] = [
    geom::CurveKind::Line,
    geom::CurveKind::Circle,
    geom::CurveKind::Ellipse,
    geom::CurveKind::Nurbs,
];

/// A leg's course: a parallel, or a ruling.
#[derive(Clone, Copy)]
pub(crate) enum LegShape<T: geom_core::Real> {
    /// A parallel, run along increasing angle.
    Parallel(Round<T>),
    /// A ruling's line.
    Ruling(Line<T>),
}

impl<T: Decide> region::Placing<T> for LegShape<T> {
    fn place<N: geom_core::decision::Names>(
        &self,
        y: Point3<T>,
        at: N,
        band: Band,
    ) -> Result<Option<T>, Fault> {
        match self {
            Self::Parallel(round) => round.place(y, at, band),
            Self::Ruling(line) => line.place(y, at, band),
        }
    }

    fn reach<N: geom_core::decision::Names>(
        &self,
        y: Point3<T>,
        at: N,
        band: Band,
    ) -> Result<Option<T>, Fault> {
        match self {
            Self::Parallel(round) => round.reach(y, at, band),
            Self::Ruling(line) => line.reach(y, at, band),
        }
    }

    fn heading(&self, y: Point3<T>) -> Vec3<T> {
        match self {
            Self::Parallel(round) => round.heading(y),
            Self::Ruling(line) => line.heading(y),
        }
    }
}

impl<T: Decide> region::Course<T> for LegShape<T> {
    fn values(&self) -> region::Places<T::Value> {
        match self {
            Self::Parallel(round) => round.values(),
            Self::Ruling(line) => line.values(),
        }
    }

    fn curve(&self) -> SurfaceCurve<T> {
        match self {
            Self::Parallel(round) => round.curve(),
            Self::Ruling(line) => line.curve(),
        }
    }

    fn span(&self) -> ((T, T), bool) {
        match self {
            Self::Parallel(round) => round.span(),
            Self::Ruling(line) => line.span(),
        }
    }

    fn clear_of<N: geom_core::Names>(
        &self,
        edge: &Edge<T>,
        end: Option<T>,
        row: N,
        band: Band,
    ) -> bool {
        match self {
            Self::Parallel(round) => round.clear_of(edge, end, row, band),
            Self::Ruling(line) => line.clear_of(edge, end, row, band),
        }
    }
}

/// One leg of a path, along a parallel or a ruling.
type Leg<T> = region::Leg<T, LegShape<T>>;

/// `face`'s region on its cylinder of either kind or cone, or `None` when
/// an edge of it is not a line, a circle, an ellipse or a spline: a
/// spiric. An elliptic cylinder's is read on its round image
/// ([`Stretched`]), and is `None` too where an edge's image is not read on
/// `band`.
/// A line, circle or ellipse is taken as a ruling, a parallel or a plane
/// section of the surface, and a spline as a curve on it, unchecked; a
/// spline is crossed by the curve × face table's ring composite
/// ([`region::meetings`]). The premise is that every edge lies on the face's
/// surface, as a line on a cylinder or a cone is then a ruling and a
/// conic a plane section: tier 3 places each edge on both its faces'
/// carriers at rest (at a dual, [`crate::OverBase`]'s "A tier-3 premise at a dual"), and on the
/// reduction's working copies an edge a face gains is a section of its carrier with the other
/// operand's, on both by construction.
///
/// `None` too where [`region::boundary`] reads a gap in the boundary.
///
/// # Errors
///
/// [`PointInSolidError::CorruptFace`] for a surface that is neither a
/// cylinder nor a cone; a face with no outline as [`region::boundary`]
/// refuses it.
///
/// # Panics
///
/// Where `face`, a face the kernel enumerated, or a boundary edge's
/// curve does not resolve (D2 row 4): a torn
/// curve is not null scaffolding. The links hold at rest and, on the
/// reduction's working copies, by
/// [`crate::live::OPERATORS_KEEP_LINKS`].
pub(crate) fn ruled_face_region<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Result<Option<RuledFaceRegion<T>>, PointInSolidError> {
    ruled_face_region_as::<AsStored, T>(body, face, band)
}

/// [`ruled_face_region`], read as `A` takes the body.
///
/// # Errors
///
/// As [`ruled_face_region`].
///
/// # Panics
///
/// As [`ruled_face_region`].
pub(crate) fn ruled_face_region_as<A: ReadAs<T, At: Decide>, T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Result<Option<RuledFaceRegion<A::At>>, PointInSolidError> {
    let corrupt = || PointInSolidError::CorruptFace { face };
    let f = body.proven_face(face);
    let stored = f
        .surface()
        .map_err(|_| PointInSolidError::PendingFace { face })?;
    let stored = &*A::surface(stored);
    let stretch = match stored {
        geom::Surface::EllipticCylinder { .. } => geom_brep::RoundWall::of(stored),
        _ => None,
    };
    let round = stretch.as_ref().map(geom_brep::RoundWall::cylinder);
    let read_on = round.as_ref().unwrap_or(stored);
    let surface = Ruled::of(read_on).ok_or_else(corrupt)?;
    let Some(mut edges) = region::boundary::<A, T>(body, face, &ADMITS)? else {
        return Ok(None);
    };
    // Read for a cone alone: a wall's reach is its radius.
    // cover-reader: two-sided — each boundary edge's cover bounds a ruled face's scale, the lever of its crossing sines: every Zero abandons the path, and a decided sine places a crossing, so a bigger cover places crossings the true scale reads in band, a smaller one abandons paths it decides
    let covers = edges
        .iter()
        .map(|e| crate::cover::edge_cover_as::<A, T>(body, e.edge));
    let reach = reach_bound(&surface, covers);
    let stretched = match stretch {
        None => None,
        Some(wall) => match Stretched::of(wall, &mut edges, band) {
            Some(stretched) => Some(stretched),
            None => return Ok(None),
        },
    };
    Ok(Some(RuledFaceRegion {
        charted: Charted::held(f.record().surface, read_on.clone()),
        stretched,
        surface,
        sense: f.sense(),
        reach,
        edges,
    }))
}

/// **A ruled face's reach** ([`RuledReach`]): the cylinder's radius, or
/// the ball about the cone's apex holding its boundary edges' covers
/// ([`crate::cover::edge_cover`], one per edge in `covers`), their
/// hull's far distance from the apex, never under the face's reach. An
/// edge with no cover (its carrier's reading refuses, or an end vertex
/// is not a finite point) makes it the poison ball, which the readings
/// levered at its scale escalate. The boundary was read certified, so no
/// edge of it is null scaffolding.
fn reach_bound<T: Decide>(
    surface: &Ruled<T>,
    covers: impl Iterator<Item = Result<geom::cover::Cover<T>, crate::cover::EdgeUncovered>>,
) -> RuledReach<T> {
    match *surface {
        Ruled::Cylinder { radius, .. } => RuledReach::Radius(radius),
        Ruled::Cone { apex, .. } => {
            let hull = covers
                .collect::<Result<Vec<_>, _>>()
                .ok()
                .and_then(|covers| covers.into_iter().reduce(geom::cover::Cover::hull));
            RuledReach::Apex(geom_brep::ExtentBall::of_cover_from(hull.as_ref(), apex))
        }
    }
}

impl<T: Decide> RuledFaceRegion<T> {
    /// Is `p`, a point on the cylinder or cone, in the face: `Some(true)`
    /// inside, `Some(false)` outside, `None` on its boundary (module docs).
    ///
    /// # Errors
    ///
    /// [`RegionRefusal`]: `p` in the band of an edge, `p`'s distance from
    /// the axis or the apex in band, a `p` off a cone's apex whose height over
    /// it does not say its nappe, no path decided ([`ray_walk::walk`]),
    /// or an arc that bounds nothing.
    pub(crate) fn contains(&self, p: Point3<T>, band: Band) -> Result<Option<bool>, RegionRefusal>
    where
        T: geom_brep::ScalarLanes,
    {
        self.contains_beside(p, &[], band)
    }

    /// [`Self::contains`], beside points of the surface that this region
    /// has `placed` ([`region::Path::Joined`]).
    ///
    /// # Errors
    ///
    /// As [`Self::contains`].
    pub(crate) fn contains_beside(
        &self,
        p: Point3<T>,
        placed: &[region::Placed<T>],
        band: Band,
    ) -> Result<Option<bool>, RegionRefusal>
    where
        T: geom_brep::ScalarLanes,
    {
        let esc = RegionRefusal::Escalated;
        // Every path is walked on the image, from the query and from the
        // points placed before it alike.
        let image = |p| self.stretched.as_ref().map_or(p, |s| s.wall.point(p));
        let p = image(p);
        let placed: Vec<_> = placed
            .iter()
            .map(|&region::Placed { at, side }| region::Placed {
                at: image(at),
                side,
            })
            .collect();
        // A point on a cylinder's axis has no foot of its own: every
        // azimuth names one, so it is refused before any foot is read.
        if let Ruled::Cylinder { .. } = self.surface {
            let (x, y, _) = self.frame().local(p);
            let rho = (x.powi(2) + y.powi(2)).sqrt();
            crate::validate::decide_positive(RuledRegionRead::Frame, Margin::of(rho), band)
                .map_err(|e| esc(e.erased()))?;
        }
        let foot = QueryFoot::read(self.charted.surface(), p, band);
        // A cone's boundary and apex are read at `p`'s own foot. Where its
        // height does not say its nappe, that is the nearer nappe's, and the
        // chart's is on the opening one by convention ([`QueryFoot::read`]),
        // where an edge near it is none that is near `p`.
        let near = match self.surface {
            Ruled::Cylinder { .. } => foot.at(),
            Ruled::Cone { .. } => {
                let own = self.charted.surface().foot(p);
                own.unwrap_or_else(|| foot.at())
            }
        };
        // The boundary is read on the face's own surface.
        let at = self
            .stretched
            .as_ref()
            .map_or(near, |s| s.wall.preimage(near));
        if self.on_boundary(RuledRegionRead::OnBoundary, at, band)? {
            return Ok(None);
        }
        let exhausted = || RegionRefusal::RayExhausted;
        let at_apex = match self.surface {
            Ruled::Cylinder { .. } => false,
            Ruled::Cone { apex, .. } => {
                decide(
                    RuledRegionRead::Frame,
                    Margin::of((near - apex).norm()),
                    band,
                )
                .map_err(|e| esc(e.erased()))?
                    == Sign::Zero
            }
        };
        if at_apex {
            return ray_walk::walk(
                <Self as region::Legs<T>>::READ,
                targets(&self.edges),
                |target| {
                    region::read_leg(self, &self.apex_generator(target, band)?, band)
                        .map(Strict::of_inside)
                },
                exhausted,
            )
            .map(|side| Some(side == Strict::In));
        }
        if let Ruled::Cone { .. } = self.surface {
            // **The nappe is `p`'s own, by its height.** Where that does not
            // decide it, the height of the chart's foot says nothing of `p`:
            // read there, a face on the mirror nappe is answered as one with
            // no edge near `p`.
            let (own, margin) = self.nappe_reported(p, band)?;
            // Where it does and the chart's own reading of it, a rounding
            // away, did not, the foot may stand on the other nappe, and no
            // path from there is `p`'s: the height is as good as in band.
            if self.nappe(foot.at(), band)? != own {
                return Err(esc(geom_core::Indeterminate {
                    margin,
                    band,
                    predicate: RuledRegionRead::Nappe.erased(),
                    terminal_sliver: false,
                }));
            }
            if !self.reaches_nappe(own, band)? {
                return Ok(Some(false));
            }
        }
        region::walk(self, foot, &placed, band).map(Some)
    }

    /// A cone face's ball about the apex, which holds the face; `None`
    /// on a cylinder.
    pub(crate) fn apex_ball(&self) -> Option<geom_brep::ExtentBall<T>> {
        match self.reach {
            RuledReach::Apex(ball) => Some(ball),
            RuledReach::Radius(_) => None,
        }
    }

    /// A point of the face's surface the side-at-infinity reader may aim
    /// at: the mean of the boundary's middle points, carried onto the
    /// surface along its parallel, or onto the surface's reference
    /// azimuth where that mean is on the axis (a full band whose rims
    /// start half a turn apart). It need not lie in the face; it only
    /// steers. `None` for a face with no boundary edge, which offers no
    /// aim.
    pub(crate) fn aim(&self) -> Option<Point3<T>> {
        let base = self.surface.base();
        let first = self.edges.first()?;
        let middle = |e: &Edge<T>| e.at(geom::mid_param(e.t0, e.t1)) - base;
        let (sum, n) = self.edges[1..]
            .iter()
            .fold((middle(first), T::one()), |(sum, n), e| {
                (sum + middle(e), n + T::one())
            });
        let mean = sum / n;
        let axis = self.surface.axis();
        let h = mean.dot(axis);
        let radial = mean - axis * h;
        let rho = radial.norm();
        // Evaluation, not a decision: the meridian only steers.
        let on_axis = rho.select_le_zero(T::one(), T::zero());
        let dir = radial / rho.select_le_zero(T::one(), rho) + self.surface.u_ref() * on_axis;
        let at = match self.surface {
            Ruled::Cylinder { radius, .. } => radius,
            Ruled::Cone { slope, .. } => h.abs() * slope.get(),
        };
        let aim = base + axis * h + dir * at;
        Some(
            self.stretched
                .as_ref()
                .map_or(aim, |s| s.wall.preimage(aim)),
        )
    }

    /// Whether any edge may lie on the nappe `own` of the cone, the query's
    /// (`true` the opening one): one not definitely on the other. A spline is read over its whole run
    /// ([`Self::rises_onto`]). A conic edge, a bounded plane section,
    /// lies on one nappe and is read at its middle. A line edge, a
    /// generator, may run through the apex onto both and is read at its
    /// two ends: a segment lies on its ends' nappes and the apex, which
    /// is on neither, so an end within the band's zero of the apex says
    /// nothing. Whatever of the edge lies on that nappe within that zero
    /// bounds nothing as far from the apex as the query, which its own nappe
    /// reading places clear of it.
    fn reaches_nappe(&self, own: bool, band: Band) -> Result<bool, RegionRefusal> {
        for edge in &self.edges {
            if let geom::Curve3::Nurbs(ref spline) = edge.carrier {
                if self.rises_onto(spline, edge, own, band) {
                    return Ok(true);
                }
                continue;
            }
            let (points, at_apex_says_nothing) = if edge.carrier.is_curved() {
                (vec![edge.at(geom::mid_param(edge.t0, edge.t1))], false)
            } else {
                (vec![edge.at(edge.t0), edge.at(edge.t1)], true)
            };
            for y in points {
                match decide(
                    RuledRegionRead::Nappe,
                    Margin::of((y - self.surface.base()).dot(self.surface.axis())),
                    band,
                ) {
                    Ok(Sign::Positive) if !own => {}
                    Ok(Sign::Negative) if own => {}
                    Ok(Sign::Zero) if at_apex_says_nothing => {}
                    _ => return Ok(true),
                }
            }
        }
        Ok(false)
    }

    /// Whether the spline edge may run on the nappe `own` past the band's
    /// zero of the apex: `false` only where every piece's control net,
    /// which holds the piece, rises no farther onto it. An edge of the
    /// other nappe that ends at the apex rises to it and no farther, so
    /// the margin is the height less the zero and the escalation, which
    /// decides `Negative` there and on every piece beside it; the height
    /// alone reads those in band. An edge the reading does not place may
    /// run there: the paths are sound with no word from here, and only
    /// the answer "outside" rests on this one.
    fn rises_onto(
        &self,
        spline: &std::sync::Arc<geom::NurbsCurve3<T>>,
        edge: &Edge<T>,
        own: bool,
        band: Band,
    ) -> bool {
        let axis = self.surface.axis();
        let up = if own { axis } else { -axis };
        let slack = band.zero_width().at::<T>() + band.escalate_width().at::<T>();
        let ceiling = self.surface.base() + up * slack;
        SplineArc::new(spline, (edge.t0, edge.t1))
            .is_none_or(|arc| !arc.short_of_as(RuledRegionRead::SplineNappe, ceiling, up, band))
    }

    /// Which nappe of the cone `a`, a point clear of the apex, lies on:
    /// `true` the opening one.
    fn nappe(&self, a: Point3<T>, band: Band) -> Result<bool, RegionRefusal> {
        self.nappe_reported(a, band).map(|(opening, _)| opening)
    }

    /// [`Self::nappe`], and the margin that decided it.
    fn nappe_reported(
        &self,
        a: Point3<T>,
        band: Band,
    ) -> Result<(bool, geom_core::MarginDiag), RegionRefusal> {
        let h = (a - self.surface.base()).dot(self.surface.axis());
        geom_core::k_stats::decide_nonzero_reported(RuledRegionRead::Nappe, Margin::of(h), band)
            .map(|(sign, margin)| (sign == geom_core::NonzeroSign::Positive, margin))
            .map_err(|e| RegionRefusal::Escalated(e.erased()))
    }

    /// This region, each edge's own carrier on a stretched wall keeping what
    /// it reads ([`geom::Curve3::with_span_memo`]): whether a point is on the
    /// edge is read there.
    pub(crate) fn keeping_own(mut self) -> Self {
        if let Some(stretched) = &mut self.stretched {
            for own in stretched.own.values_mut() {
                *own = own.with_span_memo();
            }
        }
        self
    }

    /// The surface's frame, as the face's surface stores it: nothing
    /// re-minted.
    fn frame(&self) -> geom::Frame<T> {
        self.surface.frame()
    }

    /// The parallel through `p`, run `forward` (right-handed about the
    /// axis) or back: at the surface's own radius at `p`'s height.
    fn parallel(&self, p: QueryFoot<T>, forward: bool) -> Result<Leg<T>, Fault> {
        let curve = SurfaceCurve::parallel(&self.charted, p.uv(), forward)
            .and_then(|c| c.starting_at(p.at()));
        Ok(Leg::whole(LegShape::Parallel(Round::on(region::built(
            curve,
        )?))))
    }

    /// The ruling through `p`, a point clear of a cone's apex on the
    /// nappe `opening`, run `outward` or back; back toward a cone's apex
    /// it ends there.
    fn ruling(&self, p: QueryFoot<T>, opening: bool, outward: bool) -> Result<Leg<T>, Fault> {
        let end = match self.surface {
            Ruled::Cylinder { .. } => None,
            Ruled::Cone { apex, .. } => (!outward).then(|| (p.at() - apex).norm()),
        };
        let curve = SurfaceCurve::ruling(&self.charted, p.uv(), opening, outward);
        Ok(Leg {
            course: LegShape::Ruling(Line::on(region::built(curve)?)),
            end: end.map(|place| End {
                place,
                row: RuledRegionRead::End.erased(),
                open: true,
            }),
        })
    }

    /// From a `p` at the cone's apex, the generator through `target`: it
    /// starts at the apex, the foot at the target's azimuth and no slant.
    fn apex_generator(&self, target: Point3<T>, band: Band) -> Result<Leg<T>, Fault> {
        if !matches!(self.surface, Ruled::Cone { .. }) {
            unreachable!("only a cone has an apex")
        }
        // A target at the apex's level gives no generator to run.
        let opening = self.nappe(target, band).map_err(|_| RayFault::Unread)?;
        let surface = self.charted.surface();
        let target = QueryFoot::read(surface, target, band);
        let curve = SurfaceCurve::from_apex(&self.charted, target.uv(), opening);
        Ok(Leg::whole(LegShape::Ruling(Line::on(region::built(
            curve,
        )?))))
    }
}

impl<T: geom::StoresFoot> Region<T> for RuledFaceRegion<T> {
    fn edges(&self) -> &[Edge<T>] {
        &self.edges
    }

    fn edges_mut(&mut self) -> &mut Vec<Edge<T>> {
        &mut self.edges
    }

    /// A line as a segment ([`ray_walk::on_segment`]), a conic on its
    /// own carrier, a spline by its contact ([`spline_edge_hit`]).
    /// On an elliptic cylinder, both on the wall ([`Stretched`]).
    fn on_edge(&self, edge: &Edge<T>, p: Point3<T>, band: Band) -> Result<bool, RegionRefusal> {
        let own = self.stretched.as_ref().and_then(|s| {
            let carrier = s.own.get(&edge.edge)?.clone();
            Some(Edge {
                carrier,
                covered: Default::default(),
                ..edge.clone()
            })
        });
        let edge = own.as_ref().unwrap_or(edge);
        if let geom::Curve3::Nurbs(ref spline) = edge.carrier {
            spline_edge_hit(spline, edge, crate::rows::RULED_REGION_SPLINE, p, band)
        } else if edge.carrier.is_curved() {
            circle_edge_hit(&edge.carrier, edge.turn.as_ref(), BOUNDARY, p, band)
        } else {
            ray_walk::on_segment(edge.at(edge.t0), edge.at(edge.t1), p, &LINE, band)
                .map_err(RegionRefusal::Escalated)
        }
    }
}

impl<T: geom::StoresFoot> Paths<T> for RuledFaceRegion<T> {
    /// A cone's rulings first: a conic edge is read across a ruling's
    /// plane in closed form, and across the sphere square to the cone
    /// along a parallel by a walk.
    fn families(&self) -> [LegFamily; 2] {
        match self.surface {
            Ruled::Cylinder { .. } => [LegFamily::Parallels, LegFamily::Crossing],
            Ruled::Cone { .. } => [LegFamily::Crossing, LegFamily::Parallels],
        }
    }

    /// `p`'s parallel, or its ruling run `forward` outward.
    fn single(
        &self,
        p: QueryFoot<T>,
        family: LegFamily,
        forward: bool,
        band: Band,
    ) -> Result<Leg<T>, Fault> {
        match family {
            LegFamily::Parallels => self.parallel(p, forward),
            LegFamily::Crossing => self.ruling(p, self.opening(p, band)?, forward),
        }
    }

    /// A first leg from `p` to a corner on `target`'s ruling
    /// (`first` the parallels, round `p`'s) or parallel (along `p`'s
    /// ruling), then the other family's leg through the corner: the
    /// corner at `target`'s azimuth and `p`'s height, or `p`'s azimuth
    /// and `target`'s height (a cone's on `p`'s nappe at `target`'s reach
    /// from the apex).
    fn aimed(
        &self,
        p: QueryFoot<T>,
        target: Point3<T>,
        first: LegFamily,
        first_forward: bool,
        then_forward: bool,
        band: Band,
    ) -> Result<(LegShape<T>, End<T>, impl FnOnce() -> Result<Leg<T>, Fault>), Fault> {
        let surface = self.charted.surface();
        let opening = self.opening(p, band)?;
        let (up, vp) = (p.uv().x, p.uv().y);
        // Both corners lie on `p`'s nappe, so the path does too, wherever
        // the target lies: it only steers.
        let (leg, end, corner) = if first == LegFamily::Parallels {
            let ut = QueryFoot::read(surface, target, band).uv().x;
            let corner = QueryFoot::of_chart(surface, geom_core::Point2::new(ut, vp));
            let LegShape::Parallel(round) = self.parallel(p, first_forward)?.course else {
                unreachable!("a parallel leg is round")
            };
            (LegShape::Parallel(round), round.arc(corner.at()), corner)
        } else {
            // Along `p`'s ruling to `target`'s parallel: the side it lies
            // is decided, and a target on `p`'s own parallel is the
            // parallel's to read.
            let vt = region::level(surface, target, band);
            let (v, gap) = match self.surface {
                Ruled::Cylinder { .. } => (vt, vt - vp),
                Ruled::Cone { .. } => {
                    let reach = vt.abs();
                    (
                        if opening { reach } else { T::zero() - reach },
                        reach - vp.abs(),
                    )
                }
            };
            let corner = QueryFoot::of_chart(surface, geom_core::Point2::new(up, v));
            let outward = match decide(RuledRegionRead::Corner, Margin::of(gap), band)
                .map_err(|e| in_band(e.erased()))?
            {
                Sign::Positive => true,
                Sign::Negative => false,
                Sign::Zero => return Err(RayFault::Unread),
            };
            // The corner lies short of the apex: the leg ends there.
            (self.ruling(p, opening, outward)?.course, gap.abs(), corner)
        };
        let then = move || match first {
            LegFamily::Parallels => self.ruling(corner, opening, then_forward),
            LegFamily::Crossing => self.parallel(corner, then_forward),
        };
        Ok((
            leg,
            End {
                place: end,
                row: RuledRegionRead::End.erased(),
                open: false,
            },
            then,
        ))
    }
}

impl<T: Decide> RuledFaceRegion<T> {
    /// Which nappe `p` lies on (`true` the opening one, and every
    /// cylinder point).
    fn opening(&self, p: QueryFoot<T>, band: Band) -> Result<bool, Fault> {
        match self.surface {
            Ruled::Cylinder { .. } => Ok(true),
            Ruled::Cone { .. } => self.nappe(p.at(), band).map_err(RayFault::InBand),
        }
    }
}

impl<T: geom::StoresFoot> Legs<T> for RuledFaceRegion<T> {
    type Course = LegShape<T>;

    type Row = RuledRegionRead;

    const AT: RuledRegionRead = RuledRegionRead::At;

    const READ: RuledRegionRead = RuledRegionRead::Read;

    const COMPONENT: RuledRegionRead = RuledRegionRead::Component;

    const SIDE_ROWS: (RuledRegionRead, RuledRegionRead) =
        (RuledRegionRead::Order, RuledRegionRead::Cross);

    fn lever(&self) -> T {
        self.reach.scale()
    }

    fn charted(&self) -> &Charted<T> {
        &self.charted
    }

    fn outward(&self, y: Point3<T>) -> Vec3<T> {
        geom_brep::implicit_outward_normal(self.charted.surface(), self.sense, y).vec()
    }

    fn outward_value(&self, y: Point3<T::Value>) -> Vec3<T::Value> {
        let surface = self.charted.surface().value_view();
        geom_brep::implicit_outward_normal(&surface, self.sense, y).vec()
    }
}

#[cfg(test)]
#[path = "ruled_region_rows.rs"]
mod ruled_region_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
#[path = "cone_stand_rows.rs"]
mod cone_stand_rows;
