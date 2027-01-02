//! The reading from any seat: poses built against each of its claims, and
//! searches over edges in any plane, stored either way, closed ones among
//! them.

use super::*;

/// The least distance from `q` to a point of the edge itself, by a dense
/// sample refined about its best.
fn to_edge(q: Point3<f64>, e: &Edge) -> f64 {
    let gap = |t: f64| (e.carrier.eval(t) - q).norm();
    let (a, b) = e.params;
    let n = 4000;
    let at = |k: usize| a + (b - a) * (k as f64) / (n as f64);
    let mut near: Vec<(f64, usize)> = (0..=n).map(|k| (gap(at(k)), k)).collect();
    near.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut best = near[0].0;
    for &(_, k) in near.iter().take(6) {
        let (mut lo, mut hi) = (at(k.saturating_sub(1)), at((k + 1).min(n)));
        for _ in 0..80 {
            let third = (hi - lo) / 3.0;
            if gap(lo + third) < gap(hi - third) {
                hi -= third;
            } else {
                lo += third;
            }
        }
        best = best.min(gap(lo));
    }
    best
}

/// The bilinear patch on four corners, `(u, v)` over the unit square, `v`
/// the faster.
pub(super) fn ruled(corners: [Point3<f64>; 4]) -> Surface<f64> {
    let knots = || geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let net = geom::NurbsSurface::new(knots(), knots(), corners.to_vec(), vec![1.0; 4]);
    Surface::Nurbs(Arc::new(net.unwrap()))
}

/// The farthest a point of `e`, over `run`, stands from `other`.
fn farthest(e: &Edge, run: (f64, f64), other: &Edge) -> f64 {
    (0..=200)
        .map(|k| run.0 + (run.1 - run.0) * f64::from(k) / 200.0)
        .map(|t| to_edge(e.carrier.eval(t), other))
        .fold(0.0, f64::max)
}

/// **Together holds of the other EDGE**: two arcs of one circle, one 200°
/// and one 300°, each as far from the point as the diameter.
#[test]
fn arcs_past_a_half_turn_are_not_together_past_the_shorters_end() {
    let turn = |degrees: f64| arc(0.0, 1.0, degrees.to_radians());
    let mut wrong = Vec::new();
    for (a, b) in [(300.0, 200.0), (200.0, 300.0), (350.0, 185.0)] {
        let (first, second) = (turn(a), turn(b));
        if let Ok(EdgeSide::Together(t)) = read(&first, &second) {
            let read_edge = if t.against().params == second.params {
                &first
            } else {
                &second
            };
            let most = farthest(read_edge, read_edge.params, t.against());
            if most > ZERO {
                wrong.push(format!("{a} and {b}: a point {most:e} off"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **Together holds in metres of the edge, not of its wall**: a 45° cone's
/// rim and the cut that leaves it by `0.95ε` of height, `√2` times that
/// along the cone.
#[test]
fn a_cut_past_the_zero_down_a_cone_is_not_together_with_its_rim() {
    let up = Vec3::unit_z();
    let rim = edge(
        Curve3::circle(Point3::origin(), up, Size::fixture(1.0), Vec3::unit_x()),
        1.5,
    );
    let d = 0.95e-9;
    let centre = Point3::new(0.0, -d, 0.0);
    let to = Point3::new(1.0, 0.0, 0.0) - centre;
    let cut = edge(
        Curve3::circle(centre, Vec3::new(0.0, -d, 1.0), Size::fixture(1.0), to),
        1.5,
    );
    let n = Vec3::new(1.0, 0.0, 1.0).normalize();
    let most = farthest(&cut, (0.0, 1.4), &rim);
    let cone = Surface::Cone {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 1.0), -up, Vec3::unit_x()),
        half_angle: geom::HalfAngle::fixture(std::f64::consts::FRAC_PI_4),
    };
    let answer = read_on(&cone, n, &cut, &rim);
    assert!(
        !matches!(answer, Ok(EdgeSide::Together(_))),
        "together, and a point {most:e} off"
    );
}

/// The polynomial curve with these coefficients, a row for each power from
/// the constant up, over `[0, 1]`.
pub(super) fn polynomial<const N: usize>(powers: [[f64; 3]; N]) -> Edge {
    let choose = |n: usize, k: usize| (0..k).fold(1.0, |f, i| f * (n - i) as f64 / (i + 1) as f64);
    let control = |j: usize| {
        let mut at = [0.0; 3];
        for (k, row) in powers.iter().enumerate().take(j + 1) {
            let share = choose(j, k) / choose(N - 1, k);
            for (sum, term) in at.iter_mut().zip(row) {
                *sum += share * term;
            }
        }
        Point3::new(at[0], at[1], at[2])
    };
    net(
        [vec![0.0; N], vec![1.0; N]].concat(),
        (0..N).map(control).collect(),
    )
}

/// **What stands off a side's other way does so from the edge**: a curve
/// down the same cone runs under the rim by a depth of height, `√2` times
/// that along the cone, and then climbs past the band.
#[test]
fn a_curve_under_a_cones_rim_first_is_not_above_it() {
    let (up, out) = (Vec3::unit_z(), Vec3::unit_x());
    let rim = edge(
        Curve3::circle(Point3::origin(), up, Size::fixture(1.0), out),
        1.0,
    );
    let cone = Surface::Cone {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 1.0), -up, out),
        half_angle: geom::HalfAngle::fixture(std::f64::consts::FRAC_PI_4),
    };
    // `(1 − h, 0.03·t)` in radius and azimuth, at the height
    // `h = c·t⁴·(t − 0.6)`, lowest at 0.48.
    let read_under = |deep: f64| {
        let c = deep * ZERO / (0.48f64.powi(4) * 0.12);
        let l = 0.03f64;
        let curve = polynomial([
            [1.0, 0.0, 0.0],
            [0.0, l, 0.0],
            [-l.powi(2) / 2.0, 0.0, 0.0],
            [0.0, -l.powi(3) / 6.0, 0.0],
            [l.powi(4) / 24.0 + 0.6 * c, 0.0, -0.6 * c],
            [-c, l.powi(5) / 120.0, c],
        ]);
        read_on(&cone, (out + up).normalize(), &curve, &rim)
    };
    let shallow = read_under(0.6);
    assert!(
        matches!(&shallow, Ok(EdgeSide::Clear(c)) if c.side() == NonzeroSign::Positive),
        "{shallow:?}"
    );
    let deep = read_under(0.9);
    assert!(matches!(deep, Err(EdgeSideRefusal::InBand(_))), "{deep:?}");
}

/// **The wall is square to the face at the point alone**: on the saddle
/// `z = kxy` a curve leaves the x axis up the face, while the wall `y = 0`
/// reads only its `y`.
#[test]
fn a_curve_leaving_a_line_up_a_saddle_is_not_together_with_it() {
    let mut wrong = Vec::new();
    for k in [1.0, 3.0, 10.0] {
        let c = 0.9e-9;
        let points = vec![
            Point3::origin(),
            Point3::new(0.5, 0.5 * c, 0.0),
            Point3::new(1.0, c, k * c),
        ];
        let curve = net(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], points);
        let axis = line(0.0, 1.0);
        // `(u, v, kuv)`.
        let saddle = ruled([
            Point3::origin(),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, k),
        ]);
        let most = farthest(&curve, (0.0, 1.0), &axis);
        for (a, b) in [(&curve, &axis), (&axis, &curve)] {
            if let Ok(EdgeSide::Together(_)) = read_on(&saddle, Vec3::unit_z(), a, b) {
                wrong.push(format!("slope {k}: a point {most:e} off"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **Two edges each within the zero of the plane, on either side of it**,
/// stand up to two zeros apart along the normal.
#[test]
fn edges_a_zero_either_side_of_their_plane_are_not_together() {
    let up = 0.95e-9;
    let lifted = |z: f64, y: f64| {
        let points = vec![
            Point3::origin(),
            Point3::new(0.0005, 0.0, 0.0),
            Point3::new(0.001, y, z),
        ];
        net(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], points)
    };
    let (a, b) = (lifted(up, 0.9e-9), lifted(-up, 0.0));
    let most = farthest(&a, (0.0, 1.0), &b);
    let answer = read(&a, &b);
    assert!(
        !matches!(answer, Ok(EdgeSide::Together(_))),
        "together, and a point {most:e} off"
    );
}

/// An edge out along the x axis at an even speed past 5, round, and back
/// at `height` to `x = 0.1`, with no crease.
fn hairpin(height: f64) -> Edge {
    let out = [0.0, 0.5, 1.5, 2.5, 3.5, 4.5, 5.5].map(|x| (x, 0.0));
    let back = [5.5, 4.5, 3.5, 2.5, 1.5, 0.6, 0.1].map(|x| (x, height));
    let points: Vec<_> = (out.into_iter())
        .chain([(6.2, height / 2.0)])
        .chain(back)
        .map(|(x, y)| Point3::new(x, y, 0.0))
        .collect();
    let spans = points.len() - 2;
    let mut knots = vec![0.0; 3];
    knots.extend((1..spans).map(|k| k as f64 / spans as f64));
    knots.extend([1.0; 3]);
    net(knots, points)
}

/// **The floor is a bound on the distance from the other edge, and the
/// part is on its side of it**: the other edge comes back beside the known
/// point, or across the part.
#[test]
fn the_floor_is_of_the_edge_that_comes_back() {
    let mut wrong = Vec::new();
    let short = line(30f64.to_radians(), 1.0);
    for height in [0.2, 0.25 - 12e-9, 0.25 + 12e-9, 0.3] {
        let back = hairpin(height);
        let answer = read(&short, &back);
        if let Ok(EdgeSide::Clear(clear)) = answer {
            let known = clear.known().point().point();
            let true_gap = to_edge(known, &back);
            if clear.known().floor() > true_gap + 1e-13 {
                wrong.push(format!(
                    "back at {height}: known {known:?} floor {} and {true_gap:e} off",
                    clear.known().floor()
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **On a face that turns about its straight edge the wall's side is not
/// the face's**: a curve `d(x)` off the x axis up a ruled face whose
/// normal has turned by `φ(x)`, past a quarter turn after `x = ½`, always
/// on the same side of the edge on the face. The wall `y = 0` reads
/// `d·cos φ`.
#[test]
fn a_face_that_turns_past_the_wall_reads_no_false_side() {
    // y = 27ε·x²(½ − x), z = 27ε·x³: left of the edge on the face.
    let c = 27.0 * ZERO;
    let points = vec![
        Point3::origin(),
        Point3::new(1.0 / 3.0, 0.0, 0.0),
        Point3::new(2.0 / 3.0, c / 6.0, 0.0),
        Point3::new(1.0, -c / 2.0, c),
    ];
    let curve = net(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], points);
    // `(x, v·(½ − x), v·x)`, the curve at `v = c·x²`.
    let twisted = ruled([
        Point3::origin(),
        Point3::new(0.0, 0.5, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0, -0.5, 1.0),
    ]);
    let answer = read_on(&twisted, Vec3::unit_z(), &curve, &line(0.0, 1.0));
    let false_side =
        matches!(&answer, Ok(EdgeSide::Clear(clear)) if clear.side() == NonzeroSign::Negative);
    assert!(!false_side, "{answer:?}");
}

/// **A wall that reads the false side past the band is refused**: the same
/// face, and an edge that keeps within the zero of its straight one until
/// the face has turned through a quarter, then climbs. Every point of it is
/// to the left on the face, and the wall reads `29ε` to the right at its
/// end.
#[test]
fn a_wall_the_face_has_turned_past_is_refused() {
    // `v = c·x⁵`: y = c·(x⁵/2 − x⁶), z = c·x⁶.
    let c = 57.6 * ZERO;
    let curve = polynomial([
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0; 3],
        [0.0; 3],
        [0.0; 3],
        [0.0, c / 2.0, 0.0],
        [0.0, -c, c],
    ]);
    let twisted = ruled([
        Point3::origin(),
        Point3::new(0.0, 0.5, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0, -0.5, 1.0),
    ]);
    let answer = read_on(&twisted, Vec3::unit_z(), &curve, &line(0.0, 1.0));
    assert!(
        matches!(answer, Err(EdgeSideRefusal::Unread(Unread::Wall))),
        "{answer:?}"
    );
}

/// **A side read off a wall ends where the wall stops being square**: a
/// steep cut of a cylinder beside the ruling through its first point, run
/// round to 74° from it, where the ruling's radial wall meets the cylinder
/// at a sine of 0.27. The known point is no further round than 60°.
#[test]
fn a_known_point_is_no_further_than_the_wall_is_square() {
    // `(cos θ, sin θ, 2·sin θ)`.
    let (out, up) = (Vec3::unit_x(), Vec3::unit_z());
    let along = Vec3::new(0.0, 1.0, 2.0).normalize();
    let frame = geom::Frame::new(Point3::origin(), out.cross(along), out);
    let conic = geom::Ellipse::new(frame, Size::fixture(1.0), Size::fixture(5.0f64.sqrt()));
    let cut = edge(Curve3::Ellipse(conic), 1.3);
    let up = geom_core::UnitVec3::squared(up);
    let ruling = edge(Curve3::line(Point3::new(1.0, 0.0, 0.0), up), 5.0);
    for (a, b, right) in [(&cut, &ruling, true), (&ruling, &cut, false)] {
        let Ok(EdgeSide::Clear(clear)) = read_on(&unit_cylinder(), out, a, b) else {
            panic!("a side near the ruling");
        };
        assert_eq!(clear.side() == NonzeroSign::Negative, right);
        let known = clear.known().point().point();
        assert!(known.x >= 0.5, "{known:?}");
    }
}

/// **The part goes out along both edges**: on the unit sphere, a circle of
/// radius 0.3 leaves the equator at 50° and turns back over it, 200° of a
/// turn in all. It is above the whole way, and is read no further than
/// where it still runs forward along the equator.
#[test]
fn a_part_ends_before_the_edge_read_turns_back() {
    let (out, r) = (Vec3::unit_x(), 0.3f64);
    let (s, c) = 50.0f64.to_radians().sin_cos();
    let (away, left) = (Vec3::new(0.0, c, s), Vec3::new(0.0, -s, c));
    let height = (1.0 - r * r).sqrt();
    let centre = Point3::origin() + (out * height + left * r) * height;
    let from = (Point3::new(1.0, 0.0, 0.0) - centre).normalize();
    let axis = from.cross(away);
    let circle = Curve3::circle(centre, axis, Size::fixture(r), from);
    let back = edge(circle, 200.0f64.to_radians());
    let equator = edge(
        Curve3::circle(Point3::origin(), Vec3::unit_z(), Size::fixture(1.0), out),
        2.0,
    );
    let Ok(EdgeSide::Clear(clear)) = read_on(&unit_sphere(), out, &back, &equator) else {
        panic!("a side near the point");
    };
    assert_eq!(clear.side(), NonzeroSign::Positive);
    let known = clear.known().point().point();
    let along = axis.cross(known - centre);
    let forward = along.dot(Vec3::unit_z().cross(known - Point3::origin()));
    assert!(forward > 0.0, "{known:?} runs back by {forward}");
}

/// A direction pair turned at random in space, and the point left.
struct Seat {
    at: Point3<f64>,
    x: Vec3<f64>,
    y: Vec3<f64>,
}

impl Seat {
    fn point(&self, (x, y): (f64, f64)) -> Point3<f64> {
        self.at + self.x * x + self.y * y
    }
    fn n(&self) -> Vec3<f64> {
        self.x.cross(self.y)
    }
    fn dir(&self, a: f64) -> Vec3<f64> {
        self.x * a.cos() + self.y * a.sin()
    }
}

/// An edge of a random kind out of the seat's point at the angle `tilt`,
/// curvature about `k` either way, about `length` long, stored either way
/// round, its start off the point by `off`.
fn random_edge(
    fuzz: &mut fuzz::Rng,
    seat: &Seat,
    tilt: f64,
    k: f64,
    length: f64,
    off: f64,
) -> Edge {
    let seat = Seat {
        at: seat.point((0.0, off)),
        x: seat.dir(tilt),
        y: seat.dir(tilt + std::f64::consts::FRAC_PI_2),
    };
    let back = fuzz.below(2) == 0;
    // Bends to its left where `up`.
    let up = if fuzz.below(2) == 0 { 1.0 } else { -1.0 };
    let from = if back { SpanEnd::Stop } else { SpanEnd::Start };
    let conic = |make: &dyn Fn(Vec3<f64>) -> Curve3<f64>, t0: f64, turn: f64| {
        // The axis that runs the parameter outward, or inward.
        let sense = if back { -up } else { up };
        let params = if back {
            (-t0 - turn, -t0)
        } else {
            (t0, t0 + turn)
        };
        EdgeRun {
            carrier: make(seat.n() * sense),
            params,
            from,
        }
    };
    match fuzz.below(6) {
        0 => {
            let dir = if back { -seat.x } else { seat.x };
            let line = Curve3::line(seat.at, geom_core::UnitVec3::squared(dir));
            let params = if back { (-length, 0.0) } else { (0.0, length) };
            EdgeRun {
                carrier: line,
                params,
                from,
            }
        }
        1 | 2 => {
            let r = 1.0 / k;
            let turn = if fuzz.below(8) == 0 {
                std::f64::consts::TAU
            } else {
                (length * k).min(6.0)
            };
            let centre = seat.at + seat.y * (up * r);
            let circle = |axis| Curve3::circle(centre, axis, Size::fixture(r), seat.y * -up);
            conic(&circle, 0.0, turn)
        }
        3 => {
            // From the eccentric anomaly `t0` of semi-axes `a`, `b`.
            let (a, b) = (
                length * fuzz.log_uniform(0.5, 4.0),
                length * fuzz.log_uniform(0.5, 4.0),
            );
            let t0 = fuzz.range(0.0, 6.2);
            let turn = fuzz.range(0.1, 3.0);
            // Its tangent and position in its own axes `(u, v)`, `v` left.
            let (s, c) = f64::sin_cos(t0);
            let tangent = (-a * s, b * c);
            let size = tangent.0.hypot(tangent.1);
            let (tx, ty) = (tangent.0 / size, tangent.1 / size);
            // `u` in the seat so that the tangent is `x`; mirrored if `!up`.
            let y = seat.y * up;
            let u = seat.x * tx - y * ty;
            let v = seat.x * ty + y * tx;
            let centre = seat.at - u * (a * c) - v * (b * s);
            let ellipse = |axis| {
                let frame = geom::Frame::new(centre, axis, u);
                Curve3::Ellipse(geom::Ellipse::new(
                    frame,
                    Size::fixture(a),
                    Size::fixture(b),
                ))
            };
            conic(&ellipse, t0, turn)
        }
        _ => {
            let bend = up * k * length * length;
            let mut points = vec![
                (0.0, 0.0),
                (length / 3.0, 0.0),
                (length * 2.0 / 3.0, bend / 6.0),
            ];
            points.push((length, bend / 2.0 + length * fuzz.range(-0.5, 0.5)));
            let mut knots = vec![0.0; 4];
            if fuzz.below(2) == 0 {
                // A second span, smooth or creased.
                let extra = length * fuzz.range(-1.0, 1.0);
                if fuzz.below(2) == 0 {
                    points.push((length * 1.4, extra));
                    knots.push(0.6);
                } else {
                    points.extend([
                        (length * 1.2, extra),
                        (length * 1.4, extra),
                        (length * 1.6, 0.0),
                    ]);
                    knots.extend([0.5; 3]);
                }
            }
            knots.extend([1.0; 4]);
            let mut points: Vec<_> = points.into_iter().map(|p| seat.point(p)).collect();
            if back {
                points.reverse();
                knots = knots.iter().rev().map(|k| 1.0 - k).collect();
            }
            let mut made = net(knots, points);
            made.from = from;
            made
        }
    }
}

/// The signed distance of `a`'s points from the strand of `b` that leaves
/// the point, walked out in small steps, as far as both run: the foot is
/// followed by Newton from the last. Empty steps end where it is lost.
fn followed(a: &Edge, b: &Edge, n: Vec3<f64>) -> Vec<(f64, f64, f64)> {
    let out = |e: &Edge, s: f64| match e.from {
        SpanEnd::Start => e.params.0 + (e.params.1 - e.params.0) * s,
        SpanEnd::Stop => e.params.1 + (e.params.0 - e.params.1) * s,
    };
    let reach = |e: &Edge| {
        let o = e.carrier.eval(out(e, 0.0));
        (0..=2000)
            .map(|k| (e.carrier.eval(out(e, f64::from(k) / 2000.0)) - o).norm())
            .fold(0.0, f64::max)
    };
    let within = reach(a).min(reach(b));
    let o = a.carrier.eval(out(a, 0.0));
    let turned = if b.from == SpanEnd::Start { 1.0 } else { -1.0 };
    let mut foot = out(b, 0.0);
    let mut read = Vec::new();
    for k in 0..=3000 {
        let s = (f64::from(k) / 3000.0).powi(3);
        let t = out(a, s);
        let q = a.carrier.eval(t);
        if (q - o).norm() > within * (1.0 + 1e-9) {
            break;
        }
        for _ in 0..12 {
            let (r, d, dd) = (
                b.carrier.eval(foot) - q,
                b.carrier.deriv(foot),
                b.carrier.deriv2(foot),
            );
            let slope = d.dot(d) + r.dot(dd);
            if slope <= 0.2 * d.dot(d) {
                return read;
            }
            foot = (foot - r.dot(d) / slope).clamp(b.params.0, b.params.1);
        }
        let left = n.cross(b.carrier.deriv(foot) * turned).normalize();
        read.push((
            t,
            (q - b.carrier.eval(foot)).dot(left),
            (q - b.carrier.eval(foot)).norm(),
        ));
    }
    read
}

/// **The wider search**: any seat, storage, order, scale and start offset,
/// closed circles, ellipses from anywhere and creased splines among them.
/// An answered side is the one first stood clear on, none before it off
/// the other way; the known point stands its floor off the other EDGE;
/// together holds of every point.
#[test]
fn a_side_read_is_the_side_from_any_seat() {
    let mut fuzz = fuzz::start("a_side_read_is_the_side_from_any_seat");
    let mut answered = 0;
    let mut wrong = Vec::new();
    for case in 0..fuzz::scaled(60) {
        let zero = [1e-6, 1e-9, 1e-12][case % 3];
        let scale = if zero > 1e-7 {
            fuzz.log_uniform(0.03, 30.0)
        } else {
            fuzz.log_uniform(1e-3, 30.0)
        };
        let mut unit = || {
            Vec3::new(
                fuzz.range(-1.0, 1.0),
                fuzz.range(-1.0, 1.0),
                fuzz.range(-1.0, 1.0),
            )
        };
        let (x, w, at) = (unit().normalize(), unit(), unit());
        let n = x.cross(w).normalize();
        let seat = Seat {
            at: Point3::origin() + at * scale.min(1.0),
            x,
            y: n.cross(x),
        };
        let tilt = if fuzz.below(4) == 0 {
            fuzz.range(-3.1, 3.1)
        } else {
            fuzz.log_uniform(zero, 1.0) * if fuzz.below(2) == 0 { 1.0 } else { -1.0 }
        };
        let k = fuzz.log_uniform(0.1, 3.0) / scale;
        let near = k * (1.0 + fuzz.log_uniform(zero, 1.0));
        let (la, lb) = (
            scale * fuzz.log_uniform(0.01, 1.0),
            scale * fuzz.log_uniform(0.01, 1.0),
        );
        let off = if fuzz.below(3) == 0 {
            zero * fuzz.range(-0.9, 0.9)
        } else {
            0.0
        };
        let a = random_edge(&mut fuzz, &seat, tilt, k, la, 0.0);
        let b = random_edge(&mut fuzz, &seat, 0.0, near, lb, off);
        let band = Band::new(zero, 10.0 * zero).unwrap();
        let name = format!("{} case {case} at {zero:e}", fuzz::replay());
        let surface = plane(seat.at, seat.n());
        let face = FaceAt {
            surface: &surface,
            normal: seat.n(),
        };
        let answer = edge_side(&a, &b, face, band);
        let back = edge_side(&b, &a, face, band);
        match (&answer, &back) {
            (Ok(EdgeSide::Clear(x)), Ok(EdgeSide::Clear(y))) if x.side() == y.side() => {
                wrong.push(format!("{name}: one side both ways"));
            }
            (Ok(EdgeSide::Clear(_)), Ok(EdgeSide::Together(_))) => {
                wrong.push(format!("{name}: clear and together"))
            }
            _ => {}
        }
        answered += usize::from(answer.is_ok());
        match answer {
            Ok(EdgeSide::Clear(clear)) => {
                let known = clear.known();
                let gap = to_edge(known.point().point(), known.against());
                if known.floor() > gap + 1e-13 {
                    wrong.push(format!(
                        "{name}: floor {:e}, {gap:e} off the edge",
                        known.floor()
                    ));
                }
                // The known point is the read edge's: the tip of a crease in
                // it stands farther off the other than any point of that one
                // stands off it.
                let reads_first = known.against().params == b.params;
                let sign = if (clear.side() == NonzeroSign::Positive) == reads_first {
                    1.0
                } else {
                    -1.0
                };
                let read = if reads_first {
                    followed(&a, &b, seat.n())
                } else {
                    followed(&b, &a, seat.n())
                };
                let upto = read.iter().position(|r| r.1.abs() > 10.0 * zero);
                let worst = read[..upto.unwrap_or(read.len())]
                    .iter()
                    .map(|r| r.1 * sign)
                    .fold(0.0, f64::min);
                if worst < -1.02 * zero {
                    wrong.push(format!("{name}: {worst:e} the other way first"));
                }
                if let Some(at) = upto
                    && read[at].1 * sign < 0.0
                {
                    wrong.push(format!("{name}: clear the other way, {:e}", read[at].1));
                }
            }
            Ok(EdgeSide::Together(t)) => {
                let run = if t.against().params == b.params {
                    &a
                } else {
                    &b
                };
                let most = farthest(run, run.params, t.against());
                if most > 1.02 * zero {
                    wrong.push(format!("{name}: together and {most:e} off"));
                }
            }
            _ => {}
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(12)]
    );
    let cases = fuzz::scaled(60);
    assert!(answered * 2 > cases, "{answered} of {cases} answered");
}

/// **The departure's search**: a curve out of a point of a surface, near
/// its tangent plane, against the surface's signed distance sampled
/// densely. An answered side is the one first stood clear on, and nothing
/// before it stands off the other way past the zero.
#[test]
fn a_departure_answers_the_side_first_stood_clear_on() {
    use crate::curve_face::carrier_distance::{ANY_READING, Departed, departed, distance};
    use crate::curve_pair::Span;
    use geom::Surface;
    let mut fuzz = fuzz::start("a_departure_answers_the_side_first_stood_clear_on");
    let mut answered = 0;
    let mut wrong = Vec::new();
    for case in 0..fuzz::scaled(100) {
        let zero = [1e-6, 1e-9, 1e-12][case % 3];
        let mut unit = || {
            Vec3::new(
                fuzz.range(-1.0, 1.0),
                fuzz.range(-1.0, 1.0),
                fuzz.range(-1.0, 1.0),
            )
        };
        let (x, w, at) = (unit().normalize(), unit(), Point3::origin() + unit());
        let n = x.cross(w).normalize();
        let radius = fuzz.log_uniform(0.2, 5.0);
        // The surface through `at` with normal `n` there.
        let frame =
            |origin, axis: Vec3<f64>| geom::Frame::new(origin, axis, axis.cross(w + n * 0.3));
        let y = n.cross(x);
        let around = fuzz.range(0.0, 3.1);
        let axis = x * around.cos() + y * around.sin();
        let tol = geom_core::Tol::witness();
        let (kind, surface) = match fuzz.below(6) {
            0 => (
                "plane",
                Surface::Plane {
                    frame: frame(at, n),
                },
            ),
            1 => (
                "cylinder",
                Surface::Cylinder {
                    frame: frame(at - n * radius, axis),
                    radius: geom::Radius::fixture(radius, tol),
                },
            ),
            2 => (
                "sphere",
                Surface::Sphere {
                    frame: frame(at - n * radius, axis),
                    radius: geom::Radius::fixture(radius, tol),
                },
            ),
            3 | 4 => {
                let (tube, about) = (radius * fuzz.range(0.1, 0.7), fuzz.range(-3.1, 3.1));
                let (s, c) = f64::sin_cos(about);
                let out = n * c - axis * s;
                let centre = at - n * tube - out * radius;
                let ring = geom::RingTorus::fixture(radius, tube, tol);
                (
                    "torus",
                    Surface::Torus {
                        frame: frame(centre, n * s + axis * c),
                        ring,
                    },
                )
            }
            _ => {
                let half = fuzz.range(0.2, 1.3);
                // The apex down the ruling `axis`, the cone's own axis
                // `half` off it, inward.
                let apex = at - axis * radius;
                let own = axis * half.cos() - n * half.sin();
                (
                    "cone",
                    Surface::Cone {
                        frame: frame(apex, own),
                        half_angle: geom::HalfAngle::fixture(half),
                    },
                )
            }
        };
        // Against the surface's own normal curvature along `x`, both ways.
        let tilt =
            fuzz.log_uniform(zero, 0.1).sqrt() * if fuzz.below(2) == 0 { 1.0 } else { -1.0 } * 0.1;
        let seat = Seat { at, x, y: n };
        let bend = match fuzz.below(3) {
            0 => 0.0,
            1 => 1.0,
            _ => around.sin().powi(2),
        } / radius;
        let k = (bend * (1.0 + fuzz.log_uniform(zero, 1.0))).max(0.05);
        let edge = random_edge(&mut fuzz, &seat, tilt, k, fuzz_length(radius, case), 0.0);
        let band = Band::new(zero, 10.0 * zero).unwrap();
        let span = Span::new(&edge.carrier, edge.params);
        let answer = departed(ANY_READING, &span, edge.from, &surface, band);
        let off = |s: f64| {
            let (a, b) = edge.params;
            let t = match edge.from {
                SpanEnd::Start => a + (b - a) * s,
                SpanEnd::Stop => b + (a - b) * s,
            };
            distance(&surface, edge.carrier.eval(t)).map(|d| d.0)
        };
        let read: Option<Vec<f64>> = (0..=4000)
            .map(|k| off((f64::from(k) / 4000.0).powi(3)))
            .collect();
        let Some(read) = read else { continue };
        let first = read.iter().position(|d| d.abs() > 10.0 * zero);
        let before = &read[..first.unwrap_or(read.len())];
        let (low, high) = before
            .iter()
            .fold((0.0f64, 0.0f64), |(l, h), &d| (l.min(d), h.max(d)));
        let closed = (edge.params.1 - edge.params.0 - std::f64::consts::TAU).abs() < 1e-9;
        let name = format!(
            "{} case {case} at {zero:e} {kind}{}{:?}",
            fuzz::replay(),
            if closed { ", closed from " } else { ", from " },
            edge.from
        );
        answered += usize::from(answer.is_ok());
        if let Ok(Departed::Off { side, .. }) = answer {
            let sign = if side == NonzeroSign::Positive {
                1.0
            } else {
                -1.0
            };
            let worst = if sign > 0.0 { low } else { -high };
            if worst < -1.02 * zero {
                wrong.push(format!("{name}: {worst:e} the other way first"));
            }
            if let Some(at) = first
                && read[at] * sign < 0.0
            {
                wrong.push(format!("{name}: clear the other way, {:e}", read[at]));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(12)]
    );
    let cases = fuzz::scaled(100);
    assert!(answered * 2 > cases, "{answered} of {cases} answered");
}

fn fuzz_length(radius: f64, case: usize) -> f64 {
    radius * [0.05, 0.3, 1.0][case / 3 % 3]
}

/// **A closed edge leaving by its stop**: on the unit sphere, a circle of
/// radius ½ leaves an equator arc's start `tilt` above it, crosses it
/// about `2.3·tilt` on and lies below it for the rest of its turn. Its
/// side is above, stored either way round, wherever the last bits put the
/// root at the joint.
#[test]
fn a_closed_circle_reads_one_side_from_either_end() {
    let (n, along, up) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let point = Point3::new(1.0, 0.0, 0.0);
    let equator = edge(
        Curve3::circle(Point3::origin(), up, Size::fixture(1.0), n),
        2.0,
    );
    let turn = std::f64::consts::TAU;
    let mut below = Vec::new();
    for k in 0..40 {
        let tilt = 0.05 + 1e-3 * f64::from(k);
        let (s, c) = tilt.sin_cos();
        let tangent = along * c + up * s;
        let down = along * s - up * c;
        let inward = down * 0.75f64.sqrt() - n * 0.5;
        let circle = |axis| Curve3::circle(point + inward * 0.5, axis, Size::fixture(0.5), -inward);
        let axis = (-inward).cross(tangent);
        let from_start = edge(circle(axis), turn);
        let from_stop = EdgeRun {
            carrier: circle(-axis),
            params: (-turn, 0.0),
            from: SpanEnd::Stop,
        };
        for small in [&from_start, &from_stop] {
            if let Ok(EdgeSide::Clear(clear)) = read_on(&unit_sphere(), n, small, &equator)
                && clear.side() == NonzeroSign::Negative
            {
                below.push((tilt, small.from));
            }
        }
    }
    assert!(
        below.is_empty(),
        "{} of 80 read below: {below:?}",
        below.len()
    );
}

/// The search at `Interval`: a side there is the `f64` lane's.
#[test]
fn an_interval_side_is_the_f64_side() {
    let mut fuzz = fuzz::start("an_interval_side_is_the_f64_side");
    let mut answered = 0;
    let mut wrong = Vec::new();
    for case in 0..fuzz::scaled(12) {
        let zero = [1e-6, 1e-9][case % 2];
        let seat = Seat {
            at: Point3::origin(),
            x: Vec3::unit_x(),
            y: Vec3::unit_y(),
        };
        let tilt = fuzz.log_uniform(zero, 0.5) * if fuzz.below(2) == 0 { 1.0 } else { -1.0 };
        let k = fuzz.log_uniform(0.1, 3.0);
        let near = k * (1.0 + fuzz.log_uniform(1e-3, 1.0));
        let (a, b) = (
            random_edge(&mut fuzz, &seat, tilt, k, 0.5, 0.0),
            random_edge(&mut fuzz, &seat, 0.0, near, 0.7, 0.0),
        );
        let band = Band::new(zero, 10.0 * zero).unwrap();
        let up = (Point3::origin(), Vec3::unit_z());
        let surface = plane(up.0, up.1);
        let face = FaceAt {
            surface: &surface,
            normal: up.1,
        };
        let word = |clear: Option<NonzeroSign>, other: &str| {
            clear.map_or(other.to_owned(), |s| format!("{s:?}"))
        };
        let at_f64 = match edge_side(&a, &b, face, band) {
            Ok(EdgeSide::Clear(c)) => word(Some(c.side()), ""),
            Ok(EdgeSide::Together(_)) => "together".into(),
            Ok(EdgeSide::Apart) => "apart".into(),
            Ok(EdgeSide::Over(_)) => "over".into(),
            Ok(EdgeSide::Level(_)) => "level".into(),
            Err(_) => "refused".into(),
        };
        let at_interval = match read_lifted(up, &a, &b, band) {
            Ok(EdgeSide::Clear(c)) => word(Some(c.side()), ""),
            Ok(EdgeSide::Together(_)) => "together".into(),
            Ok(EdgeSide::Apart) => "apart".into(),
            Ok(EdgeSide::Over(_)) => "over".into(),
            Ok(EdgeSide::Level(_)) => "level".into(),
            Err(_) => "refused".into(),
        };
        let decided = |w: &str| w != "refused";
        answered += usize::from(decided(&at_interval));
        if decided(&at_f64) && decided(&at_interval) && at_f64 != at_interval {
            wrong.push(format!(
                "{} case {case}: {at_f64} and {at_interval}",
                fuzz::replay()
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    let cases = fuzz::scaled(12);
    assert!(answered * 2 > cases, "{answered} of {cases} answered");
}

/// **A tight bend is no wide corner**: half a turn of radius `9.9ε` leaves
/// a line squarely and lands on it `20ε` out, never past the band off it.
#[test]
fn a_bend_within_the_band_of_the_point_is_not_apart() {
    let r = 9.9 * ZERO;
    let hook = arc(
        std::f64::consts::FRAC_PI_2,
        1.0 / r,
        std::f64::consts::PI * r,
    );
    let answer = read(&hook, &line(0.0, 1.0));
    assert!(answer.is_err(), "{answer:?}");
}

/// **Against a wall the longer edge is read only as far as the other
/// runs**: a circle's cut within `0.24ε` of the rim over the rim's half
/// radian, and `4ε` off it later.
#[test]
fn a_longer_edge_is_cut_where_the_rim_ends() {
    let (n, up) = (Vec3::unit_x(), Vec3::unit_z());
    let rim = edge(
        Curve3::circle(Point3::origin(), up, Size::fixture(1.0), n),
        0.05,
    );
    let slant = 4.0 * ZERO;
    // An ellipse that is the slanted circle, so that only the rim is one.
    let frame = geom::Frame::new(Point3::origin(), Vec3::new(0.0, -slant, 1.0), n);
    let conic = geom::Ellipse::new(frame, Size::fixture(1.0), Size::fixture(1.0));
    let cut = edge(Curve3::Ellipse(conic), 1.5);
    let answer = read_on(&unit_sphere(), n, &cut, &rim);
    assert!(matches!(answer, Ok(EdgeSide::Together(_))), "{answer:?}");
}

/// **A whole circle and a straight edge out of its joint read their side**,
/// at any angle under 60° from the tangent it leaves by: the circle comes
/// back to the point by its other end, no nearer to the line than the end
/// it leaves by.
#[test]
fn a_line_out_of_a_whole_circles_joint_reads_its_side() {
    let turn = std::f64::consts::TAU;
    for radius in [0.1, 0.3, 40.0] {
        for tilt in [0.02, 0.4, std::f64::consts::FRAC_PI_4, 1.0, 1.04] {
            for (line_to, side) in [
                (tilt, NonzeroSign::Positive),
                (-tilt, NonzeroSign::Negative),
            ] {
                let circle = arc(0.0, 1.0 / radius, turn * radius);
                for length in [0.3 * radius, 0.6] {
                    let out = line(line_to, length);
                    let answer = read(&out, &circle);
                    // The circle bends to the right of its tangent, and the line turns to the left of it by `line_to`.
                    let clear = matches!(&answer, Ok(EdgeSide::Clear(c)) if c.side() == side);
                    assert!(clear, "{radius}, {line_to}, {length}: {answer:?}");
                }
            }
        }
    }
}

/// **Two edges of one line run together wherever they stand**: 700 m out in
/// each coordinate the plane's normal at `Interval` is known to a few parts
/// in `1e13`, which is most of the zero over that way and nothing over the
/// edges' own.
#[test]
fn edges_far_from_the_origin_are_not_off_their_plane() {
    use geom_core::{Interval, Real as _};
    let at = Point3::new(701.3, -600.45, 501.1);
    let out = |span: f64| EdgeRun {
        carrier: Curve3::line(at, geom_core::UnitVec3::squared(Vec3::unit_x())),
        params: (0.0, span),
        from: SpanEnd::Start,
    };
    let blur = |c: f64| Interval::from_bounds(c - 4e-13, c + 4e-13);
    let surface = plane(at, Vec3::unit_z()).fixture_at(geom_core::lift::Stated(Interval::from_f64));
    let face = FaceAt {
        surface: &surface,
        normal: Vec3::unit_z().map(blur),
    };
    let answer = edge_side(&lift(&out(0.25)), &lift(&out(0.5)), face, band());
    assert!(matches!(answer, Ok(EdgeSide::Together(_))), "{answer:?}");
}
