//! [`geom::NearestOn`]: a point's distance from a curve, read from both
//! sides, against a dense read of the curve.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to!["crates/geom/src/curves/nearest_on.rs"];

use core::f64::consts::TAU;

use geom::{Curve3, NearestFound, NearestOn, NurbsCurve3};
use geom_core::scalar_map::Included as _;
use geom_core::spline::KnotVector;
use geom_core::work::{Allowed, Cap, Counted, Counter};
use geom_core::{Interval, Point3, Size, Vec3};
use test_utils::fuzz;

const WITHIN: f64 = 1e-7;

/// Far more than any row here reads.
fn tubes() -> Counter {
    counter(1_000_000)
}

fn counter(size: usize) -> Counter {
    const TUBES: Counted = Counted {
        name: "nearest_on_rows",
        unit: "tubes",
    };
    Counter::new(Allowed::fixed(Cap::new(&TUBES, size)))
}

fn spline(degree: usize, knots: Vec<f64>, control: Vec<Point3<f64>>) -> Curve3<f64> {
    let weights = vec![1.0; control.len()];
    rational(degree, knots, control, weights)
}

fn rational(
    degree: usize,
    knots: Vec<f64>,
    control: Vec<Point3<f64>>,
    weights: Vec<f64>,
) -> Curve3<f64> {
    let knots = KnotVector::clamped(knots, degree).unwrap();
    Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(knots, control, weights).unwrap(),
    ))
}

fn nearest(on: &mut NearestOn, p: Point3<f64>, near: Option<f64>) -> NearestFound {
    let found = on.nearest(p.included::<Interval>(), near, WITHIN, &mut tubes());
    assert!(!found.ran_out, "{p:?}: {found:?}");
    found
}

/// The least distance of `p` from `count` stations of `curve` over the
/// window: never below the truth, and above it by no more than the curve
/// runs between two.
fn stations(curve: &Curve3<f64>, (lo, hi): (f64, f64), p: Point3<f64>, count: u32) -> f64 {
    (0..=count)
        .map(|k| lo + (hi - lo) * f64::from(k) / f64::from(count))
        .map(|t| curve.eval(t).distance(p))
        .fold(f64::INFINITY, f64::min)
}

/// The two bounds hold the truth, meet, and the parameter names the upper.
fn holds(what: &str, on: &mut NearestOn, window: (f64, f64), p: Point3<f64>) {
    let found = nearest(on, p, None);
    let dense = stations(on.curve(), window, p, 2000);
    assert!(
        found.lower <= dense,
        "{what}: {p:?}: a lower bound past a point of the curve: {found:?}, {dense:e}"
    );
    assert!(
        found.lower >= found.upper - WITHIN.max(found.upper / 64.0),
        "{what}: {p:?}: the bounds meet: {found:?}"
    );
    let at = on.curve().eval(found.t).distance(p);
    assert!(
        (at - found.upper).abs() <= 1e-12 * (1.0 + at),
        "{what}: {p:?}: the parameter's own distance {at:e}: {found:?}"
    );
}

/// Every kind, whole and over a window, against points near it and far.
#[test]
fn the_two_bounds_hold_and_meet_on_every_kind() {
    let (c, x, z) = (
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    );
    let size = Size::fixture;
    let kinds = [
        ("circle", Curve3::circle(c, z, size(1.0), x)),
        (
            "thin ellipse",
            Curve3::ellipse(c, z, size(1.0), size(1e-3), x).unwrap(),
        ),
        (
            "spiric near its own touch",
            Curve3::Spiric {
                frame: geom::Frame::new(c, z, x),
                ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
                offset: 1.9999,
            },
        ),
        (
            "hairpin",
            spline(
                3,
                vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                vec![
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(3.0, 1e-4, 0.0),
                    Point3::new(3.0, 2e-4, 0.0),
                    Point3::new(0.0, 3e-4, 0.0),
                ],
            ),
        ),
    ];
    for (what, curve) in &kinds {
        let whole = match curve {
            Curve3::Nurbs(n) => n.domain(),
            _ => (0.0, TAU),
        };
        let part = (0.3 * whole.1, 0.7 * whole.1);
        for k in 0..12 {
            let on = curve.eval(whole.1 * f64::from(k) / 12.0);
            for off in [0.0, 1e-5, 0.4] {
                let p = on + Vec3::new(off, -0.5 * off, 0.3 * off);
                holds(what, &mut NearestOn::whole(curve), whole, p);
                holds(what, &mut NearestOn::over(curve, part), part, p);
            }
        }
    }
}

/// A line's window is a segment, and the whole of it has none.
#[test]
fn a_line_is_read_whole_and_over_a_window() {
    let line = Curve3::line(Point3::new(0.0, 0.0, 0.0), geom_core::UnitVec3::exact_x());
    let p = Point3::new(5.0, 3.0, 0.0);
    let whole = nearest(&mut NearestOn::whole(&line), p, None);
    assert!((whole.t - 5.0).abs() < 1e-12, "{whole:?}");
    assert!(
        whole.lower <= 3.0 && whole.upper >= 3.0 && whole.lower > 2.99,
        "{whole:?}"
    );
    let part = nearest(&mut NearestOn::over(&line, (0.0, 1.0)), p, None);
    assert!(
        part.t == 1.0 && part.lower <= 5.0 && part.lower > 4.9,
        "{part:?}"
    );
}

/// A guess is kept where nothing is nearer by more than the reading
/// resolves, and left where something is.
#[test]
fn a_guess_is_kept_on_its_own_stretch_unless_another_is_nearer() {
    // Two runs a tenth of `WITHIN` apart, and a point on the first.
    let gap = WITHIN / 10.0;
    let twin = spline(
        1,
        vec![0.0, 0.0, 1.0, 2.0, 3.0, 3.0],
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, gap, 0.0),
            Point3::new(0.0, gap, 0.0),
        ],
    );
    let p = Point3::new(0.5, 0.0, 0.0);
    let kept = nearest(&mut NearestOn::whole(&twin), p, Some(2.4));
    assert!((kept.t - 2.5).abs() < 1e-9, "its own stretch: {kept:?}");
    let off = p + Vec3::new(0.0, -1e-3, 0.0);
    let left = NearestOn::whole(&twin).nearest(off.included(), Some(2.4), 1e-12, &mut tubes());
    assert!(left.upper >= 1e-3 && left.lower > 0.99e-3, "{left:?}");
}

/// **A knot span an ulp wide is held by its own controls**: the curve runs
/// through `(0.05, 0.75, 0)` inside a span whose middle rounds up to its end,
/// where the next span starts and no parameter names the point. Red if the
/// span is read at that middle: the next one's tube "proves" 0.747 m.
#[test]
fn a_span_an_ulp_wide_is_held_by_its_own_controls() {
    let from = 1.0_f64.next_up();
    let to = from.next_up();
    assert!(geom::mid_param(from, to) == to, "the middle rounds up");
    let knots = [vec![0.0; 4], vec![from; 3], vec![to; 3], vec![2.0; 4]].concat();
    let x = [-1.0, -0.7, -0.3, 0.0, 0.0, 0.1, 0.1, 0.101, 0.102, 0.103];
    let y = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    let control = x.iter().zip(y).map(|(&x, y)| Point3::new(x, y, 0.0));
    let curve = spline(3, knots, control.collect());
    let p = Point3::new(0.05, 0.75, 0.0);
    let found = nearest(&mut NearestOn::whole(&curve), p, None);
    assert!(found.lower <= 1e-15, "the curve runs through it: {found:?}");
}

/// **A search ends where its tubes are as thin as the curve's own points are
/// known**, and one that runs out says so: a curve at rest at its start, asked
/// for a point a few ulps off that at a band finer than its evaluations, and
/// the same under a count of a few tubes.
#[test]
fn a_search_finer_than_the_curve_is_known_ends() {
    let start = Point3::new(10.1, 7.3, 0.3);
    let control = (0..10_u32).map(|i| {
        let d = f64::from(i.saturating_sub(2));
        start + Vec3::new(0.1 * d, 0.05 * d * d, 0.0)
    });
    let knots = [vec![0.0; 10], vec![1.0; 10]].concat();
    let curve = spline(9, knots, control.collect());
    let e = 64.0 * f64::EPSILON * 10.0;
    let p = (start + Vec3::new(-e, e, e)).included::<Interval>();
    let mut allowed = tubes();
    let found = NearestOn::whole(&curve).nearest(p, None, 1e-14, &mut allowed);
    assert!(
        !found.ran_out && allowed.spent() < 20_000 && found.upper < 1e-12,
        "{found:?} in {}",
        allowed.spent()
    );
    let mut allowed = tubes();
    let nowhere = Point3::new(f64::NAN, 0.0, 0.0).included::<Interval>();
    let found = NearestOn::whole(&curve).nearest(nowhere, None, 1e-14, &mut allowed);
    assert!(
        found.lower == 0.0 && allowed.spent() < 10,
        "a point that is no number has no nearest to search for: {found:?}"
    );
    let far = start.included::<Interval>() + Vec3::new(1.0, 1.0, 0.0).included::<Interval>();
    let few = NearestOn::whole(&curve).nearest(far, None, 1e-12, &mut counter(3));
    let all = NearestOn::whole(&curve).nearest(far, None, 1e-12, &mut tubes());
    assert!(few.ran_out && !all.ran_out, "{few:?} {all:?}");
    assert!(
        few.lower <= all.upper && few.upper >= all.lower,
        "both bounds hold still: {few:?} {all:?}"
    );
}

/// **A stretch shorter than its ends are known to is read from an end**: a
/// curve that stands still over a knot span, its controls there one point
/// 10 m out at uneven weights, and points a metre off that. Red if such a
/// chord is asked for its foot: a length that may be zero divides, and the
/// span is proved nothing of.
#[test]
fn a_span_a_curve_stands_still_over_is_read() {
    let still = Point3::new(8.292004748216923, 3.777806881832576, 10.32651539935043);
    let curve = rational(
        2,
        vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 2.0],
        vec![
            still,
            still,
            still,
            still + Vec3::new(0.3, 0.0, 0.0),
            still + Vec3::new(0.5, 0.1, 0.0),
        ],
        vec![
            1.1949865131626431,
            1.6119974420840877,
            0.5678061918040186,
            1.3,
            0.9,
        ],
    );
    for off in [Vec3::new(-1.0, 0.2, 0.0), Vec3::new(0.0, -0.4, 0.9)] {
        let found = nearest(&mut NearestOn::whole(&curve), still + off, None);
        assert!(
            found.lower > found.upper * (1.0 - 1.0 / 64.0),
            "{off:?}: {found:?}"
        );
    }
}

/// A point of the Bézier piece over a span both whose ends have full
/// multiplicity, at the share `s` of it, by de Casteljau on its own controls:
/// a point of the curve whether a parameter names it or not.
fn on_piece(control: &[Point3<f64>], weights: &[f64], s: f64) -> Point3<f64> {
    let mut net: Vec<[f64; 4]> = control
        .iter()
        .zip(weights)
        .map(|(c, &w)| [c.x * w, c.y * w, c.z * w, w])
        .collect();
    while net.len() > 1 {
        net = net
            .windows(2)
            .map(|p| [0, 1, 2, 3].map(|k| p[0][k] + (p[1][k] - p[0][k]) * s))
            .collect();
    }
    let [x, y, z, w] = net[0];
    Point3::new(x / w, y / w, z / w)
}

/// **Random splines, and points beside points of them**: degree 1 to 9,
/// weights over a decade or six, controls and knots repeated and spans one ulp
/// wide. Any draw
/// whose lower bound passes a known point is a counterexample.
#[test]
fn fuzz_the_bounds_hold_the_known_points() {
    let mut rng = fuzz::start("nearest_on splines");
    for walk in 0..fuzz::scaled(60) {
        let what = format!("walk {walk} {}", fuzz::replay());
        let degree = 1 + rng.below(9);
        let spans = 1 + rng.below(6);
        let mut end = [-7.0, 1.0, 1.0_f64.next_up(), 1e4][rng.below(4)];
        let mut ulps = false;
        let mut knots = vec![end; degree + 1];
        let mut multiplicity = vec![degree];
        for span in 0..spans {
            end = if rng.unit() < 0.4 {
                ulps = true;
                end.next_up()
            } else {
                end + rng.range(0.1, 1.0)
            };
            let full = rng.unit() < 0.8;
            multiplicity.push(if full { degree } else { 1 + rng.below(degree) });
            let copies = if span + 1 == spans {
                degree + 1
            } else {
                multiplicity[span + 1]
            };
            knots.extend(vec![end; copies]);
        }
        multiplicity[spans] = degree;
        let count = knots.len() - degree - 1;
        // Controls repeat, so the curve rests, or stands still over a span.
        let mut still = fuzz::Rng::from_seed(rng.next_u64());
        let mut at = Point3::new(3.0, -5.0, 7.0);
        let mut step = |reach: f64| {
            let mut axis = || rng.range(-reach, reach);
            Vec3::new(axis(), axis(), axis())
        };
        let control: Vec<_> = (0..count)
            .map(|_| {
                at = at + step([0.5, 0.5, 0.0][still.below(3)]);
                at
            })
            .collect();
        let decades = [0.5, 3.0][walk % 2];
        let weights: Vec<f64> = (0..count).map(|_| 10.0_f64.powf(step(decades).x)).collect();
        let start = knots[0];
        let curve = rational(degree, knots, control.clone(), weights.clone());
        let mut on = NearestOn::whole(&curve);
        // The points known: the pieces' own, then the parameters'.
        let mut known = Vec::new();
        let mut first = 0;
        for ends in multiplicity.windows(2) {
            if ends == [degree, degree] {
                let piece = first..first + degree + 1;
                known.extend(
                    [0.3, 0.5]
                        .map(|s| on_piece(&control[piece.clone()], &weights[piece.clone()], s)),
                );
            }
            first += ends[1];
        }
        known.extend((0..5).map(|k| curve.eval(start + (end - start) * f64::from(k) / 4.0)));
        for (k, &q) in known.iter().enumerate() {
            let off = step([0.0, 1e-9, 1e-4, 0.5][k % 4]);
            let p = q + off;
            for within in [WITHIN, 1e-12] {
                let asked = p.included::<Interval>();
                let found = on.nearest(asked, None, within, &mut tubes());
                assert!(
                    !found.ran_out && found.lower <= p.distance(q) + 1e-13,
                    "{what}: {p:?}: a proof past a point {:e} off: {found:?}",
                    p.distance(q)
                );
                // An ulp's span has points no parameter names.
                assert!(
                    ulps || found.lower >= found.upper - (within + 1e-10).max(found.upper / 64.0),
                    "{what}: {p:?}: the bounds meet: {found:?}"
                );
            }
        }
    }
}
