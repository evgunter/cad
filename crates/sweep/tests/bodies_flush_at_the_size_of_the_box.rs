//! **Two bodies that lie flush are glued at any size the session box
//! holds.** An edge that lies in the other body's cap is read against that
//! cap's plane from the point the plane stores, which two bodies in the box
//! can have up to the box's diagonal away.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use sweep::test_support::{brick, disc_of_arcs, finished, prism_at, revolved_about_y, turn_about};
use topo::{AtRestBody, BooleanError, BooleanResult};

/// Asserts that `got` built one valid solid of volume `want`, to `1e-12` of
/// it.
fn assert_built(tag: &str, got: Result<BooleanResult<f64>, BooleanError>, want: f64) {
    let tol = Tol::witness();
    let Ok(BooleanResult::Body(built)) = got else {
        panic!("{tag}: builds a body, got {got:?}")
    };
    let volume = topo::test_support::pinned_volume(tag, &built.body, tol).volume;
    assert!(
        (volume - want).abs() <= 1e-12 * want,
        "{tag}: volume {volume} against {want}"
    );
    assert_eq!(built.body.solids().count(), 1, "{tag}: one solid");
    assert_eq!(
        topo::validate_pseudomanifold(&built.body, built.contacts(), tol),
        Ok(()),
        "{tag}: the census"
    );
}

/// Asserts that `a ∪ b` builds at `want`, in both orders.
fn assert_unites(tag: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>, want: f64) {
    let tol = Tol::witness();
    assert_built(&format!("{tag}, a ∪ b"), topo::union(a, b, tol), want);
    assert_built(&format!("{tag}, b ∪ a"), topo::union(b, a, tol), want);
}

/// **A block against a wall 900 m long unites with it**: a plain wall,
/// flush at one cap, and one with a spike beside it, flush at both.
#[test]
fn a_block_flush_with_a_long_wall_unites() {
    let tol = Tol::witness();
    let plain = [(0.0, -900.0), (870.0, -900.0), (870.0, 0.0), (0.0, 0.0)];
    let spiked = [
        (0.0, -900.0),
        (870.0, -900.0),
        (870.0, 0.0),
        (730.0, 0.0),
        (550.0, 730.0),
        (0.0, 0.0),
    ];
    for (name, corners, z) in [
        ("plain", &plain[..], (0.0, 0.5)),
        ("spiked", &spiked[..], (0.0, 1.0)),
    ] {
        let twice_area: f64 = (0..corners.len())
            .map(|i| {
                let ((ax, ay), (bx, by)) = (corners[i], corners[(i + 1) % corners.len()]);
                ax * by - ay * bx
            })
            .sum();
        let outline = corners.iter().map(|&(x, y)| (Point2::new(x, y), 0.0));
        let part = finished("the part", prism_at(outline.collect(), 0.0, 1.0, tol), tol);
        let block = brick::<f64>((870.0, 890.0), (-800.0, -100.0), z, tol);
        assert_unites(
            &format!("{name}, z {z:?}"),
            &part,
            &finished("the block", block, tol),
            0.5 * twice_area + 20.0 * 700.0 * (z.1 - z.0),
        );
    }
}

/// **Two blocks flush along 680 m unite off the axes too**: the rounding of a
/// turn is what the reach holds within the band, and on the axes there is
/// none. The blocks are flush at both caps, then at one, and turned about two
/// lines that are parallel to no axis.
#[test]
fn two_turned_blocks_unite() {
    let tol = Tol::witness();
    let unit = |v: [f64; 3]| v.map(|x| x / v.iter().map(|x| x * x).sum::<f64>().sqrt());
    let turns = [
        turn_about([0.0; 3], unit([1.0, 2.0, 3.0]), 0.7),
        turn_about([1.0, -2.0, 0.5], unit([2.0, -1.0, 5.0]), 2.1),
    ];
    for (k, turn) in turns.iter().enumerate() {
        let turn = geom_core::test_support::rigid(turn, tol);
        let block = |x, y, z| {
            let turned = topo::transform_rigid(&brick::<f64>(x, y, z, tol), &turn);
            finished("a block", turned.expect("turns"), tol)
        };
        let wall = block((-800.0, 0.0), (-400.0, 400.0), (-350.0, 350.0));
        for foot in [-350.0, -100.0] {
            assert_unites(
                &format!("turn {k}, foot {foot}"),
                &wall,
                &block((0.0, 800.0), (-300.0, 380.0), (foot, 350.0)),
                800.0 * (800.0 * 700.0 + 680.0 * (350.0 - foot)),
            );
        }
    }
}

/// **Two bodies that fill the box between them unite**: their far corners
/// stand nearly the box's diagonal apart.
#[test]
fn two_halves_of_the_box_unite() {
    let tol = Tol::witness();
    let e = 999.0;
    let half = |x| finished("a half", brick::<f64>(x, (-e, e), (-e, e), tol), tol);
    assert_unites(
        "the halves",
        &half((-e, 0.0)),
        &half((0.0, e)),
        8.0 * e.powi(3),
    );
}

/// **A disc flush in a plate is cut from it** at 400 m of radius: an arc
/// longer than the box, no point of it past the box.
#[test]
fn a_large_disc_flush_in_a_plate_is_cut_from_it() {
    let tol = Tol::witness();
    if tol.eps() < 1e-11 {
        // The disc's own extrude cannot hold an arc of 400 m to the band.
        test_utils::vacuity::stood_down(
            "a_large_disc_flush_in_a_plate_is_cut_from_it",
            "that a disc of 400 m is cut from the plate at this tolerance",
        );
        return;
    }
    let (e, r) = (999.0, 400.0);
    let plate = finished(
        "the plate",
        brick::<f64>((-e, e), (-e, e), (0.0, 1.0), tol),
        tol,
    );
    let disc = finished("the disc", disc_of_arcs(2, r, 1.0, tol), tol);
    assert_built(
        "plate ∖ disc",
        topo::subtract(&plate, &disc, tol),
        4.0 * e * e - core::f64::consts::PI * r * r,
    );
}

/// The body `profile` (a corner and its side's bulge) sweeps in a full turn
/// about the y axis.
fn turned(profile: &[(f64, f64, f64)]) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let corners = profile.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
    let body = revolved_about_y(corners.collect(), sweep::Revolution::Full, tol);
    finished("a turned body", body, tol)
}

/// **Two frusta of one cone, 880 m tall, unite at the circle they share**: the
/// circle is read on the other's cone from the apex, 1,015 m from it.
///
/// Red, `GermEdgeCarrierUnsupported`, at a reach of the box's half width.
#[test]
fn two_large_frusta_of_one_cone_unite() {
    if Tol::witness().eps() < 1e-11 {
        // The revolve cannot describe a cone of this size to the band.
        test_utils::vacuity::stood_down(
            "two_large_frusta_of_one_cone_unite",
            "that two frusta 880 m tall unite at this tolerance",
        );
        return;
    }
    let radius = |y: f64| 0.2 * (y + 995.0);
    let frustum = |foot: f64, top: f64| {
        turned(&[
            (10.0, foot, 0.0),
            (radius(foot), foot, 0.0),
            (radius(top), top, 0.0),
            (10.0, top, 0.0),
        ])
    };
    let (foot, top) = (radius(-880.0), radius(880.0));
    let cone = 1760.0 / 3.0 * (foot * foot + foot * top + top * top);
    assert_unites(
        "the frusta",
        &frustum(-880.0, 0.0),
        &frustum(0.0, 880.0),
        core::f64::consts::PI * (cone - 100.0 * 1760.0),
    );
}

/// **A ring 700 m in radius is halved by a slab flush with its equator**, its
/// widest and narrowest circles in the slab's cap.
///
/// Red, `CurvedPierceUnsupported`, at a reach of the box's half width.
#[test]
fn a_large_ring_flush_with_a_slab_at_its_equator_is_halved() {
    let tol = Tol::witness();
    let ring = turned(&[(600.0, 0.0, 1.0), (800.0, 0.0, 1.0)]);
    let side = (-900.0, 900.0);
    let slab = finished(
        "the slab",
        brick::<f64>(side, (-150.0, 0.0), side, tol),
        tol,
    );
    let half = core::f64::consts::PI.powi(2) * 700.0 * 100.0 * 100.0;
    for (tag, got, want) in [
        ("ring ∩ slab", topo::intersect(&ring, &slab, tol), half),
        ("ring ∖ slab", topo::subtract(&ring, &slab, tol), half),
        (
            "ring ∪ slab",
            topo::union(&ring, &slab, tol),
            half + 1800.0 * 150.0 * 1800.0,
        ),
    ] {
        assert_built(tag, got, want);
    }
}
