//! **Where a ray passes nearest a curved edge** ([`super::approach`]): against
//! a search run to the end, over boxes, at a dual, and where no place settles.
#![allow(clippy::unwrap_used, clippy::panic)]

use super::review_rows::{KINDS, Pose, edge, posed, span_of};
use super::{Passes, approach, passes};
use crate::census::EdgeSpan;
use geom::Curve3;
use geom_core::k_stats::Bracket;
use geom_core::test_support::members::Draw;
use geom_core::{Band, Dual64, Interval, Point3, Real, Vec3};

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

fn share(draw: &mut Draw) -> f64 {
    f64::from((draw.word() % 1_000_000) as u32) / 1e6
}

/// A ray beside `carrier`, well inside `span`, turned any way about the edge
/// and as near along it as `sine`: the pose, and its distance off, in ε.
fn beside(draw: &mut Draw, carrier: &Curve3<f64>, (t0, t1): (f64, f64), sine: f64) -> (Pose, f64) {
    let t = t0 + (0.2 + 0.6 * share(draw)) * (t1 - t0);
    let tau = carrier.deriv(t).normalize();
    let about = Vec3::new(share(draw) - 0.5, share(draw) - 0.5, share(draw) - 0.5).normalize();
    let u = tau.cross(about).normalize();
    let d = (tau.cross(u) * sine + tau * (1.0 - sine * sine).sqrt()).normalize();
    let pose = Pose {
        base: carrier.eval(t),
        u,
        d,
        tau,
    };
    (pose, 0.5 + 9.0 * share(draw))
}

/// Where along the ray every member passes the edge.
fn advance<T: geom::StoresFoot>(
    span: &EdgeSpan<T>,
    ray: &geom::Ray<T>,
    seed: Point3<T>,
) -> Option<T> {
    let line = ray.line();
    let found = approach(span, &line, seed, band()).ok()?;
    Some(line.param(found.own?.1))
}

/// The angles between ray and edge the rows are drawn at, as sines.
const SINES: [f64; 5] = [1.0, 0.3, 0.1, 0.03, 0.01];

/// **The place found is the nearest one there is**, by a search over the
/// whole edge that halves down to rounding: its gap is that search's to a
/// thousandth of ε, and it lies within ε of it along the ray, from seeds on
/// either side as far as the band reaches. Red with eight alternating feet
/// in place of the tangent step, from a sine of 0.3 down.
#[test]
fn a_ray_is_read_where_it_passes_nearest_the_edge() {
    let mut draw = Draw(0xa990_0001);
    for (kind, name) in KINDS.iter().enumerate() {
        // An ellipse thinner than the band is wide turns within a pose, and
        // an arc a few hundred bands round leaves a shallow ray at once.
        if matches!(*name, "thin ellipse" | "tiny arc" | "hairpin") {
            continue;
        }
        let at = edge::<f64>(kind);
        let carrier = at.carrier();
        let (t0, t1) = span_of(kind);
        for sine in SINES {
            for _ in 0..test_utils::fuzz::scaled(6) {
                let (pose, off) = beside(&mut draw, carrier, (t0, t1), sine);
                let seed = (2.0 * share(&mut draw) - 1.0) * (100.0 - off * off).max(0.0).sqrt();
                let (ray, seed) = posed(&pose, [off * ZERO, seed / sine * ZERO, 0.0]);
                let line = ray.line();
                let found = approach(&at, &line, seed, band()).ok().unwrap();
                let far = |t: f64| {
                    let p = carrier.eval(t);
                    (p - line.foot(p)).norm()
                };
                let steps = 4000;
                let place = |k: f64| t0 + (t1 - t0) * k / f64::from(steps);
                let best = (0..=steps)
                    .min_by(|&a, &b| far(place(a.into())).total_cmp(&far(place(b.into()))))
                    .unwrap();
                let (mut lo, mut hi) = (place(f64::from(best) - 1.0), place(f64::from(best) + 1.0));
                for _ in 0..200 {
                    let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                    if far(a) < far(b) { hi = b } else { lo = a }
                }
                let what = format!("{name} sine {sine} off {off}");
                let gap = (carrier.eval(found.near) - found.on).norm();
                assert!(gap <= far(0.5 * (lo + hi)) + 1e-3 * ZERO, "{what}: {gap:e}");
                // Along the ray the search by halves is no better than the
                // root of its rounding, so the place is asked by its slope.
                let w = found.on - carrier.eval(found.near);
                let tau = carrier.deriv(found.near).normalize();
                let left = w.dot(tau) / (1.0 - tau.dot(pose.d).powi(2));
                assert!(left.abs() <= ZERO, "{what}: {left:e} to go");
            }
        }
    }
}

/// **Over a box the advance holds every member's own**: the aim moves off the
/// edge or along it, and each of nine members passes the edge, by its own
/// search, inside the box's reading of where. Red where the
/// box takes its middle's place for every member's.
#[test]
fn a_boxs_advance_holds_where_each_member_passes_the_edge() {
    let mut draw = Draw(0xa990_0002);
    let (mut held, mut wide) = (0, 0);
    for (kind, name) in KINDS.iter().enumerate() {
        if *name == "tiny arc" {
            continue;
        }
        let (at, boxed) = (edge::<f64>(kind), edge::<Interval>(kind));
        for sine in SINES {
            for _ in 0..test_utils::fuzz::scaled(8) {
                let (pose, off) = beside(&mut draw, at.carrier(), span_of(kind), sine);
                let half = draw.pick(&[0.01, 0.1, 1.0]) * ZERO;
                let which = draw.pick(&[0, 2]);
                let mid = [off * ZERO, 0.0, 0.0];
                let mut aim = mid.map(|x| Interval::from_bounds(x, x));
                aim[which] = Interval::from_bounds(mid[which] - half, mid[which] + half);
                let (ray, seed) = posed(&pose, aim);
                let Some(over) = advance(&boxed, &ray, seed) else {
                    continue;
                };
                let ends = geom_core::Bounds::ends(over).unwrap();
                held += 1;
                wide += usize::from(ends.width() > ZERO);
                for k in -4..=4 {
                    let mut m = mid;
                    m[which] += half * f64::from(k) / 4.0;
                    let (ray, seed) = posed(&pose, m);
                    let own = advance(&at, &ray, seed).unwrap();
                    // A settled place lies within ε/4 of the nearest.
                    let slack = 0.25 * ZERO;
                    assert!(
                        ends.lo() - slack <= own && own <= ends.hi() + slack,
                        "{name} sine {sine} ±{half:e} of {which}: {own:e} outside {ends:?}"
                    );
                }
            }
        }
    }
    assert!(
        held >= 200 && wide >= 50,
        "{held} read, {wide} wider than ε"
    );
}

/// **At a dual the advance moves as the passage does**: its tangent is the
/// slope of the `f64` advance, for an aim that moves off the edge and along
/// it. The place itself is a value and carries none.
#[test]
fn a_duals_advance_has_the_passages_slope() {
    let mut draw = Draw(0xa990_0003);
    for (kind, name) in KINDS.iter().enumerate().take(6) {
        let (at, dual) = (edge::<f64>(kind), edge::<Dual64>(kind));
        for sine in SINES {
            for which in [0, 2] {
                let (pose, off) = beside(&mut draw, at.carrier(), span_of(kind), sine);
                let mid = [off * ZERO, 0.0, 0.0];
                let own = |by: f64| {
                    let mut m = mid;
                    m[which] += by;
                    let (ray, seed) = posed(&pose, m);
                    advance(&at, &ray, seed).unwrap()
                };
                let step = 1e-6;
                let slope = (own(step) - own(-step)) / (2.0 * step);
                let mut m = mid.map(Dual64::from_f64);
                m[which] = Dual64::variable(mid[which]);
                let (ray, seed) = posed(&pose, m);
                let s = advance(&dual, &ray, seed).unwrap();
                let tangent = s.deriv;
                let size = 1.0 + slope.abs();
                assert!(
                    (tangent - slope).abs() <= 1e-3 * size,
                    "{} sine {sine} of {which}: {tangent} for {slope}",
                    name
                );
            }
        }
    }
}

/// **Where no place settles the ray is undecided, at `f64` as over a box**:
/// rays in band of an edge and all but parallel to it, some of whose nearest
/// places are lost in rounding. Each of those is neither met nor clear, and
/// leaves one escalation.
#[test]
fn a_ray_whose_nearest_place_is_lost_is_set_aside_undecided() {
    let mut draw = Draw(0xa990_0004);
    let (mut aside, mut boxed) = (0, 0);
    for (kind, name) in KINDS.iter().enumerate().take(6) {
        let (at, wide) = (edge::<f64>(kind), edge::<Interval>(kind));
        for _ in 0..test_utils::fuzz::scaled(40) {
            let (pose, off) = beside(&mut draw, at.carrier(), span_of(kind), 1e-8);
            let mid = [off * ZERO, 0.0, 0.0];
            let (ray, seed) = posed(&pose, mid);
            let lost = approach(&at, &ray.line(), seed, band()).is_err();
            let frame = Bracket::open();
            let read = passes(&at, &ray, seed, band());
            let log = frame.finish();
            if lost {
                aside += 1;
                assert!(matches!(read, Passes::Inside(_, Err(_))));
                assert_eq!((log.verdicts.len(), log.escalations.len()), (0, 1));
            }
            let (ray, seed) = posed(&pose, mid.map(|x| Interval::from_bounds(x, x)));
            let frame = Bracket::open();
            let read = passes(&wide, &ray, seed, band());
            boxed += usize::from(matches!(read, Passes::Inside(_, Err(_))));
            assert!(
                !frame.finish().escalations.is_empty() || !matches!(read, Passes::Clear),
                "{} is read clear in band of it",
                name
            );
        }
    }
    assert!(aside >= 10 && boxed >= 10, "{aside} and {boxed} set aside");
}
