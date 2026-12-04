//! Where the ring-composite arm's crossing parameter stands along the
//! edge: a crossing is a proposal, read ON the surface within the band's
//! zero, so another admissible candidate may lie bands along the edge
//! from it. The walk states how far ([`crate::curve_face::Along`]), and
//! the table's placement answers for every candidate within that reach,
//! or refuses (`geom-core` README, DL5.2).

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Bounds, Interval, Point3, Vec3};

use crate::curve_face::cross::{PlaceWhy, place};
use crate::curve_face::{Along, CrossWhy, OnSpan, cross};
use crate::curve_pair::{MeetFault, Span};
use crate::roots::Unsettled;

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

fn unit(v: Vec3<f64>) -> Vec3<f64> {
    v * (1.0 / v.norm())
}

/// A Bézier carrier of `degree` that is the straight segment from `a`
/// to `b`, its parameter `t ∈ [0, 1]` linear along it.
fn segment(degree: usize, a: Point3<f64>, b: Point3<f64>) -> NurbsCurve3<f64> {
    let mut k = vec![0.0; degree + 1];
    k.extend(vec![1.0; degree + 1]);
    let kv = KnotVector::clamped(k, degree).unwrap();
    #[allow(clippy::cast_precision_loss)]
    let control = (0..=degree)
        .map(|i| a + (b - a) * (i as f64 / degree as f64))
        .collect();
    NurbsCurve3::new(kv, control, vec![1.0; degree + 1]).unwrap()
}

/// The `f64` residual's own sign change on `[0, 1]`, bisected to
/// adjacent scalars.
fn residual_root(net: &NurbsCurve3<f64>, surface: &Surface<f64>) -> f64 {
    let r = |t: f64| crate::implicit_residual(surface, net.eval(t));
    let (mut lo, mut hi) = (0.0, 1.0);
    let left = r(lo) > 0.0;
    for _ in 0..80 {
        let c = 0.5 * (lo + hi);
        if !(lo < c && c < hi) {
            break;
        }
        if (r(c) > 0.0) == left {
            lo = c;
        } else {
            hi = c;
        }
    }
    0.5 * (lo + hi)
}

/// What the arm's walk proposed on `[0, stop]` of `net`, and where the
/// table puts it.
struct Read {
    /// The proposal, where the walk found one crossing.
    root: Option<f64>,
    /// Its reach, in metres along the carrier.
    reach: f64,
    /// Where the placement puts the proposal read for itself, as a closed
    /// form is: the reading before the reach was carried.
    alone: Option<&'static str>,
    /// Where it puts it for every candidate within the reach: `Err` the
    /// refusal's why.
    every: Result<&'static str, String>,
    /// The table's own answer ([`cross`]): the stored crossing, or that
    /// it refused over a window.
    stored: Option<f64>,
}

/// A scalar's reading of a parameter and of a reach in metres.
type At<T> = (fn(T) -> f64, fn(Along<T>) -> f64);

fn read<T: crate::ScalarLanes + crate::curve_face::StoresCrossing>(
    net: &NurbsCurve3<T>,
    surface: &Surface<T>,
    stop: f64,
    (lo, metres): At<T>,
) -> Read {
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    let span = Span::new(&carrier, (T::zero(), T::from_f64(stop)));
    let walked = super::method(&span, surface, band());
    let reaches = walked.reaches().to_vec();
    let on = |_| false;
    let alone = place(&span, &walked.roots, &[], &on, band());
    let every = place(&span, &walked.roots, &reaches, &on, band());
    let at = |placed: &crate::curve_face::cross::Placed<T>| {
        placed.meetings.first().map(|m| match m.1 {
            OnSpan::Inside => "inside",
            OnSpan::End(_) => "end",
            OnSpan::Joined { .. } => "joined",
        })
    };
    let every = match (at(&every), every.refused.first()) {
        (Some(at), None) => Ok(at),
        (None, Some((_, PlaceWhy::Reach))) => Err("reach".to_owned()),
        (None, Some((_, PlaceWhy::End(diag)))) => Err(format!("{:?}", diag.predicate)),
        (at, refused) => panic!("one root, placed or refused: {at:?} {refused:?}"),
    };
    let stored = match cross(&span, surface, band()) {
        Ok(found) => match found.meetings[..] {
            [m] if matches!(m.on_span, OnSpan::Inside) => Some(lo(m
                .place
                .stored(&span, surface, band())
                .unwrap()
                .into_parts()
                .0)),
            ref other => panic!("one crossing inside: {other:?}"),
        },
        Err(refused) => {
            assert!(
                refused.found.is_empty()
                    && refused.windows.iter().all(|w| matches!(
                        w.why,
                        CrossWhy::Method {
                            fault: MeetFault::Unsettled(Unsettled::Reach | Unsettled::Tangency)
                                | MeetFault::Escalated(_)
                                | MeetFault::Touch(_),
                            ..
                        }
                    )),
                "a refusal the reach makes: {refused:?}"
            );
            None
        }
    };
    Read {
        root: walked.roots.first().map(|&t| lo(t)),
        reach: reaches.first().map_or(0.0, |&r| metres(r)),
        alone: at(&alone),
        every,
        stored,
    }
}

/// **A leaf and its witness place a crossing alike, or refuse.** The cubic
/// unit segment crosses the plane at a sine of `10⁻³`, at `t = 0.3`. Its
/// witness (the `f64` net) halves to the crossing. The leaf is the same
/// net with every control height widened by `±0.4` of the zero band: its
/// form proves no sign within `0.4·zero / sin` of the crossing, and the
/// storing door admits that bracket's middle. The two stored values both
/// read ON and lie more than a hundred zero bands apart along the edge.
///
/// Each lies within the other's reach: the witness's is `zero / sin`, a
/// thousand zero bands, and the leaf's is that and its bracket's length.
/// So where the span ends thirty thousand zero bands past the crossing,
/// both are inside it; and where it ends 1,005 past, just off the plane
/// (so no run on the plane joins the crossing to it), where each read
/// for itself is inside (at two places, more than a hundred zero bands
/// apart), both refuse: the end is within the reach of each, or within
/// the band of it. An end five thousand zero bands on, which was refused
/// while the reach was decided `K` times further out than stated, is
/// clear of the witness's reach and reads inside.
#[test]
fn a_leaf_and_its_witness_place_a_crossing_alike_or_refuse() {
    let (sin, t_star, h) = (1e-3, 0.3, 0.4 * ZERO);
    let d = Vec3::new((1.0f64 - sin * sin).sqrt(), 0.0, sin);
    let net = segment(
        3,
        Point3::origin() - d * t_star,
        Point3::origin() + d * (1.0 - t_star),
    );
    let ground = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let point = |x: f64| Interval::from_bounds(x, x);
    let fat = net
        .map_scalar(point)
        .map_points(|q| Point3::new(q.x, q.y, q.z + Interval::from_bounds(-h, h)));
    let fat_ground = ground.map_scalar(geom_core::lift::Stated(&point));
    let both = |stop: f64| {
        (
            read(&net, &ground, stop, (|t| t, |r| r.metres(ZERO))),
            read(&fat, &fat_ground, stop, (Bounds::lo, |r| r.metres(ZERO))),
        )
    };

    let (witness, leaf) = both(1.0);
    let (Some(w), Some(l)) = (witness.stored, leaf.stored) else {
        panic!("both are stored on the whole span");
    };
    assert!(
        (w - t_star).abs() < 1e-12,
        "the witness halves to the crossing: {w}"
    );
    // The span is a unit long, so a parameter difference is metres along it.
    let along = (l - w).abs();
    assert!(
        along * sin + h <= ZERO,
        "the leaf's crossing reads ON at every member: {along} along"
    );
    assert!(
        along > 100.0 * ZERO,
        "the crossings lie {} zero bands apart along the edge",
        along / ZERO
    );
    assert!(
        along <= witness.reach && along <= leaf.reach,
        "each lies within the other's reach: {along} against {} and {}",
        witness.reach,
        leaf.reach
    );
    assert!(
        witness.reach >= ZERO / sin && witness.reach < 1.01 * ZERO / sin,
        "the witness reaches the band over the sine: {} zero bands",
        witness.reach / ZERO
    );
    assert!(
        leaf.reach > witness.reach + along,
        "the leaf reaches its bracket's length more: {} zero bands",
        leaf.reach / ZERO
    );

    let (witness, leaf) = both(t_star + 3e4 * ZERO);
    assert!(
        witness.every == Ok("inside") && leaf.every == Ok("inside"),
        "an end thirty thousand zero bands on: {:?} {:?}",
        witness.every,
        leaf.every
    );

    let (witness, _) = both(t_star + 5e3 * ZERO);
    assert!(
        witness.every == Ok("inside"),
        "an end five thousand zero bands on is four reaches clear: {:?}",
        witness.every
    );

    let (witness, leaf) = both(t_star + 1005.0 * ZERO);
    let (Some(w), Some(l)) = (witness.root, leaf.root) else {
        panic!("both walks propose the crossing");
    };
    assert!(
        witness.alone == Some("inside")
            && leaf.alone == Some("inside")
            && (l - w).abs() > 100.0 * ZERO,
        "read for themselves, both are inside at two places: {:?} at {w}, {:?} at {l}",
        witness.alone,
        leaf.alone
    );
    assert!(
        witness.every.is_err()
            && leaf.every.is_err()
            && witness.stored.is_none()
            && leaf.stored.is_none(),
        "an end 1,005 zero bands on refuses both: {:?} {:?}",
        witness.every,
        leaf.every
    );
}

/// **On a thin torus the residual's root lies within the crossing's
/// reach, and an end within it refuses.** The torus has a 100 m major
/// radius and a 0.1 m tube; a cubic segment leaves its outer equator at a
/// sine of `10⁻³`. The canonical quartic composed along the carrier
/// carries terms of the order of `R⁴`, so at `f64` its sign change stands
/// a dozen zero bands along the edge from the metred residual's own,
/// found here to adjacent scalars; the stored crossing reads ON.
///
/// The form meters the distance through a divisor that is `R / r` times
/// too large on this torus, so the walk's bound on where a point can read
/// ON is that much longer than the band over the sine: more than a
/// hundred thousand zero bands. The residual's root is within it. On the
/// whole span the crossing is inside, the ends being farther off than
/// that; with the span cut a hundred thousand zero bands past the
/// crossing, where the crossing read for itself is inside, it refuses.
#[test]
fn on_a_thin_torus_the_residuals_root_is_within_reach_and_a_near_end_refuses() {
    let (major, minor, sin) = (100.0, 0.1, 1e-3);
    let n = unit(Vec3::new(0.3, 0.5, 0.81));
    let e1 = unit(n.cross(Vec3::unit_z()));
    let e2 = n.cross(e1);
    let q = Point3::new(0.1, 0.2, 0.3);
    // `q` on the outer equator, the carrier along the equator's tangent
    // there, tilted outward.
    let ring = Surface::Torus {
        frame: geom::Frame::new(q - e1 * (major + minor), n, e1),
        ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
    };
    let d = unit(e2 * (1.0f64 - sin * sin).sqrt() + e1 * sin);
    let len = 0.5 * (major + minor) * sin;
    let net = segment(3, q - d * (0.37 * len), q + d * (0.63 * len));
    let root = residual_root(&net, &ring);
    let off = |t: f64| crate::implicit_residual(&ring, net.eval(t)).abs();
    assert!(
        off(root) < 1e-3 * ZERO,
        "the residual's root: {}",
        off(root)
    );
    let at_f64: At<f64> = (|t| t, |r| r.metres(ZERO));
    let whole = read(&net, &ring, 1.0, at_f64);
    let Some(found) = whole.stored else {
        panic!(
            "the crossing is stored on the whole span: {:?}",
            whole.every
        );
    };
    assert!(off(found) <= ZERO, "the crossing reads ON: {}", off(found));
    let along = (found - root).abs() * len;
    assert!(
        along > ZERO,
        "the crossing lies {} zero bands along the edge from the residual's root",
        along / ZERO
    );
    assert!(
        along <= whole.reach && whole.reach > 1e5 * ZERO,
        "the residual's root is within the reach: {} of {} zero bands",
        along / ZERO,
        whole.reach / ZERO
    );
    let near = read(&net, &ring, found + 1e5 * ZERO / len, at_f64);
    assert!(
        near.alone == Some("inside") && near.every.is_err() && near.stored.is_none(),
        "an end within the reach: alone {:?}, for every candidate {:?}",
        near.alone,
        near.every
    );
}

/// **At `Interval` the readers answer as at `f64`, or refuse**: the
/// fixtures of the `f64` rows beside this one, every datum a point.
///
/// - Two candidates five escalations apart on a unit-speed carrier, each
///   with the reach of a crossing at a sine of `10⁻³`: neither is found, a
///   window over both. At `0.3` and `0.7`: two meetings inside.
/// - A polyline that rises at 30° through the plane `1.1` escalations
///   from its crease, its reach a fifth of one: no meeting is found, and
///   a window refuses by the crease's reading or by the reach.
/// - A shallow line whose zero stands `10⁻¹³` inside the span's end: the
///   end's meeting or a window, never a crossing placed inside.
/// - The thin torus of
///   [`on_a_thin_torus_the_residuals_root_is_within_reach_and_a_near_end_refuses`],
///   its span cut a hundred thousand zero bands past the `f64` crossing:
///   no crossing is placed inside, and a window refuses.
#[test]
fn at_interval_the_readers_answer_as_at_f64_or_refuse() {
    let point = |x: f64| Interval::from_bounds(x, x);
    let lifted =
        |net: &NurbsCurve3<f64>| geom::Curve3::Nurbs(std::sync::Arc::new(net.map_scalar(point)));
    let ground = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
    .map_scalar(geom_core::lift::Stated(&point));
    let unit_span = (point(0.0), point(1.0));
    let on = |_: (Interval, Interval)| false;

    // Roots apart.
    let carrier = lifted(&segment(3, Point3::origin(), Point3::new(1.0, 0.0, 0.0)));
    let span = Span::new(&carrier, unit_span);
    let along = |t: f64| {
        Along::stated(
            point(0.0),
            Some(point(1e3)),
            (point(t - 1e-6), point(t + 1e-6)),
        )
    };
    let (a, b) = (0.4, 0.4 + 5.0 * 10.0 * ZERO);
    let near = place(
        &span,
        &[point(a), point(b)],
        &[along(a), along(b)],
        &on,
        band(),
    );
    assert!(
        near.meetings.is_empty() && matches!(near.refused[..], [(_, PlaceWhy::Reach)]),
        "two candidates within each other's reach are a window"
    );
    let far = place(
        &span,
        &[point(0.3), point(0.7)],
        &[along(0.3), along(0.7)],
        &on,
        band(),
    );
    assert!(
        matches!(far.meetings[..], [(_, OnSpan::Inside), (_, OnSpan::Inside)])
            && far.refused.is_empty(),
        "two crossings far past their reaches are two meetings"
    );

    // A crease the reach does not clear.
    let (dip, rise) = (
        -1.1 * 10.0 * ZERO * core::f64::consts::FRAC_PI_6.sin(),
        core::f64::consts::FRAC_PI_6.tan(),
    );
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
    let control = vec![
        Point3::new(0.0, 0.0, -1.0),
        Point3::new(0.5, 0.0, dip),
        Point3::new(1.0, 0.0, dip + 0.5 * rise),
    ];
    let carrier = lifted(&NurbsCurve3::new(kv, control, vec![1.0; 3]).unwrap());
    let span = Span::new(&carrier, unit_span);
    let creased = cross(&span, &ground, band());
    assert!(
        matches!(
            &creased,
            Err(refused) if refused.found.is_empty()
                && !refused.windows.is_empty()
                && refused.windows.iter().all(|w| matches!(
                    w.why,
                    CrossWhy::Method {
                        fault: MeetFault::Touch(_) | MeetFault::Unsettled(Unsettled::Reach),
                        ..
                    }
                ))
        ),
        "a crossing whose reach does not clear a crease refuses by it: {creased:?}"
    );

    // A crossing bracketed within the zero of an end that reads ON.
    let root = 1.0 - 1e-13;
    let z = |t: f64| 1e-3 * (t - root);
    let carrier = lifted(&segment(
        3,
        Point3::new(0.0, 0.0, z(0.0)),
        Point3::new(1.0, 0.0, z(1.0)),
    ));
    let span = Span::new(&carrier, unit_span);
    let inside = match cross(&span, &ground, band()) {
        Ok(found) => found
            .meetings
            .iter()
            .any(|m| matches!(m.on_span, OnSpan::Inside)),
        Err(refused) => refused
            .found
            .iter()
            .any(|m| matches!(m.on_span, OnSpan::Inside)),
    };
    assert!(!inside, "the end's meeting or a window, never one inside");

    // The thin torus, its span cut within the reach.
    let (major, minor, sin) = (100.0, 0.1, 1e-3);
    let n = unit(Vec3::new(0.3, 0.5, 0.81));
    let e1 = unit(n.cross(Vec3::unit_z()));
    let e2 = n.cross(e1);
    let q = Point3::new(0.1, 0.2, 0.3);
    let ring = Surface::Torus {
        frame: geom::Frame::new(q - e1 * (major + minor), n, e1),
        ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
    };
    let d = unit(e2 * (1.0f64 - sin * sin).sqrt() + e1 * sin);
    let len = 0.5 * (major + minor) * sin;
    let net = segment(3, q - d * (0.37 * len), q + d * (0.63 * len));
    let at_f64: At<f64> = (|t| t, |r| r.metres(ZERO));
    let Some(found) = read(&net, &ring, 1.0, at_f64).stored else {
        panic!("the f64 crossing is stored on the whole span");
    };
    let carrier = lifted(&net);
    let fat_ring = ring.map_scalar(geom_core::lift::Stated(&point));
    let span = Span::new(&carrier, (point(0.0), point(found + 1e5 * ZERO / len)));
    let walked = super::method(&span, &fat_ring, band());
    let placed = place(&span, &walked.roots, walked.reaches(), &on, band());
    assert!(
        placed
            .meetings
            .iter()
            .all(|m| !matches!(m.1, OnSpan::Inside)),
        "no crossing is placed inside an end within its reach"
    );
    assert!(
        placed
            .refused
            .iter()
            .any(|(_, why)| matches!(why, PlaceWhy::Reach | PlaceWhy::End(_)))
            || walked.windows.iter().any(|(_, fault)| matches!(
                fault,
                MeetFault::Unsettled(Unsettled::Reach) | MeetFault::Touch(_)
            )),
        "and a window refuses by the end's reading or the reach: {:?} {:?}",
        placed.refused,
        walked.windows
    );
}

/// MEASUREMENT (temporary): the walk's `f64` bracket per fixture.
#[test]
fn measure_the_walks_bracket() {
    let report = |label: &str, net: &NurbsCurve3<f64>, surface: &Surface<f64>, len: f64| {
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
        let span = Span::new(&carrier, (0.0, 1.0));
        let walked = super::method(&span, surface, band());
        let root = residual_root(net, surface);
        for (k, (&t, &(a, b))) in walked.roots.iter().zip(&walked.brackets).enumerate() {
            eprintln!(
                "MEASURE composite {label} root {k}: t={t:e} bracket=({a:e},{b:e}) width={:e} adjacent={} ulps={} len_zero_bands={:e} form_vs_residual_zero_bands={:e} reach_zero_bands={:e}",
                b - a,
                b == a.next_up(),
                (b.to_bits() as i64 - a.to_bits() as i64),
                (b - a) * len / ZERO,
                (0.5 * (a + b) - root).abs() * len / ZERO,
                walked.reaches()[k].metres(ZERO) / ZERO,
            );
        }
        eprintln!("MEASURE composite {label}: roots={} windows={:?}", walked.roots.len(), walked.windows);
    };
    for sin in [1e-2, 1e-3] {
        let t_star = 0.3;
        let d = Vec3::new((1.0f64 - sin * sin).sqrt(), 0.0, sin);
        let net = segment(3, Point3::origin() - d * t_star, Point3::origin() + d * (1.0 - t_star));
        let ground = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        report(&format!("plane sin={sin}"), &net, &ground, 1.0);
    }
    for (major, minor, sin) in [(100.0, 0.1, 1e-3), (100.0, 0.1, 1e-2), (100.0, 0.01, 1e-2), (10.0, 0.01, 1e-2), (10.0, 0.01, 1e-3), (2.0, 0.5, 1e-2)] {
        let n = unit(Vec3::new(0.3, 0.5, 0.81));
        let e1 = unit(n.cross(Vec3::unit_z()));
        let e2 = n.cross(e1);
        let q = Point3::new(0.1, 0.2, 0.3);
        let ring = Surface::Torus {
            frame: geom::Frame::new(q - e1 * (major + minor), n, e1),
            ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
        };
        let d = unit(e2 * (1.0f64 - sin * sin).sqrt() + e1 * sin);
        let len = 0.5 * (major + minor) * sin;
        let net = segment(3, q - d * (0.37 * len), q + d * (0.63 * len));
        report(&format!("torus {major}x{minor} sin={sin}"), &net, &ring, len);
    }
    // A cylinder of radius 1 km and a sphere.
    for sin in [1e-2, 1e-3] {
        let radius = 1000.0;
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(-radius, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let d = unit(Vec3::new(sin, (1.0f64 - sin * sin).sqrt(), 0.0));
        let len = 0.5 * radius * sin;
        let net = segment(3, Point3::origin() - d * (0.37 * len), Point3::origin() + d * (0.63 * len));
        report(&format!("cylinder 1km sin={sin}"), &net, &wall, len);
    }
}
