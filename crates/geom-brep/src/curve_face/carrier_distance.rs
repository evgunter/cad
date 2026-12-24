//! **A point's distance from a surface carrier, and a run of a curve
//! certified on one.**
//!
//! [`distance`] is a point's signed distance from the carrier, with its
//! foot and the unit normal there, on the carriers that have one in
//! closed form: a plane, a sphere, a cylinder and a ring torus. ρ is the
//! carrier's reach ([`reach`]), the distance from it to its medial axis:
//! a sphere's or a cylinder's radius, a ring torus's `min(r, R − r)`, and
//! no bound on a plane. Within ρ of the carrier the distance is smooth,
//! and its second derivative along any unit direction is at most
//! `1/(ρ − |dist|)`.
//!
//! A cone has its [`height`] alone, the distance from its nearer nappe,
//! smooth within [`cone_reach`] of it.
//!
//! [`run_on`] ([`run_within`]) is the curve × face lane's reading of "a run everywhere
//! decided on the other object", the premise of the end rule
//! ([`crate::curve_pair::Span::place_root`]).

use geom_core::bisect::{Budget, Step, bisect, bisect_within};
use geom_core::k_stats::{self, AttemptEnd, Ended, Unanswered, decide};
use geom_core::{Band, Decide, Margin, NonzeroSign, Point3, Real, Sign, Vec3};

use crate::claim::at_least;
use crate::curve_pair::MeetFault;

/// A carrier's reach ρ, the distance from it to its medial axis (module
/// docs).
#[derive(Clone, Copy, Debug)]
pub enum MedialDistance<T> {
    /// The distance to the medial axis.
    Bounded(T),
    /// A plane's: it has no medial axis, and its level sets do not bend.
    Unbounded,
}

/// The carrier's reach; `None` for a kind with no distance here.
pub fn reach<T: Real>(surface: &geom::Surface<T>) -> Option<MedialDistance<T>> {
    match *surface {
        geom::Surface::Sphere { radius, .. } | geom::Surface::Cylinder { radius, .. } => {
            Some(MedialDistance::Bounded(radius.get()))
        }
        geom::Surface::Torus { ring, .. } => Some(MedialDistance::Bounded(
            ring.minor_radius()
                .min(ring.major_radius() - ring.minor_radius()),
        )),
        geom::Surface::Plane { .. } => Some(MedialDistance::Unbounded),
        // A sheet's medial axis reaches its apexes, and no distance to
        // it is written yet.
        geom::Surface::Cone { .. }
        | geom::Surface::Spindle { .. }
        | geom::Surface::Nurbs(_)
        | geom::Surface::Approx(_) => None,
    }
}

/// **A point's signed distance from the carrier, its foot on it, and the
/// unit normal there** (the distance's gradient),
/// posed well-conditioned (standing claim 1, `[simple.conditioned]`) and
/// then read as exact: every quantity from `q − origin`, the surface's
/// stored origin; an axis's offset as `|e × n|` and its direction as
/// `n × (e × n)`, never `e − (e·n)n`, which cancels far along it; and the
/// foot from `q` itself, `q − n̂·dist`, never `centre + w·(R/|w|)`, which
/// rounds at the centre's scale however near `q` lies.
pub fn distance<T: Real>(
    surface: &geom::Surface<T>,
    q: Point3<T>,
) -> Option<(T, Point3<T>, Vec3<T>)> {
    // The foot along the unit normal through `q`, from a vector along it.
    let read = |along: Vec3<T>, dist: T| {
        let n = along.normalize();
        Some((dist, q - n * dist, n))
    };
    match *surface {
        geom::Surface::Sphere { frame, radius, .. } => {
            let w = q - frame.origin();
            read(w, w.norm() - radius.get())
        }
        geom::Surface::Cylinder { frame, radius, .. } => {
            let (e, n) = (q - frame.origin(), frame.axis_unit().get());
            let across = e.cross(n);
            read(n.cross(across), across.norm() - radius.get())
        }
        geom::Surface::Torus { frame, ring } => {
            let (major_radius, minor_radius) = (ring.major_radius(), ring.minor_radius());
            let (e, n) = (q - frame.origin(), frame.axis_unit().get());
            let (h, across) = (e.dot(n), e.cross(n));
            let rho = across.norm();
            let dist = ((rho - major_radius).powi(2) + h.powi(2)).sqrt() - minor_radius;
            // Along `(ρ − R)·ô + h·n`, `ô` the axis offset's direction.
            read(
                n.cross(across).normalize() * (rho - major_radius) + n * h,
                dist,
            )
        }
        geom::Surface::Plane { frame, .. } => {
            let n = frame.axis_unit().get();
            read(n, (q - frame.origin()).dot(n))
        }
        geom::Surface::Cone { .. }
        | geom::Surface::Spindle { .. }
        | geom::Surface::Nurbs(_)
        | geom::Surface::Approx(_) => None,
    }
}

/// **A bound on the second derivative of the distance along a curve,
/// over a piece** ([`piece_range`]'s `curl`): `1/(ρ − |dist(m)| − ℓ)` for
/// the surface's level sets, where `off_axis` reads that gap decided
/// positive (the piece keeps clear of the medial axis), plus the curve's
/// own curvature `bend`; on a plane, whose level sets are flat, `bend`
/// alone. `None` where the piece is not read clear of the axis, and
/// where `bend` is no finite length (a spline's crease or cusp).
pub fn piece_curl<T: Real>(
    rho: MedialDistance<T>,
    bend: T,
    dist: T,
    ell: T,
    off_axis: impl FnOnce(T) -> bool,
) -> Option<T> {
    match rho {
        _ if !geom_core::is_finite_length(bend) => None,
        MedialDistance::Unbounded => Some(bend),
        MedialDistance::Bounded(rho) => {
            let axis_gap = rho - dist.abs() - ell;
            off_axis(axis_gap).then(|| T::one() / axis_gap + bend)
        }
    }
}

/// The distance's derivative along a curve, in magnitude: the unit
/// normal at the foot against the curve's unit tangent.
pub fn slope_along<T: Real>(normal: Vec3<T>, tangent: Vec3<T>) -> T {
    (normal.dot(tangent) / tangent.norm()).abs()
}

/// **The range of `|dist|` over a piece of a curve**, the least it can be
/// and the greatest: the one home of the bound, read below by a reader
/// that clears a piece past a width and above by one that certifies a
/// piece within one. The piece reaches at most `ell` metres along the
/// curve from its middle, where the distance is `dist` and its
/// derivative along the curve `slope` ([`slope_along`]). Two bounds, the
/// tighter taken at each end:
///
/// - `|dist| ∓ ell`, since the distance is 1-Lipschitz;
/// - with `curl` a bound on the distance's second derivative along the
///   curve over the piece ([`piece_curl`]), `|dist| ∓ (ell·slope +
///   ell²·curl/2)`.
///
/// At `Interval`, a `curl` unbounded above leaves the second bound
/// unbounded, which the tighter-of drops.
pub fn piece_range<T: Real>(dist: T, slope: T, ell: T, curl: Option<T>) -> (T, T) {
    signed_range(dist.abs(), slope, ell, curl)
}

/// **The range of a signed stand-off over a piece of a curve**: at `dist`
/// at the piece's middle, and [`piece_range`]'s bound either way of it, so
/// the side is kept.
pub(crate) fn signed_range<T: Real>(dist: T, slope: T, ell: T, curl: Option<T>) -> (T, T) {
    let swing = curl.map_or(ell, |curl| {
        ell.min(ell * slope + ell.powi(2) * curl * T::from_f64(0.5))
    });
    (dist - swing, dist + swing)
}

/// **A run of a carrier, by the parameters of its two ends**, told apart
/// by what the reader holds of them and not by which is the lesser.
#[derive(Clone, Copy, Debug)]
pub struct Run<T> {
    /// Where the reader already holds the carrier on the object: a root,
    /// or the far end of a meeting's own run.
    pub root: T,
    /// The end the reader asks about.
    pub end: T,
}

impl<T: Real> Run<T> {
    /// The run's parameters, ascending.
    pub(super) fn ascending(self) -> (T, T) {
        super::ascending((self.root, self.end))
    }
}

/// The question whether an end of a run is decided off the object
/// ([`run_within_reading`]), read end first and then root: `Positive`
/// where one is, whichever side it lies on.
const END_RUN_OFF: &str = "curve_face_end_run_off";

/// The most pieces [`run_on`] reads before it certifies nothing.
const RUN_BUDGET: usize = 64;

/// The meter a refusal names where a root's place turns on a run not
/// certified within [`RUN_BUDGET`] pieces, every point read within the
/// band's zero ([`RunReading::Uncertified`] with no diagnosis).
pub(super) const END_RUN_BUDGET: &str = "curve_face_end_run_budget";

/// **Whether every point of `carrier` over `run` is decided on
/// `surface`**: within the band's zero of it ([`run_within`], by the
/// surface's [`distance`] and [`reach`]). `false`
/// on a surface with no distance here (a cone, a spline), and wherever
/// [`run_reading`] is not [`RunReading::On`].
pub fn run_on<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    band: Band,
) -> bool {
    run_reading(surface, carrier, run, band) == RunReading::On
}

/// **What a run of a carrier reads against a surface** ([`run_reading`]):
/// on it throughout, a point of it decided off it, or neither.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RunReading {
    /// Every point of the run decided within the band's zero of the
    /// surface: the end rule's certificate.
    On,
    /// A point of the run decided past the band's zero of the surface,
    /// either side; and a run with an end in the band's gap that its
    /// pieces did not certify, read as not joined, which decides nothing
    /// about the run ([`run_within_reading`]).
    Off,
    /// Neither: a point of the run read in the band's gap (with its
    /// diagnosis), or the run not certified within [`RUN_BUDGET`] pieces
    /// though every point read was within the band's zero (`None`).
    Uncertified(Option<geom_core::Indeterminate>),
    /// The surface has no distance here (a cone, a spline): no run is
    /// read, and an end rule reads its chords alone, as it always has
    /// there.
    Unread,
}

/// **[`run_on`], three ways** ([`RunReading`]): what an end rule owes an
/// end turns on it, a meeting where the run is on, none where it is
/// decided off, and a refusal where it is neither.
pub fn run_reading<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    band: Band,
) -> RunReading {
    reach(surface).map_or(RunReading::Unread, |rho| {
        let dist = |q| distance(surface, q).map(|(dist, _, normal)| (dist, normal));
        run_within_reading(dist, rho, carrier, run, band)
    })
}

/// **A line's run from a root of its offset to a plane, read at its
/// end**: `run` is the end rule's, from the root to an
/// end's parameter ([`crate::curve_pair::Span::place_root`]). The offset
/// is affine along the line and zero at the root, so over the run its
/// magnitude is greatest at the end: the run is on the plane where the
/// carrier's point at `end` is decided within the band's zero of it, off
/// where decided past it, and uncertified in the band's gap. The root's
/// own enclosure is never read, so a root enclosed over a long stretch of
/// a line at a shallow tilt is joined as the exact root is.
pub fn line_run_from_a_root<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    band: Band,
) -> RunReading {
    end_reading(surface, carrier, run.end, band)
}

/// **The carrier's point at `t` read by its distance from the surface**:
/// on within the band's zero, off past it, uncertified in its gap, and
/// [`RunReading::Unread`] on a surface with no distance here (a cone, a
/// spline).
pub(super) fn end_reading<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    t: T,
    band: Band,
) -> RunReading {
    distance(surface, carrier.eval(t)).map_or(RunReading::Unread, |(dist, ..)| end_at(dist, band))
}

/// [`end_reading`] of a point at distance `dist` from the surface.
fn end_at<T: Decide>(dist: T, band: Band) -> RunReading {
    match decide("curve_face_end_run_at", Margin::of(dist), band) {
        Ok(Sign::Zero) => RunReading::On,
        Ok(Sign::Positive | Sign::Negative) => RunReading::Off,
        Err(diag) => RunReading::Uncertified(Some(diag)),
    }
}

/// [`run_on`] the plane through `origin` with unit normal `normal`.
pub fn run_on_plane<T: Decide>(
    (origin, normal): (Point3<T>, Vec3<T>),
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    band: Band,
) -> bool {
    let dist = |q: Point3<T>| Some(((q - origin).dot(normal), normal));
    run_within(dist, MedialDistance::Unbounded, carrier, run, band)
}

/// A circle's centre, read through its readings: its point at `0`, back
/// along its seam by its radius.
fn circle_centre<T: Real>(circle: &geom::Circle<T>) -> Point3<T> {
    use geom::Conic;
    circle.point_at(T::zero()) - circle.u_ref() * circle.radius()
}

/// K name: the frame a wall surface is minted on: a plane's
/// ([`geom_core::RigidMotion::from_axis_and_reference`] in
/// `plane_through`) and a cylinder's
/// ([`geom_core::RigidMotion::from_aim_and_reference`] in
/// `cylinder_over`).
const WALL_FRAME: &str = "curve_face_wall_frame";

/// The cylinder over a circle: its own frame's axis and seam, its radius.
/// `None` where the frame or the radius is not decided.
fn cylinder_over<T: Decide>(circle: &geom::Circle<T>, band: Band) -> Option<geom::Surface<T>> {
    let motion = geom_core::RigidMotion::from_aim_and_reference(
        circle_centre(circle),
        circle.axis_unit(),
        circle.u_ref(),
        WALL_FRAME,
        band,
    )
    .ok()?;
    let radius = geom::Radius::of_size(
        circle.radius_size(),
        geom::RadiusMint::Convention.site(),
        band,
    )
    .ok()?;
    Some(geom::Surface::Cylinder {
        frame: geom::Frame::of_motion(&motion),
        radius,
    })
}

/// The plane through `origin` with normal along `normal`, `reference` its
/// seam. `None` where the frame is not decided.
pub fn plane_through<T: Decide>(
    origin: Point3<T>,
    normal: Vec3<T>,
    reference: Vec3<T>,
    band: Band,
) -> Option<geom::Surface<T>> {
    let motion = geom_core::RigidMotion::from_axis_and_reference(
        origin, normal, reference, WALL_FRAME, band,
    )
    .ok()?;
    Some(geom::Surface::Plane {
        frame: geom::Frame::of_motion(&motion),
    })
}

/// **A curve's wall against a face whose normal at the vertex `at` is
/// `n`**: a surface through the curve, square to the face there as far
/// as the curve allows, which a curve leaving the vertex in the face
/// crosses where it crosses the curve.
///
/// - A line's is the plane through it holding `n`: its positive side is
///   `n̂ × t` (`t` the line's direction).
/// - A circle has two: its own plane (positive along its axis), and the
///   cylinder over it (positive outward). Each one's normal at the vertex
///   is square to the circle's tangent, so `n` lies between them; the
///   wall is the squarer to the face, the one whose normal reads the
///   smaller cosine against `n` (`curve_face_wall_kind`, the difference
///   of the two cosines levered at the circle's radius). So a circle in
///   a plane face has the cylinder and a rim on a cylinder its own
///   plane; a circle of latitude `λ` on a sphere has its own plane below
///   `45°` and the cylinder above it; a rim on a cone has its own plane
///   where the cone is steep (its half-angle under `45°`) and the
///   cylinder where it is flat. Where the two read alike within the band,
///   both are as square, and the wall is its own plane.
///
/// `None` for any other curve, and where the wall's frame or radius is
/// not decided.
pub fn wall<T: Decide>(
    curve: &geom::Curve3<T>,
    n: Vec3<T>,
    at: Point3<T>,
    band: Band,
) -> Option<geom::Surface<T>> {
    let n = n.normalize();
    if let Some(line) = curve.as_line() {
        let dir = line.dir.get();
        return plane_through(line.origin, n.cross(dir), dir, band);
    }
    let circle = curve.as_circle()?;
    if over(circle, n, at, band) {
        cylinder_over(circle, band)
    } else {
        plane_of(circle, band)
    }
}

/// **A curve's [`wall`], and the surface through it square to that one all
/// along it**: a point's distance from the curve is the root of the sum of
/// the squares of its distances from the two on a line, and at most that on
/// a circle. An ellipse's is the plane it lies in, and it has no second.
/// `None` where the curve has no wall, and where a frame or a radius is not
/// decided.
pub fn walls<T: Decide>(
    curve: &geom::Curve3<T>,
    n: Vec3<T>,
    at: Point3<T>,
    band: Band,
) -> Option<(geom::Surface<T>, Option<geom::Surface<T>>)> {
    if let geom::Curve3::Ellipse(ellipse) = curve {
        let start = curve.eval(T::zero());
        let own = plane_through(start, ellipse.axis(), curve.deriv(T::zero()), band)?;
        return Some((own, None));
    }
    let own = wall(curve, n, at, band)?;
    let across = if let Some(line) = curve.as_line() {
        let dir = line.dir.get();
        plane_through(line.origin, dir.cross(n.cross(dir)), dir, band)?
    } else {
        let circle = curve.as_circle()?;
        match own {
            geom::Surface::Plane { .. } => cylinder_over(circle, band)?,
            _ => plane_of(circle, band)?,
        }
    };
    Some((own, Some(across)))
}

/// The plane a circle lies in, positive along its axis.
fn plane_of<T: Decide>(circle: &geom::Circle<T>, band: Band) -> Option<geom::Surface<T>> {
    plane_through(
        circle_centre(circle),
        circle.axis_unit().get(),
        circle.u_ref(),
        band,
    )
}

/// Whether the cylinder over the circle is squarer than its plane to a
/// face with unit normal `n` at the circle's point `at` ([`wall`]).
fn over<T: Decide>(circle: &geom::Circle<T>, n: Vec3<T>, at: Point3<T>, band: Band) -> bool {
    let axis = circle.axis_unit().get();
    let radial = (at - circle_centre(circle)).normalize();
    let arm = crate::curvature_arm::circle_curvature_arm(circle);
    let tilt = axis.dot(n).abs() - radial.dot(n).abs();
    matches!(
        decide("curve_face_wall_kind", Margin::levered(tilt, arm), band),
        Ok(Sign::Positive)
    )
}

/// **The side of a curve `bound`'s wall against the face with normal `n`
/// a span leaves its end `from` to** ([`wall`]): [`departure`] against
/// the wall. `Above` is the wall's positive side.
///
/// **The premise, enforced**: the side is the one the span leaves the
/// vertex to, read up to its first meeting with the wall past the
/// vertex, not with the bound. A wall can meet the face again away from
/// the bound (a ruling's plane holds the cylinder's axis and meets it
/// again at the opposite ruling; a torus parallel's plane meets the torus
/// again at the parallel across its crest), and a span reaching that far
/// would read the side past the second meeting. [`departure`] reads the
/// span's crossings with the wall itself, so its stretch ends at the
/// first. A crossing joined to the vertex by a run decided on the wall is
/// the vertex's (the end rule), and the stretch starts past the run.
///
/// # Errors
///
/// [`DepartureRefusal::Unread`] where `bound` has no wall; otherwise
/// [`departure`]'s.
pub fn departure_from_curve<T: crate::ScalarLanes>(
    span: &crate::curve_pair::Span<'_, T>,
    from: crate::curve_pair::SpanEnd,
    bound: &geom::Curve3<T>,
    n: Vec3<T>,
    band: Band,
) -> Result<Leaves, DepartureRefusal> {
    let (t0, t1) = span.params();
    let at = span.carrier().eval(match from {
        crate::curve_pair::SpanEnd::Start => t0,
        crate::curve_pair::SpanEnd::Stop => t1,
    });
    let surface = wall(bound, n, at, band).ok_or(DepartureRefusal::Unread)?;
    departure(span, from, &surface, band)
}

/// **Whether every point of `carrier` over `run` is decided on the curve
/// `other`** (a line or a circle):
/// the end rule's run for two curves (`curve_pair::meet`).
///
/// A point's distance from a curve has no bounded second derivative at
/// the curve, so it is read as two distances that have one: from a plane
/// `P` holding `other` and the run, and, within `P`, from `other`'s
/// extrusion square to `P` (a plane through a line, the cylinder over a
/// circle, whose reach is its radius). A point within `ζ/√2` of each lies
/// within `ζ` of the curve, so each is certified ([`run_within`]) on the
/// band narrowed by `√2`. `P` is a circle's own plane; for a line, the
/// plane through it and a line run's direction, or a conic run's plane.
/// `false` on any other curve, and where the band cannot be narrowed.
pub fn run_on_curve<T: Decide>(
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    other: &geom::Curve3<T>,
    band: Band,
) -> bool {
    let root_half = core::f64::consts::FRAC_1_SQRT_2;
    let Ok(narrow) = Band::new(band.zero() * root_half, band.escalate() * root_half) else {
        return false;
    };
    let on_plane =
        |origin: Point3<T>, normal: Vec3<T>| run_on_plane((origin, normal), carrier, run, narrow);
    if let Some(circle) = other.as_circle() {
        let (centre, n) = (circle_centre(circle), circle.axis_unit().get());
        return on_plane(centre, n)
            && cylinder_over(circle, band).is_some_and(|wall| run_on(&wall, carrier, run, narrow));
    }
    let Some(line) = other.as_line() else {
        return false;
    };
    let d = line.dir.get();
    // `P`'s normal, square to the line: across the two lines, or a conic
    // run's own plane normal with its part along the line taken off.
    let n = match (carrier.as_line(), carrier.conic()) {
        (Some(own), _) => d.cross(own.dir.get()),
        (None, Some(conic)) => {
            let axis = conic.axis_unit().get();
            axis - d * axis.dot(d)
        }
        (None, None) => return false,
    };
    // A line run parallel to the line names no plane: not certified.
    if !matches!(
        decide("curve_face_end_run_plane", Margin::of(n.norm()), band),
        Ok(Sign::Positive)
    ) {
        return false;
    }
    let n = n.normalize();
    on_plane(line.origin, n) && on_plane(line.origin, d.cross(n).normalize())
}

/// **Whether every point of `carrier` over `run` is decided within the
/// band's zero of a surface**,
/// `dist` a point's signed distance from it with the unit normal at its
/// foot and `rho` its reach. The run is bisected. A piece reaches at most
/// `ℓ` metres along the curve from its middle `m`
/// ([`geom_core::bisect::reach`] at the carrier's greatest speed over the
/// run), and every point of it is on the surface where the greater end
/// of `|dist|`'s range over it ([`piece_range`], its second-order bound
/// taken where the piece is decided clear of the surface's medial axis,
/// `curve_face_end_run_off_axis`) decides zero (`curve_face_end_run`).
///
/// The speed is [`geom::carrier_speed::speed_between`]'s over the run. On
/// a rational spline that bound is certified at `Interval`; at `f64` it
/// is the same expression in round-to-nearest, not a bound at extreme
/// weights, and the run's certificate is as good as it.
///
/// A piece whose own middle is not decided on the surface
/// (`curve_face_end_run_at`) answers `false` at once: the run holds a
/// point the band does not read on. A piece neither bound certifies is
/// halved, and a run not certified within [`RUN_BUDGET`] pieces answers
/// `false`. So `true` is a certificate and `false` is not one: a run that
/// is on the surface throughout may still read `false`, where its
/// greatest distance stands near the band's zero ([`run_within_reading`]
/// tells the two apart). Its record is spliced where it certifies and
/// superseded where it does not, since no answer then rests on it: the
/// reader's next reading is its own.
pub fn run_within<T: Decide>(
    dist: impl Fn(Point3<T>) -> Option<(T, Vec3<T>)>,
    rho: MedialDistance<T>,
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    band: Band,
) -> bool {
    run_within_reading(dist, rho, carrier, run, band) == RunReading::On
}

/// **[`run_within`], three ways** ([`RunReading`]). The run's two ends
/// are read first, the end asked about before the root
/// ([`geom_core::k_stats::read_in_turn`], `curve_face_end_run_off`):
/// - an end decided off the surface makes the run [`RunReading::Off`],
///   whatever the other reads, and nothing the other read is recorded.
///   The order moves no answer, only the cost: either end off makes the
///   run off, and where neither is, both were read. The end is asked
///   first because it answers far oftener, and because over a box the
///   root is the dear one to read: its carrier's point, evaluated at the
///   root's enclosure, against the surface it was solved on. The ends are
///   the two parameters as they are held, never their least and greatest,
///   which over a box are neither end where one enclosure holds the
///   other;
/// - with both ends decided within the zero, the run is read three ways
///   on its pieces, as below: an uncertified run is
///   [`RunReading::Uncertified`], and the end rule refuses on it;
/// - with an end in the band's gap, the run is read on its pieces too,
///   and an uncertified run there reads as not joined
///   ([`RunReading::Off`]), its escalation left on the record, so a leaf
///   that read it does not certify: what such an end is owed is the open
///   half of the issue named at that arm, which this reading leaves open.
///
/// On the pieces:
/// - a run a piece's middle of which is decided off is [`RunReading::Off`];
/// - one a piece's middle of which reads in the band's gap is
///   [`RunReading::Uncertified`] with that reading's diagnosis, and one
///   with a point that has no distance is [`RunReading::Uncertified`]
///   with none;
/// - a run whose every middle read within the band's zero but whose
///   pieces the budget did not certify is [`RunReading::Uncertified`]
///   with none.
pub fn run_within_reading<T: Decide>(
    dist: impl Fn(Point3<T>) -> Option<(T, Vec3<T>)>,
    rho: MedialDistance<T>,
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    band: Band,
) -> RunReading {
    // The run's two ends, one question: is either decided off the surface.
    // An end in the band's gap decides nothing either way: the run is read
    // on its pieces, and an uncertified run there reads as not joined
    // (below). What an end in the gap is owed is the open half of
    // `work/splice/an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out.md`,
    // and this reading leaves it open.
    let ended = |ending| Err(Ended { ending, report: () });
    let off = k_stats::read_in_turn(END_RUN_OFF, [run.end, run.root], |t| {
        let read = dist(carrier.eval(t)).map(|(dist, _)| end_at(dist, band));
        Ok::<_, core::convert::Infallible>(match read {
            Some(RunReading::Off) => Ok(Sign::Positive),
            Some(RunReading::Uncertified(Some(diag))) => ended(AttemptEnd::Undecided(diag)),
            Some(RunReading::On | RunReading::Unread | RunReading::Uncertified(None)) | None => {
                ended(AttemptEnd::Unread)
            }
        })
    });
    let an_end_in_the_gap = match off {
        Ok(Ok(_)) => return RunReading::Off,
        // reader_door: an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out — an end in the gap leaves its escalation on the node, and the run is read on its pieces
        Ok(Err(unanswered)) => matches!(unanswered, Unanswered::Escalated { .. }),
        Err(never) => match never {},
    };
    let run = run.ascending();
    let speed = geom::carrier_speed::speed_between(carrier, run.0, run.1).1;
    let bend = geom::carrier_speed::curvature_hi_over(carrier, run);
    let piece = |(a, b): (T, T)| {
        let mid = geom::mid_param(a, b);
        let Some((dist, normal)) = dist(carrier.eval(mid)) else {
            return Step::Stop(RunReading::Uncertified(None));
        };
        match run_point(dist, band) {
            Ok(Sign::Zero) => {}
            Ok(Sign::Positive | Sign::Negative) => return Step::Stop(RunReading::Off),
            Err(diag) => return Step::Stop(RunReading::Uncertified(Some(diag))),
        }
        let ell = geom_core::bisect::reach(speed, (a, b));
        let bound = run_piece_bound(rho, bend, (dist, normal), carrier.deriv(mid), ell, band);
        if run_piece_within(bound, band) {
            Step::Settled
        } else {
            Step::Halve([(a, mid), (mid, b)])
        }
    };
    let walk = || match bisect_within([run], &mut Budget::new(RUN_BUDGET), piece) {
        Ok(None) => RunReading::On,
        Ok(Some(stop)) => stop,
        Err(_) => RunReading::Uncertified(None),
    };
    recorded_run(
        || match walk() {
            // An end in the gap: an uncertified run reads as not joined.
            RunReading::Uncertified(_) if an_end_in_the_gap => RunReading::Off,
            other => other,
        },
        |reading| *reading == RunReading::On,
    )
}

/// A run's bisection, `walk`, its decisions on the node and its escalations
/// with them only where what it read rests on them (`rests`).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a run's bisection within the band: spliced where its reading rests on its escalations, superseded where another reading answers instead"
)]
fn recorded_run<R>(walk: impl FnOnce() -> R, rests: impl FnOnce(&R) -> bool) -> R {
    let (read, record) = k_stats::detached(walk);
    if rests(&read) {
        k_stats::splice(record);
    } else {
        k_stats::splice_superseded(record);
    }
    read
}

/// The upper end of a piece's [`piece_range`], with [`piece_curl`] asked
/// whether the piece is clear of the medial axis: `at` its middle's distance
/// and normal, `velocity` the carrier's there, `ell` its half length.
fn run_piece_bound<T: Decide>(
    rho: MedialDistance<T>,
    bend: T,
    (dist, normal): (T, Vec3<T>),
    velocity: Vec3<T>,
    ell: T,
    band: Band,
) -> T {
    let curl = piece_curl(rho, bend, dist, ell, |axis_gap| {
        matches!(
            decide("curve_face_end_run_off_axis", Margin::of(axis_gap), band),
            Ok(Sign::Positive)
        )
    });
    piece_range(dist, slope_along(normal, velocity), ell, curl).1
}

/// Whether a piece whose distance from the surface is at most `bound` is
/// within the band's zero throughout.
fn run_piece_within<T: Decide>(bound: T, band: Band) -> bool {
    matches!(
        decide("curve_face_end_run", Margin::of(bound), band),
        Ok(Sign::Zero)
    )
}

/// A point of a run's distance from the surface, decided.
fn run_point<T: Decide>(dist: T, band: Band) -> Result<Sign, geom_core::Indeterminate> {
    decide("curve_face_end_run_at", Margin::of(dist), band)
}

/// **Whether a span stays on a surface between two of its points**
/// ([`between`]).
#[derive(Clone, Copy, Debug)]
pub enum Between {
    /// Every point of the run is decided within the band's zero of the
    /// surface.
    Stays,
    /// A point of the run is decided off the surface.
    Leaves,
    /// Neither: a point of the run read in the band's gap (with its
    /// diagnosis) and none found off, or the run not read out within
    /// [`RUN_BUDGET`] pieces, or a surface with no distance here (a
    /// spindle's sheet, a spline).
    Undecided(Option<geom_core::Indeterminate>),
}

/// **[`Between`] for the run of `carrier` between two parameters.** The run
/// is halved until each piece is one of:
///
/// - within the band's zero throughout, by the upper end of its
///   [`piece_range`];
/// - within the band's escalation throughout, by the same bound, with its
///   middle in the gap: no point of it is decided off, and one is not
///   decided on;
/// - one whose middle is decided off, which ends the walk.
///
/// So `Stays` is a certificate, and `Leaves` rests on a point read, never
/// on what a probe steps over. An end rule's reading ([`run_reading`]) is
/// not this one: it stops at the first middle in the gap and reads a run
/// with such an end as not joined, neither of which says the span left.
///
/// The walk's decisions stand on the node; its escalations do so only where
/// the answer is `Undecided`. A piece whose bound did not decide is halved,
/// and a definite answer rests on the halves.
pub(super) fn between<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: (T, T),
    band: Band,
) -> Between {
    let run = super::ascending(run);
    let Some(rho) = reach(surface).or_else(|| cone_reach(surface, carrier, run, band)) else {
        return Between::Undecided(None);
    };
    let speed = geom::carrier_speed::speed_between(carrier, run.0, run.1).1;
    let bend = geom::carrier_speed::curvature_hi_over(carrier, run);
    // `bound` scaled so the band's escalation stands at its zero: a scaled
    // bound within the zero is one within the escalation.
    let to_zero = band.zero_width().at::<T>() / band.escalate_width().at::<T>();
    let walk = || {
        let mut in_gap = None;
        let piece = |(a, b): (T, T)| {
            let mid = geom::mid_param(a, b);
            let Some(at) = height(surface, carrier.eval(mid)) else {
                return Step::Stop(Between::Undecided(None));
            };
            let gap = match run_point(at.0, band) {
                Ok(Sign::Positive | Sign::Negative) => return Step::Stop(Between::Leaves),
                Err(diag) => Some(diag),
                Ok(Sign::Zero) => None,
            };
            let ell = geom_core::bisect::reach(speed, (a, b));
            let bound = run_piece_bound(rho, bend, at, carrier.deriv(mid), ell, band);
            match gap {
                None if run_piece_within(bound, band) => Step::Settled,
                Some(diag) if run_piece_within(bound * to_zero, band) => {
                    in_gap.get_or_insert(diag);
                    Step::Settled
                }
                _ => Step::Halve([(a, mid), (mid, b)]),
            }
        };
        match bisect_within([run], &mut Budget::new(RUN_BUDGET), piece) {
            Ok(Some(stop)) => stop,
            Ok(None) if in_gap.is_none() => Between::Stays,
            Ok(None) | Err(_) => Between::Undecided(in_gap),
        }
    };
    recorded_run(walk, |read| matches!(read, Between::Undecided(_)))
}

/// **A point's signed distance from the surface and the unit normal
/// there**: [`distance`]'s, and a cone's, whose implicit residual is its
/// elevation, the distance itself ([`crate::cone_elevation`]). `None` on a
/// spindle's sheet and a spline.
pub fn height<T: Real>(surface: &geom::Surface<T>, q: Point3<T>) -> Option<(T, Vec3<T>)> {
    match distance(surface, q) {
        Some((dist, _, normal)) => Some((dist, normal)),
        None => (surface.kind() == geom::SurfaceKind::Cone).then(|| {
            (
                crate::implicit_residual(surface, q),
                crate::implicit_gradient(surface, q),
            )
        }),
    }
}

/// **A length no greater than a cone's reach over a run of `carrier`**. At
/// slant `L` from the apex the medial axis stands `L·tan α` in along the
/// normal (the cone's axis) and `L·cot α` out (the plane through the apex
/// square to it), and `L·sin α·cos α` is no more than either: a point's
/// distance from the axis times its height over that plane, over its
/// distance from the apex. That is a length whose rate is at most one per
/// metre moved, so it is read at the run's middle, less the run's half
/// length, and less the band's escalation for a point's foot, which stands
/// no farther off where a piece is read. Where the run may reach the apex
/// this is no positive length, and no piece reads clear of the medial axis.
pub(super) fn cone_reach<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: (T, T),
    band: Band,
) -> Option<MedialDistance<T>> {
    let frame = surface
        .frame()
        .filter(|_| surface.kind() == geom::SurfaceKind::Cone)?;
    let speed = geom::carrier_speed::speed_between(carrier, run.0, run.1).1;
    let from_apex = carrier.eval(geom::mid_param(run.0, run.1)) - frame.origin();
    let (off_axis, up) = (
        from_apex.cross(frame.axis()).norm(),
        from_apex.dot(frame.axis()).abs(),
    );
    Some(MedialDistance::Bounded(
        off_axis * up / from_apex.norm()
            - geom_core::bisect::reach(speed, run)
            - band.escalate_width().at::<T>(),
    ))
}

/// Bounds on the carrier's speed over the piece `(a, b)`, the least no
/// less than zero: [`geom::carrier_speed::speed_between`]'s, which on a
/// spline are its whole span's, each held to its speed at the middle and
/// the most that changes over half the piece where that is closer.
pub(crate) fn speeds_over<T: Decide>(carrier: &geom::Curve3<T>, (a, b): (T, T)) -> (T, T) {
    let (floor, top) = geom::carrier_speed::speed_between(carrier, a, b);
    let (floor, top) = (floor.get().max(T::zero()), top.get());
    let here = carrier.deriv(geom::mid_param(a, b)).norm();
    let away = (b - a).abs() * T::from_f64(0.5);
    let change = geom::carrier_speed::accel_hi_over(carrier, (a, b)) * away;
    // A crease bounds no rate, and the span's own are left.
    if geom_core::is_finite_length(change) {
        (floor.max(here - change), top.min(here + change))
    } else {
        (floor, top)
    }
}

/// The most metres a point of the piece `(a, b)` lies from its middle:
/// from any place in the middle's enclosure, to any in the ends'.
pub(crate) fn half_length<T: Decide>(carrier: &geom::Curve3<T>, (a, b): (T, T)) -> T {
    let mid = geom::mid_param(a, b);
    speeds_over(carrier, (a, b)).1 * (mid - a).abs().max((b - mid).abs())
}

/// A bound on the carrier's curvature over the piece `(a, b)`: the lesser
/// of [`geom::carrier_speed::curvature_hi_over`], which divides by the
/// carrier's least speed anywhere, and the piece's own, by its own least
/// speed ([`speeds_over`]). A conic's curvature is the product of its
/// semi-axes over its speed cubed.
pub(crate) fn bend_over<T: Decide>(carrier: &geom::Curve3<T>, (a, b): (T, T)) -> T {
    let slowest = speeds_over(carrier, (a, b)).0;
    let own = match carrier.conic() {
        Some(conic) => {
            let (u, v) = conic.semi_axes();
            u * v / slowest.powi(3)
        }
        None => geom::carrier_speed::accel_hi_over(carrier, (a, b)) / slowest.powi(2),
    };
    let whole = geom::carrier_speed::curvature_hi_over(carrier, (a, b));
    // Either alone holds, and a carrier's least speed may prove neither.
    match (
        geom_core::is_finite_length(own),
        geom_core::is_finite_length(whole),
    ) {
        (true, true) => own.min(whole),
        (true, false) => own,
        _ => whole,
    }
}

/// How far a stand-off ranging over `(lo, hi)` stands off `side`'s other
/// way, negative there: zero where the range lies on `side`.
pub(crate) fn off_the_other_way<T: Real>(side: NonzeroSign, (lo, hi): (T, T)) -> T {
    match side {
        NonzeroSign::Positive => lo,
        NonzeroSign::Negative => -hi,
    }
    .min(T::zero())
}

/// **Whether every point of `carrier` over the parameters `run`, in
/// either order, is on `side` of `surface` or Zero**: none stands off it
/// the other way by more than the band's zero. The run is bisected, a
/// piece settling where it is proved to; what decides is one reading, of
/// the most the settled pieces reach the other way or of a point that
/// stands past the zero there (`curve_face_departure_one_sided`).
///
/// # Errors
///
/// [`DepartureRefusal::InBand`] where that reading is in the band.
/// [`DepartureRefusal::Unproved`] where a point stands clear the other
/// way, or the walk's budget proved nothing. [`DepartureRefusal::Unread`]
/// where a point has no distance.
pub(crate) fn one_sided_run<T: Decide<Value = T>>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: (T, T),
    side: NonzeroSign,
    band: Band,
) -> Result<(), DepartureRefusal> {
    one_sided(most_the_other_way(surface, carrier, run, side, band)?, band)
}

/// The decision [`one_sided_run`] makes of the `most` a run stands off the
/// other way.
fn one_sided<T: Decide>(most: T, band: Band) -> Result<(), DepartureRefusal> {
    let one_sided = decide("curve_face_departure_one_sided", Margin::of(-most), band)
        .map_err(DepartureRefusal::InBand)?;
    match one_sided {
        Sign::Zero => Ok(()),
        Sign::Positive | Sign::Negative => Err(DepartureRefusal::Unproved),
    }
}

/// The most the run stands off the other way of `side`, as
/// [`one_sided_run`] decides it: over every piece where the bisection
/// proves each within the band's zero, else at the first piece's middle
/// found past it. It decides nothing.
///
/// # Errors
///
/// [`DepartureRefusal`], as [`one_sided_run`]'s where nothing was read.
fn most_the_other_way<T: Decide<Value = T>>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: (T, T),
    side: NonzeroSign,
    band: Band,
) -> Result<T, DepartureRefusal> {
    most_over([surface], carrier, run, band, |[range]| {
        -off_the_other_way(side, range)
    })
}

/// The most the run stands off the curve two surfaces square to each other
/// meet in ([`walls`]), read as [`most_the_other_way`] reads: of the points
/// that stand off the first the other way of `side`, where one is given.
///
/// # Errors
///
/// [`most_the_other_way`]'s.
pub(crate) fn most_off_both<T: Decide<Value = T>>(
    walls: [&geom::Surface<T>; 2],
    carrier: &geom::Curve3<T>,
    run: (T, T),
    side: Option<NonzeroSign>,
    band: Band,
) -> Result<T, DepartureRefusal> {
    most_over(walls, carrier, run, band, |[own, across]| {
        let a = match side {
            Some(side) => -off_the_other_way(side, own),
            None => own.0.abs().max(own.1.abs()),
        };
        if side.is_some() && at_least(T::zero(), a) {
            return T::zero();
        }
        let b = across.0.abs().max(across.1.abs());
        (a.powi(2) + b.powi(2)).sqrt()
    })
}

/// The most `far` makes of the run's stand-offs from `surfaces`, handed
/// each one's range over a piece, or its one value at a piece's middle:
/// over every piece where the bisection proves each at most the band's
/// zero, else at the first middle found past it.
fn most_over<T: Decide<Value = T>, const N: usize>(
    surfaces: [&geom::Surface<T>; N],
    carrier: &geom::Curve3<T>,
    run: (T, T),
    band: Band,
    far: impl Fn([(T, T); N]) -> T,
) -> Result<T, DepartureRefusal> {
    let run = super::ascending(run);
    let zero = band.zero_width().at::<T>();
    let mut most = T::zero();
    let piece = |(a, b): (T, T)| {
        let mid = geom::mid_param(a, b);
        // A run's end may be known only to an enclosure, a window's is, and
        // a point read at a wide parameter is blurred: it is read at a
        // place in the middle, and `half_length` reaches the whole piece
        // from any place there.
        let Some((point, rate)) = mid
            .structure_bracket()
            .map(|within| carrier.ders1_at(geom_core::bracket_mid(within)))
        else {
            return Step::Stop(Err(DepartureRefusal::Unread));
        };
        let ell = half_length(carrier, (a, b));
        let bend = bend_over(carrier, (a, b));
        let reads = surfaces.map(|surface| {
            let rho = reach(surface).or_else(|| cone_reach(surface, carrier, (a, b), band))?;
            let (dist, normal) = height(surface, point)?;
            let curl = piece_curl(rho, bend, dist, ell, |axis_gap| {
                at_least(axis_gap, band.escalate_width().at::<T>())
            });
            let range = signed_range(dist, slope_along(normal, rate), ell, curl);
            Some((dist, range))
        });
        if reads.iter().any(Option::is_none) {
            return Step::Stop(Err(DepartureRefusal::Unread));
        }
        let none = (T::zero(), T::zero());
        let here = far(reads.map(|read| read.map_or(none, |(dist, _)| (dist, dist))));
        if !at_least(zero, here) {
            return Step::Stop(Ok(here));
        }
        let reaches = far(reads.map(|read| read.map_or(none, |(_, range)| range)));
        if at_least(zero, reaches) {
            most = most.max(reaches);
            Step::Settled
        } else {
            Step::Halve([(a, mid), (mid, b)])
        }
    };
    match bisect([run], piece) {
        Ok(None) => Ok(most),
        Ok(Some(stopped)) => stopped,
        Err(_) => Err(DepartureRefusal::Unproved),
    }
}

/// **Which side of a surface a span leaves one of its ends to**
/// ([`departure`]), by [`height`]: along its normal, or against it, or
/// on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaves {
    /// Along the normal at the foot: [`height`] positive.
    Above,
    /// Against it.
    Below,
    /// Within the band of the surface from the end to the next meeting.
    On,
}

/// Why [`departure`] read no side.
#[derive(Clone, Copy, Debug)]
pub enum DepartureRefusal {
    /// The surface has no [`height`] (a spindle torus, a spline).
    Unread,
    /// The crossing reading refused: its leading window's why
    /// ([`super::CrossRefusal::leading`]).
    Cross(super::CrossWhy),
    /// A number the side rests on lies in the band: the stretch's middle,
    /// or the most the span stands off the other way before it.
    InBand(geom_core::Indeterminate),
    /// No number lies in the band and no side is proved: the stretch's
    /// middle is within the zero and the stretch is not certified on the
    /// surface, or the span is not shown to keep to one side before it.
    Unproved,
}

/// **The side of `surface` a span leaves its end `from` to, past that
/// end's meeting**: the one reading of where an edge goes past a vertex
/// it shares with a face.
///
/// The span is read against the surface by the crossing reading
/// ([`super::cross()`]), end rule included. The end's meeting is its
/// chord's or its run's ([`super::OnSpan::Joined`], or the run a ring
/// composite's end stands for); the stretch read is
/// the span's from the far end of that run (or the end itself) to the
/// next meeting along the span (or the other end), or to the first window
/// the crossing reading placed nothing in. No meeting lies inside
/// it, so the side is that of any point of it decided off the surface
/// by its [`height`] (`curve_face_departure`): its far end where that
/// is the span's end and no meeting, else its middle. A span the pose
/// reads lying on the surface leaves [`Leaves::On`], and so does a
/// stretch read within the band's zero where the run reading certifies
/// the whole of it on the surface.
///
/// Where such a window holds the end itself, or the span's pose was not
/// read, no stretch is known to hold no meeting. The side is then that of a
/// point off the surface that the whole span up to it is shown to be on or
/// Zero, and the departure refuses where no such point is found.
///
/// **What stands between the end and the stretch is on the side answered
/// or Zero.** A joined run is decided on the surface throughout; a touch
/// or tangency window at the end, which the stretch starts past, is read
/// to stand off the other way by no more than the band's zero
/// (`curve_face_departure_one_sided`), and the departure refuses where it
/// is not.
///
/// # Errors
///
/// [`DepartureRefusal`].
pub fn departure<T: crate::ScalarLanes>(
    span: &crate::curve_pair::Span<'_, T>,
    from: crate::curve_pair::SpanEnd,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Leaves, DepartureRefusal> {
    departed(span, from, surface, band).map(|departed| match departed {
        Departed::Off { side, .. } => match side {
            NonzeroSign::Positive => Leaves::Above,
            NonzeroSign::Negative => Leaves::Below,
        },
        Departed::On => Leaves::On,
    })
}

/// Whether every point of the run is decided on the surface: [`run_on`],
/// and on a cone, which that reads none on, by the most [`most_over`] finds.
fn keeps_to<T: Decide<Value = T>>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: Run<T>,
    band: Band,
) -> bool {
    if reach(surface).is_some() {
        return run_on(surface, carrier, run, band);
    }
    let far = |[(lo, hi)]: [(T, T); 1]| lo.abs().max(hi.abs());
    let most = most_over([surface], carrier, (run.root, run.end), band, far);
    most.is_ok_and(|most| {
        let on = decide("curve_face_departure_on", Margin::of(most), band);
        matches!(on, Ok(Sign::Zero))
    })
}

/// The departure of a span whose crossings were not read past its end
/// (`why`): the farthest point of it, halving in from `other`, that stands
/// clear with the span up to it on that side or Zero. That proves the side
/// whatever lies past the point. What steers the search decides nothing.
///
/// The span up to it is read off the surface piece by piece, or, where
/// that does not prove it, by how it rises from the end ([`dips`]): an end
/// enclosed no closer than the band's zero shows nothing by its own height,
/// and it is on the surface by the caller's decision of the vertex.
///
/// # Errors
///
/// [`DepartureRefusal::Cross`] where no point tried is one.
fn walked_off<T: Decide<Value = T>>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    (end, other): (T, T),
    why: super::CrossWhy,
    band: Band,
) -> Result<Departed<T>, DepartureRefusal> {
    let (zero, clear) = (band.zero_width().at::<T>(), band.escalate_width().at::<T>());
    let mut at = other;
    let mut found = None;
    for _ in 0..WALKED_POINTS {
        let Some((dist, _)) = height(surface, carrier.eval(at)) else {
            return Err(DepartureRefusal::Unread);
        };
        if at_least(dist.abs(), clear) {
            let side = if at_least(dist, T::zero()) {
                NonzeroSign::Positive
            } else {
                NonzeroSign::Negative
            };
            let most = most_the_other_way(surface, carrier, (end, at), side, band)
                .ok()
                .filter(|&most| at_least(zero, most))
                .or_else(|| dips(surface, carrier, end, side, zero));
            if let Some(most) = most {
                found = Some((dist, side, most));
                break;
            }
        }
        at = geom::mid_param(end, at);
    }
    let (dist, side, most) = found.ok_or(DepartureRefusal::Cross(why))?;
    let stands =
        decide("curve_face_departure", Margin::of(dist), band).map_err(DepartureRefusal::InBand)?;
    if stands == Sign::Zero {
        return Err(DepartureRefusal::Unproved);
    }
    one_sided(most, band)?;
    Ok(Departed::Off {
        side,
        at,
        start: end,
    })
}

/// **The most a conic that ends on a plane, or a circle that ends on a
/// sphere, stands off it the other way of `side`**, anywhere on it: its
/// end's own height that way, and how far it dips past that. `None` where
/// that is not shown to be within `zero`.
///
/// `s` radians on, either is `P₀ + sin s·P₀′ + (1 − cos s)·P₀″`. So is its
/// height over a plane, and on a circle about `C` so is the square of its
/// distance from a sphere's centre `c`, whose rate and bend are twice
/// `(C − c)·P₀′` and `(C − c)·P₀″`: a harmonic `a·sin s + b·(1 − cos s)`,
/// which with `b` on `side` goes the other way by at most
/// `√(a² + b²) − b ≤ a²/2b`. The sphere's is over the sum of two distances
/// from `c`, one of them the end's.
pub(super) fn dips<T: Decide<Value = T>>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    end: T,
    side: NonzeroSign,
    zero: T,
) -> Option<T> {
    carrier.conic()?;
    let (point, rate, bend) = (carrier.eval(end), carrier.deriv(end), carrier.deriv2(end));
    let (along, over) = match surface {
        geom::Surface::Plane { frame } => (frame.axis_unit().get(), T::one()),
        geom::Surface::Sphere { frame, .. } => {
            carrier.as_circle()?;
            let out = point - frame.origin();
            ((out + bend) * T::integer(2), out.norm())
        }
        _ => return None,
    };
    let unit = side.unit::<T>();
    let bend = bend.dot(along) * unit;
    let (own, _) = height(surface, point)?;
    if !at_least(bend, T::zero()) {
        return None;
    }
    // An enclosure from off the surface on `side` to past the zero shows
    // nothing of the end but that it was decided on the surface.
    let down = -own * unit;
    let down = if at_least(zero, down) || at_least(down, T::zero()) {
        down.max(T::zero())
    } else {
        T::zero()
    };
    let dip = rate.dot(along).powi(2) / (T::integer(2) * bend * over);
    let most = down + dip;
    at_least(zero, most).then_some(most)
}

/// The points [`walked_off`] tries: the last is a millionth of the span
/// from its end.
const WALKED_POINTS: usize = 21;

/// What a departure rests on ([`departed`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Departed<V> {
    /// The span stands off the surface on `side` at the parameter `at`, it
    /// is on `side` all the way there from `start`, and before that no
    /// point stands off the other way past the band's zero.
    Off {
        /// The side, positive along the surface's normal.
        side: NonzeroSign,
        /// The parameter of the point decided off it.
        at: V,
        /// Where the stretch past the end's own meeting starts.
        start: V,
    },
    /// Within the band's zero of the surface from the end to the next
    /// meeting.
    On,
}

/// [`departure`], with what it rests on.
///
/// # Errors
///
/// [`DepartureRefusal`].
pub(crate) fn departed<T: crate::ScalarLanes>(
    span: &crate::curve_pair::Span<'_, T>,
    from: crate::curve_pair::SpanEnd,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Departed<T::Value>, DepartureRefusal> {
    use super::OnSpan;
    use crate::curve_pair::SpanEnd;
    if matches!(
        surface,
        geom::Surface::Spindle { .. } | geom::Surface::Nurbs(_) | geom::Surface::Approx(_)
    ) {
        return Err(DepartureRefusal::Unread);
    }
    // A refusal's meetings are exact outside its windows: the stretch is
    // read up to the nearest window, and refused only where the end's own
    // meeting is not among them.
    let (meetings, windows, refused) = match super::cross(span, surface, band) {
        Ok(crossings) if matches!(crossings.pose, super::Pose::Lies(_)) => {
            return Ok(Departed::On);
        }
        Ok(crossings) => (crossings.meetings, Vec::new(), None),
        Err(refused) => {
            let why = refused.leading().why;
            (refused.found, refused.windows, Some(why))
        }
    };
    let (t0, t1) = span.params();
    let (t0, t1) = (t0.without_tangent(), t1.without_tangent());
    let forward = from == SpanEnd::Start;
    let (end, other) = if forward { (t0, t1) } else { (t1, t0) };
    let (carrier, on) = (span.carrier().value_view(), surface.value_view());
    let end_point = carrier.eval(end);
    // A point against the end's, decided.
    let at_the_end = |point: Point3<T::Value>| {
        decide(
            "curve_face_departure",
            Margin::of((point - end_point).norm()),
            band,
        )
        .map(|sign| sign == Sign::Zero)
    };
    let nearer = |a: T::Value, b: T::Value| if forward { a.min(b) } else { a.max(b) };
    // The far parameter of the end's own meeting, and the runs of the others,
    // as the span is walked from the end.
    let (mut own, mut others, mut other_met) = (None, Vec::new(), false);
    for m in &meetings {
        let (lo, hi) = match m.on_span {
            OnSpan::Joined { run, .. } => run,
            OnSpan::End(at) => m.place.end_run().unwrap_or(match at {
                SpanEnd::Start => (t0, t0),
                SpanEnd::Stop => (t1, t1),
            }),
            OnSpan::Inside => (m.place.value(), m.place.value()),
        };
        let (near, far) = if forward { (lo, hi) } else { (hi, lo) };
        if m.on_span.end() == Some(from) {
            own = Some(far);
        } else {
            others.push((near, far));
            other_met |= m.on_span.end().is_some();
        }
    }
    // The stretch: past the end's own meeting, to the next one.
    let start = own.unwrap_or(end);
    // A touch or tangency window whose near end is within the band of the
    // end's point holds the end's meetings, and the stretch starts past
    // it: a touch or a pair of roots the method could not tell apart
    // there, or the ring composite's run from an end it could not place.
    // The side past them is the same whichever the window holds.
    let mut windows = windows;
    let mut start = start;
    let mut unread = None;
    // **The two ends of a closed span are one point**, and a meeting there
    // is named at one of them: it is the end's as well. It moves no
    // stretch, so it is asked only where the end has to have its meeting.
    let joint = |at: Point3<T::Value>| other_met && matches!(at_the_end(at), Ok(true));
    if let Some(why) = refused
        && own.is_none()
        && !joint(carrier.eval(other))
    {
        let touch = matches!(
            why,
            super::CrossWhy::Method {
                fault: MeetFault::Touch(_)
                    | MeetFault::Unsettled(crate::roots::Unsettled::Tangency),
                ..
            }
        );
        let at_end = windows.iter().position(|w| {
            let near = if forward { w.window.0 } else { w.window.1 }.without_tangent();
            matches!(at_the_end(carrier.eval(near)), Ok(true))
        });
        match at_end {
            Some(k) if touch => {
                let w = windows.remove(k).window;
                start = if forward { w.1 } else { w.0 }.without_tangent();
                unread = Some((end, start));
            }
            _ => return walked_off(&on, &carrier, (end, other), why, band),
        }
    }
    // Whether a meeting, or a window past it, holds the stretch's start.
    let mut met = own.is_some() || refused.is_some();
    let window = windows
        .iter()
        .map(|w| {
            let (lo, hi) = (w.window.0.without_tangent(), w.window.1.without_tangent());
            if forward { lo } else { hi }
        })
        .reduce(nearer);
    loop {
        let next = others
            .iter()
            .enumerate()
            .reduce(|a, b| {
                if (b.1.0).same_value(nearer(a.1.0, b.1.0)) {
                    b
                } else {
                    a
                }
            })
            .map(|(k, &(near, _))| (k, near));
        let stop = [next.map(|(_, near)| near), window]
            .into_iter()
            .flatten()
            .fold(other, nearer);
        // A window over the start leaves no stretch, and nothing read past
        // it.
        if let Some(why) = refused
            && (if forward {
                at_least(start, stop)
            } else {
                at_least(stop, start)
            })
        {
            return walked_off(&on, &carrier, (end, other), why, band);
        }
        // No meeting lies inside the stretch, so a point of it decided off
        // the surface gives its side: its far end where that is the span's
        // other end and no meeting, the farthest from the surface it reaches
        // there, then its middle.
        let mid = geom::mid_param(start, stop);
        let mut samples = Vec::with_capacity(2);
        if next.is_none() && window.is_none() {
            samples.push(stop);
        }
        samples.push(mid);
        let mut in_band = None;
        for t in samples {
            let Some((dist, _)) = height(&on, carrier.eval(t)) else {
                return Err(DepartureRefusal::Unread);
            };
            match decide("curve_face_departure", Margin::of(dist), band) {
                Ok(sign @ (Sign::Positive | Sign::Negative)) => {
                    let side = if sign == Sign::Positive {
                        NonzeroSign::Positive
                    } else {
                        NonzeroSign::Negative
                    };
                    if let Some(run) = unread {
                        // question-mark: not-a-search — the side is answered
                        // here or refused; no later sample is read after it.
                        one_sided_run(&on, &carrier, run, side, band)?;
                    }
                    return Ok(Departed::Off { side, at: t, start });
                }
                Ok(Sign::Zero) => {}
                Err(diag) => in_band = in_band.or(Some(diag)),
            }
        }
        // The stretch's end a meeting holds is the root; the other is the
        // end asked about.
        let run = if met || next.is_none() {
            Run {
                root: start,
                end: stop,
            }
        } else {
            Run {
                root: stop,
                end: start,
            }
        };
        if in_band.is_some() || !keeps_to(&on, &carrier, run, band) {
            return Err(in_band.map_or(DepartureRefusal::Unproved, DepartureRefusal::InBand));
        }
        // On the surface as far as a meeting, and the span goes on: the end
        // rule joins the two on the carriers it reads a run on, and on a
        // cone it reads none. What stands before the next stretch is Zero.
        match next {
            Some((k, near)) if near.same_value(stop) => {
                start = others.swap_remove(k).1;
                met = true;
            }
            _ => return Ok(Departed::On),
        }
    }
}
