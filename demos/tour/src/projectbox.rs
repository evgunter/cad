//! The project-box enclosure (#91 C3): one part carrying the tour's
//! longest boolean-of-boolean chain — cavity subtract, then 6 vent
//! through-slots (each a two-ring tunnel seam through a wall), then 4
//! round screw bosses standing ON the floor, each union gluing its
//! cap-on-floor contact on its decided zero (D10), then a through-bore
//! down each boss and out through the floor: 15 sequential ops, every
//! one against the closed-form volume oracle (a volume + Seamed-kind
//! gate per op; tier 3′ with the result's contact records runs once,
//! on the FINAL body, in `crate::run_body`).
//!
//! Retires the abstract `openbox` stop (this is the cavity story with
//! a real part around it).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use pncad::sweep::ExtrudeSide;
use pncad::topo::{AtRestBody, BooleanBody};

use crate::bool_bodies::slab;
use crate::booleans::{check, expect_seamed, finished, try_subtract, try_union};
use crate::scalar::Scalar;
use crate::{SceneBody, TourStop, View};
use pncad::authoring::{p2, p3, validated};
use pncad::geom_core::Tol;
use pncad::profile::SketchPlane;
use pncad::sweep::{Extrusion, extrude};

/// The bosses' radius (m).
pub(crate) const BOSS_R: f64 = 0.1875;

/// The floor's top (m): walls and floor are 0.25 thick.
pub(crate) const FLOOR_TOP: f64 = 0.25;

/// The bosses' span in `z`: standing on the floor, [`FLOOR_TOP`] to
/// the boss tops.
pub(crate) const BOSS_Z: (f64, f64) = (FLOOR_TOP, 0.875);

/// The bores' radius (m).
pub(crate) const BORE_R: f64 = 0.09375;

/// The boss axes, `(x, y)`, each boss's bore on the same axis.
pub(crate) const BOSS_AXES: [(f64, f64); 4] = [
    (0.625, 0.625),
    (0.625, 1.375),
    (2.375, 0.625),
    (2.375, 1.375),
];

/// The height of material a bore removes: the boss's column, from the
/// floor's underside (`z = 0`) to the boss top.
pub(crate) const BORED_HEIGHT: f64 = BOSS_Z.1;

/// A rod of radius `r` on the vertical axis through `(cx, cy)`, from
/// `z.0` to `z.1`, finished as a boolean operand.
fn rod<S: Scalar>(cx: f64, cy: f64, r: f64, z: (f64, f64), tol: Tol) -> AtRestBody<S> {
    // from_f64: owed(the-tour-authors-its-numbers-through-the-bare-door) — a number the demo's
    //   program wrote or computed at f64, entered at the scene's scalar
    let circle = pncad::profile::circle(p2(cx, cy), S::from_f64(r), tol)
        .expect("the rod radius is positive")
        .into();
    let plane = SketchPlane::xy_at(p3(0.0, 0.0, z.0));
    let profile = validated(plane, vec![circle], tol).expect("the rod profile validates");
    let body = extrude(
        &profile,
        Extrusion::straight(
            // from_f64: owed(the-tour-authors-its-numbers-through-the-bare-door) — a number the
            //   demo's program wrote or computed at f64, entered at the scene's scalar
            S::from_f64(z.1 - z.0),
            ExtrudeSide::Along,
        ),
        tol,
    )
    .expect("extrude the rod")
    .body;
    finished("the rod", body, tol)
}

/// Builds the 15-op enclosure chain, generic (the Probe sweep runs the
/// same ops); returns the final body and its closed-form volume.
pub(crate) fn build<S: Scalar>(tol: Tol) -> (BooleanBody<S>, f64) {
    // Outer shell 3 x 2 x 1.5, walls/floor 0.25.
    let outer: AtRestBody<S> = slab((0.0, 3.0), (0.0, 2.0), (0.0, 1.5), tol);
    let cavity = slab((0.25, 2.75), (0.25, 1.75), (0.25, 2.0), tol);
    let mut vol = 9.0 - 2.5 * 1.5 * 1.25;
    let mut acc: BooleanBody<S> = expect_seamed(
        "cavity subtract",
        check(try_subtract(&outer, &cavity, tol), vol, tol),
        vol,
    );
    let mut ops = 1;

    // Vent through-slots: 3 per long wall, cut clean through both wall
    // faces (two-ring tunnel seams); cutters overshoot into air.
    let xs = [(0.5, 0.875), (1.3125, 1.6875), (2.125, 2.5)];
    for &x in &xs {
        for y in [(-0.25, 0.5), (1.5, 2.25)] {
            let cutter = slab(x, y, (0.5, 1.25), tol);
            vol -= 0.375 * 0.25 * 0.75;
            acc = expect_seamed(
                "vent slot",
                check(try_subtract(&acc.body, &cutter, tol), vol, tol),
                vol,
            );
            ops += 1;
        }
    }

    // Interior screw bosses: 4 cylinders standing on the floor.
    for (cx, cy) in BOSS_AXES {
        vol += PI * BOSS_R * BOSS_R * (BOSS_Z.1 - BOSS_Z.0);
        acc = expect_seamed(
            "boss union",
            check(
                try_union(&acc.body, &rod(cx, cy, BOSS_R, BOSS_Z, tol), tol),
                vol,
                tol,
            ),
            vol,
        );
        ops += 1;
    }

    // A through-bore down each boss's axis and out through the floor,
    // overshooting into air at both ends.
    for (cx, cy) in BOSS_AXES {
        vol -= PI * BORE_R * BORE_R * BORED_HEIGHT;
        let bore = rod(cx, cy, BORE_R, (-0.125, BOSS_Z.1 + 0.25), tol);
        acc = expect_seamed(
            "boss bore",
            check(try_subtract(&acc.body, &bore, tol), vol, tol),
            vol,
        );
        ops += 1;
    }
    assert_eq!(ops, 15);
    (acc, vol)
}

/// The tour stop — the whole enclosure and, beside it, the same body
/// sectioned. ONE cell: the section is not a second part, it is this
/// part with its interior shown, and two independently-scaled panels
/// are the one arrangement that stops a reader laying the halves back
/// onto the whole.
pub fn stop(tol: Tol) -> TourStop {
    let (acc, vol) = build::<f64>(tol);
    let (section_bodies, section_note) = crate::cutaway::sectioned_beside(&acc.body, tol);
    let note = format!(
        "15 sequential boolean nodes on ONE part (subtract -> 6 tunnel subtracts -> \
         4 boss unions -> 4 bore subtracts), volume within 1e-9 of the closed-form \
         oracle after every op, final V = {vol} (each boss adds pi R^2 x {boss_h}, \
         R = {BOSS_R}; each bore removes pi r^2 x {BORED_HEIGHT}, r = {BORE_R}); \
         each boss stands on the floor, and its union glues the cap-on-floor contact \
         on its decided zero. \
         SECTIONED: {section_note}",
        boss_h = BOSS_Z.1 - BOSS_Z.0,
    );
    TourStop {
        name: "projectbox",
        caption: "project box — whole, and sectioned".to_string(),
        montage: true,
        story: "electronics enclosure: cavity, 6 vent through-slots, 4 round floor \
                bosses, 4 through-bores — the tour's longest boolean-of-boolean chain \
                — and beside it the SAME body split by a tilted plane through two \
                bored bosses and pulled apart, a machinist's section whose boss \
                sections are rings around the bores, showing what the whole one hides",
        ops: "extrude the shell, 7 slab cutters, 4 boss rods, 4 bore rods -> 15 sequential \
              subtract/union nodes; topo::split(tilted plane) -> 2 bodies; 4 rigid transforms; \
              topo::plane_section(same plane) -> regions with holes",
        delta: 1e-2,
        note: Some(note),
        // The SECTION's camera, not the box's. A merged cell has one
        // camera, and the two subjects do not want the same one: the
        // box alone was framed at elev 33 / azim -125, which puts the
        // cut faces 2.5 degrees off EDGE-ON (foreshortening 0.044) and
        // makes a machinist's section into a pair of slivers. The
        // cutaway's own choice — "the section normal ~48 degrees off
        // the view direction" (#91 revision note 6) — is the demanding
        // constraint, so it wins: at elev 20 / azim 55 the section
        // normal is 44.8 degrees off the view, foreshortening 0.705,
        // and the below half's cut faces the camera with the cavity,
        // vents and boss sections open to it. The whole box is a box
        // from any azimuth; the section is only a section from this
        // one.
        view: View {
            elev: 20.0,
            azim: 55.0,
            up: 'z',
        },
        bodies: core::iter::once(SceneBody::finished(
            "projectbox",
            [0.40, 0.60, 0.72],
            acc.body,
        ))
        .chain(section_bodies)
        .collect(),
    }
}
