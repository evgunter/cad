//! **Where two touching conics have parted, against each point's own
//! distance** (`parted`): circles and ellipses that touch, drawn from about
//! the band's size to metres, round and thin, near in radius and far, one
//! outside the other or inside it, either way round.

#![allow(clippy::unwrap_used, clippy::panic, clippy::cast_precision_loss)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair/parted.rs",
    "crates/geom-brep/src/curve_pair/kind.rs",
    "crates/geom-brep/src/curve_pair/pose.rs",
];

use core::f64::consts::TAU;

use geom::{Curve3, StoresFoot};
use geom_core::{Band, Interval, Point3, Real, Vec3};
use test_utils::fuzz::{self, Rng};

use super::meet_rows::{circle, ellipse};
use super::{Hit, MeetingKind, Span, meet};

/// A conic in `z = 0`: where its centre is, which way its first semi-axis
/// points, its semi-axes, and whether it turns left about `z`.
#[derive(Clone, Copy, Debug)]
struct Oval {
    at: [f64; 2],
    along: [f64; 2],
    axes: (f64, f64),
    left: bool,
}

impl Oval {
    fn curve(&self) -> Curve3<f64> {
        let ([x, y], [u, v]) = (self.at, self.along);
        let axis = [0.0, 0.0, if self.left { 1.0 } else { -1.0 }];
        let (a, b) = self.axes;
        if a == b {
            circle([x, y, 0.0], axis, a)
        } else {
            ellipse([x, y, 0.0], axis, [u, v, 0.0], a, b)
        }
    }

    /// The distance of `q` from the outline: the foot's own equation, one
    /// monotone function of one number, bisected to the last bit.
    fn distance(&self, q: Point3<f64>) -> f64 {
        let ([x, y], [u, v], (a, b)) = (self.at, self.along, self.axes);
        let (dx, dy) = (q.x - x, q.y - y);
        if a == b {
            return (dx.hypot(dy) - a).abs();
        }
        let (p0, p1) = ((dx * u + dy * v).abs(), (dy * u - dx * v).abs());
        let (p0, p1, a, b) = if a > b {
            (p0, p1, a, b)
        } else {
            (p1, p0, b, a)
        };
        if p1 == 0.0 {
            let cos = a * p0 / (a * a - b * b);
            return if cos < 1.0 {
                (a * cos - p0).hypot(b * (1.0 - cos * cos).sqrt())
            } else {
                (p0 - a).abs()
            };
        }
        let ratio = (a / b).powi(2);
        let (z0, z1) = (p0 / a, p1 / b);
        let mut lo = z1 - 1.0;
        let mut hi = (ratio * z0).hypot(z1) - 1.0;
        for _ in 0..200 {
            let s = 0.5 * (lo + hi);
            let over = (ratio * z0 / (s + ratio)).powi(2) + (z1 / (s + 1.0)).powi(2) - 1.0;
            if over > 0.0 {
                lo = s;
            } else {
                hi = s;
            }
        }
        let s = 0.5 * (lo + hi);
        (ratio * p0 / (s + ratio) - p0).hypot(p1 / (s + 1.0) - p1)
    }
}

/// `oval` moved and turned so that its point at `theta` is `at` and its
/// outward normal there is `out`.
fn put(oval: Oval, theta: f64, at: Vec3<f64>, out: Vec3<f64>) -> Oval {
    let (a, b) = oval.axes;
    let (sin, cos) = theta.sin_cos();
    let n = Vec3::new(b * cos, a * sin, 0.0).normalize();
    let (cs, sn) = (n.dot(out), n.cross(out).z);
    let (px, py) = (a * cos, b * sin);
    Oval {
        at: [at.x - (cs * px - sn * py), at.y - (sn * px + cs * py)],
        along: [cs, sn],
        ..oval
    }
}

/// How sharply `(a, b)` bends at `theta`.
fn bend((a, b): (f64, f64), theta: f64) -> f64 {
    let (sin, cos) = theta.sin_cos();
    a * b / (a * sin).hypot(b * cos).powi(3)
}

/// Two conics that touch at the origin to within the zero, half of them
/// exactly.
fn draw(rng: &mut Rng, eps: f64) -> [Oval; 2] {
    let size = |rng: &mut Rng| match rng.below(3) {
        0 => rng.log_uniform(1.05 * eps, 40.0 * eps),
        1 => rng.log_uniform(10.0 * eps, 1e4 * eps),
        _ => rng.log_uniform(1e-2, 10.0),
    };
    let oval = |rng: &mut Rng, a: f64| {
        let round = rng.below(3) == 0;
        // Down to a tenth of the zero wide.
        let thin = [0.1 * eps / a, 0.01, 0.3][rng.below(3)];
        let b = if round {
            a
        } else {
            (a * rng.log_uniform(thin, 0.99)).max(0.1 * eps)
        };
        Oval {
            at: [0.0; 2],
            along: [1.0, 0.0],
            axes: (a, b),
            left: rng.below(2) == 0,
        }
    };
    let angle = |rng: &mut Rng| match rng.below(3) {
        0 => [0.0, 0.25, 0.5, 0.75][rng.below(4)] * TAU + rng.range(-0.2, 0.2),
        _ => rng.range(0.0, TAU),
    };
    let one = size(rng);
    let two = match rng.below(4) {
        0 => one * rng.range(0.7, 1.4),
        _ => size(rng),
    };
    let (x, y) = (oval(rng, one), oval(rng, two));
    let (s, t) = (angle(rng), angle(rng));
    let up = Vec3::new(0.0, 1.0, 0.0);
    let depth = if rng.below(2) == 0 {
        0.0
    } else {
        rng.range(-0.9, 0.9)
    };
    let gap = up * (depth * eps);
    let x = put(x, s, Vec3::new(0.0, 0.0, 0.0), up);
    // Inside only where the second bends the more by enough to touch.
    let within = rng.below(2) == 0 && bend(y.axes, t) > 1.02 * bend(x.axes, s);
    let y = put(y, t, gap, if within { up } else { -up });
    [x, y]
}

/// The angle of `c` whose point is nearest `q`, of a scan narrowed.
fn nearest(c: &Curve3<f64>, q: Point3<f64>) -> f64 {
    let gap = |s: &f64| (c.eval(*s) - q).norm();
    let (mut about, mut width) = (0.0, TAU);
    for _ in 0..12 {
        about = (-100..=100)
            .map(|i| about + width * f64::from(i) / 200.0)
            .min_by(|s, t| gap(s).total_cmp(&gap(t)))
            .unwrap();
        width /= 40.0;
    }
    about
}

/// One curve's arc about a touch: where it parts before, the touch, and where
/// it parts after.
type Arc = [f64; 3];

/// A touch as it was read: each curve's arc.
#[derive(Debug)]
struct Said {
    arcs: [Arc; 2],
}

/// The touches of two conics at a scalar, each met over a whole turn about
/// where they touch, `swap` with the second asked first. `None` where the pair
/// is refused.
fn read<T: StoresFoot>(
    ovals: &[Oval; 2],
    lift: impl geom_core::lift::Lift<f64, T> + Copy,
    middle: &impl Fn(T) -> f64,
    band: Band,
    swap: bool,
) -> Option<Vec<Said>> {
    let round = (-0.5 * TAU, 0.5 * TAU);
    read_on(ovals, [round; 2], lift, middle, band, swap)
}

/// [`read`], each on the span that runs from the one angle to the other about
/// its place at the origin.
fn read_on<T: StoresFoot>(
    ovals: &[Oval; 2],
    runs: [(f64, f64); 2],
    lift: impl geom_core::lift::Lift<f64, T> + Copy,
    middle: &impl Fn(T) -> f64,
    band: Band,
    swap: bool,
) -> Option<Vec<Said>> {
    let curves = ovals.map(|o| o.curve());
    let sides = [0, 1].map(|i| {
        let (c, (from, to)) = (&curves[i], runs[i]);
        let at = nearest(c, Point3::new(0.0, 0.0, 0.0));
        let span = (T::from_f64(at + from), T::from_f64(at + to));
        (c.fixture_at(lift), span)
    });
    let [x, y] = sides.each_ref().map(|(c, run)| Span::new(c, *run));
    let met = if swap {
        meet(&y, &x, band)
    } else {
        meet(&x, &y, band)
    };
    let points = met.ok()?.points;
    let points: Vec<_> = points
        .into_iter()
        .map(|m| if swap { m.swapped() } else { m })
        .collect();
    let on = |i: usize, hit: Hit<T>| match hit {
        Hit::On { t, .. } => middle(t),
        Hit::End(_) => middle(sides[i].1.0),
    };
    let places: Vec<_> = points
        .iter()
        .map(|m| [on(0, m.on_a), on(1, m.on_b)])
        .collect();
    let touches = points.iter().enumerate().filter_map(|(i, m)| {
        let MeetingKind::Touch { parting } = m.kind else {
            return None;
        };
        let [(a0, b0), (a1, b1)] = parting.ends.map(|(a, b)| (middle(a), middle(b)));
        let (b0, b1) = if parting.alike() { (b0, b1) } else { (b1, b0) };
        let [s, t] = places[i];
        Some(Said {
            arcs: [[a0, s, a1], [b0, t, b1]],
        })
    });
    Some(touches.collect())
}

/// The runs from a touch at which a curve is looked at: close about it, and
/// evenly all the way round.
fn looks() -> impl Iterator<Item = f64> {
    let close = (0..600).map(|i| 1e-12 * 1e13_f64.powf(f64::from(i) / 600.0));
    let even = (1..600).map(|i| TAU * f64::from(i) / 600.0);
    let mut all: Vec<f64> = close.chain(even).filter(|r| *r < TAU).collect();
    all.sort_by(f64::total_cmp);
    all.into_iter()
}

/// What is wrong with one curve's arc about a touch, by each point's own
/// distance from the other: an end that stands too near or too far off, or
/// past a place where the arc had to end.
fn wrong(own: &Oval, other: &Oval, [lo, at, hi]: Arc, eps: f64) -> Vec<String> {
    let mut out = Vec::new();
    let c = own.curve();
    let off = |t: f64| other.distance(c.eval(t));
    let (escalate, clear) = (10.0 * eps, 20.0 * eps);
    if !(lo < at && at < hi && hi - lo <= TAU + 1e-9) {
        out.push("the touch is not within it, or it is past a turn".to_owned());
    }
    let size = own.axes.0 + other.axes.0;
    let near = |x: f64, y: f64| (x - y).abs() <= 1e-6 * y + 1e-14 * size;
    for (name, end, way) in [("before", lo, -1.0), ("after", hi, 1.0)] {
        let reach = (end - at) * way;
        let here = off(end);
        if here > clear && !near(here, clear) {
            out.push(format!("{name}: {:.4}ε off is too far", here / eps));
        }
        let parted = here > clear || near(here, clear);
        if !parted && here <= escalate {
            out.push(format!("{name}: {:.4}ε off is in the band", here / eps));
        }
        // Along the arc it is not clear before the end, and does not come back
        // into the band once out of it. An end short of clear comes back
        // before it is clear, and was the farthest off till then.
        let (mut left, mut most) = (false, 0.0_f64);
        for run in looks() {
            let there = off(at + way * run);
            if run > reach && (parted || (left && there <= escalate)) {
                break;
            }
            if there > clear && !near(there, clear) {
                out.push(format!("{name}: clear at a run of {run:e} of {reach:e}"));
                break;
            }
            if left && there <= 0.999 * escalate {
                out.push(format!("{name}: back in the band at {run:e} of {reach:e}"));
                break;
            }
            left |= there > 1.001 * escalate;
            most = most.max(there);
        }
        if !parted && here < 0.95 * most {
            out.push(format!("{name}: {:.4}ε of {:.4}ε", here / eps, most / eps));
        }
    }
    out
}

/// Each touch of two conics at `eps`, read by `read` in either order: what is
/// wrong with either curve's arc, and that both orders give the same two. How
/// many touches the first order gave.
fn judge(
    ovals: &[Oval; 2],
    eps: f64,
    read: &impl Fn(&[Oval; 2], Band, bool) -> Option<Vec<Said>>,
) -> usize {
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let said = [false, true].map(|swap| read(ovals, band, swap));
    for touch in said.iter().flatten().flatten() {
        for k in 0..2 {
            let (own, other) = (&ovals[k], &ovals[1 - k]);
            let what = wrong(own, other, touch.arcs[k], eps);
            assert!(
                what.is_empty(),
                "ε {eps:e}, curve {k}: {what:?}, {ovals:?}, {touch:?} ({})",
                fuzz::replay()
            );
        }
    }
    let touches = said[0].as_ref().map_or(0, Vec::len);
    let [Some(x), Some(y)] = &said else {
        return touches;
    };
    let ([x], [y]) = (&x[..], &y[..]) else {
        return touches;
    };
    for k in 0..2 {
        let c = ovals[k].curve();
        for i in [0, 2] {
            let [p, q, at] = [x.arcs[k][i], y.arcs[k][i], x.arcs[k][1]].map(|t| c.eval(t));
            assert!(
                (p - q).norm() < 1e-3 * ((p - at).norm() + eps),
                "ε {eps:e}, curve {k}: the two orders part, {ovals:?}, {x:?}, {y:?} ({})",
                fuzz::replay()
            );
        }
    }
    touches
}

/// [`read`] at `f64`.
fn plain(ovals: &[Oval; 2], band: Band, swap: bool) -> Option<Vec<Said>> {
    let same = geom_core::lift::Stated(|x: f64| x);
    read(ovals, same, &|t| t, band, swap)
}

/// **An arc ends as far off as its curve gets**, where that is less than
/// twice the escalation: a circle within one whose radius is short of that
/// ends at its far side. So does one that crosses the other by `0.8ε` where
/// they touch, its centre `1.01` of the escalation from the other's. Red, with
/// ends in the band, where the circle twice the escalation inside the other is
/// let have a negative radius, which squares into one that the curve meets.
#[test]
fn an_arc_ends_as_far_off_as_its_curve_gets() {
    for eps in [1e-6, 1e-9] {
        let e = 10.0 * eps;
        for left in [true, false] {
            let round = |r: f64, left| Oval {
                at: [-r, 0.0],
                along: [1.0, 0.0],
                axes: (r, r),
                left,
            };
            let within = [round(0.65 * e, left), round(1.7 * e, true)];
            assert_eq!(judge(&within, eps, &plain), 1);
            let mut past = [round(0.55 * e, left), round(1.48 * e, true)];
            past[0].at[0] = 0.8 * eps - 0.55 * e;
            assert!((past[0].at[0] - past[1].at[0] - 1.01 * e).abs() < 1e-3 * e);
            assert_eq!(judge(&past, eps, &plain), 1);
        }
    }
}

/// **An arc is named about its touch on a long span too**: an ellipse or a
/// circle, and a circle outside it or inside, each held on six radians of
/// itself that start, or stop, a quarter of a radian from the touch, on its own
/// turn and on others. Red, by the two circles, where an arc is left on the
/// turn that it was solved on.
#[test]
fn an_arc_by_the_end_of_a_long_span_is_about_its_touch() {
    let (eps, a) = (1e-9, 1.0_f64);
    let same = geom_core::lift::Stated(|x: f64| x);
    let near = [(-0.25, 5.75), (-5.75, 0.25)];
    let on = |(from, to): (f64, f64), turns: f64| (from + turns * TAU, to + turns * TAU);
    let places = [0.0, 0.1, 1.4, 3.0, 3.3, 5.0, 6.2_f64];
    let ovals = places
        .iter()
        .flat_map(|&at| [0.5, 1.0_f64].map(|b| (at, b)));
    for (i, (at, b)) in ovals.enumerate() {
        // The ellipse's place at `at` is the origin, its outward normal up.
        let (sin, cos) = at.sin_cos();
        let size = (cos / a).hypot(sin / b);
        let [u, v] = [sin / (b * size), cos / (a * size)];
        let long = Oval {
            at: [-(u * a * cos - v * b * sin), -(v * a * cos + u * b * sin)],
            along: [u, v],
            axes: (a, b),
            left: i % 4 < 2,
        };
        for r in [0.3, -0.1_f64] {
            let round = Oval {
                at: [0.0, r],
                along: [1.0, 0.0],
                axes: (r.abs(), r.abs()),
                left: true,
            };
            for (x, y, turns) in [(0, 0, 0.0), (0, 1, 1.0), (1, 0, -2.0), (1, 1, 0.0)] {
                let runs = [on(near[x], turns), on(near[y], -turns)];
                let read = |ovals: &_, band, swap| read_on(ovals, runs, same, &|t| t, band, swap);
                let touches = judge(&[long, round], eps, &read);
                assert_eq!(touches, 1, "at {at}, {r}, {runs:?}");
            }
        }
    }
}

/// **A circle that never leaves the band is no touch**: less than the
/// escalation across, whole, inside a round one or outside it. In one order the
/// pose refuses its far side, and in the other nothing is decided of the
/// meeting. Red where a circle's end is not proved.
#[test]
fn a_circle_within_the_band_is_no_touch() {
    let (eps, e) = (1e-9, 1e-8);
    let band = Band::new(eps, e).unwrap();
    for (r, far) in [(0.4 * e, 1.7 * e), (0.45 * e, -3.0 * e), (0.3 * e, -1.0)] {
        let [tiny, round] =
            [(r, r), (far.abs(), far)].map(|(r, at)| circle([-at, 0.0, 0.0], [0.0, 0.0, 1.0], r));
        let [tiny, round] = [&tiny, &round].map(|c| Span::new(c, (0.5, 0.5 + TAU)).endless());
        assert!(meet(&tiny, &round, band).is_err(), "{r:e}, {far:e}");
        let points = meet(&round, &tiny, band).unwrap().points;
        assert!(
            matches!(points[..], [m] if matches!(m.kind, MeetingKind::Undecided)),
            "{r:e}, {far:e}: {points:?}"
        );
    }
}

/// **An arc stops short of the pair's next meeting** though its curve has not
/// parted by twice the escalation there: a thin ellipse a few times the band
/// wide and a circle that it runs back through, after the touch and, in the
/// mirror, before it. Red where a rise between two strides is not looked into.
#[test]
fn an_arc_stops_short_of_the_next_meeting() {
    let thin = Oval {
        at: [0.004000788615081937, -0.0001245395876860228],
        along: [0.9997128554674102, -0.023962608647581353],
        axes: (0.004560989447822623, 5.972564343878138e-5),
        left: true,
    };
    let round = Oval {
        at: [0.0, -0.00017349825366048775],
        along: [0.999210728383408, -0.039723044741049554],
        axes: (0.00017349825366048775, 0.00017349825366048775),
        left: true,
    };
    let mirror = |o: Oval| Oval {
        at: [-o.at[0], o.at[1]],
        along: [o.along[0], -o.along[1]],
        ..o
    };
    for pair in [[thin, round], [thin, round].map(mirror)] {
        assert_eq!(judge(&pair, 1e-6, &plain), 1);
    }
}

/// **A return into the band ends the arc, though the curve gets clear after
/// it**: a needle `49ε` wide and nine millimetres long, and an ellipse of
/// thirteen micrometres that it touches and then meets again. Red where the
/// search runs on past the return: one arc is then seven times too long.
#[test]
fn a_return_into_the_band_ends_the_arc() {
    let needle = Oval {
        at: [-0.005299040654227438, -2.972001787943191e-8],
        along: [0.9999999999982632, 1.8638079379472418e-6],
        axes: (0.009192265940017093, 2.428482768011871e-8),
        left: true,
    };
    let small = Oval {
        at: [-2.687870413340129e-6, -1.401959522691814e-7],
        along: [0.9999974257928071, 0.002269010303870648],
        axes: (1.2851181066171884e-5, 1.3631695679025547e-7),
        left: true,
    };
    assert_eq!(judge(&[needle, small], 1e-9, &plain), 1);
}

/// **A touch that the pose finds twice is one**: an ellipse's far flank, or
/// what its thin tip reads as a root, lies within the stretch of the band that
/// the touch is of. The arc runs on past it. A needle `23ε` wide by a circle,
/// and one `43ε` wide whose tip is in a small ellipse's. Red where a candidate
/// that the curve has not left the band before ends the arc. The last needle is
/// `6ε` wide and is read from its far flank first, which proves no arc: red
/// where that one stands for the touch.
#[test]
fn a_touch_found_twice_ends_no_arc() {
    let oval = |at, along, axes, left| Oval {
        at,
        along,
        axes,
        left,
    };
    let round = |r: f64, at, left| oval(at, [1.0, 0.0], (r, r), left);
    let eps = 1e-9;
    // The needle's point at its angle, its outward normal up, on the circle.
    let (a, b, r) = (1.4092e8 * eps, 22.83 * eps, 5484.0 * eps);
    let (sin, cos) = (-0.01122_f64).sin_cos();
    let size = (cos / a).hypot(sin / b);
    let (nx, ny) = (cos / (a * size), sin / (b * size));
    let along = [ny, nx];
    let needle = oval(
        [
            -(along[0] * a * cos - along[1] * b * sin),
            -(along[1] * a * cos + along[0] * b * sin),
        ],
        along,
        (a, b),
        true,
    );
    let pairs = [
        ([needle, round(r, [0.0, r], true)], eps),
        (
            [
                oval(
                    [5.347103132974404e-14, -0.004329019717684404],
                    [1.2351764330517315e-11, -1.0],
                    (0.004329019717684404, 4.292115683918612e-8),
                    false,
                ),
                oval(
                    [0.0, 4.0164306326096056e-7],
                    [0.0, -1.0],
                    (4.0164306326096056e-7, 6.356527681254389e-8),
                    false,
                ),
            ],
            eps,
        ),
        (
            [
                oval(
                    [-0.00020585319415332906, -7.400211552681511e-10],
                    [0.9999999999935387, 3.5947996621078266e-6],
                    (0.00020585599853066385, 3.862726970059567e-12),
                    false,
                ),
                round(1.625335293328e-10, [0.0, -1.625335293328e-10], false),
            ],
            1.37e-12,
        ),
    ];
    for (pair, eps) in pairs {
        assert!(judge(&pair, eps, &plain) > 0, "{pair:?}");
    }
}

/// **An arc is no longer than its curve needs**: a metre's ellipse parts from
/// a circle of four times the escalation at twice the escalation, by its
/// point's own distance. Red where the distance is bounded by the level's
/// first order alone, which is two thirds of it out there.
#[test]
fn an_arc_ends_as_soon_as_its_curve_is_clear() {
    let eps = 1e-9;
    let long = Oval {
        at: [-2.0, 0.0],
        along: [1.0, 0.0],
        axes: (2.0, 1.0),
        left: true,
    };
    let r = 40.0 * eps;
    let small = Oval {
        at: [r, 0.0],
        along: [1.0, 0.0],
        axes: (r, r),
        left: true,
    };
    let pair = [long, small];
    assert_eq!(judge(&pair, eps, &plain), 1);
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let said = plain(&pair, band, false).unwrap();
    let [lo, _, hi] = said[0].arcs[0];
    for end in [lo, hi] {
        let off = small.distance(long.curve().eval(end)) / (20.0 * eps);
        assert!(
            (0.999_999..1.000_001).contains(&off),
            "{off} of twice the escalation"
        );
    }
}

/// **Each end of a touch's arc stands where its own curve has parted**: twice
/// the escalation off the other, or as far as it gets, by each point's own
/// distance; with the touch between the two, no other meeting, and no place
/// left out that is on the other curve. Either order gives the same two arcs.
/// Red where either curve's ends are the feet of the other's.
#[test]
fn each_conics_arc_ends_where_it_has_parted() {
    for eps in [1e-6, 1e-9, 1.37e-12] {
        let mut rng = fuzz::start("conics_parted");
        for _ in 0..fuzz::scaled(60) {
            judge(&draw(&mut rng, eps), eps, &plain);
        }
    }
}

/// **The same at `Interval`**, where the ends are searched for as places.
#[test]
fn each_conics_arc_ends_where_it_has_parted_over_enclosures() {
    let enclosed = |ovals: &[Oval; 2], band: Band, swap: bool| {
        let lift = geom_core::lift::Stated(Interval::from_f64);
        let middle = |t| geom_core::SpanLocate::middle(t).unwrap();
        read(ovals, lift, &middle, band, swap)
    };
    let (eps, mut rng) = (1e-9, fuzz::start("conics_parted_enclosed"));
    for _ in 0..fuzz::scaled(25) {
        judge(&draw(&mut rng, eps), eps, &enclosed);
    }
}

/// **A needle's box keeps its touch**: two needles a few zeros wide, their
/// centres and semi-axes known to a few hundredths of the zero, each beside
/// another ellipse. Red where the search reads the middle of the level's
/// enclosure, which by a needle's tip is no member's level, or an end is
/// proved by the level alone.
#[test]
fn a_needles_box_keeps_its_touch() {
    let eps = 1e-9;
    let oval = |at, along, axes, left| Oval {
        at,
        along,
        axes,
        left,
    };
    let pairs = [
        (
            [
                oval(
                    [5.643989948025221e-10, -0.1627211403625132],
                    [3.4685044213993596e-9, -1.0],
                    (0.1627211403625132, 5.745298246388326e-9),
                    false,
                ),
                oval(
                    [-4.7944137973647224e-5, 0.0007838288375479998],
                    [-0.9825021947940865, 0.1862510059699087],
                    (0.0009014584246219156, 0.0007792709629105243),
                    false,
                ),
            ],
            0.002,
        ),
        (
            [
                oval(
                    [1.891714025277636e-8, -0.7976860244993415],
                    [2.371502028589442e-8, -0.9999999999999998],
                    (0.7976860244993417, 4.119261231282781e-9),
                    false,
                ),
                oval(
                    [-2.4905324942289094e-9, 0.000546520961145501],
                    [-4.565369461794578e-6, 0.9999999999895787],
                    (0.0005465213674705113, 2.3311383117282783e-5),
                    true,
                ),
            ],
            0.016,
        ),
    ];
    let band = Band::new(eps, 10.0 * eps).unwrap();
    for (ovals, wide) in pairs {
        let sized: Vec<f64> = (ovals.iter())
            .flat_map(|o| [o.at[0], o.at[1], o.axes.0, o.axes.1])
            .collect();
        let lift = geom_core::lift::Stated(|x: f64| {
            if sized.contains(&x) {
                Interval::from_bounds(x - wide * eps, x + wide * eps)
            } else {
                Interval::from_f64(x)
            }
        });
        let middle = |t| geom_core::SpanLocate::middle(t).unwrap();
        let said = read(&ovals, lift, &middle, band, false).unwrap();
        assert_eq!(said.len(), 1, "{ovals:?}");
    }
}
