//! **A trimmed sphere face's region, read from its boundary arcs** — the
//! one reading both point doors take of a sphere face that is not closed
//! on its own surface: the ray lane's hit test and boundary pre-pass
//! ([`crate::solid_contain`]) and the pierce arm's landing test
//! ([`crate::contain::curved_face_containment`]).
//!
//! # Method: the closest crossing along a great circle
//!
//! Every boundary edge of such a face is an arc of a curve on the
//! sphere: a circle (a plane's section of it), or a spline (the fitted
//! section another surface leaves on it, a cylinder's or a cone's off
//! the centre, a torus's). The face is the side of its loops to their
//! left under its OUTWARD normal `N = σ·(p − c)/R` (`σ` the sense bit) —
//! the convention the flux lane's Gauss–Bonnet area reads
//! (`geom_brep::props`' sphere circle loop) — so at a point of an arc's
//! interior with traversal tangent `τ`, the face lies along `N × τ`.
//! That is a reference with no chart in it, and the closest crossing
//! carries it to the query, as the solid door's own rays do:
//!
//! 1. Cast a geodesic RAY from `p` along a tangent direction `t`: the
//!    great circle `cos s·p̂ + sin s·t`, `s ∈ (0, 2π)`, in the plane
//!    through the centre with normal `ĝ = p̂ × t`.
//! 2. Every arc of every loop meets the ray where the arc crosses the
//!    ray's plane ([`region::meetings`], through the plane door, a
//!    spline's piece by piece): the
//!    plane cuts the sphere in the ray's circle alone, so every root of
//!    the arc on it is a meeting, and a root within the band of an arc's
//!    end reads no side there. The ray starts at `p`'s foot on the
//!    sphere ([`region::QueryFoot`]), so a `p` off the sphere reads as
//!    its foot. A
//!    crossing along the ray is placed by the angle swept from `p`, the
//!    unsigned `2·atan2` of two norms ([`region::between`]), so a
//!    crossing at `p`'s antipode — every meridian ray from a pole meets
//!    the other pole there — reads as tightly as any. The ray is a leg of
//!    the region skeleton ([`region::read_leg`]), so each arc's meetings
//!    are all read before any is placed along the ray.
//! 3. At the closest crossing, the ray's heading against `N × τ` says
//!    whether it leaves the face there (so `p` is in it) or enters it.
//!
//! The rays read every loop of the face at once, rings included, so a
//! ringed face needs no case of its own. An edge both of whose sides are
//! the face (both its half-edges in the face's loops, a seam) is no
//! boundary of it and is left out of the region. A slit's two edges, one
//! arc's two copies run opposite ways ([`region::mark_slits`]), have the
//! face on both sides too: the boundary pass reads them and no ray
//! crosses them, where every ray would meet the two at one point, a tie.
//! So a face whose every edge is a seam or a slit's covers the sphere
//! less its slits. Nothing is read in the chart, so a
//! pole is a point like any other.
//!
//! # Which rays
//!
//! First the rays aimed at points of the boundary — three points of every
//! arc, in walk order — each of which meets the boundary somewhere; then
//! the fixed schedule's directions projected onto the tangent plane at
//! `p` (`containment::SCHEDULE`), for the points where every
//! aimed ray runs along an arc: a point a hair off a vertex sees every
//! arc through that vertex nearly edge-on. Each direction is cast both
//! ways. Every great circle through `p` passes `p`'s antipode, so a
//! vertex there is a crossing at `s = π` on every ray, and it is the
//! closest one on every ray whose forward half meets nothing else; the
//! reverse ray reaches the arcs behind `p` first.
//!
//! # Two-leg paths
//!
//! Where no ray settles, a path of two legs is read ([`region::Paths`],
//! `Path::Aimed`), at every target and each way round: from `p` along the
//! great circle square to the plane of `p` and the target, to the corner
//! at the target's angle from `p`; then round the parallel about `p`'s
//! axis through the corner, which passes the target. Every great circle
//! through `p` is a ray, and a parallel about `p`'s axis crosses each of
//! them at a right angle, so an arc whose great circle runs near `p` —
//! the sides of a slim lune whose end is `p`'s antipode, which every ray
//! runs within the band of or meets only at that vertex — is crossed
//! head-on by the second leg. An arc is read across the ray's plane on the
//! first leg, and on the second across the sphere square to the face along
//! it: the parallel's own plane is square to the sphere only on a great
//! circle, and an arc off the sphere is met where its foot meets the
//! parallel ([`region::meetings`]). By a great circle that plane stands for
//! the sphere, and the reach of a crossing holds what it leaves. The first leg leaves `p` square to the
//! target's direction and ends at its corner, short of the antipode, and
//! it is read over its run to the corner alone, so a vertex at the
//! antipode is no meeting of it.
//!
//! The reading is the region skeleton's ([`region::read_path`]), and it
//! is sound for every face as a ray's is: the path is a curve on the
//! sphere from `p`, so `p` lies on the face's side of the boundary that
//! the path's closest crossing shows, crossings past the corner ordered
//! along the second leg from the corner. A crossing at the corner, a
//! vertex, a tangency or an edge along either leg grazes, and a target at
//! `p`'s antipode or at `p` leaves the parallel no radius and reads
//! nothing. A path is read only where no ray settled, so no ray's answer
//! is replaced.
//!
//! # The boundary first
//!
//! Before any ray, `p` is read against every arc on its own carrier, the
//! boundary reading the planar loop walk takes of that edge: a circle's
//! on its circle ([`ConicArc::hit`](crate::containment::ConicArc::hit)), a spline's piece by
//! piece ([`PiecedArc::contact`](crate::pieced_arc::PiecedArc::contact)): on an arc, or within the band of one of its
//! ends, is the point on the boundary ([`None`]); in the band of one
//! refuses. A crossing's place along a ray is no measure of `p`'s
//! distance from the arc it crosses — on a ray meeting an arc at a
//! shallow angle it is far longer — so the rays never answer it.
//!
//! # Grazing
//!
//! Past that, every reading is about one ray ([`crate::ray_walk`]): a
//! closest crossing at a vertex, a tie with the closest crossing, a
//! tangency of the ray with an arc, a root the plane door reads in band,
//! or an arc on the ray's own great circle
//! that the ray reaches grazes; a direction with no tangent
//! share, or a great circle that meets no arc (it lies wholly on one
//! side), gives nothing to read; and the next is tried. Root counts that
//! disagree refuse the query: a broken invariant, not a ray's
//! conditioning.
//!
//! The boundary reading is of the ARC, not its circle: a point in the
//! band of an arc's great circle where the circle runs on past the arc's
//! ends, and clear of both ends, is off the boundary ([`ConicArc::hit`](crate::containment::ConicArc::hit)).
//!
//! # Predicates (meters)
//!
//! - `SphereRegionRead::Arm`: a ray direction's share of the tangent
//!   plane at `p`, at the sphere's radius — a schedule member near the
//!   normal, or a target at `p` or its antipode, casts no ray.
//! - `SphereRegionRead::At`: a crossing's place along a leg, from its
//!   start: arc length round the leg's circle (a ray's, at the sphere's
//!   radius; a parallel's, at its own).
//! - `SphereRegionRead::Order`: two crossings' places along the ray.
//! - `SphereRegionRead::Parallel`: a two-leg path's parallel's radius,
//!   the sine of the target's angle from `p` at the sphere's radius.
//! - `SphereRegionRead::Corner`: a crossing's place along a path's first
//!   leg against its corner.
//! - `SphereRegionRead::Cross`: the sine between the ray and the arc's
//!   face side at the closest crossing, at the sphere's radius.
//! - `SphereRegionRead::Component`: which curve of what an arc is read
//!   across along a leg a root lies on, and an arc's offset from a ray's
//!   plane it is parallel to: on the leg's circle, or apart from it; and the
//!   distance of a circle about a leg's own axis from the leg, on the band
//!   padded by its own top.
//! - `curve_face_pose_*` and `curve_face_cross_*`: where an arc crosses
//!   a ray's plane or the surface square to the sphere along a parallel,
//!   the curve × face pose's and crossing's rows.
//! - `SphereRegionRead::ArcSpan`: an arc's gap to a period. Where `p`
//!   sits against the arc is [`ConicArc::hit`](crate::containment::ConicArc::hit), the on-carrier and span
//!   readings' rows (`curve_carrier_*`, `curve_pair_span_*`). `SphereRegionRead::ArcStraddle`
//!   is the name an ellipse's straddle would carry; a circle never does.
//! - `SphereRegionRead::SplineEnd`, `_clear`, `_on`, `_leaf`: a spline
//!   arc's boundary reading
//!   ([`PiecedArc::contact`](crate::pieced_arc::PiecedArc::contact)'s rows).
//! - Where a spline arc crosses either, and whether an end of it is near
//!   it, is the ring composite's (`spline_composite_*`,
//!   [`region::meetings`]).

use geom_core::{Band, Decide, Margin, Point3, Sign, Vec3};

use geom_brep::curve_pair::on_surface::{Charted, SurfaceCurve};

use crate::body::Body;
use crate::containment::{ConicRows, SCHEDULE};
use crate::entity::FaceKey;
use crate::pieced_arc::ArcRows;
use crate::ray_walk::{self, RayFault};
use crate::read_as::{AsStored, ReadAs};
use crate::region::{
    self, End, Fault, Leg, LegFamily, Legs, Path, Paths, QueryFoot, Region, RegionEdge,
    RegionRefusal, Round, circle_edge_hit, spline_edge_hit, targets,
};
use crate::solid_contain::PointInSolidError;
use crate::stands::Strict;
use crate::validate::decide;

geom_core::decisions! {
    /// Where a point lies against a sphere face's boundary.
    pub enum SphereRegionRead {
        /// A point is on the face's boundary, asked of every edge together.
        OnBoundary,
        /// Whether a point off the boundary is in the face, whichever ray
        /// read it.
        Read,
        /// A leg has a direction.
        Arm,
        /// A leg runs along an edge's circle.
        Parallel,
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
        /// A circle edge's span holds the point.
        ArcSpan,
        /// A circle span's two readings disagree.
        ArcStraddle,
        /// A circle edge winds past a whole turn.
        ArcWound,
        /// The point is an end of a spline edge.
        SplineEnd,
        /// The point is clear of a piece of a spline edge.
        SplineClear,
        /// The point is on a spline edge.
        SplineOn,
        /// A piece of a spline edge is a point within the band.
        SplineLeaf,
        /// One edge of a spheroid face is alone near a point, and the point
        /// is off it to one side (`spheroid_region`).
        Beside,
        /// A spheroid face's point has its image clear of every edge's.
        ImageClear,
        /// A spheroid face's edges have circles for images.
        ImageRound,
    }
}

/// A circle arc's boundary reading's rows (module docs).
const BOUNDARY: ConicRows<SphereRegionRead> = crate::rows::SPHERE_REGION_CONIC;

/// A spline arc's boundary reading's rows (module docs).
const SPLINE: ArcRows<SphereRegionRead> = crate::rows::SPHERE_REGION_SPLINE;

/// The fraction of each arc's span [`SphereFaceRegion::aim`] steps from:
/// the golden section ([`geom_core::GOLDEN_SECTION`]), off the middle a
/// symmetric pose's planes hold.
const AIM_FRACTION: f64 = 1.0 - geom_core::GOLDEN_SECTION;

/// A trimmed sphere face's boundary: every arc of every loop, each with
/// the direction its loop traverses it.
#[derive(Clone, Debug)]
pub(crate) struct SphereFaceRegion<T: geom_core::Real> {
    /// The face's surface record, its key and sphere: every leg is
    /// charted on it and every edge keyed by it. The centre and radius
    /// below are read off it ([`Self::on`]).
    charted: Charted<T>,
    center: Point3<T>,
    radius: T,
    /// The face's sense bit: `false` points its outward normal at the
    /// centre.
    sense: geom_brep::FaceSense,
    edges: Vec<Arc<T>>,
}

/// One boundary arc.
type Arc<T> = RegionEdge<T>;

/// The unit tangent at the unit `a` along `raw`, a vector already
/// projected off `a` once. A `raw` from a direction near `a` keeps a
/// component along `a` its own size times the rounding, which no ray
/// parameter survives, so the projection is taken again.
fn tangent<T: Decide>(a: Vec3<T>, raw: Vec3<T>) -> Vec3<T> {
    let t = raw.normalize();
    let t = t - a * a.dot(t);
    t.normalize()
}

/// `face`'s region on its own sphere, or `None` when an edge of it is
/// neither a circle nor a spline — a line, an ellipse or a spiric, none
/// of which lies on a sphere — or is a gap in the boundary
/// ([`region::boundary`]). A spline is read on
/// its certified carrier (a periodic spline's clamped view over the
/// edge's span), which tier 3 places on the face's sphere, as every
/// edge of the face, and crossed by the curve × face table's ring
/// composite at the region's scalar ([`region::meetings`]).
///
/// # Errors
///
/// [`PointInSolidError::CorruptFace`] for a key that does not resolve, a
/// surface that is not a sphere; a face with no outline as
/// [`region::boundary`] refuses it.
///
/// # Panics
///
/// Where a boundary edge's curve does not resolve (D2 row 4): a torn
/// curve is not one with no certified carrier. The links hold at rest
/// and, on the reduction's working copies, by
/// [`crate::live::OPERATORS_KEEP_LINKS`].
pub(crate) fn sphere_face_region<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<Option<SphereFaceRegion<T>>, PointInSolidError> {
    sphere_face_region_as::<AsStored, T>(body, face)
}

/// [`sphere_face_region`], read as `A` takes the body.
///
/// # Errors
///
/// As [`sphere_face_region`].
///
/// # Panics
///
/// As [`sphere_face_region`].
pub(crate) fn sphere_face_region_as<A: ReadAs<T, At: Decide>, T: Decide>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<Option<SphereFaceRegion<A::At>>, PointInSolidError> {
    let f = body
        .get_face(face)
        .ok_or(PointInSolidError::CorruptFace { face })?;
    let admits = &[geom::CurveKind::Circle, geom::CurveKind::Nurbs];
    let Some(edges) = region::boundary::<A, T>(body, face, admits)? else {
        return Ok(None);
    };
    // Read after the boundary, so a torn curve panics whatever the face's
    // surface.
    let surface = body
        .proven_face(face)
        .surface()
        .map_err(|_| PointInSolidError::PendingFace { face })?;
    let geom::Surface::Sphere { .. } = surface else {
        return Err(PointInSolidError::CorruptFace { face });
    };
    Ok(Some(SphereFaceRegion::on(
        Charted::record(f.surface, &A::surface(surface)),
        f.sense,
        edges,
    )))
}

impl<T: Decide> SphereFaceRegion<T> {
    /// The region on `charted`'s sphere bounded by `edges`.
    ///
    /// # Panics
    ///
    /// Where `charted` is not a sphere: the caller reads the record first.
    pub(crate) fn on(charted: Charted<T>, sense: geom_brep::FaceSense, edges: Vec<Arc<T>>) -> Self {
        let &geom::Surface::Sphere { frame, radius, .. } = charted.surface() else {
            unreachable!("a sphere region is built on a sphere record")
        };
        let center = frame.origin();
        Self {
            charted,
            center,
            radius: radius.get(),
            sense,
            edges,
        }
    }

    /// Is `p`, a point on the sphere, in the face: `Some(true)` inside,
    /// `Some(false)` outside, `None` on its boundary (module docs).
    ///
    /// # Errors
    ///
    /// [`RegionRefusal`]: `p` in the band of an arc, or no ray decided
    /// ([`ray_walk::walk`]), or an arc that bounds nothing.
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
        let foot = QueryFoot::read(self.charted.surface(), p, band);
        if self.on_boundary(SphereRegionRead::OnBoundary, foot.at(), band)? {
            return Ok(None);
        }
        if region::slits_only(&self.edges) {
            return Ok(Some(true));
        }
        let a = self.unit(foot);
        let aimed: Vec<Vec3<T>> = targets(&self.edges).map(|y| y - self.center).collect();
        // from_f64: owed(from-f64-sites-the-split-left-on-the-bare-door) — a constant (a table held
        //   as f64): a fixed ray direction of the schedule
        let scheduled: Vec<Vec3<T>> = SCHEDULE.iter().map(|r| r.map(T::from_f64)).collect();
        let both_ways = |dirs: Vec<Vec3<T>>| {
            let back: Vec<Vec3<T>> = dirs.iter().map(|&d| -d).collect();
            dirs.into_iter().chain(back)
        };
        let rays = both_ways(aimed).chain(both_ways(scheduled)).map(Probe::Ray);
        let paths = targets(&self.edges).flat_map(|target| {
            [(true, true), (true, false), (false, true), (false, false)].map(
                move |(first_forward, then_forward)| {
                    Probe::Path(Path::Aimed {
                        target,
                        first: LegFamily::Crossing,
                        first_forward,
                        then_forward,
                    })
                },
            )
        });
        ray_walk::walk(
            <Self as region::Legs<T>>::READ,
            region::joined(placed)
                .map(Probe::Path)
                .chain(rays)
                .chain(paths),
            |probe| {
                match probe {
                    Probe::Ray(toward) => {
                        let raw = toward - a * a.dot(toward);
                        let arm = Margin::levered(
                            raw.norm() / toward.norm(),
                            geom_brep::uniform_curvature_arm(self.charted.surface()),
                        );
                        match decide(SphereRegionRead::Arm, arm, band).map_err(|e| e.erased()) {
                            Ok(Sign::Positive) => self
                                .ray(foot, tangent(a, raw))
                                .and_then(|leg| region::read_leg(self, &leg, band)),
                            // Along the normal, or aimed at `p` or its antipode:
                            // no tangent direction to cast.
                            Ok(Sign::Zero | Sign::Negative) => Err(RayFault::Unread),
                            Err(diag) => Err(RayFault::InBand(RegionRefusal::Escalated(diag))),
                        }
                    }
                    Probe::Path(path) => region::read_path(self, foot, path, band),
                }
                .map(Strict::of_inside)
            },
            || RegionRefusal::RayExhausted,
        )
        .map(|side| Some(side == Strict::In))
    }

    /// A point of the face the side-at-infinity reader may aim at, found
    /// by evaluation alone: the point `m` of the face's first arc that is
    /// no slit's (the outer loop's first, in walk order; the first arc
    /// where every arc is a slit's) at [`AIM_FRACTION`] of its span,
    /// stepped along its great circle toward the face (`N × τ`, module
    /// docs) by an angle `φ` that keeps the step's path off every boundary
    /// arc. On a circle arc `φ` is at most half the circle's angular
    /// radius about the nearer pole, so the path does not meet that circle
    /// again, and `R·φ` at most half a lower bound on `m`'s distance from
    /// every other arc ([`Self::clearance`]), so it meets no other arc: the
    /// stepped point lies in the face, as the face lies along `N × τ` at
    /// `m`. A spline arc's bend has no closed form here, so its own bound
    /// is half `m`'s distance from the arc's nearer end, a measure of the
    /// arc's size and not of its bend: where the arc bends back within
    /// that the stepped point may lie off the face. One
    /// arc is stepped from, by its place in the walk: choosing among
    /// arcs by their steps would be a choice on values, which two arcs a
    /// symmetric face holds alike tie, and an enclosure of a tie is the
    /// hull of both steps. A face narrower than the rounding there steps
    /// nowhere and aims at `m`; the aim only steers either way. `None`
    /// for a face with no boundary arc, which offers no aim.
    pub(crate) fn aim(&self) -> Option<Point3<T>>
    where
        T: geom::StoresFoot,
    {
        let half = T::from_f64(0.5);
        let k = self.edges.iter().position(|e| !e.slit).unwrap_or(0);
        let arc = self.edges.get(k)?;
        let t = arc.t0 + (arc.t1 - arc.t0) * T::from_f64(AIM_FRACTION);
        let m = arc.at(t);
        let own = match arc.carrier {
            geom::Curve3::Circle(conic_k) => {
                (conic_k.radius() / self.radius).abs().min(T::one()).asin() * half
            }
            _ => {
                let end = (m - arc.at(arc.t0)).norm().min((m - arc.at(arc.t1)).norm());
                end * half / self.radius
            }
        };
        let room = self.clearance(k, m) * half / self.radius;
        let phi = own.min(room).max(T::zero());
        let w = m - self.center;
        let into = self.outward(m).cross(arc.traversal(t));
        let (sin, cos) = phi.sin_cos();
        Some(self.center + (w.normalize() * cos + into.normalize() * sin) * self.radius)
    }

    /// A lower bound on the distance from `m` to every arc but the `k`th:
    /// the least of the arcs' distances from `m`
    /// ([`crate::cover::arc_nearest`]). An arc with no cover over its span
    /// leaves no room.
    fn clearance(&self, k: usize, m: Point3<T>) -> T {
        let mut least: Option<T> = None;
        for (j, arc) in self.edges.iter().enumerate() {
            if j == k {
                continue;
            }
            let span = (arc.t0, arc.t1);
            // cover-reader: prunes — the arc's nearest distance from the aim's foot, a spline's off its cover, bounds the room its step keeps off that arc: a looser cover shortens the step, and the aim only steers the side reader's ray, whose count reads the side wherever it lands, so it costs where the ray goes, never an answer
            let gap = crate::cover::arc_nearest(&arc.carrier, span, m).unwrap_or_else(T::zero);
            least = Some(least.map_or(gap, |l| l.min(gap)));
        }
        // A face of one arc: nothing else to keep off.
        least.unwrap_or(self.radius * T::from_f64(4.0))
    }

    /// The ray from `a` along the unit tangent `t` (module docs, step 1):
    /// the great circle round the centre from `a` toward `t`.
    fn ray(&self, foot: QueryFoot<T>, t: Vec3<T>) -> Result<Leg<T, Round<T>>, Fault> {
        let curve = SurfaceCurve::great_circle(&self.charted, foot.uv(), t)
            .and_then(|c| c.starting_at(foot.at()));
        Ok(Leg::whole(Round::on(region::built(curve)?)))
    }

    /// The unit direction of `foot` from the centre.
    fn unit(&self, foot: QueryFoot<T>) -> Vec3<T> {
        let w = foot.at() - self.center;
        w.normalize()
    }
}

/// One reading [`SphereFaceRegion::contains`] tries: a ray, or a two-leg
/// path (module docs, "Two-leg paths").
enum Probe<T: geom_core::Real> {
    Ray(Vec3<T>),
    Path(Path<T>),
}

/// **The two-leg paths** (module docs). The families are taken about the
/// axis through `p` itself: its "meridians" are the great circles through
/// `p`, and its "parallels" the circles about that axis, which cross
/// every great circle through `p` at a right angle.
impl<T: geom::StoresFoot> Paths<T> for SphereFaceRegion<T> {
    /// The door's single legs are its rays ([`SphereFaceRegion::contains`]),
    /// read there; none is read here.
    fn single(
        &self,
        _: QueryFoot<T>,
        _: LegFamily,
        _: bool,
        _: Band,
    ) -> Result<Leg<T, Round<T>>, Fault> {
        Err(RayFault::Unread)
    }

    /// The great circle from `p` square to the plane of `p` and `target`,
    /// run `first_forward` or back, to the corner at `target`'s angle from
    /// `p`; then the parallel about `p`'s axis through the corner, which
    /// passes `target`, run `then_forward` (right-handed about `p`) or
    /// back. `p`'s own parallel is `p` itself, so a path that would run
    /// it first reads nothing.
    ///
    /// # Errors
    ///
    /// A parallel of no radius (a target at `p` or its antipode) reads
    /// nothing; one in band sets the path aside.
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
            Round<T>,
            End<T>,
            impl FnOnce() -> Result<Leg<T, Round<T>>, Fault>,
        ),
        Fault,
    > {
        if first == LegFamily::Parallels {
            return Err(RayFault::Unread);
        }
        let unit = |y: Point3<T>| {
            let w = y - self.center;
            w.normalize()
        };
        let (a, b) = (self.unit(p), unit(target));
        let across = a.cross(b);
        let (side, sin) = across.direction_and_length();
        match decide(
            SphereRegionRead::Parallel,
            Margin::levered(
                sin,
                geom_brep::uniform_curvature_arm(self.charted.surface()),
            ),
            band,
        ) {
            Ok(Sign::Positive) => {}
            Ok(Sign::Zero | Sign::Negative) => return Err(RayFault::Unread),
            Err(diag) => return Err(RayFault::InBand(RegionRefusal::Escalated(diag.erased()))),
        }
        let side = if first_forward { side } else { -side };
        let cos = a.dot(b);
        let leg = self.ray(p, side)?.course;
        let corner = self.center + (a * cos + side * sin) * self.radius;
        let end = End {
            place: leg.arc(corner),
            row: SphereRegionRead::Corner.erased(),
            open: false,
        };
        // The parallel about `a` through the corner, starting along
        // `side`; the corner is a foot of its own, read on the sphere.
        let corner = QueryFoot::read(self.charted.surface(), corner, band);
        let curve = SurfaceCurve::about(&self.charted, p.uv(), corner.uv(), then_forward)
            .and_then(|c| c.starting_at(corner.at()));
        let then = move || Ok(Leg::whole(Round::on(region::built(curve)?)));
        Ok((leg, end, then))
    }
}

impl<T: geom::StoresFoot> Region<T> for SphereFaceRegion<T> {
    fn edges(&self) -> &[Arc<T>] {
        &self.edges
    }

    fn edges_mut(&mut self) -> &mut Vec<Arc<T>> {
        &mut self.edges
    }

    /// A circle on its own carrier, a spline by its contact
    /// ([`PiecedArc::contact`](crate::pieced_arc::PiecedArc::contact)).
    fn on_edge(&self, arc: &Arc<T>, p: Point3<T>, band: Band) -> Result<bool, RegionRefusal> {
        match arc.carrier {
            geom::Curve3::Circle(_) => {
                circle_edge_hit(&arc.carrier, arc.turn.as_ref(), BOUNDARY, p, band)
            }
            geom::Curve3::Nurbs(ref spline) => spline_edge_hit(spline, arc, SPLINE, p, band),
            _ => unreachable!("sphere_face_region admits circles and splines only"),
        }
    }
}

impl<T: geom::StoresFoot> Legs<T> for SphereFaceRegion<T> {
    type Course = Round<T>;

    type Row = SphereRegionRead;

    const AT: SphereRegionRead = SphereRegionRead::At;

    const READ: SphereRegionRead = SphereRegionRead::Read;

    const COMPONENT: SphereRegionRead = SphereRegionRead::Component;

    const SIDE_ROWS: (SphereRegionRead, SphereRegionRead) =
        (SphereRegionRead::Order, SphereRegionRead::Cross);

    fn lever(&self) -> T {
        self.radius
    }

    fn charted(&self) -> &Charted<T> {
        &self.charted
    }

    fn outward(&self, y: Point3<T>) -> Vec3<T> {
        let w = y - self.center;
        geom_brep::OutwardNormal::from_chart(w.normalize(), self.sense).vec()
    }

    fn outward_value(&self, y: Point3<T::Value>) -> Vec3<T::Value> {
        let c = self.center;
        let centre = Point3::new(
            c.x.without_tangent(),
            c.y.without_tangent(),
            c.z.without_tangent(),
        );
        geom_brep::OutwardNormal::from_chart((y - centre).normalize(), self.sense).vec()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::entity::{EdgeKey, LoopKey};
    use slotmap::KeyData;

    /// The sphere `(center, radius)` charted about `z`, its seam at `x`,
    /// under the fixtures' one record.
    fn fixture_sphere<T: Decide>(center: Point3<T>, radius: T) -> Charted<T> {
        let (zero, one) = (T::zero(), T::one());
        Charted::record(
            Default::default(),
            &geom::Surface::Sphere {
                frame: geom::Frame::new(
                    center,
                    Vec3::new(zero, zero, one),
                    Vec3::new(one, zero, zero),
                ),
                radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
            },
        )
    }

    /// The unit sphere's face on one side of the circle at polar angle
    /// 60°, one arc round the whole turn: the cap above it run
    /// `forward`, the rest of the sphere otherwise.
    fn carved(forward: bool) -> SphereFaceRegion<f64> {
        carved_on(fixture_sphere(Point3::origin(), 1.0), forward)
    }

    /// [`carved`] on the unit sphere `on`, charted on its own frame.
    fn carved_on(on: Charted<f64>, forward: bool) -> SphereFaceRegion<f64> {
        SphereFaceRegion::on(
            on,
            geom_brep::FaceSense::ALONG,
            vec![RegionEdge {
                edge: EdgeKey::from(KeyData::from_ffi(1)),
                r#loop: LoopKey::default(),
                cycle: 0,
                carrier: geom::Curve3::circle(
                    Point3::new(0.0, 0.0, 0.5),
                    Vec3::new(0.0, 0.0, 1.0),
                    geom_core::Size::fixture(0.75f64.sqrt()),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                t0: 0.0,
                t1: core::f64::consts::TAU,
                turn: crate::region::fixture_turn(0.0, core::f64::consts::TAU),
                forward,
                slit: false,
                covered: Default::default(),
            }],
        )
    }

    /// **A face's answer depends on no chart frame.** The cap of
    /// [`carved`] is read on the unit sphere charted on five frames, at
    /// 200 azimuths, at the band's zero and its escalation off the rim and
    /// past it, each way, and every frame answers as the first. The
    /// query's foot was read back through the chart, whose round trip
    /// lands a few ulps off the sphere's own foot, in ulps that depend on
    /// the frame. A point at the band's edge then read in band on one
    /// frame and past it on another, as the hemisphere's ray row in
    /// `sweep` (`rays_in_band_of_a_curved_edge_read_it_once`) did on its
    /// record's own frame.
    #[test]
    fn a_faces_answer_depends_on_no_chart_frame() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let rim = core::f64::consts::FRAC_PI_3;
        let unit = |x: f64, y: f64, z: f64| Vec3::new(x, y, z) / Vec3::new(x, y, z).norm();
        let skew = unit(1.0, 2.0, 3.0);
        let frames = [
            (unit(0.0, 0.0, 1.0), unit(1.0, 0.0, 0.0)),
            (unit(1.0, 0.0, 0.0), unit(0.0, 1.0, 0.0)),
            (unit(0.0, 1.0, 0.0), unit(0.0, 0.0, 1.0)),
            (unit(0.0, 0.0, -1.0), unit(0.0, -1.0, 0.0)),
            (skew, unit(2.0, -1.0, 0.0)),
        ];
        let read = crate::region::refusal_class;
        for forward in [true, false] {
            let regions: Vec<SphereFaceRegion<f64>> = frames
                .iter()
                .map(|&(axis, u_ref)| {
                    let sphere = geom::Surface::Sphere {
                        frame: geom::Frame::new(Point3::origin(), axis, u_ref),
                        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
                    };
                    carved_on(Charted::record(Default::default(), &sphere), forward)
                })
                .collect();
            for i in 0..200 {
                let az = f64::from(i) * core::f64::consts::TAU / 200.0 + 1e-4;
                for off in [-1e-8, -1e-9, 1e-9, 1e-8, -2e-8, 2e-8] {
                    let p = at(rim + off, az);
                    let first = read(regions[0].contains(p, band));
                    for (k, region) in regions.iter().enumerate().skip(1) {
                        assert_eq!(
                            read(region.contains(p, band)),
                            first,
                            "frame {k}: forward {forward}, azimuth {az}, {off:e} off"
                        );
                    }
                }
            }
        }
    }

    /// The point at polar angle `polar` and azimuth `az` on the unit sphere.
    fn at(polar: f64, az: f64) -> Point3<f64> {
        Point3::new(polar.sin() * az.cos(), polar.sin() * az.sin(), polar.cos())
    }

    /// **A point near an arc is read by its distance from the arc, not
    /// along a ray.** Round the whole circle, a point within the band's
    /// zero of it is on the boundary, one in the band refuses, and one
    /// past the band reads its side. A crossing's place along a ray
    /// meeting the arc at a shallow angle is many times the point's
    /// distance from it, which answered `In` or `Out` at a fifth of the
    /// azimuths half a tolerance off the arc.
    #[test]
    fn a_point_near_an_arc_is_read_by_its_distance_from_it() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let rim = core::f64::consts::FRAC_PI_3;
        for forward in [true, false] {
            let region = carved(forward);
            for i in 0..200 {
                let az = f64::from(i) * core::f64::consts::TAU / 200.0 + 1e-4;
                for off in [-0.9e-9, -0.5e-9, 0.5e-9, 0.9e-9] {
                    assert_eq!(
                        region.contains(at(rim + off, az), band),
                        Ok(None),
                        "on the boundary: forward {forward}, azimuth {az}, {off:e} off"
                    );
                }
                for off in [-5e-9, 2e-9] {
                    assert!(
                        matches!(
                            region.contains(at(rim + off, az), band),
                            Err(RegionRefusal::Escalated(diag))
                                if diag.predicate == geom::CarrierRead::Gap.erased()
                        ),
                        "in the band: forward {forward}, azimuth {az}, {off:e} off"
                    );
                }
                for (off, above) in [(-1e-6, true), (1e-6, false)] {
                    assert_eq!(
                        region.contains(at(rim + off, az), band),
                        Ok(Some(above == forward)),
                        "past the band: forward {forward}, azimuth {az}, {off:e} off"
                    );
                }
            }
        }
    }

    /// The lune of the unit sphere between the meridians at azimuths `0`
    /// and `π/2`: each a half of a great circle, pole to pole, so each
    /// arc's circle runs on past its ends round the back of the sphere.
    fn lune() -> SphereFaceRegion<f64> {
        let meridian = |az: f64, forward: bool, key: u64| RegionEdge {
            edge: EdgeKey::from(KeyData::from_ffi(key)),
            r#loop: LoopKey::default(),
            cycle: 0,
            carrier: geom::Curve3::circle(
                Point3::origin(),
                Vec3::new(-az.sin(), az.cos(), 0.0),
                geom_core::Size::fixture(1.0),
                Vec3::new(0.0, 0.0, 1.0),
            ),
            t0: 0.0,
            t1: core::f64::consts::PI,
            turn: crate::region::fixture_turn(0.0, core::f64::consts::PI),
            forward,
            slit: false,
            covered: Default::default(),
        };
        SphereFaceRegion::on(
            fixture_sphere(Point3::origin(), 1.0),
            geom_brep::FaceSense::ALONG,
            vec![
                meridian(0.0, true, 1),
                meridian(core::f64::consts::FRAC_PI_2, false, 2),
            ],
        )
    }

    /// **A point joined to one already placed reads its own side**
    /// ([`region::Path::Joined`]): on the sphere less a small cap, in the
    /// cap and out of it. Both of a path's circles are whole, so the cap has
    /// to be small for one to clear it.
    #[test]
    fn a_point_joined_to_a_placed_one_reads_its_own_side() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let turn = (0.0, core::f64::consts::TAU);
        let hole = circle_arc(x, 0.15, z, turn, false, 1);
        let region = face(geom_brep::FaceSense::ALONG, vec![hole]);
        let points: Vec<_> = [0.5, 1.1, 1.57, 2.2]
            .iter()
            .flat_map(|&polar| [-2.0, -0.1, 0.0, 0.2, 1.4].map(|az| at(polar, az)))
            .collect();
        let joined = region::joined_as_alone(
            "less a cap",
            (&region, &points),
            |p, placed| region.contains_beside(p, placed, band),
            band,
        );
        assert!(joined > points.len(), "{joined} joined");
    }

    /// An arc of the unit sphere's circle at polar angle `theta` about
    /// `pole`, from `t0` to `t1` in the frame `u_ref`, `pole × u_ref`.
    fn circle_arc(
        pole: Vec3<f64>,
        theta: f64,
        u_ref: Vec3<f64>,
        (t0, t1): (f64, f64),
        forward: bool,
        key: u64,
    ) -> RegionEdge<f64> {
        let pole = pole / pole.norm();
        let u = u_ref - pole * pole.dot(u_ref);
        RegionEdge {
            edge: EdgeKey::from(KeyData::from_ffi(key)),
            r#loop: LoopKey::default(),
            cycle: 0,
            carrier: geom::Curve3::circle(
                Point3::origin() + pole * theta.cos(),
                pole,
                geom_core::Size::fixture(theta.sin()),
                u / u.norm(),
            ),
            t0,
            t1,
            turn: crate::region::fixture_turn(t0, t1),
            forward,
            slit: false,
            covered: Default::default(),
        }
    }

    /// The circle at polar angle `theta` about `z` in `n` equal arcs from
    /// azimuth `u`, each run `forward`.
    fn rim(theta: f64, u: Vec3<f64>, n: usize, forward: bool, key: u64) -> Vec<RegionEdge<f64>> {
        let z = Vec3::new(0.0, 0.0, 1.0);
        let step = core::f64::consts::TAU / n as f64;
        (0..n)
            .map(|i| {
                let span = (step * i as f64, step * (i + 1) as f64);
                circle_arc(z, theta, u, span, forward, key + i as u64)
            })
            .collect()
    }

    /// A unit-sphere face of `sense` bounded by `edges`.
    fn face(sense: geom_brep::FaceSense, edges: Vec<RegionEdge<f64>>) -> SphereFaceRegion<f64> {
        SphereFaceRegion::on(fixture_sphere(Point3::origin(), 1.0), sense, edges)
    }

    /// **The room off a very short arc is its own distance**
    /// ([`SphereFaceRegion::clearance`]): an arc of forty zeros of the
    /// equator, and one that much short of a turn, from a dozen zeros of
    /// arc to either side of its start. Zero inside, and the chord to the
    /// start past it. Red where an arc's distance compares cosines, whose
    /// difference is under their rounding there.
    #[test]
    fn the_room_off_a_very_short_arc_is_its_distance() {
        let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let zero = geom_core::Tol::witness().eps();
        for i in 0..20 {
            let start = 0.3 * f64::from(i);
            let turn = core::f64::consts::TAU;
            for end in [start + 40.0 * zero, start + turn - 40.0 * zero] {
                let arc = circle_arc(z, core::f64::consts::FRAC_PI_2, x, (start, end), true, 1);
                let at = |t: f64| arc.carrier.eval(t);
                let (inside, past) = (at(start + 12.0 * zero), at(start - 12.0 * zero));
                let (first, region) = (
                    at(start),
                    face(geom_brep::FaceSense::of_same_sense(true), vec![arc]),
                );
                let off = |m| region.clearance(usize::MAX, m);
                assert!(off(inside).abs() < 1e-3 * zero, "inside, from {start}");
                let chord = (past - first).norm();
                assert!(
                    (off(past) - chord).abs() < 1e-3 * zero,
                    "past, from {start}"
                );
            }
        }
    }

    /// **The aim lands in the face**, on the sphere, for both senses:
    /// caps either side of a rim, a lune, zones whose rims' seams lie
    /// apart, a zone a thousandth wide, rims in unequal counts of arcs, a
    /// zone symmetric about the equator, and caps with a ring where the
    /// rim's step would land and beside a great arc. A mean of steps, or a
    /// step blind to the face's width, lands outside on most of them.
    #[test]
    fn the_aim_lies_in_the_face() {
        use core::f64::consts::{FRAC_PI_2, PI, TAU};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (x, mx) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(-1.0, 0.0, 0.0));
        let z = Vec3::new(0.0, 0.0, 1.0);
        let pole_at = |polar: f64, az: f64| at(polar, az) - Point3::origin();
        let mut shapes: Vec<(String, SphereFaceRegion<f64>)> = vec![
            ("cap".to_owned(), carved(true)),
            ("the rest".to_owned(), carved(false)),
            ("lune".to_owned(), lune()),
        ];
        for sense in [true, false] {
            // With `sense` false the outward normal points in, which turns
            // the face's side: every rim runs the other way to keep it.
            let f = |forward: bool| forward == sense;
            let zone = |hi: f64, lo: f64, u: Vec3<f64>, n: usize| {
                let mut e = rim(hi, x, 1, f(false), 1);
                e.extend(rim(lo, u, n, f(true), 10));
                face(geom_brep::FaceSense::of_same_sense(sense), e)
            };
            let ringed = |rim_at: f64, pole: Vec3<f64>, ring: f64| {
                let mut e = rim(rim_at, x, 1, f(true), 1);
                e.push(circle_arc(pole, ring, z, (0.0, TAU), f(false), 20));
                face(geom_brep::FaceSense::of_same_sense(sense), e)
            };
            let mut push = |what: &str, r| shapes.push((format!("sense {sense}: {what}"), r));
            push("zone, seams opposite", zone(0.6, 1.2, mx, 1));
            push("sliver zone, seams opposite", zone(1.0, 1.001, mx, 1));
            push("sliver zone, 1 and 3 arcs", zone(1.0, 1.001, x, 3));
            push("wide zone, 1 and 5 arcs", zone(0.3, 2.8, x, 5));
            push(
                "symmetric zone, seams opposite",
                zone(PI / 3.0, 2.0 * PI / 3.0, mx, 1),
            );
            push(
                "cap ringed at its rim's step",
                ringed(1.0, pole_at(0.5, PI), 0.1),
            );
            push(
                "cap ringed near its rim",
                ringed(1.2, pole_at(1.1, 0.0), 0.05),
            );
            push(
                "hemisphere ringed beside its great rim",
                ringed(FRAC_PI_2, pole_at(1.4, 0.3), 0.1),
            );
            push(
                "tiny cap",
                face(
                    geom_brep::FaceSense::of_same_sense(sense),
                    rim(1e-4, x, 1, f(true), 1),
                ),
            );
            push(
                "all but a tiny cap",
                face(
                    geom_brep::FaceSense::of_same_sense(sense),
                    rim(1e-4, x, 1, f(false), 1),
                ),
            );
        }
        for (what, region) in shapes {
            let aim = region.aim().expect("an aim");
            assert!(
                ((aim - Point3::origin()).norm() - 1.0).abs() < 1e-12,
                "{what}: {aim:?} is off the sphere"
            );
            assert_eq!(
                region.contains(aim, band),
                Ok(Some(true)),
                "{what}: {aim:?} is not in the face"
            );
        }
    }

    /// [`carved`]'s rim carried on a spline: the rational quadratic of
    /// nine control points that is the circle at polar angle 60°, run the
    /// circle's way round, one arc over its whole domain.
    fn carved_on_a_spline(forward: bool) -> SphereFaceRegion<f64> {
        let (r, w) = (0.75f64.sqrt(), core::f64::consts::FRAC_1_SQRT_2);
        let corners = [
            (1.0, 0.0),
            (1.0, 1.0),
            (0.0, 1.0),
            (-1.0, 1.0),
            (-1.0, 0.0),
            (-1.0, -1.0),
            (0.0, -1.0),
            (1.0, -1.0),
            (1.0, 0.0),
        ];
        let control = corners
            .iter()
            .map(|&(x, y)| Point3::new(r * x, r * y, 0.5))
            .collect();
        let weights = (0..9).map(|k| if k % 2 == 0 { 1.0 } else { w }).collect();
        let knots = geom_core::spline::KnotVector::clamped(
            vec![
                0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
            ],
            2,
        )
        .unwrap();
        let spline = geom::NurbsCurve3::new(knots, control, weights).unwrap();
        SphereFaceRegion::on(
            fixture_sphere(Point3::origin(), 1.0),
            geom_brep::FaceSense::ALONG,
            vec![RegionEdge {
                edge: EdgeKey::from(KeyData::from_ffi(1)),
                r#loop: LoopKey::default(),
                cycle: 0,
                carrier: geom::Curve3::Nurbs(std::sync::Arc::new(spline)),
                t0: 0.0,
                t1: 1.0,
                turn: None,
                forward,
                slit: false,
                covered: Default::default(),
            }],
        )
    }

    /// **A rim carried on a spline reads as the same rim on its circle**:
    /// [`carved`] and [`carved_on_a_spline`], each way round, answer
    /// alike on the rim (`None`), a band's width past it either side, a
    /// tenth of a radian off it and at both poles, at 6 azimuths, none of
    /// them a knot's; and
    /// the spline face's aim lies in it. Every answer is a definite one,
    /// so the agreement is no pair of refusals.
    #[test]
    fn a_rim_on_a_spline_reads_as_the_rim_on_its_circle() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let rim = core::f64::consts::FRAC_PI_3;
        for forward in [true, false] {
            let (circle, spline) = (carved(forward), carved_on_a_spline(forward));
            let mut queries = vec![
                (at(0.0, 0.0), Some(forward)),
                (at(core::f64::consts::PI, 0.0), Some(!forward)),
            ];
            for i in 0..6 {
                let az = f64::from(i) * core::f64::consts::TAU / 6.0 + 0.3;
                queries.push((at(rim, az), None));
                for (off, above) in [(-1e-6, true), (1e-6, false), (-0.1, true), (0.1, false)] {
                    queries.push((at(rim + off, az), Some(above == forward)));
                }
            }
            for (q, want) in queries {
                assert_eq!(
                    circle.contains(q, band),
                    Ok(want),
                    "the circle, forward {forward}, at {q:?}"
                );
                assert_eq!(
                    spline.contains(q, band),
                    Ok(want),
                    "the spline, forward {forward}, at {q:?}"
                );
            }
            let aim = spline.aim().expect("an aim");
            assert_eq!(
                spline.contains(aim, band),
                Ok(Some(true)),
                "the spline face's aim {aim:?}, forward {forward}"
            );
        }
    }

    /// The point `off` metres off the meridian plane at azimuth 0, at
    /// angle `theta` round that meridian's great circle from the north
    /// pole (`θ ∈ (0, π)` is the arc, `(π, 2π)` its continuation), lifted
    /// back onto the sphere.
    fn off_meridian(theta: f64, off: f64) -> Point3<f64> {
        let v = Vec3::new(theta.sin(), off, theta.cos());
        Point3::origin() + v / v.norm()
    }

    /// **A point in the band of an arc's circle, past the arc, reads by
    /// the rays.** On the meridian's continuation round the back of the
    /// sphere — a unit and more from the face — a point within the band
    /// of the great circle is plainly outside the lune, at every offset
    /// in and below the band. Reading the distance to the whole circle
    /// refused every one of these on its distance row.
    #[test]
    fn a_point_in_band_of_an_arcs_circle_past_the_arc_is_off_it() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let region = lune();
        for theta in [1.2, 1.5, 1.8].map(|f| f * core::f64::consts::PI) {
            for off in [0.0, 0.5e-9, -0.5e-9, 3e-9, -3e-9, 6e-9, 2e-8] {
                assert_eq!(
                    region.contains(off_meridian(theta, off), band),
                    Ok(Some(false)),
                    "theta {theta}, {off:e} off the circle"
                );
            }
        }
    }

    /// **On a partial arc, the boundary reading is the arc's own**: within
    /// the zero band of the arc's interior on the boundary, in the band
    /// refused on the on-carrier reading's gap, past it on its side — the lune
    /// lies on the `+y` side of the meridian at azimuth 0.
    #[test]
    fn a_point_near_a_partial_arc_is_read_by_its_distance_from_it() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let region = lune();
        for theta in [0.2, 0.4, 0.5, 0.7].map(|f| f * core::f64::consts::PI) {
            for off in [0.0, 0.5e-9, -0.5e-9] {
                assert_eq!(
                    region.contains(off_meridian(theta, off), band),
                    Ok(None),
                    "on: theta {theta}, {off:e}"
                );
            }
            for off in [3e-9, -3e-9] {
                assert!(
                    matches!(
                        region.contains(off_meridian(theta, off), band),
                        Err(RegionRefusal::Escalated(diag))
                            if diag.predicate == geom::CarrierRead::Gap.erased()
                    ),
                    "in band: theta {theta}, {off:e}"
                );
            }
            for (off, inside) in [(1e-6, true), (-1e-6, false), (0.3, true), (-0.3, false)] {
                assert_eq!(
                    region.contains(off_meridian(theta, off), band),
                    Ok(Some(inside)),
                    "past the band: theta {theta}, {off:e}"
                );
            }
        }
    }

    /// The rim's height on the unit sphere in [`ball`]: the face is the
    /// sphere below it.
    const RIM_Z: f64 = 0.3;

    /// The unit ball below the plane `z = RIM_Z`
    /// ([`crate::test_support_fixtures::sphere_cap`]), its sphere face
    /// and its plane face.
    fn ball() -> (Body<f64>, FaceKey, FaceKey) {
        let (body, face) =
            crate::test_support_fixtures::sphere_cap(RIM_Z, geom_core::Tol::witness());
        let plane = body.faces().map(|(k, _)| k).find(|&k| k != face).unwrap();
        (body, face, plane)
    }

    /// The half-edge of `face`'s loops leaving the one vertex at `p`.
    fn leaving(body: &Body<f64>, face: FaceKey, p: Point3<f64>) -> crate::entity::HalfEdgeKey {
        let (v, _) = body
            .vertex_points()
            .find(|&(_, q)| (q - p).norm() < 1e-12)
            .unwrap();
        body.proven_face(face)
            .edges()
            .into_iter()
            .find(|e| e.ends[0] == v)
            .unwrap()
            .half
    }

    /// The rim vertex at azimuth `0`.
    fn rim_vertex() -> Point3<f64> {
        at(RIM_Z.acos(), 0.0)
    }

    /// The tip of [`struck`]'s strut, at `z = −0.5` on the meridian at
    /// azimuth `0`.
    fn strut_tip() -> Point3<f64> {
        at((-0.5f64).acos(), 0.0)
    }

    /// [`ball`] with a strut on its sphere face down the meridian at
    /// azimuth `0`, from the rim vertex to [`strut_tip`], and a
    /// placeholder hung at the tip; and the strut.
    fn struck() -> (Body<f64>, FaceKey, EdgeKey) {
        use crate::construction::{MevSite, NewVertexSide};
        let tol = geom_core::Tol::witness();
        let (mut body, face, _) = ball();
        // The meridian at azimuth 0: `cos t·x − sin t·z`.
        let meridian = geom::Curve3::circle(
            Point3::origin(),
            Vec3::unit_y(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let (t0, t1) = (-RIM_Z.asin(), 0.5f64.asin());
        assert!(
            (meridian.eval(t0) - rim_vertex()).norm() < 1e-12,
            "the premise: the foot"
        );
        assert!(
            (meridian.eval(t1) - strut_tip()).norm() < 1e-12,
            "the premise: the tip"
        );
        let he = leaving(&body, face, rim_vertex());
        let strut = body
            .mev(
                MevSite::Fan { he1: he, he2: he },
                strut_tip(),
                geom_brep::EdgeCurveSpec::arc_of_circle(
                    geom_brep::StatedCurve::new(meridian),
                    t0,
                    t1,
                )
                .unwrap(),
                tol,
            )
            .unwrap();
        let he = leaving(&body, face, strut_tip());
        body.mev_null(MevSite::Fan { he1: he, he2: he }, NewVertexSide::Above)
            .unwrap();
        (body, face, strut.edge)
    }

    /// [`ball`] with a placeholder on its rim vertex at azimuth `0`,
    /// between its two faces: fanned from the sphere face's loop to the
    /// plane face's, so it is a boundary edge of both.
    fn rim_held() -> (Body<f64>, FaceKey) {
        use crate::construction::{MevSite, NewVertexSide};
        let (mut body, face, plane) = ball();
        let he1 = leaving(&body, face, rim_vertex());
        let he2 = leaving(&body, plane, rim_vertex());
        let null = body
            .mev_null(MevSite::Fan { he1, he2 }, NewVertexSide::Above)
            .unwrap();
        assert!(
            crate::null::is_placeholder(&body, null.edge),
            "the premise: a placeholder"
        );
        (body, face)
    }

    /// Points of the unit sphere off the rim, each with whether it lies
    /// below the rim, in the face: a lattice and four points beside
    /// the rim.
    fn sphere_points() -> Vec<(Point3<f64>, bool)> {
        let rim = RIM_Z.acos();
        let mut points = Vec::new();
        for i in 1..12 {
            let polar = core::f64::consts::PI * f64::from(i) / 12.0;
            if (polar - rim).abs() < 0.02 {
                continue;
            }
            for j in 0..8 {
                let az = core::f64::consts::TAU * (f64::from(j) + 0.3) / 8.0;
                points.push((at(polar, az), polar > rim));
            }
        }
        for (off, az) in [(0.01, 0.5), (0.01, 0.02)] {
            points.push((at(rim + off, az), true));
            points.push((at(rim - off, az), false));
        }
        points
    }

    /// Each body's sphere face reads every point of [`sphere_points`] as
    /// the truth, by its region and through the pierce door.
    fn reads_as_the_ball(what: &str, body: &Body<f64>, face: FaceKey) {
        use crate::contain::{FaceContainment, curved_face_containment};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let region = sphere_face_region(body, face).unwrap().expect("a region");
        for (q, inside) in sphere_points() {
            assert_eq!(
                region.contains(q, band),
                Ok(Some(inside)),
                "{what}: the region at {q:?}"
            );
            let truth = if inside {
                FaceContainment::In
            } else {
                FaceContainment::Out
            };
            assert_eq!(
                curved_face_containment(body, face, q, band),
                Ok(Some(truth)),
                "{what}: the pierce door at {q:?}"
            );
        }
    }

    /// `point_in_solid` reads the ball below the rim: points inside,
    /// outside and on its sphere face.
    fn solid_reads_as_the_ball(what: &str, body: &Body<f64>) {
        use crate::solid_contain::{SolidContainment, point_in_solid};
        let tol = geom_core::Tol::witness();
        let band = Band::new(1e-9, 1e-8).unwrap();
        for (q, truth) in [
            (Point3::new(0.0, 0.0, 0.0), SolidContainment::In),
            (Point3::new(0.6, 0.0, -0.2), SolidContainment::In),
            (Point3::new(0.2, -0.3, 0.29), SolidContainment::In),
            (Point3::new(0.0, 0.0, 0.31), SolidContainment::Out),
            (Point3::new(0.0, 0.0, -1.1), SolidContainment::Out),
            (Point3::new(0.95, 0.0, -0.5), SolidContainment::Out),
            (at(2.0, 2.0), SolidContainment::OnBoundary),
        ] {
            assert_eq!(
                point_in_solid(body, q, band, tol),
                Ok(truth),
                "{what}: the solid at {q:?}"
            );
        }
    }

    /// **A placeholder on a sphere face bounds nothing**: the ball with
    /// a placeholder at its strut's tip has the plain ball's region and
    /// pierce answers everywhere off its edges, and the strut's tip and
    /// a point beside it read inside. (The strut itself is no boundary:
    /// the face lies on both its sides, so the surface boundary walks
    /// through it.)
    #[test]
    fn a_placeholder_at_a_struts_tip_bounds_nothing() {
        let (plain, plain_face, _) = ball();
        reads_as_the_ball("the plain ball", &plain, plain_face);
        let (body, face, _) = struck();
        let region = sphere_face_region(&body, face).unwrap().expect("a region");
        assert_eq!(region.edges.len(), 2, "the rim's two arcs alone");
        reads_as_the_ball("the struck ball", &body, face);
        let band = Band::new(1e-9, 1e-8).unwrap();
        let tip = (-0.5f64).acos();
        for q in [strut_tip(), at(tip + 0.01, 0.0), at(tip, 0.01)] {
            assert_eq!(
                region.contains(q, band),
                Ok(Some(true)),
                "at the tip: {q:?}"
            );
        }
    }

    /// **A placeholder between a sphere face and its neighbour bounds
    /// neither**: hung on the rim vertex from the sphere face's loop to
    /// the plane face's, it is a boundary edge of the sphere face, which
    /// the region gather leaves out where the surface boundary keeps it.
    /// The face reads as the plain ball's.
    #[test]
    fn a_placeholder_between_two_faces_bounds_nothing() {
        let (body, face) = rim_held();
        let region = sphere_face_region(&body, face).unwrap().expect("a region");
        assert_eq!(region.edges.len(), 2, "the rim's two arcs alone");
        reads_as_the_ball("the rim-held ball", &body, face);
        solid_reads_as_the_ball("the rim-held ball", &body);
    }

    /// **`point_in_solid` reads a ball whose sphere face holds a
    /// placeholder** as it reads the plain ball.
    #[test]
    fn point_in_solid_reads_through_a_placeholder() {
        let (plain, _, _) = ball();
        solid_reads_as_the_ball("the plain ball", &plain);
        let (body, _, _) = struck();
        solid_reads_as_the_ball("the struck ball", &body);
    }

    /// **The pierce door places a point on the strut on it**: the
    /// boundary walk finds it on the strut, an edge to split, before
    /// the region is read.
    #[test]
    fn the_pierce_door_places_a_point_on_the_strut_on_it() {
        use crate::contain::{FaceContainment, curved_face_containment};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (body, face, strut) = struck();
        for z in [0.1f64, -0.15, -0.4] {
            let q = at(z.acos(), 0.0);
            assert_eq!(
                curved_face_containment(&body, face, q, band),
                Ok(Some(FaceContainment::OnEdge(strut))),
                "on the strut at {q:?}"
            );
        }
    }

    /// **A null edge whose ends have parted is a gap**: the struck
    /// ball's placeholder with its far end moved leaves no region.
    #[test]
    fn a_parted_null_edge_leaves_no_region() {
        let (mut body, face, _) = struck();
        crate::region::part_null_edge(&mut body, at(0.4, 1.0));
        assert!(
            matches!(sphere_face_region(&body, face), Ok(None)),
            "a parted null edge is a gap in the boundary"
        );
    }

    /// **A pole whose side the door reads in band escalates, with its
    /// margin** (D4 ¶1): the zone of the unit sphere between rims at
    /// heights `0.5` and `0.5 − 3ε·sin 60°`, `3ε` apart along every
    /// meridian, inside the band — the ball split by the upper rim, and
    /// the lower rim planted on the face below it as a ring. Each pole is
    /// far off the zone's boundary, and every great circle through it is
    /// a meridian, which meets the two rims at places the band cannot
    /// order: the face's door, every surface cycle kept, escalates on the
    /// order row with its margin at both poles, never a side, and tier 3,
    /// which reads the poles' side through the door, refuses both
    /// `ChartSingularityUndecided` with that margin.
    #[test]
    fn a_pole_read_in_band_escalates_with_its_margin() {
        use crate::construction::{FaceSurface, MefSite, MevSite};
        use crate::entity::LoopBoundary;
        use geom_brep::EdgeCurveSpec;
        let tol = geom_core::Tol::witness();
        let (pi, tau) = (core::f64::consts::PI, core::f64::consts::TAU);
        let (z1, z2) = (0.5, 0.5 - 3.0 * tol.eps() * (pi / 3.0).sin());
        let rim = |z: f64| {
            let r = (1.0f64 - z * z).sqrt();
            let circle = geom::Curve3::circle(
                Point3::new(0.0, 0.0, z),
                Vec3::unit_z(),
                geom_core::Size::fixture(r),
                Vec3::unit_x(),
            );
            (r, circle)
        };
        let mut body = Body::<f64>::new();
        let (r1, upper) = rim(z1);
        let seed = body
            .mvfs(Point3::new(r1, 0.0, z1), geom_brep::FaceSense::ALONG)
            .unwrap();
        body.set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: geom::Surface::Sphere {
                    frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let half = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                Point3::new(-r1, 0.0, z1),
                EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(upper.clone()), 0.0, pi)
                    .unwrap(),
                tol,
            )
            .unwrap();
        let below = body
            .mef(
                MefSite::Chords {
                    he1: half.he_minus,
                    he2: half.he_plus,
                },
                EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(upper), pi, tau).unwrap(),
                FaceSurface::Inherit,
                tol,
            )
            .unwrap();
        // The lower rim, planted on the face below the upper one from a
        // strut to the far side of it, which the ring's making kills.
        let zone = below.face;
        let LoopBoundary::Cycle { first } = body
            .get_loop(body.get_face(zone).unwrap().outer)
            .unwrap()
            .boundary
        else {
            panic!("the outer loop is a cycle")
        };
        let from = body
            .get_vertex(body.get_half_edge(first).unwrap().start)
            .unwrap()
            .point;
        let side = body.points[from].x.signum();
        let (r2, lower) = rim(z2);
        let strut = body
            .mev_line(
                MevSite::Fan {
                    he1: first,
                    he2: first,
                },
                Point3::new(-side * r2, 0.0, z2),
                tol,
            )
            .unwrap();
        let (t_far, t_near) = if side > 0.0 { (pi, tau) } else { (0.0, pi) };
        let fan = MevSite::Fan {
            he1: strut.he_minus,
            he2: strut.he_minus,
        };
        let across = body
            .mev(
                fan,
                Point3::new(side * r2, 0.0, z2),
                EdgeCurveSpec::arc_of_circle(
                    geom_brep::StatedCurve::new(lower.clone()),
                    t_far,
                    t_near,
                )
                .unwrap(),
                tol,
            )
            .unwrap();
        let (t0, t1) = if side > 0.0 { (0.0, pi) } else { (pi, tau) };
        let close = body
            .mef(
                MefSite::Chords {
                    he1: across.he_minus,
                    he2: across.he_plus,
                },
                EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(lower), t0, t1).unwrap(),
                FaceSurface::Inherit,
                tol,
            )
            .unwrap();
        body.kemr(strut.he_plus, strut.he_minus).unwrap();
        for edge in [half.edge, below.edge, across.edge, close.edge] {
            body.describe_at_rest(edge, tol).unwrap();
        }
        crate::mint_pcurves(&mut body, tol).unwrap();
        let zone = body
            .faces
            .iter()
            .find(|(_, f)| !f.rings.is_empty())
            .expect("the lower rim is a ring")
            .0;
        let band = Band::linear(tol).unwrap();
        let mut door = crate::contain::CycleSides::of(&body, zone, band)
            .unwrap()
            .expect("the zone's region");
        for (pole, z) in [("north", 1.0), ("south", -1.0)] {
            let got = door.side(Point3::new(0.0, 0.0, z), band);
            assert!(
                matches!(
                    &got,
                    Err(crate::contain::ContainError::Escalated { diag, .. })
                        if diag.predicate == SphereRegionRead::Order.erased()
                            && !diag.margin.is_invalid()
                ),
                "the {pole} pole is undecided on the order row: {got:?}"
            );
        }
        // Tier 3 reads each pole's side through the door, and refuses it
        // typed, carrying the margin, never a place.
        use geom_brep::chart_singularity::{SideUnread, Singularity, Undecided};
        let (errors, _) = crate::validate::tier3_local_checks(&body, tol, None);
        for pole in [Singularity::North, Singularity::South] {
            assert!(
                errors.iter().any(|e| matches!(
                    e,
                    crate::ValidationError::ChartSingularityUndecided {
                        face: f,
                        point,
                        reading: Undecided::Side(SideUnread::Banded(diag)),
                    } if *f == zone
                        && *point == pole
                        && diag.predicate == SphereRegionRead::Order.erased()
                        && !diag.margin.is_invalid()
                )),
                "tier 3 refuses {pole:?} undecided on the order row: {errors:?}"
            );
        }
        assert!(
            !errors.iter().any(|e| matches!(
                e,
                crate::ValidationError::ChartSingularityNotAVertex { face: f, .. } if *f == zone
            )),
            "no place is read off a margin in band: {errors:?}"
        );
    }

    /// The unit sphere's lune between azimuths `π` and `3π/2`, below the
    /// parallel at polar angle `1`, at `T`: its two meridian arcs run down
    /// to the south pole, a vertex of the face, and its parallel arc is
    /// framed about `−z` from `−y`, as a box row's carve frames it.
    fn pole_lune<T: Decide>(
        turn: fn(f64, f64) -> Option<geom_brep::SpanTurn<T>>,
    ) -> SphereFaceRegion<T> {
        let lift = T::from_f64;
        let v = |x: f64, y: f64, z: f64| Vec3::new(lift(x), lift(y), lift(z));
        let pi = core::f64::consts::PI;
        let edge = |carrier, (t0, t1): (f64, f64), forward, key| RegionEdge {
            edge: EdgeKey::from(KeyData::from_ffi(key)),
            r#loop: LoopKey::default(),
            cycle: 0,
            carrier,
            t0: lift(t0),
            t1: lift(t1),
            turn: turn(t0, t1),
            forward,
            slit: false,
            covered: Default::default(),
        };
        let meridian = |az: f64| {
            geom::Curve3::circle(
                Point3::new(lift(0.0), lift(0.0), lift(0.0)),
                v(-az.sin(), az.cos(), 0.0),
                geom_core::Size::fixture(lift(1.0)),
                v(0.0, 0.0, 1.0),
            )
        };
        let parallel = geom::Curve3::circle(
            Point3::new(lift(0.0), lift(0.0), lift(1f64.cos())),
            v(0.0, 0.0, -1.0),
            geom_core::Size::fixture(lift(1f64.sin())),
            v(0.0, -1.0, 0.0),
        );
        SphereFaceRegion::on(
            fixture_sphere(Point3::new(lift(0.0), lift(0.0), lift(0.0)), lift(1.0)),
            geom_brep::FaceSense::ALONG,
            vec![
                edge(meridian(pi), (1.0, pi), true, 1),
                edge(parallel, (0.0, pi / 2.0), true, 2),
                edge(meridian(1.5 * pi), (1.0, pi), false, 3),
            ],
        )
    }

    /// **The door settles a pole at the certified scalar.** Every great
    /// circle through the north pole passes the south pole at its
    /// antipode, where it meets the lune's two meridian arcs at their
    /// ends; and the great circle through the lune's middle meets its
    /// parallel arc a half turn from the arc's middle, and the one in the
    /// plane `y = 0` reads the arc's phase on its cut. Read as angles,
    /// each was a whole turn's hull at `Interval`, and the pole refused in
    /// band. The north pole is outside, the south pole on the boundary,
    /// and a point of the lune in it, at `f64` and at `Interval`.
    #[test]
    fn the_door_settles_a_pole_at_the_certified_scalar() {
        fn read<T: geom_brep::ScalarLanes>(
            scalar: &str,
            turn: fn(f64, f64) -> Option<geom_brep::SpanTurn<T>>,
        ) {
            let band = Band::new(1e-9, 1e-8).unwrap();
            let lift = T::from_f64;
            let region = pole_lune::<T>(turn);
            let at = |x: f64, y: f64, z: f64| Point3::new(lift(x), lift(y), lift(z));
            let pi = core::f64::consts::PI;
            let (polar, az) = (2.0f64, 1.25 * pi);
            let inside = at(polar.sin() * az.cos(), polar.sin() * az.sin(), polar.cos());
            for (what, p, want) in [
                ("the north pole", at(0.0, 0.0, 1.0), Some(false)),
                ("the south pole", at(0.0, 0.0, -1.0), None),
                ("a point of the lune", inside, Some(true)),
            ] {
                assert_eq!(region.contains(p, band), Ok(want), "{what} at {scalar}");
            }
        }
        read::<f64>("f64", crate::region::fixture_turn);
        read::<geom_core::Interval>("Interval", crate::region::fixture_turn_interval);
    }

    /// **A slit's two edges bound nothing** ([`region::mark_slits`]): on
    /// the unit sphere, the arc of the meridian at azimuth `0` over polar
    /// angles `[1.5, 2.5]` and its twin run back. Every great circle
    /// through a point of the meridian's circle off the slit meets the
    /// two at one point each time it crosses, a tie, and the circles
    /// clear of them meet nothing, so the rays read no side unless the
    /// pair is left out. The sphere less the slit holds every point off
    /// it, its carrier's points off the arc among them, and a point on
    /// the slit is on the boundary. Below the parallel at polar angle
    /// `1` with the slit in it, a point of the meridian's circle above
    /// the parallel is outside, one below the slit inside. At `f64` and
    /// at `Interval`.
    #[test]
    fn a_slits_two_edges_bound_nothing() {
        fn read<T: geom_brep::ScalarLanes>(
            scalar: &str,
            turn: fn(f64, f64) -> Option<geom_brep::SpanTurn<T>>,
        ) {
            let band = Band::new(1e-9, 1e-8).unwrap();
            let lift = T::from_f64;
            let v = |x: f64, y: f64, z: f64| Vec3::new(lift(x), lift(y), lift(z));
            let at = |polar: f64, az: f64| {
                Point3::new(
                    lift(polar.sin() * az.cos()),
                    lift(polar.sin() * az.sin()),
                    lift(polar.cos()),
                )
            };
            let edge = |carrier, (t0, t1): (f64, f64), forward, key| RegionEdge {
                edge: EdgeKey::from(KeyData::from_ffi(key)),
                r#loop: LoopKey::default(),
                cycle: 0,
                carrier,
                t0: lift(t0),
                t1: lift(t1),
                turn: turn(t0, t1),
                forward,
                slit: false,
                covered: Default::default(),
            };
            // Polar angle `t` at azimuth `0`: `(sin t, 0, cos t)`.
            let meridian = || {
                geom::Curve3::circle(
                    Point3::new(lift(0.0), lift(0.0), lift(0.0)),
                    v(0.0, 1.0, 0.0),
                    geom_core::Size::fixture(lift(1.0)),
                    v(0.0, 0.0, 1.0),
                )
            };
            let parallel = geom::Curve3::circle(
                Point3::new(lift(0.0), lift(0.0), lift(1f64.cos())),
                v(0.0, 0.0, -1.0),
                geom_core::Size::fixture(lift(1f64.sin())),
                v(0.0, -1.0, 0.0),
            );
            let slit = [
                edge(meridian(), (1.5, 2.5), true, 1),
                edge(meridian(), (1.5, 2.5), false, 2),
            ];
            let region = |mut edges: Vec<RegionEdge<T>>| {
                region::mark_slits(&mut edges);
                assert!(
                    edges[edges.len() - 2..].iter().all(|e| e.slit),
                    "the twins are a slit at {scalar}"
                );
                SphereFaceRegion::on(
                    fixture_sphere(Point3::new(lift(0.0), lift(0.0), lift(0.0)), lift(1.0)),
                    geom_brep::FaceSense::ALONG,
                    edges,
                )
            };
            let less_the_slit = region(slit.to_vec());
            for (what, p, want) in [
                ("the slit's carrier above it", at(0.5, 0.0), Some(true)),
                ("the slit's carrier below it", at(2.9, 0.0), Some(true)),
                ("a point beside the slit", at(2.0, 0.3), Some(true)),
                ("a point of the slit", at(2.0, 0.0), None),
            ] {
                assert_eq!(
                    less_the_slit.contains(p, band),
                    Ok(want),
                    "the sphere less the slit: {what} at {scalar}"
                );
            }
            let below = region(
                [edge(parallel, (0.0, core::f64::consts::TAU), true, 3)]
                    .into_iter()
                    .chain(slit.iter().cloned())
                    .collect(),
            );
            for (what, p, want) in [
                (
                    "the slit's carrier above the parallel",
                    at(0.5, 0.0),
                    Some(false),
                ),
                (
                    "the slit's carrier below the slit",
                    at(2.9, 0.0),
                    Some(true),
                ),
                ("a point of the slit", at(2.0, 0.0), None),
            ] {
                assert_eq!(
                    below.contains(p, band),
                    Ok(want),
                    "below the parallel, the slit in it: {what} at {scalar}"
                );
            }
        }
        read::<f64>("f64", crate::region::fixture_turn);
        read::<geom_core::Interval>("Interval", crate::region::fixture_turn_interval);
    }

    /// **A slit beside real edges is crossed as nothing**: on the unit
    /// sphere, the cap above the parallel at polar angle `2`, with a slit
    /// on the parallel at polar angle `0.5` over `[0.1, 2π − 0.1]`, its
    /// gap at azimuth `0`. Every ray from a point of the slit's circle,
    /// or from inside it, crosses the slit at one point of both its
    /// edges, a tie, before it reaches the cap's edge, so only the crossing
    /// offer's leaving the slit out lets those rays read the cap's edge.
    /// At `f64` and at `Interval`.
    #[test]
    fn a_slit_beside_real_edges_is_crossed_as_nothing() {
        fn read<T: geom_brep::ScalarLanes>(
            scalar: &str,
            turn: fn(f64, f64) -> Option<geom_brep::SpanTurn<T>>,
        ) {
            let band = Band::new(1e-9, 1e-8).unwrap();
            let lift = T::from_f64;
            let at = |polar: f64, az: f64| {
                Point3::new(
                    lift(polar.sin() * az.cos()),
                    lift(polar.sin() * az.sin()),
                    lift(polar.cos()),
                )
            };
            let parallel = |polar: f64| {
                geom::Curve3::circle(
                    Point3::new(lift(0.0), lift(0.0), lift(polar.cos())),
                    Vec3::new(lift(0.0), lift(0.0), lift(1.0)),
                    geom_core::Size::fixture(lift(polar.sin())),
                    Vec3::new(lift(1.0), lift(0.0), lift(0.0)),
                )
            };
            let edge = |polar: f64, (t0, t1): (f64, f64), forward, key| RegionEdge {
                edge: EdgeKey::from(KeyData::from_ffi(key)),
                r#loop: LoopKey::default(),
                cycle: 0,
                carrier: parallel(polar),
                t0: lift(t0),
                t1: lift(t1),
                turn: turn(t0, t1),
                forward,
                slit: false,
                covered: Default::default(),
            };
            let span = (0.1, core::f64::consts::TAU - 0.1);
            let mut edges = vec![
                edge(2.0, (0.0, core::f64::consts::TAU), true, 1),
                edge(0.5, span, true, 2),
                edge(0.5, span, false, 3),
            ];
            region::mark_slits(&mut edges);
            let region = SphereFaceRegion::on(
                fixture_sphere(Point3::new(lift(0.0), lift(0.0), lift(0.0)), lift(1.0)),
                geom_brep::FaceSense::ALONG,
                edges,
            );
            let pi = core::f64::consts::PI;
            for (what, p, want) in [
                ("inside the slit's circle", at(0.2, pi), Some(true)),
                ("the pole", at(0.0, 0.0), Some(true)),
                (
                    "between the slit and the cap's edge",
                    at(1.0, 1.0),
                    Some(true),
                ),
                ("beside the slit", at(0.55, 2.0), Some(true)),
                ("in the slit's gap", at(0.5, 0.0), Some(true)),
                ("below the cap's edge", at(2.5, 1.0), Some(false)),
                ("on the slit", at(0.5, pi), None),
            ] {
                assert_eq!(region.contains(p, band), Ok(want), "{what} at {scalar}");
            }
        }
        read::<f64>("f64", crate::region::fixture_turn);
        read::<geom_core::Interval>("Interval", crate::region::fixture_turn_interval);
    }

    /// **A root a half turn from its arc's middle, or on its phase's cut,
    /// reads as tightly as any.** From the north pole, the great circle
    /// toward azimuth `5π/4` meets the lune's parallel arc at its middle
    /// and a half turn from it; the one toward azimuth `π` lies in the
    /// plane `y = 0`, against which the arc's phase (`−y` its reference,
    /// about `−z`) is a half turn. Read as angles, the far root and both
    /// of the second's were a whole turn's hull at `Interval`, which the
    /// span reading refused in band. Read as directions, the first leg
    /// lands once, inside the arc, and the second once, at its end.
    #[test]
    fn a_root_opposite_its_arcs_middle_or_on_its_phase_cut_reads_tight() {
        fn read<T: geom_brep::ScalarLanes>(
            scalar: &str,
            turn: fn(f64, f64) -> Option<geom_brep::SpanTurn<T>>,
            hi: fn(T::Value) -> f64,
        ) {
            let band = Band::new(1e-9, 1e-8).unwrap();
            let lift = T::from_f64;
            let region = pole_lune::<T>(turn);
            let pole = Vec3::new(lift(0.0), lift(0.0), lift(1.0));
            let pi = core::f64::consts::PI;
            let rim = 1f64.sin();
            for (az, end) in [(1.25 * pi, false), (pi, true)] {
                let toward = Vec3::new(lift(az.cos()), lift(az.sin()), lift(0.0));
                let at_pole = Point3::origin() + pole * region.radius;
                let leg = region
                    .ray(
                        QueryFoot::read(Legs::charted(&region).surface(), at_pole, band),
                        toward,
                    )
                    .expect("the leg builds");
                let got = region::landings(&region, &region.edges[1], &leg, band);
                let Ok(landings) = got else {
                    panic!("azimuth {az}: the leg lands at {scalar}, got {got:?}")
                };
                assert_eq!(landings.len(), 1, "azimuth {az} at {scalar}");
                let (y, _, sideless) = landings[0];
                let want = Point3::new(rim * az.cos(), rim * az.sin(), 1f64.cos());
                let want = Point3::new(lift(want.x), lift(want.y), lift(want.z));
                let miss = (y.into_parts().0 - want.map(T::without_tangent)).norm();
                assert!(
                    hi(miss) < 1e-12 && sideless == end,
                    "azimuth {az} at {scalar}: {y:?} sideless {sideless}"
                );
            }
        }
        read::<f64>("f64", crate::region::fixture_turn, |x| x);
        read::<geom_core::Interval>(
            "Interval",
            crate::region::fixture_turn_interval,
            geom_core::test_support::RawEnds::hi,
        );
    }

    /// The north pole and points near it, read against the lune `w` wide
    /// from the equator down to the south pole, on the sphere of radius
    /// `8.726e-4` about `(3, −2, 5)`, at the band `(1e-6, 1e-5)`: the
    /// blend4 fillet corner's pose (`blend4_r1_probes::p2_slim_skews…`).
    fn slim_lune<T: Decide>(
        w_deg: f64,
        turn: fn(f64, f64) -> Option<geom_brep::SpanTurn<T>>,
    ) -> (SphereFaceRegion<T>, faces::Shape) {
        let shape = faces::lune(1.0, w_deg.to_radians(), core::f64::consts::FRAC_PI_2, false);
        let region = faces::build::<T>(
            &shape.specs,
            0.0,
            SLIM_CENTRE,
            SLIM_RADIUS,
            geom_brep::FaceSense::ALONG,
            turn,
        );
        (region, shape)
    }

    const SLIM_CENTRE: [f64; 3] = [3.0, -2.0, 5.0];
    const SLIM_RADIUS: f64 = 8.726e-4;

    fn slim_at<T: Decide>(v: [f64; 3]) -> Point3<T> {
        let (c, r) = (SLIM_CENTRE, SLIM_RADIUS);
        Point3::new(
            T::from_f64(c[0] + r * v[0]),
            T::from_f64(c[1] + r * v[1]),
            T::from_f64(c[2] + r * v[2]),
        )
    }

    /// **A slim lune's far pole reads out by the two-leg path.** The 1° and
    /// 2° lunes from the equator down to the south pole, on the blend4
    /// fillet corner's sphere: every ray from the north pole meets the
    /// face only at the south-pole vertex or runs within the band of both
    /// meridian arcs, and the two-leg path crosses them head-on. The pole
    /// and points `1e-3`, `3e-3` and `1e-2` rad from it, at `f64` and at
    /// `Interval`, read out; the nearer ones' first legs end short of the
    /// vertex that puts their arcs' far roots in band. (A 0.1° lune here is
    /// `1.5e-6` wide at the equator, inside the band, and escalates.)
    #[test]
    fn a_slim_lunes_far_pole_reads_out_by_the_two_leg_path() {
        fn read<T: geom_brep::ScalarLanes>(
            scalar: &str,
            turn: fn(f64, f64) -> Option<geom_brep::SpanTurn<T>>,
        ) {
            let band = Band::new(1e-6, 1e-5).unwrap();
            for w in [1.0, 2.0] {
                let (region, _) = slim_lune::<T>(w, turn);
                for off in [0.0, 1e-3, 3e-3, 1e-2] {
                    let p = slim_at::<T>(faces::sph(off, 3.0));
                    assert_eq!(
                        region.contains(p, band),
                        Ok(Some(false)),
                        "{w}° lune, {off:e} rad off its far pole, at {scalar}"
                    );
                }
            }
        }
        read::<f64>("f64", crate::region::fixture_turn);
        read::<geom_core::Interval>("Interval", crate::region::fixture_turn_interval);
    }

    /// **Every two-leg path that decides agrees with the truth.** On slim
    /// lunes (from the equator to a pole, and pole to pole), a tilted cap
    /// and a zone, each sense, at points far from the boundary — the
    /// poles, points near them, and points spread over the sphere — each
    /// path from each target, each way round, that reads a side reads the
    /// face's own. A leg crossing read at the wrong place, or against the
    /// wrong heading, reads the other side somewhere here.
    #[test]
    fn every_two_leg_path_that_decides_agrees_with_the_face() {
        use core::f64::consts::{FRAC_PI_2, PI, TAU};
        fn read<T: geom_brep::ScalarLanes>(
            scalar: &str,
            turn: fn(f64, f64) -> Option<geom_brep::SpanTurn<T>>,
        ) {
            let band = Band::new(1e-6, 1e-5).unwrap();
            let mut shapes = Vec::new();
            for w in [1.0f64, 2.0] {
                for flip in [false, true] {
                    shapes.push(faces::lune(1.0, w.to_radians(), FRAC_PI_2, flip));
                    shapes.push(faces::lune(4.0, w.to_radians(), 0.0, flip));
                }
            }
            shapes.push(faces::cap(0.5, 0.6, false));
            shapes.push(faces::zone(0.4, 0.3, 1.0, false));
            let mut queries = vec![[0.0, 0.0, 1.0], [0.0, 0.0, -1.0]];
            for off in [1e-1, 1e-2] {
                for k in 0..6 {
                    let az = f64::from(k) * TAU / 6.0 + 0.1;
                    queries.push(faces::sph(off, az));
                    queries.push(faces::sph(PI - off, az));
                }
            }
            for i in 0..12 {
                let i = f64::from(i);
                queries.push(faces::sph(
                    0.05 + (PI - 0.1) * (i * 0.618_034).fract(),
                    TAU * (i * 0.414_214).fract(),
                ));
            }
            let (mut settled, mut agreed) = (0, 0);
            for shape in &shapes {
                for sense in [true, false] {
                    let region = faces::build::<T>(
                        &shape.specs,
                        0.0,
                        SLIM_CENTRE,
                        SLIM_RADIUS,
                        geom_brep::FaceSense::of_same_sense(sense),
                        turn,
                    );
                    for &q in &queries {
                        let (inside, d) = (shape.truth)(q);
                        if d * SLIM_RADIUS <= 20.0 * band.escalate() {
                            continue;
                        }
                        let want = inside == sense;
                        let p = slim_at::<T>(q);
                        for target in targets(&region.edges).collect::<Vec<_>>() {
                            for (first_forward, then_forward) in
                                [(true, true), (true, false), (false, true), (false, false)]
                            {
                                let path = Path::Aimed {
                                    target,
                                    first: LegFamily::Crossing,
                                    first_forward,
                                    then_forward,
                                };
                                let foot = region::QueryFoot::read(
                                    Legs::charted(&region).surface(),
                                    p,
                                    band,
                                );
                                if let Ok(got) = region::read_path(&region, foot, path, band) {
                                    settled += 1;
                                    assert_eq!(
                                        got, want,
                                        "{} sense {sense}, {q:?}, at {scalar}",
                                        shape.name
                                    );
                                    agreed += 1;
                                }
                            }
                        }
                    }
                }
            }
            assert!(
                settled > 1000 && agreed == settled,
                "{settled} paths settled at {scalar}"
            );
        }
        read::<f64>("f64", crate::region::fixture_turn);
        read::<geom_core::Interval>("Interval", crate::region::fixture_turn_interval);
    }

    /// Sphere faces built from arc specs in a unit frame, with each one's
    /// truth: a lune, a cap and a zone (PR 6307's review probe).
    #[allow(
        clippy::type_complexity,
        clippy::many_single_char_names,
        clippy::let_and_return,
        dead_code
    )]
    mod faces {
        use super::*;
        use crate::entity::EdgeKey;
        use slotmap::KeyData;
        use std::f64::consts::{FRAC_PI_2, PI, TAU};

        pub(super) type V = [f64; 3];
        pub(super) fn rot(beta: f64, v: V) -> V {
            // rotate about x by beta, then about z by 0.3*beta-ish fixed gamma
            let (s, c) = beta.sin_cos();
            let v = [v[0], c * v[1] - s * v[2], s * v[1] + c * v[2]];
            let (s2, c2) = (0.37f64).sin_cos();
            let v = if beta == 0.0 {
                v
            } else {
                [c2 * v[0] - s2 * v[1], s2 * v[0] + c2 * v[1], v[2]]
            };
            v
        }
        pub(super) fn unrot(beta: f64, v: V) -> V {
            let v = if beta == 0.0 {
                v
            } else {
                let (s2, c2) = (0.37f64).sin_cos();
                [c2 * v[0] + s2 * v[1], -s2 * v[0] + c2 * v[1], v[2]]
            };
            let (s, c) = beta.sin_cos();
            [v[0], c * v[1] + s * v[2], -s * v[1] + c * v[2]]
        }

        /// (center-offset, axis, radius, u_ref, t0, t1, forward) in unit-sphere frame
        pub(super) type Spec = (V, V, f64, V, f64, f64, bool);

        pub(super) fn build<T: Decide>(
            specs: &[Spec],
            beta: f64,
            c: V,
            r: f64,
            sense: geom_brep::FaceSense,
            turn: fn(f64, f64) -> Option<geom_brep::SpanTurn<T>>,
        ) -> SphereFaceRegion<T> {
            let l = T::from_f64;
            let p3 = |v: V| Point3::new(l(v[0]), l(v[1]), l(v[2]));
            let v3 = |v: V| Vec3::new(l(v[0]), l(v[1]), l(v[2]));
            let edges = specs
                .iter()
                .enumerate()
                .map(|(k, &(cen, ax, rad, u, t0, t1, fwd))| {
                    let cen = rot(beta, cen);
                    RegionEdge {
                        edge: EdgeKey::from(KeyData::from_ffi(k as u64 + 1)),
                        r#loop: LoopKey::default(),
                        cycle: 0,
                        carrier: geom::Curve3::circle(
                            p3([c[0] + r * cen[0], c[1] + r * cen[1], c[2] + r * cen[2]]),
                            v3(rot(beta, ax)),
                            geom_core::Size::fixture(l(r * rad)),
                            v3(rot(beta, u)),
                        ),
                        t0: l(t0),
                        t1: l(t1),
                        turn: turn(t0, t1),
                        forward: fwd,
                        slit: false,
                        covered: Default::default(),
                    }
                })
                .collect();
            SphereFaceRegion::on(fixture_sphere(p3(c), l(r)), sense, edges)
        }

        pub(super) fn sph(polar: f64, az: f64) -> V {
            [polar.sin() * az.cos(), polar.sin() * az.sin(), polar.cos()]
        }
        pub(super) fn polar_az(v: V) -> (f64, f64) {
            let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            (
                (v[2] / n).clamp(-1.0, 1.0).acos(),
                v[1].atan2(v[0]).rem_euclid(TAU),
            )
        }
        pub(super) fn ang(a: V, b: V) -> f64 {
            let d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            let x = [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ];
            (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt().atan2(d)
        }

        /// A face: arcs, plus truth (in?, angular distance to boundary) in face frame
        pub(super) struct Shape {
            pub(super) name: String,
            pub(super) specs: Vec<Spec>,
            pub(super) truth: Box<dyn Fn(V) -> (bool, f64)>,
        }

        pub(super) fn meridian(az: f64, t0: f64, t1: f64, fwd: bool) -> Spec {
            (
                [0.0; 3],
                [-az.sin(), az.cos(), 0.0],
                1.0,
                [0.0, 0.0, 1.0],
                t0,
                t1,
                fwd,
            )
        }
        /// parallel at polar `top` from az `hi` down to az `lo` (axis -z)
        pub(super) fn parallel_down(top: f64, lo: f64, hi: f64, fwd: bool) -> Spec {
            (
                [0.0, 0.0, top.cos()],
                [0.0, 0.0, -1.0],
                top.sin(),
                [hi.cos(), hi.sin(), 0.0],
                0.0,
                hi - lo,
                fwd,
            )
        }
        pub(super) fn in_az(az: f64, lo: f64, w: f64) -> (bool, f64) {
            let d = (az - lo).rem_euclid(TAU);
            (d < w, d.min((d - w).abs()).min(TAU - d))
        }

        /// lune [lo, lo+w] in azimuth, polar from `top` to π (south pole vertex); top=0 → pole to pole
        pub(super) fn lune(lo: f64, w: f64, top: f64, flip: bool) -> Shape {
            let hi = lo + w;
            let mut specs = vec![meridian(lo, top, PI, !flip), meridian(hi, top, PI, flip)];
            if top > 0.0 {
                specs.push(parallel_down(top, lo, hi, !flip));
            }
            Shape {
                name: format!("lune w={w:e} top={top} flip={flip}"),
                specs,
                truth: Box::new(move |v| {
                    let (th, az) = polar_az(v);
                    let (ina, da) = in_az(az, lo, w);
                    let inside = ina && th > top;
                    // distance: crude angular distance lower bound
                    let dm = (da * th.sin()).min(PI - th + 0.0).max(0.0);
                    let dm = if inside {
                        dm.min(th - top)
                    } else {
                        dm.max(if th < top { top - th } else { 0.0 })
                    };
                    // for points: distance to meridian arcs approx sin(th)*da; to vertex PI-th
                    let dvert = PI - th;
                    let d = if top > 0.0 {
                        dm.min(dvert.max(0.0)).min((th - top).abs())
                    } else {
                        dm.min(dvert).min(th)
                    };
                    (inside != flip, d)
                }),
            }
        }

        /// cap about axis n (polar alpha, az 0) of angular radius rho
        pub(super) fn cap(alpha: f64, rho: f64, flip: bool) -> Shape {
            let n = sph(alpha, 0.0);
            let u = sph(alpha + FRAC_PI_2, 0.0);
            Shape {
                name: format!("cap alpha={alpha} rho={rho} flip={flip}"),
                specs: vec![(
                    [n[0] * rho.cos(), n[1] * rho.cos(), n[2] * rho.cos()],
                    n,
                    rho.sin(),
                    u,
                    0.0,
                    TAU,
                    !flip,
                )],
                truth: Box::new(move |v| {
                    let a = ang(v, n);
                    ((a < rho) != flip, (a - rho).abs())
                }),
            }
        }

        /// zone between rho1<rho2 about tilted axis
        pub(super) fn zone(alpha: f64, rho1: f64, rho2: f64, flip: bool) -> Shape {
            let n = sph(alpha, 0.0);
            let u = sph(alpha + FRAC_PI_2, 0.0);
            let c = |r: f64| [n[0] * r.cos(), n[1] * r.cos(), n[2] * r.cos()];
            Shape {
                name: format!("zone alpha={alpha} {rho1}..{rho2} flip={flip}"),
                specs: vec![
                    (c(rho1), n, rho1.sin(), u, 0.0, TAU, flip),
                    (c(rho2), n, rho2.sin(), u, 0.0, TAU, !flip),
                ],
                truth: Box::new(move |v| {
                    let a = ang(v, n);
                    (
                        ((a > rho1) && (a < rho2)) != flip,
                        (a - rho1).abs().min((a - rho2).abs()),
                    )
                }),
            }
        }
    }

    /// **No side is read wrong on a face of circle and spline arcs.** Lunes
    /// with a parallel end, and zones, on random frames, each arc carried on
    /// its circle or on that arc's rational quadratic. Each is asked at
    /// random points and at the ones that share a parallel or a meridian
    /// with a corner or its mirrors, up to 30 zero bands off it. A side is
    /// read off the point's angles, and any answer is that side.
    #[test]
    fn faces_of_circle_and_spline_arcs_read_no_wrong_side() {
        use core::f64::consts::{PI, TAU};
        use faces::{build, lune, rot, sph, zone};
        const ZERO: f64 = 1e-9;
        let b = Band::new(ZERO, 10.0 * ZERO).unwrap();
        let mut rng = test_utils::fuzz::start("sphere_region::circle_and_spline_arcs");
        let (mut asked, mut answered, mut inside) = (0, 0, 0);
        for case in 0..test_utils::fuzz::scaled(24) {
            let flip = case % 4 >= 2;
            let (lo, w, top) = (
                rng.range(0.0, TAU),
                rng.range(0.4, 2.8),
                rng.range(0.3, 2.5),
            );
            let shape = if case % 2 == 0 {
                lune(lo, w, top, flip)
            } else {
                zone(rng.range(0.0, 3.0), 0.3 * w, 0.3 * w + 0.5, flip)
            };
            let beta = rng.range(0.1, 3.0);
            let mut region = build::<f64>(
                &shape.specs,
                beta,
                [0.0; 3],
                1.0,
                geom_brep::FaceSense::ALONG,
                crate::region::fixture_turn,
            );
            for e in &mut region.edges {
                if rng.below(2) == 0 {
                    *e = crate::region::fixture_spline_of_arc(e);
                }
            }
            for _ in 0..60 {
                let mut at = (rng.range(0.05, 3.09), rng.range(0.0, TAU));
                let off = [0.0, 0.5, 3.0, 30.0][rng.below(4)] * ZERO;
                let kind = rng.below(4);
                if kind != 0 {
                    at.0 = [top, PI - top][rng.below(2)] + off;
                }
                if kind != 1 {
                    at.1 = [lo, lo + w, lo + PI, lo + w + PI, -lo][rng.below(5)] + off;
                }
                let v = sph(at.0, at.1);
                let (side, clear) = (shape.truth)(v);
                if clear < 1e-7 {
                    continue;
                }
                asked += 1;
                let p = rot(beta, v);
                if let Ok(Some(read)) = region.contains(Point3::new(p[0], p[1], p[2]), b) {
                    answered += 1;
                    inside += usize::from(read);
                    assert_eq!(read, side, "case {case}, {}, {at:?}", shape.name);
                }
            }
        }
        println!("{answered} of {asked} answered, {inside} of them inside");
        assert!(4 * answered > 3 * asked, "{answered} of {asked} answered");
        assert!(inside > asked / 20, "{inside} of {asked} inside");
    }

    /// **A crossing beside a spline arc's end is landed or set aside,
    /// never lost.** The arc of the circle at polar angle 1 over the
    /// azimuths `(0.3, 2.5)`, carried on its exact rational quadratic, and
    /// the great circles from the north pole toward azimuths `d` metres
    /// along the arc from either end, `d` from inside the band's zero to
    /// `10⁻⁴` and finely about its escalation: the reading lands within the band of the crossing (at the
    /// end itself where the end lies on the leg's plane), or sets the path
    /// aside. No reading answers that the leg misses the arc.
    #[test]
    fn a_crossing_beside_a_spline_end_is_never_lost() {
        let b = Band::new(1e-9, 1e-8).unwrap();
        let (polar, azimuths) = (1.0f64, (0.3, 2.5));
        let rim = RegionEdge {
            edge: EdgeKey::from(KeyData::from_ffi(1)),
            r#loop: LoopKey::default(),
            cycle: 0,
            carrier: geom::Curve3::circle(
                Point3::new(0.0, 0.0, polar.cos()),
                Vec3::new(0.0, 0.0, 1.0),
                geom_core::Size::fixture(polar.sin()),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            t0: azimuths.0,
            t1: azimuths.1,
            turn: None,
            forward: true,
            slit: false,
            covered: Default::default(),
        };
        let arc = crate::region::fixture_spline_of_arc(&rim);
        let region = SphereFaceRegion::on(
            fixture_sphere(Point3::origin(), 1.0),
            geom_brep::FaceSense::ALONG,
            vec![arc.clone()],
        );
        let pole = Point3::new(0.0, 0.0, 1.0);
        let mut lost: Vec<String> = Vec::new();
        let ds = (-10..-3)
            .flat_map(|k| [1.0, 2.0, 5.0].map(|m| m * 10f64.powi(k)))
            .chain([0.6, 0.8, 0.9, 1.1, 1.2, 1.5].map(|m| m * 1e-8));
        for d in ds {
            let step = d / polar.sin();
            for (end, az) in [("start", azimuths.0 + step), ("end", azimuths.1 - step)] {
                let toward = Vec3::new(az.cos(), az.sin(), 0.0);
                let foot = QueryFoot::read(Legs::charted(&region).surface(), pole, b);
                let leg = region.ray(foot, toward).expect("the leg builds");
                if let Ok(got) = region::landings(&region, &arc, &leg, b)
                    && !got
                        .iter()
                        .any(|l| (l.0.into_parts().0 - at(polar, az)).norm() <= b.escalate())
                {
                    lost.push(format!("{d:e} from the {end}: landings {got:?}"));
                }
            }
        }
        assert!(lost.is_empty(), "crossings lost: {lost:#?}");
    }
}

#[cfg(test)]
#[path = "sphere_region_spline_rows.rs"]
mod sphere_region_spline_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
#[path = "sphere_stand_rows.rs"]
mod sphere_stand_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod zz_order_probe {
    use super::*;
    use crate::entity::{EdgeKey, LoopKey};
    use slotmap::KeyData;
    use std::collections::BTreeMap;

    #[derive(Clone, Copy, Debug)]
    struct Plane { m: Vec3<f64>, c: f64, u: Vec3<f64> }
    impl Plane {
        /// The circle through `q` along `d`, its plane leant by `lean`.
        fn through(q: Vec3<f64>, d: Vec3<f64>, lean: f64) -> Self {
            let g = q.cross(d).normalize();
            let m = (g * lean.cos() + q * lean.sin()).normalize();
            let c = m.dot(q);
            Self { m, c, u: (q - m * c).normalize() }
        }
        fn rad(&self) -> f64 { (1.0 - self.c * self.c).sqrt() }
        fn at(&self, t: f64) -> Vec3<f64> {
            self.m * self.c + (self.u * t.cos() + self.m.cross(self.u) * t.sin()) * self.rad()
        }
        fn par(&self, x: Vec3<f64>) -> f64 {
            x.dot(self.m.cross(self.u)).atan2(x.dot(self.u))
        }
        fn side(&self, x: Vec3<f64>) -> f64 { self.m.dot(x) - self.c }
        fn edge(&self, a: f64, b: f64, key: u64) -> RegionEdge<f64> {
            let (t0, t1, forward) = if a < b { (a, b, true) } else { (b, a, false) };
            RegionEdge {
                edge: EdgeKey::from(KeyData::from_ffi(key)),
                r#loop: LoopKey::default(),
                cycle: 0,
                carrier: geom::Curve3::circle(
                    Point3::origin() + self.m * self.c, self.m,
                    geom_core::Size::fixture(self.rad()), self.u),
                t0, t1,
                turn: crate::region::fixture_turn(t0, t1),
                forward, slit: false, covered: Default::default(),
            }
        }
    }

    #[test]
    fn zz_order() {
        let mut rng = test_utils::fuzz::start("zz_order");
        let mut seen: BTreeMap<String, [usize; 6]> = BTreeMap::new();
        let surface = geom::Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let mut wrongs = 0;
        let mut shapes = 0;
        let mut reasons: BTreeMap<String, usize> = BTreeMap::new();
        let mut order: BTreeMap<String, [usize; 3]> = BTreeMap::new();
        for eps in [1e-6, 1e-9, 1.37e-12] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            for small in [false, true] {
                for slope in [1e-6, 1e-5, 1e-4, 1e-3, 1e-1] {
                    for sep in [0.3, 1.0, 2.0, 5.0, 10.0, 20.0, 100.0, 1e4] {
                        for _ in 0..test_utils::fuzz::scaled(200) {
                            let mut unit = || loop {
                                let v = Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
                                if v.norm() > 0.2 && v.norm() < 1.0 { break v.normalize(); }
                            };
                            let p = unit();
                            let along = unit();
                            let along = (along - p * along.dot(p)).normalize();
                            let leg = Plane::through(p, along, if small { rng.range(0.2, 0.9) } else { 0.0 });
                            let a0 = rng.range(0.2, 0.8);
                            let heading = |t: f64| (leg.m.cross(leg.u) * t.cos() - leg.u * t.sin()).normalize();
                            let sign = [1.0, -1.0][rng.below(2)];
                            let ta = a0 + sign * sep * eps / leg.rad();
                            let qa = leg.at(ta).normalize();
                            let qb = leg.at(a0).normalize();
                            let ha = heading(ta);
                            let wa = qa.cross(ha);
                            let up = [1.0, -1.0][rng.below(2)];
                            let da = (ha + wa * (up * slope)).normalize();
                            // As bent as the leg, or by a drawn bend.
                            let lean = if rng.below(2) == 0 { leg.c.asin() } else { rng.range(-0.8, 0.8) };
                            let a = Plane::through(qa, da, lean);
                            let hb = heading(a0);
                            let beta = rng.range(0.3, core::f64::consts::PI - 0.3);
                            let b = Plane::through(qb, hb * beta.cos() + qb.cross(hb) * beta.sin(), 0.0);
                            // The corner: both planes and the sphere, from qb.
                            let mut v = qb;
                            for _ in 0..8 {
                                let (fa, fb, fs) = (a.side(v), b.side(v), (v.dot(v) - 1.0) / 2.0);
                                let (n1, n2, n3) = (a.m, b.m, v);
                                let det = n1.dot(n2.cross(n3));
                                v = v - (n2.cross(n3) * fa + n3.cross(n1) * fb + n1.cross(n2) * fs) / det;
                            }
                            let v = v.normalize();
                            let (va, vb) = (a.par(v), b.par(v));
                            let (la, lb) = (rng.range(0.05, 1.0), rng.range(0.05, 1.0));
                            let (sa, sb) = ([1.0, -1.0][rng.below(2)], [1.0, -1.0][rng.below(2)]);
                            let (wa_t, xb_t) = (va + sa * la, vb + sb * lb);
                            let (w, x) = (a.at(wa_t).normalize(), b.at(xb_t).normalize());
                            let cp = Plane::through(w, (x - w * x.dot(w)).normalize(), 0.0);
                            let ang = cp.par(x);
                            let edges = vec![a.edge(va, wa_t, 1), cp.edge(0.0, ang, 2), b.edge(xb_t, vb, 3)];
                            let clear = a.side(p).abs().min(b.side(p).abs()).min(cp.side(p).abs());
                            if clear < 50.0 * eps { continue; }
                            // A bent side whose bulge leaves the other two sides is no triangle.
                            let probe = (0..=32).all(|k| {
                                let y = a.at(va + (wa_t - va) * f64::from(k) / 32.0);
                                cp.side(y) * cp.side(v) >= -1e-9 && (k == 0 || b.side(y) * b.side(w) >= -1e-9)
                            });
                            if !probe || a.side(x).abs() < 1e-3 || b.side(w).abs() < 1e-3 { continue; }
                            let inside = a.side(p) * a.side(x) > 0.0 && b.side(p) * b.side(w) > 0.0 && cp.side(p) * cp.side(v) > 0.0;
                            let round = (w - v).cross(x - v).dot(v) > 0.0;
                            // Where the edge is bent the chord's turn is not the corner's.
                            let turn = {
                                let tw = a.at(va + sa * 1e-4) - v;
                                let tx = b.at(vb + sb * 1e-4) - v;
                                tw.cross(tx).dot(v) > 0.0
                            };
                            if round != turn { continue; }
                            // The boundary's turns about `p`, seen along `p`: independent of the planes' sides.
                            let (e1, e2) = p.orthonormal_basis();
                            let mut round_p = 0.0;
                            let mut mean = Vec3::new(0.0, 0.0, 0.0);
                            let mut last: Option<f64> = None;
                            for (pl, from, to) in [(&a, va, wa_t), (&cp, 0.0, ang), (&b, xb_t, vb)] {
                                for k in 0..=8000 {
                                    let y = pl.at(from + (to - from) * f64::from(k) / 8000.0);
                                    mean = mean + y;
                                    let az = y.dot(p.cross(e1)).atan2(y.dot(e1));
                                    let _ = e2;
                                    if let Some(l) = last {
                                        let mut d = az - l;
                                        if d > core::f64::consts::PI { d -= core::f64::consts::TAU }
                                        if d < -core::f64::consts::PI { d += core::f64::consts::TAU }
                                        round_p += d;
                                    }
                                    last = Some(az);
                                }
                            }
                            if clear < 1e-6 || mean.dot(p) < 0.0 { continue; }
                            let wound = round_p.abs() > 3.0;
                            if wound != inside { shapes += 1; }
                            let want = wound == round;
                            let charted = Charted::record(Default::default(), &surface);
                            let region = SphereFaceRegion::on(charted, geom_brep::FaceSense::ALONG, edges);
                            let foot = QueryFoot::read(&surface, Point3::origin() + p, band);
                            let course = if small {
                                let pole = QueryFoot::read(&surface, Point3::origin() + leg.m, band);
                                SurfaceCurve::about(&region.charted, pole.uv(), foot.uv(), true).unwrap().starting_at(foot.at()).unwrap()
                            } else {
                                SurfaceCurve::great_circle(&region.charted, foot.uv(), along).unwrap().starting_at(foot.at()).unwrap()
                            };
                            let run = Leg::whole(Round::on(course));
                            let key = format!("{eps:>8e} {} slope {slope:e} sep {sep:>6}", if small { "small" } else { "great" });
                            let tally = seen.entry(key.clone()).or_default();
                            // How the shallow edge's crossing and the steep one's are read.
                            let ends = [0, 2].map(|k| region::meetings_alone(&region, &region.edges[k], &run, band)
                                .map(|(l, u)| (l.iter().map(|l| l.2).collect::<Vec<_>>(), u.len())));
                            let places = [0, 2].map(|k| region::meetings_alone(&region, &region.edges[k], &run, band).ok()
                                .and_then(|(l, _)| l.iter().map(|l| leg.par(l.0.into_parts().0 - Point3::origin()))
                                    .min_by(|x, y| (x - a0).abs().total_cmp(&(y - a0).abs()))));
                            if let [Some(x), Some(y)] = places && (x - ta).abs() < 1e-2 && (y - a0).abs() < 1e-2 {
                                let o = order.entry(format!("{eps:e}")).or_default();
                                o[0] += 1;
                                if (x - y) * (ta - a0) < 0.0 { o[1] += 1; if let Ok((l, _)) = &ends[0] && l.iter().all(|e| !*e) { o[2] += 1;
                                    println!("REV {key}: lean {} beta {beta:.3} off {:.3} eps, got a {:.3} eps from a0 (true {:.3}), b {:.3} eps, corner from a0 {:.3} eps, off leg {:.3} eps, ends {ends:?}, places {:?}, read {:?} want {want}", a.c, 0.0,
                                        (x - a0) * leg.rad() / eps, (ta - a0) * leg.rad() / eps, (y - a0) * leg.rad() / eps, (v - qb).norm() / eps, leg.side(v) / eps,
                                        [0, 2].map(|k| region::meetings_alone(&region, &region.edges[k], &run, band).map(|(l, u)| (l.iter().map(|l| ((leg.par(l.0.into_parts().0 - Point3::origin()) - a0) * leg.rad() / eps, l.1, l.2, l.0.into_parts().1)).collect::<Vec<_>>(), u.len()))),
                                        region::read_leg(&region, &run, band)); } }
                            }
                            if let Ok((l, _)) = &ends[0] { if l.iter().any(|e| *e) { tally[3] += 1 } else if !l.is_empty() { tally[4] += 1 } else { tally[5] += 1 } }
                            match region::read_leg(&region, &run, band) {
                                Ok(got) if got == want => tally[0] += 1,
                                Ok(_) => {
                                    tally[1] += 1;
                                    wrongs += 1;
                                    if wrongs < 12 { println!("WRONG {key}: want {want} p {p:?} leg {leg:?} a {a:?} {va} {wa_t} b {b:?} {xb_t} {vb} v {v:?} w {w:?} x {x:?} ends {ends:?}"); }
                                }
                                Err(why) => { tally[2] += 1; *reasons.entry(format!("{why:?}").chars().take(40).collect()).or_default() += 1 }
                            }
                        }
                    }
                }
            }
        }
        println!("OP shapes the planes misjudge: {shapes}, wrong {wrongs}"); println!("OP both met, order reversed, and the shallow one inside its edge: {order:?}"); println!("OP asides {reasons:?}"); println!("OP key: right wrong aside | shallow edge: at an end, inside, none");
        for (k, v) in seen { println!("OP {k}: {v:?}"); }
    }
}
