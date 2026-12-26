//! **The Klein bottle** — a thin wall round the surface, since a body
//! here is a solid and a surface with no inside bounds none.
//!
//! - **The bulb** is the neck, the flare, the wide rim that the surface
//!   turns back on, and the straight tube that comes up through the
//!   rim's hole. It is the section of its wall, turned once about the
//!   axis.
//! - **The loop** carries the neck over the top and down to the tube's
//!   end: a ring swept along two arcs, each tangent to the next piece.
//!   One arc cannot do it, since a circle is tangent to the bottle's
//!   axis at one height only.
//!
//! The two meet face on face at the neck's top and at the tube's end,
//! and their union is one body. On its way down the loop passes through
//! the flare, which any Klein bottle in space has to do somewhere.
//!
//! The corner between the neck and the flare is rounded in the section
//! and not by a fillet afterwards: a blend between two surfaces about
//! one axis is itself a surface about that axis.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, FRAC_PI_6};

use pncad::authoring::{p2, v2, validated};
use pncad::geom_core::{Point3, RigidMotion, Tol, Turns, UnitVec3, Vec3};
use pncad::prelude::{ConstructedLoop, Open, Start, circle};
use pncad::profile::{End, SketchPlane};
use pncad::sweep::{PathLeg, Revolution, RevolveAxis, path_sweep, revolve};
use pncad::topo::{AtRestBody, Body};

use crate::booleans::finished;
use crate::{SceneBody, TourStop, View};

/// The tube's radius at the middle of its wall: the neck, the loop, the
/// straight tube and the rim's hole are all one tube.
pub const R: f64 = 0.25;
/// The wall's thickness.
pub const WALL: f64 = 0.05;
/// The tube's radius outside, and inside.
pub const RO: f64 = R + WALL / 2.0;
pub const RI: f64 = R - WALL / 2.0;
/// The flare's angle from the axis.
pub const FLARE: f64 = FRAC_PI_6;
/// The height of the neck's top.
pub const ZTOP: f64 = 3.0;
/// The height where the neck and the flare would meet in a corner.
pub const ZNECK: f64 = 2.5;
/// The radius that corner is rounded at, at the middle of the wall.
pub const RF: f64 = 0.30;
/// The wide rim's radius, at the middle of the wall.
pub const RRIM: f64 = 0.80;
/// The radius of each of the loop's two arcs.
pub const RLOOP: f64 = 1.20;
/// The height of the straight tube's end.
pub const ZTUBE: f64 = ZTOP - 2.0 * RLOOP;

/// The stop's mesh tolerance.
const DELTA: f64 = 2e-3;

/// The bulb's wall in section, as `(radius, height)`: from the neck's top
/// down the wall's inside to the tube's end, and back up its outside.
///
/// The wide rim is tangent to the flare and to the straight tube, so it
/// leaves each of them the same distance below the corner that the two
/// would meet in. The surface turns inside out there: the flare's inside
/// runs on as the tube's outside.
fn section(flare: f64, rim: f64, tol: Tol) -> ConstructedLoop<f64> {
    let half = WALL / 2.0;
    let low = ZNECK - rim / (flare / 2.0).tan();
    let (sin, cos) = flare.sin_cos();
    // Where the flare meets a rim of radius `r`.
    let foot = |r: f64| p2(R + rim + r * cos, low + r * sin);
    Open.at(p2(RI, ZTOP))
        .toward(0.0, -1.0, tol)
        .expect("down the neck")
        .fillet(RF + half, tol)
        .expect("the corner under the neck")
        .toward(sin, -cos, tol)
        .expect("down the flare")
        .to(foot(rim - half), tol)
        .expect("the flare's foot")
        .tangent()
        .arc_to(End { p: p2(RO, low) }, tol)
        .expect("round the wide rim")
        .tangent()
        .line(ZTUBE - low, tol)
        .expect("up the tube")
        .line_to(p2(RI, ZTUBE), tol)
        .expect("across the tube's end")
        .line_to(p2(RI, low), tol)
        .expect("down the bore")
        .tangent()
        .arc_to(
            End {
                p: foot(rim + half),
            },
            tol,
        )
        .expect("back round the rim")
        .tangent()
        .fillet(RF - half, tol)
        .expect("the corner under the neck")
        .toward(0.0, 1.0, tol)
        .expect("up the neck")
        .to(p2(RO, ZTOP), tol)
        .expect("the neck's top")
        .line_to(Start, tol)
        .expect("across the neck's top")
        .into()
}

/// The bulb, its wide rim of radius `rim` and its flare `flare` from the
/// axis: the wall's section turned about ẑ.
//
// GAP: this is one solid, shelled open at the neck's top and at the tube's
// end, with the wall's thickness said once. The shell refuses twice, and
// `tests/klein.rs` pins both: where the rim runs smoothly into its
// neighbours
// (work/shell/a-smooth-joints-corner-refuses-on-a-gap-of-one-rounding.md),
// and at the tube's end, whose wall stands outside the face that is opened
// (work/shell/a-wall-does-not-end-square-at-an-opening.md).
pub fn bulb(flare: f64, rim: f64, tol: Tol) -> AtRestBody<f64> {
    finished("the bulb", turned(section(flare, rim, tol), tol), tol)
}

/// `outline`, drawn as `(radius, height)`, turned about ẑ.
pub fn turned(outline: ConstructedLoop<f64>, tol: Tol) -> Body<f64> {
    // The sketch's x runs along x̂ and its y up ẑ.
    let upright = SketchPlane::from_frame(RigidMotion::turned(
        Point3::origin(),
        UnitVec3::exact_x(),
        Turns::quarters(1),
    ));
    let profile = validated(upright, vec![outline], tol).expect("the outline validates");
    let axis = RevolveAxis {
        origin: p2(0.0, 0.0),
        dir: v2(0.0, 1.0),
    };
    revolve(&profile, axis, Revolution::Full, tol)
        .expect("the outline revolves")
        .body
        .into_body()
}

/// The loop: a ring on the neck's top, turned 270° over the top about an
/// axis one `RLOOP` to its +x side, then 90° back about one as far to the
/// other side. The axes are in the ring's own coordinates, which turn
/// with it, so the second lies at −x.
pub fn top_loop(tol: Tol) -> AtRestBody<f64> {
    let turn = |x: f64, dir: f64, angle: f64| PathLeg::Turn {
        axis: RevolveAxis {
            origin: p2(x, 0.0),
            dir: v2(0.0, dir),
        },
        angle,
    };
    let neck_top = RigidMotion::translation(Vec3::new(0.0, 0.0, ZTOP)).expect("a finite height");
    let ring = [RO, RI].map(|r| circle(p2(0.0, 0.0), r, tol).expect("a wall").into());
    let ring =
        validated(SketchPlane::from_frame(neck_top), ring.into(), tol).expect("the ring validates");
    let legs = [
        turn(RLOOP, 1.0, 3.0 * FRAC_PI_2),
        turn(-RLOOP, -1.0, FRAC_PI_2),
    ];
    let swept = path_sweep(&ring, &legs, tol).expect("the ring sweeps along the loop");
    finished("the loop", swept.body, tol)
}

/// The bottle stop.
pub fn stops(tol: Tol) -> Vec<TourStop> {
    let joined = pncad::topo::union(&bulb(FLARE, RRIM, tol), &top_loop(tol), tol)
        .unwrap_or_else(|e| panic!("the bulb joins the loop: {e:?}"));
    let bottle = joined.body().expect("the union is a body").body.clone();
    assert_eq!(bottle.solids().count(), 1, "the bottle is one solid");
    vec![TourStop {
        name: "klein",
        caption: "Klein bottle — one body, through itself".to_string(),
        montage: true,
        story: "a Klein bottle, as a thin wall round the surface, since a body here is a \
                solid. The bulb (the neck, the flare, the wide rim it turns back on, and the \
                straight tube that comes up through that rim's hole) is the section of \
                its wall, turned. The loop carries the neck over the top and down to the \
                tube's end, through the flare on the way. Their union is one body",
        ops: "revolve(Full) of the wall's section for the bulb; path_sweep of a ring along two tangent turns, 270° and 90°, for the \
              loop; union of the two",
        delta: DELTA,
        note: Some(format!(
            "the wall is {} mm thick all over, and the wide rim's hole is the tube's own \
             diameter, {} m. The loop's walls are tangent to the bulb's all the way round \
             where they meet",
            WALL * 1e3,
            2.0 * R,
        )),
        // The bottle is symmetric about the world's xz plane, and from
        // that plane the loop hides behind itself. 40° out of it, the
        // loop reads as a ring and its way through the flare is open.
        view: View {
            elev: 22.0,
            azim: -40.0,
            up: 'z',
        },
        // See-through, since what makes it a Klein bottle is inside.
        bodies: vec![
            SceneBody::plain("klein_bottle", [0.38, 0.62, 0.72], bottle.into_body())
                .transparent(55),
        ],
    }]
}
