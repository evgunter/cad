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

/// A line's or a circle's run out of the origin, in the plane through the
/// x axis that stands `lean` off `z = 0`: the x axis turned by `turn` there.
fn leaning(lean: f64, turn: f64, bend: Option<f64>, length: f64) -> Edge {
    let up = Vec3::new(0.0, lean.cos(), lean.sin());
    let along = Vec3::unit_x() * turn.cos() + up * turn.sin();
    let left = up * turn.cos() - Vec3::unit_x() * turn.sin();
    let (carrier, end) = match bend {
        None => (
            Curve3::line(Point3::origin(), UnitVec3::squared(along)),
            length,
        ),
        Some(r) => (
            Curve3::circle(
                Point3::origin() + left * r,
                along.cross(left),
                Size::fixture(r),
                -left,
            ),
            length / r,
        ),
    };
    EdgeRun {
        carrier,
        params: (0.0, end),
        from: SpanEnd::Start,
    }
}

fn flat(
    first: &Edge,
    second: &Edge,
) -> Result<geom_brep::claim::edge::EdgeSide<f64>, EdgeSideRefusal> {
    let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let surface = Surface::Plane { frame };
    let face = FaceAt {
        surface: &surface,
        normal: Vec3::unit_z(),
    };
    geom_brep::claim::edge::edge_side(first, second, face, Band::new(1e-9, 1e-8).unwrap())
}

/// **Two edges of one steep plane are beside each other, and not over**: in
/// a plane 70° off the face, a line that leaves a circle by 0.2 radians
/// stands to its left by a third of what it stands off it.
#[test]
fn an_edge_beside_another_up_a_steep_plane_is_not_over_it() {
    use geom_brep::claim::edge::EdgeSide;
    for lean in [65.0_f64, 70.0, 80.0, 85.0] {
        let lean = lean.to_radians();
        for turn in [0.2, -0.2] {
            let line = leaning(lean, turn, None, 0.5);
            let circle = leaning(lean, 0.0, Some(3.0), 1.0);
            for (a, b) in [(&line, &circle), (&circle, &line)] {
                let read = flat(a, b);
                assert!(
                    !matches!(read, Ok(EdgeSide::Over(_) | EdgeSide::Together(_))),
                    "{read:?}"
                );
            }
        }
    }
}

/// **A side answered is the side of the other edge's tangent line the
/// point stands on seen along the normal**, for a line that climbs off the
/// face against a circle in a plane that leans under it.
#[test]
fn an_edge_that_climbs_is_never_answered_on_its_other_side() {
    use geom_brep::claim::edge::EdgeSide;
    use geom_core::NonzeroSign;
    let mut run = fuzz::start("review_a_climbs");
    let (mut wrong, mut read) = (Vec::new(), [0; 3]);
    for _ in 0..fuzz::scaled(3000) {
        let lean = run.range(-1.5, 1.5);
        let circle = leaning(lean, 0.0, Some(run.log_uniform(0.5, 50.0)), 1.0);
        // Up a plane of its own, about the same tangent.
        let line = leaning(run.range(0.0, PI), run.range(0.02, 1.0), None, 0.3);
        for (a, b, unit) in [(&line, &circle, 1.0), (&circle, &line, -1.0)] {
            match flat(a, b) {
                Ok(EdgeSide::Clear(clear)) => {
                    // The known point beside its foot, by a dense sample.
                    let q = clear.known().point().point();
                    let on_line =
                        (q - Point3::origin()).cross(line.carrier.deriv(0.0)).norm() < 1e-9;
                    let other = if on_line { &circle } else { &line };
                    let m = 20_000;
                    let at = |k: usize| other.params.1 * k as f64 / m as f64;
                    let gap = |k: &usize| (other.carrier.eval(at(*k)) - q).norm();
                    let k = (0..=m).min_by(|a, b| gap(a).total_cmp(&gap(b))).unwrap();
                    let heading = other.carrier.deriv(at(k)).normalize();
                    let beside = (q - other.carrier.eval(at(k))).dot(Vec3::unit_z().cross(heading));
                    let left = if on_line { beside } else { -beside } * unit;
                    let side = clear.side() == NonzeroSign::Positive;
                    read[0] += 1;
                    if left.abs() > 1e-6 && side != (left > 0.0) {
                        wrong.push(format!("{side} but {left:e}: {line:?} {circle:?}"));
                    }
                }
                Ok(EdgeSide::Over(_)) => read[1] += 1,
                _ => read[2] += 1,
            }
        }
    }
    eprintln!("clear, over, neither: {read:?}");
    assert!(
        wrong.is_empty(),
        "{} wrong\n{}\n{}",
        wrong.len(),
        wrong[..wrong.len().min(4)].join("\n"),
        fuzz::replay()
    );
}

/// The edge a plane through the seat, holding the direction at `tilt` and
/// leaning `lean` off the normal, cuts from the unit sphere or the unit
/// cylinder that touches the seat's tangent plane from below; `None` for a
/// cut of the cylinder that runs along its axis but for the ruling itself.
fn cut_edge(ball: bool, seat: &Seat, tilt: f64, lean: f64, sweep: f64) -> Option<Edge> {
    let [x, y, n] = seat.e;
    let along = seat.dir(tilt);
    let side = seat.dir(tilt + PI / 2.0);
    // Down from the seat, in the cutting plane.
    let down = side * lean.sin() - n * lean.cos();
    let run = |carrier, end| EdgeRun {
        carrier,
        params: (0.0, end),
        from: SpanEnd::Start,
    };
    if ball {
        let r = lean.cos();
        let c = Curve3::circle(
            seat.at + down * r,
            along.cross(down),
            Size::fixture(r),
            -down,
        );
        return Some(run(c, sweep));
    }
    // The cylinder's axis is along `x`, a unit under the seat.
    if tilt.sin().abs() < 1e-12 {
        return Some(run(Curve3::line(seat.at, UnitVec3::squared(along)), sweep));
    }
    let m = along.cross(down).normalize();
    let (major, squeeze) = (x - m * m.dot(x), m.dot(x).abs());
    if squeeze < 0.2 || major.norm() < 0.05 {
        return None;
    }
    // The cut's centre is where its plane meets the axis.
    let c = seat.at - n - x * ((seat.at - n - seat.at).dot(m) / x.dot(m));
    let major = major.normalize();
    let conic = geom::Ellipse::new(
        geom::Frame::new(c, m, major),
        Size::fixture(1.0 / squeeze),
        Size::fixture(1.0),
    );
    let d = seat.at - c;
    let t0 = d.dot(m.cross(major)).atan2(d.dot(major) * squeeze);
    // Forward where the edge leaves along `along`.
    let carrier = Curve3::Ellipse(conic);
    let ahead = carrier.deriv(t0).dot(along) > 0.0;
    let _ = y;
    Some(EdgeRun {
        carrier,
        params: if ahead {
            (t0, t0 + sweep)
        } else {
            (t0 - sweep, t0)
        },
        from: if ahead { SpanEnd::Start } else { SpanEnd::Stop },
    })
}

/// `corner_holds` at `Interval`, on the same data.
fn boxed(
    edges: [&Edge; 3],
    surface: &Surface<f64>,
    n: Vec3<f64>,
    band: Band,
) -> Result<Holds, EdgeSideRefusal> {
    use geom_core::{Interval, Real as _};
    let stated = || geom_core::lift::Stated(Interval::from_f64);
    let lift = |e: &Edge| EdgeRun {
        carrier: e.carrier.fixture_at(stated()),
        params: (
            Interval::from_f64(e.params.0),
            Interval::from_f64(e.params.1),
        ),
        from: e.from,
    };
    let [first, edge, second] = edges.map(lift);
    let surface = surface.fixture_at(stated());
    let face = FaceAt {
        surface: &surface,
        normal: n.map(Interval::from_f64),
    };
    corner_holds(&edge, [&first, &second], face, band)
}

/// **Corners of a ball's and a shaft's face**, their edges the cuts of
/// planes through the point, against the cuts' own order seen along the
/// normal; and at `Interval` no answer but the one at `f64`.
#[test]
fn corners_of_a_curved_face_from_any_seat() {
    let mut run = fuzz::start("review_a_curved");
    let mut wrong = Vec::new();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for zero in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(zero, 10.0 * zero).unwrap();
        for case in 0..fuzz::scaled(150) {
            let ball = run.below(2) == 0;
            let seat = seat(&mut run, 2.0);
            let [x, _, n] = seat.e;
            let base = [0.0, PI / 2.0, run.range(-PI, PI)][run.below(3)];
            let mut one = |from: f64| {
                let spread = match run.below(4) {
                    0 => 0.0,
                    1 => run.range(-PI, PI),
                    _ => run.log_uniform(1e-10, 0.5) * if run.below(2) == 0 { 1.0 } else { -1.0 },
                };
                let far = [0.0, PI][usize::from(run.below(4) == 0)];
                let lean = run.range(-1.2, 1.2);
                cut_edge(
                    ball,
                    &seat,
                    from + far + spread,
                    lean,
                    run.log_uniform(0.05, 2.5),
                )
            };
            let (Some(first), Some(edge), Some(second)) = (one(base), one(base), one(base)) else {
                continue;
            };
            let tol = geom_core::Tol::witness();
            let frame = geom::Frame::new(seat.at - n, x, n);
            let radius = geom::Radius::fixture(1.0, tol);
            let surface = if ball {
                Surface::Sphere { frame, radius }
            } else {
                Surface::Cylinder { frame, radius }
            };
            let face = FaceAt {
                surface: &surface,
                normal: n,
            };
            let answer = corner_holds(&edge, [&first, &second], face, band);
            let there = boxed([&first, &edge, &second], &surface, n, band);
            match (&answer, &there) {
                (Ok(a), Ok(b)) if a != b => {
                    wrong.push(format!("case {case}: {a:?} at f64, {b:?} at Interval"))
                }
                (_, Ok(_)) => {
                    *tally
                        .entry(format!("{zero:e} Interval answers"))
                        .or_default() += 1
                }
                (Ok(_), Err(why)) => {
                    *tally
                        .entry(format!("{zero:e} Interval alone refuses {}", name(why)))
                        .or_default() += 1;
                }
                _ => {}
            }
            let inside = match answer {
                Ok(Holds::In) => true,
                Ok(Holds::Out) => false,
                Ok(other) => {
                    *tally.entry(format!("{zero:e} {other:?}")).or_default() += 1;
                    continue;
                }
                Err(why) => {
                    *tally
                        .entry(format!("{zero:e} refused {}", name(&why)))
                        .or_default() += 1;
                    continue;
                }
            };
            let verdict = match truth([&first, &edge, &second], &seat, 1.2 * zero) {
                None => "no order",
                Some((f, _)) if f == inside => "right",
                Some(_) => "WRONG",
            };
            if verdict == "WRONG" {
                wrong.push(format!("case {case} at {zero:e} ball {ball}: {inside}\n  {first:?}\n  {edge:?}\n  {second:?}"));
            }
            *tally.entry(format!("{zero:e} {verdict}")).or_default() += 1;
        }
    }
    eprintln!("{tally:#?}");
    assert!(
        wrong.is_empty(),
        "{} wrong\n{}\n{}",
        wrong.len(),
        wrong[..wrong.len().min(4)].join("\n"),
        fuzz::replay()
    );
}

/// **Two oblique cuts of a shaft a hair off tangent**, neither steep:
/// what the pair answers, by the angle they leave at. Red at `9081f867`:
/// where the two cross just past the point, half of them refuse `Budget`,
/// however little, or however far past the band, they stand.
#[test]
fn two_cuts_of_a_shaft_a_hair_off_tangent_read_their_side() {
    let seat = Seat {
        at: Point3::new(0.0, 0.0, 1.0),
        e: [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()],
    };
    let tol = geom_core::Tol::witness();
    let frame = geom::Frame::new(Point3::origin(), Vec3::unit_x(), Vec3::unit_z());
    let surface = Surface::Cylinder {
        frame,
        radius: geom::Radius::fixture(1.0, tol),
    };
    let face = FaceAt {
        surface: &surface,
        normal: Vec3::unit_z(),
    };
    let mut spent = Vec::new();
    for zero in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(zero, 10.0 * zero).unwrap();
        for off in [
            0.0, 1e-15, 1e-13, 1e-12, 1e-11, 1e-10, 1e-9, 1e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2,
        ] {
            let mut tally: BTreeMap<String, usize> = BTreeMap::new();
            for tilt in [0.5, 1.0, PI / 2.0] {
                for a in [-50.0_f64, -20.0, 10.0, 40.0] {
                    for b in [-35.0_f64, 0.0, 25.0, 55.0] {
                        for sign in [1.0, -1.0] {
                            let cut =
                                |t, lean: f64| cut_edge(false, &seat, t, lean.to_radians(), 1.0);
                            let (Some(x), Some(y)) = (cut(tilt, a), cut(tilt + sign * off, b))
                            else {
                                continue;
                            };
                            // The most they stand the wrong way before the bends win.
                            let bends = (a.to_radians().tan() - b.to_radians().tan()).abs()
                                * tilt.sin().powi(2);
                            let dip = off * off / (2.0 * bends);
                            let kind = if dip <= 0.5 * zero {
                                "under half a zero"
                            } else if dip > 20.0 * zero {
                                "past the band"
                            } else {
                                "about the band"
                            };
                            let read = match geom_brep::claim::edge::edge_side(&x, &y, face, band) {
                                Ok(_) => "read".to_string(),
                                Err(why) => name(&why),
                            };
                            *tally.entry(format!("{kind}: {read}")).or_default() += 1;
                        }
                    }
                }
            }
            if tally
                .keys()
                .any(|k| k.ends_with("Budget") && !k.starts_with("about"))
            {
                spent.push(format!("{zero:e} off {off:e} {tally:?}"));
            }
        }
    }
    assert!(spent.is_empty(), "{}", spent.join("\n"));
}
