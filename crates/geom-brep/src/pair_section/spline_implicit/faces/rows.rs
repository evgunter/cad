//! Rows for the two faces' reading: a closed loop of the section inside
//! both faces, per family of wall, and the same wall with none, each red
//! without one clause of the rule (`faces`' module docs).

use std::sync::Arc;

use geom::{Frame, NurbsSurface, Radius, RingTorus, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};

use super::super::super::{SsiLane, SsiLaneOf};
use super::super::SplineImplicitPose;
use super::{FaceEnds, FacesDeclined, FacesRead};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// One chart direction of a wall: its degree and its knots.
#[derive(Clone)]
struct Along {
    degree: usize,
    knots: Vec<f64>,
}

impl Along {
    /// Clamped on `[0, 1]`, with the simple interior `knots`.
    fn new(degree: usize, knots: &[f64]) -> Self {
        let mut all = vec![0.0; degree + 1];
        all.extend(knots);
        all.extend(vec![1.0; degree + 1]);
        Self { degree, knots: all }
    }

    /// The control coefficients of a function by its polar form.
    fn polar(&self, form: impl Fn(&[f64]) -> f64) -> Vec<f64> {
        (0..self.knots.len() - self.degree - 1)
            .map(|i| form(&self.knots[i + 1..=i + self.degree]))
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
            KnotVector::clamped(u.knots.clone(), u.degree).unwrap(),
            KnotVector::clamped(v.knots.clone(), v.degree).unwrap(),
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

/// `φ = a·(u − ½)² + b·(v − c)² − r²`, an ellipse's bowl.
fn bowl(u: &Along, v: &Along, (a, b): (f64, f64), c: f64, r2: f64) -> Sum {
    vec![
        (u.poly(&[a * 0.25, -a, a]), v.poly(&[1.0])),
        (u.poly(&[1.0]), v.poly(&[b * c * c - r2, -2.0 * b * c, b])),
    ]
}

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

/// A loop round `(½, ½)`, the wall half an ε under the end where
/// `u ≥ ½` and going off by `side` where it is less.
fn part(side: f64) -> Graph {
    let (u, v) = (Along::new(2, &[0.5]), Along::new(2, &[]));
    let phi = bowl(&u, &v, (1.0, 1.0), 0.5, 0.16);
    let h = vec![
        (one(&u), v.poly(&[-0.5 * band().zero()])),
        (u.below(0.5), v.poly(&[side])),
    ];
    Graph { u, v, h, phi }
}

/// A loop on a wall `depth` under the end everywhere.
fn pocket(depth: f64) -> Graph {
    let (u, v) = (Along::new(2, &[]), Along::new(2, &[]));
    let phi = bowl(&u, &v, (1.0, 1.0), 0.5, 0.16);
    let h = vec![(one(&u), v.poly(&[-depth]))];
    Graph { u, v, h, phi }
}

/// The row 0.9 ε under the end, the wall rising by 0.6 ε to `v = 0.2` and
/// going off by `on` past it: a loop from `v = 0.1`, 0.6 ε under the end, to
/// `v = 1`.
fn hook(on: f64) -> Graph {
    let e = band().zero();
    let (u, v) = (Along::new(2, &[]), Along::new(2, &[0.2]));
    let phi = bowl(&u, &v, (4.0, 1.0), 0.55, 0.2025);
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
    let phi = bowl(&u, &v, (4.0, 1.0), 0.5, 0.16);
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
        assert!(!clears(down), "row {row}: {down:?}");
    }
}

/// **A loop partly within ε of the end and partly under it is not on the
/// edge.** Red with a cell at an end set aside beside a live one: the first
/// clears. The wall that goes on past the end clears.
#[test]
fn a_loop_partly_at_the_end_declines() {
    let down = on_plane(&part(-0.2), -1.0);
    assert!(!clears(down), "{down:?}");
    let up = on_plane(&part(0.2), -1.0);
    assert!(clears(up), "{up:?}");
}

/// The same of a wall that hooks down past its row, and of a loop whose
/// waist alone is at the end.
#[test]
fn a_loop_that_hooks_under_the_end_declines() {
    let down = on_plane(&hook(-0.1), -1.0);
    assert!(!clears(down), "{down:?}");
    let up = on_plane(&hook(0.1), -1.0);
    assert!(clears(up), "{up:?}");
}

/// [`a_loop_partly_at_the_end_declines`], of a waist.
#[test]
fn a_loop_with_its_waist_at_the_end_declines() {
    let down = placed_on_plane(&frames()[0], &peanut(-10.0), -1.0);
    assert!(!clears(down), "{down:?}");
    let up = on_plane(&peanut(10.0), -1.0);
    assert!(clears(up), "{up:?}");
}

/// **A loop from one end to the other declines**, and clears where the face
/// is the stretch above or below it.
#[test]
fn a_loop_from_end_to_end_declines() {
    let wall = two(0.2);
    let in_both = on_plane(&wall, -0.2);
    assert!(!clears(in_both), "{in_both:?}");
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
    use crate::curve_face::spline_face::{SpanCarrier, isolate};
    let e = band().zero();
    for d in [0.3, 0.9, 1.1, 3.0, 9.0, 100.0] {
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
        let met = isolate(&SpanCarrier::of(&edge), (-1.0, 1.0), &net, band());
        assert_eq!(met.is_err(), d < 100.0, "{d}: {met:?}");
    }
}

/// A bowl over the point `p` of a partner, whose outward normal is `n` and
/// two tangents `t`, half as wide as `s`: it dips `0.01·s` under the
/// partner's tangent plane at `p` and curves up past it, so it meets the
/// partner in one loop within `s` of `p`.
fn over(p: [f64; 3], n: [f64; 3], t: [[f64; 3]; 2], s: f64, frame: &Frame<f64>) -> Surface<f64> {
    let along = Along::new(2, &[]);
    let (x, x2) = (
        along.poly(&[-s, 2.0 * s]),
        along.poly(&[s * s, -4.0 * s * s, 4.0 * s * s]),
    );
    let mut points = Vec::new();
    for i in 0..3 {
        for j in 0..3 {
            let up = 4.0 * (x2[i] + x2[j]) - s * s;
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
    let site = geom::RadiusMint::RevolveVertex.site();
    Radius::of(r, geom_core::SizeRole::Given, site, band()).unwrap()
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
    assert!(!clears(held), "{holds:?}: {held:?}");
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
        |frame| Surface::Cone {
            frame,
            half_angle: geom::HalfAngle::new(half).unwrap(),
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

fn ring(turn: (f64, f64), tube: (f64, f64), allowance: f64) -> FaceEnds<f64> {
    FaceEnds::Ring {
        turn,
        tube,
        allowance,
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
/// two ends, which sets a loop in the face aside; and with the tube's crown
/// inside the face not read.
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
    ends_of(torus, at, ring((-2.5, 2.5), (-2.0, 1.0), 0.0), &[]);
}

/// **A torus's face reaches past its edges' images by the allowance**, and
/// a wall within it is not past the end. Red with the allowance dropped.
#[test]
fn a_torus_face_reaches_past_its_images_by_the_allowance() {
    let [frame, _] = frames();
    let wall = over([1.3, 0.0, 0.0], X, [Y, Z], 0.01, &frame);
    let partner = torus(frame);
    let wide = (-1.0, 1.0);
    for (short, past) in [
        (
            ring(wide, (-1.0, -0.04), 0.0),
            ring(wide, (-1.0, -0.04), 0.01),
        ),
        (
            ring((-1.0, -0.01), wide, 0.0),
            ring((-1.0, -0.01), wide, 0.01),
        ),
    ] {
        assert!(clears(read(&partner, &wall, &short)), "{short:?}");
        assert!(!clears(read(&partner, &wall, &past)), "{past:?}");
    }
}

/// **A sphere's pole and a torus's crown are no edge**: a loop within ε of
/// one, all inside the face, is not on an edge of it. Red with every end of
/// a range read as an edge: both clear.
#[test]
fn a_loop_at_a_pole_or_a_crown_declines() {
    let e = band().zero();
    let [frame, _] = frames();
    let wall = |top: [f64; 3]| {
        let along = Along::new(2, &[]);
        let (y, y2) = (along.poly(&[-0.1, 0.2]), along.poly(&[0.01, -0.04, 0.04]));
        let points = (0..9).map(|k| (k / 3, k % 3)).map(|(i, j)| {
            Point3::new(top[0] + y[i], top[1] + y[j], top[2] - 0.9 * e + 0.5 * y2[j])
        });
        spline(&along, &along, points.collect())
    };
    let sphere = Surface::Sphere {
        frame,
        radius: sized(1.0),
    };
    let on_sphere = read(
        &sphere,
        &wall([0.0, 0.0, 1.0]),
        &FaceEnds::Axial((0.5, 1.0)),
    );
    assert!(!clears(on_sphere), "{on_sphere:?}");
    let on_torus = read(
        &torus(frame),
        &wall([1.0, 0.0, 0.3]),
        &ring((-1.0, 1.0), (0.6, 2.5), 0.0),
    );
    assert!(!clears(on_torus), "{on_torus:?}");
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
