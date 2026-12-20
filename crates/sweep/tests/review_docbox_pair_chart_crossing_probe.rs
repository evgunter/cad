//! Review probe (PR 9639): a body over a box whose plane faces touch or
//! cross for SOME member is never `Embedded`. A U-slot extruded by a unit
//! depth; the left arm's upper inner corner stands at `(a, 2)`, `a` over a
//! box (first attempt; profile validation refused every family). Now a
//! unit square slab whose depth crosses or touches zero at some member. Each family is asked at `Sym<Interval>` in both
//! loop orientations (the second runs every edge reversed); the outcome of
//! validation, tier 3 and the embedding question are printed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, Tol};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};

type Boxed = Sym<Interval>;

#[derive(Debug)]
enum Out {
    Profile(String),
    Extrude(String),
    Tier3(String),
    Asked(Embedding),
}

fn ask(lo: f64, hi: f64, reversed: bool, pose: usize) -> Out {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    geom_core::sym::with_session(budget, || {
        let k = |x: f64| Boxed::from_f64(x);
        let mut pts = vec![
            Point2::new(k(0.0), k(0.0)),
            Point2::new(k(1.0), k(0.0)),
            Point2::new(k(1.0), k(1.0)),
            Point2::new(k(0.0), k(1.0)),
        ];
        if reversed {
            pts.reverse();
        }
        let raw = RawLoop::new(pts.into_iter().map(|p| (p, Segment::Line)).collect::<Vec<_>>());
        let plane = match pose {
            0 => SketchPlane::<Boxed>::xy(),
            1 => SketchPlane::<Boxed>::yz(),
            _ => SketchPlane::<Boxed>::xy_at(geom_core::Point3::new(k(0.3), k(-0.2), k(0.7))),
        };
        let profile = match Profile::new(plane, vec![raw]).validate(tol) {
            Ok(p) => p,
            Err(e) => return Out::Profile(format!("{e:?}")),
        };
        let depth = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("review_slab_depth")),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        );
        let body = match extrude(
            &profile,
            Extrusion::Distance {
                depth,
                side: ExtrudeSide::Along,
            },
            tol,
        ) {
            Ok(b) => b.body.into_body(),
            Err(e) => return Out::Extrude(format!("{e:?}")),
        };
        let geometric = match topo::geometric(&body, tol) {
            Ok(g) => g,
            Err(e) => return Out::Tier3(format!("{e:?}")),
        };
        let faces = body.faces().map(|(k, _)| k).collect();
        let budgets = Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        };
        Out::Asked(embedded(&geometric, faces, band, budgets).verdict)
    })
    .0
}

#[test]
fn review_a_u_slot_crossing_for_some_member_is_never_embedded() {
    let eps = Tol::witness().eps();
    let families = [
        ("control, the author's slab", 0.9, 1.1, false),
        ("caps touch at the low extreme", 0.0, 0.2, true),
        ("inverted by 3 eps at the low extreme", -3.0 * eps, 0.2, true),
        ("inverted across the box", -0.1, 0.1, true),
        ("thinner than the band at the low extreme", 3.0 * eps, 0.2, false),
    ];
    let mut wrong = Vec::new();
    for (name, lo, hi, crosses) in families {
        for reversed in [false, true] {
            for pose in [0usize, 1, 2] {
                let out = ask(lo, hi, reversed, pose);
                println!("{name} [{lo}, {hi}] reversed={reversed} pose={pose}: {out:?}");
                if crosses && matches!(out, Out::Asked(Embedding::Embedded)) {
                    wrong.push(format!("{name} reversed={reversed} pose={pose}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "Embedded with a touching or crossing member: {wrong:?}");
}
