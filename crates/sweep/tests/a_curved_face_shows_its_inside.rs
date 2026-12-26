//! **A shell whose every corner and edge lies on the other solid is told
//! apart by a point inside a curved face.** A ball cut by a plane, and a
//! notch cut out of one wall, leave two solids whose shared boundary
//! holds every corner and every edge of one of them; what is left to look
//! at is the inside of its faces, and the only ones off the other solid
//! are curved (`topo`'s witness ladder, its last rung).
//!
//! Each pair is put back together, taken from itself and met with itself,
//! in both orders, against closed forms, or against the solid that the
//! two were cut from.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_4, PI};
use geom_core::{Point2, Tol, Vec3};
use sweep::test_support::{ball_poled_y, ball_poled_z, brick, finished, stacked_at};
use topo::{AtRestBody, BooleanError, BooleanResult};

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

/// The unit ball poled along `y` or `z`, cut by the plane `x = c`: its two
/// parts unite to the ball, each less the other is itself, and they meet in
/// nothing, all at the closed forms of a ball and its caps.
fn a_ball_cut_at(poled_y: bool, c: f64) {
    let origin = Vec3::new(0.0, 0.0, 0.0);
    let ball = if poled_y {
        ball_poled_y(1.0, origin, tol())
    } else {
        ball_poled_z(1.0, origin, tol())
    };
    let what = format!(
        "the ball poled on {}, at {c}",
        if poled_y { 'y' } else { 'z' }
    );
    let ball = finished(&what, ball, tol());
    let parts = halves(&what, &ball, &block((c, 5.0), (-3.0, 3.0), (-5.0, 5.0)));
    // The part of the ball on the low side of a plane `h` from its centre,
    // and the disc in that plane.
    let cap = |h: f64| {
        [
            (PI * (2.0 / 3.0 + h - h * h * h / 3.0), 0.0),
            (2.0 * PI * (1.0 + h) + PI * (1.0 - h * h), 0.0),
        ]
    };
    let forms = [cap(c), cap(-c)];
    for (first, second) in [(0, 1), (1, 0)] {
        let at = format!("{what}, part {first} first");
        let (a, b) = (&parts[first], &parts[second]);
        reads(&at, a, forms[first]);
        let whole = body(&at, topo::union(a, b, tol()));
        reads(&at, &whole, [(4.0 * PI / 3.0, 0.0), (4.0 * PI, 0.0)]);
        reads(&at, &body(&at, topo::subtract(a, b, tol())), forms[first]);
        let met = topo::intersect(a, b, tol());
        assert!(matches!(met, Ok(BooleanResult::Empty)), "{at}: {met:?}");
    }
}

#[test]
fn a_ball_cut_through_its_centre_and_poles_is_whole_again() {
    a_ball_cut_at(true, 0.0);
}

#[test]
fn a_ball_cut_beside_its_poles_is_whole_again() {
    a_ball_cut_at(true, 0.3);
}

#[test]
fn a_ball_poled_across_the_cut_is_whole_again() {
    a_ball_cut_at(false, 0.5);
}

/// The plane is on the other side of the poles from the ball's seam, so its
/// rim is one ring inside the sphere's one face, matched across its own
/// edge.
#[test]
fn a_ball_cut_in_a_ring_inside_its_face_is_whole_again() {
    a_ball_cut_at(true, -0.4);
}

/// `whole` less `tool`, whose rim is closed inside one wall of `whole`, and
/// what `tool` took, unite to `whole`, to its volume, area and cells, and it
/// meshes. The two parts, the notched body first.
fn put_back(what: &str, whole: &AtRestBody<f64>, tool: &AtRestBody<f64>) -> [AtRestBody<f64>; 2] {
    let parts = halves(what, whole, tool);
    let faces = cells(whole)[0] + 5;
    assert_eq!(
        cells(&parts[0])[0],
        faces,
        "{what}: the notched body's faces"
    );
    for (first, second) in [(0, 1), (1, 0)] {
        let at = format!("{what}, part {first} first");
        let (a, b) = (&parts[first], &parts[second]);
        let back = body(&at, topo::union(a, b, tol()));
        assert_eq!(cells(&back), cells(whole), "{at}");
        reads(&at, &back, measured(what, whole));
        let mesh = mesh::tessellate(&back, 1e-2, tol()).unwrap_or_else(|e| panic!("{at}: {e:?}"));
        mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{at}: {e:?}"));
    }
    parts
}

/// [`put_back`], and the parts by the other two operations: each less the
/// other is itself, they meet in nothing, and the piece cut out of `whole`
/// again leaves the notched body.
fn a_notch(what: &str, whole: &AtRestBody<f64>, tool: &AtRestBody<f64>) {
    let parts = put_back(what, whole, tool);
    let forms = [0, 1].map(|i: usize| measured(what, &parts[i]));
    let [off, piece] = &parts;
    let again = body(what, topo::subtract(whole, piece, tol()));
    reads(&format!("{what}, cut out again"), &again, forms[0]);
    assert_eq!(cells(&again), cells(off), "{what}, cut out again");
    for (first, second) in [(0, 1), (1, 0)] {
        let at = format!("{what}, part {first} first");
        let (a, b) = (&parts[first], &parts[second]);
        reads(&at, &body(&at, topo::subtract(a, b, tol())), forms[first]);
        let met = topo::intersect(a, b, tol());
        assert!(matches!(met, Ok(BooleanResult::Empty)), "{at}: {met:?}");
    }
}

/// In half a rod, whose round wall is one face. A whole rod's merge keeps
/// the notch's outline, its wall being two faces that close a turn
/// (`work/topo/a-union-of-a-cylinders-two-halves-keeps-the-cut-rim.md`).
#[test]
fn a_notch_in_a_round_wall_put_back_leaves_no_trace() {
    let disc = profile::test_support::bulge_loop(vec![
        (Point2::new(-0.5, 0.0), 0.0),
        (Point2::new(0.5, 0.0), 1.0),
    ]);
    let disc = profile::Profile::new(profile::SketchPlane::xy(), vec![disc])
        .validate(tol())
        .unwrap();
    let up = sweep::Extrusion::straight(1.0, sweep::ExtrudeSide::Along);
    let rod = sweep::extrude(&disc, up, tol()).unwrap().body.into_body();
    let rod = finished("half a rod", rod, tol());
    reads(
        "half a rod",
        &rod,
        [(FRAC_PI_4 / 2.0, 0.0), (0.75 * PI + 1.0, 0.0)],
    );
    a_notch(
        "half a rod",
        &rod,
        &block((-0.2, 0.15), (0.2, 2.0), (0.3, 0.7)),
    );
}

/// The same notch in a flat wall, which no curved face decides.
#[test]
fn a_notch_in_a_flat_wall_put_back_leaves_no_trace() {
    let cube = block((-0.5, 0.5), (-0.5, 0.5), (0.0, 1.0));
    a_notch(
        "a cube",
        &cube,
        &block((-0.2, 0.15), (0.2, 2.0), (0.3, 0.7)),
    );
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

#[test]
fn a_notch_in_a_spline_wall_put_back_leaves_no_trace() {
    let loft = a_loft("a square loft", 1.2, 0.0, 0.0);
    a_notch("a square loft", &loft, &in_a_lofts_wall());
}

#[test]
fn a_notch_in_a_bulged_spline_wall_put_back_leaves_no_trace() {
    let loft = a_loft("a bulged loft", 1.2, 0.2, 0.0);
    put_back("a bulged loft", &loft, &in_a_lofts_wall());
}

/// The turned loft too, but at the least ε, where both unions still
/// refuse, typed, before any side is asked
/// (`work/sectarms/a-loft-notched-does-not-unite-with-its-notch.md`).
#[test]
fn a_notch_in_a_turned_spline_wall_put_back_leaves_no_trace() {
    let loft = a_loft("a turned loft", 1.0, 0.0, 0.2);
    if tol().eps() > test_utils::least_eps() {
        put_back("a turned loft", &loft, &in_a_lofts_wall());
        return;
    }
    let [off, piece] = halves("a turned loft", &loft, &in_a_lofts_wall());
    let refused = topo::union(&off, &piece, tol());
    assert!(
        matches!(refused, Err(BooleanError::Escalated(_))),
        "the notched body first: {refused:?}"
    );
    let refused = topo::union(&piece, &off, tol());
    assert!(
        matches!(refused, Err(BooleanError::LineMaterialUnread { .. })),
        "the piece first: {refused:?}"
    );
}
