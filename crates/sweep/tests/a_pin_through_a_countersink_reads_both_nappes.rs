//! **A pin through a countersink, and a countersunk hole**, the coaxial
//! cone × cylinder pose end to end. The frustum is the unit-slope cone
//! (apex at `y = −1`) from radius ½ at `y = −½` to 1.5 at `y = ½`; the pin
//! is a radius-0.8 cylinder on its axis over `y ∈ [lo, 1]`. The pin meets
//! the frustum's cone along the circle at `y = −0.2`, and the cone's
//! mirror nappe along the circle at `y = −1.8`, which the pin reaches
//! where `lo = −3` and does not where `lo = −1`. Every boolean of the two
//! is read against its closed form, in both member orders where the op
//! is symmetric. The hole is a radius-2 block over `y ∈ [−2, 0]` less a
//! tool that is a radius-½ rod flaring into the cone at `y = −½`. A
//! section value that drops a nappe's circle, or reads the pose off its
//! closed form: red.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Point2, Tol};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{AtRestBody, BooleanResult};

fn revolved(what: &str, profile: &[(f64, f64)]) -> AtRestBody<f64> {
    let body = revolved_about_y(
        profile
            .iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
        Revolution::Full,
        Tol::witness(),
    );
    finished(what, body, Tol::witness())
}

fn frustum() -> AtRestBody<f64> {
    revolved(
        "the frustum",
        &[(0.0, -0.5), (0.5, -0.5), (1.5, 0.5), (0.0, 0.5)],
    )
}

fn pin(lo: f64) -> AtRestBody<f64> {
    revolved("the pin", &[(0.0, lo), (0.8, lo), (0.8, 1.0), (0.0, 1.0)])
}

#[track_caller]
fn volume_of(what: &str, got: Result<BooleanResult<f64>, topo::BooleanError>, want: f64) {
    let Ok(BooleanResult::Body(bb)) = got else {
        panic!("{what}: the op builds one body, got {got:?}");
    };
    assert_eq!(
        topo::validate_geometric(&bb.body, Tol::witness()),
        Ok(()),
        "{what}: tier 3"
    );
    let v = topo::test_support::pinned_volume(what, &bb.body, Tol::witness()).volume;
    assert!(
        (v - want).abs() <= 1e-14 * want,
        "{what}: volume {v} against the closed form {want}"
    );
}

#[test]
fn a_pin_through_a_countersink_reads_both_nappes() {
    let frustum_volume = PI / 3.0 * (1.5f64.powi(3) - 0.5f64.powi(3));
    let common = PI / 3.0 * (0.8f64.powi(3) - 0.5f64.powi(3)) + PI * 0.64 * 0.7;
    let fr = frustum();
    for lo in [-3.0, -1.0] {
        let p = pin(lo);
        let pin_volume = PI * 0.64 * (1.0 - lo);
        let tol = Tol::witness();
        let both = frustum_volume + pin_volume - common;
        volume_of(
            &format!("lo {lo}: fr ∪ pin"),
            topo::union(&fr, &p, tol),
            both,
        );
        volume_of(
            &format!("lo {lo}: pin ∪ fr"),
            topo::union(&p, &fr, tol),
            both,
        );
        volume_of(
            &format!("lo {lo}: fr ∩ pin"),
            topo::intersect(&fr, &p, tol),
            common,
        );
        volume_of(
            &format!("lo {lo}: pin ∩ fr"),
            topo::intersect(&p, &fr, tol),
            common,
        );
        volume_of(
            &format!("lo {lo}: fr − pin"),
            topo::subtract(&fr, &p, tol),
            frustum_volume - common,
        );
        volume_of(
            &format!("lo {lo}: pin − fr"),
            topo::subtract(&p, &fr, tol),
            pin_volume - common,
        );
    }
}

#[test]
fn a_countersunk_hole_is_the_block_less_the_tool() {
    let block = revolved(
        "the block",
        &[(0.0, -2.0), (2.0, -2.0), (2.0, 0.0), (0.0, 0.0)],
    );
    let tool = revolved(
        "the tool",
        &[
            (0.0, -3.0),
            (0.5, -3.0),
            (0.5, -0.5),
            (1.5, 0.5),
            (0.0, 0.5),
        ],
    );
    let want = 8.0 * PI - 0.375 * PI - PI / 3.0 * 0.875;
    volume_of(
        "block − tool",
        topo::subtract(&block, &tool, Tol::witness()),
        want,
    );
}

/// **The same pin through a frustum flaring downward**: the frustum from
/// radius 1.5 at `y = −½` to ½ at `y = ½` (apex at `y = 1`), and the pin
/// over `y ∈ [−1, hi]`, `hi ∈ {3, 1}`. Which of the cone frame's nappes
/// holds the face turns with the cone's orientation, so this row needs
/// the circle the upward frustum does not, and the two rows together
/// need both. A section value that drops either nappe's circle: red in
/// one of the two.
#[test]
fn a_pin_through_a_downward_countersink_reads_the_other_nappe() {
    let frustum_volume = PI / 3.0 * (1.5f64.powi(3) - 0.5f64.powi(3));
    let common = PI / 3.0 * (0.8f64.powi(3) - 0.5f64.powi(3)) + PI * 0.64 * 0.7;
    let fr = revolved(
        "the downward frustum",
        &[(0.0, -0.5), (1.5, -0.5), (0.5, 0.5), (0.0, 0.5)],
    );
    for hi in [3.0, 1.0] {
        let p = revolved("the pin", &[(0.0, -1.0), (0.8, -1.0), (0.8, hi), (0.0, hi)]);
        let pin_volume = PI * 0.64 * (hi + 1.0);
        let tol = Tol::witness();
        volume_of(
            &format!("hi {hi}: fr ∪ pin"),
            topo::union(&fr, &p, tol),
            frustum_volume + pin_volume - common,
        );
        volume_of(
            &format!("hi {hi}: fr − pin"),
            topo::subtract(&fr, &p, tol),
            frustum_volume - common,
        );
        volume_of(
            &format!("hi {hi}: pin − fr"),
            topo::subtract(&p, &fr, tol),
            pin_volume - common,
        );
    }
}
