//! **Where a flat wall has no one place to end, the shell says so, by the
//! wall and the opened face, and says that a square end would have one only
//! where it would** (`crates/geom-brep/README.md`, O4 *Opened*): an opened
//! face that runs smoothly into its neighbour, and a wall that stops short
//! of the opened face. The same bodies shell closed, and open at a wall thin
//! enough to reach. A wall refused for another cause keeps that cause's
//! words, and an end that is not built is refused by name.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol, WorkAllowance};
use sweep::blend::fillet_edges;
use sweep::test_support::{block, finished, prism};
use topo::{
    AtRestBody, Body, EdgeKey, FaceKey, NoFlatEnd, Opening, OpeningMode, ReplaceFaceError,
    ShellError,
};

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

/// A square end's half of a refusal's words.
const SQUARE: &str =
    ". An end square to the wall has one. Recourse: open it square to the wall, or ";

/// How `body` opened flat at `open` with walls of `t` refuses.
fn refusal(body: &AtRestBody<f64>, t: f64, open: FaceKey) -> ShellError<f64> {
    crate::common::shell_flat(body, t, &[open], Tol::witness(), WorkAllowance::ONE)
        .map(|_| ())
        .expect_err("a flat wall has no end there")
}

/// `body` opened flat at `open` refuses for `want` beside `open`, naming
/// both faces. It offers a square end where the body opens square there,
/// `square`, and nowhere else.
fn no_end(body: &AtRestBody<f64>, t: f64, opened: FaceKey, want: NoFlatEnd, square: bool) {
    let refused = refusal(body, t, opened);
    let said = refused.to_string();
    let ShellError::NoFlatEnd {
        face,
        wall,
        why,
        instead: offered,
        ..
    } = refused
    else {
        panic!("wanted {want:?}, got {refused:?}")
    };
    let offers = square.then_some(OpeningMode::SquareToWall);
    assert_eq!((face, why, offered), (opened, want, offers), "{said}");
    assert!(
        body.edges().any(|(e, _)| {
            let (a, b) = topo::readback::edge_sides(body, e)
                .expect("a live edge")
                .faces();
            (a, b) == (opened, wall) || (a, b) == (wall, opened)
        }),
        "{wall:?} is beside the opened face"
    );
    let [wall, open] = [wall, opened].map(topo::EntityId::Face);
    let begins = match want {
        NoFlatEnd::Smooth => format!(
            "the wall of {wall} has no one place to end flat in {open}, which is \
             open and runs smoothly into it"
        ),
        NoFlatEnd::Short => format!(
            "the wall of {wall} does not reach {open}, which is open, so it has no \
             place to end flat there"
        ),
    };
    let rest = said
        .strip_prefix(&begins)
        .unwrap_or_else(|| panic!("{said}"));
    assert_eq!(rest.starts_with(SQUARE), square, "{said}");
    assert_eq!(rest.contains("square"), square, "{said}");
    assert!(rest.contains("Recourse: "), "{said}");
    let opening = Opening::of([opened], OpeningMode::SquareToWall);
    let made = topo::shell_open(body, t, &opening, Tol::witness(), WorkAllowance::ONE);
    assert_eq!(made.is_ok(), square, "{said}: {:?}", made.err());
}

/// The block of the rows below with the edges `rounds` takes rounded at `r`.
fn rounded(r: f64, rounds: impl Fn(usize) -> bool) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let sharp = finished("the block", block::<f64>(0.06, 0.04, 0.03, tol), tol);
    let edges: Vec<EdgeKey> = (sharp.edges().map(|(k, _)| k).enumerate())
        .filter_map(|(i, edge)| rounds(i).then_some(edge))
        .collect();
    let round = fillet_edges(&sharp, &edges, r, tol).expect("the edges round");
    finished("the rounded block", Body::clone(&round.body), tol)
}

/// **A box rounded on every edge** opens at no flat face, since each runs
/// into a round, and it shells closed.
#[test]
fn a_box_rounded_all_over_has_no_flat_end_at_its_top() {
    let tol = Tol::witness();
    let body = rounded(0.004, |_| true);
    topo::shell(&body, 0.002, tol, WorkAllowance::ONE).expect("it shells closed");
    no_end(
        &body,
        0.002,
        flat_face(&body, 2, 0.03),
        NoFlatEnd::Smooth,
        true,
    );
}

/// **A wall that uses up a round's radius says so**, whatever the opened
/// face is beside: the closed shell refuses in the same words, and sharp
/// edges round the opening would not help.
#[test]
fn a_wall_thicker_than_the_rounds_keeps_the_radius_words() {
    let tol = Tol::witness();
    let body = rounded(0.001, |_| true);
    let closed = topo::shell(&body, 0.002, tol, WorkAllowance::ONE)
        .map(|_| ())
        .expect_err("the rounds are used up");
    let open = refusal(&body, 0.002, flat_face(&body, 2, 0.03));
    for refused in [&closed, &open] {
        let ShellError::Face { error, .. } = refused else {
            panic!("the radius's refusal, got {refused:?}")
        };
        assert!(
            matches!(**error, ReplaceFaceError::Offset { .. }),
            "{error:?}"
        );
        assert!(refused.to_string().contains("a radius of -0.001 m"));
    }
}

/// **A round opened itself**: its two flat neighbours' square ends run in
/// along its own normals, and meet at its axis where the wall is as thick
/// as its radius. A thinner wall has a square end there, and a thicker one
/// has none.
#[test]
fn a_round_opened_offers_a_square_end_no_deeper_than_its_radius() {
    let body = rounded(0.004, |i| i == 0);
    let round = (body.faces().map(|(k, _)| k))
        .find(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Cylinder { .. })))
        .expect("the round");
    no_end(&body, 0.0015, round, NoFlatEnd::Smooth, true);
    no_end(&body, 0.0045, round, NoFlatEnd::Smooth, false);
}

/// **A shallow round under a flat lid**: a bar whose section is a chord 2
/// long on an arc that sags 0.1 below it. Opened at the lid, a wall
/// thinner than the sag reaches it, and a thicker one stops short. The two
/// meet at an acute angle, where a square end is the flat one, so none is
/// offered.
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
    no_end(&body, 0.15, lid, NoFlatEnd::Short, false);
}

/// **An end that is not built refuses by name at the kernel's own door**,
/// before the thickness or a face is read.
#[test]
fn an_end_that_is_not_built_refuses_before_anything_is_read() {
    let tol = Tol::witness();
    let body = finished("the block", block::<f64>(1.0, 1.0, 1.0, tol), tol);
    let face = flat_face(&body, 2, 1.0);
    for mode in OpeningMode::ALL.into_iter().filter(|mode| !mode.is_built()) {
        for t in [0.1, -1.0, 0.0, f64::NAN, f64::INFINITY] {
            for faces in [vec![face], vec![face, face], vec![FaceKey::default()]] {
                let opening = Opening::of_list(faces, mode).expect("a face to open");
                let refused = topo::shell_open(&body, t, &opening, tol, WorkAllowance::ONE)
                    .map(|_| ())
                    .expect_err("the mode is not built");
                assert!(
                    matches!(refused, ShellError::ModeNotBuilt { mode: said } if said == mode),
                    "{refused:?}"
                );
                assert_eq!(
                    refused.to_string(),
                    format!(
                        "a shell whose walls end {mode} beside an open face is not built yet, \
                         only one whose walls end flat or square to the wall. Recourse: open it flat or square to the wall"
                    )
                );
            }
        }
    }
}
