//! **A turned drafted revolve keeps its volume and its area.** A one
//! radian revolve of the annulus section `1 ≤ r ≤ 2`, `0 ≤ y ≤ 1`, its
//! top drawn in by `τ`, has two cone walls whose apexes stand `1/τ` and
//! `2/τ` above it: the flatter the draft, the farther off. A rigid motion
//! preserves both measures, so every pose reads what the revolve does.
//!
//! The walls are read at the face (`[geom-brep.face-anchored.shape]`):
//! their vector areas about the face's anchor, their shape terms and
//! areas in the face's own frame, so the apex levers no term. Summed
//! about the apex, terms of its distance squared cancel down to the
//! wall's and leave their rounding in both: at `τ = 1e-3` they missed by
//! up to 5.8e-8 and 7.2e-8 with no pad, and at `1e-5` the turned body was
//! refused. Read at the face they miss by 2.4e-14 and 1.3e-14, and at
//! `1e-5` by 2.3e-11 and 5.5e-12, within the posed record's rounding
//! (`work/nearpoint/a-cone-wall-far-from-its-apex-measures-its-rounding-at-the-apex-lever.md`):
//! each wall is its stored cone's out to its rims' feet, with the strip that
//! joins the two (`.strip`), so both measures are of the record's own walls.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::bores::halves_at_rest;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{Body, transform_rigid};

/// The drafts, the apexes `1/τ` and `2/τ` off.
const DRAFTS: [f64; 3] = [1e-2, 1e-3, 1e-5];

/// `(about, angle, moved)`: the turn about `about` through
/// `(0.3, −0.2, 0.5)` and the move after it.
const POSES: [([f64; 3], f64, [f64; 3]); 3] = [
    ([1.0, 2.0, 3.0], 0.0, [0.0, 0.0, 0.0]),
    ([1.0, 2.0, 3.0], 1.3, [0.0, 0.0, 0.0]),
    ([1.0, 2.0, 3.0], 1.3, [600.0, 0.0, 0.0]),
];

fn drafted(tau: f64, tol: Tol) -> Body<f64> {
    let at = |x: f64, y: f64| (Point2::new(x, y), 0.0);
    revolved_about_y(
        vec![
            at(1.0, 0.0),
            at(2.0, 0.0),
            at(2.0 - tau, 1.0),
            at(1.0 - tau, 1.0),
        ],
        Revolution::Partial(1.0),
        tol,
    )
}

/// Its volume by Pappus, `(3 − τ)/2`, and its area: the two walls', the
/// two annular sectors' and the two flat ends'.
fn measures(tau: f64) -> (f64, f64) {
    let slant = (1.0 + tau * tau).sqrt();
    (0.5 * (3.0 - tau), (3.0 - tau) * slant + (3.0 - tau) + 2.0)
}

fn posed(body: &Body<f64>, pose: ([f64; 3], f64, [f64; 3]), tol: Tol) -> Body<f64> {
    let ([x, y, z], angle, [mx, my, mz]) = pose;
    let map = Affine3::translation(Vec3::new(mx, my, mz))
        * Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.5), Vec3::new(x, y, z), angle);
    transform_rigid(body, &geom_core::test_support::rigid(&map, tol)).unwrap()
}

/// What the posed record itself may move a measure by. The motion rounds
/// each rim and vertex at its own distance from the origin, and each
/// wall's apex at up to `2/τ`, where the axis' own direction is off by an
/// ulp too: that slides the wall across its rims by an ulp of the apex's
/// distance. The truth is the unposed revolve's.
fn record_rounding(tau: f64, moved: [f64; 3]) -> f64 {
    f64::EPSILON * (8.0 * reach(moved) + 2.0 / tau)
}

/// The same for its area, whose points count half as often. A wall that
/// slides across its rims has its feet elsewhere on its cone, and the area
/// between them is another.
fn area_rounding(tau: f64, moved: [f64; 3]) -> f64 {
    f64::EPSILON * (4.0 * reach(moved) + 2.0 / tau)
}

/// The most a coordinate of the posed body reads.
fn reach(moved: [f64; 3]) -> f64 {
    moved.iter().fold(4.0, |m, x| m.max(x.abs()))
}

/// Whether the run's ε takes the posed revolve as a body: its draft is
/// past the band the revolve reads a wall against the axis in, and its
/// record's rounding well under ε, so that its edges lie on their walls.
/// Every case stands at the default ε.
fn stands(tau: f64, moved: [f64; 3], tol: Tol) -> bool {
    let stands = tau > 20.0 * tol.eps() && record_rounding(tau, moved) < 0.1 * tol.eps();
    if !stands {
        test_utils::vacuity::stood_down(
            "a draft within the run's band, or a record rounded near its ε",
            "the revolve, its split or its pose is refused",
        );
    }
    stands
}

/// The posed revolve's volume and area miss Pappus's by no more than the
/// record's rounding, over the pad stated.
#[test]
fn a_turned_drafted_revolve_reads_its_own_volume_and_area() {
    let tol = Tol::witness();
    let mut wrong = Vec::new();
    for tau in DRAFTS {
        if !stands(tau, [0.0; 3], tol) {
            continue;
        }
        let (volume, area) = measures(tau);
        let body = drafted(tau, tol);
        for pose in POSES {
            if !stands(tau, pose.2, tol) {
                continue;
            }
            let body = finished("the posed revolve", posed(&body, pose, tol), tol);
            let m = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
                .unwrap()
                .enclosure;
            let allowed = record_rounding(tau, pose.2);
            let (v, a) = ((m.volume - volume).abs(), (m.surface_area - area).abs());
            if v > m.volume_pad + allowed || a > m.area_pad + area_rounding(tau, pose.2) {
                wrong.push(format!(
                    "draft {tau:e}, {pose:?}: the volume misses by {v:e} (pad {:e}), the area by {a:e}",
                    m.volume_pad
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **Its halves about an oblique plane sum to it, and each keeps its
/// volume when it is turned**: the plane leans across the
/// axis, so it cuts each wall in an ellipse arc.
#[test]
fn the_oblique_halves_of_a_drafted_revolve_keep_their_volumes() {
    let tol = Tol::witness();
    let volume = |body: Body<f64>| {
        let body = finished("a half", body, tol);
        let m = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
            .unwrap()
            .enclosure;
        (m.volume, m.volume_pad)
    };
    // The flattest draft the run's ε takes.
    let Some(tau) = [1e-5, 1e-2]
        .into_iter()
        .find(|&tau| stands(tau, [0.0; 3], tol))
    else {
        return;
    };
    let body = drafted(tau, tol);
    let plane = topo::test_support::split_plane(
        Point3::new(1.5 * 0.5f64.cos(), 0.5, -1.5 * 0.5f64.sin()),
        Vec3::new(0.2, 1.0, 0.1),
        tol,
    );
    let halves = halves_at_rest(&format!("draft {tau:e}"), &body, &plane);
    let home = halves.each_ref().map(|half| volume(half.clone()));
    let miss = (home[0].0 + home[1].0 - measures(tau).0).abs();
    assert!(
        miss <= home[0].1 + home[1].1 + record_rounding(tau, [0.0; 3]),
        "draft {tau:e}: the halves sum {miss:e} off"
    );
    let pose = POSES[1];
    for (half, at_home) in halves.iter().zip(home) {
        let (read, pad) = volume(posed(half, pose, tol));
        let miss = (read - at_home.0).abs();
        assert!(
            miss <= pad + at_home.1 + record_rounding(tau, pose.2),
            "draft {tau:e}: a half moves {miss:e} on its turn"
        );
    }
}
