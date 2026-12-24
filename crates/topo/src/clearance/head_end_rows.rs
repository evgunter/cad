//! **Where a head ends on an edge whose speed varies** (`super::head_to`),
//! against the described unit cube's top face, from either end of the edge
//! and at either body scalar: past the band by the rows' own bar
//! ([`head_least`]), within the level, no point of it past the level, and
//! with a rest that reads what the edge does there.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Curve3;
use geom_brep::RunEdge;
use geom_core::{Band, Interval, Point3, Tol, Vec3, spline::KnotVector};

use super::rows::{cube_top, on_body};
use super::{HeadStop, Read, Within, head_least, head_level, read_to_face, within_band_from};
use crate::injective::near_run::PartAt;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// How far a point stands from the unit cube's top face.
fn off_top(p: Point3<f64>) -> f64 {
    let out = |x: f64| (x - 1.0).max(-x).max(0.0);
    out(p.x).hypot(out(p.y)).hypot(p.z - 1.0)
}

/// An edge and the span a head is read over, from its end or its start.
struct Edge {
    curve: Curve3<Interval>,
    span: (f64, f64),
    from_end: bool,
}

impl Edge {
    /// The spline of `degree` through control points `net` with interior
    /// `knots`, over its first `part`; stated backward where it is to be read
    /// from its end, so that both are read along one course.
    fn of(degree: usize, knots: &[f64], net: &[Point3<f64>], part: f64, from_end: bool) -> Self {
        let (mut knots, mut net) = (knots.to_vec(), net.to_vec());
        if from_end {
            knots = knots.iter().rev().map(|t| 1.0 - t).collect();
            net.reverse();
        }
        let ends = |t: f64| std::iter::repeat_n(t, degree + 1);
        let knots = ends(0.0).chain(knots).chain(ends(1.0)).collect();
        let weights = vec![1.0; net.len()];
        let net = geom::NurbsCurve3::new(KnotVector::clamped(knots, degree).unwrap(), net, weights)
            .unwrap();
        Self {
            curve: Curve3::Nurbs(std::sync::Arc::new(net)).fixture_at(geom_core::lift::Certified),
            span: if from_end {
                (1.0 - part, 1.0)
            } else {
                (0.0, part)
            },
            from_end,
        }
    }

    /// A straight one from `p` to `p + d`, over its first `part`, its speed
    /// `2m|d|` at `p` and `(2 − 2m)|d|` at the other end.
    fn straight(p: Point3<f64>, d: Vec3<f64>, m: f64, part: f64, from_end: bool) -> Self {
        Self::of(2, &[], &[p, p + d * m, p + d], part, from_end)
    }

    /// How far it stands from the top face at `t`.
    fn off(&self, t: f64) -> f64 {
        off_top(
            self.curve
                .eval(Interval::from_bounds(t, t))
                .map(super::place_mid),
        )
    }

    fn far(&self) -> f64 {
        if self.from_end {
            self.span.0
        } else {
            self.span.1
        }
    }
}

/// What was read of an edge: its head, the pieces it asked, and its rest's
/// reading (`None` where the head holds the whole of it).
struct Got {
    head: Within,
    pieces: u64,
    rest: Option<Read>,
}

/// Each edge read against the top face of the cube at the body scalar `T`.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: test support that reads no
// bracket; the bound carries the body to window_of and the region memo, which read it
fn read<
    T: geom_core::Decide
        + crate::props::AtRestPolicy
        + geom_core::Certifies
        + geom_core::CertifiedBounds
        + geom_brep::ScalarLanes,
>(
    edges: &[Edge],
) -> Vec<Got> {
    // One construction at either scalar, so one key.
    let (_, face) = cube_top(Tol::witness());
    let mut body = crate::test_support_fixtures::geometric_cube::<T>(Tol::witness()).body;
    crate::test_support_fixtures::describe_as_intersections(&mut body, Tol::witness());
    on_body(&body, face, None, band(), |w, boundary, regions| {
        let one = |edge: &Edge| {
            let (curve, span) = (&edge.curve, edge.span);
            let (head, pieces) = crate::clearance::head_pieces_of(|| {
                within_band_from(curve, span, edge.from_end, w, boundary, regions, band())
            });
            let (a, b) = (head.reached.min(edge.far()), head.reached.max(edge.far()));
            let at = |x: f64| Interval::from_bounds(x, x);
            let rest = (a < b).then(|| {
                let rest = RunEdge::new(curve.clone(), (at(a), at(b)));
                read_to_face(
                    &PartAt::Edge(&rest),
                    w,
                    boundary,
                    regions,
                    band(),
                    super::STALL_CUTS(),
                )
            });
            Got { head, pieces, rest }
        };
        edges.iter().map(one).collect()
    })
}

/// Each edge read at both body scalars: its head ends as at a leave, by the
/// rows' bar and within the level, no sampled point of it past the level, in
/// no more than `most` pieces where that is given. What was read is handed to
/// `rest`.
fn heads_end_at_a_leave(
    edges: &[(String, Edge)],
    most: Option<u64>,
    rest: impl Fn(&str, &Edge, &Got) -> Option<String>,
) {
    let (level, least) = (head_level(band()), head_least(band()));
    let (names, edges): (Vec<_>, Vec<_>) = edges
        .iter()
        .map(|(what, e)| {
            let edge = Edge {
                curve: e.curve.clone(),
                ..*e
            };
            (what, edge)
        })
        .unzip();
    let mut wrong = Vec::new();
    for (scalar, got) in [
        ("f64", read::<f64>(&edges)),
        ("interval", read::<Interval>(&edges)),
    ] {
        for ((what, edge), got) in names.iter().zip(&edges).zip(&got) {
            let near = if edge.from_end {
                edge.span.1
            } else {
                edge.span.0
            };
            let reached = got.head.reached;
            let highest = (0..=400)
                .map(|i| edge.off(near + (reached - near) * f64::from(i) / 400.0))
                .fold(0.0, f64::max);
            let off = edge.off(reached);
            // A few roundings of a coordinate near one.
            let ulps = 1e-15;
            let holds = off >= 0.999_99 * least - ulps
                && highest <= 1.000_01 * level + ulps
                && got.head.stop == Some(HeadStop::Leave)
                && most.is_none_or(|most| got.pieces <= most);
            let said = rest(what, edge, got);
            if !holds || said.is_some() {
                wrong.push(format!(
                    "{what} from its {} at {scalar}: ends {:.4} ε off, {:.4} ε at the most, {:?} in {} pieces; {}",
                    if edge.from_end { "end" } else { "start" },
                    off / band().zero(),
                    highest / band().zero(),
                    got.head.stop,
                    got.pieces,
                    said.unwrap_or_default(),
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} heads or rests of {}:\n{}",
        wrong.len(),
        2 * names.len(),
        wrong.join("\n")
    );
}

/// A rest that is to clear.
fn clears(_: &str, _: &Edge, got: &Got) -> Option<String> {
    (!matches!(got.rest, Some(Read::Clear))).then(|| format!("its rest reads {:?}", got.rest))
}

/// **An edge that runs off the face while within the level of its plane ends
/// its head past the trim**, whatever its speed does: from just inside the
/// side `x = 1`, square to it and a little askew, rising by some
/// hundred-thousandths.
///
/// Red where the way back to the trim is taken for the edge's length by the
/// speed at one place (an edge faster toward its near end is stepped into the
/// band, or over the trim): where the place it comes to is not held to the
/// window of a leave the head ends there, and where it is, the head is halved
/// down from it.
#[test]
fn a_head_that_runs_off_the_face_ends_past_the_trim_at_any_speed() {
    let eps = band().zero();
    let p = Point3::new(1.0 - 1e4 * eps, 0.5, 1.0);
    let mut edges = Vec::new();
    for sine in [3e-5_f64, 1e-4] {
        for m in [0.25, 0.6, 0.75, 0.95] {
            for degrees in [0.0_f64, 0.3] {
                for from_end in [false, true] {
                    let (sin, cos) = degrees.to_radians().sin_cos();
                    let flat = (1.0 - sine * sine).sqrt();
                    let d = Vec3::new(flat * cos, flat * sin, sine);
                    edges.push((
                        format!("sine {sine:e}, m {m}, {degrees}° askew,"),
                        Edge::straight(p, d, m, 0.25, from_end),
                    ));
                }
            }
        }
    }
    heads_end_at_a_leave(&edges, Some(RUN_OFF_PIECES), clears);
}

/// **The most pieces a run-off's head reads**: a stretch over the face, one
/// along the trim and one past it, a path cut a time or two at an uneven
/// speed. Halving down to the leave from nearby reads twenty-five more.
const RUN_OFF_PIECES: u64 = 8;

/// **An edge that comes over the trim higher than the level ends its head
/// where it first leaves**, and not where the trim's distance is the level's:
/// - in the plane of the face to a few `ε` short of its side, then over the
///   side by a twentieth and down to the plane outside, which its guess steps
///   over;
/// - from a corner over the face and out past its far side, at no speed where
///   it starts, so that nothing is guessed.
///
/// Red where a head's end is read by the boundary alone, and where a piece is
/// given up by the speed at its start and not by its length.
#[test]
fn a_head_ends_at_its_first_leave_where_the_edge_steps_over_the_trim() {
    let eps = band().zero();
    let at = |x: f64, z: f64| Point3::new(x, 0.5, 1.0 + z);
    let mut edges = Vec::new();
    for from_end in [false, true] {
        for inset in [5.0, 9.0, 12.0] {
            let net = [
                (0.5, 0.0),
                (1.0 - inset * eps, 0.0),
                (1.0, 0.05),
                (1.1, 0.0),
                (1.6, 0.0),
            ]
            .map(|(x, z)| at(x, z));
            edges.push((
                format!("a hump from {inset} ε short of the side,"),
                Edge::of(1, &[0.45, 0.5, 0.6], &net, 1.0, from_end),
            ));
        }
        let (corner, d) = (Point3::new(0.0, 0.0, 1.0), Vec3::new(1.2, 0.3, 0.4));
        edges.push((
            "from a corner at no speed,".to_owned(),
            Edge::straight(corner, d, 0.0, 1.0, from_end),
        ));
    }
    heads_end_at_a_leave(&edges, None, clears);
}

/// **An edge that rises off the face ends its head at its leave**, whatever
/// its speed does: from a side and from the middle, at a shallow and at a
/// steep rise.
///
/// Red where the guess is read from the edge's other end, and where a head
/// gives up more of its slack than an eighth.
#[test]
fn a_head_that_rises_off_the_face_ends_at_its_leave_at_any_speed() {
    let root = band().zero().sqrt();
    for (sine, degrees) in [
        (0.3 * root, 90.0_f64),
        (1e-4, 45.0),
        (1e-2, 1.0),
        (0.3, 135.0),
    ] {
        // A path runs at an even pace and the edge does not, so a shallow one
        // is certified in pieces about as long as the root of ε.
        let most = 8.0 + 4.0 * head_level(band()) / sine / root;
        let mut edges = Vec::new();
        for (start, p) in [
            ("a side", Point3::new(0.5, 0.0, 1.0)),
            ("the middle", Point3::new(0.5, 0.5, 1.0)),
        ] {
            for m in [0.2, 0.8] {
                for from_end in [false, true] {
                    let (sin, cos) = degrees.to_radians().sin_cos();
                    let flat = (1.0 - sine * sine).sqrt();
                    let d = Vec3::new(flat * cos, flat * sin, sine) * 0.4;
                    edges.push((
                        format!("from {start}, sine {sine:e}, {degrees}°, m {m},"),
                        Edge::straight(p, d, m, 1.0, from_end),
                    ));
                }
            }
        }
        heads_end_at_a_leave(&edges, Some(most as u64), clears);
    }
}

/// **An edge that leaves the face and comes back ends its head at the first
/// leave, and its rest says whether it came back within the band**: over the
/// top face, its height piecewise linear in `x`, its pieces run at speeds
/// from a tenth to ten times one another's. Each knee is a crease of the edge,
/// which a head is halved down to, in more pieces the finer ε is.
#[test]
fn a_head_ends_at_its_first_leave_where_the_edge_comes_back() {
    let eps = band().zero();
    let high = 1e3 * eps;
    // The knees in `(x, height)`, and whether the edge comes back within the
    // band past its first leave.
    type Course<'a> = (&'a str, &'a [(f64, f64)], bool);
    let courses: [Course<'_>; 5] = [
        (
            "a bump",
            &[
                (0.3, 0.0),
                (0.301, 11.5 * eps),
                (0.302, 0.0),
                (0.6, 0.0),
                (0.61, high),
            ],
            true,
        ),
        (
            "a needle",
            &[
                (0.3, 0.0),
                (0.300_01, 50.0 * eps),
                (0.300_02, 0.0),
                (0.6, 0.0),
                (0.61, high),
            ],
            true,
        ),
        (
            "back above the band",
            &[
                (0.3, 0.0),
                (0.31, 11.5 * eps),
                (0.32, 10.5 * eps),
                (0.33, high),
            ],
            false,
        ),
        (
            "back into the band",
            &[
                (0.3, 0.0),
                (0.31, 11.5 * eps),
                (0.32, 9.5 * eps),
                (0.33, high),
            ],
            true,
        ),
        (
            "off and on again",
            &[
                (0.2, 0.0),
                (0.22, high),
                (0.3, high),
                (0.32, 0.0),
                (0.6, 0.0),
                (0.62, high),
            ],
            true,
        ),
    ];
    let mut edges = Vec::new();
    for (what, knees, back) in courses {
        let last = knees.last().map_or(0.0, |k| k.1);
        let through: Vec<(f64, f64)> = std::iter::once((0.05, 0.0))
            .chain(knees.iter().copied())
            .chain([(0.95, last)])
            .collect();
        let net: Vec<_> = through
            .iter()
            .map(|&(x, z)| Point3::new(x, 0.5, 1.0 + z))
            .collect();
        // The time each piece takes: its length times a pace that differs
        // from its neighbours'.
        let paces = [1.0, 10.0, 0.3, 3.0, 0.1, 2.0, 1.0];
        let mut whole = 0.0;
        let ends: Vec<f64> = through
            .windows(2)
            .zip(paces)
            .map(|(k, pace)| {
                whole += pace * (k[1].0 - k[0].0);
                whole
            })
            .collect();
        let knots: Vec<f64> = ends[..ends.len() - 1].iter().map(|t| t / whole).collect();
        for from_end in [false, true] {
            let edge = Edge::of(1, &knots, &net, 1.0, from_end);
            edges.push((format!("{what}, back within the band: {back},"), edge));
        }
    }
    heads_end_at_a_leave(&edges, None, |what, _, got| {
        let back = what.contains("band: true");
        let reads = match got.rest {
            Some(Read::Clear) => !back,
            Some(Read::InBand(_)) => back,
            _ => false,
        };
        (!reads).then(|| format!("its rest reads {:?}", got.rest))
    });
}
