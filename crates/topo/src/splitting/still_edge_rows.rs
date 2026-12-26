//! An edge that a moving cut ends and does not turn.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::test_support::RawEnds as _;
use geom_core::{
    CertifiedEnclosure as _, Decide, Interval, ParamSymbol, Point3, Sym, Tol, UnitVec3, Vec3,
};

use crate::body::Body;
use crate::link::Dir;
use crate::star::{Behind, Departure};
use crate::test_support_fixtures::{brick, split_plane};

/// **A straight edge leaves its corner as narrow as it runs.** What a cut
/// at `x = 2 ± 1e-4` leaves of a still block: its four edges along x end
/// where the cut moves them, and run one way for every member. Each leaves
/// both its corners along x to rounding, where the chord of its vertices is
/// as wide as the box over its length. The Boolean's bound of the departure
/// takes that direction and draws none of its own. At `f64` the direction
/// is the chord's, bit for bit, from either corner.
#[test]
fn a_straight_edge_leaves_its_corner_as_narrow_as_it_runs() {
    /// What a cut square to x at `far` leaves of a block that stands still.
    fn cut<T: Decide + crate::props::AtRestPolicy>(far: T, tol: Tol) -> Body<T> {
        let block = brick::<T>((0.0, 3.0), (0.0, 1.0), (0.0, 1.0), tol);
        let block = crate::finish::finish(crate::Built::of(block), tol).unwrap();
        let at = Point3::new(far, T::zero(), T::zero());
        let plane = split_plane(at, Vec3::unit_x(), tol);
        let halves = super::split(&block, &plane, tol).unwrap();
        (**halves.below.body().unwrap()).clone()
    }
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    geom_core::sym::with_session_rules(budget, geom_core::SymRules::shipped(), || {
        let half = 1e-4;
        let over = Interval::from_bounds(-half, half);
        let slid = Sym::param_over(ParamSymbol::new(1), over, -half, half);
        let boxed = cut(
            <Sym<Interval> as geom_core::Real>::from_f64(2.0) + slid,
            tol,
        );
        let mut along = 0;
        for (he, half_edge) in boxed.half_edges() {
            let departure = Departure::of(&boxed, half_edge.start, he, band).unwrap();
            let bound = Dir::of_bound(departure.dir().get(), departure.support());
            for unit in [departure.dir(), bound.unwrap().unit()] {
                let [x, y, z] = unit.get().to_array().map(|c| c.bracket_read());
                if x.lo() <= 0.5 && x.hi() >= -0.5 {
                    continue;
                }
                along += 1;
                for c in [x, y, z] {
                    assert!(c.hi() - c.lo() < 1e-12, "{he:?}: {unit:?}");
                }
            }
        }
        assert_eq!(along, 16, "four edges, from either end, each read twice");
    });
    let plain = cut(1.9371, tol);
    for (he, half_edge) in plain.half_edges() {
        let departure = Departure::of(&plain, half_edge.start, he, band).unwrap();
        let Behind::LineEdge { base, far } = departure.behind() else {
            panic!("a brick's edge is straight")
        };
        let chord = UnitVec3::chord(far - base).0.get();
        assert!(departure.dir().get().equals_exactly(chord), "{he:?}");
    }
}
