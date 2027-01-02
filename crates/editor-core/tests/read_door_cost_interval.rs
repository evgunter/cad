//! **What the read door costs**: drives of the documents its brief names,
//! timed, leaves and splits. An instrument, not a gate: it prints. The
//! door's cost is guarded in counts by `geom-core`'s
//! `sym::read::tests::the_door_walks_each_node_once_a_leaf`.
//!
//! `cargo nextest run -p editor-core read_door_cost --run-ignored all --no-capture`
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_tilted_cut_is_read_through_the_door_interval::tilted_cut;
use crate::fixture::{insert, len, step};
use crate::m10_3_driver_interval::uniform;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Dimension, DocEdit, Formula, FreeVar, LoopEntry, LoopProgram, Node, ProfileDoc, ProfileProgram,
    UnitSym, VarName,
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
                    .expect("finite plate corners")
                    .into(),
                LoopProgram::Circle {
                    centre: [p("hole_x"), len(1.0)].into(),
                    radius: p("hole_r"),
                }
                .into(),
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
            slide: editor_core::straight(),
        },
    )
    .0
}

/// The brief's four drives, timed, the read door shut where
/// `READ_DOOR_SHUT` is set ([`door_dials`]).
#[test]
#[ignore = "instrument: prints the read door's cost on its brief's documents"]
fn read_door_cost() {
    let docs: Vec<(String, ProfileDoc, usize)> = vec![
        ("cut ± 0.025".into(), tilted_cut(0.5, 0.025), 64),
        ("cut ± 0.05".into(), tilted_cut(0.5, 0.05), 64),
        ("plate3 ± 0.05".into(), three_parameter_plate(0.05), 256),
        ("plate3 ± 0.1".into(), three_parameter_plate(0.1), 256),
    ];
    for (name, doc, max_leaves) in docs {
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let t0 = std::time::Instant::now();
        let v = drive(
            &doc,
            &analyzed,
            &DriveConfig {
                max_leaves,
                symbolic: door_dials(editor_core::drive::SymbolicDials::default()),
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
    }
}

/// A plate of `holes` round holes in a row of unit cells, extruded, each
/// hole's radius and centre a parameter of its own and the depth one more,
/// each `± half`: `3 · holes + 1` moving parameters. `chained`, a hole's
/// `x` is the one before it's and its own parameter more, so the last
/// hole's reaches every hole's.
fn many_parameter_plate(holes: usize, half: f64, chained: bool) -> ProfileDoc {
    let mut doc = ProfileDoc::empty_derived("many-parameter-plate", Tol::witness());
    let name = |n: &str, i: usize| VarName::new(format!("{n}_{i}")).expect("a legal name");
    let mut declare = |n: VarName, value: f64| {
        doc = step(
            std::mem::replace(&mut doc, ProfileDoc::empty_derived("taken", Tol::witness())),
            DocEdit::DeclareVar {
                name: n,
                def: editor_core::VarDecl::Free(FreeVar::Continuous {
                    dim: Dimension::Length,
                    value,
                    display_unit: UnitSym::canonical_for(Dimension::Length),
                    distribution: Some(uniform(half)),
                }),
            },
        )
        .0;
    };
    declare(name("depth", 0), 0.5);
    for i in 0..holes {
        declare(name("r", i), 0.25);
        let at = f64::from(u32::try_from(i).unwrap()) + 0.5;
        declare(name("x", i), if chained && i > 0 { 1.0 } else { at });
        declare(name("y", i), 0.5);
    }
    let p = |n: &str, i: usize| Formula::named(name(n, i), Dimension::Length);
    let x = |i: usize| {
        let from = if chained { 0 } else { i };
        (from..i).rev().fold(p("x", i), |sum, j| {
            Formula::add(sum, p("x", j)).expect("two lengths")
        })
    };
    let w = f64::from(u32::try_from(holes).unwrap());
    let mut loops = vec![
        LoopProgram::polygon([(0.0, 0.0), (w, 0.0), (w, 1.0), (0.0, 1.0)])
            .expect("finite plate corners"),
    ];
    loops.extend((0..holes).map(|i| LoopProgram::Circle {
        centre: [x(i), p("y", i)].into(),
        radius: p("r", i),
    }));
    let (doc, prof) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: loops.into_iter().map(LoopEntry::Drawn).collect(),
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        Node::Extrude {
            profile: prof.into(),
            distance: p("depth", 0),
            slide: editor_core::straight(),
        },
    )
    .0
}

/// **The door's cost against the number of moving parameters**: the
/// plate with 4, 16 and 64 of them, each hole on its own three and then
/// chained, one leaf each, timed, with the door's asks and walked nodes in
/// one evaluation over it.
///
/// Walked nodes, unchained: 6,513, 22,067 and 83,987 where every read of a
/// moving value's ends asks the door, 3,308, 13,572 and 54,628 where a sign
/// alone does; chained, 22,079 and 84,367 against 13,584 and 55,008. The
/// asks are signs and are as many either way (12, 60, 252).
#[test]
#[ignore = "instrument: prints the drive's time by moving parameters"]
fn read_door_many_parameters() {
    for (holes, chained) in [
        (1_usize, false),
        (5, false),
        (21, false),
        (5, true),
        (21, true),
    ] {
        let doc = many_parameter_plate(holes, 1.0e-3, chained);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let n = 3 * holes + 1;
        let opts = editor_core::EvalOptions {
            param_box: Some(std::sync::Arc::new(editor_core::analysis::ParamBox::of(
                &analyzed,
            ))),
            ..editor_core::EvalOptions::default()
        };
        let dials = editor_core::drive::SymbolicDials::default();
        let budget = geom_core::SymBudget {
            max_terms: dials.max_terms,
            max_degree: dials.max_degree,
        };
        let counts = geom_core::sym::with_session(budget, || {
            let _: editor_core::Evaluation<geom_core::Sym<geom_core::Interval>> =
                editor_core::test_support::evaluate(
                    &doc,
                    None,
                    &editor_core::CancelToken::new(),
                    &opts,
                    Tol::witness(),
                );
            geom_core::sym::read_counts().expect("inside a session")
        })
        .0;
        println!("PARAMS {n}, chained {chained}: one evaluation over the leaf: {counts:?}");
        for run in 0..3 {
            let t0 = std::time::Instant::now();
            let v = drive(
                &doc,
                &analyzed,
                &DriveConfig {
                    max_leaves: 1,
                    symbolic: door_dials(editor_core::drive::SymbolicDials::default()),
                    ..DriveConfig::default()
                },
                &editor_core::Stop::default(),
                Tol::witness(),
            )
            .expect("the document's nominal builds");
            println!(
                "PARAMS {n}, chained {chained}: run {run}: certified {} refused {} in {:.3} s",
                v.certified().len(),
                v.refused().len(),
                t0.elapsed().as_secs_f64()
            );
        }
    }
}

/// Where the tilted cut's `f64` build changes its decisions between
/// offsets 0.399574 and 0.399576, bisected to the `f64`.
#[test]
#[ignore = "instrument: prints the tilted cut's real change"]
fn read_door_cut_change() {
    let key = |offset: f64| {
        let doc = tilted_cut(0.5 + offset, 0.4);
        editor_core::drive::certifying_vector(&doc, &crate::blocks::run(&doc))
            .expect("the evaluation is of the document")
            .key()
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

/// **What each document certifies, and what it refuses by reason**: the
/// tilted cut at five widths and the three-parameter plate at two, at
/// 256 leaves. The table main is read against.
#[test]
#[ignore = "instrument: prints each document's leaves by reason"]
fn read_door_certified_mass() {
    let mut docs: Vec<(String, ProfileDoc)> = [0.025, 0.05, 0.1, 0.2, 0.4]
        .iter()
        .map(|&h| (format!("cut ± {h}"), tilted_cut(0.5, h)))
        .collect();
    docs.push(("plate3 ± 0.05".into(), three_parameter_plate(0.05)));
    docs.push(("plate3 ± 0.1".into(), three_parameter_plate(0.1)));
    let only = std::env::var("READ_DOOR_MASS_ONLY").ok();
    for (name, doc) in docs {
        if only.as_deref().is_some_and(|o| o != name) {
            continue;
        }
        println!("MASS {name}: driving");
        let v = drive(
            &doc,
            &analyzed_box(&doc, &AnalysisPolicy::default()),
            &DriveConfig {
                max_leaves: 256,
                symbolic: door_dials(editor_core::drive::SymbolicDials::default()),
                ..DriveConfig::default()
            },
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .expect("the document's nominal builds");
        let mut by = std::collections::BTreeMap::<String, (usize, f64)>::new();
        for l in v.refused() {
            let reason = format!("{:?}", l.reason);
            let class = reason
                .split(|c: char| !c.is_alphanumeric())
                .next()
                .unwrap_or("")
                .to_owned();
            let width: f64 = l.box_.varying().map(|(_, lo, hi)| hi - lo).product();
            let e = by.entry(class).or_default();
            e.0 += 1;
            e.1 += width;
        }
        let certified: f64 = v
            .certified()
            .iter()
            .map(|l| l.box_.varying().map(|(_, lo, hi)| hi - lo).product::<f64>())
            .sum();
        println!(
            "MASS {name}: certified {} (measure {certified:.6}); refused {:?}",
            v.certified().len(),
            by
        );
    }
}

/// R2's filleted bracket at `1e-3`, a zero-term budget, 512 leaves
/// (`m10_7_r2_probes_interval`'s zero-budget row's document): every leaf
/// is refused at the budget with the door open or shut, and the door
/// decides about 400 margins a leaf on the way.
#[test]
#[ignore = "instrument: prints the zero-budget bracket's drive time"]
fn read_door_zero_budget_bracket() {
    let tol = Tol::witness();
    let doc = crate::m10_7_r2_probes_interval::bracket(1.0e-3, tol).0;
    let dials = door_dials(editor_core::drive::SymbolicDials {
        max_terms: 0,
        max_degree: 0,
        ..editor_core::drive::SymbolicDials::default()
    });
    let t0 = std::time::Instant::now();
    let v = drive(
        &doc,
        &analyzed_box(&doc, &AnalysisPolicy::default()),
        &DriveConfig {
            symbolic: dials,
            max_leaves: 512,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        tol,
    )
    .expect("drives");
    println!(
        "COST zero-budget bracket: certified {} refused {} in {:.2} s",
        v.certified().len(),
        v.refused().len(),
        t0.elapsed().as_secs_f64()
    );
}

/// The dials with the read door shut where `READ_DOOR_SHUT` is set, so
/// an instrument reads the head with the door open and shut alike. Read
/// by `read_door_cost`, `read_door_certified_mass` and
/// `read_door_zero_budget_bracket`; the scale and seed instruments
/// drive at the shipped dials whatever it says.
fn door_dials(mut dials: editor_core::drive::SymbolicDials) -> editor_core::drive::SymbolicDials {
    if std::env::var_os("READ_DOOR_SHUT").is_some() {
        dials.rules.read_door = false;
    }
    dials
}
