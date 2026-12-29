//! **A shell whose every corner and edge lies on the other solid, and
//! whose edges say nothing of its faces' normals, is told apart by a point
//! inside a spline face** (`topo`'s witness ladder, its last rung). A notch
//! cut out of a loft's wall leaves a piece whose four flat walls are flush
//! with the notch's, and whose spline patch stands in the notch's mouth,
//! with every corner and edge of it on the notched body.
//!
//! The piece and what it was cut from are each taken from the other and met
//! with it, in both orders, against their own volumes and areas.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol, Vec3};
use sweep::test_support::{ball_poled, brick, finished, stacked_at};
use topo::{AtRestBody, BooleanError, BooleanResult, JoinError};

fn tol() -> Tol {
    Tol::witness()
}

type Span = (f64, f64);

fn block(x: Span, y: Span, z: Span) -> AtRestBody<f64> {
    finished("the brick", brick::<f64>(x, y, z, tol()), tol())
}

fn body(at: &str, result: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match result {
        Ok(BooleanResult::Body(built)) => built.body,
        Ok(_) => panic!("{at}: no body"),
        Err(why) => panic!("{at}: {why:?}"),
    }
}

/// The volume and the area of `solid`, each with what it may be off by.
fn measured(at: &str, solid: &AtRestBody<f64>) -> [Span; 2] {
    let m = topo::mass_properties(solid, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|why| panic!("{at}: {why:?}"))
        .enclosure;
    [(m.volume, m.volume_pad), (m.surface_area, m.area_pad)]
}

/// `solid`'s volume and area are `want`'s, to the two readings' own pads.
fn reads(at: &str, solid: &AtRestBody<f64>, want: [Span; 2]) {
    let got = measured(at, solid).into_iter().zip(want);
    for (((got, pad), (want, off)), what) in got.zip(["volume", "area"]) {
        assert!(
            (got - want).abs() <= pad + off + 1e-9 * want,
            "{at}: its {what} is {got} (within {pad}), and not {want} (within {off})"
        );
    }
}

fn cells(solid: &AtRestBody<f64>) -> [usize; 3] {
    [
        solid.faces().count(),
        solid.edges().count(),
        solid.vertices().count(),
    ]
}

/// The two pieces `tool` cuts `whole` into: what is off it, and what is in
/// it.
fn halves(at: &str, whole: &AtRestBody<f64>, tool: &AtRestBody<f64>) -> [AtRestBody<f64>; 2] {
    [
        body(at, topo::subtract(whole, tool, tol())),
        body(at, topo::intersect(whole, tool, tol())),
    ]
}

/// A loft of three stations at z 0, 1 and 2, of half widths 1, `waist` and
/// 1, its sides bulged by `bulge` and each station turned `turn` past the
/// last.
fn a_loft(what: &str, waist: f64, bulge: f64, turn: f64) -> AtRestBody<f64> {
    let sections: Vec<_> = [1.0, waist, 1.0]
        .iter()
        .zip(0_u32..)
        .map(|(&w, i)| {
            let (s, c) = (turn * f64::from(i)).sin_cos();
            let corner = |x: f64, y: f64| {
                let at = Point2::new(w * (c * x - s * y), w * (s * x + c * y));
                (at, bulge)
            };
            vec![profile::test_support::bulge_loop(vec![
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ])]
        })
        .collect();
    let stations = stacked_at(&[0.0, 1.0, 2.0]);
    let loft = sweep::loft_body::<f64>(&sections, &stations, &sweep::LoftMatch::InOrder, 2, tol());
    finished(what, loft.unwrap().body.into_body(), tol())
}

/// The notch in a loft's wall: `x > 0.3`, `−0.4 < y < 0.35`,
/// `0.5 < z < 1.1`.
fn in_a_lofts_wall() -> AtRestBody<f64> {
    block((0.3, 5.0), (-0.4, 0.35), (0.5, 1.1))
}

/// The notched loft and its piece: each less the other is itself, and they
/// meet in nothing. Their union reads its sides too; what may still refuse it
/// is the merge, which does not take the last edge of the rim off a spline
/// face (`work/sectarms/a-loft-notched-does-not-unite-with-its-notch.md`).
fn a_notch_and_its_piece(what: &str, whole: &AtRestBody<f64>) {
    let parts = halves(what, whole, &in_a_lofts_wall());
    for (first, second) in [(0, 1), (1, 0)] {
        let at = format!("{what}, part {first} first");
        let (a, b) = (&parts[first], &parts[second]);
        let left = body(&at, topo::subtract(a, b, tol()));
        reads(&at, &left, measured(&at, a));
        assert_eq!(cells(&left), cells(a), "{at}");
        let met = topo::intersect(a, b, tol());
        assert!(matches!(met, Ok(BooleanResult::Empty)), "{at}: {met:?}");
        match topo::union(a, b, tol()) {
            Ok(BooleanResult::Body(built)) => reads(&at, &built.body, measured(&at, whole)),
            Err(BooleanError::OneRecordUncertified { .. }) => {}
            other => panic!("{at}: {other:?}"),
        }
    }
}

#[test]
fn a_notch_in_a_spline_wall_and_its_piece_share_nothing() {
    let what = "a square loft";
    a_notch_and_its_piece(what, &a_loft(what, 1.2, 0.0, 0.0));
}

#[test]
fn a_notch_in_a_bulged_spline_wall_and_its_piece_share_nothing() {
    let what = "a bulged loft";
    a_notch_and_its_piece(what, &a_loft(what, 1.2, 0.2, 0.0));
}

#[test]
fn a_notch_in_a_turned_spline_wall_and_its_piece_share_nothing() {
    let what = "a turned loft";
    a_notch_and_its_piece(what, &a_loft(what, 1.0, 0.0, 0.2));
}

const Y: [f64; 3] = [0.0, 1.0, 0.0];
const Z: [f64; 3] = [0.0, 0.0, 1.0];

/// The square loft, the piece a deeper notch takes from its wall, and what
/// is left of it united with `balls`, each a centre, a radius and a pole,
/// that swell into the notch's mouth.
fn with_balls(balls: &[([f64; 3], f64, [f64; 3])]) -> [AtRestBody<f64>; 3] {
    let what = "a square loft";
    let whole = a_loft(what, 1.2, 0.0, 0.0);
    let [rest, piece] = halves(what, &whole, &block((0.3, 5.0), (-0.6, 0.55), (0.3, 1.7)));
    let v = |[x, y, z]: [f64; 3]| Vec3::new(x, y, z);
    let held = balls.iter().fold(rest, |held, &(c, r, pole)| {
        let ball = finished("a ball", ball_poled(r, v(c), v(pole), tol()), tol());
        body("the ball on the rest", topo::union(&held, &ball, tol()))
    });
    [whole, piece, held]
}

fn assert_undecided(at: &str, result: Result<BooleanResult<f64>, BooleanError>) {
    let undecided = matches!(&result, Err(BooleanError::Join(why))
        if matches!(why.error(), JoinError::SectionLoopUndecided { .. }));
    assert!(undecided, "{at}: {result:?}");
}

/// **A point past a section loop that is left uncut gives no role**: the
/// ball meets the piece's patch in a loop no edge crosses, and the point the
/// patch offers is inside the ball, where its rim is outside. Read, it turns
/// the refusal into a fault of the zip (`SeamOrientation`).
#[test]
fn a_ball_that_swells_through_a_patch_leaves_its_role_unread() {
    for pole in [Y, Z] {
        let at = format!("the ball poled {pole:?}");
        let [whole, piece, held] = with_balls(&[([1.25, -0.2, 0.55], 0.2, pole)]);
        assert_undecided(&at, topo::union(&held, &piece, tol()));
        assert_undecided(&at, topo::union(&piece, &held, tol()));
        assert_undecided(&at, topo::subtract(&whole, &held, tol()));
    }
}

/// With a second ball the two loops of the seam's face each read a point
/// inside a ball, one side for both, and neither is a role.
#[test]
fn two_balls_that_swell_through_a_patch_leave_its_role_unread() {
    let x = [1.0, 0.0, 0.0];
    let balls = [([1.25, 0.3, 1.2], 0.15, x), ([1.25, -0.2, 0.55], 0.2, Z)];
    let [_, piece, held] = with_balls(&balls);
    assert_undecided("met", topo::intersect(&held, &piece, tol()));
}

/// **Nor does it side a shell**: a lens scooped from the wall, of one body
/// with a far block that the wall crosses, is a shell that no crossing cuts.
/// A ball swells through its patch in a loop left uncut, and the point the
/// patch offers is inside the ball. Read, it drops the lens for a cavity, and
/// the gate finds a body inside-out (`ResultInvalid`).
#[test]
fn a_ball_that_swells_through_a_lens_leaves_its_shell_unread() {
    let what = "a square loft";
    let whole = a_loft(what, 1.2, 0.0, 0.0);
    let ball = |r, c: [f64; 3], pole: [f64; 3]| {
        let v = |[x, y, z]: [f64; 3]| Vec3::new(x, y, z);
        finished("a ball", ball_poled(r, v(c), v(pole), tol()), tol())
    };
    let scoop = ball(0.4, [1.2, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let [rest, lens] = halves(what, &whole, &scoop);
    let far = block((-3.0, -0.9), (-0.31, 0.27), (0.63, 1.41));
    let two = body("the lens and the block", topo::union(&lens, &far, tol()));
    for pole in [Y, Z] {
        let swells = ball(0.25, [1.2, -0.05, 0.95], pole);
        let held = body("the ball on the rest", topo::union(&rest, &swells, tol()));
        let left = topo::subtract(&held, &two, tol());
        let unread = matches!(left, Err(BooleanError::CoincidentShell { .. }));
        assert!(unread, "the ball poled {pole:?}: {left:?}");
    }
}

/// **A fate cut that ends inside a wall the join has divided refuses typed**:
/// the ball's rim, poled across the wall, runs into the notch's mouth, and the
/// wall's new edges have no chart image to place its end by. That is a limit,
/// and not the fault of the kernel that it was named.
#[test]
fn a_ball_across_a_divided_wall_refuses_typed() {
    let [whole, _, held] = with_balls(&[([1.25, 0.0, 0.8], 0.2, [1.0, 0.0, 0.0])]);
    for (at, result) in [
        ("united", topo::union(&whole, &held, tol())),
        ("met", topo::intersect(&held, &whole, tol())),
    ] {
        let kind = geom::SurfaceKind::Nurbs;
        let limit = matches!(&result, Err(BooleanError::CurvedBooleanUnsupported { kind: k, .. })
            if *k == kind);
        assert!(limit, "{at}: {result:?}");
    }
}
