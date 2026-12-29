//! **A station of a spline face is placed on the sheet it lies on**
//! (`topo::cell_region::station_on_its_sheet`). A spline wall may pass through
//! itself where the face on it does not: there one point of space is two of
//! the wall's chart, one in the face's trim and one off it, and only the
//! first is a point of the face.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Tol};
use topo::cell_region::station_on_its_sheet;
use topo::clearance::{Budgets, Crossing, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::test_support::{barrel_segment, speared_barrel, where_the_spear_meets};
use topo::{Body, FaceContainment, FaceKey};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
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
/// The point itself is in the face, asked of either place
/// (`topo::cell_region::station_region`).
///
/// *Breaks if* a station is placed by its point of space.
#[test]
fn a_station_off_the_trim_is_off_the_face() {
    let body = barrel_segment(&speared_barrel(), (0.5, 0.9), Tol::witness());
    let wall = wall_of(&body);
    let (off, on) = where_the_spear_meets();
    let apart = speared_barrel()
        .eval(off, 0.5)
        .distance(speared_barrel().eval(on, 0.5));
    assert!(apart < 1e-13, "one point of space: {apart:e}");
    assert!(off < 0.5 && 0.5 < on && on < 0.9, "{off}, {on}");
    let placed = |u| station_on_its_sheet(&body, wall, (u, 0.5), band());
    assert_eq!(
        (placed(on), placed(off)),
        (Some(FaceContainment::In), Some(FaceContainment::Out))
    );
    let point = |u| topo::cell_region::station_region(&body, wall, (u, 0.5), band());
    assert_eq!([on, off].map(point), [Some(FaceContainment::In); 2]);
}

/// **A valid solid on a wall that passes through itself off the face is not
/// told it crosses itself**: its wall face is embedded, and so is the solid.
///
/// The row holds the reading, not the station's placement alone: the region
/// reader drops the other sheet's cells before a station of theirs is asked.
#[test]
fn a_solid_on_a_wall_that_meets_itself_off_the_face_is_embedded() {
    let body = barrel_segment(&speared_barrel(), (0.5, 0.9), Tol::witness());
    assert_eq!(asked(&body, vec![wall_of(&body)]), Embedding::Embedded);
    let all = body.faces().map(|(k, _)| k).collect();
    assert_eq!(asked(&body, all), Embedding::Embedded);
}

/// **A face that holds both sheets is still told it crosses itself**, at the
/// two stations that are one point: the face over `[0.0625, 0.8]` of the same
/// wall.
#[test]
fn a_face_that_holds_both_sheets_crosses_itself() {
    let body = barrel_segment(&speared_barrel(), (0.0625, 0.8), Tol::witness());
    let wall = wall_of(&body);
    let Embedding::Crosses(Crossing::Coincidence {
        faces, stations, ..
    }) = asked(&body, vec![wall])
    else {
        panic!("the wall passes through itself inside the face");
    };
    assert_eq!(faces, (wall, wall));
    // The two are one point of the wall, two places of it: the first on the
    // side pushed through, about `u = 0.2`, the second on the side it crosses.
    let [first, second] = stations.map(|(u, v)| speared_barrel().eval(u, v));
    let apart = first.distance(second);
    assert!(apart <= Tol::witness().eps(), "{apart:e} apart");
    let mut at = stations.map(|(u, _)| u);
    at.sort_by(f64::total_cmp);
    assert!(
        (0.13..0.25).contains(&at[0]) && (0.65..0.77).contains(&at[1]),
        "{at:?}"
    );
}

/// Scratch: outside the slow set's list.
#[test]
fn zz_a_solid_on_a_wall_that_meets_i() {
    a_solid_on_a_wall_that_meets_itself_off_the_face_is_embedded();
}
