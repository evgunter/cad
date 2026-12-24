//! **A notched plate over a family wider than the band is embedded**: a `3 × 2`
//! plate with a V cut from its top edge, extruded at the symbolic box
//! scalar, the V's tip moving with the box, asked the embedding question
//! (`topo::clearance::embedded`). The V's walls turn with the tip, so each
//! wall's plane is held as wide as the family. Its faces are read whole, two to
//! an edge, off each other's planes (`topo`'s `injective::flat_walls_part`),
//! before any is cut; read in cells alone, the crossing proof is asked of paths
//! on which no halving brings the value down to the band, and the plate is
//! refused at its pairs.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, Tol};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};

type Boxed = Sym<Interval>;

/// The verdict on the plate with its tip at `(3 − t, 1)`, `t` over
/// `[lo, hi]`: a V whose tip runs toward the plate's right edge.
fn verdict((lo, hi): (f64, f64)) -> Embedding {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    geom_core::sym::with_session(budget, || {
        let c = Boxed::from_f64;
        let t = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("notched_plate_family_tip")),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        );
        let at = |x: f64, y: f64| Point2::new(c(x), c(y));
        let outline = RawLoop::new([
            (at(0.0, 0.0), Segment::Line),
            (at(3.0, 0.0), Segment::Line),
            (at(3.0, 2.0), Segment::Line),
            (at(2.0, 2.0), Segment::Line),
            (Point2::new(c(3.0) - t, c(1.0)), Segment::Line),
            (at(1.0, 2.0), Segment::Line),
            (at(0.0, 2.0), Segment::Line),
        ]);
        let profile = Profile::new(SketchPlane::<Boxed>::xy(), vec![outline])
            .validate(tol)
            .expect("the notched outline validates");
        let body = extrude(
            &profile,
            Extrusion::Distance {
                depth: c(1.0),
                side: ExtrudeSide::Along,
            },
            tol,
        )
        .expect("the plate extrudes over the box")
        .body
        .into_body();
        let geometric = topo::geometric(&body, tol).expect("tier 3 passes the plate");
        let faces = body.faces().map(|(k, _)| k).collect();
        let budgets = Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        };
        embedded(&geometric, faces, band, budgets).verdict
    })
    .0
}

/// This process's resident memory in bytes, where `/proc` tells it.
fn resident() -> Option<usize> {
    let pages = std::fs::read_to_string("/proc/self/statm").ok()?;
    Some(pages.split_whitespace().nth(1)?.parse::<usize>().ok()? * 4096)
}

/// What `ask` answers, on a thread of its own, watched: past `most` more
/// bytes than the process held, this fails while `ask` is still running.
/// Where `/proc` does not tell the memory, nothing is watched.
fn within<R: Send + 'static>(most: usize, ask: impl FnOnce() -> R + Send + 'static) -> R {
    let before = resident().unwrap_or(0);
    let asked = std::thread::spawn(ask);
    while !asked.is_finished() {
        let grown = resident().unwrap_or(0).saturating_sub(before);
        assert!(
            grown <= most,
            "the question grew by {grown} bytes, past {most}"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    asked.join().expect("the question ends")
}

/// **Embedded, over a tenth**: every member's outline is a simple polygon, the
/// tip 0.45 or more short of the plate's edge. Asked under the watch on the
/// memory, at 1 GB.
///
/// It no longer reaches the crossing proof's search: each pair across an edge
/// is certified whole, and the proof is asked only of pairs that
/// are not. The search is held by `topo`'s `crossing_search_rows`, which ask it
/// directly: `a_family_wider_than_the_band_ends_in_a_few_pieces` on values a
/// tenth wide, and `a_notched_plate_over_a_family_ends_at_its_verdict` on this
/// outline over a hundredth.
#[test]
fn a_notched_plate_over_a_tenth_is_embedded() {
    let got = within(1 << 30, || verdict((0.45, 0.55)));
    assert_eq!(got, Embedding::Embedded);
}
