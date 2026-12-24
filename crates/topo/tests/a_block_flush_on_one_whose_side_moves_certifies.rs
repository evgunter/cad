//! **Two flush blocks certify over a box on one's side, whose walls are
//! built from the corners that move.** The far side of the outer block is a
//! dimension at ±1e-4 m. The other block is flush with its floor and its top
//! and stands out of one side. The union, the intersection and the
//! difference each take the `f64` build's record whole and leave nothing
//! open.
//!
//! Each wall's plane is the one through its own corners, as an extruded
//! wall's normal is its profile edge's chord turned. So the cross product of
//! two walls' normals holds the box, though the edge between them runs one
//! way for every member. The chord of that edge is an identity where a
//! point's distance from it is asked. Red with an edge's line drawn along its
//! planes' direction and not along its chord.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::Role;
use geom_core::{Decide, Interval, Point3, Sign, Sym, Tol};
use topo::Body;
use topo::test_support as fx;

type Boxed = Sym<Interval>;

/// The outer block's far side, and each block's x and y spans.
const SIDE: f64 = 2.3;
const OUTER: [(f64, f64); 2] = [(0.3, SIDE), (0.7, 1.7)];
const FLUSH: [(f64, f64); 2] = [(0.675, 1.8), (0.9, 2.2)];
/// The floor and the top of both.
const HEIGHT: (f64, f64) = (0.1, 1.1);

/// The block over `spans`, its corners at x = [`SIDE`] moved by `t`.
fn block<T>([x, y]: [(f64, f64); 2], t: T, tol: Tol) -> T::Finished
where
    T: Decide + topo::AtRestPolicy,
{
    let k = T::from_f64;
    let mut body = Body::<T>::new();
    fx::prism_ops(
        &mut body,
        &[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)],
        HEIGHT,
        |x, y, z| {
            let moved = if x == SIDE { k(x) + t } else { k(x) };
            Point3::new(moved, k(y), k(z))
        },
        fx::FaceGeometry::Certified,
        tol,
    );
    fx::describe_as_intersections(&mut body, tol);
    fx::finished("block", body, tol)
}

type Record = Vec<(geom_core::decision::Predicate, Sign, Role)>;

/// Each boolean's name, its record, and how many readings it left open.
fn booleans<T>(t: T) -> [(&'static str, Record, usize); 3]
where
    T: Decide + geom_core::Bounds + topo::AtRestPolicy,
{
    let tol = Tol::witness();
    let (a, b) = (block(OUTER, t, tol), block(FLUSH, T::zero(), tol));
    ["union", "intersection", "difference"].map(|op| {
        let (built, run) = geom_core::k_stats::detached(|| {
            match op {
                "union" => topo::union(&a, &b, tol),
                "intersection" => topo::intersect(&a, &b, tol),
                _ => topo::subtract(&a, &b, tol),
            }
            .map(|_| ())
        });
        built.unwrap_or_else(|e| panic!("the {op}: {e:?}"));
        let recorded = run.recorded();
        let verdicts = recorded.verdicts.iter();
        let record = verdicts.map(|v| (v.predicate, v.sign, v.role)).collect();
        (op, record, recorded.escalations.len())
    })
}

#[test]
fn a_block_flush_on_one_whose_side_moves_certifies() {
    let middle = booleans::<f64>(0.0);
    let half = 1e-4;
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let rules = geom_core::SymRules::shipped();
    let (over, _) = geom_core::sym::with_session_rules(budget, rules, || {
        booleans(Boxed::param_over(
            geom_core::ParamSymbol::new(1),
            Interval::from_bounds(-half, half),
            -half,
            half,
        ))
    });
    for ((op, middle, _), (_, over, open)) in middle.iter().zip(&over) {
        let part = middle.iter().zip(over).position(|(a, b)| a != b);
        assert!(
            *open == 0 && middle == over,
            "the {op}: {open} open; {} and {}, parting at {part:?}: {:?} against {:?}",
            middle.len(),
            over.len(),
            part.map(|i| middle[i]),
            part.map(|i| over[i])
        );
    }
}
