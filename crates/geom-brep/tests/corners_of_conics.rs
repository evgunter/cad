//! **Corners of lines, circles and ellipses in one plane**, bending either
//! way, stored either way, at any size, against an order read off the edges'
//! own points; and closed circles that kiss.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_brep::claim::corner::{Bound, Holds, corner_holds};
use geom_brep::claim::edge::{EdgeRun, EdgeSide, EdgeSideRefusal, FaceAt, edge_side};
use geom_brep::curve_pair::SpanEnd;
use geom_core::{Band, Point3, Size, Vec3};
use test_utils::fuzz;

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

type Edge = EdgeRun<f64>;

fn plane() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// What an edge out of the origin is made of.
#[derive(Clone, Copy, Debug)]
struct Spec {
    /// Its direction out of the origin, off the x axis.
    tilt: f64,
    /// Its curvature at the origin, positive bending left; zero a line.
    bend: f64,
    /// For an ellipse, its semi-axis along the tangent over the one across;
    /// `1.0` a circle.
    stretch: f64,
    /// Its span in its own parameter.
    span: f64,
    /// Whether it is stored arriving at the origin.
    arrives: bool,
}

fn build(spec: Spec) -> Edge {
    let u = Vec3::new(spec.tilt.cos(), spec.tilt.sin(), 0.0);
    let left = Vec3::new(-spec.tilt.sin(), spec.tilt.cos(), 0.0);
    let way = if spec.arrives { -1.0 } else { 1.0 };
    let (params, from) = if spec.arrives {
        ((-spec.span, 0.0), SpanEnd::Stop)
    } else {
        ((0.0, spec.span), SpanEnd::Start)
    };
    let carrier = if spec.bend == 0.0 {
        Curve3::line(Point3::origin(), geom_core::UnitVec3::squared(u * way))
    } else {
        let side = spec.bend.signum();
        // Curvature at the origin is `across / along²`.
        let across = spec.stretch * spec.stretch / spec.bend.abs();
        let along = across / spec.stretch;
        let to_origin = left * -side;
        let centre = Point3::origin() - to_origin * across;
        let axis = Vec3::unit_z() * (side * way);
        if spec.stretch == 1.0 {
            Curve3::circle(centre, axis, Size::fixture(across), to_origin)
        } else {
            let frame = geom::Frame::new(centre, axis, to_origin);
            Curve3::Ellipse(geom::Ellipse::new(
                frame,
                Size::fixture(across),
                Size::fixture(along),
            ))
        }
    };
    EdgeRun {
        carrier,
        params,
        from,
    }
}

/// The edge's point at `share` of its span, out from the origin.
fn point(edge: &Edge, share: f64) -> Vec3<f64> {
    let (near, far) = match edge.from {
        SpanEnd::Start => edge.params,
        SpanEnd::Stop => (edge.params.1, edge.params.0),
    };
    edge.carrier.eval(near + (far - near) * share) - Point3::origin()
}

/// The edge's polar angle at each of a ladder of distances from the
/// origin, while it runs away from the origin and has turned under about
/// 50°.
struct Polar {
    upto: f64,
    spec: Spec,
    edge: Edge,
}

impl Polar {
    fn of(spec: Spec) -> Self {
        let edge = build(spec);
        // The share by which it has turned 50°, or its end.
        let turn = if spec.bend == 0.0 {
            1.0
        } else {
            // The parameter is an angle on a conic: under 0.5 of it keeps
            // an ellipse of stretch up to 3 inside 60° of turn.
            (0.5 / spec.span).min(1.0)
        };
        let upto = point(&edge, turn).norm();
        Self { upto, spec, edge }
    }

    fn angle(&self, r: f64) -> f64 {
        let top = if self.spec.bend == 0.0 {
            1.0
        } else {
            (0.5 / self.spec.span).min(1.0)
        };
        let (mut lo, mut hi) = (0.0_f64, top);
        for _ in 0..80 {
            let mid = f64::midpoint(lo, hi);
            if point(&self.edge, mid).norm() < r {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let p = point(&self.edge, hi);
        p.y.atan2(p.x)
    }
}

fn wrap(x: f64) -> f64 {
    (x + 7.0 * std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI
}

/// Whether `p` first stands clear of `q` on its left: `None` where the two
/// do not part by twenty zeros inside the part read, or stand off the
/// other way by half a zero before they do.
fn left_of(p: &Polar, q: &Polar) -> Option<bool> {
    let tangents = wrap(p.spec.tilt - q.spec.tilt);
    let upto = p.upto.min(q.upto);
    // Far from a tie at any size here: the edges are a twentieth of a
    // zero apart within a millionth of their part.
    if tangents.abs() > 0.2 {
        if tangents.abs() > 3.0 {
            return None;
        }
        return Some(tangents > 0.0);
    }
    let mut against = false;
    for k in 0..=600 {
        let r = upto * 10.0_f64.powf(f64::from(k) / 50.0 - 12.0);
        let gap = wrap(p.angle(r) - q.angle(r)) * r;
        if gap.abs() > 20.0 * ZERO {
            return (!against || (gap > 0.0) == against_side(p, q, r)).then_some(gap > 0.0);
        }
        if gap.abs() > 0.5 * ZERO {
            against = true;
        }
    }
    None
}

/// The side `p` stood off `q` on before `r`, where it stood off by over
/// half a zero only one way; else the side opposite the one at `r`, so the
/// caller answers nothing.
fn against_side(p: &Polar, q: &Polar, r: f64) -> bool {
    let upto = p.upto.min(q.upto);
    let at = wrap(p.angle(r) - q.angle(r)) > 0.0;
    for k in 0..=600 {
        let s = upto * 10.0_f64.powf(f64::from(k) / 50.0 - 12.0);
        if s >= r {
            break;
        }
        let gap = wrap(p.angle(s) - q.angle(s)) * s;
        if gap.abs() > 0.5 * ZERO && (gap > 0.0) != at {
            return !at;
        }
    }
    at
}

/// Whether the edge is inside the corner swept counterclockwise from
/// `first` to `second`, by two of the three turns round it.
fn inside(edge: &Polar, first: &Polar, second: &Polar) -> Option<bool> {
    let turns = [
        left_of(edge, first)?,
        left_of(second, edge)?,
        left_of(first, second)?,
    ];
    match turns.iter().filter(|&&l| l).count() {
        2 => Some(true),
        1 => Some(false),
        // All three left is a whole turn in three wide steps: inside. All
        // three right is the same seen from below: outside.
        3 => wide_all(edge, first, second).then_some(true),
        _ => wide_all(edge, first, second).then_some(false),
    }
}

fn wide_all(edge: &Polar, first: &Polar, second: &Polar) -> bool {
    let apart = |a: &Polar, b: &Polar| wrap(a.spec.tilt - b.spec.tilt).abs() > 0.2;
    apart(edge, first) && apart(second, edge) && apart(first, second)
}

fn read(edge: &Edge, first: &Edge, second: &Edge, up: f64) -> Result<Holds, EdgeSideRefusal> {
    let surface = plane();
    let face = FaceAt {
        surface: &surface,
        normal: Vec3::unit_z() * up,
    };
    corner_holds(edge, [first, second], face, band())
}

fn turned(holds: Holds) -> Holds {
    match holds {
        Holds::In => Holds::Out,
        Holds::Out => Holds::In,
        Holds::Along(Bound::First) => Holds::Along(Bound::Second),
        Holds::Along(Bound::Second) => Holds::Along(Bound::First),
        Holds::Over(Bound::First) => Holds::Over(Bound::Second),
        Holds::Over(Bound::Second) => Holds::Over(Bound::First),
        Holds::Level(Bound::First, why) => Holds::Level(Bound::Second, why),
        Holds::Level(Bound::Second, why) => Holds::Level(Bound::First, why),
        Holds::OneBound => Holds::OneBound,
    }
}

/// **A corner of lines, circles and ellipses reads as its edges stand**,
/// bending either way, stored either way, from a millimetre to a
/// kilometre, close by their tangents or not; the rest of the turn reads
/// the other way, and so does the same corner about the opposite normal.
/// No answer is wrong; how many answered and how many refused, of `cases`.
fn conics(mut run: fuzz::Rng, cases: usize) -> [usize; 2] {
    let (mut answered, mut refused) = (0, 0);
    for case in 0..cases {
        let size = 10.0_f64.powf(run.range(-3.0, 3.0));
        let base = run.range(-3.1, 3.1);
        let mut one = || {
            let spread = match run.below(4) {
                0 => 0.0,
                1 => 10.0_f64.powf(run.range(-9.0, -3.0)),
                _ => 10.0_f64.powf(run.range(-3.0, 0.5)),
            };
            let tilt = base + spread * run.range(-1.0, 1.0);
            let kind = run.below(4);
            let bend = match kind {
                0 => 0.0,
                _ => run.range(0.2, 3.0) / size * if run.below(2) == 0 { 1.0 } else { -1.0 },
            };
            let stretch = if kind == 3 { run.range(0.4, 3.0) } else { 1.0 };
            let span = if kind == 0 {
                size * run.range(0.1, 2.0)
            } else {
                run.range(0.05, 3.0)
            };
            Spec {
                tilt,
                bend,
                stretch,
                span,
                arrives: run.below(2) == 0,
            }
        };
        let specs = [one(), one(), one()];
        let [edge, first, second] = specs.map(Polar::of);
        let Some(expected) = inside(&edge, &first, &second) else {
            continue;
        };
        let expected = if expected { Holds::In } else { Holds::Out };
        let got = read(&edge.edge, &first.edge, &second.edge, 1.0);
        let rest = read(&edge.edge, &second.edge, &first.edge, 1.0);
        let below = read(&edge.edge, &second.edge, &first.edge, -1.0);
        let say = || format!("case {case}: {specs:#?}\n{}", fuzz::replay());
        for (name, got, expected) in [
            ("the corner", got, expected),
            ("the rest of the turn", rest, turned(expected)),
            ("about the opposite normal", below, expected),
        ] {
            match got {
                Ok(got) => {
                    assert_eq!(got, expected, "{name}, {}", say());
                    answered += 1;
                }
                Err(_) => refused += 1,
            }
        }
    }
    [answered, refused]
}

#[test]
fn a_corner_of_conics_reads_as_its_edges_stand() {
    let run = fuzz::start("a_corner_of_conics_reads_as_its_edges_stand");
    conics(run, fuzz::scaled(40));
}

/// Most corners of conics are answered.
#[test]
fn a_corner_of_conics_is_read() {
    let [answered, refused] = conics(fuzz::pinned("a_corner_of_conics_is_read", 0x9905), 12);
    assert!(
        answered > 12 && answered > 2 * refused,
        "{answered}, {refused}"
    );
}

/// A whole circle through the origin, centre `side` of the x axis, as it
/// leaves along `+x` (`arrives` false) or along `-x`.
fn whole_circle(radius: f64, above: bool, arrives: bool) -> Edge {
    let side = if above { 1.0 } else { -1.0 };
    let centre = Point3::new(0.0, side * radius, 0.0);
    let to_origin = Vec3::new(0.0, -side, 0.0);
    // Leaving along +x with the centre on the left is counterclockwise.
    let carrier = Curve3::circle(
        centre,
        Vec3::unit_z() * side,
        Size::fixture(radius),
        to_origin,
    );
    EdgeRun {
        carrier,
        params: (0.0, std::f64::consts::TAU),
        from: if arrives {
            SpanEnd::Stop
        } else {
            SpanEnd::Start
        },
    }
}

/// **Closed circles that kiss at a vertex**: a disc's corner there, a half
/// turn between the two ends of its own circle, holds both ends of a
/// smaller circle inside it tangent there and neither end of a larger one
/// or of one outside; at a millimetre, a metre and a kilometre, about
/// either normal.
#[test]
fn a_discs_corner_holds_a_smaller_kissing_circle() {
    for size in [1e-3, 1.0, 1e3] {
        for ratio in [0.999, 0.5, 0.01, 1.001, 2.0, 100.0] {
            for above in [true, false] {
                // The disc above the x axis, counterclockwise about +z: its
                // corner at the origin sweeps from +x round to -x.
                let bounds = [
                    whole_circle(size, true, false),
                    whole_circle(size, true, true),
                ];
                let kissing = size * ratio;
                for arrives in [false, true] {
                    let edge = whole_circle(kissing, above, arrives);
                    let expected = if above && ratio < 1.0 {
                        Holds::In
                    } else {
                        Holds::Out
                    };
                    let say =
                        format!("size {size}, ratio {ratio}, above {above}, arrives {arrives}");
                    let got = read(&edge, &bounds[0], &bounds[1], 1.0);
                    assert_eq!(got, Ok(expected), "{say}");
                    let rest = read(&edge, &bounds[1], &bounds[0], 1.0);
                    assert_eq!(rest, Ok(turned(expected)), "the rest, {say}");
                    let below = read(&edge, &bounds[1], &bounds[0], -1.0);
                    assert_eq!(below, Ok(expected), "from below, {say}");
                }
            }
        }
    }
}

/// **Antisymmetry of the pair reading on conics either way round**: the
/// second against the first answers the other side, or both refuse.
#[test]
fn a_pair_of_conics_reads_the_other_side_the_other_way() {
    let mut run = fuzz::start("a_pair_of_conics_reads_the_other_side_the_other_way");
    let surface = plane();
    let face = FaceAt {
        surface: &surface,
        normal: Vec3::unit_z(),
    };
    for case in 0..fuzz::scaled(60) {
        let size = 10.0_f64.powf(run.range(-3.0, 3.0));
        let base = run.range(-3.1, 3.1);
        let mut one = || {
            let tilt = base + 10.0_f64.powf(run.range(-9.0, -0.5)) * run.range(-1.0, 1.0);
            let kind = run.below(3);
            Spec {
                tilt,
                bend: if kind == 0 {
                    0.0
                } else {
                    run.range(0.2, 3.0) / size * if run.below(2) == 0 { 1.0 } else { -1.0 }
                },
                stretch: if kind == 2 { run.range(0.4, 3.0) } else { 1.0 },
                span: if kind == 0 {
                    size * run.range(0.1, 2.0)
                } else {
                    run.range(0.05, 6.0)
                },
                arrives: run.below(2) == 0,
            }
        };
        let specs = [one(), one()];
        let [a, b] = specs.map(build);
        let side = |r: Result<EdgeSide<f64>, EdgeSideRefusal>| match r {
            Ok(EdgeSide::Clear(c)) => Some(c.side() == geom_core::NonzeroSign::Positive),
            _ => None,
        };
        let (ab, ba) = (
            edge_side(&a, &b, face, band()),
            edge_side(&b, &a, face, band()),
        );
        assert_eq!(
            std::mem::discriminant(&ab.as_ref().map(std::mem::discriminant).map_err(|_| ())),
            std::mem::discriminant(&ba.as_ref().map(std::mem::discriminant).map_err(|_| ())),
            "case {case}: one way answers and the other refuses: {ab:?}\n{ba:?}\n{specs:#?}\n{}",
            fuzz::replay()
        );
        if let (Some(x), Some(y)) = (side(ab), side(ba)) {
            assert_ne!(x, y, "case {case}: {specs:#?}\n{}", fuzz::replay());
        }
    }
}
