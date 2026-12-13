//! **What the read door costs**: drives of the documents its brief names,
//! timed, with the decisions of each by the path that settled them and,
//! with `READ_DOOR_REACH` set, the door's asks by the size of the
//! expression beneath them. An instrument, not a gate: it prints.
//!
//! `cargo nextest run -p editor-core read_door_cost --run-ignored all --no-capture`
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_tilted_cut_is_read_through_the_door_interval::tilted_cut;
use crate::fixture::{insert, len, step};
use crate::m10_3_driver_interval::uniform;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileDoc, ProfileProgram, UnitSym,
    VarName,
};
use geom_core::Tol;

/// A 2×2 plate with a round hole, extruded: the hole's radius, the
/// extrude's depth and the hole's centre `x`, each `± half`.
fn three_parameter_plate(half: f64) -> ProfileDoc {
    let mut doc = ProfileDoc::empty_derived("three-parameter-plate", Tol::witness());
    for (n, v) in [("hole_r", 0.25), ("depth", 0.5), ("hole_x", 1.0)] {
        doc = step(
            doc,
            DocEdit::DeclareVar {
                name: VarName::from_static(n),
                def: editor_core::VarDecl::Free(FreeVar::Continuous {
                    dim: Dimension::Length,
                    value: v,
                    display_unit: UnitSym::canonical_for(Dimension::Length),
                    distribution: Some(uniform(half)),
                }),
            },
        )
        .0;
    }
    let p = |n: &'static str| Formula::named(VarName::from_static(n), Dimension::Length);
    let (doc, prof) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon([(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)])
                    .expect("finite plate corners"),
                LoopProgram::Circle {
                    centre: [p("hole_x"), len(1.0)],
                    radius: p("hole_r"),
                },
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        Node::Extrude {
            profile: prof.into(),
            distance: p("depth"),
        },
    )
    .0
}

#[test]
#[ignore = "instrument: prints the read door's cost on its brief's documents"]
fn read_door_cost() {
    let docs: Vec<(String, ProfileDoc, usize)> = vec![
        ("cut ± 0.025".into(), tilted_cut(0.5, 0.025), 64),
        ("cut ± 0.05".into(), tilted_cut(0.5, 0.05), 64),
        ("plate3 ± 0.05".into(), three_parameter_plate(0.05), 256),
        ("plate3 ± 0.1".into(), three_parameter_plate(0.1), 256),
    ];
    geom_core::sym::read_tally::measure_reach(std::env::var_os("READ_DOOR_REACH").is_some());
    for (name, doc, max_leaves) in docs {
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let _ = tally();
        let t0 = std::time::Instant::now();
        let v = drive(
            &doc,
            &analyzed,
            &DriveConfig {
                max_leaves,
                ..DriveConfig::default()
            },
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .expect("the document's nominal builds");
        let secs = t0.elapsed().as_secs_f64();
        let r = v.receipt();
        let leaves = r.certified + r.refused;
        println!(
            "COST {name}: certified {} refused {} splits {} total {secs:.2} s, {:.1} ms a leaf",
            r.certified,
            r.refused,
            r.splits,
            1e3 * secs / leaves as f64
        );
        println!("COST {name}: {}", tally());
    }
}

/// The door's instrument since the last call: the decisions by path
/// (count, µs each), the door's methods and its asks by reach.
fn tally() -> String {
    let t = geom_core::sym::read_tally::take();
    let paths: Vec<String> = t
        .paths
        .iter()
        .map(|(p, (n, d))| {
            format!(
                "{p:?} {n} ({:.2} µs)",
                d.as_secs_f64() * 1e6 / (*n).max(1) as f64
            )
        })
        .collect();
    let reach: Vec<String> = t
        .reach
        .iter()
        .map(|(b, (n, w, d))| {
            format!(
                "<2^{b}: {n} asks, {w} walked, {:.2} µs",
                d.as_secs_f64() * 1e6 / (*n).max(1) as f64
            )
        })
        .collect();
    format!(
        "paths [{}]; door first-order {:?} form {:?} unsettled {:?}; zero-width {:?}; reach [{}]",
        paths.join(", "),
        t.first_order,
        t.form,
        t.declined,
        t.zero_width,
        reach.join("; ")
    )
}

/// Where the tilted cut's `f64` build changes its decisions between
/// offsets 0.399574 and 0.399576, bisected to the `f64`.
#[test]
#[ignore = "instrument: prints the tilted cut's real change"]
fn read_door_cut_change() {
    let key = |offset: f64| {
        let doc = tilted_cut(0.5 + offset, 0.4);
        editor_core::drive::certifying_vector(&doc, &crate::blocks::run(&doc)).key()
    };
    let witness = key(0.0);
    let (mut lo, mut hi) = (0.399_574, 0.399_576);
    assert_eq!(key(lo), witness);
    assert_ne!(key(hi), witness);
    while hi.next_down() > lo {
        let mid = 0.5 * (lo + hi);
        if mid <= lo || mid >= hi {
            break;
        }
        if key(mid) == witness {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    println!("CHANGE between {lo:?} and {hi:?}");
}

/// The retrying pad's drive at three leaves and 64 terms over scales of
/// `ε`: how many leaves and how many retried decisions.
#[test]
#[ignore = "instrument: prints the retrying pad's leaves by scale"]
fn read_door_retrying_scales() {
    let tol = Tol::witness();
    for scale in [3.0e3, 5.0e3, 7.0e3, 1.0e4, 1.2e4, 1.5e4, 2.0e4, 3.0e4] {
        let doc = crate::m10_8_r2_probes_interval::pad_first_leg_by_angle(scale * tol.eps(), tol).0;
        let mut config = DriveConfig {
            max_leaves: 3,
            ..DriveConfig::default()
        };
        // The node-store rows read the pad at 64 terms, where it retries.
        config.symbolic.max_terms = 64;
        let v = drive(
            &doc,
            &analyzed_box(&doc, &AnalysisPolicy::default()),
            &config,
            &editor_core::Stop::default(),
            tol,
        )
        .expect("the pad drives");
        println!(
            "SCALE {scale:e}: certified {} refused {} retried {}",
            v.certified().len(),
            v.refused().len(),
            v.decisions().retried
        );
    }
}

/// R2's filleted bracket's drive at eight leaves over scales of `ε`.
#[test]
#[ignore = "instrument: prints the bracket's leaves by scale"]
fn read_door_bracket_scales() {
    let tol = Tol::witness();
    for scale in [1.0e3, 2.0e3, 3.0e3, 1.0e4, 2.0e4, 3.0e4, 1.0e5, 3.0e5] {
        let doc = crate::m10_7_r2_probes_interval::bracket(scale * tol.eps(), tol).0;
        let v = drive(
            &doc,
            &analyzed_box(&doc, &AnalysisPolicy::default()),
            &DriveConfig {
                max_leaves: 8,
                ..DriveConfig::default()
            },
            &editor_core::Stop::default(),
            tol,
        )
        .expect("the bracket drives");
        println!(
            "BRACKET {scale:e}: certified {} refused {}",
            v.certified().len(),
            v.refused().len()
        );
    }
}

/// The corpus plate's `hole_r` seeds `[0, hi]`: what the level drive
/// certifies under `docm9_range`'s cap (depth 12, 26 leaves).
#[test]
#[ignore = "instrument: prints the level drive's reach on the plate's hole radius"]
fn read_door_plate_seeds() {
    use editor_core::range::{RangeField, RangeSeed, derive};
    let tol = Tol::witness();
    let doc = crate::corpus::plate_param::document().doc;
    let field = RangeField::Param(
        doc.var_named(crate::corpus::plate_param::HOLE_R)
            .expect("the fixture declares it"),
    );
    for hi in [
        32.0 * tol.eps(),
        1.0e-4,
        2.0e-4,
        5.0e-4,
        1.0e-3,
        3.0e-3,
        1.0e-2,
    ] {
        let stop = editor_core::Stop::default();
        let budget = editor_core::range::RangeBudget::new(12, 26);
        let mut search = editor_core::range::RangeSearch::new(
            &doc,
            &field,
            RangeSeed { lo: 0.0, hi },
            &budget,
            None,
            &stop,
            tol,
        )
        .expect("admitted");
        while search.answer().nothing_proven()
            && search.step(&stop) == editor_core::range::Step::Advanced
        {}
        println!(
            "SEARCH {hi:e}: {} replays, {:?}",
            search.steps(),
            search.answer().hi()
        );
        let derived = derive(&doc, &field, RangeSeed { lo: 0.0, hi }, tol).expect("admitted");
        let analyzed = analyzed_box(&derived.doc, &AnalysisPolicy::default());
        let v = drive(
            &derived.doc,
            &analyzed,
            &DriveConfig {
                max_depth: 12,
                max_leaves: 26,
                ..DriveConfig::default()
            },
            &editor_core::Stop::default(),
            tol,
        )
        .expect("the plate builds");
        println!(
            "SEED {hi:e}: certified {} refused {}",
            v.certified().len(),
            v.refused().len()
        );
    }
}

/// The tilted cut at ± 0.4: every refused leaf with its whole reason.
#[test]
#[ignore = "instrument: prints the ± 0.4 cut's refusals"]
fn read_door_cut_refusals() {
    let doc = tilted_cut(0.5, 0.4);
    let v = drive(
        &doc,
        &analyzed_box(&doc, &AnalysisPolicy::default()),
        &DriveConfig {
            max_leaves: 256,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the cut's nominal builds");
    for l in v.refused() {
        let span: Vec<(f64, f64)> = l.box_.varying().map(|(_, lo, hi)| (lo, hi)).collect();
        println!("REFUSED {span:?}: {:?}", l.reason);
    }
}
