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

/// `pose` with its ray stood `off` along `u` already, and turned to move
/// across itself in the plane of ray and edge: there the place it passes the
/// edge at moves by the aim's move over the sine of their angle.
fn across(pose: Pose, off: f64) -> Pose {
    Pose {
        base: pose.base + pose.u * off,
        u: pose.d.cross(pose.u).normalize(),
        ..pose
    }
}

/// Where along the ray every member passes the edge.
fn advance<T: geom::StoresFoot>(
    span: &EdgeSpan<T>,
    ray: &geom::Ray<T>,
    seed: Point3<T>,
) -> Option<T> {
    let line = ray.line();
    let found = approach(span, &line, seed, band()).ok()?;
    Some(line.param(found.members?.1))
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
                let (near, on) = found.measured;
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
                let gap = (carrier.eval(near) - on).norm();
                assert!(gap <= far(0.5 * (lo + hi)) + 1e-3 * ZERO, "{what}: {gap:e}");
                // Along the ray the search by halves is no better than the
                // root of its rounding, so the place is asked by its slope.
                let w = on - carrier.eval(near);
                let tau = carrier.deriv(near).normalize();
                let left = w.dot(tau) / (1.0 - tau.dot(pose.d).powi(2));
                assert!(left.abs() <= ZERO, "{what}: {left:e} to go");
            }
        }
    }
}

/// **Over a box the advance holds every member's own**: the aim moves off the
/// edge, along it or [`across`] the ray, and each of nine members passes the edge, by its own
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
                let (pose, which, mid) = match draw.pick(&[0, 1, 2]) {
                    0 => (pose, 0, [off * ZERO, 0.0, 0.0]),
                    1 => (pose, 2, [off * ZERO, 0.0, 0.0]),
                    _ => (across(pose, off * ZERO), 0, [0.0; 3]),
                };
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

/// **A box whose members pass the edge at its end reads no meeting**: rays at
/// a sine of 0.01 to the edge, 3 ε off it, the middle passing 14 ε inside its
/// start and the members, moved ±0.08 ε [`across`] the ray, 6 ε to 22 ε. The
/// nearer ones graze the end and the farther meet the edge, so the box leaves
/// its reading of the end undecided, and certifies nothing: an end marked where
/// the ray passes it is no nearer than what a member inside it stands the edge
/// for. Red where the ends are asked at the box's one place.
#[test]
fn a_box_with_members_at_the_edges_end_is_not_met() {
    let mut grazes = 0;
    for (kind, name) in KINDS.iter().enumerate() {
        if matches!(*name, "tiny arc" | "circle endless" | "ellipse closed") {
            continue;
        }
        let (at, boxed) = (edge::<f64>(kind), edge::<Interval>(kind));
        let (carrier, (t0, _)) = (at.carrier(), span_of(kind));
        let t = t0 + 14.0 * ZERO / carrier.deriv(t0).norm();
        let tau = carrier.deriv(t).normalize();
        let u = tau.cross(Vec3::new(0.3, 0.5, 0.8)).normalize();
        let d = (tau.cross(u) * 0.01 + tau * (1.0f64 - 1e-4).sqrt()).normalize();
        let base = carrier.eval(t);
        let pose = across(Pose { base, u, d, tau }, 3.0 * ZERO);
        let said = |x: f64| {
            let (ray, seed) = posed(&pose, [x, 0.0, 0.0]);
            passes(&at, &ray, seed, band())
        };
        let half = 0.08 * ZERO;
        let ends = |x: f64| matches!(said(x), Passes::End(_));
        let part = ends(half) != ends(-half);
        grazes += usize::from(part);
        let zero = Interval::from_f64(0.0);
        let (ray, seed) = posed(&pose, [Interval::from_bounds(-half, half), zero, zero]);
        let frame = Bracket::open();
        let read = passes(&boxed, &ray, seed, band());
        let open = frame.finish().escalations.len();
        assert!(
            open > 0 || !part && matches!(read, Passes::End(_)),
            "{name}: a box whose members part at the end leaves nothing open"
        );
    }
    assert!(grazes >= 8, "{grazes} edges whose members part at the end");
}

/// **A crossing on the edge's carrier past its end is clear of the edge**,
/// whichever way the ray runs: it is searched from where it stands. Red where
/// the search starts from the foot held to the edge, which sits at an end far
/// from the ray and settles nowhere.
#[test]
fn a_crossing_past_an_ellipses_end_is_clear_of_it() {
    let mut draw = Draw(0xa990_0005);
    let mut read = 0;
    for (kind, name) in KINDS.iter().enumerate() {
        let (t0, t1) = span_of(kind);
        let past = core::f64::consts::TAU - (t1 - t0);
        if !name.contains("ellipse") || past < 1.0 {
            continue;
        }
        let at = edge::<f64>(kind);
        for _ in 0..test_utils::fuzz::scaled(200) {
            let t = t1 + (0.1 + 0.8 * share(&mut draw)) * past;
            let d = Vec3::new(
                share(&mut draw) - 0.5,
                share(&mut draw) - 0.5,
                share(&mut draw) - 0.5,
            );
            let q = at.carrier().eval(t);
            let ray = geom::Ray::new(q, geom::stated_direction(d.normalize()));
            assert!(
                matches!(passes(&at, &ray, q, band()), Passes::Clear),
                "{name}, at {t} along {d:?}"
            );
            read += 1;
        }
    }
    assert!(read > 0, "an ellipse's arc among the kinds");
}

/// **A ray's place is known as finely as rounding leaves it, and refused where
/// that is too coarse for the distance.** Beside a straight edge, down to a sine
/// of 3e-5, each search settles, the distance it reads is the ray's to a tenth
/// of ε, and what it leaves open along the ray holds where the ray passes
/// nearest, within a few units of rounding over the square of the sine. At
/// 1.5e-6 that moves the distance by more than ε, and none settles.
///
/// Red where the steps end before rounding does, which leaves the place open by
/// more, and where a settled place may leave the distance ten times as open.
#[test]
fn a_rays_place_is_as_open_as_rounding_leaves_it() {
    let mut draw = Draw(0xa990_0007);
    let at = edge::<f64>(0);
    let carrier = at.carrier();
    for sine in [1e-1, 1e-2, 1e-3, 1e-4, 3e-5, 1.5e-6] {
        for _ in 0..test_utils::fuzz::scaled(40) {
            let (pose, off) = beside(&mut draw, carrier, span_of(0), sine);
            let start = (2.0 * share(&mut draw) - 1.0) * (100.0 - off * off).max(0.0).sqrt();
            // The ray passes the pose's base nearest, at its own advance 0.
            let (ray, seed) = posed(&pose, [off * ZERO, start / sine * ZERO, 0.0]);
            let what = format!("sine {sine:e}, {off} ε off");
            let Ok(found) = approach(&at, &ray.line(), seed, band()) else {
                assert!(sine < 1e-5, "{what}: no place settles");
                continue;
            };
            assert!(sine > 1e-5, "{what}: a place settles");
            let (near, on) = found.measured;
            let gap = (carrier.eval(near) - on).norm();
            assert!((gap - off * ZERO).abs() <= 0.1 * ZERO, "{what}: {gap:e}");
            let (lo, hi) = found.advance;
            assert!(lo <= 0.0 && 0.0 <= hi, "{what}: open from {lo:e} to {hi:e}");
            let units = (hi - lo) * sine * sine / f64::EPSILON;
            assert!(units <= 100.0, "{what}: open by {units} units");
        }
    }
}

/// **A stretch of seeds that a ray passes an edge twice from settles nowhere**:
/// a chord of an arc, read over a box of seeds that holds both of the places
/// where it meets the arc, and at `f64` from each. The two are two places, and
/// a member started by either passes the edge there. Red where the places that
/// the ends of the stretch settle at are not compared.
#[test]
fn a_box_of_seeds_about_two_places_settles_at_neither() {
    let (at, boxed) = (edge::<f64>(1), edge::<Interval>(1));
    let (t0, t1) = span_of(1);
    let mid = 0.5 * (t0 + t1);
    let iv = <Interval as Real>::from_f64;
    for half in [1e-3, 1e-2, 0.1] {
        let [a, b] = [-half, half].map(|by| at.carrier().eval(mid + by));
        let (along, long) = ((b - a).normalize(), (b - a).norm());
        let line = geom::Ray::new(a, geom::stated_direction(along)).line();
        let place = |seed| approach(&at, &line, seed, band()).ok().unwrap().measured.0;
        assert!((place(a) - (mid - half)).abs() < 1e-3 * half);
        assert!((place(b) - (mid + half)).abs() < 1e-3 * half);
        let v = |v: Vec3<f64>| Vec3::new(iv(v.x), iv(v.y), iv(v.z));
        let from = Point3::new(iv(a.x), iv(a.y), iv(a.z));
        let line = geom::Ray::new(from, geom::stated_direction(along).fixture_at(iv)).line();
        for (lo, hi) in [(0.0, 1.0), (0.0, 0.9), (0.2, 1.0)] {
            let seed = from + v(along) * Interval::from_bounds(lo * long, hi * long);
            let found = approach(&boxed, &line, seed, band());
            assert!(found.is_err(), "half {half}, seeds {lo} to {hi}");
        }
    }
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

/// What the ray along y through `q` reads of the first `share` of a straight
/// spline along z, `long` in length.
fn past_a_straight_spline<T: geom::StoresFoot>(
    long: T,
    share: f64,
    [x, y, z]: [f64; 3],
    band: Band,
) -> &'static str {
    let f = T::from_f64;
    let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let ends = vec![Point3::origin(), Point3::new(0.0, 0.0, 1.0)];
    let spline = geom::NurbsCurve3::new(knots, ends, vec![1.0; 2]).unwrap();
    let spline = spline
        .fixture_at(f)
        .map_points(|q| Point3::new(q.x, q.y, q.z * long));
    let carrier = Curve3::Nurbs(std::sync::Arc::new(spline));
    let span = EdgeSpan::of(carrier, (f(0.0), f(share)));
    let along = geom::stated_direction(Vec3::unit_y()).fixture_at(f);
    let ray = geom::Ray::new(Point3::new(f(x), f(y - 1.0), f(z)), along);
    match passes(&span, &ray, Point3::new(f(x), f(y), f(z)), band) {
        Passes::Clear => "clear",
        Passes::Inside(_, Ok(_)) => "met",
        Passes::Inside(_, Err(_)) => "unplaced",
        Passes::End(_) => "end",
        Passes::Unwalked => "unwalked",
    }
}

/// **A ray past an edge's end is not met on its distance from the edge's
/// carrier**, and a box of such rays holds its members: a spline edge that is
/// the first half of its carrier, and rays within the band of the rest of it,
/// 10.05 ε to 11.55 ε from the edge's end. Some members' walks along the edge
/// clear it and some stop short, as in the row below.
///
/// Red where the distance is measured at the place the search found, past the
/// end, and where a box read off the edge drops what its walk leaves open.
#[test]
fn a_ray_past_an_edges_end_is_not_met_on_its_carrier() {
    use geom_core::test_support::members::{Tally, trial};
    let tol = geom_core::Tol::witness();
    let (eps, band) = (tol.eps(), Band::linear(tol).unwrap());
    let halvings = (1.0 / eps).log2().round() as i32;
    let mut draw = Draw(0xa990_0008);
    let mut tally = Tally::default();
    for _ in 0..test_utils::fuzz::scaled(600) {
        let half = draw.pick(&[0.01, 0.1, 0.5]) * eps;
        let long = 2f64.powi(halvings) * eps + (2.0 * share(&mut draw) - 1.0) * half;
        let far = (10.05 + 1.5 * share(&mut draw)) * eps;
        let off = 10.0 * share(&mut draw) * eps;
        let past = (far * far - off * off).max(0.0).sqrt();
        let q = [off, 0.0, 0.5 * long + past];
        let one = |p: f64| past_a_straight_spline(long + p, 0.5, q, band);
        assert_ne!(
            one(0.0),
            "met",
            "{} ε off, {} ε past",
            off / eps,
            past / eps
        );
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let long = Interval::from_f64(long) + p;
                Some(past_a_straight_spline(long, 0.5, q, band))
            },
            |p| Some(one(p)),
            || format!("long {long}, {} ε off, {} ε past", off / eps, past / eps),
        );
    }
    tally.answers_alike("a ray past an edge's end", 100);
    assert!(tally.open >= 10, "{} left open", tally.open);
}

/// **A search stays with the passage it starts at**, but for rays all but
/// tangent there: rays through two places of a flat ellipse, seeded within the
/// band of the first. Under six in a thousand end at the second. A step may
/// not go farther from the ray to shorten the way left; where it may, seven and
/// a half in a thousand do.
#[test]
fn a_search_stays_with_the_passage_it_starts_at() {
    let mut draw = Draw(0xa990_00f1);
    let at = edge::<f64>(5);
    let carrier = at.carrier();
    let (t0, t1) = span_of(5);
    let (draws, mut other) = (60_000, 0);
    for _ in 0..draws {
        let half = 10f64.powf(-3.5 * share(&mut draw)) * 0.4 * (t1 - t0);
        let mid = t0 + half + (t1 - t0 - 2.0 * half) * share(&mut draw);
        let (a, b) = (carrier.eval(mid - half), carrier.eval(mid + half));
        let way = [(); 3].map(|()| share(&mut draw) - 0.5);
        let off = Vec3::new(way[0], way[1], way[2]).normalize() * (8.0 * share(&mut draw) * ZERO);
        let d = (b - a).normalize();
        let line = geom::Ray::new(a + off, geom::stated_direction(d)).line();
        let sine = carrier.deriv(mid - half).normalize().cross(d).norm();
        let start = (2.0 * share(&mut draw) - 1.0) * 9.0 * ZERO / sine;
        let found = approach(&at, &line, a + off + d * start, band());
        other +=
            usize::from(found.is_ok_and(|f| (f.measured.0 - (mid - half)).abs() >= 0.5 * half));
    }
    assert!(1000 * other < 6 * draws, "{other} of {draws} end elsewhere");
}

/// **A box read clear of a spline edge at its seed has every member read
/// clear**: a straight spline whose length moves with the box, about a power of
/// two times ε, and a seed 10.2 to 10.95 ε off it. The walk along it halves a
/// piece until its reach is within ε, so a member whose piece is that short
/// stops there, not shown clear, where the box and a longer member halve it
/// again. Red where the walk leaves nothing of a reach that parts its members,
/// and where the seed's reading drops what the walk leaves.
#[test]
fn a_splines_walk_past_its_members_stop_is_left_open() {
    use geom_core::test_support::members::{Tally, trial};
    let tol = geom_core::Tol::witness();
    let (eps, band) = (tol.eps(), Band::linear(tol).unwrap());
    let halvings = (1.0 / eps).log2().round() as i32;
    let mut draw = Draw(0xa990_0006);
    let (mut tally, mut parted) = (Tally::default(), 0);
    for _ in 0..test_utils::fuzz::scaled(100) {
        let half = draw.pick(&[0.5, 1.0, 10.0]) * eps;
        let long = 2f64.powi(halvings) * eps + draw.pick(&[-0.6, -0.3, 0.3, 0.6]) * half;
        let gap = draw.pick(&[10.2, 10.5, 10.8, 10.95]) * eps;
        let at = draw.pick(&[0.31, 0.5, 0.77]);
        let one = |p: f64| past_a_straight_spline(long + p, 1.0, [gap, 0.0, at], band);
        parted += usize::from(one(-half) != one(half));
        trial(
            &mut tally,
            (half, tol),
            |p| {
                Some(past_a_straight_spline(
                    Interval::from_f64(long) + p,
                    1.0,
                    [gap, 0.0, at],
                    band,
                ))
            },
            |p| Some(one(p)),
            || format!("long {long} gap {} at {at} ±{half:e}", gap / eps),
        );
    }
    assert_eq!((tally.wrong, tally.refused), (0, 0), "{tally:?}");
    assert!(parted >= 20, "{parted} boxes whose ends part");
}
