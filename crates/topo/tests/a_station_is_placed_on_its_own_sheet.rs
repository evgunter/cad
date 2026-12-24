//! **A station of a spline face is placed on the sheet it lies on**
//! (`topo::cell_region::station_region`). A spline wall may pass through
//! itself where the face on it does not: there one point of space is two of
//! the wall's chart, one in the face's trim and one off it, and only the
//! first is a point of the face.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::NurbsSurface;
use geom_core::{Band, Point3, Tol};
use topo::cell_region::station_region;
use topo::clearance::{Budgets, Crossing, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::test_support::{barrel_segment, straight_barrel};
use topo::{Body, FaceContainment, FaceKey};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The straight barrel's wall with the side about `u = 0.2` pushed at
/// mid-height through the side across the axis, about `u = 0.7`: it passes
/// out through it and back along one closed curve. The two columns moved
/// reach no rim, and no `u` past 5/16.
fn speared() -> NurbsSurface<f64> {
    let wall = straight_barrel();
    let mut control = wall.control().to_vec();
    for (k, x, y) in [(3, -1.0, -4.0), (4, -1.5, -4.0)] {
        control[3 * k + 1] = Point3::new(x, y, 0.5);
    }
    let (u, v) = (wall.knot_values_u().clone(), wall.knot_values_v().clone());
    NurbsSurface::new(u, v, control, wall.weights().to_vec()).unwrap()
}

/// Two places `u` of the speared wall that are one point at mid-height, the
/// first on the side pushed through and the second on the side it passes
/// through: Newton's steps on the two sections' difference.
fn where_it_meets() -> (f64, f64) {
    let wall = speared();
    let (mut p, mut q) = (0.14, 0.76);
    for _ in 0..50 {
        let gap = wall.eval(p, 0.5) - wall.eval(q, 0.5);
        let along = |u: f64| (wall.eval(u + 1e-7, 0.5) - wall.eval(u - 1e-7, 0.5)) * 5e6;
        let (a, b) = (along(p), along(q));
        let turn = b.x * a.y - a.x * b.y;
        p += (gap.x * b.y - gap.y * b.x) / turn;
        q += (gap.x * a.y - gap.y * a.x) / turn;
    }
    (p, q)
}

fn wall_of(body: &Body<f64>) -> FaceKey {
    let curved = |k: &FaceKey| body.face_surface(*k).unwrap().kind() == geom::SurfaceKind::Nurbs;
    body.faces().map(|(k, _)| k).find(curved).unwrap()
}

fn asked(body: &Body<f64>, faces: Vec<FaceKey>) -> Embedding {
    let of = topo::geometric(body, Tol::witness()).expect("tier 3 passes the segment");
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    embedded(&of, faces, band(), budgets).verdict
}

/// **A station off the trim is off the face, though another sheet of the
/// wall in the face passes through its point**: the face over `[0.5, 0.9]`,
/// at the point the wall passes through itself.
///
/// *Breaks if* a station is placed by its point of space.
#[test]
fn a_station_off_the_trim_is_off_the_face() {
    let body = barrel_segment(&speared(), (0.5, 0.9), Tol::witness());
    let wall = wall_of(&body);
    let (off, on) = where_it_meets();
    let apart = speared().eval(off, 0.5).distance(speared().eval(on, 0.5));
    assert!(apart < 1e-13, "one point of space: {apart:e}");
    assert!(off < 0.5 && 0.5 < on && on < 0.9, "{off}, {on}");
    let placed = |u| station_region(&body, wall, (u, 0.5), band());
    assert_eq!(
        (placed(on), placed(off)),
        (Some(FaceContainment::In), Some(FaceContainment::Out))
    );
}

/// **A valid solid on a wall that passes through itself off the face is not
/// told it crosses itself**: its wall face is embedded, and so is the solid.
///
/// The row holds the reading, not the station's placement alone: the region
/// reader drops the other sheet's cells before a station of theirs is asked.
#[test]
fn a_solid_on_a_wall_that_meets_itself_off_the_face_is_embedded() {
    let body = barrel_segment(&speared(), (0.5, 0.9), Tol::witness());
    assert_eq!(asked(&body, vec![wall_of(&body)]), Embedding::Embedded);
    let all = body.faces().map(|(k, _)| k).collect();
    assert_eq!(asked(&body, all), Embedding::Embedded);
}

/// **A face that holds both sheets is still told it crosses itself**, at the
/// two stations that are one point: the face over `[0.0625, 0.8]` of the same
/// wall.
#[test]
fn a_face_that_holds_both_sheets_crosses_itself() {
    let body = barrel_segment(&speared(), (0.0625, 0.8), Tol::witness());
    let wall = wall_of(&body);
    let Embedding::Crosses(Crossing::Coincidence {
        faces, stations, ..
    }) = asked(&body, vec![wall])
    else {
        panic!("the wall passes through itself inside the face");
    };
    assert_eq!(faces, (wall, wall));
    let mut at = stations.map(|(u, _)| u);
    at.sort_by(f64::total_cmp);
    assert!(at[0] < 0.5 && 0.5 < at[1], "{at:?}");
}
