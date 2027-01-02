//! **The split's walk order along a section conic is the sites' own.** The
//! split pairs a curved face's crossings in walk order
//! ([`conic_pairs_of_sites`], the eccentric anomaly through
//! `sort_along_runs`). The boolean ranks the same sites by their feet in the
//! same order (`boolean::join::join_walk_order_rows`); the conics and the
//! sites are [`crate::conic_walk`]'s.
// census-origin: crates/topo/src/boolean/join_walk_order_rows.rs (the split's half)

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};

use super::join::conic_pairs_of_sites;
use crate::chord_join::JoinError;
use crate::conic_walk::{self, Walked, band, from_germ, on, walked};

/// The split's order of one reading's sites, from the germ.
fn by_walk(
    wall: &Surface<f64>,
    conic: &Curve3<f64>,
    read: &Walked,
) -> Result<Vec<usize>, JoinError> {
    let input: Vec<_> = read
        .slots
        .iter()
        .map(|&i| {
            let ((p, ahead), down) = (read.at[i], read.down[i]);
            (p, down, if down { ahead } else { -ahead })
        })
        .collect();
    let split_conic = crate::chord_join::section_conic(conic.clone()).unwrap();
    let pairs = conic_pairs_of_sites(wall, &split_conic, &input, band())?;
    let order: Vec<usize> = pairs
        .iter()
        .flat_map(|&(a, b)| [read.slots[a], read.slots[b]])
        .collect();
    Ok(from_germ(&order))
}

fn hold(
    name: &str,
    (wall, _): (&Surface<f64>, &geom_brep::CarriedSection<f64>),
    conic: &Curve3<f64>,
    ts: &[f64],
) {
    conic_walk::each_way(name, conic, ts, |read| by_walk(wall, conic, read));
}

#[test]
fn a_tilted_ellipse_on_a_cylinder_is_walked_in_order() {
    conic_walk::tilted_ellipse_on_a_cylinder(&hold);
}

#[test]
fn a_circle_on_a_sphere_is_walked_in_order() {
    conic_walk::circle_on_a_sphere(&hold);
}

#[test]
fn a_meridian_circle_on_a_torus_is_walked_in_order() {
    conic_walk::meridian_circles_on_a_torus(&hold);
}

#[test]
fn a_concentric_circle_on_a_torus_is_walked_in_order() {
    conic_walk::concentric_circles_on_a_torus(&hold);
}

#[test]
fn a_tilted_ellipse_on_a_cone_is_walked_in_order() {
    conic_walk::tilted_ellipse_on_a_cone(&hold);
}

#[test]
fn an_axis_normal_circle_on_a_cone_is_walked_in_order() {
    conic_walk::axis_normal_circle_on_a_cone(&hold);
}

/// [`conic_walk::off_a_steep_flank`], by the walk.
#[test]
fn off_a_steep_flank_the_walk_refuses_rather_than_order_otherwise() {
    conic_walk::off_a_steep_flank(|(wall, _), conic, read| by_walk(wall, conic, read));
}

/// **Where the split's walk cannot order a flank pair, it says so.** On
/// the steep flank, two sites twelve and sixteen bands apart, each moved
/// within the band to opposite sides of the conic, read in reverse
/// through the eccentric anomaly and decided apart; the walk then
/// refuses them as crossings that do not alternate
/// ([`crate::chord_join::ConicCrossingsCase::NotAlternating`]), a claim
/// about the face, where the cause is two sites the band cannot order.
/// Run:
/// `cargo nextest run -p topo off_a_steep_flank_the_walk_escalates --run-ignored only`.
#[test]
#[ignore = "disabled red: work/sectarms/the-splits-walk-decides-off-conic-sites-the-band-cannot-order.md"]
fn off_a_steep_flank_the_walk_escalates_where_it_cannot_order() {
    use core::f64::consts::FRAC_PI_4;
    let (wall, _, conic) = conic_walk::steep();
    for bands in [12.0, 16.0] {
        let ts = [-1.0, FRAC_PI_4, on(&conic, FRAC_PI_4, bands), 2.5];
        let split = by_walk(&wall, &conic, &walked(&conic, &ts, 1.0, 0.9));
        assert!(
            matches!(split, Err(JoinError::Escalated { .. })),
            "Δ {bands} bands: the walk's refusal is not an escalation: {:?}",
            split
        );
    }
}
