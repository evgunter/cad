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
            Some(MedialDistance::Bounded(radius))
        }
        geom::Surface::Torus {
            major_radius,
            minor_radius,
            ..
        } => Some(MedialDistance::Bounded(
            minor_radius.min(major_radius - minor_radius),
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
            read(w, w.norm() - radius)
        }
        geom::Surface::Cylinder { frame, radius, .. } => {
            let (e, n) = (q - frame.origin(), frame.axis_unit().get());
            let across = e.cross(n);
            read(n.cross(across), across.norm() - radius)
        }
        geom::Surface::Torus {
            frame,
            major_radius,
            minor_radius,
            ..
        } => {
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

/// **Whether every point of `carrier` over the parameters `run`, in
/// either order, is decided within the band's zero of a surface**,
/// `dist` a point's signed distance from it with the unit normal at its
/// foot and `rho` its reach. The run is bisected. A piece reaches at most
/// `ℓ` metres along the curve from its middle `m`
/// ([`geom_core::bisect::reach`] at the carrier's greatest speed over the
/// run), and every point of it is on the surface where an upper bound on
/// `|dist|` over it decides zero (`curve_face_end_run`). Two bounds are
/// taken, the smaller deciding:
///
/// - `|dist(m)| + ℓ`, since the distance is 1-Lipschitz;
/// - where the piece keeps clear of the surface's medial axis
///   (`curve_face_end_run_off_axis`), the second-order
///   `|dist(m)| + ℓ·|g| + ℓ²·H/2`, `g` the distance's derivative along
///   the curve at `m` and `H` a bound on its second: `1/(ρ − |dist(m)| −
///   ℓ)` for the surface's level sets, plus the curve's own curvature
///   ([`geom::carrier_speed::curvature_hi_over`]). A curvature with no
///   finite bound leaves the first bound alone.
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
    let half = T::from_f64(0.5);
    let zero = |name: &'static str, bound: T| {
        matches!(decide(name, Margin::of(bound), band), Ok(Sign::Zero))
    };
    let piece = |(a, b): (T, T)| {
        let mid = geom::mid_param(a, b);
        let Some((dist, normal)) = dist(carrier.eval(mid)) else {
            return Step::Stop(());
        };
        if !zero("curve_face_end_run_at", dist) {
            return Step::Stop(());
        }
        let ell = geom_core::bisect::reach(speed, (a, b));
        let tangent = carrier.deriv(mid);
        let slope = (normal.dot(tangent) / tangent.norm()).abs();
        let curl = match rho {
            _ if !geom_core::is_finite_length(bend) => None,
            MedialDistance::Unbounded => Some(bend),
            MedialDistance::Bounded(rho) => {
                let axis_gap = rho - dist.abs() - ell;
                matches!(
                    decide("curve_face_end_run_off_axis", Margin::of(axis_gap), band),
                    Ok(Sign::Positive)
                )
                .then(|| T::one() / axis_gap + bend)
            }
        };
        let lipschitz = dist.abs() + ell;
        let bound = match curl {
            Some(curl) => lipschitz.min(dist.abs() + ell * slope + ell.powi(2) * curl * half),
            None => lipschitz,
        };
        if zero("curve_face_end_run", bound) {
            Step::Settled
        } else {
            Step::Halve([(a, mid), (mid, b)])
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
