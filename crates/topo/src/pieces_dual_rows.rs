//! **A dual reads the roles its base reads**
//! ([`crate::props::AtRestPolicy::role_walk_at_base`]): a shell no aimed
//! ray reads takes its role off the sign of its volume, which a dual's
//! lane does not certify, so the dual reads it at its base on the body
//! copied out. Each row is a dual's build or sort held against the same
//! at `f64`.
//!
//! Red with the dual's base reading gone (the trait's default `None`):
//! the needle stays under the brick's solid, the split's two needles stay
//! one solid, and the union with a needle refuses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Decide, Dual64, Tol};

use crate::FinishedBody as _;
use crate::body::Body;
use crate::entity::ShellKey;
use crate::pieces::{PieceSortError, sort_into_pieces};
use crate::props::AtRestPolicy;
use crate::test_support_fixtures::brick;

type Range = (f64, f64);

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// A brick `(1, w, w)` long, `w` ten and a half ε across: no face is
/// wide enough to offer an aimed ray, so its role is its volume's sign
/// (`tests/shell_role_reader.rs`, the needle rows).
fn needle_width() -> f64 {
    10.5 * tol().eps()
}

/// Every brick of `boxes` filed under one solid, then `extra`.
fn one_solid<T: Decide + AtRestPolicy>(boxes: &[[Range; 3]], extra: Option<Body<T>>) -> Body<T> {
    let mut body = Body::<T>::new();
    for &[x, y, z] in boxes {
        crate::graft_disjoint_all_keyed(&mut body, &brick::<T>(x, y, z, tol())).unwrap();
    }
    if let Some(extra) = extra {
        crate::graft_disjoint_all_keyed(&mut body, &extra).unwrap();
    }
    body.merge_all_solids().unwrap();
    body
}

fn sort<T: Decide + AtRestPolicy>(body: &mut Body<T>) -> Result<(), PieceSortError> {
    sort_into_pieces(body, band(), tol(), T::quad_lane(), None)
}

/// Each solid's shells, in arena order.
fn pieces<T: Decide>(body: &Body<T>) -> Vec<Vec<ShellKey>> {
    body.solids().map(|(_, s)| s.shells.clone()).collect()
}

/// Whether some shell of `body`, its shells filed under one solid, is
/// one no aimed ray reads, so its role is its volume's sign, which a dual
/// reads only at its base. At an ε where every shell's rays read, the row
/// stands down loudly: its pieces agree without the base's reading.
fn no_ray_reads(body: &Body<Dual64>) {
    use crate::side_reader::{SideUnread, side_at_infinity};
    use crate::solid_contain::{SolidContainment, SolidFaces};
    let mut merged = body.clone();
    merged.merge_all_solids().unwrap();
    let unread = |shell| {
        matches!(
            side_at_infinity(
                &merged,
                &SolidFaces::of_shell(&merged, shell),
                band(),
                || { Err::<SolidContainment, ()>(()) }
            ),
            Ok(Err(SideUnread::Fallback { .. }))
        )
    };
    if !merged.shells().any(|(shell, _)| unread(shell)) {
        test_utils::vacuity::stood_down(
            "every needle's rays read its role at this ε",
            "the row is a witness only where a role is its volume's sign",
        );
    }
}

/// **A needle beside a brick is a piece of its own at a dual too**: no
/// aimed ray reads the needle, and the dual's sort files it under a
/// solid of its own exactly as `f64`'s does.
#[test]
fn a_needle_beside_a_brick_sorts_at_a_dual_as_at_f64() {
    let w = needle_width();
    let boxes = [
        [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)],
        [(3.0, 4.0), (0.0, w), (0.0, w)],
    ];
    let mut plain = one_solid::<f64>(&boxes, None);
    let mut dual = one_solid::<Dual64>(&boxes, None);
    no_ray_reads(&dual);
    sort(&mut plain).expect("f64 reads every role");
    sort(&mut dual).expect("the dual reads every role at its base");
    assert_eq!(pieces(&plain).len(), 2, "f64: the needle is a piece");
    assert_eq!(pieces(&dual), pieces(&plain), "the dual's pieces are f64's");
}

/// The two cubes of `pieces::tests` beside a third whose every surface
/// is pending: no face of it offers an aim, and its volume refuses on
/// its first face at every scalar.
fn beside_a_pending_cube<T: Decide + AtRestPolicy>() -> Body<T> {
    let mut pending = brick::<T>((6.0, 7.0), (0.0, 1.0), (0.0, 1.0), tol());
    for surface in pending.surfaces.values_mut() {
        *surface = crate::SurfaceSlot::Pending;
    }
    one_solid(
        &[
            [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)],
            [(3.0, 4.0), (0.0, 1.0), (0.0, 1.0)],
        ],
        Some(pending),
    )
}

/// **A shell `f64` cannot read refuses at a dual with `f64`'s finding**:
/// the pending cube beside two cubes refuses `RoleUnread` at both
/// scalars with one refusal, and nothing moves. Its body does not copy
/// out (an edge on a pending surface), so the dual's own refusal stands.
#[test]
fn a_shell_f64_cannot_read_refuses_at_a_dual_with_its_finding() {
    let mut plain = beside_a_pending_cube::<f64>();
    let mut dual = beside_a_pending_cube::<Dual64>();
    let third = plain.shells().nth(2).unwrap().0;
    let unread = |e: PieceSortError| match e {
        PieceSortError::RoleUnread { shell, source } => (shell, source),
        other => panic!("refuses as an unread role: {other:?}"),
    };
    let theirs = unread(sort(&mut plain).expect_err("f64 cannot read the third shell"));
    let ours = unread(sort(&mut dual).expect_err("nor can the dual"));
    assert_eq!(theirs.0, third, "f64 names the pending shell");
    assert_eq!(ours, theirs, "the dual's refusal is f64's");
    assert_eq!(dual.solids().count(), 1, "nothing moved at the dual");
}

/// A U, `brick ∖ notch`, whose two prongs are `w` thick, split by the
/// plane `w` below its top: the side above is two needles, each a piece
/// of its own. `None` where the U or the split refuses.
fn needles_above_a_split<T: Decide + geom_core::Bounds + AtRestPolicy>() -> Option<Body<T>> {
    let w = needle_width();
    let rest = |b: Body<T>| crate::finish(crate::Built::of(b), tol()).unwrap();
    let block = rest(brick::<T>((0.0, 3.0), (0.0, 1.0), (0.0, 1.0), tol()));
    let notch = rest(brick::<T>((w, 3.0 - w), (-1.0, 2.0), (0.5, 2.0), tol()));
    let u = match crate::subtract(&block, &notch, tol()).ok()? {
        crate::BooleanResult::Body(r) => r.body,
        crate::BooleanResult::Empty => return None,
    };
    let plane = crate::test_support::split_plane(
        geom_core::Point3::new(0.0, 0.0, 1.0 - w).map(T::from_f64),
        geom_core::Vec3::new(0.0, 0.0, 1.0).map(T::from_f64),
        tol(),
    );
    match crate::split(&u, &plane, tol()).ok()?.above {
        crate::SplitPart::Body(b) => Some(b.into_body()),
        crate::SplitPart::Empty => None,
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
    no_ray_reads(&dual);
    assert_eq!(pieces(&plain).len(), 2, "f64: two needles, two pieces");
    assert_eq!(pieces(&dual), pieces(&plain), "the dual's pieces are f64's");
    let copy = crate::copy_out::copied_out(&dual, tol()).expect("the dual body copies out");
    let own = crate::copy_out::copied_out(&plain, tol()).expect("the plain body copies out");
    let differ = crate::copy_out::stored_differences(&copy, &own);
    assert!(
        differ.is_empty(),
        "the copy stores the plain build's: {differ:?}"
    );
}

/// `far brick ∪ needle`, both at rest: two pieces, the needle's side read
/// off its volume by the boolean's point-in-solid walk.
fn far_brick_and_needle<T: Decide + geom_core::Bounds + AtRestPolicy>() -> Body<T> {
    let w = needle_width();
    let rest = |b: Body<T>| crate::finish(crate::Built::of(b), tol()).unwrap();
    let far = rest(brick::<T>((3.0, 4.0), (0.0, 1.0), (0.0, 1.0), tol()));
    let needle = rest(brick::<T>((0.0, 1.0), (0.0, w), (0.0, w), tol()));
    match crate::union(&far, &needle, tol()).expect("the union builds") {
        crate::BooleanResult::Body(r) => r.body.into_body(),
        crate::BooleanResult::Empty => panic!("the union is not empty"),
    }
}

/// **A union with a needle builds at a dual as at `f64`**: two pieces,
/// and the dual body copied out stores what the plain build's copy
/// stores.
#[test]
fn a_union_with_a_needle_builds_at_a_dual_as_at_f64() {
    let plain = far_brick_and_needle::<f64>();
    let dual = far_brick_and_needle::<Dual64>();
    no_ray_reads(&dual);
    assert_eq!(pieces(&plain).len(), 2, "f64: two pieces");
    assert_eq!(pieces(&dual), pieces(&plain), "the dual's pieces are f64's");
    let differ = crate::copy_out::stored_differences(
        &crate::copy_out::copied_out(&dual, tol()).expect("the dual body copies out"),
        &crate::copy_out::copied_out(&plain, tol()).expect("the plain body copies out"),
    );
    assert!(
        differ.is_empty(),
        "the copy stores the plain build's: {differ:?}"
    );
}
