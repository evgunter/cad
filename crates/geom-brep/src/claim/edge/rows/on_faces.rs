//! The reading on faces of every kind: edges exact on them, held to their
//! true distance from the other edge, and one edge stated twice.

use super::super::{Clear, FaceAt};
use super::any_seat::{polynomial, ruled};
use super::*;

/// A face, its normal at a point of it, and two edges out of one point.
struct Pose {
    kind: &'static str,
    surface: Surface<f64>,
    normal: Box<dyn Fn(Point3<f64>) -> Vec3<f64>>,
    edges: [Edge; 2],
}

/// The conic `c + u·cos θ + w·sin θ` from `from` (a point of it) over
/// `span`, leaving nearer to `ahead`, stored either way.
fn conic(
    (c, u, w): (Point3<f64>, Vec3<f64>, Vec3<f64>),
    from: Point3<f64>,
    ahead: Vec3<f64>,
    span: f64,
    back: bool,
) -> Edge {
    let (a, b) = (u.norm(), w.norm());
    let at = from - c;
    let theta = (at.dot(w) / (b * b)).atan2(at.dot(u) / (a * a));
    let leaves = w * theta.cos() - u * theta.sin();
    let way = if leaves.dot(ahead) >= 0.0 { 1.0 } else { -1.0 };
    let sense = if back { -way } else { way };
    let axis = (u.cross(w) * sense).normalize();
    let carrier = if (a - b).abs() < 1e-14 * a {
        Curve3::circle(c, axis, Size::fixture(a), u)
    } else {
        let frame = geom::Frame::new(c, axis, u);
        Curve3::Ellipse(geom::Ellipse::new(
            frame,
            Size::fixture(a),
            Size::fixture(b),
        ))
    };
    let t0 = way * theta;
    if back {
        EdgeRun {
            carrier,
            params: (-t0 - span, -t0),
            from: SpanEnd::Stop,
        }
    } else {
        EdgeRun {
            carrier,
            params: (t0, t0 + span),
            from: SpanEnd::Start,
        }
    }
}

fn straight(from: Point3<f64>, along: Vec3<f64>, length: f64, back: bool) -> Edge {
    let dir = geom_core::UnitVec3::squared(if back { -along } else { along });
    let carrier = Curve3::line(from, dir);
    if back {
        EdgeRun {
            carrier,
            params: (-length, 0.0),
            from: SpanEnd::Stop,
        }
    } else {
        EdgeRun {
            carrier,
            params: (0.0, length),
            from: SpanEnd::Start,
        }
    }
}

type Axes = (Point3<f64>, Vec3<f64>, Vec3<f64>);

/// The plane through `p` square to `m`, cut with the unit cylinder.
fn cylinder_cut(p: Point3<f64>, m: Vec3<f64>) -> Option<Axes> {
    let up = Vec3::unit_z();
    if m.z.abs() < 0.05 {
        return None;
    }
    let o = Point3::origin();
    let c = o + up * ((p - o).dot(m) / m.z);
    let across = up.cross(m);
    let across = if across.norm() < 1e-12 {
        Vec3::unit_x()
    } else {
        across.normalize()
    };
    let along = m.cross(across).normalize();
    Some((c, along * (1.0 / m.z.abs()), across))
}

/// The same with the cone of half-angle `alpha` about `z` from the origin.
fn cone_cut(p: Point3<f64>, m: Vec3<f64>, alpha: f64) -> Option<Axes> {
    let up = Vec3::unit_z();
    let h = m - up * m.z;
    let h = if h.norm() < 1e-12 {
        Vec3::unit_x()
    } else {
        h.normalize()
    };
    let (s, c) = alpha.sin_cos();
    let reach = (p - Point3::origin()).dot(m);
    let ends = [1.0, -1.0].map(|way| {
        let d = h * (s * way) + up * c;
        (reach / m.dot(d), d)
    });
    if ends.iter().any(|&(t, _)| !(t > 0.0 && t < 20.0)) {
        return None;
    }
    let [a, b] = ends.map(|(t, d)| Point3::origin() + d * t);
    let minor = (ends[0].0 * ends[1].0).sqrt() * s;
    Some((a + (b - a) * 0.5, (a - b) * 0.5, up.cross(h) * minor))
}

fn pose(fuzz: &mut fuzz::Rng, zero: f64) -> Option<Pose> {
    let o = Point3::origin();
    let up = Vec3::unit_z();
    let sign = |fuzz: &mut fuzz::Rng| if fuzz.below(2) == 0 { 1.0 } else { -1.0 };
    let tilt = fuzz.log_uniform(zero, 0.9) * sign(fuzz);
    let spans = [(); 2].map(|()| match fuzz.below(6) {
        0 => std::f64::consts::TAU,
        1 => fuzz.range(3.0, 6.0),
        _ => fuzz.log_uniform(0.003, 3.0),
    });
    let back = [(); 2].map(|()| fuzz.below(2) == 0);
    // Out of a plane through the normal by this much.
    let lean = match fuzz.below(3) {
        0 => 0.0,
        1 => fuzz.log_uniform(zero, 1.2) * sign(fuzz),
        _ => fuzz.range(-1.2, 1.2),
    };
    let square = |n: Vec3<f64>, t: Vec3<f64>, lean: f64| {
        t.cross(n * lean.cos() + n.cross(t) * lean.sin())
            .normalize()
    };
    let turned = |n: Vec3<f64>, t: Vec3<f64>| t * tilt.cos() + n.cross(t) * tilt.sin();
    match fuzz.below(5) {
        0 => {
            let (p, n) = (Point3::new(1.0, 0.0, 0.0), Vec3::unit_x());
            let t = Vec3::unit_y();
            let cut = |t, lean| {
                let m = square(n, t, lean);
                let c = o + m * (p - o).dot(m);
                let u = p - c;
                (c, u, m.cross(u))
            };
            let other = fuzz.range(-1.2, 1.2) * f64::from(u8::from(fuzz.below(2) == 0));
            let a = turned(n, t);
            Some(Pose {
                kind: "sphere",
                surface: unit_sphere(),
                normal: Box::new(move |q| (q - o).normalize()),
                edges: [
                    conic(cut(a, lean), p, a, spans[0], back[0]),
                    conic(cut(t, other), p, t, spans[1], back[1]),
                ],
            })
        }
        1 => {
            let (p, n) = (Point3::new(1.0, 0.0, 0.0), Vec3::unit_x());
            let ruling = fuzz.below(2) == 0;
            let t = if ruling { up } else { Vec3::unit_y() };
            let a = turned(n, t);
            let b = if ruling {
                straight(p, t, spans[1], back[1])
            } else {
                conic((o, n, Vec3::unit_y()), p, t, spans[1], back[1])
            };
            Some(Pose {
                kind: if ruling {
                    "cylinder ruling"
                } else {
                    "cylinder rim"
                },
                surface: unit_cylinder(),
                normal: Box::new(move |q| Vec3::new(q.x, q.y, 0.0).normalize()),
                edges: [
                    conic(
                        cylinder_cut(p, square(n, a, lean))?,
                        p,
                        a,
                        spans[0],
                        back[0],
                    ),
                    b,
                ],
            })
        }
        2 => {
            let alpha = fuzz.range(0.1, 1.4);
            let (s, c) = alpha.sin_cos();
            let (p, n) = (Point3::new(s, 0.0, c), Vec3::new(c, 0.0, -s));
            let ruling = fuzz.below(2) == 0;
            let t = if ruling {
                (p - o) * sign(fuzz)
            } else {
                Vec3::unit_y()
            };
            let a = turned(n, t);
            let b = if ruling {
                straight(p, t, spans[1] * 0.3, back[1])
            } else {
                conic(
                    (o + up * c, Vec3::unit_x() * s, Vec3::unit_y() * s),
                    p,
                    t,
                    spans[1],
                    back[1],
                )
            };
            Some(Pose {
                kind: if ruling { "cone ruling" } else { "cone rim" },
                surface: Surface::Cone {
                    frame: geom::Frame::new(o, up, Vec3::unit_x()),
                    half_angle: geom::HalfAngle::fixture(alpha),
                },
                normal: Box::new(move |q| {
                    Vec3::new(q.x, q.y, 0.0).normalize() * c - Vec3::unit_z() * s
                }),
                edges: [
                    conic(
                        cone_cut(p, square(n, a, lean), alpha)?,
                        p,
                        a,
                        spans[0],
                        back[0],
                    ),
                    b,
                ],
            })
        }
        3 => {
            // A torus's oblique circle against a parallel, or its mirror.
            let (big, small) = (2.0, fuzz.log_uniform(0.05, 1.2));
            let (sin, cos) = (small / big, (1.0 - (small / big) * (small / big)).sqrt());
            let t0 = fuzz.range(-3.1, 3.1);
            let own = |way: f64| {
                let w = Vec3::new(0.0, big * cos, way * big * sin);
                (Point3::new(small, 0.0, 0.0), Vec3::unit_x() * big, w)
            };
            let (s, c) = f64::sin_cos(t0);
            let (centre, u, w) = own(1.0);
            let p = centre + u * c + w * s;
            let ahead = (w * c - u * s) * sign(fuzz);
            let radial = Vec3::new(p.x, p.y, 0.0);
            let rho = radial.norm();
            let parallel = fuzz.below(2) == 0;
            let b = if parallel {
                (o + up * p.z, radial, up.cross(radial))
            } else {
                // The mirror circle passes `(p.x, −p.y, p.z)`: turned about
                // the axis onto `p`.
                let half = p.y.atan2(p.x);
                let turn = |v: Vec3<f64>| {
                    let (s, c) = (2.0 * half).sin_cos();
                    Vec3::new(c * v.x - s * v.y, s * v.x + c * v.y, v.z)
                };
                let (centre, u, w) = own(-1.0);
                (o + turn(centre - o), turn(u), turn(w))
            };
            Some(Pose {
                kind: if parallel {
                    "torus parallel"
                } else {
                    "torus mirror"
                },
                surface: Surface::Torus {
                    frame: geom::Frame::new(o, up, Vec3::unit_x()),
                    ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
                },
                normal: Box::new(move |q| {
                    let radial = Vec3::new(q.x, q.y, 0.0).normalize();
                    (q - (Point3::origin() + radial * big)).normalize()
                }),
                edges: [
                    conic((centre, u, w), p, ahead, spans[0], back[0]),
                    conic(
                        b,
                        p,
                        if rho > 0.0 { ahead } else { return None },
                        spans[1],
                        back[1],
                    ),
                ],
            })
        }
        _ => {
            let k = fuzz.log_uniform(0.03, 5.0) * sign(fuzz);
            let l = spans[0].min(1.5);
            let small = |fuzz: &mut fuzz::Rng| fuzz.log_uniform(zero, 0.3) * sign(fuzz);
            let (y1, y2, y3) = (tilt * l, small(fuzz) * l, small(fuzz) * l);
            let curve = polynomial([
                [0.0; 3],
                [l, y1, 0.0],
                [0.0, y2, k * l * y1],
                [0.0, y3, k * l * y2],
                [0.0, 0.0, k * l * y3],
            ]);
            let at = |x: f64, y: f64| Point3::new(x, y, k * x * y);
            Some(Pose {
                kind: "saddle",
                surface: ruled([at(-2.0, -2.0), at(-2.0, 2.0), at(2.0, -2.0), at(2.0, 2.0)]),
                normal: Box::new(move |q| Vec3::new(-k * q.y, -k * q.x, 1.0).normalize()),
                edges: [
                    curve,
                    straight(o, Vec3::unit_x(), spans[1].min(1.9), back[1]),
                ],
            })
        }
    }
}

fn along(e: &Edge, s: f64) -> f64 {
    let (near, far) = e.outward();
    near + (far - near) * s
}

/// The nearest point of the whole edge to `q`: its share out, its distance.
fn nearest(q: Point3<f64>, e: &Edge, coarse: &[Point3<f64>]) -> (f64, f64) {
    let gap = |s: f64| (e.carrier.eval(along(e, s)) - q).norm();
    let last = coarse.len() - 1;
    let near = |all: std::ops::RangeInclusive<usize>| {
        all.min_by(|&i, &j| (coarse[i] - q).norm().total_cmp(&(coarse[j] - q).norm()))
            .unwrap()
    };
    let best = near(0..=last);
    let about = |best: usize| {
        let (mut lo, mut hi) = (
            best.saturating_sub(1) as f64 / last as f64,
            (best + 1).min(last) as f64 / last as f64,
        );
        for _ in 0..70 {
            let third = (hi - lo) / 3.0;
            if gap(lo + third) < gap(hi - third) {
                hi -= third;
            } else {
                lo += third;
            }
        }
        (0.5 * (lo + hi), gap(0.5 * (lo + hi)))
    };
    // A closed edge's joint is both its ends: the nearer side of it.
    if (best == 0 || best == last) && (coarse[last] - coarse[0]).norm() < 1e-3 * coarse_step(coarse)
    {
        let [out, back] = [about(0), about(last)];
        return if back.1 < out.1 { back } else { out };
    }
    about(best)
}

/// How far apart the first two of an edge's stations are.
fn coarse_step(coarse: &[Point3<f64>]) -> f64 {
    (coarse[1] - coarse[0]).norm()
}

/// **On curved faces an answer is the edges' own**: the side is the one a
/// point first stands past the band on, on the face; none of the part
/// stands off the other way past the zero; the known point stands its
/// floor off, short of the other edge's end; together is every point's.
#[test]
fn an_answer_on_a_curved_face_is_the_edges_own() {
    let mut fuzz = fuzz::start("an_answer_on_a_curved_face_is_the_edges_own");
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut wrong = Vec::new();
    for case in 0..fuzz::scaled(60) {
        let zero = [1e-6, 1e-9, 1e-12][case % 3];
        let Some(Pose {
            kind,
            surface,
            normal,
            edges: [a, b],
        }) = pose(&mut fuzz, zero)
        else {
            continue;
        };
        let told = if fuzz.below(2) == 0 { 1.0 } else { -1.0 };
        let (a, b) = if fuzz.below(2) == 0 { (a, b) } else { (b, a) };
        let n = normal(a.start()) * told;
        let band = Band::new(zero, 10.0 * zero).unwrap();
        let slack = 1.03 * zero + 1e-14;
        let face = FaceAt {
            surface: &surface,
            normal: n,
        };
        let answer = edge_side(&a, &b, face, band);
        let word = match &answer {
            Ok(EdgeSide::Clear(_)) => "clear".to_owned(),
            Ok(EdgeSide::Together(_)) => "together".to_owned(),
            Ok(EdgeSide::Apart) => "apart".to_owned(),
            Ok(EdgeSide::Over(_)) => "over".to_owned(),
            Ok(EdgeSide::Level(_)) => "level".to_owned(),
            Err(EdgeSideRefusal::InBand(_)) => "in band".to_owned(),
            Err(EdgeSideRefusal::Unread(why)) => format!("{why:?}").chars().take(24).collect(),
        };
        *tally.entry(format!("{kind}: {word}")).or_default() += 1;
        let edges = [&a, &b];
        let coarse = edges.map(|e| -> Vec<_> {
            (0..=1500)
                .map(|k| e.carrier.eval(along(e, f64::from(k) / 1500.0)))
                .collect()
        });
        let name = format!("{} case {case} at {zero:e} {kind}", fuzz::replay());
        // The signed distance on the face of `q` from `edges[to]`.
        let signed = |q: Point3<f64>, to: usize| {
            let (s, gap) = nearest(q, edges[to], &coarse[to]);
            let t = along(edges[to], s);
            let foot = edges[to].carrier.eval(t);
            let left = (normal(foot) * told).cross(edges[to].heading(t));
            (
                s,
                gap * (q - edges[to].carrier.eval(t)).dot(left).signum(),
                gap,
            )
        };
        match answer {
            Ok(EdgeSide::Clear(clear)) => {
                let known = clear.known().point().point();
                let gaps = [0, 1].map(|e| nearest(known, edges[e], &coarse[e]));
                let read = usize::from(gaps[1].1 < gaps[0].1);
                let to = 1 - read;
                let want = if clear.part().side() == NonzeroSign::Positive {
                    1.0
                } else {
                    -1.0
                };
                let told = if clear.side() == NonzeroSign::Positive {
                    1.0
                } else {
                    -1.0
                };
                if (read == 0) != (want == told) {
                    wrong.push(format!("{name}: side told is not the part's"));
                }
                let (s, off, gap) = signed(known, to);
                if off * want < 0.0 {
                    wrong.push(format!(
                        "{name}: known {off:e} off, the other way; {gaps:?} {a:?} {b:?}"
                    ));
                }
                if clear.known().floor() > gap * (1.0 + 1e-6) + 1e-14 {
                    wrong.push(format!(
                        "{name}: floor {:e}, {gap:e} off",
                        clear.known().floor()
                    ));
                }
                let end = edges[to].outward().1;
                let past = (known - edges[to].carrier.eval(end)).dot(edges[to].heading(end));
                if s > 1.0 - 1e-9 && past > slack {
                    wrong.push(format!("{name}: known {past:e} past the other's end"));
                }
                let mut first = None;
                for k in 1..400 {
                    let s = gaps[read].0 * (f64::from(k) / 400.0).powi(2);
                    let q = edges[read].carrier.eval(along(edges[read], s));
                    let (foot, off, gap) = signed(q, to);
                    let inside = foot > 1e-9 && foot < 1.0 - 1e-9;
                    if inside && off * want < -slack {
                        wrong.push(format!(
                            "{name}: at {s} {off:e} the other way, first {first:?}, foot {foot}"
                        ));
                        break;
                    }
                    if first.is_none() && gap > 10.0 * zero && inside {
                        first = Some((s, off));
                    }
                }
            }
            Ok(EdgeSide::Together(t)) => {
                let read =
                    usize::from(t.against().params == b.params && t.against().from == b.from) ^ 1;
                let ends = t.part().known();
                let reach = ends
                    .iter()
                    .map(|k| {
                        // A closed edge's joint is its start.
                        let near = (k.point() - edges[read].start()).norm() < 1e-13;
                        if near {
                            0.0
                        } else {
                            nearest(k.point(), edges[read], &coarse[read]).0
                        }
                    })
                    .fold(0.0, f64::max);
                for k in 0..=300 {
                    let q = edges[read]
                        .carrier
                        .eval(along(edges[read], reach * f64::from(k) / 300.0));
                    let gap = nearest(q, edges[1 - read], &coarse[1 - read]).1;
                    if gap > slack {
                        wrong.push(format!(
                            "{name}: together and {gap:e} off; {reach} {ends:?} {a:?} {b:?}"
                        ));
                        break;
                    }
                }
            }
            // Both edges lie in the face.
            Ok(EdgeSide::Over(_) | EdgeSide::Level(_)) => wrong.push(format!("{name}: over")),
            _ => {}
        }
    }
    let answered = |word: &str| {
        let told = tally.iter().filter(|(k, _)| k.ends_with(word));
        told.map(|(_, n)| n).sum::<usize>()
    };
    let all = tally.values().sum::<usize>();
    assert!(
        2 * (answered("clear") + answered("together")) > all,
        "{tally:#?}"
    );
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(20)]
    );
}

/// **An edge that dips past the zero up to a crease is on no side there**:
/// it stands `4.1ε` above a line, falls to `1.8ε` under it at a crease a
/// half of the way out, and climbs. The middle of its first piece and the
/// bend alone would accept it: the slope there tells.
#[test]
fn a_dip_that_ends_at_a_crease_is_read() {
    let e = ZERO;
    // Over the first half, y = 18.2ε·s − 20ε·s², s from 0 to 1.
    let points = [
        (0.0, 0.0),
        (0.25, 9.1 * e),
        (0.5, -1.8 * e),
        (0.75, 50.0 * e),
        (1.0, 100.0 * e),
    ];
    let creased = net(
        vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
        points.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec(),
    );
    let answer = read(&creased, &line(0.0, 2.0));
    assert!(
        matches!(answer, Err(EdgeSideRefusal::InBand(_))),
        "{answer:?}"
    );
}

/// **A departure is asked one question from either end**: an arc of all
/// but `gap` of a turn leaves a plane by each of its ends, and both ends
/// are meetings of it. Each has a side while the end stands within the
/// band's zero of the plane: in the band, the ends are not asked to be one
/// point. An end that stands in the band's gap off the plane is a meeting
/// the crossing reading does not decide, and the departure from it is read by
/// a point known clear, the arc up to it on that side of the plane.
#[test]
fn a_nearly_closed_arc_departs_by_both_ends() {
    use crate::curve_face::carrier_distance::{ANY_READING, Departed, departed};
    let up = Vec3::unit_z();
    let floor = plane(Point3::origin(), up);
    let mut wrong = Vec::new();
    // At a gap of 50ε the arc's far end stands 2.5ε off the plane.
    for gap in [0.0, 0.5, 5.0, 50.0] {
        // A unit circle leaving the plane at 0.05.
        let (s, c) = 0.05f64.sin_cos();
        let ahead = Vec3::unit_x() * c + up * s;
        let inward = up * c - Vec3::unit_x() * s;
        let circle = Curve3::circle(
            Point3::origin() + inward,
            ahead.cross(inward),
            Size::fixture(1.0),
            -inward,
        );
        let params = (0.0, std::f64::consts::TAU - gap * ZERO);
        for from in [SpanEnd::Start, SpanEnd::Stop] {
            let span = crate::curve_pair::Span::new(&circle, params);
            let read = departed(ANY_READING, &span, from, &floor, band());
            // It climbs from its start, and comes back to its end from under.
            let leaves = match from {
                SpanEnd::Start => NonzeroSign::Positive,
                SpanEnd::Stop => NonzeroSign::Negative,
            };
            if !matches!(&read, Ok(Departed::Off { side, .. }) if *side == leaves) {
                wrong.push(format!("gap {gap}ε, {from:?}: {read:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The torus of radii 2 and `small`, the left of `b` at the foot of the
/// known point on it, and how far left of `b` that point stands.
fn known_left_of_its_foot(small: f64, a: &Edge, b: &Edge) -> (f64, f64, Clear<f64>) {
    let normal = |q: Point3<f64>| {
        let radial = Vec3::new(q.x, q.y, 0.0).normalize();
        (q - (Point3::origin() + radial * 2.0)).normalize()
    };
    let torus = Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(2.0, small, geom_core::Tol::witness()),
    };
    let answer = read_on(&torus, normal(a.start()), a, b);
    let Ok(EdgeSide::Clear(clear)) = answer else {
        panic!("{answer:?}");
    };
    let known = clear.known().point().point();
    let coarse = |e: &Edge| -> Vec<_> {
        (0..=1500)
            .map(|k| e.carrier.eval(along(e, f64::from(k) / 1500.0)))
            .collect()
    };
    let (read, other) = if nearest(known, a, &coarse(a)).1 < 1e-12 {
        (a, b)
    } else {
        (b, a)
    };
    let (s, gap) = nearest(known, other, &coarse(other));
    let t = along(other, s);
    let foot = other.carrier.eval(t);
    let left = (known - foot).dot(normal(foot).cross(other.heading(t)));
    (if std::ptr::eq(read, a) { left } else { -left }, gap, clear)
}

/// An oblique circle of the torus, `P(t)` from its own frame, turned by
/// `turn` about the axis; `way` its mirror's.
fn oblique(small: f64, way: f64, turn: f64) -> Curve3<f64> {
    let sin = small / 2.0;
    let cos = (1.0 - sin * sin).sqrt();
    let (s, c) = turn.sin_cos();
    let about = |v: Vec3<f64>| Vec3::new(c * v.x - s * v.y, s * v.x + c * v.y, v.z);
    let u = about(Vec3::unit_x());
    let axis = about(Vec3::new(0.0, -way * sin, cos));
    Curve3::circle(Point3::origin() + u * small, axis, Size::fixture(2.0), u)
}

/// **What the sine loses within a piece is shown**: two oblique circles of
/// a torus of radii 2 and 0.2677, the shorter run to where the longer's
/// plane meets the face at a sine of 0.476. There its point stands on the
/// other side of the edge than the two leave on.
#[test]
fn a_known_point_is_no_further_round_a_tube_than_the_wall_is_square() {
    let (small, t) = (0.2677007692597737, 2.8128372503088284);
    let first = oblique(small, 1.0, 0.0);
    let p = first.eval(t);
    let second = oblique(small, -1.0, 2.0 * p.y.atan2(p.x));
    let a = EdgeRun {
        carrier: first,
        params: (t, 4.338324067518325),
        from: SpanEnd::Start,
    };
    let b = EdgeRun {
        carrier: second,
        params: (-t, 3.470348056870758),
        from: SpanEnd::Start,
    };
    assert!((a.start() - b.start()).norm() < 1e-14);
    let (left, gap, clear) = known_left_of_its_foot(small, &a, &b);
    let told = clear.side() == NonzeroSign::Positive;
    assert_eq!(left > 0.0, told, "{left:e} left, {gap} off");
}

/// **A known point stands on the side told**: a parallel of a torus of
/// radii 2 and 0.1177 against an oblique circle, both long. It leaves on
/// the circle's right, and at its own end, two tube radii off, stands to
/// its left, where the wall is square to the face throughout.
#[test]
fn a_known_point_stands_on_the_side_told() {
    let (small, t) = (0.11766246974984132, 2.796451964690893);
    let b = EdgeRun {
        carrier: oblique(small, 1.0, 0.0),
        params: (t, t + std::f64::consts::TAU),
        from: SpanEnd::Start,
    };
    let p = b.start();
    let u = Vec3::new(p.x, p.y, 0.0);
    let centre = Point3::new(0.0, 0.0, p.z);
    let a = EdgeRun {
        carrier: Curve3::circle(centre, Vec3::unit_z(), Size::fixture(u.norm()), u),
        params: (0.0, 3.6479411640911694),
        from: SpanEnd::Start,
    };
    let (left, gap, clear) = known_left_of_its_foot(small, &a, &b);
    let told = clear.side() == NonzeroSign::Positive;
    assert_eq!(left > 0.0, told, "{left:e} left, {gap} off");
}

/// The same points left the same way, stored from another start: along the
/// other way, a conic's zero elsewhere.
fn again(e: &Edge, span: f64) -> Edge {
    let at = e.start();
    let ahead = e.heading(e.outward().0);
    match &e.carrier {
        Curve3::Line(_) => straight(at, ahead, span, true),
        Curve3::Circle(c) => {
            let v = c.frame().axis_unit().get().cross(c.u_ref());
            let r = c.radius_size().get();
            let centre = c.frame().origin();
            conic((centre, v * r, c.u_ref() * r), at, ahead, span, true)
        }
        Curve3::Ellipse(c) => {
            let v = c.frame().axis_unit().get().cross(c.frame().u_ref());
            let (u, v) = (c.frame().u_ref() * -c.semi_u(), v * c.semi_v());
            conic((c.frame().origin(), u, v), at, ahead, span, true)
        }
        _ => EdgeRun {
            params: (0.0, span),
            ..e.clone()
        },
    }
}

/// **One edge stated twice runs together**, on a plane and on each curved
/// face its kind occurs on, whichever of the two is the longer: a rim's two
/// copies where a peg fills a bore, an oblique cut's, a ruling's.
#[test]
fn an_edge_stated_twice_runs_together_on_every_face() {
    let (o, up, out) = (Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let (side, p) = (Vec3::unit_y(), Point3::new(1.0, 0.0, 0.0));
    let floor = |at| plane(at, up);
    let cone = Surface::Cone {
        frame: geom::Frame::new(o, up, out),
        half_angle: geom::HalfAngle::fixture(std::f64::consts::FRAC_PI_4),
    };
    let on_cone = Point3::new(1.0, 0.0, 1.0);
    let cone_out = (out - up).normalize();
    let torus = Surface::Torus {
        frame: geom::Frame::new(o, up, out),
        ring: geom::RingTorus::fixture(0.7, 0.3, geom_core::Tol::witness()),
    };
    let rim = |at: Point3<f64>, ahead| {
        let centre = Point3::new(0.0, 0.0, at.z);
        conic((centre, out, side), at, ahead, 2.5, false)
    };
    let m = (up + out * 0.6).normalize();
    let shaft_cut = conic(cylinder_cut(p, m).unwrap(), p, side, 2.5, false);
    let cone_ellipse = cone_cut(
        on_cone,
        (up + out * 0.3).normalize(),
        std::f64::consts::FRAC_PI_4,
    );
    let cone_section = conic(cone_ellipse.unwrap(), on_cone, side, 2.5, false);
    let flat_ellipse = conic((o, out, side * 0.4), p, side, 2.5, false);
    let bump = polynomial([[0.0; 3], [1.0, 0.1, 0.0], [0.0, 0.4, 0.0], [0.0, -0.3, 0.0]]);
    let twisted = polynomial([[0.0; 3], [1.0, 0.1, 0.0], [0.0, 0.4, 0.1], [0.0, 0.0, 0.4]]);
    let saddle = {
        let at = |x: f64, y: f64| Point3::new(x, y, x * y);
        ruled([at(-2.0, -2.0), at(-2.0, 2.0), at(2.0, -2.0), at(2.0, 2.0)])
    };
    let poses = [
        ("line, plane", floor(p), up, straight(p, side, 2.5, false)),
        (
            "line, cylinder",
            unit_cylinder(),
            out,
            straight(p, up, 2.5, false),
        ),
        (
            "line, cone",
            cone.clone(),
            cone_out,
            straight(on_cone, out + up, 2.5, false),
        ),
        ("circle, plane", floor(p), up, rim(p, side)),
        ("circle, cylinder", unit_cylinder(), out, rim(p, side)),
        ("circle, cone", cone.clone(), cone_out, rim(on_cone, side)),
        ("circle, sphere", unit_sphere(), out, rim(p, side)),
        ("circle, torus", torus, out, rim(p, side)),
        ("ellipse, plane", floor(p), up, flat_ellipse),
        ("ellipse, cylinder", unit_cylinder(), out, shaft_cut),
        ("ellipse, cone", cone, cone_out, cone_section),
        ("spline, plane", floor(o), up, bump),
        ("spline, saddle", saddle, up, twisted),
    ];
    for (name, surface, n, first) in poses {
        let (near, far) = first.outward();
        for share in [0.7, 1.0] {
            let second = again(&first, (far - near) * share);
            for (a, b) in [(&first, &second), (&second, &first)] {
                for normal in [n, -n] {
                    let answer = read_on(&surface, normal, a, b);
                    assert!(
                        matches!(answer, Ok(EdgeSide::Together(_))),
                        "{name}, {share} of it: {answer:?}"
                    );
                }
            }
        }
    }
}

/// **An edge that leaves the face over the other is to neither side of
/// it**: a circle standing on a plate against a line and a circle in it,
/// and on a shaft and a ball against their rims, `tilt` off the wall. Where
/// it leans, or the edge under it bends away, it leaves to that side. Stored
/// either way it answers alike.
#[test]
fn a_circle_kissing_a_face_stands_over_the_edge_it_leaves_along() {
    let (o, up, out) = (Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let (side, p) = (Vec3::unit_y(), Point3::new(1.0, 0.0, 0.0));
    let rim = |span| conic((o, out, side), p, side, span, false);
    let floor = plane(p, up);
    // How far each bends to its left, a square metre out.
    let bases = [
        (
            "line on a plate",
            0.0,
            floor.clone(),
            up,
            straight(p, side, 1.0, false),
        ),
        ("circle on a plate", 0.5, floor, up, rim(1.0)),
        (
            "ruling on a shaft",
            0.0,
            unit_cylinder(),
            out,
            straight(p, up, 1.0, false),
        ),
        ("rim on a shaft", 0.0, unit_cylinder(), out, rim(1.0)),
        ("circle on a ball", 0.0, unit_sphere(), out, rim(1.0)),
    ];
    for (name, bend, surface, n, base) in bases {
        let ahead = base.heading(base.outward().0);
        let left = n.cross(ahead);
        for tilt in [0.0, 0.3, -0.3] {
            for back in [false, true] {
                let leans = f64::sin(tilt) / (2.0 * 0.4) - bend;
                let toward = n * f64::cos(tilt) + left * f64::sin(tilt);
                let standing = conic(
                    (p + toward * 0.4, -toward * 0.4, ahead * 0.4),
                    p,
                    ahead,
                    1.5,
                    back,
                );
                let want = |flip: bool| match (leans == 0.0, (leans > 0.0) != flip) {
                    (true, _) => "over",
                    (_, true) => "left",
                    (_, false) => "right",
                };
                for flip in [false, true] {
                    let answer = if flip {
                        read_on(&surface, n, &base, &standing)
                    } else {
                        read_on(&surface, n, &standing, &base)
                    };
                    let got = match &answer {
                        Ok(EdgeSide::Over(_)) => "over",
                        Ok(EdgeSide::Clear(c)) if c.side() == NonzeroSign::Positive => "left",
                        Ok(EdgeSide::Clear(_)) => "right",
                        _ => "neither",
                    };
                    assert_eq!(
                        got,
                        want(flip),
                        "{name}, {tilt}, {back}, {flip}: {answer:?}"
                    );
                }
            }
        }
    }
}

/// **Two oblique cuts of one shaft leave their common point to a side**,
/// which neither a common plane nor a wall square to the other's bears:
/// each lies in its own plane.
#[test]
fn two_oblique_cuts_of_a_shaft_read_their_side() {
    // The second pair's lower cut leans too far out of square to the shaft
    // for its plane to be a wall.
    cuts_read_their_side(&[(0.0, 0.2, -0.1), (0.0, 0.2, 2.5)]);
}

/// The same of cuts leaving farther apart, and of two steep ones.
#[test]
fn two_oblique_cuts_far_apart_read_their_side() {
    cuts_read_their_side(&[
        (-0.3, 0.3, -0.1),
        (0.1, 0.9, -0.1),
        (1.9, 2.6, -0.1),
        (-0.3, 0.3, -2.5),
    ]);
}

/// Pairs of cuts through one point of the unit shaft, the lower's and the
/// higher's rise along it and the lower's lean.
fn cuts_read_their_side(pairs: &[(f64, f64, f64)]) {
    let (p, out, side) = (Point3::new(1.0, 0.0, 0.0), Vec3::unit_x(), Vec3::unit_y());
    let cut = |rise: f64, lean: f64, back| {
        let ahead = (side + Vec3::unit_z() * rise).normalize();
        let m = ahead.cross(out + side.cross(out) * lean).normalize();
        conic(cylinder_cut(p, m).unwrap(), p, ahead, 1.0, back)
    };
    for &(low, high, lean) in pairs {
        for back in [false, true] {
            let (a, b) = (cut(high, 0.2, back), cut(low, lean, false));
            for (n, sign) in [(out, NonzeroSign::Positive), (-out, NonzeroSign::Negative)] {
                for (a, b, sign) in [(&a, &b, sign), (&b, &a, sign.flip())] {
                    let answer = read_on(&unit_cylinder(), n, a, b);
                    assert!(
                        matches!(&answer, Ok(EdgeSide::Clear(c)) if c.side() == sign),
                        "{low} and {high}, {lean}: {answer:?}"
                    );
                }
            }
        }
    }
}

/// How far the point known stands from its foot, the nearest point of the
/// other of two rims, to the side answered: across that rim there, along
/// the wall whose normal `normal` gives.
fn beside_its_foot(
    clear: &Clear<f64>,
    [x, y]: [&EdgeRun<f64>; 2],
    normal: impl Fn(Point3<f64>) -> Vec3<f64>,
) -> f64 {
    let q = clear.known().point().point();
    let against = clear.known().against();
    let reads_first = (against.carrier.eval(0.0) - y.carrier.eval(0.0)).norm() < 1e-12;
    let other = if reads_first { y } else { x };
    let mut t = other.outward().0;
    for _ in 0..60 {
        let heading = other.carrier.deriv(t);
        t += (q - other.carrier.eval(t)).dot(heading) / heading.dot(heading);
    }
    let foot = other.carrier.eval(t);
    let beside = (q - foot).dot(normal(foot).cross(other.heading(t)));
    if (clear.side() == NonzeroSign::Positive) == reads_first {
        beside
    } else {
        -beside
    }
}

/// The rims of two shafts that touch along a line, of each two `radii` and
/// cut at each two of `slopes`: the cuts cross on the line, and the rims
/// leave it on either shaft's wall with the steeper on its own side,
/// whichever of the two is the steeper. The walls part from each other
/// farther out, where a rim's point stands over the other wall's more than
/// beside it.
fn rims_part_as_they_slope(radii: &[(f64, f64)], slopes: &[f64]) {
    let touch = Point3::new(2.0, 0.0, 0.0);
    // A cut `z = y·tan t` of the shaft of radius `r` reaching the touch.
    let rim = |r: f64, t: f64, way: f64| {
        let (axis, along) = (
            Vec3::new(0.0, -t.sin(), t.cos()),
            Vec3::new(0.0, t.cos(), t.sin()),
        );
        let frame = geom::Frame::new(touch - Vec3::unit_x() * r, axis * way, along * way);
        // The frame's seam is a quarter turn on from the touch.
        let conic = geom::Ellipse::new(frame, Size::fixture(r / t.cos()), Size::fixture(r));
        EdgeRun {
            carrier: Curve3::Ellipse(conic),
            params: (-core::f64::consts::FRAC_PI_2, 0.0),
            from: SpanEnd::Start,
        }
    };
    for &(small, big) in radii {
        for &a in slopes {
            for &b in slopes.iter().filter(|&&b| (a - b).abs() > 1e-3) {
                for way in [1.0, -1.0] {
                    let (first, second) = (rim(small, a, way), rim(big, b, way));
                    for r in [small, big] {
                        let wall = Surface::Cylinder {
                            frame: geom::Frame::new(
                                touch - Vec3::unit_x() * r,
                                Vec3::unit_z(),
                                Vec3::unit_x(),
                            ),
                            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
                        };
                        let what = format!(
                            "radii {small} and {big} cut at {a} and {b}, toward {way}, on the \
                             wall of {r}"
                        );
                        let want = if a > b {
                            NonzeroSign::Positive
                        } else {
                            NonzeroSign::Negative
                        };
                        for (x, y, want) in
                            [(&first, &second, want), (&second, &first, want.flip())]
                        {
                            match read_on(&wall, Vec3::unit_x(), x, y) {
                                Ok(EdgeSide::Clear(clear)) => {
                                    assert_eq!(clear.side(), want, "{what}");
                                    let stood = beside_its_foot(&clear, [x, y], |p| {
                                        Vec3::new(p.x - (touch.x - r), p.y, 0.0) * r.recip()
                                    });
                                    assert!(stood > 0.0, "{what}: known {stood} beside");
                                }
                                // 60° or more apart, the directions order
                                // them.
                                Ok(EdgeSide::Apart) if (a - b).abs() > 1.04 => {}
                                got => panic!("{what}: {got:?}"),
                            }
                        }
                    }
                }
            }
        }
    }
}

/// **Two rims cut a little apart in slope part as they slope**
/// ([`rims_part_as_they_slope`]), at one pair of slopes.
#[test]
fn two_rims_cut_a_little_apart_on_touching_shafts_part_as_they_slope() {
    rims_part_as_they_slope(&[(1.0, 2.0)], &[0.45, 0.5]);
}

/// **Two rims part as they slope at any two slopes**
/// ([`rims_part_as_they_slope`]).
#[test]
fn two_rims_cut_at_two_slopes_on_touching_shafts_part_as_they_slope() {
    let slopes = [-0.4, -0.3, 0.0, 0.2, 0.3, 0.45, 0.5, 0.6, 1.0];
    rims_part_as_they_slope(&[(1.0, 2.0), (0.3, 2.0), (1.0, 1.2)], &slopes);
}

/// **Two edges that end before they stand clear are still to neither side**:
/// the slant sections of two shafts that touch along a ruling, out of a
/// point of it, part along the faces' normal alone and by twice the square
/// of how far up the ruling they run. Short, they are together; long, one is
/// over the other; and between, neither is told, and the side is.
#[test]
fn two_short_sections_of_touching_shafts_are_to_neither_side() {
    use core::f64::consts::FRAC_PI_2;
    let (r, slant) = (0.5, Vec3::new(0.0, 1.0, 1.0).normalize());
    let section = |middle: f64, out: Vec3<f64>, rise: f64| {
        let (major, minor) = (r * 2f64.sqrt(), r);
        let ellipse = Curve3::ellipse(
            Point3::new(middle, 0.0, 0.0),
            slant.cross(out),
            Size::fixture(major),
            Size::fixture(minor),
            slant,
        );
        // At a quarter turn it is on the ruling, and runs up before it.
        EdgeRun {
            carrier: ellipse.unwrap(),
            params: (FRAC_PI_2 - rise / r, FRAC_PI_2),
            from: SpanEnd::Stop,
        }
    };
    let shaft = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    };
    for (apart, says) in [
        (0.5, "together"),
        (1.8, "level"),
        (7.0, "level"),
        (50.0, "over"),
    ] {
        let rise = (apart * ZERO / 2.0).sqrt();
        let one = section(0.0, Vec3::unit_x(), rise);
        let other = section(2.0 * r, -Vec3::unit_x(), rise);
        for (a, b) in [(&one, &other), (&other, &one)] {
            let read = read_on(&shaft, Vec3::unit_x(), a, b);
            let said = match &read {
                Ok(EdgeSide::Together(_)) => "together",
                Ok(EdgeSide::Level(_)) => "level",
                Ok(EdgeSide::Over(_)) => "over",
                _ => "something else",
            };
            assert_eq!(said, says, "{apart}ε apart: {read:?}");
        }
    }
}
