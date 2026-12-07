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
//! [`run_on`] ([`run_within`]) is the curve × face lane's reading of "a run everywhere
//! decided on the other object", the premise of the end rule
//! ([`crate::curve_pair::Span::place_root`]).

use geom_core::bisect::{Budget, Step, bisect_within};
use geom_core::k_stats::{self, decide};
use geom_core::{Band, Decide, Margin, Point3, Real, Sign, Vec3};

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
    let at = dist.abs();
    let (lo, hi) = (at - ell, at + ell);
    match curl {
        Some(curl) => {
            let swing = ell * slope + ell.powi(2) * curl * T::from_f64(0.5);
            (lo.max(at - swing), hi.min(at + swing))
        }
        None => (lo, hi),
    }
}

/// The most pieces [`run_on`] reads before it certifies nothing.
const RUN_BUDGET: usize = 64;

/// **Whether every point of `carrier` over the parameters `run`, in
/// either order, is decided on `surface`**: within the band's zero of it
/// ([`run_within`], by the surface's [`distance`] and [`reach`]). `false`
/// on a surface with no distance here (a cone, a spline).
pub fn run_on<T: Decide>(
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    run: (T, T),
    band: Band,
) -> bool {
    reach(surface).is_some_and(|rho| {
        let dist = |q| distance(surface, q).map(|(dist, _, normal)| (dist, normal));
        run_within(dist, rho, carrier, run, band)
    })
}

/// [`run_on`] the plane through `origin` with unit normal `normal`.
pub fn run_on_plane<T: Decide>(
    (origin, normal): (Point3<T>, Vec3<T>),
    carrier: &geom::Curve3<T>,
    run: (T, T),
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

/// A wall's signed distance from a point, with the unit normal at its
/// foot, and its reach.
type Wall<'a, T> = (
    Box<dyn Fn(Point3<T>) -> Option<(T, Vec3<T>)> + 'a>,
    MedialDistance<T>,
);

/// The cylinder over a circle: a point's distance outward from its axis,
/// less its radius. Its reach is the radius.
fn cylinder_over<T: Real>(circle: &geom::Circle<T>) -> Wall<'static, T> {
    let (centre, axis, radius) = (
        circle_centre(circle),
        circle.axis_unit().get(),
        circle.radius(),
    );
    (
        Box::new(move |q: Point3<T>| {
            let across = (q - centre).cross(axis);
            Some((across.norm() - radius, axis.cross(across).normalize()))
        }),
        MedialDistance::Bounded(radius),
    )
}

/// A circle's own plane: a point's distance along its axis.
fn own_plane<T: Real>(circle: &geom::Circle<T>) -> Wall<'static, T> {
    let (centre, axis) = (circle_centre(circle), circle.axis_unit().get());
    (
        Box::new(move |q: Point3<T>| Some(((q - centre).dot(axis), axis))),
        MedialDistance::Unbounded,
    )
}

/// **A curve's wall against a face whose unit normal at the vertex is
/// `n`**: the surface through the curve that a curve leaving the vertex
/// in the face crosses where it crosses the curve, as a point's signed
/// distance from it with the unit normal at its foot, and its reach.
///
/// - A line's is the plane through it holding `n`, its distance along
///   `n × t` (`t` the line's direction).
/// - A circle lying in the face's tangent plane (its axis along `n`, its
///   plane's tilt off the tangent plane decided zero at its radius,
///   `curve_face_wall_kind`) has the cylinder over it, its distance
///   outward from its axis: a circle in a plane face.
/// - Any other circle (a rim on a cylinder or cone, a circle on a
///   sphere) has its own plane, its distance along its axis: a curve in
///   the face crosses the circle where it crosses that plane.
///
/// `Ok(None)` for any other curve.
///
/// # Errors
///
/// The tilt's decision in band.
pub fn wall<T: Decide>(
    curve: &geom::Curve3<T>,
    n: Vec3<T>,
    band: Band,
) -> Result<Option<Wall<'static, T>>, geom_core::Indeterminate> {
    if let Some(line) = curve.as_line() {
        let (origin, across) = (line.origin, n.cross(line.dir.get()).normalize());
        return Ok(Some((
            Box::new(move |q: Point3<T>| Some(((q - origin).dot(across), across))),
            MedialDistance::Unbounded,
        )));
    }
    let Some(circle) = curve.as_circle() else {
        return Ok(None);
    };
    // The sine of the circle's plane's tilt off the tangent plane, levered
    // at its radius: how far its points stand off the tangent plane.
    let tilt = circle.axis_unit().get().cross(n.normalize()).norm();
    let arm = crate::curvature_arm::circle_curvature_arm(circle);
    Ok(Some(
        match decide("curve_face_wall_kind", Margin::levered(tilt, arm), band)? {
            Sign::Zero | Sign::Negative => cylinder_over(circle),
            Sign::Positive => own_plane(circle),
        },
    ))
}

/// **The side of a curve `bound`'s wall against the face with normal `n`
/// a span leaves its end `from` to** ([`wall`]): [`departure`]'s reading,
/// the span's meetings with the bound read by
/// [`crate::curve_pair::meet`] (end rule included) against `bound` over
/// `window`, a stretch of it past every point the span reaches. `Above`
/// is the wall's positive side: a line's left about `n`, a circle's
/// outside or, on its own plane, along its axis. The span leaves the
/// vertex in the face, and the bound runs through the vertex.
///
/// The stretch read is from the span's end `from` to its next meeting
/// with the bound, or its other end. A meeting the end rule joins to the
/// end leaves no root behind ([`crate::curve_pair::Meetings`] keeps
/// none), so where such a run reaches past the stretch's middle the
/// middle reads within the band and the stretch reads no side, where
/// [`departure`] would read past the run: the caller's reading then
/// stands in.
///
/// # Errors
///
/// [`DepartureRefusal::Unread`] where `bound` has no wall or `meet`
/// reads no answer; [`DepartureRefusal::InBand`] as [`departure`], and
/// where the wall's kind is not decided.
pub fn departure_from_curve<T: crate::ScalarLanes>(
    span: &crate::curve_pair::Span<'_, T>,
    from: crate::curve_pair::SpanEnd,
    bound: (&geom::Curve3<T>, (T, T)),
    n: Vec3<T>,
    band: Band,
) -> Result<Leaves, DepartureRefusal> {
    use crate::curve_pair::{Hit, Span, SpanEnd, meet};
    let Some((dist, rho)) =
        wall(bound.0, n, band).map_err(|diag| DepartureRefusal::InBand(Some(diag)))?
    else {
        return Err(DepartureRefusal::Unread);
    };
    let Ok(met) = meet(span, &Span::new(bound.0, bound.1), band) else {
        return Err(DepartureRefusal::Unread);
    };
    let forward = from == SpanEnd::Start;
    let (t0, t1) = span.params();
    let (end, other) = if forward { (t0, t1) } else { (t1, t0) };
    let next = met
        .points
        .iter()
        .filter_map(|m| match m.on_a {
            Hit::On { t, .. } => Some(t),
            Hit::End(_) => None,
        })
        .reduce(|x, y| if forward { x.min(y) } else { x.max(y) });
    let stop = next.unwrap_or(other);
    let carrier = span.carrier();
    let mut samples = Vec::with_capacity(2);
    if next.is_none() {
        samples.push(stop);
    }
    samples.push(geom::mid_param(end, stop));
    let mut in_band = None;
    for t in samples {
        let Some((d, _)) = dist(carrier.eval(t)) else {
            return Err(DepartureRefusal::Unread);
        };
        match decide("curve_face_departure", Margin::of(d), band) {
            Ok(Sign::Positive) => return Ok(Leaves::Above),
            Ok(Sign::Negative) => return Ok(Leaves::Below),
            Ok(Sign::Zero) => {}
            Err(diag) => in_band = in_band.or(Some(diag)),
        }
    }
    if in_band.is_none() && run_within(dist, rho, carrier, (end, stop), band) {
        return Ok(Leaves::On);
    }
    Err(DepartureRefusal::InBand(in_band))
}

/// **Whether every point of `carrier` over the parameters `run`, in
/// either order, is decided on the curve `other`** (a line or a circle):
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
    run: (T, T),
    other: &geom::Curve3<T>,
    band: Band,
) -> bool {
    let root_half = core::f64::consts::FRAC_1_SQRT_2;
    let Ok(narrow) = Band::new(band.zero() * root_half, band.escalate() * root_half) else {
        return false;
    };
    let plane = |origin: Point3<T>, normal: Vec3<T>| {
        move |q: Point3<T>| Some(((q - origin).dot(normal), normal))
    };
    let on_plane = |origin: Point3<T>, normal: Vec3<T>| {
        run_within(
            plane(origin, normal),
            MedialDistance::Unbounded,
            carrier,
            run,
            narrow,
        )
    };
    if let Some(circle) = other.as_circle() {
        let (centre, n) = (circle_centre(circle), circle.axis_unit().get());
        let (wall, rho) = cylinder_over(circle);
        return on_plane(centre, n) && run_within(wall, rho, carrier, run, narrow);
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

/// **Whether every point of `carrier` over the parameters `run`, in
/// either order, is decided within the band's zero of a surface**,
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
/// greatest distance stands near the band's zero. Its record is spliced
/// where it certifies and superseded where it does not, since no answer
/// then rests on it: the reader's next reading is its own.
pub fn run_within<T: Decide>(
    dist: impl Fn(Point3<T>) -> Option<(T, Vec3<T>)>,
    rho: MedialDistance<T>,
    carrier: &geom::Curve3<T>,
    run: (T, T),
    band: Band,
) -> bool {
    let run = super::ascending(run);
    let speed = geom::carrier_speed::speed_between(carrier, run.0, run.1).1;
    let bend = geom::carrier_speed::curvature_hi_over(carrier, run);
    let piece = |(a, b): (T, T)| {
        let mid = geom::mid_param(a, b);
        let Some((dist, normal)) = dist(carrier.eval(mid)) else {
            return Step::Stop(());
        };
        if !matches!(
            decide("curve_face_end_run_at", Margin::of(dist), band),
            Ok(Sign::Zero)
        ) {
            return Step::Stop(());
        }
        let ell = geom_core::bisect::reach(speed, (a, b));
        let curl = piece_curl(rho, bend, dist, ell, |axis_gap| {
            matches!(
                decide("curve_face_end_run_off_axis", Margin::of(axis_gap), band),
                Ok(Sign::Positive)
            )
        });
        let (_, bound) = piece_range(dist, slope_along(normal, carrier.deriv(mid)), ell, curl);
        match decide("curve_face_end_run", Margin::of(bound), band) {
            Ok(Sign::Zero) => Step::Settled,
            _ => Step::Halve([(a, mid), (mid, b)]),
        }
    };
    let (walk, record) =
        k_stats::detached(|| bisect_within([run], &mut Budget::new(RUN_BUDGET), piece));
    let on = matches!(walk, Ok(None));
    if on {
        k_stats::splice(record);
    } else {
        k_stats::splice_superseded(record);
    }
    on
}

/// **Which side of a surface a span leaves one of its ends to**
/// ([`departure`]), by the surface's [`distance`]: along its normal, or
/// against it, or on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaves {
    /// Along the normal at the foot: `distance` positive.
    Above,
    /// Against it.
    Below,
    /// Within the band of the surface from the end to the next meeting.
    On,
}

/// Why [`departure`] read no side.
#[derive(Clone, Copy, Debug)]
pub enum DepartureRefusal {
    /// The surface has no [`distance`] here (a cone, a spline).
    Unread,
    /// The crossing reading refused: its leading window's why
    /// ([`super::CrossRefusal::leading`]).
    Cross(super::CrossWhy),
    /// The stretch's middle reads in the band (with its diagnosis), or
    /// within its zero where the stretch is not certified on the surface
    /// (`None`).
    InBand(Option<geom_core::Indeterminate>),
}

/// **The side of `surface` a span leaves its end `from` to, past that
/// end's meeting**: the one reading of where an edge goes past a vertex
/// it shares with a face.
///
/// The span is read against the surface by the crossing reading
/// ([`super::cross()`]), end rule included. The end's meeting is its
/// chord's or its run's ([`super::OnSpan::Joined`]); the stretch read is
/// the span's from the far end of that run (or the end itself) to the
/// next meeting along the span (or the other end). No meeting lies inside
/// it, so the side is that of any point of it decided off the surface
/// by its [`distance`] (`curve_face_departure`): its far end where that
/// is the span's end and no meeting, else its middle. A span the pose
/// reads lying on the surface leaves [`Leaves::On`], and so does a
/// stretch read within the band's zero where the run reading certifies
/// the whole of it on the surface.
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
    use super::OnSpan;
    use crate::curve_pair::SpanEnd;
    if reach(surface).is_none() {
        return Err(DepartureRefusal::Unread);
    }
    // A refusal's meetings are exact outside its windows: the stretch is
    // read up to the nearest window, and refused only where the end's own
    // meeting is not among them.
    let (meetings, windows, refused) = match super::cross(span, surface, band) {
        Ok(crossings) if matches!(crossings.pose, super::Pose::Lies(_)) => return Ok(Leaves::On),
        Ok(crossings) => (crossings.meetings, Vec::new(), None),
        Err(refused) => {
            let why = refused.leading().why;
            (refused.found, refused.windows, Some(why))
        }
    };
    let (t0, t1) = span.params();
    let (t0, t1) = (t0.without_tangent(), t1.without_tangent());
    let forward = from == SpanEnd::Start;
    // Each meeting as the stretch of parameters it holds, ordered from
    // `from`: its near and far parameter as the span is walked from there.
    let mut held: Vec<(T::Value, T::Value, bool)> = meetings
        .iter()
        .map(|m| {
            let (lo, hi) = match m.on_span {
                OnSpan::Joined { run, .. } => run,
                OnSpan::End(SpanEnd::Start) => (t0, t0),
                OnSpan::End(SpanEnd::Stop) => (t1, t1),
                OnSpan::Inside => (m.place.value(), m.place.value()),
            };
            let own = m.on_span.end() == Some(from);
            if forward {
                (lo, hi, own)
            } else {
                (hi, lo, own)
            }
        })
        .collect();
    if !forward {
        held.reverse();
    }
    let (end, other) = if forward { (t0, t1) } else { (t1, t0) };
    // The stretch: past the end's own meeting, to the next one.
    let start = held
        .iter()
        .filter(|(_, _, own)| *own)
        .map(|&(_, far, _)| far)
        .last()
        .unwrap_or(end);
    // A tangency window at the end (the method could not tell a touch from
    // a pair of roots there) holds an even number of crossings, each within
    // the band of the end's point: it is the end's meeting, as a run within
    // the band from the end is, and the stretch starts past it.
    let mut windows = windows;
    let mut start = start;
    if let Some(why) = refused
        && !held.iter().any(|&(_, _, own)| own)
    {
        let touch = matches!(
            why,
            super::CrossWhy::Method {
                fault: MeetFault::Touch(_)
                    | MeetFault::Unsettled(crate::roots::Unsettled::Tangency),
                ..
            }
        );
        let (carrier, end_point) = (
            span.carrier().value_view(),
            span.carrier().value_view().eval(end),
        );
        let at_end = windows.iter().position(|w| {
            let near = if forward { w.window.0 } else { w.window.1 }.without_tangent();
            matches!(
                decide(
                    "curve_face_departure",
                    Margin::of((carrier.eval(near) - end_point).norm()),
                    band
                ),
                Ok(Sign::Zero)
            )
        });
        match at_end {
            Some(k) if touch => {
                let w = windows.remove(k).window;
                start = if forward { w.1 } else { w.0 }.without_tangent();
            }
            _ => return Err(DepartureRefusal::Cross(why)),
        }
    }
    let next = held
        .iter()
        .filter(|(_, _, own)| !*own)
        .map(|&(near, _, _)| near)
        .next();
    let ends_free = next.is_none() && windows.is_empty();
    let nearer = |a: T::Value, b: T::Value| if forward { a.min(b) } else { a.max(b) };
    let stop = windows
        .iter()
        .map(|w| {
            let (lo, hi) = (w.window.0.without_tangent(), w.window.1.without_tangent());
            if forward { lo } else { hi }
        })
        .fold(next.unwrap_or(other), nearer);
    let (carrier, on) = (span.carrier().value_view(), surface.value_view());
    // No meeting lies inside the stretch, so a point of it decided off the
    // surface gives its side: its far end where that is the span's other
    // end and no meeting, the farthest from the surface it reaches there,
    // then its middle.
    let mid = geom::mid_param(start, stop);
    let mut samples = Vec::with_capacity(2);
    if ends_free {
        samples.push(stop);
    }
    samples.push(mid);
    let mut in_band = None;
    for t in samples {
        let Some((dist, _, _)) = distance(&on, carrier.eval(t)) else {
            return Err(DepartureRefusal::Unread);
        };
        match decide("curve_face_departure", Margin::of(dist), band) {
            Ok(Sign::Positive) => return Ok(Leaves::Above),
            Ok(Sign::Negative) => return Ok(Leaves::Below),
            Ok(Sign::Zero) => {}
            Err(diag) => in_band = in_band.or(Some(diag)),
        }
    }
    if in_band.is_none() && run_on(&on, &carrier, (start, stop), band) {
        return Ok(Leaves::On);
    }
    Err(DepartureRefusal::InBand(in_band))
}
