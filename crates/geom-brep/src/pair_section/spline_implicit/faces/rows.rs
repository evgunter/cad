//! Rows for the two faces' reading: a closed loop of the section inside
//! both faces, per family of wall, and the same wall with none, each red
//! without one clause of the rule (`faces`' module docs).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Frame, NurbsSurface, Radius, RingTorus, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};

use super::super::super::{SsiLane, SsiLaneOf};
use super::super::SplineImplicitPose;
use super::{FaceEnds, FacesDeclined, FacesRead, RingAngles};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// One chart direction of a wall, clamped on `[0, 1]`: its degree and its
/// simple interior knots.
#[derive(Clone)]
struct Along {
    degree: usize,
    inside: Vec<f64>,
}

impl Along {
    fn new(degree: usize, inside: &[f64]) -> Self {
        Self {
            degree,
            inside: inside.to_vec(),
        }
    }

    /// Its whole knot vector.
    fn clamped(&self) -> Vec<f64> {
        let end = self.degree + 1;
        [vec![0.0; end], self.inside.clone(), vec![1.0; end]].concat()
    }

    /// The control coefficients of a function by its polar form.
    fn polar(&self, form: impl Fn(&[f64]) -> f64) -> Vec<f64> {
        let all = self.clamped();
        (0..all.len() - self.degree - 1)
            .map(|i| form(&all[i + 1..=i + self.degree]))
            .collect()
    }

    /// The polynomial `c[0] + c[1]·t + …`.
    fn poly(&self, c: &[f64]) -> Vec<f64> {
        self.polar(|at| {
            // `Π (1 + x·t_j)`, whose coefficients over the binomials are the
            // powers' polar forms.
            let mut e = vec![0.0; at.len() + 1];
            e[0] = 1.0;
            for &t in at {
                for k in (1..e.len()).rev() {
                    e[k] += t * e[k - 1];
                }
            }
            let mut binomial = 1.0;
            let mut sum = 0.0;
            for (k, &c) in c.iter().enumerate() {
                sum += c * e[k] / binomial;
                binomial *= (at.len() - k) as f64 / (k + 1) as f64;
            }
            sum
        })
    }

    /// `(knot − t)^degree` below an interior `knot`, zero past it.
    fn below(&self, knot: f64) -> Vec<f64> {
        self.polar(|at| at.iter().map(|&t| (knot - t).max(0.0)).product())
    }

    /// `(t − knot)^degree` past an interior `knot`, zero below it.
    fn past(&self, knot: f64) -> Vec<f64> {
        self.polar(|at| at.iter().map(|&t| (t - knot).max(0.0)).product())
    }
}

/// A function of the chart: a sum of products, each a coefficient list
/// along `u` by one along `v`.
type Sum = Vec<(Vec<f64>, Vec<f64>)>;

/// The wall `(h(u, v), u − ½, φ(u, v))`: its points stand `h` along `x`,
/// where the partner's face ends, and `φ` over the partner, the plane
/// `z = 0`.
struct Graph {
    u: Along,
    v: Along,
    h: Sum,
    phi: Sum,
}

impl Graph {
    fn net(&self, at: impl Fn(Point3<f64>) -> Point3<f64>) -> Surface<f64> {
        let y = self.u.poly(&[-0.5, 1.0]);
        let m = self.v.poly(&[1.0]).len();
        let sum = |s: &Sum, i: usize, j: usize| s.iter().map(|(a, b)| a[i] * b[j]).sum::<f64>();
        let points: Vec<_> = (0..y.len())
            .flat_map(|i| (0..m).map(move |j| (i, j)))
            .map(|(i, j)| at(Point3::new(sum(&self.h, i, j), y[i], sum(&self.phi, i, j))))
            .collect();
        spline(&self.u, &self.v, points)
    }
}

fn spline(u: &Along, v: &Along, points: Vec<Point3<f64>>) -> Surface<f64> {
    let weights = vec![1.0; points.len()];
    Surface::Nurbs(Arc::new(
        NurbsSurface::new(
            KnotVector::clamped(u.clamped(), u.degree).unwrap(),
            KnotVector::clamped(v.clamped(), v.degree).unwrap(),
            points,
            weights,
        )
        .unwrap(),
    ))
}

/// The frames a pose is read in: the world's, and one turned and moved.
fn frames() -> [Frame<f64>; 2] {
    let turned = Vec3::new(2.0, 3.0, 6.0) / 7.0;
    [
        Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        Frame::new(
            Point3::new(0.3, -0.2, 0.5),
            turned,
            Vec3::new(6.0, 2.0, -3.0) / 7.0,
        ),
    ]
}

/// The point of `frame` at `p`.
fn placed(frame: &Frame<f64>) -> impl Fn(Point3<f64>) -> Point3<f64> + '_ {
    move |p| frame.origin() + frame.u_ref() * p.x + frame.v_ref() * p.y + frame.axis() * p.z
}

/// The two faces' answer for `wall` against `partner`'s face, in either
/// order.
fn read(partner: &Surface<f64>, wall: &Surface<f64>, face: &FaceEnds<f64>) -> FacesRead {
    let [a, b] = [(partner, wall), (wall, partner)].map(|(a, b)| {
        let pose = SplineImplicitPose::of(a, b).unwrap();
        SsiLane::marched().faces(&pose, face, band())
    });
    assert_eq!(a, b, "the answer turns on the operands' order");
    a
}

/// `graph` against the plane face `lo ≤ x ≤ 0`, in `frame`.
fn placed_on_plane(frame: &Frame<f64>, graph: &Graph, lo: f64) -> FacesRead {
    let face = FaceEnds::Plane([(lo, 0.0), (-1.0, 1.0)]);
    let pose = SplineImplicitPose::of(&Surface::Plane { frame: *frame }, &graph.net(placed(frame)));
    SsiLane::marched().faces(&pose.unwrap(), &face, band())
}

/// `graph` against the plane face `lo ≤ x ≤ 0`, in each frame.
fn on_plane(graph: &Graph, lo: f64) -> FacesRead {
    let [a, b] = frames().map(|frame| placed_on_plane(&frame, graph, lo));
    let blunt = |r| match r {
        FacesRead::Clear(reach) => (true, Some(reach)),
        FacesRead::Declined(_) => (false, None),
    };
    assert_eq!(blunt(a), blunt(b), "the answer turns with the pose");
    a
}

/// `φ = a·(u − c₀)² + b·(v − c₁)² − r²`, an ellipse's bowl about `c`.
fn bowl(u: &Along, v: &Along, (a, b): (f64, f64), (d, c): (f64, f64), r2: f64) -> Sum {
    vec![
        (u.poly(&[a * d * d, -2.0 * a * d, a]), v.poly(&[1.0])),
        (u.poly(&[1.0]), v.poly(&[b * c * c - r2, -2.0 * b * c, b])),
    ]
}

fn declines(r: FacesRead) -> bool {
    matches!(r, FacesRead::Declined(_))
}

/// Whether the read leaves no loop to any side.
fn clears(r: FacesRead) -> bool {
    matches!(r, FacesRead::Clear(reach) if !reach.any())
}

/// The coefficients of `t²·c(t)`.
fn squared(c: &[f64]) -> Vec<f64> {
    [&[0.0, 0.0], c].concat()
}

/// The function that is one.
fn one(along: &Along) -> Vec<f64> {
    along.poly(&[1.0])
}

/// `k` times the function.
fn times(k: f64, c: Vec<f64>) -> Vec<f64> {
    c.into_iter().map(|x| k * x).collect()
}

/// Tangent to the partner along its row, which stands `row` past the end,
/// the wall rises from it; `down`, it goes over and comes back under the
/// end, where a loop lies.
fn high(row: f64, down: bool) -> Graph {
    let (u, v) = (Along::new(2, &[]), Along::new(4, &[]));
    let c = 0.8;
    let phi = vec![
        (u.poly(&[0.25, -1.0, 1.0]), v.poly(&squared(&[1.0]))),
        (one(&u), v.poly(&squared(&[c * c - 0.02, -2.0 * c, 1.0]))),
    ];
    let h = vec![(one(&u), v.poly(&[row, 0.3, if down { -0.6 } else { 0.0 }]))];
    Graph { u, v, h, phi }
}

/// A loop round `(0.65, ½)`, the wall half an ε under the end where
/// `u ≥ ½` and going off by `side` where it is less.
fn part(side: f64) -> Graph {
    let (u, v) = (Along::new(2, &[0.5]), Along::new(2, &[]));
    let phi = bowl(&u, &v, (1.0, 1.0), (0.65, 0.5), 0.09);
    let h = vec![
        (one(&u), v.poly(&[-0.5 * band().zero()])),
        (u.below(0.5), v.poly(&[side])),
    ];
    Graph { u, v, h, phi }
}

/// A loop on a wall `depth` under the end everywhere.
fn pocket(depth: f64) -> Graph {
    let (u, v) = (Along::new(2, &[]), Along::new(2, &[]));
    let phi = bowl(&u, &v, (1.0, 1.0), (0.5, 0.5), 0.16);
    let h = vec![(one(&u), v.poly(&[-depth]))];
    Graph { u, v, h, phi }
}

/// The row 0.9 ε under the end, the wall rising by 0.6 ε to `v = 0.2` and
/// going off by `on` past it: a loop from `v = 0.1`, 0.6 ε under the end, to
/// `v = 1`.
fn hook(on: f64) -> Graph {
    let e = band().zero();
    let (u, v) = (Along::new(2, &[]), Along::new(2, &[0.2]));
    let phi = bowl(&u, &v, (4.0, 1.0), (0.5, 0.55), 0.2025);
    let h = vec![
        (one(&u), v.poly(&[-0.9 * e, 3.0 * e])),
        (one(&u), times(on, v.past(0.2))),
    ];
    Graph { u, v, h, phi }
}

/// Two lobes, the wall between them within half an ε of the end and going
/// off by `on` under each.
fn peanut(on: f64) -> Graph {
    let (u, v) = (Along::new(4, &[0.4, 0.6]), Along::new(4, &[]));
    // `(x² + y²)² − 2a²(x² − y²) + a⁴ − b⁴`, `b` over `a`.
    let (a2, b4) = (0.0625_f64, 0.0625_f64.powi(2) * 1.5);
    let x2 = [0.25, -1.0, 1.0, 0.0, 0.0];
    let x4 = [0.0625, -0.5, 1.5, -2.0, 1.0];
    let sum = |q: f64, c: f64| -> Vec<f64> {
        let mut out: Vec<f64> = (0..5).map(|i| x4[i] + q * x2[i]).collect();
        out[0] += c;
        out
    };
    let phi = vec![
        (u.poly(&sum(-2.0 * a2, 0.0)), one(&v)),
        (u.poly(&x2), times(2.0, v.poly(&x2))),
        (one(&u), v.poly(&sum(2.0 * a2, a2 * a2 - b4))),
    ];
    let ends = u
        .below(0.4)
        .into_iter()
        .zip(u.past(0.6))
        .map(|(a, b)| a + b);
    let h = vec![
        (one(&u), v.poly(&[-0.5 * band().zero()])),
        (times(on, ends.collect()), one(&v)),
    ];
    Graph { u, v, h, phi }
}

/// From 0.3 ε under one end to 0.3 ε over the other, `width` off, with a
/// loop from the first level stretch to the second.
fn two(width: f64) -> Graph {
    let e = band().zero();
    let (u, v) = (Along::new(2, &[]), Along::new(2, &[0.2, 0.5, 0.8]));
    let phi = bowl(&u, &v, (4.0, 1.0), (0.5, 0.5), 0.16);
    let step = v
        .past(0.2)
        .iter()
        .zip(v.past(0.5))
        .zip(v.past(0.8))
        .map(|((a, b), c)| a - 2.0 * b + c)
        .collect();
    let h = vec![
        (one(&u), v.poly(&[-0.3 * e])),
        (one(&u), times(-(width - 0.6 * e) / 0.18, step)),
    ];
    Graph { u, v, h, phi }
}

/// **A loop inside both faces is never cleared where the wall rises past
/// the end and comes back under it, and the wall that goes on up clears**,
/// whatever its surface does along the row. Red with the wall past an end
/// not set aside: the second declines.
#[test]
fn a_wall_that_comes_back_under_the_end_declines() {
    let e = band().zero();
    for row in [-0.9, 0.0, 0.9] {
        let up = on_plane(&high(row * e, false), -1.0);
        assert!(clears(up), "row {row}: {up:?}");
        let frame = &frames()[0];
        let down = placed_on_plane(frame, &high(row * e, true), -1.0);
        assert!(declines(down), "row {row}: {down:?}");
    }
}

/// **Two walls that meet at one corner clear, however they meet beyond it**:
/// the wall rises from the corner, `row` past the end, and either runs smoothly
/// on from the partner's plane along its side or crosses itself on it there.
/// The same wall begun inside the face declines, its touch or its node being
/// the faces' own. Red with a critical point *at* the end stopping the sweep,
/// as one inside does.
#[test]
fn a_wall_that_leaves_the_face_at_one_corner_clears() {
    let (u, v) = (Along::new(2, &[]), Along::new(2, &[]));
    let smooth = vec![(u.poly(&[0.0, 0.0, 1.0]), one(&v))];
    let node = vec![(u.poly(&[0.0, 1.0]), v.poly(&[0.0, 1.0]))];
    let e = band().zero();
    for (name, phi) in [("smooth", smooth), ("node", node)] {
        let from = |row: f64| Graph {
            u: u.clone(),
            v: v.clone(),
            h: vec![(one(&u), v.poly(&[row, 0.3]))],
            phi: phi.clone(),
        };
        for row in [-0.9, 0.0, 0.9] {
            let past = on_plane(&from(row * e), -1.0);
            assert!(
                matches!(past, FacesRead::Clear(_)),
                "{name}, {row} ε: {past:?}"
            );
        }
        let inside = on_plane(&from(-0.1), -1.0);
        assert!(declines(inside), "{name}: {inside:?}");
    }
}

/// **A loop partly within ε of the end and partly under it is not on the
/// edge.** Red with a cell at an end set aside beside a live one: the first
/// clears. The wall that goes on past the end clears.
#[test]
fn a_loop_partly_at_the_end_declines() {
    let down = on_plane(&part(-0.2), -1.0);
    assert!(declines(down), "{down:?}");
    let up = on_plane(&part(0.2), -1.0);
    assert!(clears(up), "{up:?}");
}

/// The same of a wall that hooks down past its row, and of a loop whose
/// waist alone is at the end.
#[test]
fn a_loop_that_hooks_under_the_end_declines() {
    let down = on_plane(&hook(-0.1), -1.0);
    assert!(declines(down), "{down:?}");
    let up = on_plane(&hook(0.1), -1.0);
    assert!(clears(up), "{up:?}");
}

/// **A loop past the end all round, about a stretch of the wall that is
/// not, clears.** Red with the wall set aside joining nothing: the bottom of
/// the bowl, off the partner inside the loop, is enclosed.
#[test]
fn a_loop_past_the_end_about_a_wall_under_it_clears() {
    let (u, v) = (Along::new(2, &[]), Along::new(2, &[]));
    let phi = bowl(&u, &v, (1.0, 1.0), (0.5, 0.5), 0.16);
    let h = bowl(&u, &v, (1.0, 1.0), (0.5, 0.5), 0.02);
    let read = on_plane(&Graph { u, v, h, phi }, -1.0);
    assert!(clears(read), "{read:?}");
}

/// **A loop on the edge is parted from a branch of the section by the wall
/// off the partner between them**, and clears, the branch ending on the
/// wall's sides. One branch stands beside the end, and the other runs on
/// from the end under it. Red with every border joining two cells, and with
/// one width of cell at an end.
#[test]
fn a_loop_on_the_edge_beside_a_branch_clears() {
    use crate::ssi::ChartAxis;
    let (d, c, r2) = (0.75, 0.4, 0.01);
    for (off, fixed) in [(ChartAxis::U, ChartAxis::V), (ChartAxis::V, ChartAxis::U)] {
        let (u, v) = (Along::new(3, &[0.5]), Along::new(3, &[]));
        // The bowl about `(d, c)`, times a coordinate less `at`.
        let square = |o: f64, r2: f64| [o * o - r2, -2.0 * o, 1.0];
        let less = |[k, l, q]: [f64; 3], at: f64| [-at * k, k - at * l, l - at * q, q];
        let phi = if off == ChartAxis::U {
            vec![
                (u.poly(&less(square(d, 0.0), 0.4)), one(&v)),
                (u.poly(&[-0.4, 1.0]), v.poly(&square(c, r2))),
            ]
        } else {
            vec![
                (u.poly(&square(d, r2)), v.poly(&[-0.9, 1.0])),
                (one(&u), v.poly(&less(square(c, 0.0), 0.9))),
            ]
        };
        let h = vec![
            (one(&u), v.poly(&[-0.5 * band().zero()])),
            (u.below(0.5), v.poly(&[-1.0])),
        ];
        // In the turned frame the net's box holds more of the partner, and
        // the wall between the two is not read off it at the widths taken.
        let [frame, _] = frames();
        let read = placed_on_plane(&frame, &Graph { u, v, h, phi }, -1.0);
        let FacesRead::Clear(reach) = read else {
            panic!("off along {off:?}: {read:?}")
        };
        assert!(
            reach.sides().count() == 2 && reach.sides().all(|s| s.fixed == fixed),
            "off along {off:?}: {reach:?}"
        );
    }
}

/// [`a_loop_partly_at_the_end_declines`], of a waist.
#[test]
fn a_loop_with_its_waist_at_the_end_declines() {
    let down = placed_on_plane(&frames()[0], &peanut(-10.0), -1.0);
    assert!(declines(down), "{down:?}");
    let up = on_plane(&peanut(10.0), -1.0);
    assert!(clears(up), "{up:?}");
}

/// **A loop from one end to the other declines**, and clears where the face
/// is the stretch above or below it.
#[test]
fn a_loop_from_end_to_end_declines() {
    let wall = two(0.2);
    let in_both = on_plane(&wall, -0.2);
    assert!(declines(in_both), "{in_both:?}");
    let [frame, _] = frames();
    let beyond = read(
        &Surface::Plane { frame },
        &wall.net(placed(&frame)),
        &FaceEnds::Plane([(0.01, 1.0), (-1.0, 1.0)]),
    );
    assert!(clears(beyond), "{beyond:?}");
}

/// **What the stage sets aside at an edge, the edge's own reading refuses**
/// (S′). A loop inside both faces and `d` ε under the end everywhere: the
/// stage sets it aside to ε, and the face's edge against the wall's face
/// refuses it at every depth to the band's far edge, so none is cleared by
/// both. An edge past that reads no meeting: the control. Red with a cell
/// at an end read to the band's far edge: the stage clears a loop past the
/// edge's reach.
#[test]
fn a_loop_on_the_edge_is_the_edges_to_answer() {
    stage_beside_the_edge(&[0.9, 3.0, 100.0]);
}

/// [`a_loop_on_the_edge_is_the_edges_to_answer`], at more depths across the
/// band.
#[test]
fn a_loop_on_the_edge_is_the_edges_to_answer_across_the_band() {
    stage_beside_the_edge(&[0.01, 0.3, 1.1, 2.0, 5.0, 9.0]);
}

/// The stage and the edge's read of a loop `d` ε under the end, for each `d`.
fn stage_beside_the_edge(depths: &[f64]) {
    use crate::curve_face::spline_face::{ClosedIn, SpanCarrier, isolate};
    let e = band().zero();
    for &d in depths {
        let wall = pocket(d * e);
        let [frame, _] = frames();
        let read = placed_on_plane(&frame, &wall, -1.0);
        assert_eq!(clears(read), d < 1.0, "{d}: {read:?}");
        let Surface::Nurbs(net) = wall.net(placed(&frame)) else {
            unreachable!("the wall is a net")
        };
        // The end `x = 0` of the plane's face, along `y`.
        let edge = geom::Curve3::Line(geom::Line {
            origin: Point3::new(0.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::exact_y(),
        });
        let met = isolate(
            &SpanCarrier::of(&edge),
            (-1.0, 1.0),
            &net,
            ClosedIn::of(&net, band()),
            band(),
        );
        assert_eq!(met.is_err(), d < 100.0, "{d}: {met:?}");
    }
}

/// A bowl over the point `p` of a partner, whose outward normal is `n` and
/// two tangents `t`, half as wide as `s`: it dips `0.01·s` under the
/// partner's tangent plane at `p` and curves up past it, so it meets the
/// partner in one loop within `s` of `p`.
fn over(p: [f64; 3], n: [f64; 3], t: [[f64; 3]; 2], s: f64, frame: &Frame<f64>) -> Surface<f64> {
    cup(p, n, t, (s, 4.0, s * s), frame)
}

/// [`over`], `bend·d² − dip` over the tangent plane `d` from `p`.
fn cup(
    p: [f64; 3],
    n: [f64; 3],
    t: [[f64; 3]; 2],
    (s, bend, dip): (f64, f64, f64),
    frame: &Frame<f64>,
) -> Surface<f64> {
    let along = Along::new(2, &[]);
    let (x, x2) = (
        along.poly(&[-s, 2.0 * s]),
        along.poly(&[s * s, -4.0 * s * s, 4.0 * s * s]),
    );
    let mut points = Vec::new();
    for i in 0..3 {
        for j in 0..3 {
            let up = bend * (x2[i] + x2[j]) - dip;
            let c = |k: usize| p[k] + t[0][k] * x[i] + t[1][k] * x[j] + n[k] * up;
            points.push(placed(frame)(Point3::new(c(0), c(1), c(2))));
        }
    }
    spline(&along, &along, points)
}

const X: [f64; 3] = [1.0, 0.0, 0.0];
const Y: [f64; 3] = [0.0, 1.0, 0.0];
const Z: [f64; 3] = [0.0, 0.0, 1.0];

fn sized(r: f64) -> Radius<f64> {
    Radius::fixture(r, Tol::witness())
}

/// Asserts that a loop over `p` is not cleared of the face `holds`, and is
/// of each of `misses`, which end short of it, at either end.
fn ends_of(
    partner: impl Fn(Frame<f64>) -> Surface<f64>,
    (p, n, t): ([f64; 3], [f64; 3], [[f64; 3]; 2]),
    holds: FaceEnds<f64>,
    misses: &[FaceEnds<f64>],
) {
    let [frame, _] = frames();
    let pose = SplineImplicitPose::of(&partner(frame), &over(p, n, t, 0.1, &frame)).unwrap();
    let held = SsiLane::marched().faces(&pose, &holds, band());
    assert!(declines(held), "{holds:?}: {held:?}");
    for frame in frames() {
        let wall = over(p, n, t, 0.1, &frame);
        let partner = partner(frame);
        for face in misses {
            let missed = read(&partner, &wall, face);
            assert!(clears(missed), "{face:?}: {missed:?}");
        }
    }
}

/// **Every partner's face is read to its ends**: a plane's to four, a
/// cylinder's, cone's and sphere's to two. Red with an end's side turned
/// over, or an end not read.
#[test]
fn a_loop_past_an_end_of_the_partners_face_clears() {
    let wide = (-1.0, 1.0);
    ends_of(
        |frame| Surface::Plane { frame },
        ([0.0; 3], Z, [X, Y]),
        FaceEnds::Plane([wide, wide]),
        &[(0.2, 1.0), (-1.0, -0.2)]
            .into_iter()
            .flat_map(|end| [FaceEnds::Plane([end, wide]), FaceEnds::Plane([wide, end])])
            .collect::<Vec<_>>(),
    );
    let short = [(0.2, 0.9), (-0.9, -0.2)].map(FaceEnds::Axial);
    ends_of(
        |frame| Surface::Cylinder {
            frame,
            radius: sized(1.0),
        },
        (X, X, [Y, Z]),
        FaceEnds::Axial(wide),
        &short,
    );
    ends_of(
        |frame| Surface::Sphere {
            frame,
            radius: sized(1.0),
        },
        (X, X, [Y, Z]),
        FaceEnds::Axial((-0.9, 0.9)),
        &short,
    );
    let half = 0.5_f64;
    let (sin, cos) = half.sin_cos();
    ends_of(
        |frame| {
            Surface::Cone(geom::Cone::at_apex(
                frame,
                geom::ConeSlope::fixture_half_angle(half),
            ))
        },
        (
            [half.tan(), 0.0, 1.0],
            [cos, 0.0, -sin],
            [Y, [sin, 0.0, cos]],
        ),
        FaceEnds::Axial((0.5, 1.5)),
        &[(1.2, 2.0), (0.5, 0.8)].map(FaceEnds::Axial),
    );
}

/// The ends of a torus's face whose edges' images span `turn` and `tube`,
/// held only to `slack` radians past each.
fn ring(turn: (f64, f64), tube: (f64, f64), slack: f64) -> FaceEnds<f64> {
    let wide = |(lo, hi): (f64, f64)| (lo - slack, hi + slack);
    FaceEnds::Ring {
        edges: RingAngles { turn, tube },
        holds: RingAngles {
            turn: wide(turn),
            tube: wide(tube),
        },
    }
}

fn torus(frame: Frame<f64>) -> Surface<f64> {
    Surface::Torus {
        frame,
        ring: RingTorus::fixture_at(1.0, 0.3, Tol::witness()),
    }
}

/// **A torus's face is read by its two angles**: a turn no wider than a half
/// by each of its ends, a wider one by the wedge past both, and the tube by
/// the face's highest and lowest points. Red with a turn past a half read as
/// two ends, which sets a loop in the face aside; and with the tube's lowest
/// point inside the face not read.
#[test]
fn a_torus_face_is_read_by_its_angles() {
    let wide = (-1.0, 1.0);
    let tau = core::f64::consts::TAU;
    let at = ([1.3, 0.0, 0.0], X, [Y, Z]);
    ends_of(
        torus,
        at,
        ring(wide, wide, 0.0),
        &[
            ring((0.2, 1.0), wide, 0.0),
            ring((-1.0, -0.2), wide, 0.0),
            ring((0.2, tau - 0.2), wide, 0.0),
            ring(wide, (0.6, 1.4), 0.0),
            ring(wide, (-1.4, -0.6), 0.0),
            ring(wide, (0.6, 2.5), 0.0),
        ],
    );
    ends_of(torus, at, ring((-1.0, 3.5), wide, 0.0), &[]);
    let under = ([1.0, 0.0, -0.3], [0.0, 0.0, -1.0], [X, Y]);
    ends_of(torus, under, ring(wide, (-2.5, -0.3), 0.0), &[]);
}

/// **A torus's face reaches past its edges' images to the angles that hold
/// it**: a loop of radius sixteen ε about an image is not cut off there, ten
/// ε past the image, where the angles that hold the face pass it by eight.
/// The wall is steep enough to be off the partner inside the loop. Red with
/// the images read as the face's ends.
#[test]
fn a_torus_face_reaches_to_the_angles_that_hold_it() {
    let [frame, _] = frames();
    let (wide, e) = ((-1.0, 1.0), band().zero());
    let steep = (41.0 * e, 0.3 / e, 0.3 * 256.0 * e);
    let wall = cup([1.3, 0.0, 0.0], X, [Y, Z], steep, &frame);
    let partner = torus(frame);
    // The tube's own circle, and the least a turn about the axis takes a
    // point along.
    for (least, tube) in [(0.3, true), (0.7, false)] {
        let end = (-1.0, 0.0);
        let face = |slack: f64| {
            if tube {
                ring(wide, end, slack)
            } else {
                ring(end, wide, slack)
            }
        };
        let cut = read(&partner, &wall, &face(0.0));
        assert!(matches!(cut, FacesRead::Clear(_)), "tube {tube}: {cut:?}");
        let held = read(&partner, &wall, &face(8.0 * e / least));
        assert!(declines(held), "tube {tube}: {held:?}");
    }
}

/// **The angles that hold a torus's face hold its edges' images, and pass
/// them by no more than the band**, or the reading declines: a loop past the
/// images and far inside those angles is at no edge, and one past them is
/// the control. Red with the two ranges not compared: the loop clears.
#[test]
fn a_torus_face_held_far_past_its_images_declines() {
    let [frame, _] = frames();
    let wall = over([1.3, 0.0, 0.0], X, [Y, Z], 0.1, &frame);
    let (partner, wide) = (torus(frame), (-1.0, 1.0));
    let face = |edges: [(f64, f64); 2], holds: [(f64, f64); 2]| {
        let [edges, holds] = [edges, holds].map(|[turn, tube]| RingAngles { turn, tube });
        FaceEnds::Ring { edges, holds }
    };
    // The loop is within 0.2 of the angle zero, both ways.
    let far = |k: usize, end: (f64, f64), held: (f64, f64)| {
        let with = |r| if k == 0 { [r, wide] } else { [wide, r] };
        face(with(end), with(held))
    };
    for k in [0, 1] {
        for (end, held) in [((0.5, 1.0), (-1.0, 1.0)), ((-1.0, -0.5), (-1.0, 1.0))] {
            let off = read(&partner, &wall, &far(k, end, end));
            assert!(clears(off), "{k} {end:?}: {off:?}");
            let read = read(&partner, &wall, &far(k, end, held));
            assert!(declines(read), "{k} {end:?} in {held:?}: {read:?}");
        }
        // Held to less than the images span.
        for held in [(0.7, 1.0), (0.5, 0.8)] {
            let read = read(&partner, &wall, &far(k, (0.5, 1.0), held));
            assert!(declines(read), "{k} {held:?}: {read:?}");
        }
    }
}

/// **A torus's face that turns all the way round ends nowhere**, though the
/// width of its turn round short of a turn: a flat wall through the axis at
/// the angle the turn starts at cuts the tube in a circle, inside the face.
/// Red with the width compared as it rounds: the start is read as an edge,
/// and all the wall as at it.
#[test]
fn a_whole_turn_that_rounds_short_has_no_ends() {
    let [frame, _] = frames();
    let tau = core::f64::consts::TAU;
    let short: Vec<f64> = core::iter::once(2.671_624_173_323_533_7)
        .chain((1..200).map(|k| 0.03 * f64::from(k)))
        .filter(|lo| (lo + tau) - lo < tau)
        .take(2)
        .collect();
    assert_eq!(short.len(), 2, "the widths that round short");
    let along = Along::new(2, &[]);
    let side = along.poly(&[-0.4, 0.8]);
    for lo in short {
        let (sin, cos) = lo.sin_cos();
        let mut points = Vec::new();
        for r in &side {
            for z in &side {
                points.push(Point3::new((1.0 + r) * cos, (1.0 + r) * sin, *z));
            }
        }
        let wall = spline(&along, &along, points);
        let face = |hi| ring((lo, hi), (0.0, tau), 0.0);
        let turned = read(&torus(frame), &wall, &face(lo + tau));
        assert!(declines(turned), "{lo}: {turned:?}");
        // At an end the face has, the same circle is that edge's.
        let ended = read(&torus(frame), &wall, &face(lo + 1.0));
        assert!(clears(ended), "{lo}: {ended:?}");
    }
}

/// **A face's range that is not two finite ends in order declines**, on a
/// wall that meets the partner in a loop. Red with the ranges not checked,
/// for each kind of partner: a fold drops the end that is no number and sets
/// the wall aside; a crossed range has all the wall past one end or the
/// other, a torus's by its two half-planes; and all of it is short of an
/// endless one. A torus's ends that are no number, and its tube's crossed,
/// decline by its angles' own readings too.
#[test]
fn a_range_that_does_not_read_declines() {
    let [frame, _] = frames();
    let (nan, tau) = (f64::NAN, core::f64::consts::TAU);
    let wide = (-1.0, 1.0);
    let cylinder = Surface::Cylinder {
        frame,
        radius: sized(1.0),
    };
    let on_cylinder = over(X, X, [Y, Z], 0.1, &frame);
    let endless = f64::INFINITY;
    for ends in [
        (nan, 1.0),
        (-1.0, nan),
        (0.5, -0.5),
        (endless, endless),
        (-endless, -endless),
    ] {
        let read = read(&cylinder, &on_cylinder, &FaceEnds::Axial(ends));
        assert!(declines(read), "{ends:?}: {read:?}");
    }
    let plane = Surface::Plane { frame };
    let on_plane = over([0.0; 3], Z, [X, Y], 0.1, &frame);
    for bad in [(nan, -0.5), (0.5, nan), (0.5, -0.5), (endless, endless)] {
        for sides in [[bad, wide], [wide, bad]] {
            let read = read(&plane, &on_plane, &FaceEnds::Plane(sides));
            assert!(declines(read), "{sides:?}: {read:?}");
        }
    }
    let on_torus = over([1.3, 0.0, 0.0], X, [Y, Z], 0.1, &frame);
    for face in [
        ring((0.2, nan), wide, 0.0),
        ring((nan, tau - 0.2), wide, 0.0),
        ring((0.5, -0.5), wide, 0.0),
        ring(wide, (nan, 1.0), 0.0),
        ring(wide, (-1.0, nan), 0.0),
        ring(wide, (1.0, -1.0), 0.0),
    ] {
        let read = read(&torus(frame), &on_torus, &face);
        assert!(declines(read), "{face:?}: {read:?}");
    }
}

/// **A sphere's pole, a torus's crown and a cone's apex are no edge**: a loop
/// within ε of one, all inside the face, is not on an edge of it. Red with
/// every end of a range read as an edge: they clear. A cover's end may round
/// past the pole, where a slope read off it is no number: red there with the
/// slope kept and the pole read as an edge.
#[test]
fn a_loop_at_a_pole_a_crown_or_an_apex_declines() {
    let e = band().zero();
    let [frame, _] = frames();
    // Two sheets that meet in a crease 0.8 ε within the face from `top`,
    // within ε along the cone's ruling too, and go off past it to either
    // side.
    let wall = |top: [f64; 3], out: f64| {
        let (u, v) = (Along::new(1, &[]), Along::new(1, &[0.5]));
        let points = (0..6).map(|k| (k / 3, k % 3)).map(|(i, j)| {
            Point3::new(
                top[0] + [-0.1, 0.1][i],
                top[1] + [-0.1, 0.0, 0.1][j],
                top[2] + out * ([0.05, 0.0, 0.05][j] - 0.8 * e),
            )
        });
        spline(&u, &v, points.collect())
    };
    let sphere = Surface::Sphere {
        frame,
        radius: sized(1.0),
    };
    for pole in [1.0, 1.0_f64.next_up()] {
        let on_sphere = read(
            &sphere,
            &wall([0.0, 0.0, 1.0], 1.0),
            &FaceEnds::Axial((0.5, pole)),
        );
        assert!(declines(on_sphere), "{pole}: {on_sphere:?}");
    }
    let on_torus = read(
        &torus(frame),
        &wall([1.0, 0.0, 0.3], 1.0),
        &ring((-1.0, 1.0), (0.6, 2.5), 0.0),
    );
    assert!(declines(on_torus), "{on_torus:?}");
    let cone = Surface::Cone(geom::Cone::at_apex(
        frame,
        geom::ConeSlope::fixture_half_angle(0.5),
    ));
    let on_cone = read(
        &cone,
        &wall([0.0, 0.0, 0.0], -1.0),
        &FaceEnds::Axial((0.0, 1.0)),
    );
    assert!(declines(on_cone), "{on_cone:?}");
}

/// **A touch inside the partner's face declines as a touch**, and one off it
/// is the face's to clear, on a wall that lies off the face whole and on one
/// that runs on over it, and so is a near touch, no zero at the band. Red
/// with the touch's region taken as settled, and the last with a touch, or a
/// near one, declined wherever it stands.
#[test]
fn a_touch_in_the_face_declines_and_one_past_its_end_clears() {
    let touch = |h: f64| {
        let (u, v) = (Along::new(2, &[]), Along::new(2, &[]));
        let phi = bowl(&u, &v, (1.0, 1.0), (0.5, 0.5), 0.0);
        let h = vec![(one(&u), v.poly(&[h]))];
        on_plane(&Graph { u, v, h, phi }, -1.0)
    };
    let inside = touch(-0.5);
    assert!(
        matches!(inside, FacesRead::Declined(FacesDeclined::Touch)),
        "{inside:?}"
    );
    let past = touch(0.5);
    assert!(clears(past), "{past:?}");
    // The wall runs on into the face past the touch, or short of it.
    let across = |h: f64, gap: f64| {
        let (u, v) = (Along::new(2, &[]), Along::new(2, &[]));
        let phi = bowl(&u, &v, (1.0, 1.0), (0.5, 0.5), -gap);
        let h = vec![(one(&u), v.poly(&[h + 0.5, -1.0]))];
        on_plane(&Graph { u, v, h, phi }, -1.0)
    };
    let inside = across(-0.2, 0.0);
    assert!(
        matches!(inside, FacesRead::Declined(FacesDeclined::Touch)),
        "{inside:?}"
    );
    for gap in [0.0, 3.0 * band().zero()] {
        let inside = across(-0.2, gap);
        assert!(declines(inside), "{gap:e}: {inside:?}");
        let past = across(0.2, gap);
        assert!(clears(past), "{gap:e}: {past:?}");
    }
}

/// **An end is stood at in metres along the face, not in height.** The loop
/// is a shallow dip of the wall eighty ε along the partner from the face's
/// end, a circle near a sphere's pole or on a cone almost flat, and within ε
/// of it in height. It is on no edge, and declines. Red with a metre of
/// height read as a metre of the face: the loop is set aside.
#[test]
fn a_loop_near_a_flat_end_in_height_alone_declines() {
    let e = band().zero();
    let [frame, _] = frames();
    // The face falls `flat` a metre, over the loop and out to the end.
    let (flat, out, s) = (0.005_f64, 80.0 * e, 30.0 * e);
    // The wall over `p`: 0.1 ε under the partner there, and past it, up along
    // `n`, at its sides. Its net dips 0.5 ε, so all of it is within ε of the
    // end in height.
    let dip = |p: [f64; 3], n: [f64; 3], t: [[f64; 3]; 2]| {
        let along = Along::new(2, &[]);
        let (x, x2) = (along.poly(&[-s, 2.0 * s]), along.poly(&[1.0, -4.0, 4.0]));
        let points = (0..9).map(|k| (k / 3, k % 3)).map(|(i, j)| {
            let up = 0.1 * e * (2.0 * (x2[i] + x2[j]) - 1.0);
            let c = |k: usize| p[k] + t[0][k] * x[i] + t[1][k] * x[j] + n[k] * up;
            Point3::new(c(0), c(1), c(2))
        });
        spline(&along, &along, points.collect())
    };
    let (sin, cos) = (flat + out).sin_cos();
    let on_sphere = read(
        &Surface::Sphere {
            frame,
            radius: sized(1.0),
        },
        &dip([sin, 0.0, cos], [sin, 0.0, cos], [[cos, 0.0, -sin], Y]),
        &FaceEnds::Axial((0.0, flat.cos())),
    );
    assert!(declines(on_sphere), "{on_sphere:?}");
    let half = core::f64::consts::FRAC_PI_2 - flat;
    let (sin, cos) = half.sin_cos();
    let along = 1.0;
    let on_cone = read(
        &Surface::Cone(geom::Cone::at_apex(
            frame,
            geom::ConeSlope::fixture_half_angle(half),
        )),
        &dip(
            [along * sin, 0.0, along * cos],
            [-cos, 0.0, sin],
            [[sin, 0.0, cos], Y],
        ),
        &FaceEnds::Axial((0.5 * cos, (along + out) * cos)),
    );
    assert!(declines(on_cone), "{on_cone:?}");
}

/// **A loop across a seam is read by its pieces**: the wall is a tube closed
/// in `u`, and dips through the partner in one loop about a point of its
/// seam. The piece past the seam's low side stands half an ε under the end
/// all along, and the other runs deep. The first is set aside and the second
/// is not, so its side is an answer of the read. Red with the sides not
/// asked.
#[test]
fn a_loop_across_a_seam_with_one_piece_at_the_end_reports_the_other() {
    use crate::ssi::ChartAxis;
    let (u, v) = (Along::new(3, &[0.5, 0.75]), Along::new(2, &[]));
    // The section of the tube: straight up at the end where `u ≤ ½`, and
    // back down under it.
    let (a, b) = (u.past(0.5), u.past(0.75));
    let x: Vec<f64> = (a.iter().zip(&b))
        .map(|(a, b)| -0.5 * band().zero() - 5.0 * (a - 8.0 * b))
        .collect();
    let z = u.poly(&[0.0, 1.0, -1.0]);
    let (y, dip) = (v.poly(&[-0.5, 1.0]), v.poly(&[0.25 - 0.1, -1.0, 1.0]));
    for frame in frames() {
        let points: Vec<_> = (0..x.len())
            .flat_map(|i| (0..y.len()).map(move |j| (i, j)))
            .map(|(i, j)| placed(&frame)(Point3::new(x[i], y[j], z[i] + dip[j])))
            .collect();
        let (low, high) = (&points[..y.len()], &points[points.len() - y.len()..]);
        assert!(
            (low.iter().zip(high)).all(|(p, q)| (*p - *q).norm() < 1e-3 * band().zero()),
            "the tube closes"
        );
        let face = FaceEnds::Plane([(-1.0, 0.0), (-1.0, 1.0)]);
        let answer = read(&Surface::Plane { frame }, &spline(&u, &v, points), &face);
        let FacesRead::Clear(reach) = answer else {
            panic!("{answer:?}")
        };
        assert!(
            reach.sides().count() == 1 && reach.sides().all(|s| s.fixed == ChartAxis::U),
            "{reach:?}"
        );
    }
}

/// **Surfaces nowhere decided apart clear only where the whole wall is off
/// the face**: a wall that tilts across the partner within the band has
/// regular cells, and they say nothing of the section. Red with the hull not
/// asked.
#[test]
fn a_wall_in_band_of_the_partner_clears_only_off_its_face() {
    let half = 0.9 * band().escalate();
    let (u, v) = (Along::new(2, &[]), Along::new(2, &[]));
    let wall = |x: f64| Graph {
        h: vec![(one(&u), v.poly(&[x, 0.1]))],
        phi: vec![(u.poly(&[-half, 2.0 * half]), one(&v))],
        u: u.clone(),
        v: v.clone(),
    };
    let on = on_plane(&wall(-0.5), -1.0);
    assert_eq!(on, FacesRead::Declined(FacesDeclined::Coincident));
    let off = on_plane(&wall(0.5), -1.0);
    assert!(clears(off), "{off:?}");
}

/// The hard cases (`cases.txt`): walls of degree 5 × 3 about the unit
/// cylinder and the unit sphere, each a loop inside both faces, most beside
/// a twin with none. A line a case, tab-parted: its name, the ε it is read
/// at ([`test_utils::eps_row`]), the knots along `u` and `v`, the points, the
/// weights, the partner, and the range of its face's heights. They are
/// rounded from 60 digits, where each name's `loop` or `twin` was checked.
/// A name's depths are multiples of the ε in it: those read at the least ε
/// are made at 1e-12, a little under it. Whether a wall has a loop is the
/// same at every ε.
const CASES: &str = include_str!("cases.txt");

/// Reads the cases of `families` at this band: no loop clears, and `clear`
/// of the twins do.
fn cases(families: &[&str], clear: usize) {
    let (mut twins, mut asked) = (0, 0);
    each_case(families, |name, read| {
        asked += 1;
        if name.ends_with("|loop") {
            assert!(declines(read), "{name}: {read:?}");
        } else {
            twins += usize::from(clears(read));
        }
    });
    assert!(asked > 0, "no case at this band");
    assert_eq!(twins, clear, "the twins of {families:?} that clear");
}

/// Hands `row` the name and the answer of each case of `families` at this
/// band.
fn each_case(families: &[&str], mut row: impl FnMut(&str, FacesRead)) {
    let numbers = |s: &str| -> Vec<f64> { s.split(' ').map(|x| x.parse().unwrap()).collect() };
    let at = test_utils::eps_row(band().zero());
    for line in CASES.lines() {
        let field: Vec<&str> = line.split('\t').collect();
        let [name, eps, ku, kv, points, weights, partner, face] = field[..] else {
            panic!("a case of eight fields")
        };
        let family = name.split('|').next().unwrap();
        if !families.contains(&family) || eps != at {
            continue;
        }
        let points = numbers(points);
        let wall = Surface::Nurbs(Arc::new(
            NurbsSurface::new(
                KnotVector::clamped(numbers(ku), 5).unwrap(),
                KnotVector::clamped(numbers(kv), 3).unwrap(),
                points
                    .chunks(3)
                    .map(|p| Point3::new(p[0], p[1], p[2]))
                    .collect(),
                numbers(weights),
            )
            .unwrap(),
        ));
        let [frame, _] = frames();
        let radius = sized(1.0);
        let partner = match partner {
            "cyl" => Surface::Cylinder { frame, radius },
            "sphere" => Surface::Sphere { frame, radius },
            other => panic!("a partner of no case: {other}"),
        };
        let face = numbers(face);
        let ends = FaceEnds::Axial((face[0], face[1].min(1.0)));
        let read = SsiLane::marched().faces(
            &SplineImplicitPose::of(&partner, &wall).unwrap(),
            &ends,
            band(),
        );
        row(name, read);
    }
}

/// **No loop of the hard families clears**, whichever row it starts from.
#[test]
fn the_hard_loops_that_finish_decline_and_their_twins_clear() {
    cases(&["high", "lip2", "two2", "cap", "hook"], 10);
}

/// The families whose sweeps do not finish in the budget: none clears. One
/// loop stands for each family, since the others tried of it, and every
/// twin with no loop, run out as well.
#[test]
fn the_hard_loops_that_run_long_decline() {
    cases(&["part", "part-tan", "lip", "lip-tan", "two", "round"], 0);
}

/// **A loop that runs across a closed wall's seam is left to the seam's
/// sides**, which the caller asks after, and its twin clears.
#[test]
fn a_hard_loop_across_a_seam_reports_the_seam() {
    use crate::ssi::ChartAxis;
    let mut asked = 0;
    each_case(&["seam"], |name, read| {
        asked += 1;
        if name.ends_with("|twin") {
            assert!(clears(read), "{name}: {read:?}");
            return;
        }
        let FacesRead::Clear(reach) = read else {
            panic!("{name}: {read:?}")
        };
        assert!(
            reach.sides().count() == 2 && reach.sides().all(|s| s.fixed == ChartAxis::U),
            "{name}: {reach:?}"
        );
    });
    assert_eq!(asked, 2, "a loop and its twin");
}

/// A loop 0.9 ε under the rim all round, one 2 ε under it, and one with a
/// waist at the end. The first the stage would set aside, the rim's to
/// answer, and it runs out before it has.
#[test]
fn the_hard_loops_beside_the_edge_decline() {
    cases(&["pocket", "pocketd", "peanut"], 2);
}

/// **A wall that starts on the rim and touches the partner's surface again
/// past it clears**: a quarter tube of the cylinder's own radius, whose
/// middle leaves the axis and comes back to it once, a fifth of the radius
/// past the face, so that one side of the wall touches the cylinder there
/// and the other is tangent to it all along. Red with the wall at the end
/// not set aside.
#[test]
fn a_tube_off_the_rim_that_touches_again_past_it_clears() {
    let [frame, _] = frames();
    let radius = sized(1.0);
    let partner = Surface::Cylinder { frame, radius };
    let (long, back) = (0.6, 0.2);
    let v = Along::new(3, &[]);
    let middle = v.poly(&[
        0.0,
        0.05 * back * back * long,
        -0.1 * back * long * long,
        0.05 * long * long * long,
    ]);
    let height = v.poly(&[0.0, long]);
    let half = core::f64::consts::FRAC_1_SQRT_2;
    let (mut points, mut weights) = (Vec::new(), Vec::new());
    for (x, y, w) in [(1.0, 0.0, 1.0), (1.0, 1.0, half), (0.0, 1.0, 1.0)] {
        for (x0, z) in middle.iter().zip(&height) {
            points.push(Point3::new(x0 + x, y, *z));
            weights.push(w);
        }
    }
    let wall = Surface::Nurbs(Arc::new(
        NurbsSurface::new(
            KnotVector::clamped(Along::new(2, &[]).clamped(), 2).unwrap(),
            KnotVector::clamped(v.clamped(), 3).unwrap(),
            points,
            weights,
        )
        .unwrap(),
    ));
    let off = |v: f64| {
        let p = wall.eval(0.0, v);
        p.x.hypot(p.y) - 1.0
    };
    let touch = back / long;
    assert!(off(touch).abs() < 1e-14, "{}", off(touch));
    assert!(off(0.5 * touch) > 1e-5 && off(1.5 * touch) > 1e-5);
    let at_rim = read(&partner, &wall, &FaceEnds::Axial((-1.0, 0.0)));
    assert!(clears(at_rim), "{at_rim:?}");
}

/// **A cell whose box refuses stands nowhere**: its ends are no numbers, and
/// a least taken over them would read as past every end.
#[test]
fn a_cell_with_no_box_is_not_past_an_end() {
    use super::super::sweep::Stands;
    let [frame, _] = frames();
    let partner = Surface::Cylinder {
        frame,
        radius: sized(1.0),
    };
    let ends = super::Ends::of(&partner, &FaceEnds::Axial((-1.0, 0.0)), band()).unwrap();
    let none = crate::ssi::enclose::refused_box();
    let stands = ends.stands(Vec3::new(none.x, none.y, none.z), 0.0, band());
    assert!(matches!(stands, Stands::On));
}
