//! **A plane through a spline wall's pole splits the body.** An egg, a wall of
//! revolution whose meridian starts and ends on the axis, has its walls end in
//! one point there, and every plane that holds the axis runs through both.
//! Each cut is held to the closed form: `π∫r²dz` over the share of the turn it
//! leaves on that side, by a rule and a curve evaluator written here.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_1_SQRT_2, PI, TAU};
use std::sync::Arc;

use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, StatedCurve};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};
use topo::construction::{Construct as _, FaceSurface, MefSite, MevSite};
use topo::{AtRestBody, Body, SplitPlane};

/// A plane rational spline: `(x, y)` control points, with weights.
#[derive(Clone)]
struct Curve {
    degree: usize,
    knots: Vec<f64>,
    points: Vec<(f64, f64)>,
    weights: Vec<f64>,
}

impl Curve {
    /// The point and the derivative at `t`, by de Boor's recursion on the
    /// homogeneous net and on its hodograph.
    fn at(&self, t: f64) -> ((f64, f64), (f64, f64)) {
        let (p, n) = (self.degree, self.points.len());
        let span = (p..n)
            .rev()
            .find(|&k| self.knots[k] <= t && self.knots[k] < self.knots[k + 1])
            .unwrap();
        let net: Vec<[f64; 3]> = self
            .points
            .iter()
            .zip(&self.weights)
            .map(|(&(x, y), &w)| [x * w, y * w, w])
            .collect();
        let boor = |c: &[[f64; 3]], p: usize, u: &[f64], span: usize| {
            let mut d: Vec<[f64; 3]> = c[span - p..=span].to_vec();
            for r in 1..=p {
                for j in (r..=p).rev() {
                    let i = j + span - p;
                    let a = (t - u[i]) / (u[i + p + 1 - r] - u[i]);
                    d[j] = core::array::from_fn(|k| (1.0 - a) * d[j - 1][k] + a * d[j][k]);
                }
            }
            d[p]
        };
        let c = boor(&net, p, &self.knots, span);
        let slopes: Vec<[f64; 3]> = (0..n - 1)
            .map(|i| {
                let h = self.knots[i + p + 1] - self.knots[i + 1];
                core::array::from_fn(|k| p as f64 * (net[i + 1][k] - net[i][k]) / h)
            })
            .collect();
        let d = boor(
            &slopes,
            p - 1,
            &self.knots[1..self.knots.len() - 1],
            span - 1,
        );
        let (x, y) = (c[0] / c[2], c[1] / c[2]);
        ((x, y), ((d[0] - x * d[2]) / c[2], (d[1] - y * d[2]) / c[2]))
    }
}

/// `walls` equal arcs once round the unit circle: quarters, by quadratics, or
/// halves, by cubics of positive weight.
fn round(walls: usize) -> Vec<Curve> {
    let turn = |q: usize| [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][q % 4];
    (0..walls)
        .map(|i| match walls {
            4 => {
                let (a, b) = (turn(i), turn(i + 1));
                Curve {
                    degree: 2,
                    knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
                    points: vec![a, (a.0 + b.0, a.1 + b.1), b],
                    weights: vec![1.0, FRAC_1_SQRT_2, 1.0],
                }
            }
            2 => {
                let s = turn(2 * i).0;
                Curve {
                    degree: 3,
                    knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                    points: vec![(s, 0.0), (s, 2.0 * s), (-s, 2.0 * s), (-s, 0.0)],
                    weights: vec![1.0, 1.0 / 3.0, 1.0 / 3.0, 1.0],
                }
            }
            _ => panic!("no turn in {walls} walls"),
        })
        .collect()
}

/// An egg's meridian as `(r, z)`, south to north: blunter at its foot, and
/// square to the axis at both ends.
fn egg() -> Curve {
    Curve {
        degree: 3,
        knots: vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
        points: vec![
            (0.0, -1.0),
            (0.95, -1.0),
            (1.0, 0.35),
            (0.5, 1.3),
            (0.0, 1.3),
        ],
        weights: vec![1.0, 1.1, 0.9, 1.05, 1.0],
    }
}

/// A spheroid's, of polar radius 1.6 and equatorial radius 1.
fn spheroid() -> Curve {
    Curve {
        degree: 3,
        knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        points: vec![(0.0, -1.6), (2.0, -1.6), (2.0, 1.6), (0.0, 1.6)],
        weights: vec![1.0, 1.0 / 3.0, 1.0 / 3.0, 1.0],
    }
}

/// A meridian that leaves the axis aslant at both ends: each is an apex.
fn apexes() -> Curve {
    Curve {
        points: vec![(0.0, -1.0), (0.6, -0.4), (0.6, 0.5), (0.0, 1.0)],
        weights: vec![1.0; 4],
        ..spheroid()
    }
}

/// `π∫r²dz` up the meridian: the volume of the whole turn, by Gauss's rule on
/// three points over 800 panels.
fn volume(m: &Curve) -> f64 {
    let half = 0.5 / 800.0;
    let nodes = [
        (-0.6_f64.sqrt(), 5.0 / 9.0),
        (0.0, 8.0 / 9.0),
        (0.6_f64.sqrt(), 5.0 / 9.0),
    ];
    let mut sum = 0.0;
    for i in 0..800 {
        for (x, w) in nodes {
            let ((r, _), (_, dz)) = m.at((f64::from(2 * i + 1) + x) * half);
            sum += w * half * r.powi(2) * dz;
        }
    }
    PI * sum
}

/// How a meridian is turned.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Turn {
    /// The whole turn, on this many walls.
    Whole(usize),
    /// A quarter, on one wall and two planes.
    Quarter,
    /// Three quarters, on one wall and two planes.
    ThreeQuarters,
}

impl Turn {
    /// The arcs of its walls.
    fn arcs(self) -> Vec<Curve> {
        match self {
            Self::Whole(walls) => round(walls),
            Self::Quarter => round(4)[..1].to_vec(),
            // Each quarter by quartics: the quadratic's homogeneous net times
            // `1 + 2(1 − c)·t(1 − t)`, with which the quarters meet with one
            // derivative.
            Self::ThreeQuarters => {
                let factor = [1.0, 2.0 - FRAC_1_SQRT_2, 1.0];
                let choose = [[1.0, 2.0, 1.0, 0.0, 0.0], [1.0, 4.0, 6.0, 4.0, 1.0]];
                let mut net: Vec<[f64; 3]> = Vec::new();
                for q in &round(4)[..3] {
                    let mut h = [[0.0; 3]; 5];
                    for (i, (&(x, y), &w)) in q.points.iter().zip(&q.weights).enumerate() {
                        for (j, f) in factor.iter().enumerate() {
                            let c = choose[0][i] * choose[0][j] / choose[1][i + j] * f;
                            for (h, p) in h[i + j].iter_mut().zip([x * w, y * w, w]) {
                                *h += c * p;
                            }
                        }
                    }
                    // The joint is the middle of its neighbours, and no point of
                    // the net.
                    net.pop();
                    net.extend(&h[usize::from(!net.is_empty())..]);
                }
                let mut knots = vec![0.0; 5];
                knots.extend([1.0 / 3.0; 3]);
                knots.extend([2.0 / 3.0; 3]);
                knots.extend([1.0; 5]);
                let mut points: Vec<_> = net.iter().map(|p| (p[0] / p[2], p[1] / p[2])).collect();
                points[0] = (1.0, 0.0);
                *points.last_mut().unwrap() = (0.0, -1.0);
                vec![Curve {
                    degree: 4,
                    knots,
                    points,
                    weights: net.iter().map(|p| p[2]).collect(),
                }]
            }
        }
    }

    fn share(self) -> f64 {
        match self {
            Self::Whole(_) => 1.0,
            Self::Quarter => 0.25,
            Self::ThreeQuarters => 0.75,
        }
    }
}

/// The meridian `m` turned.
fn turned(m: &Curve, turn: Turn, tol: Tol) -> AtRestBody<f64> {
    let arcs = turn.arcs();
    let knots = |c: &Curve| KnotVector::clamped(c.knots.clone(), c.degree).unwrap();
    let nets: Vec<Arc<NurbsSurface<f64>>> = arcs
        .iter()
        .map(|a| {
            let (mut points, mut weights) = (Vec::new(), Vec::new());
            for (&(x, y), &wa) in a.points.iter().zip(&a.weights) {
                for (&(r, z), &wm) in m.points.iter().zip(&m.weights) {
                    // A foot on the axis is one point, no `-0` among its zeros.
                    points.push(Point3::new(r * x + 0.0, r * y + 0.0, z));
                    weights.push(wa * wm);
                }
            }
            Arc::new(NurbsSurface::new(knots(a), knots(m), points, weights).unwrap())
        })
        .collect();
    let end = |k: usize| Point3::new(0.0, 0.0, m.points[k].1);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(end(0), FaceSense::ALONG).unwrap();
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let up = body.mev_line(lone, end(m.points.len() - 1), tol).unwrap();
    let chords = |he1, he2| MefSite::Chords { he1, he2 };
    let mut faces = vec![seed.face; arcs.len()];
    let mut meridians = vec![up.edge];
    let mut planes = Vec::new();
    if turn.share() == 1.0 {
        let mut right = up.he_plus;
        for i in (1..arcs.len()).rev() {
            let c = body.mef_chord(chords(right, up.he_minus), tol).unwrap();
            faces[i] = c.face;
            meridians.insert(1, c.edge);
            right = c.he_plus;
        }
    } else {
        let axis = body
            .mef_chord(chords(up.he_minus, up.he_plus), tol)
            .unwrap();
        let far = body
            .mef_chord(chords(axis.he_minus, up.he_minus), tol)
            .unwrap();
        faces[0] = axis.face;
        meridians.push(far.edge);
        planes = vec![
            (seed.face, -Vec3::unit_y()),
            (
                far.face,
                if turn == Turn::Quarter {
                    -Vec3::unit_x()
                } else {
                    Vec3::unit_x()
                },
            ),
        ];
    }
    let keys: Vec<_> = nets
        .iter()
        .zip(&faces)
        .map(|(net, &face)| {
            let surface = Surface::Nurbs(Arc::clone(net));
            let sense = FaceSense::ALONG;
            body.set_face_surface(face, FaceSurface::New { surface, sense })
                .unwrap()
        })
        .collect();
    for (face, normal) in planes {
        let frame = geom::Frame::new(Point3::origin(), normal, Vec3::unit_z());
        let surface = Surface::Plane { frame };
        let sense = FaceSense::ALONG;
        body.set_face_surface(face, FaceSurface::New { surface, sense })
            .unwrap();
    }
    for (i, &edge) in meridians.iter().enumerate() {
        let last = i == nets.len();
        let wall = if last { i - 1 } else { i };
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::iso(
                keys[wall],
                if last { 1.0 } else { 0.0 },
                0.0,
                1.0,
                0.0,
                1.0,
            ),
            carrier: StatedCurve::new(Curve3::Nurbs(Arc::new(
                geom_brep::boundary_iso_u(&nets[wall], last).unwrap(),
            ))),
            param_start: 0.0,
            param_end: 1.0,
        };
        body.set_edge_curve(edge, spec, tol).unwrap();
    }
    let edges: Vec<_> = body.edges().map(|(edge, _)| edge).collect();
    for edge in edges {
        let sides = topo::edge_faces(&body, edge).map(|f| body.get_face(f).unwrap().surface);
        let band = Band::linear(tol).unwrap();
        // A smooth join of two walls keeps its chart line.
        if let Ok(across) = body.dihedral_across(edge, sides, band).unwrap()
            && let geom_brep::MustCarryDescription::Intrinsic(spec) = across.description
        {
            body.restate_stored_edge(edge, spec, tol).unwrap();
        }
    }
    topo::finish(topo::Built::of(body), tol).unwrap_or_else(|e| panic!("at rest: {e:?}"))
}

/// The plane through the axis at `deg` round it, its normal on round the turn.
fn through_the_axis(deg: f64, tol: Tol) -> SplitPlane<f64> {
    let (s, c) = (deg / 360.0 * TAU).sin_cos();
    // The coordinate planes are exact.
    let clean = |x: f64| if x.abs() < 1e-15 { 0.0 } else { x };
    SplitPlane {
        origin: Point3::origin(),
        normal: UnitVec3::new(
            Vec3::new(clean(-s), clean(c), 0.0),
            geom_core::test_support::StandIn::Reading,
            Band::linear(tol).unwrap(),
        )
        .unwrap(),
    }
}

/// `body`'s volume is `want`, inside its own certified error, which is small.
fn holds(what: &str, body: &AtRestBody<f64>, want: f64) {
    // A micron of the boundary, at every ε: a half wall's volume takes minutes
    // at the least one.
    let m = body
        .measure(topo::test_support::resolution(1e-6))
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let (v, pad) = (m.enclosure.volume, m.enclosure.volume_pad);
    assert!(
        (v - want).abs() <= pad + 1e-11 && pad < 1e-4,
        "{what}: {v} ± {pad:e}, not {want}"
    );
}

/// The two parts of `body` cut at `deg`, the one on round the turn first.
fn halves(body: &AtRestBody<f64>, deg: f64, tol: Tol) -> [AtRestBody<f64>; 2] {
    let cut = topo::split(body, &through_the_axis(deg, tol), tol)
        .unwrap_or_else(|e| panic!("cut at {deg}: {e:?}"));
    [&cut.above, &cut.below].map(|side| {
        side.body()
            .unwrap_or_else(|| panic!("cut at {deg}: a side is empty"))
            .clone()
    })
}

/// `body` cut at each of `cuts`, each half held to its share of the turn, and
/// each half cut again at the angle beside it.
fn cut_and_cut_again(m: &Curve, turn: Turn, cuts: &[(f64, [f64; 2])], again: &[(f64, [f64; 4])]) {
    let tol = Tol::witness();
    let body = turned(m, turn, tol);
    let whole = volume(m);
    for &(deg, shares) in cuts {
        for (half, share) in halves(&body, deg, tol).iter().zip(shares) {
            holds(&format!("{turn:?} cut at {deg}"), half, share * whole);
        }
    }
    for &(second, shares) in again {
        let first = halves(&body, cuts[0].0, tol);
        let quarters = first.iter().flat_map(|half| halves(half, second, tol));
        for (quarter, share) in quarters.zip(shares) {
            holds(
                &format!("{turn:?} cut at {second} again"),
                &quarter,
                share * whole,
            );
        }
    }
}

/// **A quarter egg splits by a plane through its axis.** Red against: the
/// normal at the pole read off the jet, and the section refused where a
/// collapsed side is on the plane.
#[test]
fn a_quarter_egg_splits_through_its_axis() {
    cut_and_cut_again(
        &egg(),
        Turn::Quarter,
        &[(45.0, [0.125, 0.125]), (10.0, [80.0 / 360.0, 10.0 / 360.0])],
        &[],
    );
}

/// **A whole egg splits along its meridian edges and between them**, on four
/// walls and on two, and its halves split again. On two walls a cut along the
/// edges leaves a half wall with no edge off the plane. Red against: that wall
/// asked to be clear of the plane; an edge on a wall's own side looked for by
/// the feet of its points.
#[test]
fn a_whole_egg_splits_along_its_edges_and_between_them() {
    let half = [0.5; 2];
    let (narrow, wide) = (70.0 / 360.0, 110.0 / 360.0);
    cut_and_cut_again(
        &egg(),
        Turn::Whole(4),
        &[(30.0, half), (0.0, half)],
        &[(100.0, [wide, narrow, narrow, wide])],
    );
}

/// [`a_whole_egg_splits_along_its_edges_and_between_them`]'s egg on two walls.
#[test]
fn an_egg_of_two_half_walls_splits_along_its_edges_and_between_them() {
    cut_and_cut_again(
        &egg(),
        Turn::Whole(2),
        &[(30.0, [0.5; 2]), (0.0, [0.5; 2])],
        &[],
    );
}

/// **Where two lines of one wall end at its pole, each crossing takes the one
/// that leaves its way.** The plane runs along one side of the wall and
/// through its middle. Red against: the site read by its place alone, which is
/// on both.
#[test]
fn a_wall_cut_in_two_lines_from_one_pole_splits() {
    cut_and_cut_again(
        &egg(),
        Turn::ThreeQuarters,
        &[(0.0, [0.5, 0.25]), (120.0, [150.0 / 360.0, 120.0 / 360.0])],
        &[],
    );
}

/// Cuts `body` by the plane at `origin` along `normal`, and holds each side to
/// its share, `0.0` for a side with nothing on it.
fn cut_by(
    what: &str,
    body: &AtRestBody<f64>,
    (origin, normal): (Point3<f64>, Vec3<f64>),
    shares: [f64; 2],
) {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let normal = UnitVec3::new(normal, geom_core::test_support::StandIn::Reading, band).unwrap();
    let cut = topo::split(body, &SplitPlane { origin, normal }, tol)
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
    for (side, share) in [&cut.above, &cut.below].into_iter().zip(shares) {
        match side.body() {
            Some(half) => holds(what, half, share * volume(&egg())),
            None => assert!(share == 0.0, "{what}: a side is empty"),
        }
    }
}

/// **A plane along an edge cuts there however it is stated**: about any point
/// of itself, with its normal either way or with a `-0`, along either flat face
/// of the body, and with the body and the plane moved together. Red against: a
/// line's proof read only for the plane that has the numbers it was made with.
#[test]
fn a_plane_along_an_edge_cuts_however_it_is_stated() {
    let tol = Tol::witness();
    let body = turned(&egg(), Turn::ThreeQuarters, tol);
    let (half, quarter) = (0.5, 0.25);
    let at = Point3::new;
    let along = Vec3::new;
    for (what, plane, shares) in [
        (
            "up the axis",
            (at(0.0, 0.0, 0.5), along(0.0, 1.0, 0.0)),
            [half, quarter],
        ),
        (
            "off the axis",
            (at(0.3, 0.0, -0.7), along(-0.0, 1.0, 0.0)),
            [half, quarter],
        ),
        (
            "turned about",
            (at(0.0, 0.0, 0.0), along(0.0, -1.0, 0.0)),
            [quarter, half],
        ),
        (
            "the other face",
            (at(0.0, 0.25, 3.0), along(-1.0, 0.0, 0.0)),
            [half, quarter],
        ),
        (
            "its normal back",
            (at(0.0, 0.0, 0.0), along(1.0, -0.0, 0.0)),
            [quarter, half],
        ),
    ] {
        cut_by(what, &body, plane, shares);
    }
    let turn = geom_core::Affine3::rotation_about_axis(
        Point3::origin(),
        along(1.0, 2.0, 3.0).normalize(),
        0.7,
    );
    let map = geom_core::Affine3::translation(along(0.1, 0.2, 0.3)) * turn;
    let moved = topo::transform_rigid(&body, &geom_core::test_support::rigid(&map, tol)).unwrap();
    let moved = topo::finish(topo::Built::of(moved), tol).unwrap();
    let plane = (
        map.transform_point(Point3::origin()),
        map.transform_vec(Vec3::unit_y()),
    );
    cut_by("moved with its body", &moved, plane, [half, quarter]);
}

/// **A plane turned off an edge by no more than a rounding, or a part of the
/// band, cuts along it**, on four walls and beside a quarter's one. Red
/// against: the section's cells taken at the first cut that reads, whose sine
/// is then the turn itself.
#[test]
fn a_plane_turned_off_an_edge_within_the_band_cuts_along_it() {
    let tol = Tol::witness();
    let (whole, quarter) = (
        turned(&egg(), Turn::Whole(4), tol),
        turned(&egg(), Turn::Quarter, tol),
    );
    for by in [1e-15, 0.05 * Band::linear(tol).unwrap().zero()] {
        for turn in [by, -by] {
            let plane = (Point3::origin(), Vec3::new(-turn, 1.0, 0.0));
            cut_by(&format!("whole, {turn:e}"), &whole, plane, [0.5; 2]);
            cut_by(&format!("quarter, {turn:e}"), &quarter, plane, [0.25, 0.0]);
        }
    }
}

/// **A Boolean with a face through a pole refuses by name.** Red against the
/// section handed on, whose sites the Boolean reads by their place: it then
/// comes to no end in minutes. `a_section_through_a_pole_is_refused_by_name`
/// (`boolean/section_cert_spline_rows.rs`) says the same at once.
#[test]
fn a_boolean_with_a_face_through_a_pole_refuses_by_name() {
    let tol = Tol::witness();
    let egg = turned(&egg(), Turn::Whole(4), tol);
    let tool = topo::test_support::brick::<f64>((0.0, 2.0), (-2.0, 2.0), (-2.0, 2.0), tol);
    let tool = topo::finish(topo::Built::of(tool), tol).unwrap();
    for refused in [
        topo::union(&egg, &tool, tol).unwrap_err(),
        topo::subtract(&egg, &tool, tol).unwrap_err(),
    ] {
        assert!(
            format!("{refused:?}").contains("only a split reads the section from there yet"),
            "{refused:?}"
        );
    }
}

/// **A spheroid stored as a net splits as the egg does.**
#[test]
fn a_spheroid_stored_as_a_net_splits_through_its_axis() {
    assert!((volume(&spheroid()) - 6.4 / 3.0 * PI).abs() < 1e-11);
    cut_and_cut_again(&spheroid(), Turn::Quarter, &[(45.0, [0.125; 2])], &[]);
}

/// **A wall that leaves its axis aslant refuses**: the point is an apex, where
/// the normal turns with the ray, and no one plane is tangent to it.
#[test]
fn a_plane_through_an_apex_refuses() {
    let tol = Tol::witness();
    let body = turned(&apexes(), Turn::Quarter, tol);
    let refused = topo::split(&body, &through_the_axis(45.0, tol), tol).unwrap_err();
    assert!(
        matches!(
            &refused,
            topo::SplitError::Reduce(topo::SplitReduceError::WallSection { why, .. })
                if format!("{why:?}") == "NoNormal"
        ),
        "{refused:?}"
    );
}
