//! **A vertex between two edges of one plane-by-spline or spline-by-spline
//! pair is joined away**, the pair read on each wall's own chart.
//!
//! The pose is a boss on a lofted barrel's top, flush with one side, and
//! then everything above the barrel shaved off: the boss's foot had cut
//! the top's rim in three, and the shave must hand the plain barrel back.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Point3, Tol};
use profile::{ProfileLoop, RawLoop, SketchPlane};
use sweep::test_support::{brick, finished, loft_body_on_nets_construction};
use topo::construction::Construct;
use topo::{AtRestBody, Body};

use crate::common::oracles::volume_slack;

/// The square loft of degree 2 through half-widths `w` at `z = -1, 0, 1`.
fn barrel(w: [f64; 3], tol: Tol) -> Body<f64> {
    loft(w, 2, tol)
}

/// The square loft of `degree` through half-widths `w` at `z = -1, 0, 1`,
/// every wall held as its net: at degree 1 each is flat.
fn loft(w: [f64; 3], degree: usize, tol: Tol) -> Body<f64> {
    let square = |s: f64| {
        vec![ProfileLoop::polygon(
            [(-s, -s), (s, -s), (s, s), (-s, s)].map(|(x, y)| Point2::new(x, y)),
        )]
    };
    let places = [-1.0, 0.0, 1.0].map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, z)));
    loft_body_on_nets_construction::<f64>(
        &w.map(square),
        &places,
        &sweep::LoftMatch::InOrder,
        degree,
        tol,
    )
    .expect("the loft builds")
    .body
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64), tol: Tol) -> AtRestBody<f64> {
    finished("block", brick::<f64>(x, y, z, tol), tol)
}

fn cells(body: &Body<f64>) -> (usize, usize, usize) {
    (
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
    )
}

/// The certified volume, with how far it may stand from a closed form.
fn volume(body: &AtRestBody<f64>, want: f64, tol: Tol) -> (f64, f64) {
    let m = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .expect("the body measures")
        .enclosure;
    (m.volume, volume_slack(&m, want))
}

/// `w`'s barrel, bossed along `x` on its `+y` rim and shaved at the top.
/// `boss_first` names the boss before the barrel, which lists the rim's
/// edges in another order.
fn bossed_and_shaved(
    w: [f64; 3],
    x: (f64, f64),
    boss_first: bool,
    tol: Tol,
) -> (AtRestBody<f64>, AtRestBody<f64>) {
    let plain = finished("barrel", barrel(w, tol), tol);
    let boss = block(x, (0.5, w[2]), (1.0, 1.5), tol);
    let (a, b) = if boss_first {
        (&boss, &plain)
    } else {
        (&plain, &boss)
    };
    let bossed = topo::union(a, b, tol).expect("the boss joins the barrel");
    let bossed = finished("bossed", (*bossed.body().unwrap().body).clone(), tol);
    let above = block((-3.0, 3.0), (-3.0, 3.0), (1.0, 3.0), tol);
    let shaved = topo::subtract(&bossed, &above, tol).expect("the boss shaves off");
    let shaved = finished("shaved", (*shaved.body().unwrap().body).clone(), tol);
    (plain, shaved)
}

/// How many edges run on a spline.
fn on_splines(body: &Body<f64>) -> usize {
    let carrier = |e| body.get_curve_geom(body.get_edge(e).unwrap().curve);
    let certified = |e| carrier(e).and_then(topo::CurveGeom::certified).unwrap();
    body.edges()
        .filter(|&(e, _)| matches!(certified(e).carrier(), geom::Curve3::Nurbs(_)))
        .count()
}

/// The shaved barrel is the plain one: its cells, the kinds of its edges'
/// carriers, its volume, a closed mesh, and no vertex left to join.
fn assert_plain(what: &str, plain: &AtRestBody<f64>, shaved: &AtRestBody<f64>, tol: Tol) {
    assert_eq!(cells(shaved), cells(plain), "{what}: the barrel's cells");
    assert_eq!(cells(shaved), (6, 12, 8), "{what}");
    assert_eq!(
        on_splines(shaved),
        on_splines(plain),
        "{what}: a rim's line stays one"
    );
    let (want, _) = volume(plain, 0.0, tol);
    let (got, slack) = volume(shaved, want, tol);
    assert!((got - want).abs() <= 2.0 * slack, "{what}: {got} is {want}");
    let mesh = mesh::tessellate(shaved, 1e-2, tol).expect("the shaved barrel meshes");
    mesh::validate::check_mesh(&mesh).expect("the mesh is closed");
    let band = Band::linear(tol).unwrap();
    assert!(topo::joinable_vertices(shaved, band).unwrap().is_empty());
}

#[test]
fn a_barrel_bossed_at_its_rim_and_shaved_is_the_barrel_again() {
    let tol = Tol::witness();
    // `∫ 4 w(z)²` with `w = 1.2 − 0.2 z²`.
    let bulging = 10.304;
    for (w, boss_first) in [
        ([1.0, 1.2, 1.0], false),
        ([1.0, 1.2, 1.0], true),
        ([1.0, 0.8, 1.0], false),
        ([1.0, 1.1, 1.3], false),
    ] {
        let (plain, shaved) = bossed_and_shaved(w, (-0.3, 0.2), boss_first, tol);
        let what = format!("{w:?}, the boss first: {boss_first}");
        assert_plain(&what, &plain, &shaved, tol);
        if w[1] == 1.2 {
            let (got, slack) = volume(&shaved, bulging, tol);
            assert!((got - bulging).abs() <= slack, "{got} is {bulging}");
        }
    }
}

/// **Two sections of one plane join where their nets part in the last
/// bit**: a barrel cut flat, notched at its rim, then cut at the notch's
/// floor. The floor's edge on the wall and the new cut's are chords of one
/// section reached from two planes that round apart, so neither net is the
/// other's by content. The result is the barrel cut there in one go. Red
/// where a spline kept beside another net has no far end read on it.
#[test]
fn a_barrel_notched_at_its_rim_and_cut_at_the_floor_is_the_barrel_cut_there() {
    let tol = Tol::witness();
    let less = |body: &AtRestBody<f64>, tool: &AtRestBody<f64>| {
        let cut = topo::subtract(body, tool, tol).expect("the cut builds");
        finished("cut", (*cut.body().unwrap().body).clone(), tol)
    };
    let above = |z: f64| block((-5.0, 5.0), (-5.0, 5.0), (z, 2.0), tol);
    let whole = finished("barrel", barrel([1.0, 1.2, 1.0], tol), tol);
    let short = less(&whole, &above(0.31));
    let notched = less(&short, &block((-0.3, 0.2), (0.4, 1.7), (0.11, 0.71), tol));
    let got = less(&notched, &above(0.11));
    assert_plain("the notch", &less(&whole, &above(0.11)), &got, tol);
}

/// Every strut of the loft of `degree`, `count` in all, split at a quarter:
/// each lies between two walls, both read on their charts, and joins back.
fn every_split_strut_joins_back(degree: usize, count: usize) {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut body = loft([1.0, 1.2, 1.0], degree, tol);
    let whole = cells(&body);
    let lofted = |he| {
        let face = body.face_of_half_edge(he).unwrap();
        body.face_surface(face).unwrap().spline_chart().is_some()
    };
    let height = |v| {
        let p = body.get_point(body.get_vertex(v).unwrap().point);
        p.unwrap().z
    };
    let struts: Vec<_> = body
        .edges()
        .filter(|&(k, e)| {
            let (a, b) = body.edge_vertices(k).unwrap();
            // Two slabs' walls meet along a level edge, no strut.
            lofted(e.he_plus) && lofted(e.he_minus) && height(a) != height(b)
        })
        .map(|(k, _)| k)
        .collect();
    assert_eq!(struts.len(), count);
    let mut split = Vec::new();
    for e in struts {
        let curve = body.get_curve_geom(body.get_edge(e).unwrap().curve);
        let (t0, t1) = curve.and_then(topo::CurveGeom::certified).unwrap().params();
        let at = t0 + (t1 - t0) * 0.25;
        split.push(
            body.split_edge(e, at, tol)
                .expect("the strut splits")
                .vertex,
        );
    }
    split.sort();
    let mut read = topo::joinable_vertices(&body, band).expect("every split vertex is read");
    read.sort();
    assert_eq!(read, split);
    body.join_edges(band, tol).expect("the struts join");
    assert_eq!(cells(&body), whole);
}

#[test]
fn every_split_strut_of_a_barrel_joins_back() {
    every_split_strut_joins_back(2, 4);
}

/// Of degree 1 the loft bends at its middle section, and it is cut there
/// into one wall per slab, so no wall's chart holds a crease and each
/// slab's struts join back.
#[test]
fn every_split_strut_of_a_loft_bent_at_a_section_joins_back() {
    let body = loft([1.0, 1.2, 1.0], 1, Tol::witness());
    let nets = body
        .faces()
        .filter_map(|(f, _)| body.face_surface(f).unwrap().spline_chart());
    let mut walls = 0;
    for net in nets {
        walls += 1;
        for knots in [net.knot_values_u(), net.knot_values_v()] {
            assert!(knots.crease_values().is_empty(), "a wall keeps a crease");
        }
    }
    assert_eq!(walls, 8);
    every_split_strut_joins_back(1, 8);
}
