//! **A body whose lofted wall holds weights that are intervals is measured,
//! hollowed and gathered, and what it answers holds every member's
//! answer.** The family
//! is the square `[−1, 1]²` with its right side an arc, lofted a unit up
//! between two bulges: over a box of the bulge the wall's weights are
//! intervals of the box's own width, and at a point of rounding's. Each
//! answer at `Interval` is held against the `f64` builds at the box's ends
//! and middle.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom_core::test_support::RawEnds as _;
use geom_core::{Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Real as _, Tol};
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
impl Scalar for geom_core::Sym<Interval> {}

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
    // Pinned red at the least ε since LATHE PR 11816 (an uncut lofted wall's volume
    // is read once, along its strips): over the box of rounding alone the wide
    // body's bracket is about seven times the bar the row allows beside its
    // members' (`work/lathe/a-wall-of-wide-weights-reads-a-box-of-rounding-wider-than-its-members-since-whole-wall-volume.md`).
    test_utils::pinned_red::row(
        tol().eps(),
        &[test_utils::least_eps()],
        "a volume under a wall of wide weights holds its members",
        &["over [(0.4, 0.4), (0.4, 0.4)]", "is a claim beside"],
        a_volume_under_a_wall_of_wide_weights_holds_its_members_row,
    );
}

/// The row [`a_volume_under_a_wall_of_wide_weights_holds_its_members`] runs, under its pin.
fn a_volume_under_a_wall_of_wide_weights_holds_its_members_row() {
    holds_its_members("the volume", volume, volume);
}

/// **The volume at `Sym<Interval>`, a drive's scalar, holds them too**,
/// each bulge a symbol over its box.
#[test]
fn a_volume_at_a_symbol_holds_its_members() {
    use geom_core::sym::{ParamSymbol, SymBudget, with_session};
    let half = tol().eps() / 1024.0;
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 32,
    };
    let (got, _) = with_session(budget, || {
        let bulge = |name, at: f64| {
            let (lo, hi) = (at - half, at + half);
            geom_core::Sym::param_over(
                ParamSymbol::new(test_utils::symbol_id(name)),
                Interval::from_bounds(lo, hi),
                lo,
                hi,
            )
        };
        volume::<geom_core::Sym<Interval>>(&arched([bulge("below", 0.4), bulge("above", 0.3)]))
    });
    let want = volume(&arched([0.4, 0.3]));
    assert!(
        got.lo() <= want.hi() && want.lo() <= got.hi(),
        "the member answers {want:?}, outside {got:?}"
    );
    assert!(
        got.hi() - got.lo() <= 2.0 * (want.hi() - want.lo()) + 1e3 * tol().eps(),
        "{got:?} is a claim beside {want:?}"
    );
}

/// **A void inside it**: each face of the block taken out is shown clear of
/// the wall, and the body's volume less the block's is what is left.
#[test]
fn a_void_beside_a_wall_of_wide_weights_holds_its_members() {
    // Pinned red at the least ε since LATHE PR 11816 (an uncut lofted wall's volume
    // is read once, along its strips): over the box of rounding alone the wide
    // body's bracket is about seven times the bar the row allows beside its
    // members' (`work/lathe/a-wall-of-wide-weights-reads-a-box-of-rounding-wider-than-its-members-since-whole-wall-volume.md`).
    test_utils::pinned_red::row(
        tol().eps(),
        &[test_utils::least_eps()],
        "a void beside a wall of wide weights holds its members",
        &["over [(0.4, 0.4), (0.4, 0.4)]", "is a claim beside"],
        a_void_beside_a_wall_of_wide_weights_holds_its_members_row,
    );
}

/// The row [`a_void_beside_a_wall_of_wide_weights_holds_its_members`] runs, under its pin.
fn a_void_beside_a_wall_of_wide_weights_holds_its_members_row() {
    fn hollow<T: Scalar>(body: &AtRestBody<T>) -> Interval {
        let inner = block::<T>([(-0.5, 0.25), (-0.5, 0.5), (0.25, 0.75)]);
        let cut = topo::subtract(body, &*inner, tol())
            .unwrap_or_else(|e| panic!("the void is cut: {e:?}"));
        volume(&cut.body().expect("the shell stands").body)
    }
    holds_its_members("the body less its void", hollow, hollow);
}

/// **A block apart from it**, a tenth past the wall's control points.
#[test]
fn a_block_apart_from_a_wall_of_wide_weights_holds_its_members() {
    // Pinned red at the least ε since LATHE PR 11816 (an uncut lofted wall's volume
    // is read once, along its strips): over the box of rounding alone the wide
    // body's bracket is about seven times the bar the row allows beside its
    // members' (`work/lathe/a-wall-of-wide-weights-reads-a-box-of-rounding-wider-than-its-members-since-whole-wall-volume.md`).
    test_utils::pinned_red::row(
        tol().eps(),
        &[test_utils::least_eps()],
        "a block apart from a wall of wide weights holds its members",
        &["over [(0.4, 0.4), (0.4, 0.4)]", "is a claim beside"],
        a_block_apart_from_a_wall_of_wide_weights_holds_its_members_row,
    );
}

/// The row [`a_block_apart_from_a_wall_of_wide_weights_holds_its_members`] runs, under its pin.
fn a_block_apart_from_a_wall_of_wide_weights_holds_its_members_row() {
    fn both<T: Scalar>(body: &AtRestBody<T>) -> Interval {
        let apart = block::<T>([(2.1, 2.5), (-0.5, 0.5), (0.25, 0.75)]);
        let made = topo::union(body, &*apart, tol())
            .unwrap_or_else(|e| panic!("the two are gathered: {e:?}"));
        volume(&made.body().expect("two bodies").body)
    }
    holds_its_members("the two bodies", both, both);
}

/// **A plane that crosses a spline wall is not marched at `Interval`**,
/// whatever the wall's weights: the arched body refuses a cut across, and a
/// block between two squares, whose walls hold numbers alone, refuses it by
/// the same name. When one of them builds, ask there that the cut holds its
/// members.
#[test]
fn a_cut_through_a_spline_wall_refuses_at_interval_for_no_weight_of_it() {
    let cutter = block::<Interval>([(-3.0, 3.0), (-3.0, 3.0), (0.5, 2.0)]);
    let arched = arched([0.4, 0.4].map(Interval::from_f64));
    let straight = block::<Interval>([(-1.0, 1.0), (-1.0, 1.0), (0.0, 1.0)]);
    for (what, body) in [("arched", arched), ("straight", straight)] {
        let cut = topo::subtract(&*body, &*cutter, tol()).map(|_| ());
        assert!(
            format!("{cut:?}").contains("NoMarch { scalar: \"interval\" }"),
            "the {what} body cut across: {cut:?}"
        );
    }
}

/// **A block beside the wall and within its control points' reach is the
/// march's question too**: its edges are placed off the wall, whose
/// coordinates are intervals, and the section of its near face with the wall
/// is what is not listed at `Interval`. The `f64` build finds it empty.
#[test]
fn a_block_within_the_control_points_reach_is_left_to_the_march() {
    fn gathered<T: Scalar>() -> Result<(), topo::BooleanError> {
        let beside = block::<T>([(1.6, 2.0), (-0.5, 0.5), (0.25, 0.75)]);
        let arched = arched([0.4, 0.4].map(T::from_f64));
        topo::union(&*arched, &*beside, tol()).map(|_| ())
    }
    assert!(gathered::<f64>().is_ok(), "{:?}", gathered::<f64>());
    let got = gathered::<Interval>();
    assert!(
        matches!(&got, Err(topo::BooleanError::FallbackExtentUnsupported { what, .. })
            if what.contains("the march that lists them is written at f64")),
        "{got:?}"
    );
}
