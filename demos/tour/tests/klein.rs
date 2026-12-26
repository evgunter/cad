//! `demo_tour::klein`'s tests.

use core::f64::consts::{PI, TAU};

use demo_tour::klein::*;
use pncad::geom_core::Tol;
use pncad::topo::AtRestBody;
use pncad::topo::readback::euler_counts;

/// `body`'s volume and its half-width.
fn volume(what: &str, body: &AtRestBody<f64>, tol: Tol) -> (f64, f64) {
    let m = pncad::topo::mass_properties(body, tol, demo_tour::printed())
        .unwrap_or_else(|e| panic!("{what} measures: {e}"))
        .enclosure;
    (m.volume, m.volume_pad)
}

/// The bulb is its wall's thickness times the area of the surface down
/// the wall's middle, and the loop is its ring's area times its spine.
///
/// A wall `t` thick about a surface holds `t` times its area and
/// `t³/12` times its whole curvature. That curvature is zero here: for a
/// surface of revolution it is what the meridian's lean from the axis
/// changes by, and the bulb leaves both its ends straight up.
#[test]
fn the_bulb_and_the_loop_are_walls_of_one_thickness() {
    let tol = Tol::witness();
    // `∫ r ds` down the middle of the wall.
    let low = ZNECK - RRIM / (FLARE / 2.0).tan();
    let run_out = RF * (FLARE / 2.0).tan();
    let neck = R * (ZTOP - ZNECK - run_out);
    let turn = RF * ((R + RF) * FLARE - RF * FLARE.sin());
    let flare_run = (ZNECK - low) - run_out;
    let foot = R + (ZNECK - low) * FLARE.sin();
    let flare = flare_run * (foot + R + run_out * FLARE.sin()) / 2.0;
    let rim = RRIM * ((R + RRIM) * (PI + FLARE) + RRIM * FLARE.sin());
    let tube = R * (ZTUBE - low);
    let bulb_want = WALL * TAU * (neck + turn + flare + rim + tube);
    let loop_want = PI * (RO * RO - RI * RI) * TAU * RLOOP;

    for (what, body, faces, want) in [
        ("the bulb", bulb(FLARE, RRIM, tol), 12, bulb_want),
        ("the loop", top_loop(tol), 10, loop_want),
    ] {
        let (v, pad) = volume(what, &body, tol);
        assert!(
            (v - want).abs() <= pad + 1e-12 * want,
            "{what}: volume {v} ± {pad:e}, want {want}"
        );
        let counts = euler_counts(&body);
        assert_eq!(
            (counts.f, counts.s, counts.h()),
            (faces, 1, Ok(1)),
            "{what}: faces, shells and handles"
        );
    }
}

/// The bottle's union and the bulb cut by the loop are both valid, and
/// they differ by the loop.
#[test]
fn the_bottle_joins_and_cuts_to_its_volumes() {
    let tol = Tol::witness();
    let (bulb, top) = (bulb(FLARE, RRIM, tol), top_loop(tol));
    let [(joined, a), (cut, b)] = [
        ("bulb ∪ loop", pncad::topo::union(&bulb, &top, tol)),
        ("bulb ∖ loop", pncad::topo::subtract(&bulb, &top, tol)),
    ]
    .map(|(what, r)| {
        let r = r.unwrap_or_else(|e| panic!("{what} builds: {e:?}"));
        let body = &r.body().unwrap_or_else(|| panic!("{what}: empty")).body;
        pncad::topo::validate_geometric(body, tol)
            .unwrap_or_else(|e| panic!("{what}: tier 3: {e:?}"));
        volume(what, body, tol)
    });
    let (v, c) = volume("the loop", &top, tol);
    assert!(
        (joined - cut - v).abs() <= a + b + c + 1e-12,
        "the union {joined} less the cut {cut} is the loop's {v}"
    );
}

/// The bulb meshes at other flares and rims. Its tube's end is a ring
/// whose far point's `v` rounds to a number too small for the mesher's
/// triangulation at some of these
/// (`crates/mesh/tests/issue555_subfloor_cap.rs`).
#[test]
fn the_bulb_meshes_at_other_proportions() {
    let tol = Tol::witness();
    for (flare, rim) in [(24.0_f64, 0.85), (26.0, 0.75), (30.0, 0.85), (34.0, 1.0)] {
        let body = bulb(flare.to_radians(), rim, tol);
        let mesh = pncad::mesh::tessellate(&body, 1e-2, tol)
            .unwrap_or_else(|e| panic!("flare {flare}°, rim {rim} m: {e:?}"));
        pncad::mesh::validate::check_mesh(&mesh)
            .unwrap_or_else(|e| panic!("flare {flare}°, rim {rim} m: {e:?}"));
    }
}
