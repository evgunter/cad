//! **A slab whose depth is the box is embedded**: the unit square
//! extruded by a depth over `[1 − h, 1 + h]` at the symbolic box scalar,
//! asked the embedding question (`topo::clearance::embedded`). Each wall's
//! edge along the depth has one end at the depth and the wall's plane its
//! origin between, so a chart coordinate read off the two lifted
//! separately carries the box twice; read at the pair, once
//! (`injective::Rim::pair_chart`). The document box's slab
//! (`editor-core`'s `a_taken_slab_over_a_box_is_never_refused_as_a_flip`)
//! spent the pair budget at the walls' corners while it was read twice.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, Tol};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};

type Boxed = Sym<Interval>;

/// The verdict on the slab extruded by a depth over `[lo, hi]`.
fn verdict(lo: f64, hi: f64) -> Embedding {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    geom_core::sym::with_session(budget, || {
        let at = |x: f64, y: f64| Point2::new(Boxed::from_f64(x), Boxed::from_f64(y));
        let square = RawLoop::new([
            (at(0.0, 0.0), Segment::Line),
            (at(1.0, 0.0), Segment::Line),
            (at(1.0, 1.0), Segment::Line),
            (at(0.0, 1.0), Segment::Line),
        ]);
        let profile = Profile::new(SketchPlane::<Boxed>::xy(), vec![square])
            .validate(tol)
            .expect("the square validates");
        let depth = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("embedded_slab_depth")),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        );
        let body = extrude(
            &profile,
            Extrusion::Distance {
                depth,
                side: ExtrudeSide::Along,
            },
            tol,
        )
        .expect("the slab extrudes over the box")
        .body
        .into_body();
        let geometric = topo::geometric(&body, tol).expect("tier 3 passes the slab");
        let faces = body.faces().map(|(k, _)| k).collect();
        let budgets = Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
            max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
            max_vertex_alone_depth: topo::clearance::DEFAULT_MAX_VERTEX_ALONE_DEPTH,
        };
        embedded(&geometric, faces, band, budgets).verdict
    })
    .0
}

/// **Embedded over every box up to `± 0.1`.** Red at `± 0.1` if a wall's
/// moving end is read twice over the box: a cell along the shared edge is
/// then never placed inside it, and the walls' corners spend the pair
/// budget.
#[test]
fn a_slab_whose_depth_is_the_box_is_embedded() {
    for half in [1e-3, 0.05, 0.1] {
        let got = verdict(1.0 - half, 1.0 + half);
        assert_eq!(got, Embedding::Embedded, "± {half}");
    }
}
