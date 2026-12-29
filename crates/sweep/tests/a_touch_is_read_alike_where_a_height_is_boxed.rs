//! **A boxed height moves an edge's end and the end of the line that it lies
//! on together**: what a rod's walls run beside a tangent line is read over the
//! box as at every member.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom_core::k_stats::{Bracket, Mark, Verdict};
use geom_core::sym::with_session;
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point2, Sym, SymBudget, Tol};
use sweep::test_support::prism_at;
use topo::{AtRestPolicy, BooleanResult};

/// A prism over corners with their arcs' bulges, from `z0`, `h` tall, finished.
fn prism<T: AtRestPolicy + Decide>(corners: &[(f64, f64, f64)], z0: f64, h: T) -> Arc<T::Finished> {
    let (k, tol) = (T::from_f64, Tol::witness());
    let corners = corners
        .iter()
        .map(|&(x, y, b)| (Point2::new(k(x), k(y)), k(b)));
    let body = prism_at(corners.collect(), k(z0), h, tol);
    let leaf = T::leaf(topo::Built::of(body), tol).expect("a leaf");
    topo::take::<T>(&Arc::new(leaf), tol).expect("a finished body")
}

/// A rod of four quarter walls about `(x, y)`.
fn rod((x, y): (f64, f64), r: f64) -> [(f64, f64, f64); 4] {
    let q = (core::f64::consts::PI / 8.0).tan();
    [(x + r, y, q), (x, y + r, q), (x - r, y, q), (x, y - r, q)]
}

/// What a certificate compares of a record, how many readings it leaves open,
/// and the result's faces, edges and vertices.
type Read = ((Vec<Verdict>, Vec<Mark>), usize, [usize; 3]);

/// A block united with a rod that touches its side, the rod `1 + v` tall; and a
/// rod less another that touches it, `0.5 + v` tall.
fn read<T: AtRestPolicy + Decide + Bounds>(v: T) -> [Read; 2] {
    let (k, tol) = (T::from_f64, Tol::witness());
    let block = [
        (0.5, 0.5, 0.0),
        (2.0, 0.5, 0.0),
        (2.0, 1.5, 0.0),
        (0.5, 1.5, 0.0),
    ];
    let block = prism::<T>(&block, 0.0, k(2.0));
    let beside = prism::<T>(&rod((1.0, 0.25), 0.25), 0.5, k(1.0) + v);
    let tall = prism::<T>(&rod((1.25, 1.75), 0.25), 0.0, k(1.5));
    let short = prism::<T>(&rod((1.25, 1.25), 0.25), 0.0, k(0.5) + v);
    [(&block, &beside, true), (&tall, &short, false)].map(|(a, b, unite)| {
        let (a, b): (&T::Finished, &T::Finished) = (a, b);
        let bracket = Bracket::open();
        let built = if unite {
            topo::union(a, b, tol)
        } else {
            topo::subtract(a, b, tol)
        };
        let record = bracket.finish();
        let Ok(BooleanResult::Body(out)) = built else {
            panic!("the two build: {:?}", built.err());
        };
        let body = &out.body;
        let cells = [
            body.faces().count(),
            body.edges().count(),
            body.vertices().count(),
        ];
        let open = record.escalations.len();
        ((record.verdicts, record.marks), open, cells)
    })
}

/// **Over a box of the height each builds what every member builds, on one
/// record, with nothing open.** Red where the edge's end and the line's end are
/// each read by its own bracket: the union parts from its members, and the
/// other is refused.
#[test]
fn a_touch_is_read_alike_where_a_height_is_boxed() {
    // A thousand times the tolerance, where that is the narrower: a margin
    // that is quadratic in the box stays inside the band.
    let half = (1e3 * Tol::witness().eps()).min(1e-6);
    let member = read(0.0);
    assert!(member.iter().all(|read| read.1 == 0), "nothing open");
    for v in [-half, half] {
        assert_eq!(read(v), member, "at {v:e}");
    }
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let (leaf, _) = with_session(budget, || {
        let v = ParamSymbol::new(test_utils::symbol_id("height"));
        let box_ = Interval::from_bounds(-half, half);
        read(Sym::param_over(v, box_, -half, half))
    });
    assert_eq!(leaf, member, "over the box");
}
