//! `demo_tour::klein`'s tests.

use core::f64::consts::{PI, TAU};

use demo_tour::booleans::finished;
use demo_tour::klein::*;
use pncad::authoring::p2;
use pncad::geom::Surface;
use pncad::geom_core::{Tol, WorkAllowance};
use pncad::prelude::{Start, start};
use pncad::profile::End;
use pncad::topo::readback::euler_counts;
use pncad::topo::{AtRestBody, Opening, OpeningMode, ShellError, Shelled, shell, shell_open};

/// `body`'s volume and its half-width.
fn volume(what: &str, body: &AtRestBody<f64>, tol: Tol) -> (f64, f64) {
    let m = pncad::topo::mass_properties(body, tol, demo_tour::printed())
        .unwrap_or_else(|e| panic!("{what} measures: {e}"))
        .enclosure;
    (m.volume, m.volume_pad)
}

/// The bulb's volume at `flare`: its wall times `∫ 2πr ds` down the wall's
/// middle.
fn bulb_volume(flare: f64) -> f64 {
    let low = ZNECK - RRIM / (flare / 2.0).tan();
    let run_out = RF * (flare / 2.0).tan();
    let neck = R * (ZTOP - ZNECK - run_out);
    let turn = RF * ((R + RF) * flare - RF * flare.sin());
    let flare_run = (ZNECK - low) - run_out;
    let foot = R + (ZNECK - low) * flare.sin();
    let slope = flare_run * (foot + R + run_out * flare.sin()) / 2.0;
    let rim = RRIM * ((R + RRIM) * (PI + flare) + RRIM * flare.sin());
    let tube = R * (ZTUBE - low);
    WALL * TAU * (neck + turn + slope + rim + tube)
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
    let bulb_want = bulb_volume(FLARE);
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
    let (whole, d) = volume("the bulb", &bulb, tol);
    assert!(
        cut < whole - b - d - 1e-6,
        "the loop passes through the bulb's wall: {cut} of {whole} is left"
    );
    assert!(
        (joined - cut - v).abs() <= a + b + c + 1e-12,
        "the union {joined} less the cut {cut} is the loop's {v}"
    );
}

/// What the bulb's outside bounds, with the neck and the tube's end
/// closed off flat: from the tube's end down the bore, round the wide
/// rim, up the flare and the neck, and down the axis.
fn solid_bulb(flare: f64, tol: Tol) -> AtRestBody<f64> {
    let (low, outer) = (ZNECK - RRIM / (flare / 2.0).tan(), RRIM + WALL / 2.0);
    let foot = p2(R + RRIM + outer * flare.cos(), low + outer * flare.sin());
    let outline = start(p2(0.0, ZTUBE))
        .line_to(p2(RI, ZTUBE), tol)
        .expect("across the tube's end")
        .line_to(p2(RI, low), tol)
        .expect("down the bore")
        .tangent()
        .arc_to(End { p: foot }, tol)
        .expect("round the wide rim")
        .tangent()
        .fillet(RF - WALL / 2.0, tol)
        .expect("the corner under the neck")
        .toward(0.0, 1.0, tol)
        .expect("up the neck")
        .to(p2(RO, ZTOP), tol)
        .expect("the neck's top")
        .line_to(p2(0.0, ZTOP), tol)
        .expect("across the neck's top")
        .line_to(Start, tol)
        .expect("down the axis");
    finished("the solid bulb", turned(outline.into(), tol), tol)
}

/// The two agree on the bulb, whose walls stand upright at both its ends.
const MODES: [OpeningMode; 2] = [OpeningMode::Flat, OpeningMode::SquareToWall];

/// The solid bulb of flare `flare` shelled by the wall, its flat faces at
/// the heights `at` opened.
fn shelled(
    flare: f64,
    at: &[f64],
    mode: OpeningMode,
    tol: Tol,
) -> Result<Shelled<f64>, ShellError<f64>> {
    let solid = solid_bulb(flare, tol);
    let open: Vec<_> = solid
        .faces()
        .filter(|&(face, _)| {
            matches!(solid.face_surface(face), Ok(Surface::Plane { frame, .. })
                if at.iter().any(|z| (frame.origin().z - z).abs() < 1e-9))
        })
        .map(|(face, _)| face)
        .collect();
    assert_eq!(open.len(), at.len(), "one flat face at each of {at:?}");
    match Opening::of_list(open, mode) {
        None => shell(&solid, WALL, tol, WorkAllowance::ONE),
        Some(opening) => shell_open(&solid, WALL, &opening, tol, WorkAllowance::ONE),
    }
}

/// **`shell` hollows the solid bulb to the wall that the scene draws**,
/// with a plate a wall thick over the tube's end, and over the neck's top
/// where that is not opened.
#[test]
fn the_solid_bulb_shells_to_the_drawn_wall() {
    let tol = Tol::witness();
    let plate = |r: f64| PI * r * r * WALL;
    for flare in [FLARE, 24.0_f64.to_radians()] {
        let (wall, wall_pad) = volume("the drawn wall", &bulb(flare, RRIM, tol), tol);
        let over_the_tube = plate(RI + WALL);
        for (open, plates) in [
            (&[][..], over_the_tube + plate(RO - WALL)),
            (&[ZTOP], over_the_tube),
        ] {
            for mode in MODES {
                let what = format!("flare {flare}, open {mode} at {open:?}");
                let shell =
                    shelled(flare, open, mode, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
                let (v, pad) = volume("the shelled bulb", &shell.body, tol);
                assert!(
                    (v - wall - plates).abs() <= pad + wall_pad + 1e-9,
                    "{what}: {v} against {}",
                    wall + plates
                );
            }
        }
    }
}

/// **The solid bulb opened at its neck and at its tube's end is the drawn
/// bulb**, corner for corner. The bulb's wall stands outside the face opened
/// at the tube's end, and ends in that face's plane.
#[test]
fn the_solid_bulb_opens_at_both_its_ends() {
    let tol = Tol::witness();
    let corners = |body: &AtRestBody<f64>| {
        let mut at: Vec<_> = body
            .vertex_points()
            .map(|(_, p)| [p.x.hypot(p.y), p.z].map(|c| (c * 1e6).round() as i64))
            .collect();
        at.sort_unstable();
        at.dedup();
        at
    };
    let plate = PI * (RO - WALL).powi(2) * WALL;
    for flare in [FLARE, 24.0_f64.to_radians()] {
        let opened = [(&[ZTUBE][..], plate), (&[ZTOP, ZTUBE], 0.0)];
        for ((open, over_the_neck), mode) in opened.into_iter().flat_map(|o| MODES.map(|m| (o, m)))
        {
            let what = format!("flare {flare}, open {mode} at {open:?}");
            let made = shelled(flare, open, mode, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            pncad::topo::validate_geometric(&made.body, tol).expect(&what);
            let (got, pad) = volume(&what, &made.body, tol);
            let want = bulb_volume(flare) + over_the_neck;
            assert!(
                (got - want).abs() <= pad + 1e-12 * want,
                "{what}: volume {got} ± {pad:e}, want {want}"
            );
            if over_the_neck == 0.0 {
                let drawn = bulb(flare, RRIM, tol);
                assert_eq!(corners(&made.body), corners(&drawn), "{what}");
            }
            let mesh = pncad::mesh::tessellate(&made.body, 1e-2, tol).expect(&what);
            pncad::mesh::validate::check_mesh(&mesh).expect(&what);
        }
    }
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
