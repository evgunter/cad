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
//! What lies between the two sheets over the patch holds 1.428999e-3 m³, the
//! integral of the printed net's own points by a script outside the kernel. Glued
//! as a touch, the pair built a union without it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol};
use step_import::{StepImport, import_step};
use sweep::test_support::{brick, finished};
use topo::boolean::{PairRefusalSite, SheetUnshown};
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
    let read = topo::test_support::pinned_volume("a part", body, tol());
    assert!(read.volume_pad < 1e-3, "read to {:e}", read.volume_pad);
    read.volume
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

/// The three operations, and each in both orders.
fn each(a: &Solid, b: &Solid) -> Vec<(String, Result<BooleanResult<f64>, BooleanError>)> {
    let ops: [(&str, Op); 3] = [
        ("union", topo::union),
        ("common part", topo::intersect),
        ("difference", topo::subtract),
    ];
    (ops.into_iter())
        .flat_map(|(name, op)| {
            [("first", a, b), ("last", b, a)]
                .map(|(order, a, b)| (format!("{name}, {order}"), op(a, b, tol())))
        })
        .collect()
}

/// **Each operation across the crossing refuses, saying that two parts of the
/// wall come near.** Built as a touch, the union lost the lens.
#[test]
fn two_opposed_parts_of_a_wall_that_crosses_itself_refuse_by_name() {
    let [near, holed] = parts();
    let band = Band::linear(tol()).unwrap();
    let place = |body: &Solid, x: f64, z: f64| {
        topo::point_in_solid(body, Point3::new(x, 0.0, z), band, tol()).unwrap()
    };
    // The premise: a point of the leg that the block does not hold.
    let sides = [&near, &holed].map(|body| place(body, 0.0, 0.9));
    assert_eq!(sides, [SolidContainment::In, SolidContainment::Out]);
    for (what, got) in each(&near, &holed) {
        assert!(comes_near(&got), "{what}: {got:?}");
    }
}

fn comes_near(got: &Result<BooleanResult<f64>, BooleanError>) -> bool {
    let near = PairRefusalSite::OneSheetUnshown(SheetUnshown::ComesNear);
    matches!(got, Err(BooleanError::CurvedPairUnsupported { site, .. }) if *site == near)
}

/// **A chain that glues first and meets the crossing later refuses there.** The
/// block's lid is glued on by its flat side, and the leg comes after it.
#[test]
fn a_chain_that_glues_first_refuses_at_the_crossing() {
    let [near, holed] = parts();
    let lid = brick::<f64>((-0.5, 0.3), (-0.55, 0.55), (1.5, 1.8), tol());
    let lid = finished("the lid", lid, tol());
    let glued = match topo::union(&lid, &holed, tol()) {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("the lid goes on: {other:?}"),
    };
    let want = volume(&lid) + volume(&holed);
    assert!((volume(&glued) - want).abs() < 1e-3, "the lid goes on");
    for (what, got) in each(&glued, &near) {
        assert!(comes_near(&got), "{what}: {got:?}");
    }
    let member = |body| topo::NaryMember::<f64> { body, rank: 0 };
    let run = topo::nary_boolean(
        topo::NaryOp::Union,
        &[&lid, &holed, &near].map(member),
        topo::SweepStrategy::Realized,
        tol(),
    );
    assert!(run.result().is_none(), "the three at once: {:?}", run.end);
}

/// **A wall that does not cross itself is a touch, and builds.** The barrel's one
/// net is closed, and its last row is off its first in the last digit, as a file
/// prints it: the band has the two one place.
#[test]
fn a_closed_wall_a_digit_short_of_its_start_is_a_touch() {
    let barrel = read(include_str!(
        "fixtures/closed-rim/barrel_a_digit_short.step"
    ));
    // Its radius is `1 + 0.8 t (1 - t)` over `z = 2 t`.
    let whole = 2.0 * core::f64::consts::PI * (1.0 + 1.6 / 6.0 + 0.64 / 30.0);
    let close = |what: &str, got: f64, want: f64| {
        assert!((got - want).abs() < 1e-3, "{what}: {got} against {want}");
    };
    close("the barrel", volume(&barrel), whole);
    let tool = brick::<f64>((-3.0, 0.2), (-3.0, 3.0), (-1.0, 3.0), tol());
    let tool = finished("the tool", tool, tol());
    let built = |what: &str, got: Result<BooleanResult<f64>, BooleanError>| match got {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what}: {other:?}"),
    };
    let rest = built("less", topo::subtract(&barrel, &tool, tol()));
    let part = volume(&rest);
    assert!(1.0 < part && part < whole - 1.0, "a part: {part}");
    let one = built("the whole and a part", topo::union(&barrel, &rest, tol()));
    close("the whole and a part", volume(&one), whole);
}
