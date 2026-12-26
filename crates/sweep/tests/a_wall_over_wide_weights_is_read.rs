//! **A lofted wall whose weights are intervals is measured, cut and
//! joined, and what it answers holds every member's answer.** The family
//! is the square `[−1, 1]²` with its right side an arc, lofted a unit up
//! between two bulges: over a box of the bulge the wall's weights are
//! intervals of the box's own width, and at a point of rounding's. Each
//! answer at `Interval` is held against the `f64` builds at the box's ends
//! and middle.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom_core::test_support::RawEnds as _;
use geom_core::{Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};
use topo::AtRestBody;

/// A build's body, finished.
type Made<T> = Arc<AtRestBody<T>>;

trait Scalar:
    Decide
    + Bounds
    + CertifiedBounds
    + topo::CertifiedPolicy
    + topo::AtRestPolicy<Finished = AtRestBody<Self>>
{
}
impl Scalar for f64 {}
impl Scalar for Interval {}

fn tol() -> Tol {
    Tol::witness()
}

/// The polygon through `at`, `(x, y, bulge)`, as a section.
fn section<T: Decide>(at: &[(f64, f64, T)]) -> Vec<ProfileLoop<T>> {
    let at = at
        .iter()
        .map(|&(x, y, b)| (Point2::new(T::from_f64(x), T::from_f64(y)), b));
    vec![bulge_loop(at.collect())]
}

/// `below` at `z0` lofted straight to `above` at `z1`.
fn loft<T: Scalar>(
    [below, above]: [Vec<ProfileLoop<T>>; 2],
    (z0, z1): (f64, f64),
) -> Result<Made<T>, sweep::LoftError> {
    let place = |z: f64| SketchPlane::xy_at(Point3::new(T::zero(), T::zero(), T::from_f64(z)));
    let made = sweep::loft_body::<T>(
        &[below, above],
        &[place(z0), place(z1)],
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    );
    let leaf = Arc::new(made?.body);
    Ok(T::take(&leaf, tol()).unwrap_or_else(|e| panic!("the loft finishes: {e:?}")))
}

/// The family's body between bulges `b` and `c`.
fn arched<T: Scalar>([b, c]: [T; 2]) -> Made<T> {
    let of = |b: T| {
        section(&[
            (-1.0, -1.0, T::zero()),
            (1.0, -1.0, b),
            (1.0, 1.0, T::zero()),
            (-1.0, 1.0, T::zero()),
        ])
    };
    loft([of(b), of(c)], (0.0, 1.0)).unwrap_or_else(|e| panic!("the arched body lofts: {e:?}"))
}

/// The block over `[x0, x1] × [y0, y1] × [z0, z1]`.
fn block<T: Scalar>([(x0, x1), (y0, y1), z]: [(f64, f64); 3]) -> Made<T> {
    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|(x, y)| (x, y, T::zero()));
    loft([section(&corners), section(&corners)], z).expect("a block lofts")
}

fn volume<T: Scalar>(body: &AtRestBody<T>) -> Interval {
    let question = topo::test_support::pinned_resolution(tol());
    let measured = topo::mass_properties(body, tol(), question)
        .unwrap_or_else(|e| panic!("the body is measured: {e:?}"));
    measured.enclosure.volume_bracket()
}

/// The boxes asked: about `(0.4, 0.4)`, one weight column, and
/// `(0.4, 0.3)`, two; by rounding alone and over a thousandth of ε.
fn boxes() -> Vec<[(f64, f64); 2]> {
    let half = tol().eps() / 1024.0;
    [(0.4, 0.4), (0.4, 0.3)]
        .into_iter()
        .flat_map(|(b, c)| [0.0, half].map(|h| [(b - h, b + h), (c - h, c + h)]))
        .collect()
}

/// `ask` of the body over each box holds its answers at the box's ends and
/// middle, and is no wider than the members' own brackets and `ε` beside.
fn holds_its_members(
    what: &str,
    wide: impl Fn(&AtRestBody<Interval>) -> Interval,
    member: impl Fn(&AtRestBody<f64>) -> Interval,
) {
    for over in boxes() {
        let got = wide(&arched(over.map(|(lo, hi)| Interval::from_bounds(lo, hi))));
        for t in [0.0, 0.5, 1.0] {
            let at = over.map(|(lo, hi)| lo + t * (hi - lo));
            let want = member(&arched(at));
            assert!(
                got.lo() <= want.hi() && want.lo() <= got.hi(),
                "{what} over {over:?}: the member at {at:?} answers {want:?}, outside {got:?}"
            );
            assert!(
                got.hi() - got.lo() <= 2.0 * (want.hi() - want.lo()) + 1e3 * tol().eps(),
                "{what} over {over:?}: {got:?} is a claim beside {want:?}"
            );
        }
    }
}

#[test]
fn a_volume_under_a_wall_of_wide_weights_holds_its_members() {
    holds_its_members("the volume", volume, volume);
}

/// **Cut across at half its height**: the cutter's floor meets the wall
/// along a row of it, a spline whose weights are the wall's.
#[test]
fn a_cut_across_a_wall_of_wide_weights_holds_its_members() {
    fn lower<T: Scalar>(body: &AtRestBody<T>) -> Interval {
        let cutter = block::<T>([(-3.0, 3.0), (-3.0, 3.0), (0.5, 2.0)]);
        let cut = topo::subtract(body, &*cutter, tol())
            .unwrap_or_else(|e| panic!("the cut across builds: {e:?}"));
        volume(&cut.body().expect("the lower half stands").body)
    }
    holds_its_members("the lower half", lower, lower);
}

/// **Cut along by a plane that crosses it**: a cutter over `y ≥ 0.25`
/// meets the wall along a line of it from cap to cap.
#[test]
fn a_cut_along_a_wall_of_wide_weights_holds_its_members() {
    fn side<T: Scalar>(body: &AtRestBody<T>) -> Interval {
        let cutter = block::<T>([(-3.0, 3.0), (0.25, 3.0), (-1.0, 2.0)]);
        let cut = topo::subtract(body, &*cutter, tol())
            .unwrap_or_else(|e| panic!("the cut along builds: {e:?}"));
        volume(&cut.body().expect("one side stands").body)
    }
    holds_its_members("one side", side, side);
}

/// **Joined to a block that meets its flat side** and no curved one.
#[test]
fn a_block_joined_beside_a_wall_of_wide_weights_holds_its_members() {
    fn joined<T: Scalar>(body: &AtRestBody<T>) -> Interval {
        let beside = block::<T>([(-2.0, -0.75), (-0.5, 0.5), (0.25, 0.75)]);
        let made = topo::union(body, &*beside, tol())
            .unwrap_or_else(|e| panic!("the union builds: {e:?}"));
        volume(&made.body().expect("a union of two bodies").body)
    }
    holds_its_members("the union", joined, joined);
}
