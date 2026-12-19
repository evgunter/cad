//! **A dual's Boolean and split read a needle's role at the base**: no
//! aimed ray reads a needle (thin in two directions), so its role is the
//! sign of its volume, which a dual's lane does not certify; the dual
//! reads it at its base on the body copied out
//! (`topo::AtRestPolicy::roles_at_base`). Each row is a build at `Dual64`
//! or `Dual<Interval>` held against the same at its base, pieces and
//! copies compared.
//!
//! Red with the dual's base reading gone: the split's two needles stay
//! one solid, and the union with a needle refuses
//! `Containment(VolumeUncertified)`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::dual_copies::assert_copies_alike;
use geom_core::{Bounds, Decide, Dual64, Tol};
use topo::test_support::{base_alone_reads_a_shell, brick, needle_width, pieces, split_plane};
use topo::{AtRestPolicy, Body, BooleanResult, FinishedBody as _, SplitPart};

fn tol() -> Tol {
    Tol::witness()
}

/// Stands the row down loudly unless `body` holds a shell only its base
/// reads: at an ε where none does, its answers agree without the base's
/// reading.
fn base_reads_a_shell<T: Decide + AtRestPolicy>(body: &Body<T>) {
    if !base_alone_reads_a_shell(body, tol()) {
        test_utils::vacuity::stood_down(
            "every shell's rays or the dual's own sums read its role at this ε",
            "the row is a witness only where a role is its base's alone",
        );
    }
}

/// A U, `brick ∖ notch`, whose two prongs are a needle's width thick,
/// split by the plane that width below its top: the side above is two
/// needles, each a piece of its own. `None` where the U or the split
/// refuses.
fn needles_above_a_split<T: Decide + Bounds + AtRestPolicy>() -> Option<Body<T>> {
    let w = needle_width(tol());
    let rest = |b: Body<T>| topo::finish(topo::Built::of(b), tol()).unwrap();
    let block = rest(brick::<T>((0.0, 3.0), (0.0, 1.0), (0.0, 1.0), tol()));
    let notch = rest(brick::<T>((w, 3.0 - w), (-1.0, 2.0), (0.5, 2.0), tol()));
    let u = match topo::subtract(&block, &notch, tol()).ok()? {
        BooleanResult::Body(r) => r.body,
        BooleanResult::Empty => return None,
    };
    let plane = split_plane(
        geom_core::Point3::new(0.0, 0.0, 1.0 - w).map(T::from_f64),
        geom_core::Vec3::new(0.0, 0.0, 1.0).map(T::from_f64),
        tol(),
    );
    match topo::split(&u, &plane, tol()).ok()?.above {
        SplitPart::Body(b) => Some(b.into_body()),
        SplitPart::Empty => None,
    }
}

/// **A split leaving two needles holds the plain build's pieces at a
/// dual**, and its body copied out to `f64` stores what the plain
/// build's copy stores, solids and shells included.
#[test]
fn a_split_leaving_two_needles_copies_out_to_the_plain_builds_pieces() {
    let Some(plain) = needles_above_a_split::<f64>() else {
        test_utils::vacuity::stood_down(
            "the U or its split refuses at this ε",
            "the row reads the split's pieces",
        );
        return;
    };
    let dual = needles_above_a_split::<Dual64>().expect("the dual builds what f64 builds");
    base_reads_a_shell(&dual);
    assert_eq!(pieces(&plain).len(), 2, "f64: two needles, two pieces");
    assert_eq!(pieces(&dual), pieces(&plain), "the dual's pieces are f64's");
    assert_copies_alike("the split's needles", &dual, &plain, tol());
}

/// `far brick ∪ needle`, both at rest: two pieces, the needle's side read
/// off its volume by the Boolean's point-in-solid walk.
fn far_brick_and_needle<T: Decide + Bounds + AtRestPolicy>() -> Body<T> {
    let w = needle_width(tol());
    let rest = |b: Body<T>| topo::finish(topo::Built::of(b), tol()).unwrap();
    let far = rest(brick::<T>((3.0, 4.0), (0.0, 1.0), (0.0, 1.0), tol()));
    let needle = rest(brick::<T>((0.0, 1.0), (0.0, w), (0.0, w), tol()));
    match topo::union(&far, &needle, tol()).expect("the union builds") {
        BooleanResult::Body(r) => r.body.into_body(),
        BooleanResult::Empty => panic!("the union is not empty"),
    }
}

/// **A union with a needle builds at a dual as at its base**: point
/// containment reads the needle's side at the base, so the union holds
/// two pieces; at `Dual64` the dual body copied out stores what the
/// plain build's copy stores, and at `Dual<Interval>` the pieces are
/// `Interval`'s.
#[test]
fn a_union_with_a_needle_builds_at_a_dual_as_at_its_base() {
    let plain = far_brick_and_needle::<f64>();
    let dual = far_brick_and_needle::<Dual64>();
    base_reads_a_shell(&dual);
    assert_eq!(pieces(&plain).len(), 2, "f64: two pieces");
    assert_eq!(pieces(&dual), pieces(&plain), "the dual's pieces are f64's");
    assert_copies_alike("the union", &dual, &plain, tol());
    let plain = far_brick_and_needle::<geom_core::Interval>();
    let dual = far_brick_and_needle::<geom_core::DualInterval>();
    assert_eq!(pieces(&plain).len(), 2, "Interval: two pieces");
    assert_eq!(
        pieces(&dual),
        pieces(&plain),
        "Dual<Interval>: Interval's pieces"
    );
}
