//! **A vertex between two edges of one plane-by-spline or spline-by-spline
//! pair is joined away**, the pair read on each wall's own chart.
//!
//! The pose is a boss on a lofted barrel's top, flush with one side, and
//! then everything above the barrel shaved off: the boss's foot had cut
//! the top's rim in three, and the shave must hand the plain barrel back.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Bounds, Decide, Interval, Point2, Point3, Tol};
use profile::{ProfileLoop, RawLoop, SketchPlane};
use sweep::test_support::{brick, finished, loft_body_construction};
use topo::construction::Construct;
use topo::{AtRestBody, Body};

use crate::common::oracles::volume_slack;

/// The square loft of degree 2 through half-widths `w` at `z = -1, 0, 1`.
fn barrel<T: Decide + Bounds + topo::AtRestPolicy>(w: [f64; 3], tol: Tol) -> Body<T> {
    let square = |s: f64| {
        vec![ProfileLoop::polygon(
            [(-s, -s), (s, -s), (s, s), (-s, s)]
                .map(|(x, y)| Point2::new(T::from_f64(x), T::from_f64(y))),
        )]
    };
    let places = [-1.0, 0.0, 1.0]
        .map(|z| SketchPlane::xy_at(Point3::new(T::zero(), T::zero(), T::from_f64(z))));
    loft_body_construction::<T>(&w.map(square), &places, 2, tol)
        .expect("the barrel lofts")
        .body
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64), tol: Tol) -> AtRestBody<f64> {
    finished("block", brick::<f64>(x, y, z, tol), tol)
}

fn cells<T: Decide>(body: &Body<T>) -> (usize, usize, usize) {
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
fn bossed_and_shaved(w: [f64; 3], x: (f64, f64), tol: Tol) -> (AtRestBody<f64>, AtRestBody<f64>) {
    let plain = finished("barrel", barrel::<f64>(w, tol), tol);
    let boss = block(x, (0.5, w[2]), (1.0, 1.5), tol);
    let bossed = topo::union(&plain, &boss, tol).expect("the boss joins the barrel");
    let bossed = finished("bossed", (*bossed.body().unwrap().body).clone(), tol);
    let above = block((-3.0, 3.0), (-3.0, 3.0), (1.0, 3.0), tol);
    let shaved = topo::subtract(&bossed, &above, tol).expect("the boss shaves off");
    let shaved = finished("shaved", (*shaved.body().unwrap().body).clone(), tol);
    (plain, shaved)
}

/// The shaved barrel is the plain one: its cells, its volume, a closed
/// mesh, and no vertex left to join.
fn assert_plain(what: &str, plain: &AtRestBody<f64>, shaved: &AtRestBody<f64>, tol: Tol) {
    assert_eq!(cells(shaved), cells(plain), "{what}: the barrel's cells");
    assert_eq!(cells(shaved), (6, 12, 8), "{what}");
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
    for w in [[1.0, 1.2, 1.0], [1.0, 0.8, 1.0], [1.0, 1.1, 1.3]] {
        let (plain, shaved) = bossed_and_shaved(w, (-0.3, 0.2), tol);
        assert_plain(&format!("{w:?}"), &plain, &shaved, tol);
        if w[1] == 1.2 {
            let (got, slack) = volume(&shaved, bulging, tol);
            assert!((got - bulging).abs() <= slack, "{got} is {bulging}");
        }
    }
}

/// Every strut of the barrel split at a quarter: each lies between two
/// walls, both read on their charts, and joins back.
fn every_split_strut_joins_back<T: Decide + Bounds + topo::AtRestPolicy>() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut body = barrel::<T>([1.0, 1.2, 1.0], tol);
    let whole = cells(&body);
    let on_spline = |body: &Body<T>, he| {
        let face = body.face_of_half_edge(he).unwrap();
        body.face_surface(face).unwrap().spline_chart().is_some()
    };
    let struts: Vec<_> = body
        .edges()
        .filter(|(_, e)| on_spline(&body, e.he_plus) && on_spline(&body, e.he_minus))
        .map(|(k, _)| k)
        .collect();
    assert_eq!(struts.len(), 4);
    let mut split = Vec::new();
    for e in struts {
        let curve = body.get_curve_geom(body.get_edge(e).unwrap().curve);
        let (t0, t1) = curve.and_then(topo::CurveGeom::certified).unwrap().params();
        let at = t0 + (t1 - t0) * T::from_f64(0.25);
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
fn every_split_strut_of_a_barrel_joins_back_at_f64() {
    every_split_strut_joins_back::<f64>();
}

#[test]
fn every_split_strut_of_a_barrel_joins_back_at_interval() {
    every_split_strut_joins_back::<Interval>();
}
