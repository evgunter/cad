//! **A germ's place on its section is read once**: its mint reads the
//! foot of its site, and the germ hands that foot to every later reader
//! (the node pass, the seat of a closed section, both solids' chord
//! ends). These rows hold the foot handed on to the one that the section
//! reads at the germ's own point.
//!
//! The rod has radius 1 about `z` and stands on `z = 0`, its rim two arcs
//! that meet at `(±1, 0)`. Each slab lies under it, its top in the rim's
//! plane, so a germ of their union runs along an arc of the rim inside
//! the slab's top.
//!
//! *Not covered*: a foot that stands at a closed section's seat to within
//! the band. Handing it on does not settle on which side of the seat it
//! stands, so `ChordJoinRead::CarriedAtSeat` still refuses there: over a
//! box of ±1e-5 a rod over a flipped slab reads [-7.336e-10, 1.1004e-9],
//! the same with the foot handed on as with it read again.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use geom_core::k_stats::Bracket;
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point2, Point3, Sym, SymBudget, Tol};
use profile::{Profile, ProfileLoop, RawLoop as _, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::test_support::{HandedFoot, handed_feet};
use topo::{AtRestBody, AtRestPolicy, BooleanOp, Operand};

trait Lane:
    Decide + AtRestPolicy<Finished = AtRestBody<Self>> + geom_brep::ScalarLanes + Bounds
{
}
impl<T: Decide + AtRestPolicy<Finished = AtRestBody<T>> + geom_brep::ScalarLanes + Bounds> Lane
    for T
{
}

/// The loop `rim` in the plane `z`, swept up by 1.
fn standing<T: Lane>(rim: ProfileLoop<T>, z: f64) -> AtRestBody<T> {
    let tol = Tol::witness();
    let f = T::from_f64;
    let plane = SketchPlane::<T>::xy_at(Point3::new(f(0.0), f(0.0), f(z)));
    let profile = Profile::new(plane, vec![rim]).validate(tol).unwrap();
    let up = Extrusion::straight(T::one(), ExtrudeSide::Along);
    let body = extrude(&profile, up, tol).unwrap().body;
    sweep::test_support::taken::<T>(body, tol).unwrap()
}

fn rod<T: Lane>() -> AtRestBody<T> {
    let at = |x: T| Point2::new(x, T::zero());
    let half = Segment::Arc(geom_core::Arc2 {
        centre: at(T::zero()),
        radius: T::one(),
        sweep: T::pi(),
    });
    let ends = [(at(T::one()), half), (at(T::zero() - T::one()), half)];
    standing(ProfileLoop::new(ends), 0.0)
}

/// The slab over `x` and `y`, its top at `z = 0`, each side out by `more`.
fn slab<T: Lane>(x: [f64; 2], y: [f64; 2], more: T) -> AtRestBody<T> {
    let f = T::from_f64;
    let (x, y) = (
        [f(x[0]) - more, f(x[1]) + more],
        [f(y[0]) - more, f(y[1]) + more],
    );
    let corner = |i: usize, j: usize| (Point2::new(x[i], y[j]), Segment::Line);
    let rim = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
    standing(ProfileLoop::new(rim), -1.0)
}

/// Whether `a` and `b` are one number: at a point the same value, over a
/// box the same expression with the same enclosure, which is what the
/// debug form shows. Their difference would not do: its enclosure over a
/// box is as wide as the two together, though the expression is zero.
fn one<T: Lane>(a: T, b: T) -> bool {
    format!("{a:?}") == format!("{b:?}")
}

/// Each slab's name and its extent in `x` and `y`.
const SLABS: [(&str, [f64; 2], [f64; 2]); 2] = [
    // The rim's arcs meet at `(1, 0)`, between the two sites.
    (
        "a site on each side of the arcs' joint",
        [0.5, 2.0],
        [-0.1, 0.1],
    ),
    // Both sites on the arc over `y > 0`.
    ("both ends on one arc", [-0.5, 0.5], [0.2, 2.0]),
];

/// Each slab's union with the rod, in both orders: the germs along the
/// rim hand on the foot that their own points have.
fn each_foot_is_its_points_own<T: Lane>(lane: &str, more: T) {
    let rod = rod::<T>();
    for (what, x, y) in SLABS {
        let slab = slab::<T>(x, y, more);
        for (order, a, b) in [("rod first", &rod, &slab), ("slab first", &slab, &rod)] {
            let feet = handed_feet(BooleanOp::Union, a, b, Tol::witness())
                .unwrap_or_else(|e| panic!("{lane}, {what}, {order}: {e:?}"));
            for on in [Operand::A, Operand::B] {
                let along = |f: &&HandedFoot<T>| f.operand == on && f.along_an_edge;
                assert!(
                    feet.iter().filter(along).count() >= 2,
                    "{lane}, {what}, {order}: {on:?} hands on fewer than two feet along the rim"
                );
            }
            for f in &feet {
                assert_eq!(
                    f.handed.component, f.afresh.component,
                    "{lane}, {what}, {order}"
                );
                assert!(
                    one(f.handed.t, f.afresh.t),
                    "{lane}, {what}, {order}: {f:?}"
                );
            }
        }
    }
}

#[test]
fn a_germ_hands_on_the_foot_its_point_has() {
    each_foot_is_its_points_own::<f64>("f64", 0.0);
}

/// The same over a box: every side of the slab out by one parameter in
/// ±1e-6, or in ±1000ε where that is less. A box much wider than the band
/// leaves a containment undecided, and the union refuses with no foot to
/// compare.
#[test]
fn a_germ_hands_on_the_foot_its_point_has_over_a_box() {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    geom_core::sym::with_session(budget, || {
        let half = (1e3 * Tol::witness().eps()).min(1e-6);
        let more = Sym::<Interval>::param_over(
            ParamSymbol::new(1),
            Interval::from_bounds(-half, half),
            -half,
            half,
        );
        each_foot_is_its_points_own("over a box", more);
    });
}

/// How many feet `run` reads on a section.
fn feet_read<R>(run: impl FnOnce() -> R) -> (R, usize) {
    let bracket = Bracket::open();
    let out = run();
    let read = bracket.finish().verdicts;
    let foot = |v: &&_| format!("{v:?}").contains("SiteFootAlong");
    (out, read.iter().filter(foot).count())
}

/// **A site is read once, and the join reads no foot again**: the
/// reduction reads as many feet as its germs stand at places, and the
/// whole union reads as many feet as its reduction does, so each solid's chord takes both of its ends,
/// the one it leaves and the one it arrives at, from its germs.
///
/// *Breaks if* an end is looked up by its vertex: a chord can arrive at the
/// copy of its site across the null edge, whose vertex is not its germ's.
#[test]
fn a_chord_takes_both_its_ends_from_its_germs() {
    let tol = Tol::witness();
    let rod = rod::<f64>();
    for (what, x, y) in SLABS {
        let slab = slab(x, y, 0.0);
        for (order, a, b) in [("rod first", &rod, &slab), ("slab first", &slab, &rod)] {
            let (feet, read) = feet_read(|| handed_feet(BooleanOp::Union, a, b, tol).unwrap());
            // One reading of each is `handed_feet`'s own, afresh.
            let minted = read - feet.len();
            let (united, read) = feet_read(|| topo::union(a, b, tol));
            united.unwrap_or_else(|e| panic!("{what}, {order}: {e:?}"));
            // Both solids' germs hold it, and a pierce's two germs there.
            let places: BTreeSet<u64> = feet.iter().map(|f| f.handed.t.to_bits()).collect();
            assert!(minted > 0, "{what}, {order}: no germ read a foot");
            assert_eq!(
                minted,
                places.len(),
                "{what}, {order}: a site was read twice"
            );
            assert_eq!(read, minted, "{what}, {order}: the join read a foot again");
        }
    }
}
