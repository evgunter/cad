//! **A cut through a conical pit's apex reads its wedge along the ruling
//! it makes.** The plainest section of a drilled hole with a conical
//! bottom is a plane through its axis, which runs through the apex, with
//! the wall's material outside it. The cut leaves an edge along each of
//! the two rulings it holds, and whether that edge is a knife edge
//! (`[topo.split-face]`, `crates/topo/README.md`) is read from below at a
//! point of the wall on the ruling: no edge of the body runs there, so the
//! point is found (`face_reach::inside_on_ruling`).
//!
//! Red where no point is found, since the wedge is then unread and every
//! cut here refuses; where the point is looked for at a fixed depth, for
//! the slanted rim and the holed wall; and where a tangent plane is not
//! read as a knife edge.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{AtRestBody, BooleanResult, KnifeEdgeSite, SplitPart};

fn turned(profile: &[(f64, f64)], tol: Tol) -> AtRestBody<f64> {
    let points = profile
        .iter()
        .map(|&(x, y)| (Point2::new(x, y), 0.0))
        .collect();
    finished(
        "the turned body",
        revolved_about_y(points, Revolution::Full, tol),
        tol,
    )
}

fn volume(label: &str, part: &SplitPart<f64>, tol: Tol) -> f64 {
    let SplitPart::Body(b) = part else {
        panic!("{label}: an empty side")
    };
    topo::test_support::pinned_volume(label, b, tol).volume
}

/// The parts' volumes under the plane through `apex` with normal `n`.
fn halves(
    label: &str,
    body: &AtRestBody<f64>,
    (apex, n): (Point3<f64>, Vec3<f64>),
    tol: Tol,
) -> [f64; 2] {
    let plane = topo::test_support::split_plane(apex, n, tol);
    let cut = topo::split(body, &plane, tol).unwrap_or_else(|e| panic!("{label}: {e:?}"));
    [&cut.above, &cut.below].map(|part| volume(label, part, tol))
}

/// Azimuths of the cut about the axis: the seam's, then four at which no
/// ruling the body stores is on the plane.
const AZIMUTHS: [f64; 5] = [0.0, 0.3, 1.1, PI / 2.0, 2.0];

/// A pit or a cone on the `y` axis: its name, its body, its apex's
/// height, its half-angle, its volume, and whether its material is
/// outside its cone.
struct Coned {
    name: &'static str,
    body: AtRestBody<f64>,
    apex: f64,
    half: f64,
    volume: f64,
    pit: bool,
}

/// A blind hole of radius 0.3 with a tip of half-angle 59°, a 45°
/// countersink down to its apex, and the solid the hole takes out.
fn coned(tol: Tol) -> [Coned; 3] {
    let half = 59f64.to_radians();
    let tip = 0.3 / half.tan();
    let hole = [
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 2.0),
        (0.3, 2.0),
        (0.3, 1.0),
        (0.0, 1.0 - tip),
    ];
    let sink = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.45, 1.0), (0.0, 0.55)];
    let plug = [(0.0, 0.0), (0.3, 0.0), (0.3, 1.0), (0.0, 1.0 + tip)];
    [
        Coned {
            name: "the blind hole",
            body: turned(&hole, tol),
            apex: 1.0 - tip,
            half,
            volume: PI * (2.0 - 0.09 - 0.03 * tip),
            pit: true,
        },
        Coned {
            name: "the countersink",
            body: turned(&sink, tol),
            apex: 0.55,
            half: PI / 4.0,
            volume: PI * (1.0 - 0.45f64.powi(3) / 3.0),
            pit: true,
        },
        Coned {
            name: "the plug",
            body: turned(&plug, tol),
            apex: 1.0 + tip,
            half,
            volume: PI * (0.09 + 0.03 * tip),
            pit: false,
        },
    ]
}

/// **A plane through the apex cuts the body in two**, holding the axis
/// (each half the closed form's) or leaning 0.2 off it (the halves its
/// whole), along the seam and off it.
fn is_cut_in_two_through_its_apex(c: &Coned, tol: Tol) {
    for (az, lean) in [(0.0f64, 0.0f64), (0.3, 0.2), (2.0, 0.0)] {
        let label = format!("{}, azimuth {az:.2}, leaning {lean}", c.name);
        let n = Vec3::new(-az.sin() * lean.cos(), lean.sin(), az.cos() * lean.cos());
        let at = Point3::new(0.0, c.apex, 0.0);
        let parts = halves(&label, &c.body, (at, n), tol);
        let sum = parts[0] + parts[1];
        assert!(
            (sum - c.volume).abs() <= 1e-9 * c.volume,
            "{label}: {parts:?} against {}",
            c.volume
        );
        if lean == 0.0 {
            assert!(
                (parts[0] - parts[1]).abs() <= 1e-9 * c.volume,
                "{label}: two halves: {parts:?}"
            );
        }
    }
}

#[test]
fn a_blind_hole_is_cut_in_two_through_its_apex() {
    let tol = Tol::witness();
    let [hole, _, _] = coned(tol);
    is_cut_in_two_through_its_apex(&hole, tol);
}

#[test]
fn a_countersink_is_cut_in_two_through_its_apex() {
    let tol = Tol::witness();
    let [_, sink, _] = coned(tol);
    is_cut_in_two_through_its_apex(&sink, tol);
}

#[test]
fn a_cone_is_cut_in_two_through_its_apex() {
    let tol = Tol::witness();
    let [_, _, plug] = coned(tol);
    is_cut_in_two_through_its_apex(&plug, tol);
}

/// **A plane tangent along a ruling refuses at a pit, as unbuilt, and
/// leaves the plug whole.**
#[test]
fn a_plane_tangent_along_a_ruling_is_a_knife_edge_at_a_pit() {
    let tol = Tol::witness();
    for c in coned(tol) {
        for az in AZIMUTHS {
            let label = format!("{}, azimuth {az:.2}", c.name);
            // The ruling runs up out of a pit's apex and down a plug's.
            let up = if c.pit { 1.0 } else { -1.0 };
            let n = Vec3::new(
                az.cos() * c.half.cos(),
                -up * c.half.sin(),
                az.sin() * c.half.cos(),
            );
            let plane = topo::test_support::split_plane(Point3::new(0.0, c.apex, 0.0), n, tol);
            let got = topo::split(&c.body, &plane, tol);
            if c.pit {
                assert!(
                    got.as_ref().is_err_and(|e| e.knife_edge().is_some()),
                    "{label}: {:.300}",
                    format!("{got:?}")
                );
            } else {
                let got = got.unwrap_or_else(|e| panic!("{label}: {e:?}"));
                assert!(matches!(got.above, SplitPart::Empty), "{label}");
                let whole = volume(&label, &got.below, tol);
                assert!(
                    (whole - c.volume).abs() <= 1e-9 * c.volume,
                    "{label}: {whole}"
                );
            }
        }
    }
}

/// **The ruling is followed to where the wall ends on it, whatever the
/// rim's shape.** A 45° pit of rim radius 0.8 with its block's top cut
/// off by a slanted plane, so that its rulings run from 0.14 to over 1
/// long, cut through its axis across the slant and along it.
#[test]
fn a_wall_with_a_slanted_rim_is_cut_through_its_apex() {
    let tol = Tol::witness();
    let pit = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.8, 1.0), (0.0, 0.2)];
    let body = turned(&pit, tol);
    let apex = Point3::new(0.0, 0.2, 0.0);
    // The top falls to 0.1 over the apex's height on one side.
    let slant = Vec3::new(-0.6, 0.8, 0.0);
    let plane = topo::test_support::split_plane(Point3::new(-0.1, 0.3, 0.0), slant, tol);
    let cut = topo::split(&body, &plane, tol).unwrap_or_else(|e| panic!("the slant: {e:?}"));
    let whole = volume("the slant", &cut.below, tol);
    let SplitPart::Body(body) = cut.below else {
        panic!("the pit is under the slant")
    };
    for az in [0.0, 0.3, 2.0] {
        let label = format!("the slanted pit, azimuth {az:.2}");
        let n = Vec3::new(-f64::sin(az), 0.0, f64::cos(az));
        let parts = halves(&label, &body, (apex, n), tol);
        assert!(
            (parts[0] + parts[1] - whole).abs() <= 1e-7 * whole,
            "{label}: {parts:?} against {whole}"
        );
        if az == 0.0 {
            assert!(
                (parts[0] - parts[1]).abs() <= 1e-7 * whole,
                "{label}: two halves of a body level across: {parts:?}"
            );
        }
    }
}

/// **A ruling that crosses a hole in the wall is read short of it.** The
/// 45° pit with a window through its wall opposite its seam, 0.4 round the
/// axis, at heights 0.1 to `top` over the apex, cut through the seam and
/// the middle of the window: for `top` 0.7 the window holds the middle of
/// the ruling and most of its length.
fn a_wall_with_a_window_is_cut_through_its_apex(top: f64) {
    let tol = Tol::witness();
    let pit = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.8, 1.0), (0.0, 0.2)];
    let body = turned(&pit, tol);
    let apex = Point3::new(0.0, 0.2, 0.0);
    let (lo, hi) = (0.3, 0.2 + top);
    let window = [(0.05, lo), (2.0, lo), (2.0, hi), (0.05, hi)];
    let window = window
        .iter()
        .map(|&(x, y)| (Point2::new(x, y), 0.0))
        .collect();
    let window = revolved_about_y(window, Revolution::Partial(0.4), tol);
    // The revolve turns `+x` toward `−z` from the seam.
    let to = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), PI - 0.2);
    let window = topo::transform_rigid(&window, &geom_core::test_support::rigid(&to, tol))
        .unwrap_or_else(|e| panic!("the window to {top}: {e:?}"));
    let window = finished("the window", window, tol);
    let holed = topo::subtract(&body, &window, tol)
        .unwrap_or_else(|e| panic!("the window to {top}: {e:?}"));
    let BooleanResult::Body(holed) = holed else {
        panic!("the holed pit is not empty")
    };
    let holed = holed.body;
    let whole = topo::test_support::pinned_volume("the holed pit", &holed, tol).volume;
    let label = format!("the window to {top}");
    let parts = halves(&label, &holed, (apex, Vec3::unit_z()), tol);
    assert!(
        (parts[0] + parts[1] - whole).abs() <= 1e-7 * whole
            && (parts[0] - parts[1]).abs() <= 1e-7 * whole,
        "{label}: {parts:?} against {whole}"
    );
}

#[test]
fn a_wall_with_a_hole_low_on_the_ruling_is_cut_through_its_apex() {
    a_wall_with_a_window_is_cut_through_its_apex(0.2);
}

#[test]
fn a_wall_with_a_hole_over_most_of_the_ruling_is_cut_through_its_apex() {
    a_wall_with_a_window_is_cut_through_its_apex(0.7);
}

/// **A knife edge on the wall's own edge is read there, though another
/// ruling bounds the same sector.** The sector of a 45° pit turned through
/// 2 rad, cut through the apex by the plane turned `50ε` over the rim's
/// radius about the ruling its wall ends on, off the tangent plane into the
/// wall. The plane meets the wall again a hair inside that edge, so the
/// last sector of the wall has a ruling on the plane at both its bounds.
/// The refusal names the edge.
///
/// Red (it names the vertex) where only the first ruling of a sector is
/// read: the edge is the first of the next sector, in the pit's flat end.
#[test]
fn a_knife_edge_is_read_on_the_edge_a_pits_wall_ends_on() {
    const TURN: f64 = 2.0;
    let tol = Tol::witness();
    let pit = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 1.0), (0.0, 0.5)];
    let pit = pit.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let body = revolved_about_y(pit, Revolution::Partial(TURN), tol);
    let body = finished("the sector", body, tol);
    let apex = Point3::new(0.0, 0.5, 0.0);
    let half = std::f64::consts::FRAC_1_SQRT_2;
    // About y the turn carries +x toward −z, and `back` is against it.
    let out = Vec3::new(TURN.cos(), 0.0, -TURN.sin());
    let back = Vec3::new(TURN.sin(), 0.0, TURN.cos());
    let lean = 50.0 * tol.eps() / 0.5;
    for s in [1.0, -1.0] {
        let normal = (out - Vec3::unit_y()) * half;
        let normal = (normal * lean.cos() + back * lean.sin()) * s;
        let plane = topo::test_support::split_plane(apex, normal, tol);
        let got = topo::split(&body, &plane, tol);
        let knife = got.as_ref().err().and_then(|e| e.knife_edge());
        assert!(
            matches!(knife.map(|k| k.at), Some(KnifeEdgeSite::Edge(_))),
            "normal {s}: {:.300}",
            format!("{got:?}")
        );
    }
}

/// **The point on the ruling is well out along it.** A 45° dimple `400ε`
/// wide, cut through its axis off the seam: halfway out the wall runs far
/// enough to show the right angle a corner.
///
/// Red where the point is looked for at a fiftieth of the ruling.
#[test]
fn a_dimple_a_few_hundred_epsilon_wide_is_cut_through_its_apex() {
    let tol = Tol::witness();
    let r = 200.0 * tol.eps();
    let body = turned(
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (r, 1.0), (0.0, 1.0 - r)],
        tol,
    );
    let (sin, cos) = 0.3f64.sin_cos();
    for s in [1.0, -1.0] {
        let normal = Vec3::new(-sin, 0.0, cos) * s;
        let apex = Point3::new(0.0, 1.0 - r, 0.0);
        let parts = halves(&format!("normal {s}"), &body, (apex, normal), tol);
        assert!(
            (parts[0] + parts[1] - PI).abs() <= 1e-9,
            "normal {s}: {parts:?}"
        );
    }
}
