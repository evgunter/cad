//! **A thin plate cut from a rational wall settles its volume's
//! questions** (`docs/DESIGN.md` `[tolerance.measure]`: a question spends
//! the kernel's fixed work refining past its first reading). The lofted
//! cylinder (`sweep::test_support::lofted_cylinder`, radius 1 over
//! `z ∈ [0, 2]`) and a plate `h` thick, tilted `0.3` rad about `y` across
//! its middle: a slanted disc of volume `π·h/cos 0.3`, each wall a strip
//! about `h` high between two images of a plane's section. A strip's area
//! is the lever its flux is metered over, and reading it cell by cell
//! costs as many cells as the strip is thin; read off its density it
//! costs next to nothing, and the work goes to the flux.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::{Profile, test_support::bulge_loop};
use sweep::test_support::{finished, lofted_cylinder, rigid_places, turn_about};
use topo::{AtRestBody, BooleanResult, Settle, SettleVerdict, ShellRole, Stop};

const TILT: f64 = 0.3;

/// The lofted cylinder's share of a plate `h` thick, its lower face the
/// plane through `(0, 0, 1)` tilted [`TILT`] about `y`.
fn plate(h: f64, tol: Tol) -> AtRestBody<f64> {
    let hinge = [-1.0 / TILT.tan(), 0.0, 0.0];
    let place = rigid_places(&[turn_about(hinge, [0.0, 1.0, 0.0], -TILT)], tol)[0];
    let corner = |x: f64, y: f64| (Point2::new(x, y), 0.0);
    let square = Profile::new(
        place,
        vec![bulge_loop(vec![
            corner(-9.0, -9.0),
            corner(9.0, -9.0),
            corner(9.0, 9.0),
            corner(-9.0, 9.0),
        ])],
    )
    .validate(tol)
    .expect("the square validates");
    let along = sweep::Extrusion::Distance {
        depth: h,
        side: sweep::ExtrudeSide::Along,
    };
    let slab = sweep::extrude::<f64>(&square, along, tol)
        .expect("the slab extrudes")
        .body;
    let cylinder = finished("the cylinder", lofted_cylinder(2.0, tol), tol);
    match topo::intersect(&cylinder, &finished("the slab", slab, tol), tol) {
        Ok(BooleanResult::Body(b)) => b.body,
        Ok(_) => panic!("h {h:e}: the plate crosses the cylinder"),
        Err(e) => panic!("h {h:e}: {e:?}"),
    }
}

/// Each question at `h` = 1 mm and 0.1 mm within the kernel's constant:
/// the validity gate's sign, a bound either side of nothing and of half
/// the volume, and the pinned resolution, whose enclosure holds the closed
/// form at the width a thick plate reaches.
///
/// Red against an area climb on the cell rule alone: at 0.1 mm every
/// question ends at the work's wall with a bracket astride zero, and at
/// 1 mm the resolution does.
#[test]
fn a_thin_plate_off_a_lofted_wall_settles_its_questions() {
    let tol = Tol::witness();
    for h in [1e-3, 1e-4] {
        let truth = core::f64::consts::PI * h / TILT.cos();
        let body = plate(h, tol);
        let holds = Stop::Settled(SettleVerdict::Holds(true));
        for (what, settle, answer) in [
            (
                "the gate's sign",
                topo::test_support::gate_sign(),
                Stop::Settled(SettleVerdict::Sign(ShellRole::Outer)),
            ),
            (
                "V ≥ 0",
                Settle::AtLeast {
                    bound: 0.0,
                    name: geom_core::test_support::StandIn::Reading.erased(),
                },
                holds,
            ),
            (
                "V ≥ V/2",
                Settle::AtLeast {
                    bound: 0.5 * truth,
                    name: geom_core::test_support::StandIn::Reading.erased(),
                },
                holds,
            ),
            (
                "V in [V/2, 3V/2]",
                Settle::Contains {
                    lo: 0.5 * truth,
                    hi: 1.5 * truth,
                    name: geom_core::test_support::StandIn::Reading.erased(),
                },
                holds,
            ),
        ] {
            let (stop, bracket) = topo::test_support::measure_to(&body, settle, tol).unwrap();
            assert_eq!(stop, answer, "h {h:e}, {what}: {bracket:?}");
            assert!(
                bracket.volume_lo <= truth && truth <= bracket.volume_hi,
                "h {h:e}, {what}: {truth:e} outside {bracket:?}"
            );
        }
        let read = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
            .expect("the plate measures");
        println!(
            "h {h:e}: V = {} ± {:e}, want {truth}, {:?}",
            read.enclosure.volume, read.enclosure.volume_pad, read.stop
        );
        assert!(
            (read.enclosure.volume - truth).abs() <= read.enclosure.volume_pad + 1e-15,
            "h {h:e}: {truth:e} outside {:?}",
            read.enclosure
        );
        // The width asked for, 1024·ε of mean displacement over the
        // plate's two discs and rim, is a volume pad under 4000·ε. At
        // 1e-12 the constant ends first, at the 8.3e-8 a plate a hundred
        // times as thick reaches too.
        let (width, stop) = if tol.eps() < 1e-9 {
            (1.5e-7, Stop::Wall)
        } else {
            (4e3 * tol.eps(), Stop::Met)
        };
        assert!(
            read.enclosure.volume_pad <= width,
            "h {h:e}: ± {:e}",
            read.enclosure.volume_pad
        );
        assert_eq!(read.stop, stop, "h {h:e}: {:?}", read.enclosure);
    }
}
