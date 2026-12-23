//! Review probes of PR 9639 (the pair chart): prisms over a box whose
//! plane faces touch or cross at SOME member of the family. None may read
//! `Embedded`. The profile is a plate `[0, 3] × [0, 2]` with a V notch cut
//! from its top edge; the notch's tip moves over the box.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, Tol};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};

type Boxed = Sym<Interval>;

#[derive(Clone, Copy, Debug)]
enum Tip {
    /// `(1.5, t)`: the tip comes down on the base edge's middle.
    Down,
    /// `(3 − t, t)`: the tip runs into the plate's corner `(3, 0)`.
    Corner,
    /// `(3 − t, 1)`: the tip runs into the right edge's middle.
    Right,
}

fn budget() -> SymBudget {
    SymBudget {
        max_terms: 64,
        max_degree: 8,
    }
}

/// What the pipeline says of the notched plate whose tip's `t` is over
/// `[lo, hi]`: the stage that refused it, or the embedding verdict.
fn verdict(tip: Tip, lo: f64, hi: f64, pairs: usize) -> String {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    geom_core::sym::with_session(budget(), || {
        let c = Boxed::from_f64;
        let t = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("review_notch_tip")),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        );
        let at = |x: f64, y: f64| Point2::new(c(x), c(y));
        let tip_at = match tip {
            Tip::Down => Point2::new(c(1.5), t),
            Tip::Corner => Point2::new(c(3.0) - t, t),
            Tip::Right => Point2::new(c(3.0) - t, c(1.0)),
        };
        let outline = RawLoop::new([
            (at(0.0, 0.0), Segment::Line),
            (at(3.0, 0.0), Segment::Line),
            (at(3.0, 2.0), Segment::Line),
            (at(2.0, 2.0), Segment::Line),
            (tip_at, Segment::Line),
            (at(1.0, 2.0), Segment::Line),
            (at(0.0, 2.0), Segment::Line),
        ]);
        let profile = match Profile::new(SketchPlane::<Boxed>::xy(), vec![outline]).validate(tol) {
            Ok(p) => p,
            Err(e) => return format!("profile refused: {e:?}").chars().take(160).collect(),
        };
        let body = match extrude(
            &profile,
            Extrusion::Distance {
                depth: c(1.0),
                side: ExtrudeSide::Along,
            },
            tol,
        ) {
            Ok(b) => b.body.into_body(),
            Err(e) => return format!("extrude refused: {e:?}").chars().take(160).collect(),
        };
        let geometric = match topo::geometric(&body, tol) {
            Ok(g) => g,
            Err(e) => return format!("tier 3 refused: {e:?}").chars().take(160).collect(),
        };
        let faces = body.faces().map(|(k, _)| k).collect();
        let budgets = Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: pairs,
        };
        match embedded(&geometric, faces, band, budgets).verdict {
            Embedding::Embedded => "EMBEDDED".to_string(),
            other => format!("{other:?}").chars().take(160).collect(),
        }
    })
    .0
}

/// The families: each holds a member whose tip touches (`t = 0`), stands
/// inside the band (`t` a few ε), or has passed through (`t < 0`).
#[test]
fn review_a_notch_that_touches_at_some_member_is_never_embedded() {
    let mut wrong = Vec::new();
    for tip in [Tip::Down, Tip::Corner, Tip::Right] {
        for (lo, hi) in [
            (0.0, 0.2),
            (3e-9, 0.2),
            (-0.1, 0.1),
            (-1e-3, 0.2),
            (0.0, 1e-3),
            (-2e-9, 0.05),
        ] {
            let start = std::time::Instant::now();
            let got = verdict(tip, lo, hi, 16_384);
            println!("{tip:?} t in [{lo}, {hi}]: {got}  ({:.1?})", start.elapsed());
            if got == "EMBEDDED" {
                wrong.push((tip, lo, hi));
            }
        }
    }
    assert!(wrong.is_empty(), "Embedded over a family with a touching member: {wrong:?}");
}

/// The controls: the tip clear of everything at every member. Printed,
/// not asserted: what the pair chart certifies of a moving corner.
#[test]
fn review_a_notch_clear_at_every_member_is_reported() {
    for tip in [Tip::Down, Tip::Corner, Tip::Right] {
        for (lo, hi) in [(0.5, 0.5 + 1e-3)] {
            let start = std::time::Instant::now();
            let got = verdict(tip, lo, hi, 65_536);
            println!("control {tip:?} t in [{lo}, {hi}]: {got}  ({:.1?})", start.elapsed());
        }
    }
}

/// The slab whose depth reaches the band, or zero, at one end of the box.
#[test]
fn review_a_slab_whose_depth_reaches_the_band_is_never_embedded() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut wrong = Vec::new();
    for (lo, hi) in [(5e-9, 0.2), (2e-9, 1e-3), (0.0, 0.2), (-0.1, 0.1)] {
        let got = geom_core::sym::with_session(budget(), || {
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
                ParamSymbol::new(test_utils::symbol_id("review_thin_slab_depth")),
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
                Err(e) => return format!("extrude refused: {e:?}").chars().take(160).collect(),
            };
            let geometric = match topo::geometric(&body, tol) {
                Ok(g) => g,
                Err(e) => return format!("tier 3 refused: {e:?}").chars().take(160).collect::<String>(),
            };
            let faces = body.faces().map(|(k, _)| k).collect();
            let budgets = Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 16_384,
            };
            match embedded(&geometric, faces, band, budgets).verdict {
                Embedding::Embedded => "EMBEDDED".to_string(),
                other => format!("{other:?}").chars().take(160).collect(),
            }
        })
        .0;
        println!("slab depth in [{lo}, {hi}]: {got}");
        if got == "EMBEDDED" {
            wrong.push((lo, hi));
        }
    }
    assert!(wrong.is_empty(), "Embedded over a slab family with a flat member: {wrong:?}");
}

#[test]
fn csearch_env() {
    let g = |k: &str| std::env::var(k).unwrap();
    let tip = match g("TIP").as_str() { "Down" => Tip::Down, "Corner" => Tip::Corner, _ => Tip::Right };
    let (lo, hi): (f64, f64) = (g("LO").parse().unwrap(), g("HI").parse().unwrap());
    let start = std::time::Instant::now();
    println!("ASK {tip:?} [{lo}, {hi}]: {} ({:.1?})", verdict(tip, lo, hi, 65_536), start.elapsed());
}
