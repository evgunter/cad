//! **A spline wall's collapsed side at a dual** (DESIGN `[extensibility]`,
//! `[scalars]`): a side is one point where its row's stored *values* are
//! one, whatever its tangents say, so a body with one finishes at a dual
//! as at its base. Where the tangents differ, the wall has a corner at
//! this parameter and not beside it, and the row keeps each tangent: a
//! derivative read off the wall is the family's.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::chart_singularity::collapsed_sides;
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, StatedCurve};
use geom_core::spline::{KnotVector, Knots, SpanLocate};
use geom_core::{Band, Decide, Dual64, Point2, Point3, Real, Tol, Vec3};
use profile::{ProfileLoop, RawLoop as _};
use sweep::test_support::{
    PINNED_SQUARE, lift_places, rigid_places, stacked_at, turn_about, vertex_struts,
};
use topo::construction::{Construct as _, FaceSurface, MefSite, MevSite};
use topo::{AtRestPolicy, Body, Built};

fn knots<T: SpanLocate>(full: &[f64], degree: usize) -> Knots<T> {
    Knots::from(KnotVector::clamped(full.to_vec(), degree).unwrap()).fixture_at(T::from_f64)
}

/// The egg's meridian, one cubic span from its south pole to its north,
/// level at both ends: `r` at its four control points and `z`. The first
/// `r` is the south end's distance from the axis.
const R: [f64; 4] = [0.0, 1.0, 0.9, 0.0];
const Z: [f64; 4] = [-1.0, -1.0, 1.3, 1.3];

/// The quarter turn of the meridian whose south end stands `south` off
/// the axis: `u` round the axis, `v` up the meridian.
fn quarter<T: SpanLocate>(south: T) -> NurbsSurface<T> {
    let f = T::from_f64;
    let arc = [
        (1.0, 0.0, 1.0),
        (1.0, 1.0, core::f64::consts::FRAC_1_SQRT_2),
        (0.0, 1.0, 1.0),
    ];
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for (x, y, w) in arc {
        for i in 0..4 {
            let r = if i == 0 { south } else { f(R[i]) };
            control.push(Point3::new(r * f(x), r * f(y), f(Z[i])));
            weights.push(f(w));
        }
    }
    NurbsSurface::new(
        knots(&[0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2),
        knots(&[0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3),
        control,
        weights,
    )
    .unwrap()
}

/// **A quarter of an egg**: `wall` between the planes `y = 0` and
/// `x = 0`, which meet along the axis from pole to pole. Laid as chords,
/// then the surfaces, then each meridian as the wall's own side.
fn egg<T: Decide + AtRestPolicy>(wall: NurbsSurface<T>, tol: Tol) -> Body<T> {
    let (zero, one) = (T::zero(), T::one());
    let nv = wall.control_counts().1;
    let (south, north) = (wall.control()[0], wall.control()[nv - 1]);
    let wall = Arc::new(wall);
    let mut b = Body::<T>::new();
    let seed = b.mvfs(south, FaceSense::ALONG).unwrap();
    let site = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let near = b.mev_line(site, north, tol).unwrap();
    let chord = |he1, he2| MefSite::Chords { he1, he2 };
    let axis = b
        .mef_chord(chord(near.he_minus, near.he_plus), tol)
        .unwrap();
    let far = b
        .mef_chord(chord(axis.he_minus, near.he_minus), tol)
        .unwrap();
    let mut set = |face, surface| {
        let sense = FaceSense::ALONG;
        b.set_face_surface(face, FaceSurface::New { surface, sense })
            .unwrap()
    };
    let plane = |normal, u| Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), normal, u),
    };
    let on_wall = set(axis.face, Surface::Nurbs(Arc::clone(&wall)));
    set(seed.face, plane(-Vec3::unit_y(), Vec3::unit_x()));
    set(far.face, plane(-Vec3::unit_x(), Vec3::unit_y()));
    for (edge, last) in [(near.edge, false), (far.edge, true)] {
        let u = if last { one } else { zero };
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::iso(on_wall, u, zero, one, zero, one),
            carrier: StatedCurve::new(Curve3::Nurbs(Arc::new(
                geom_brep::boundary_iso_u(&wall, last).unwrap(),
            ))),
            param_start: zero,
            param_end: one,
        };
        b.set_edge_curve(edge, spec, tol).unwrap();
    }
    let band = Band::linear(tol).unwrap();
    for edge in [near.edge, axis.edge, far.edge] {
        let sides = topo::edge_faces(&b, edge).map(|f| b.get_face(f).unwrap().surface);
        match b.dihedral_across(edge, sides, band).unwrap() {
            Ok(across) => {
                if let geom_brep::MustCarryDescription::Intrinsic(d) = across.description {
                    b.restate_stored_edge(edge, d, tol).unwrap();
                }
            }
            // A meridian, whose wedge has no reading over its span where
            // the wall has no normal, at the poles: it keeps its chart line.
            Err(geom_brep::WedgeRefusal::InBand(why))
                if why.rung() == geom_brep::WedgeRung::Span => {}
            Err(why) => panic!("the wedge at {edge:?}: {why:?}"),
        }
    }
    b
}

/// **A wall's part of a volume**, `⅓∫∫ S·(S_u × S_v)` over its whole
/// chart by Gauss's rule, a wall of one span each way: at a dual with its
/// derivative.
fn flux<T: SpanLocate>(wall: &NurbsSurface<T>) -> T {
    // Eight points to a panel, two panels each way.
    const NODES: [(f64, f64); 4] = [
        (0.183_434_642_495_649_8, 0.362_683_783_378_362),
        (0.525_532_409_916_329, 0.313_706_645_877_887_3),
        (0.796_666_477_413_626_7, 0.222_381_034_453_374_48),
        (0.960_289_856_497_536_3, 0.101_228_536_290_376_26),
    ];
    let nodes: Vec<(f64, f64)> = (0..2)
        .flat_map(|i| {
            let mid = (f64::from(i) + 0.5) / 2.0;
            NODES
                .into_iter()
                .flat_map(move |(x, w)| [(mid - x / 4.0, w / 4.0), (mid + x / 4.0, w / 4.0)])
        })
        .collect();
    let mut sum = T::zero();
    for &(u, wu) in &nodes {
        for &(v, wv) in &nodes {
            let jet = wall.ders(T::from_f64(u), T::from_f64(v));
            let x = jet.point - Point3::origin();
            sum = sum + x.dot(jet.du.cross(jet.dv)) * T::from_f64(wu * wv / 3.0);
        }
    }
    sum
}

fn near(what: &str, got: f64, want: f64, by: f64) {
    assert!((got - want).abs() <= by, "{what}: {got}, not {want}");
}

/// The one spline wall of `body`.
fn wall_of<T: Real>(body: &Body<T>) -> &NurbsSurface<T> {
    let walls: Vec<_> = body
        .faces()
        .filter_map(|(f, _)| body.face_surface(f).unwrap().spline_chart())
        .collect();
    let [wall] = walls[..] else {
        panic!("one spline wall, read {}", walls.len())
    };
    wall
}

fn bits(net: &NurbsSurface<f64>) -> Vec<u64> {
    net.control()
        .iter()
        .flat_map(|p| p.to_array().map(f64::to_bits))
        .collect()
}

/// **A revolved wall with a pole at each end finishes at a dual**, where
/// its south pole's row stands still and where it opens: `south` is that
/// end's distance from the axis, zero here, so the row's three points are
/// one and move three ways. The body is its base's, and the wall's part
/// of the volume, which is all of it (both planes hold the origin), has
/// the family's derivative by `south`: with `r` and `z` the meridian's
/// cubics, `V = ¼π∫r²dz` and `∂V/∂south = ¼π∫2r(1 − t)³dz`, the disc
/// that closes an open end being of the second order in `south`.
#[test]
fn an_egg_finishes_at_a_dual_whether_its_pole_opens_or_not() {
    use core::f64::consts::FRAC_PI_4;
    let tol = Tol::witness();
    let base = topo::finish(Built::of(egg(quarter(0.0), tol)), tol).unwrap();
    // `dz = 13.8·t(1 − t)dt` and `r = t(1 − t)(3(1 − t) + 2.7t)`, by
    // `∫tᵃ(1 − t)ᵇ = a!b!/(a + b + 1)!`.
    let volume = FRAC_PI_4 * 13.8 * (9.0 / 504.0 + 16.2 / 630.0 + 7.29 / 504.0);
    let opening = FRAC_PI_4 * 27.6 * (3.0 / 252.0 + 2.7 / 504.0);
    for (what, south, moves) in [
        ("still", Dual64::constant(0.0), 0.0),
        ("opening", Dual64::variable(0.0), opening),
    ] {
        let wall = quarter(south);
        let row = [0, 4, 8].map(|i| wall.control()[i]);
        assert_eq!(
            row.map(|p| [p.x.deriv, p.y.deriv]),
            [[1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].map(|d| d.map(|d| d * south.deriv)),
            "{what}: how the pole's row moves"
        );
        let done = topo::finish(Built::of(egg(wall, tol)), tol)
            .unwrap_or_else(|e| panic!("{what}: the egg finishes, got {e}"));
        let wall = wall_of(&done);
        assert_eq!(collapsed_sides(wall).len(), 2, "{what}: a pole each end");
        let copy = wall_of(done.base());
        assert_eq!(bits(copy), bits(wall_of(&base)), "{what}: its base's wall");
        assert_eq!(collapsed_sides(copy).len(), 2, "{what}: its base's poles");
        let refined = wall.refine_knots_u(&[0.3, 0.55]).unwrap();
        assert_eq!(
            collapsed_sides(&refined).len(),
            2,
            "{what}: a pole each end of the refined wall"
        );
        for (which, net) in [("wall", wall), ("refined wall", &refined)] {
            let got = flux(net);
            near(&format!("{what}: {which}"), got.value, volume, 1e-12);
            near(
                &format!("{what}: {which}'s motion"),
                got.deriv,
                moves,
                1e-12,
            );
        }
    }
}

/// **A skin's row that is one point here and not beside it**: through
/// three sections at v-degree 2, each a segment from `(0.1, 0.2, 0.7)`,
/// whose start moves in the middle section alone. The wall's side is that
/// point to the bit, where the solve would round it, and it moves as the
/// interpolant through the sections does: by the central difference of
/// the skin at `f64`, which is the slope itself, the skin being linear in
/// its points. Once with the row's weight one constant, once not, whose
/// row the skin solves in homogeneous coordinates.
#[test]
fn a_skins_row_of_one_value_moves_as_its_sections_do() {
    fn skinned<T: SpanLocate>(middle: T, weights: [f64; 3]) -> NurbsSurface<T> {
        let f = T::from_f64;
        let sections: Vec<_> = [(0.0, T::zero()), (0.4, middle), (1.7, T::zero())]
            .into_iter()
            .zip(weights)
            .map(|((z, x), w)| {
                let ends = vec![
                    Point3::new(f(0.1) + x, f(0.2), f(0.7)),
                    Point3::new(f(2.0), f(z), f(z)),
                ];
                NurbsCurve3::new(knots(&[0.0, 0.0, 1.0, 1.0], 1), ends, vec![f(w), f(1.0)]).unwrap()
            })
            .collect();
        let params = [0.0, 0.37, 1.0].map(f);
        sweep::skin_on(&sections, 2, &params).unwrap()
    }
    for (what, weights) in [("one weight", [1.0; 3]), ("three weights", [1.0, 1.3, 0.8])] {
        let dual = skinned(Dual64::variable(0.0), weights);
        let base = skinned(0.0, weights);
        assert_eq!(
            collapsed_sides(&dual).len(),
            1,
            "{what}: one collapsed side"
        );
        let values: Vec<_> = dual
            .control()
            .iter()
            .flat_map(|p| p.to_array().map(|x| x.value.to_bits()))
            .collect();
        assert_eq!(values, bits(&base), "{what}: its base's net");
        let h = 1e-3;
        let (up, down) = (skinned(h, weights), skinned(-h, weights));
        assert_eq!(collapsed_sides(&up).len(), 0, "{what}: no corner beside it");
        for i in 0..=8 {
            let v = f64::from(i) / 8.0;
            let slope = (up.eval(0.0, v).x - down.eval(0.0, v).x) / (2.0 * h);
            let got = dual
                .eval(Dual64::constant(0.0), Dual64::constant(v))
                .x
                .deriv;
            near(
                &format!("{what}: the side's motion at v = {v}"),
                got,
                slope,
                1e-12,
            );
        }
        let at_middle = dual.eval(Dual64::constant(0.0), Dual64::constant(0.37));
        near(
            &format!("{what}: the middle section"),
            at_middle.x.deriv,
            1.0,
            1e-12,
        );
    }
}

/// **A loft's volume, summed over its body's own faces**: each spline
/// wall's [`flux`], and each cap, a polygon, by the fan of its corners,
/// each read where the carrier of the edge that leaves it starts.
fn volume(body: &Body<Dual64>) -> Dual64 {
    let start = |he| {
        let key = body.get_half_edge(he).unwrap().edge;
        let curve = body.edge(key).unwrap().certified().unwrap();
        let edge = body.get_edge(key).unwrap();
        let (t0, t1) = curve.params();
        let t = if edge.he_plus == he { t0 } else { t1 };
        curve.carrier().eval(t) - Point3::origin()
    };
    let mut sum = Dual64::constant(0.0);
    for (key, face) in body.faces() {
        let part = if let Some(wall) = body.face_surface(key).unwrap().spline_chart() {
            face.sense.signed(flux(wall))
        } else {
            let ends = body.face(key).unwrap().half_edges();
            let ends: Vec<_> = ends.into_iter().map(start).collect();
            (1..ends.len() - 1).fold(Dual64::constant(0.0), |fan, k| {
                fan + ends[0].dot(ends[k].cross(ends[k + 1])) / Dual64::constant(6.0)
            })
        };
        sum = sum + part;
    }
    sum
}

fn collapsed(body: &Body<Dual64>) -> usize {
    body.faces()
        .filter_map(|(f, _)| body.face_surface(f).unwrap().spline_chart())
        .map(|wall| collapsed_sides(wall).len())
        .sum()
}

/// **A loft whose walls run from sides to corners has its family's
/// derivative**: a triangle of circumradius 2 under the half turn of one
/// of circumradius `r`, 2 m apart, six flat walls each with one side a
/// corner. The section at height `2t` is `(1 − t)` of the one and `t` of
/// the other, whose area over a circumradius of 1 is `c = ¾√3` a
/// triangle and `2c` mixed, so `V = 2c(2 + r)²/3`.
#[test]
fn a_loft_that_comes_to_corners_moves_as_its_sections_do() {
    let tol = Tol::witness();
    let triangle = |r: Dual64, from: f64| {
        vec![ProfileLoop::polygon((0..3).map(|k| {
            let (s, c) = (core::f64::consts::TAU * (from + f64::from(k) / 3.0)).sin_cos();
            Point2::new(r * Dual64::constant(c), r * Dual64::constant(s))
        }))]
    };
    let l = sweep::loft_body::<Dual64>(
        &[
            triangle(Dual64::constant(2.0), 0.0),
            triangle(Dual64::variable(2.0), 1.0 / 6.0),
        ],
        &lift_places(&stacked_at(&[0.0, 2.0]), tol),
        &vertex_struts(&[&[(3, &[0, 1, 1, 2, 2, 3]), (3, &[0, 0, 1, 1, 2, 2])]]),
        1,
        tol,
    )
    .unwrap_or_else(|e| panic!("the loft builds, got {e}"));
    assert_eq!(collapsed(&l.body), 6, "one corner a wall");
    let (got, c) = (volume(&l.body), 0.75 * 3.0_f64.sqrt());
    near("the volume", got.value, 2.0 * c * 16.0 / 3.0, 1e-12);
    near("its derivative", got.deriv, 4.0 * c * 4.0 / 3.0, 1e-12);
}

/// **A pinned corner that the sections move apart**: a square under
/// itself turned about its corner 0, which both sections hold, the upper
/// one sliding along its own `x`. Beside this parameter the corner is two
/// points with a strut between them; here it is one vertex, a corner of
/// the two walls beside it, whose rows move as their sections do. So the
/// volume over the body's faces has the derivative of the family's, by
/// the central difference of the loft of the two slid outlines: its
/// sides ruled one by one, and its two caps.
#[test]
fn a_pinned_corner_moves_as_each_section_does() {
    let tol = Tol::witness();
    let places = [0.0, 0.5].map(|by| turn_about([-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], by));
    let square = |slide: Dual64| {
        vec![ProfileLoop::polygon(PINNED_SQUARE.map(|(x, y)| {
            Point2::new(Dual64::constant(x) + slide, Dual64::constant(y))
        }))]
    };
    let l = sweep::loft_body::<Dual64>(
        &[square(Dual64::constant(0.0)), square(Dual64::variable(0.0))],
        &lift_places(&rigid_places(&places, tol), tol),
        &sweep::LoftMatch::InOrder,
        1,
        tol,
    )
    .unwrap_or_else(|e| panic!("the loft builds, got {e}"));
    assert_eq!(collapsed(&l.body), 2, "the two walls at the pinned corner");
    let family = |slide: f64| {
        let tri = |a: Vec3<f64>, b: Vec3<f64>, c: Vec3<f64>| a.dot(b.cross(c)) / 6.0;
        let at = |i: usize, k: usize| {
            let (x, y) = PINNED_SQUARE[k % 4];
            let x = if i == 1 { x + slide } else { x };
            places[i].transform_point(Point3::new(x, y, 0.0)) - Point3::origin()
        };
        (0..4).fold(0.0, |sum, k| {
            let (a, b, c, d) = (at(0, k), at(0, k + 1), at(1, k + 1), at(1, k));
            // A ruled side is the mean of its two triangulations.
            let side = 0.5 * (tri(a, b, c) + tri(a, c, d) + tri(a, b, d) + tri(b, c, d));
            sum + side + tri(at(1, 0), d, c) - tri(at(0, 0), a, b)
        })
    };
    let (got, h) = (volume(&l.body), 1e-3);
    near("the volume", got.value, family(0.0), 1e-12);
    let slope = (family(h) - family(-h)) / (2.0 * h);
    near("its derivative", got.deriv, slope, 1e-9);
    assert_eq!(lost(&l.body), 1, "the pinned corner's own slope");
}

/// **An arc's sub-arc joint that the sections move apart** the same way: a
/// half disc under itself turned about the line through its apex along
/// `x`, the upper one sliding along that line. The two quarter walls meet
/// at the apex, one point in both sections, where each wall's side is
/// still on the lower section and slides with the upper.
#[test]
fn a_pinned_joint_of_an_arc_moves_as_each_section_does() {
    let tol = Tol::witness();
    let places = [0.0, -0.4].map(|by| turn_about([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], by));
    let f = Dual64::constant;
    let dee = |slide: Dual64| {
        vec![profile::test_support::bulge_loop(vec![
            (Point2::new(f(-1.0) + slide, f(0.0)), f(0.0)),
            (Point2::new(f(1.0) + slide, f(0.0)), f(1.0)),
        ])]
    };
    let l = sweep::loft_body::<Dual64>(
        &[dee(f(0.0)), dee(Dual64::variable(0.0))],
        &lift_places(&rigid_places(&places, tol), tol),
        &sweep::LoftMatch::InOrder,
        1,
        tol,
    )
    .unwrap_or_else(|e| panic!("the loft builds, got {e}"));
    assert_eq!(collapsed(&l.body), 2, "the two quarter walls at the apex");
    for (key, _) in l.body.faces() {
        let Some(wall) = l.body.face_surface(key).unwrap().spline_chart() else {
            continue;
        };
        for (side, _) in collapsed_sides(wall) {
            assert_eq!(side.fixed, geom_brep::ChartAxis::U, "a side up the wall");
            let (lo, hi) = wall.knot_values_u().domain();
            let u = match side.end {
                geom_brep::ChartEnd::Low => lo,
                geom_brep::ChartEnd::High => hi,
            };
            for v in [0.0, 0.25, 1.0] {
                let moves = wall.eval(u, f(v)).to_array().map(|x| x.deriv);
                for (got, want) in moves.into_iter().zip([v, 0.0, 0.0]) {
                    near(&format!("{side} at v = {v}"), got, want, 1e-14);
                }
            }
        }
    }
}

/// How `net` moves, control point by control point and weight by weight,
/// by the central difference of `above` and `below`, `2h` apart.
fn moves_as(
    what: &str,
    net: &NurbsSurface<Dual64>,
    [above, below]: [&NurbsSurface<f64>; 2],
    h: f64,
) {
    let numbers = |net: &NurbsSurface<f64>| -> Vec<f64> {
        (net.control().iter().flat_map(|p| p.to_array()))
            .chain(net.weights().iter().copied())
            .collect()
    };
    let (above, below) = (numbers(above), numbers(below));
    let got: Vec<f64> = (net.control().iter().flat_map(|p| p.to_array()))
        .chain(net.held_weights().to_vec())
        .map(|x| x.deriv)
        .collect();
    assert_eq!(got.len(), above.len(), "{what}: one net");
    for (i, got) in got.into_iter().enumerate() {
        let slope = (above[i] - below[i]) / (2.0 * h);
        near(&format!("{what}: number {i}"), got, slope, 1e-6);
    }
}

/// **A skin's row of one point whose weights move too**: three sections at
/// v-degree 2 whose first poles are one point here and part beside it,
/// under one weight in every section and under three, each standing still
/// and moving. The wall's net moves as the family's.
#[test]
fn a_skins_row_of_one_point_moves_under_weights_that_move() {
    fn net<T: SpanLocate>(t: T, held: [f64; 3], by: [f64; 3]) -> NurbsSurface<T> {
        let f = T::from_f64;
        let section = |i: usize| {
            let (k, z) = (f([0.7, -1.1, 0.4][i]), f([0.0, 0.4, 1.7][i]));
            let poles = vec![
                Point3::new(f(0.1) + t * k, f(0.2) - t * k * f(0.3), f(0.7) + t * z),
                Point3::new(f(1.0), z, z + t * k),
                Point3::new(f(2.0) + t, z, z),
            ];
            let move_ = t * f(by[i]);
            let weights = vec![f(held[i]) + move_, f(0.9), f(1.0) + move_];
            NurbsCurve3::new(knots(&[0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2), poles, weights).unwrap()
        };
        let sections: Vec<_> = (0..3).map(section).collect();
        sweep::skin_on(&sections, 2, &[0.0, 0.37, 1.0].map(f)).unwrap()
    }
    let h = 1e-4;
    for held in [[1.0; 3], [1.3; 3], [1.0, 1.3, 0.8]] {
        for by in [[0.0; 3], [0.5, -0.8, 0.3]] {
            let what = format!("weights {held:?} moving by {by:?}");
            let wall = net(Dual64::variable(0.0), held, by);
            assert_eq!(collapsed_sides(&wall).len(), 1, "{what}");
            moves_as(&what, &wall, [&net(h, held, by), &net(-h, held, by)], h);
        }
    }
}

/// **A wall refined and raised along a side of one point, its weights
/// moving**: the side stays one point, zeros of either sign among its
/// numbers, and the new net moves as the family's.
#[test]
fn a_refined_walls_side_of_one_point_moves_under_weights_that_move() {
    fn net<T: SpanLocate>(t: T) -> NurbsSurface<T> {
        let f = T::from_f64;
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for iu in 0..4 {
            let k = f([0.7, -1.1, 0.4, 2.0][iu]);
            let zero = f(if iu % 2 == 0 { -0.0 } else { 0.0 });
            control.push(Point3::new(f(0.1) + t * k, zero + t * k * k, f(0.3) - t));
            for y in [1.3, 2.6] {
                let x = [0.37, 1.37, 2.37, 3.37][iu];
                control.push(Point3::new(f(x) + t * k, f(y), f(0.7 * x) - t * k));
            }
            for iv in 0..3 {
                let held = [
                    [1.0, 1.3, 0.8],
                    [0.9, 1.1, 1.2],
                    [1.0, 0.7, 1.4],
                    [1.1, 0.6, 1.0],
                ];
                let by = [0.4, -0.3, 0.2, -0.5, 0.1][(iu * 3 + iv) % 5];
                weights.push(f(held[iu][iv]) + t * f(by));
            }
        }
        NurbsSurface::new(
            knots(&[0.0, 0.0, 0.0, 0.45, 1.0, 1.0, 1.0], 2),
            knots(&[0.0, 0.0, 0.5, 1.0, 1.0], 1),
            control,
            weights,
        )
        .unwrap()
    }
    fn refined<T: geom_core::spline::ProjectiveScalar>(
        net: &NurbsSurface<T>,
    ) -> [(&'static str, NurbsSurface<T>); 3] {
        [
            ("a knot inserted twice", net.insert_knot_u(0.37, 2).unwrap()),
            ("refined", net.refine_knots_u(&[0.2, 0.61, 0.61]).unwrap()),
            ("raised", net.elevate_degree_u(2).unwrap()),
        ]
    }
    let h = 1e-4;
    let (above, below) = (refined(&net(h)), refined(&net(-h)));
    for (i, (what, wall)) in refined(&net(Dual64::variable(0.0))).iter().enumerate() {
        assert_eq!(collapsed_sides(wall).len(), 1, "{what}");
        moves_as(what, wall, [&above[i].1, &below[i].1], h);
    }
}

/// The square `[0, 2] × [0, 1.5]` whose every corner moves as `by` says,
/// turned in its plane so that its first side lies along `along`.
fn outline(along: f64, by: impl Fn(Dual64, Dual64) -> [Dual64; 2]) -> Vec<ProfileLoop<Dual64>> {
    let f = Dual64::constant;
    let (sin, cos) = along.sin_cos();
    let corners = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.5), (0.0, 1.5)].map(|(x, y)| {
        let [x, y] = by(f(x), f(y));
        Point2::new(x * f(cos) - y * f(sin), x * f(sin) + y * f(cos))
    });
    vec![ProfileLoop::polygon(corners)]
}

/// `sections` lofted, each turned by its angle about the line through the
/// origin along `along`.
fn hinged(
    sections: &[Vec<ProfileLoop<Dual64>>],
    along: f64,
    v_degree: usize,
) -> sweep::Lofted<Dual64> {
    let tol = Tol::witness();
    let (sin, cos) = along.sin_cos();
    let places: Vec<_> = [0.0, 0.5, 1.1][..sections.len()]
        .iter()
        .map(|&by| turn_about([0.0; 3], [cos, sin, 0.0], by))
        .collect();
    sweep::loft_body::<Dual64>(
        sections,
        &lift_places(&rigid_places(&places, tol), tol),
        &sweep::LoftMatch::InOrder,
        v_degree,
        tol,
    )
    .unwrap_or_else(|e| panic!("the loft builds, got {e}"))
}

/// The vertices of `body` that have no slope.
fn lost(body: &Body<Dual64>) -> usize {
    body.vertex_points()
        .filter(|(_, p)| p.to_array().iter().any(|x| x.deriv.is_nan()))
        .count()
}

/// **The side that two sections hold in common goes two ways at once where
/// they part**: its edge, a line of one direction here and of two beside
/// it, has no slope, nor has an end that parts, and the value of every number
/// is the still build's. Where the two sections move as one it keeps its
/// slope.
#[test]
fn a_hinge_has_a_slope_where_its_sections_move_as_one() {
    let t = Dual64::variable(0.0);
    let still = || outline(0.0, |x, y| [x, y]);
    let slid = || outline(0.0, |x, y| [x + t, y]);
    let turned = || outline(0.0, |x, y| [x, y + x * t]);
    let hinge = |body: &Body<Dual64>| -> [geom_core::Vec3<Dual64>; 2] {
        let flat = |p: Point3<Dual64>| p.y.value.abs() + p.z.value.abs() < 1e-12;
        let at = |he| body.half_edge_start_point(he).unwrap();
        let (_, edge) = (body.edges())
            .find(|(_, e)| flat(at(e.he_plus)) && flat(at(e.he_minus)))
            .expect("the side along x");
        let curve = topo::EdgeView::certified(
            body.edge(body.get_half_edge(edge.he_plus).unwrap().edge)
                .unwrap(),
        )
        .unwrap();
        let Curve3::Line(geom::Line { origin, dir, .. }) = curve.carrier() else {
            panic!("a line")
        };
        [*origin - Point3::origin(), dir.get()]
    };
    let rest = hinged(&[still(), still()], 0.0, 1);
    for (what, upper, ends) in [("slid", slid(), 2), ("turned", turned(), 1)] {
        let l = hinged(&[still(), upper], 0.0, 1);
        assert_eq!(lost(&l.body), ends, "{what}: the hinge's ends");
        for (got, held) in hinge(&l.body).into_iter().zip(hinge(&rest.body)) {
            for (got, held) in got.to_array().into_iter().zip(held.to_array()) {
                assert!(got.deriv.is_nan(), "{what}: the hinge's slope {got:?}");
                assert_eq!(
                    got.value.to_bits(),
                    held.value.to_bits(),
                    "{what}: its value"
                );
            }
        }
    }
    let l = hinged(&[slid(), slid()], 0.0, 1);
    assert_eq!(lost(&l.body), 0, "slid as one");
    let [origin, dir] = hinge(&l.body);
    assert_eq!(origin.to_array().map(|x| x.deriv), [1.0, 0.0, 0.0]);
    assert_eq!(dir.to_array().map(|x| x.deriv), [0.0; 3]);
}

/// **The sections' parameters have no slope where a row of one point comes
/// apart**: three sections at v-degree 2, one corner held by all. Its row
/// abstains from the average of the chords here and counts beside, so the
/// middle section's parameter jumps, and the walls through it with it.
/// Where the three move as one it does not.
#[test]
fn the_middle_sections_parameter_has_no_slope_where_a_held_corner_parts() {
    let t = Dual64::variable(0.0);
    let by = |k: f64| outline(0.0, move |x, y| [x + t * Dual64::constant(k), y]);
    let parted = hinged(&[by(0.0), by(2.0), by(2.2)], 0.0, 2);
    let as_one = hinged(&[by(1.0), by(1.0), by(1.0)], 0.0, 2);
    let [start, middle, end] = parted.section_params[..] else {
        panic!("three sections")
    };
    assert_eq!([start.deriv, end.deriv], [0.0; 2], "the ends are 0 and 1");
    assert!(middle.deriv.is_nan(), "{middle:?}");
    near(
        "its value",
        middle.value,
        as_one.section_params[1].value,
        0.0,
    );
    near("as one", as_one.section_params[1].deriv, 0.0, 1e-15);
}

#[test]
fn zz_probe_shared() {
    let tol = Tol::witness();
    for (name, a) in [
        ("axis x", 0.0f64),
        ("diag", core::f64::consts::FRAC_PI_4),
        ("0.3 rad", 0.3),
        ("1.1 rad", 1.1),
    ] {
        for what in ["width", "slide along", "scale all"] {
            let (c, s) = (a.cos(), a.sin());
            let places = [0.0, 0.5, 1.1].map(|by| turn_about([0.0, 0.0, 0.0], [c, s, 0.0], by));
            let t = Dual64::variable(0.0);
            let f = Dual64::constant;
            let pts = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.5), (0.0, 1.5)].map(|(x, y)| {
                let (x, y) = (f(x), f(y));
                let (x, y) = match what {
                    "width" => (x + x * t, y),
                    "slide along" => (x + t, y),
                    _ => (x + x * t, y + y * t),
                };
                Point2::new(x * f(c) - y * f(s), x * f(s) + y * f(c))
            });
            let outline = || vec![ProfileLoop::polygon(pts)];
            for (k, deg) in [(2, 1), (3, 1), (3, 2)] {
                let sections: Vec<_> = (0..k).map(|_| outline()).collect();
                let l = sweep::loft_body::<Dual64>(
                    &sections,
                    &lift_places(&rigid_places(&places[..k], tol), tol),
                    &sweep::LoftMatch::InOrder,
                    deg,
                    tol,
                );
                let Ok(l) = l else {
                    println!("{name} {what} {k} {deg}: refused {}", l.err().unwrap());
                    continue;
                };
                let (mut lost, mut all) = (0, 0);
                for (_, p) in l.body.vertex_points() {
                    all += 1;
                    let p = p.to_array();
                    if p.iter().any(|x| x.deriv.is_nan()) {
                        lost += 1;
                    }
                }
                println!(
                    "{name} {what} k={k} deg={deg}: vertices lost {lost}/{all}; params {:?}; volume slope {}",
                    l.section_params.iter().map(|x| x.deriv).collect::<Vec<_>>(),
                    volume(&l.body).deriv
                );
            }
        }
    }
    panic!("the table above");
}
