//! **The corner reading against a dense oracle, from any seat**: lines,
//! arcs up to whole circles, ellipses left at any point of theirs, and
//! splines with inflections, stored either way, at any scale, in any plane
//! of space, about either normal and in any band.
//!
//! The oracle is the edges' own order round the point, read at every
//! distance out to the first of the three to turn back. An answer is wrong
//! where the edges stand in the other order at the first distance where
//! all three are apart by more than the band's zero.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

use geom::{Curve3, Surface};
use geom_brep::claim::corner::{Holds, corner_holds};
use geom_brep::claim::edge::{EdgeRun, EdgeSideRefusal, FaceAt, Unread};
use geom_brep::curve_pair::SpanEnd;
use geom_core::{Band, Point3, Size, UnitVec3, Vec3};
use test_utils::fuzz;

type Edge = EdgeRun<f64>;

/// Where a corner sits: its point, two directions of its face and the
/// face's normal.
#[derive(Clone, Copy, Debug)]
struct Seat {
    at: Point3<f64>,
    e: [Vec3<f64>; 3],
}

impl Seat {
    fn dir(&self, a: f64) -> Vec3<f64> {
        self.e[0] * a.cos() + self.e[1] * a.sin()
    }
    fn point(&self, x: f64, y: f64) -> Point3<f64> {
        self.at + self.e[0] * x + self.e[1] * y
    }
    /// The polar angle and distance of `q` about the seat.
    fn polar(&self, q: Point3<f64>) -> (f64, f64) {
        let d = q - self.at;
        let (x, y) = (d.dot(self.e[0]), d.dot(self.e[1]));
        (y.atan2(x), x.hypot(y))
    }
}

fn seat(run: &mut fuzz::Rng, far: f64) -> Seat {
    let mut v = |s: f64| Vec3::new(run.range(-s, s), run.range(-s, s), run.range(-s, s));
    let n = (v(1.0) + Vec3::new(0.0, 0.0, 0.01)).normalize();
    let x = n.cross(v(1.0)).normalize();
    Seat {
        at: Point3::origin() + v(far),
        e: [x, n.cross(x), n],
    }
}

/// An edge out of the seat along `tilt`, of size about `s`.
fn any_edge(run: &mut fuzz::Rng, seat: &Seat, tilt: f64, s: f64) -> Edge {
    let ahead = seat.dir(tilt);
    let left = seat.dir(tilt + PI / 2.0);
    let sign = if run.below(2) == 0 { 1.0 } else { -1.0 };
    let (carrier, params) = match run.below(5) {
        0 => (
            Curve3::line(seat.at, UnitVec3::squared(ahead)),
            (0.0, s * run.log_uniform(0.05, 2.0)),
        ),
        1 => {
            let r = s * run.log_uniform(0.2, 5.0);
            let sweep = match run.below(4) {
                0 => TAU,
                1 => TAU * 0.9999,
                2 => run.range(PI, TAU),
                _ => run.log_uniform(0.05, PI),
            };
            let c = Curve3::circle(
                seat.at + left * (sign * r),
                seat.e[2] * sign,
                Size::fixture(r),
                left * -sign,
            );
            (c, (0.0, sweep))
        }
        2 => {
            // An ellipse left at any angle of its own, turned so that it
            // leaves along `tilt`.
            let (a, b) = (s * run.log_uniform(0.3, 3.0), s * run.log_uniform(0.3, 3.0));
            let t0 = run.range(0.0, TAU);
            let (px, py) = (a * t0.cos(), b * t0.sin());
            let (dx, dy) = (-a * t0.sin(), b * t0.cos());
            let own = dy.atan2(dx);
            let x = (seat.dir(tilt - own), seat.dir(tilt - own + PI / 2.0));
            let (x, axis, py) = if sign > 0.0 {
                (x, seat.e[2], py)
            } else {
                // Mirrored in its heading.
                (
                    (seat.dir(tilt + own), -seat.dir(tilt + own + PI / 2.0)),
                    -seat.e[2],
                    py,
                )
            };
            let c = seat.at - x.0 * px - x.1 * py;
            let conic = geom::Ellipse::new(
                geom::Frame::new(c, axis, x.0),
                Size::fixture(a),
                Size::fixture(b),
            );
            (
                Curve3::Ellipse(conic),
                (t0, t0 + run.log_uniform(0.05, 0.999 * TAU)),
            )
        }
        kind => {
            // A spline of three to five control points, bending either way.
            let n = 3 + run.below(3);
            let len = s * run.log_uniform(0.1, 2.0);
            let step = len / (n - 1) as f64;
            let points: Vec<_> = (0..n)
                .map(|k| {
                    let y = match k {
                        0 | 1 => 0.0,
                        _ => len * run.range(-0.5, 0.5),
                    };
                    let (x, y) = (step * k as f64, y);
                    seat.at + ahead * x + left * y
                })
                .collect();
            let weights: Vec<f64> = (0..n)
                .map(|_| if kind == 4 { run.range(0.5, 2.0) } else { 1.0 })
                .collect();
            let knots = [vec![0.0; n], vec![1.0; n]].concat();
            let knots = geom_core::spline::KnotVector::clamped(knots, n - 1).unwrap();
            let net = geom::NurbsCurve3::new(knots, points, weights).unwrap();
            (Curve3::Nurbs(Arc::new(net)), (0.0, 1.0))
        }
    };
    EdgeRun {
        carrier,
        params,
        from: SpanEnd::Start,
    }
}

/// The same edge stored the other way round, where its kind can be.
fn turned_round(e: &Edge) -> Edge {
    let (a, b) = e.params;
    match &e.carrier {
        Curve3::Nurbs(net) => {
            let mut points = net.control().to_vec();
            let mut weights = net.weights().to_vec();
            points.reverse();
            weights.reverse();
            let n = points.len();
            let knots = [vec![0.0; n], vec![1.0; n]].concat();
            let knots = geom_core::spline::KnotVector::clamped(knots, n - 1).unwrap();
            let net = geom::NurbsCurve3::new(knots, points, weights).unwrap();
            EdgeRun {
                carrier: Curve3::Nurbs(Arc::new(net)),
                params: (0.0, 1.0),
                from: SpanEnd::Stop,
            }
        }
        _ => {
            let c = &e.carrier;
            if let Some(line) = c.as_line() {
                let d = c.deriv(0.0).normalize();
                let _ = line;
                EdgeRun {
                    carrier: Curve3::line(c.eval(0.0), UnitVec3::squared(-d)),
                    params: (-b, -a),
                    from: SpanEnd::Stop,
                }
            } else {
                e.clone()
            }
        }
    }
}

/// The edge as `(angle, distance)` samples out to where it first turns back
/// toward the point, close together near the point.
struct Fan<'a> {
    edge: &'a Edge,
    seat: &'a Seat,
    /// The shares of the span sampled, and the distance at each.
    share: Vec<f64>,
    r: Vec<f64>,
}

fn at_share(e: &Edge, share: f64) -> Point3<f64> {
    let (near, far) = match e.from {
        SpanEnd::Start => e.params,
        SpanEnd::Stop => (e.params.1, e.params.0),
    };
    e.carrier.eval(near + (far - near) * share)
}

fn fan<'a>(edge: &'a Edge, seat: &'a Seat) -> Fan<'a> {
    let n = 1500;
    let (mut r, mut shares) = (Vec::new(), Vec::new());
    for k in 0..=n {
        let share = 10.0_f64.powf(-9.0 * (1.0 - f64::from(k) / f64::from(n)));
        let (_, dist) = seat.polar(at_share(edge, share));
        if r.last().is_some_and(|&last| dist <= last) {
            // The point's own rounding, that near it.
            if share < 1e-6 {
                continue;
            }
            break;
        }
        r.push(dist);
        shares.push(share);
    }
    Fan {
        edge,
        seat,
        share: shares,
        r,
    }
}

fn wrap(x: f64) -> f64 {
    (x + 7.0 * PI).rem_euclid(TAU) - PI
}

impl Fan<'_> {
    fn reach(&self) -> f64 {
        *self.r.last().unwrap()
    }
    /// The edge's angle at the distance `r`, by bisection.
    fn at(&self, r: f64) -> f64 {
        let k = self
            .r
            .partition_point(|&x| x < r)
            .clamp(1, self.r.len() - 1);
        let (mut lo, mut hi) = (self.share[k - 1], self.share[k]);
        for _ in 0..50 {
            let mid = f64::midpoint(lo, hi);
            if self.seat.polar(at_share(self.edge, mid)).1 < r {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        self.seat.polar(at_share(self.edge, lo)).0
    }
}

/// `(first order, whether every order further out is the same)`.
fn truth(edges: [&Edge; 3], seat: &Seat, apart: f64) -> Option<(bool, bool)> {
    let fans = edges.map(|e| fan(e, seat));
    let out = fans.iter().map(Fan::reach).fold(f64::INFINITY, f64::min);
    let from = fans.iter().map(|f| f.r[0]).fold(0.0, f64::max);
    let mut first = None;
    let mut same = true;
    let n = 300;
    for k in 0..=n {
        let r = from * (out / from).powf(f64::from(k) / f64::from(n));
        let [a, d, b] = [&fans[0], &fans[1], &fans[2]].map(|f| f.at(r));
        let gaps = [wrap(d - a), wrap(b - d), wrap(a - b)];
        // The rounding of a point a hundred metres out, beside the band.
        if gaps.iter().any(|g| g.abs() * r < apart + 2e-13) {
            continue;
        }
        let inside = (d - a).rem_euclid(TAU) < (b - a).rem_euclid(TAU);
        match first {
            None => first = Some(inside),
            Some(f) => same &= f == inside,
        }
    }
    first.map(|f| (f, same))
}

fn name(why: &EdgeSideRefusal) -> String {
    match why {
        EdgeSideRefusal::InBand(x) => format!("InBand {:?}", x.predicate),
        EdgeSideRefusal::Unread(Unread::Crossings(_)) => "Crossings".into(),
        EdgeSideRefusal::Unread(w) => format!("{w:?}"),
    }
}

fn search(label: &str, zero: f64, cases: usize) {
    let mut run = fuzz::start(label);
    let band = Band::new(zero, 10.0 * zero).unwrap();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut wrong = Vec::new();
    let mut slowest = (std::time::Duration::ZERO, String::new());
    for case in 0..fuzz::scaled(cases) {
        let far = [0.0, 1.0, 10.0][run.below(3)];
        let seat = seat(&mut run, far);
        let s = run.log_uniform(1e-3, 1e2);
        let base = run.range(-PI, PI);
        let tilts = {
            let mut near = || {
                let to = [0.0, 0.0, 60.0, -60.0, 120.0, -120.0, 180.0][run.below(7)];
                let by = match run.below(4) {
                    0 => 0.0,
                    _ => run.log_uniform(1e-12, 1.0) * if run.below(2) == 0 { 1.0 } else { -1.0 },
                };
                f64::to_radians(to) + by
            };
            let (x, y) = (near(), near());
            [base, base + x, base + y]
        };
        let [mut first, mut edge, mut second] = tilts.map(|t| any_edge(&mut run, &seat, t, s));
        for e in [&mut first, &mut edge, &mut second] {
            if run.below(3) == 0 {
                *e = turned_round(e);
            }
        }
        let surface = Surface::Plane {
            frame: geom::Frame::new(seat.point(0.3 * s, -0.2 * s), seat.e[2], seat.e[0]),
        };
        let up = run.below(2) == 0;
        let face = FaceAt {
            surface: &surface,
            normal: if up { seat.e[2] } else { -seat.e[2] },
        };
        let clock = std::time::Instant::now();
        let answer = corner_holds(&edge, [&first, &second], face, band);
        let took = clock.elapsed();
        if took > slowest.0 {
            slowest = (
                took,
                format!("{edge:?} in {first:?} to {second:?}: {answer:?}"),
            );
        }
        let key = match &answer {
            Ok(h) => format!("{h:?}"),
            Err(why) => format!("refused {}", name(why)),
        };
        let inside = match answer {
            Ok(Holds::In) => up,
            Ok(Holds::Out) => !up,
            _ => {
                *tally.entry(key).or_default() += 1;
                continue;
            }
        };
        let verdict = match truth([&first, &edge, &second], &seat, 1.2 * zero) {
            None => "no order",
            Some((f, _)) if f == inside => "right",
            Some((_, false)) => "crossing",
            Some(_) => "WRONG",
        };
        if verdict == "WRONG" || verdict == "crossing" {
            for m in [2.0, 3.0, 5.0, 8.0, 12.0, 20.0, 100.0] {
                eprintln!(
                    "  case {case}: apart by {m} zeros: {:?}",
                    truth([&first, &edge, &second], &seat, m * zero)
                );
            }
            eprintln!(
                "  pairs {:?}",
                [(&edge, &first), (&second, &edge), (&first, &second)].map(|(a, b)| {
                    format!("{:?}", geom_brep::claim::edge::edge_side(a, b, face, band))
                        .chars()
                        .take(140)
                        .collect::<String>()
                })
            );
            wrong.push(format!(
                "case {case} {verdict} {key} s {s:e} tilts {:?}\n  first {first:?}\n  edge {edge:?}\n  second {second:?}",
                [tilts[1] - tilts[0], tilts[2] - tilts[0]]
            ));
        }
        *tally.entry(format!("{key}: {verdict}")).or_default() += 1;
    }
    eprintln!("{label} at {zero:e}: {tally:#?}\nslowest {slowest:?}");
    assert!(
        wrong.is_empty(),
        "{} wrong\n{}\n{}",
        wrong.len(),
        wrong[..wrong.len().min(6)].join("\n"),
        fuzz::replay()
    );
}

#[test]
fn corners_from_any_seat_at_the_witness_band() {
    search("review_a_corner_1e9", 1e-9, 400);
}

#[test]
fn corners_from_any_seat_at_a_micron() {
    search("review_a_corner_1e6", 1e-6, 400);
}

#[test]
fn corners_from_any_seat_at_a_picometre() {
    search("review_a_corner_1e12", 1e-12, 400);
}
