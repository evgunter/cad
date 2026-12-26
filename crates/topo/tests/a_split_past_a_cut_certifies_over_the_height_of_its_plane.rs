//! **A split past a subtraction certifies over the height of its plane.** A
//! turned prism with no two sides square, a block subtracted that stands out
//! of its top, then a leaning plane whose height is a dimension at ±7.9 mm.
//! The split takes the `f64` build's record whole and leaves nothing open.
//!
//! The edges at the cut's corners end where the plane moves them, along lines
//! that stand still. Red with a straight edge leaving its corner along the
//! chord of its two vertices, as wide as the box over its length: which side
//! of a sector the plane enters is then open (`EntersRead::Enters`). Drawn at
//! random (`probe/leaf-draws`, seed 1, draw 38).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::Role;
use geom_core::{Decide, Interval, Point3, Sign, Sym, Tol, Vec3};
use topo::test_support as fx;
use topo::{Body, BooleanResult};

type Boxed = Sym<Interval>;

type Record = Vec<(geom_core::decision::Predicate, Sign, Role)>;

/// The split's record with its plane `t` higher, and how many readings it left
/// open.
fn split_at<T>(t: T) -> (Record, usize)
where
    T: Decide + geom_core::Bounds + topo::AtRestPolicy,
{
    let tol = Tol::witness();
    let k = T::from_f64;
    let (sin, cos) = k(-0.522).sin_cos();
    let place = |x: T, y: T, z: T| {
        let (x, y) = (x * cos - y * sin, x * sin + y * cos);
        Point3::new(x + k(-135.474), y + k(44.886), z + k(125.507))
    };
    let prism = |what: &str, corners: [(f64, f64); 4], height| {
        let mut body = Body::<T>::new();
        let map = |x, y, z| place(k(x), k(y), k(z));
        let faces = fx::FaceGeometry::Certified;
        fx::prism_ops(&mut body, &corners, height, map, faces, tol);
        fx::describe_as_intersections(&mut body, tol);
        fx::finished(what, body, tol)
    };
    let whole = [
        (-0.186, -0.034),
        (1.114, 0.174),
        (0.973, 0.818),
        (-0.008, 1.128),
    ];
    let block = [(0.337, 0.375), (0.99, 0.375), (0.99, 0.659), (0.337, 0.659)];
    let (whole, block) = (
        prism("the prism", whole, (0.0, 1.289)),
        prism("the block", block, (0.431815, 1.527465)),
    );
    let BooleanResult::Body(cut) = topo::subtract(&whole, &block, tol).unwrap() else {
        panic!("the block leaves some of the prism")
    };
    let at = place(k(0.633), k(0.475), k(0.626454) + t);
    let plane = fx::split_plane(at, Vec3::new(k(-0.2), k(0.095), k(1.0)), tol);
    let split = || topo::split(&cut.body, &plane, tol).map(|_| ());
    let (built, run) = geom_core::k_stats::detached(split);
    built.unwrap_or_else(|e| panic!("the split: {e:?}"));
    let recorded = run.recorded();
    let verdicts = recorded.verdicts.iter();
    let record = verdicts.map(|v| (v.predicate, v.sign, v.role)).collect();
    (record, recorded.escalations.len())
}

#[test]
fn a_split_past_a_cut_certifies_over_the_height_of_its_plane() {
    let (middle, _) = split_at(0.0);
    let half = 7.9e-3;
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (rules, retry) = (
        geom_core::SymRules::shipped(),
        geom_core::SymRetry::kept_atom(),
    );
    let ((over, open), _) = geom_core::sym::with_session_retry(budget, rules, retry, || {
        let symbol = geom_core::ParamSymbol::new(1);
        split_at(Boxed::param_over(
            symbol,
            Interval::from_bounds(-half, half),
            -half,
            half,
        ))
    });
    let part = middle.iter().zip(&over).position(|(a, b)| a != b);
    assert!(
        open == 0 && middle == over,
        "{open} open; {} and {}, parting at {part:?}: {:?} against {:?}",
        middle.len(),
        over.len(),
        part.map(|i| middle[i]),
        part.map(|i| over[i])
    );
}
