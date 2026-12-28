//! **Where a flat wall has nowhere to end, the shell says so and names the
//! end that has a place there** (`crates/geom-brep/README.md`, O4
//! *Opened*): an opened face that runs smoothly into its neighbour, and a
//! wall that stops short of the opened face. The same bodies shell closed,
//! and open at a wall thin enough to reach.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol, WorkAllowance};
use sweep::blend::fillet_edges;
use sweep::test_support::{block, finished, prism};
use topo::{AtRestBody, Body, EdgeKey, FaceKey, NoFlatEnd, ShellError};

/// The flat face of `body` through `p`, square to the axis `along`.
fn flat_face(body: &Body<f64>, along: usize, at: f64) -> FaceKey {
    let found: Vec<FaceKey> = (body.faces().map(|(k, _)| k))
        .filter(|&f| {
            let Ok(geom::Surface::Plane { frame, .. }) = body.face_surface(f) else {
                return false;
            };
            let (o, n) = (frame.origin(), frame.axis());
            ([o.x, o.y, o.z][along] - at).abs() < 1e-9 && [n.x, n.y, n.z][along].abs() > 0.99
        })
        .collect();
    let [face] = found[..] else {
        panic!("one flat face across axis {along} at {at}, got {found:?}")
    };
    face
}

/// `body` opened flat at `open` refuses for `why` beside `open`, and its
/// words offer nothing that is not built without saying so.
fn no_end(body: &AtRestBody<f64>, t: f64, open: FaceKey, want: NoFlatEnd, says: &str) {
    let tol = Tol::witness();
    let refused = crate::common::shell_flat(body, t, &[open], tol, WorkAllowance::ONE)
        .map(|_| ())
        .expect_err("a flat wall has no end there");
    let said = refused.to_string();
    let ShellError::NoFlatEnd {
        face, wall, why, ..
    } = refused
    else {
        panic!("wanted {want:?}, got {refused:?}")
    };
    assert_eq!((face, why), (open, want), "{said}");
    assert!(
        body.edges().any(|(e, _)| {
            let (a, b) = topo::readback::edge_sides(body, e)
                .expect("a live edge")
                .faces();
            (a, b) == (open, wall) || (a, b) == (wall, open)
        }),
        "{wall:?} is beside the opened face"
    );
    assert!(
        said.contains(says)
            && said.contains("A square end would have one, and is not built yet")
            && said.contains("Recourse: "),
        "{said}"
    );
}

/// **A box rounded on every edge** opens at no flat face, since each runs
/// into a round, and it shells closed.
#[test]
fn a_box_rounded_all_over_has_no_flat_end_at_its_top() {
    let tol = Tol::witness();
    let sharp = finished("the block", block::<f64>(0.06, 0.04, 0.03, tol), tol);
    let edges: Vec<EdgeKey> = sharp.edges().map(|(k, _)| k).collect();
    let round = fillet_edges(&sharp, &edges, 0.004, tol).expect("the edges round");
    let body = finished("the rounded block", Body::clone(&round.body), tol);
    topo::shell(&body, 0.002, tol, WorkAllowance::ONE).expect("it shells closed");
    let top = flat_face(&body, 2, 0.03);
    no_end(
        &body,
        0.002,
        top,
        NoFlatEnd::Smooth,
        "runs smoothly into the face beside it",
    );
}

/// **A shallow round under a flat lid**: a bar whose section is a chord 2
/// long on an arc that sags 0.1 below it. Opened at the lid, a wall
/// thinner than the sag reaches it, and a thicker one stops short.
#[test]
fn a_wall_thicker_than_the_sag_stops_short_of_the_lid() {
    let tol = Tol::witness();
    let sag = 0.1;
    // An arc's bulge is its sag over half its chord.
    let section = vec![(Point2::new(-1.0, 0.0), sag), (Point2::new(1.0, 0.0), 0.0)];
    let body = finished("the bar", prism(section, 1.0, tol), tol);
    let lid = flat_face(&body, 1, 0.0);
    crate::common::shell_flat(&body, 0.05, &[lid], tol, WorkAllowance::ONE)
        .expect("a wall that reaches the lid ends there");
    no_end(
        &body,
        0.15,
        lid,
        NoFlatEnd::Short,
        "does not reach that face",
    );
}
