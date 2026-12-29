//! **Two parts of one spline surface that crosses itself are not a touch**
//! where they pass through each other.
//!
//! The surface is the wall inside the bend of a bar that goes up, over and
//! down again: `a_lofts_wall_that_comes_back_on_itself.rs` in `crates/sweep`,
//! 1 m wide across the bend, its inner side arched by 0.06, its waist stations
//! 0.256 off the middle. Its two legs lean 13 mm into each other, in a closed
//! patch in the middle of both. `near.step` and `far.step` hold one leg each,
//! cut off by a brick and exported with the other. No door hands over one
//! solid of a body, so the other was taken out of the file.
//!
//! The volume of what lies between the two sheets over the patch is the
//! integral of the printed net's own points, by a script outside the kernel.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol};
use step_import::{StepImport, import_step};
use sweep::test_support::{brick, finished};
use topo::boolean::PairRefusalSite;
use topo::{AtRestBody, BooleanError, BooleanResult, SolidContainment};

use crate::common;

type Solid = AtRestBody<f64>;
type Op = fn(&Solid, &Solid, Tol) -> Result<BooleanResult<f64>, BooleanError>;

fn tol() -> Tol {
    Tol::witness()
}

fn read(text: &str) -> Solid {
    match import_step(text, &common::own_import_options(), tol()) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(_) => panic!("one solid"),
        Err(e) => panic!("{}", e.render()),
    }
}

fn volume(body: &Solid) -> f64 {
    let at = topo::test_support::pinned_resolution::<f64>(tol());
    body.measure(at).unwrap().enclosure.volume
}

/// The leg on `x > 0`, and a block less the other: the leg's wall and the
/// hole's are two parts of the one surface with their materials opposed. The
/// leg lies inside the block's material but for a lens that comes out through
/// the wall.
fn parts() -> [Solid; 2] {
    let near = read(include_str!("fixtures/crossed_legs/near.step"));
    let far = read(include_str!("fixtures/crossed_legs/far.step"));
    let block = brick::<f64>((-0.5, 0.3), (-0.55, 0.55), (0.5, 1.5), tol());
    let holed = topo::subtract(&finished("the block", block, tol()), &far, tol());
    match holed {
        Ok(BooleanResult::Body(b)) => [near, b.body],
        other => panic!("the block less the far leg: {other:?}"),
    }
}

/// The lens between the two sheets, in cubic metres, to six figures.
const LENS: f64 = 1.428_999e-3;

/// **A union, a common part or a difference across the crossing is right, or
/// refuses saying that the wall may cross itself.** The lens belongs to the
/// union and not to the common part.
#[test]
fn two_opposed_parts_of_a_wall_that_crosses_itself_are_right_or_refuse() {
    let [near, holed] = parts();
    let [one, other] = [&near, &holed].map(volume);
    let band = Band::linear(tol()).unwrap();
    let place = |body: &Solid, x: f64, z: f64| {
        topo::point_in_solid(body, Point3::new(x, 0.0, z), band, tol()).unwrap()
    };
    // The premise: a point of the leg that the block does not hold.
    let sides = [&near, &holed].map(|body| place(body, 0.0, 0.9));
    assert_eq!(sides, [SolidContainment::In, SolidContainment::Out]);
    let common = one - LENS;
    let ops: [(&str, Op, [f64; 2]); 3] = [
        ("union", topo::union, [other + LENS; 2]),
        ("common part", topo::intersect, [common; 2]),
        ("difference", topo::subtract, [LENS, other - common]),
    ];
    for (name, op, want) in ops {
        let orders = [("near first", &near, &holed), ("near last", &holed, &near)];
        for ((order, a, b), want) in orders.into_iter().zip(want) {
            let got = match op(a, b, tol()) {
                Ok(BooleanResult::Body(b)) => volume(&b.body),
                Ok(BooleanResult::Empty) => 0.0,
                Err(BooleanError::CurvedPairUnsupported {
                    site: PairRefusalSite::OneSheetUnshown,
                    ..
                }) => continue,
                Err(e) => panic!("{name}, {order}: {e:?}"),
            };
            assert!(
                (got - want).abs() < 1e-4 * LENS.max(want),
                "{name}, {order}: volume {got} against {want}"
            );
        }
    }
}
