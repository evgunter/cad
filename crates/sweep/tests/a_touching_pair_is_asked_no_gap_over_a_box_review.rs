//! REVIEW, never-merge. **A `⊔` whose touch is decided over a box leaves
//! the witness's record there**: a square block standing on a quarter
//! round, slid along x by a box a hundredth of the tolerance wide. Every
//! touch is decided alike at every member. Red on main, where the
//! backstop's search asks the touching faces for a gap and leaves the
//! direction from an axis undecided (`census_backstop_depth_toward`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{
    Arc2, Decide, Interval, ParamSymbol, Point2, RigidMotion, Sym, SymBudget, Tol, Vec3,
};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestPolicy, FinishedBody, Isometry};

type Boxed = Sym<Interval>;

/// The door's record, and how many findings it reports.
fn block_on_a_quarter_round<T: Decide + AtRestPolicy>(x: T) -> (Recorded, usize) {
    let tol = Tol::witness();
    let f = T::from_f64;
    let p = |x: f64, y: f64| Point2::new(f(x), f(y));
    let swept = |outline: profile::ProfileLoop<T>, x: T, z: f64| {
        let profile = Profile::new(SketchPlane::<T>::xy(), vec![outline])
            .validate(tol)
            .expect("the profile validates");
        let along = Extrusion::Distance {
            depth: f(0.5),
            side: ExtrudeSide::Along,
        };
        let leaf = extrude(&profile, along, tol).expect("it extrudes").body;
        let body = topo::take::<T>(&Arc::new(leaf), tol).expect("it finishes");
        let by = RigidMotion::translation(Vec3::new(x, f(0.0), f(z))).unwrap();
        FinishedBody::moved_by(&*body, &Isometry::Proper(by), tol).expect("it moves")
    };
    let quarter = Segment::Arc(Arc2 {
        centre: p(0.0, 0.0),
        radius: f(0.25),
        sweep: T::pi() * f(0.5),
    });
    let round = RawLoop::new([
        (p(0.25, 0.0), quarter),
        (p(0.0, 0.25), Segment::Line),
        (p(0.0, 0.0), Segment::Line),
    ]);
    let square = RawLoop::new([
        (p(-0.5, -0.5), Segment::Line),
        (p(0.5, -0.5), Segment::Line),
        (p(0.5, 0.5), Segment::Line),
        (p(-0.5, 0.5), Segment::Line),
    ]);
    let mut assembled = topo::Assembled::<T>::new();
    for body in [swept(round, f(0.0), 0.0), swept(square, x, 0.5)] {
        assembled.graft_finished(&body, None, tol).unwrap();
    }
    let bracket = Bracket::open();
    let censused = T::finish_assembled(assembled, tol).expect("the door answers");
    (bracket.finish(), censused.findings.len())
}

#[test]
fn a_touching_pair_is_asked_no_gap_over_a_box() {
    let (witness, found) = block_on_a_quarter_round::<f64>(0.0);
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let half = 0.01 * Tol::witness().eps();
    let (leaf, over) = geom_core::sym::with_session(budget, || {
        let x = Boxed::param_over(
            ParamSymbol::new(1),
            Interval::from_bounds(-half, half),
            -half,
            half,
        );
        block_on_a_quarter_round(x)
    })
    .0;
    let undecided: Vec<_> = leaf.escalations.iter().map(|e| e.predicate()).collect();
    assert!(undecided.is_empty(), "{undecided:?}");
    assert_eq!(leaf.verdicts, witness.verdicts);
    assert_eq!(leaf.marks, witness.marks);
    assert_eq!(over, found);
}
