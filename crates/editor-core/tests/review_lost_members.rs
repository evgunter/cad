//! **Every member of a certified leaf builds the witness's body**: drawn
//! Booleans of prisms and rods on a lattice, one corner coordinate moved by
//! the box, so that touches come and go inside it. Each leaf that the real
//! drive certifies is rebuilt at `f64` at members across it, those where the
//! moved coordinate meets the lattice among them, and each member's cells,
//! surface records, contacts and names are the witness's.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::digest::{IdFree, name_shapes};
use crate::fixture::{insert, len, slid, step};
use crate::m10_3_driver_interval::uniform;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, RefusalReason, certifying_vector, drive};
use editor_core::{
    Bodies, BodyRead, BooleanValue, Dimension, DocEdit, Evaluation, Formula, FreeVar, LoopProgram,
    Node, Operand, ProfileDoc, ProfileProgram, RecipeNodeId, UnitSym, ValuePayload, VarName,
};
use geom_core::Tol;

struct Draws(u64);
impl Draws {
    fn n(&mut self, k: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) % k
    }
    fn of<T: Copy>(&mut self, of: &[T]) -> T {
        of[usize::try_from(self.n(of.len() as u64)).unwrap()]
    }
}

#[derive(Clone, Debug)]
enum Section {
    /// Corners, and whether the variable is added to each one's x.
    Poly(Vec<(f64, f64, bool)>),
    Round(f64, f64, f64),
}

#[derive(Clone, Debug)]
struct Drawn {
    /// Each member's section, height and base.
    members: Vec<(Section, f64, f64)>,
    op: u64,
    at: f64,
    half: f64,
}

fn section(r: &mut Draws, moves: bool) -> Section {
    let g = [0.0, 1.0, 2.0, 3.0];
    let (x, y) = (r.of(&g), r.of(&g));
    let (w, h) = (r.of(&[0.5, 1.0, 2.0]), r.of(&[0.5, 1.0, 2.0]));
    let whole = r.n(2) == 0;
    match r.n(4) {
        0 if !moves => Section::Round(x, y, r.of(&[0.5, 1.0])),
        0 | 1 => Section::Poly(vec![
            (x, y, moves),
            (x + w, y, moves && whole),
            (x + w, y + h, moves && whole),
        ]),
        _ => Section::Poly(vec![
            (x, y, moves && whole),
            (x + w, y, moves),
            (x + w, y + h, moves),
            (x, y + h, moves && whole),
        ]),
    }
}

fn drawn(r: &mut Draws) -> Drawn {
    let n = if r.n(2) == 0 { 2 } else { 3 };
    let members = (0..n)
        .map(|m| {
            (
                section(r, m == 1),
                r.of(&[1.0, 1.0, 2.0]),
                r.of(&[0.0, 0.0, 0.5, 1.0]),
            )
        })
        .collect();
    let half = r.of(&[1e-3, 0.02, 0.11, 0.3]);
    let at = r.of(&[
        0.0,
        0.5 * half,
        0.9 * half,
        -0.9 * half,
        1.5 * half,
        -1.5 * half,
    ]);
    Drawn {
        members,
        op: r.n(3),
        at,
        half,
    }
}

fn document(d: &Drawn, at: f64) -> (ProfileDoc, RecipeNodeId) {
    let name = || VarName::from_static("t");
    let (mut doc, _) = step(
        ProfileDoc::empty_derived("review-10503", Tol::witness()),
        DocEdit::DeclareVar {
            name: name(),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: at,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(uniform(d.half)),
            }),
        },
    );
    let t = || Formula::named(name(), Dimension::Length);
    let mut nodes: Vec<RecipeNodeId> = Vec::new();
    for (section, h, z) in &d.members {
        let loops = vec![match section {
            Section::Round(x, y, r) => LoopProgram::circle(*x, *y, *r).unwrap(),
            Section::Poly(p) => LoopProgram::polygon_expr(p.iter().map(|&(x, y, moves)| {
                let x = if moves {
                    Formula::add(len(x), t()).unwrap()
                } else {
                    len(x)
                };
                [x, len(y)]
            })),
        }];
        let loops = loops.into_iter().map(Into::into).collect();
        let ids = Vec::new();
        let profile = Node::Profile(ProfileProgram {
            loops,
            ids,
            on: None,
        });
        let (next, p) = insert(doc, profile);
        let (next, body) = insert(
            next,
            Node::Extrude {
                profile: p.into(),
                distance: len(*h),
                slide: editor_core::straight(),
            },
        );
        doc = next;
        let placed = match nodes.first() {
            None => body,
            Some(&first) => {
                let (next, placed) = slid(doc, first, body, [0.0, 0.0, *z]);
                doc = next;
                placed
            }
        };
        nodes.push(placed);
    }
    let read = |n: &RecipeNodeId| BodyRead::plain(Operand::Node(*n));
    let all = || Bodies::spelled(nodes.iter().map(read).collect());
    let node = match d.op {
        0 => Node::Union { members: all() },
        1 => Node::Subtract {
            from: read(&nodes[0]),
            tool: Bodies::spelled(nodes[1..].iter().map(read).collect()),
        },
        _ => Node::Intersect { members: all() },
    };
    insert(doc, node)
}

/// The result's cells, records, contacts and names, with no coordinate.
fn built(ev: &Evaluation<f64>, id: RecipeNodeId) -> String {
    let Some(value) = ev.value(id) else {
        return "no value".into();
    };
    let ValuePayload::Boolean(BooleanValue::Body { body, kind }) = &value.payload else {
        return "empty".into();
    };
    let body = body.body();
    let mut records = Vec::new();
    let faces: Vec<String> = body
        .faces()
        .map(|(_, f)| {
            let at = records.iter().position(|s| *s == f.surface);
            let at = at.unwrap_or_else(|| {
                records.push(f.surface);
                records.len() - 1
            });
            let around = body.loop_vertices(f.outer).map_or(0, |l| l.len());
            format!("{at}:{}:{around}", f.rings.len())
        })
        .collect();
    format!(
        "{kind:?} {faces:?} e{} v{} s{} c{} {:?}",
        body.edges().count(),
        body.vertices().count(),
        body.solids().count(),
        format!("{:?}", value.contacts())
            .matches("Coincidence")
            .count(),
        name_shapes(ev, &IdFree::of(ev), id)
    )
}

fn read(d: &Drawn) -> (String, Vec<String>) {
    let (doc, node) = document(d, d.at);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let mut config = DriveConfig {
        max_leaves: std::env::var("REVIEW_LEAVES").map_or(6, |v| v.parse().unwrap()),
        ..DriveConfig::default()
    };
    config.symbolic.rules.read_door = true;
    let Ok(v) = drive(
        &doc,
        &analyzed,
        &config,
        &editor_core::Stop::default(),
        Tol::witness(),
    ) else {
        return ("nominal refuses".into(), Vec::new());
    };
    let mut why: Vec<String> = v
        .refused()
        .iter()
        .map(|l| {
            let text = format!("{:?}", l.reason);
            match &l.reason {
                RefusalReason::Budget { .. } => "budget".into(),
                RefusalReason::Parted { .. } => text.chars().take(200).collect(),
                _ => text.split([' ', '{', '(']).next().unwrap().to_owned(),
            }
        })
        .collect();
    why.sort();
    why.dedup();
    let ev = crate::blocks::run(&doc);
    if std::env::var_os("REVIEW_PARTED").is_some() {
        for l in v.refused() {
            if let RefusalReason::Parted { node, .. } = &l.reason {
                println!(
                    "PARTED over {:?}",
                    l.box_.varying().map(|(_, lo, hi)| (lo, hi)).next()
                );
                parted(&doc, &l.box_, &ev, *node);
            }
        }
    }
    let witness = built(&ev, node);
    let key = v.witness_vector().key();
    let mut wrong = Vec::new();
    for l in v.certified() {
        let (lo, hi) = l.box_.varying().map(|(_, lo, hi)| (lo, hi)).next().unwrap();
        let mut members: Vec<f64> = [0.0, 1.0, 0.5, 0.31, 0.77]
            .iter()
            .map(|f| lo + f * (hi - lo))
            .collect();
        // Where the moved coordinate is on the lattice, and just off it.
        for to in [0.0, 1e-10, -1e-10, 1e-6, -1e-6] {
            if (lo..=hi).contains(&(to - d.at)) {
                members.push(to - d.at);
            }
        }
        for by in members {
            let (doc, node) = document(d, d.at + by);
            let ev = crate::blocks::run(&doc);
            if built(&ev, node) != witness {
                wrong.push(format!("BODY at {by:e} of [{lo:e}, {hi:e}]"));
            }
            if certifying_vector(&doc, &ev).unwrap().key() != key {
                wrong.push(format!("RECORD at {by:e} of [{lo:e}, {hi:e}]"));
            }
        }
    }
    (format!("{} certified, {why:?}", v.certified().len()), wrong)
}

/// `REVIEW_SEED`, `REVIEW_FROM` and `REVIEW_DRAWS` pick the draws. Red at
/// 95f4a40c05 at `REVIEW_SEED=13 REVIEW_FROM=14 REVIEW_DRAWS=1`; 6 of the
/// default's take a minute at opt 0.
#[test]
#[ignore = "slow: drives each drawn document and rebuilds its members"]
fn every_member_of_a_certified_leaf_builds_the_witnesss_body() {
    let env = |k: &str, or: u64| std::env::var(k).map_or(or, |v| v.parse().unwrap());
    let (seed, draws) = (env("REVIEW_SEED", 1), env("REVIEW_DRAWS", 6));
    let from_draw = env("REVIEW_FROM", 0);
    let mut bad = Vec::new();
    for i in from_draw..from_draw + draws {
        let mut r = Draws((seed * 1_000_003 + i).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..8 {
            let _ = r.n(2);
        }
        let d = drawn(&mut r);
        let from = std::time::Instant::now();
        let read = std::panic::catch_unwind(|| read(&d));
        let (says, wrong) = read.unwrap_or_else(|_| ("PANIC".into(), Vec::new()));
        println!(
            "DRAW {seed} {i} | {says} | wrong {wrong:?} | {:?} | {d:?}",
            from.elapsed()
        );
        if !wrong.is_empty() {
            bad.push(format!("{i}: {wrong:?} {d:?}"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// What a document builds at `f64`: its digest and each failure's words,
/// without the record that a node's error carries.
fn speaks(doc: &ProfileDoc) -> String {
    let ev = crate::blocks::run(doc);
    let failed: Vec<String> = ev
        .stands()
        .filter_map(|(id, stand)| match stand {
            Err(editor_core::NodeStanding::Failed { .. }) => Some(format!(
                "{id:?} {:?}",
                ev.node_error(id).map(|e| e.kind.clone())
            )),
            _ => None,
        })
        .collect();
    let digest = crate::fixture::digest::digest(&ev);
    format!("{digest:016x} {failed:?}")
}

/// An instrument, to be run on two trees and compared: every corpus
/// document and the drawn ones, at `f64`.
#[test]
#[ignore = "an instrument: prints what each document builds"]
fn what_each_document_builds() {
    let env = |k: &str, or: u64| std::env::var(k).map_or(or, |v| v.parse().unwrap());
    if env("REVIEW_CORPUS", 1) == 1 {
        for d in crate::corpus::documents() {
            println!("CORPUS {} {}", d.name, speaks(&d.doc));
        }
    }
    let (seed, draws) = (env("REVIEW_SEED", 1), env("REVIEW_DRAWS", 6));
    for i in 0..draws {
        let mut r = Draws((seed * 1_000_003 + i).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..8 {
            let _ = r.n(2);
        }
        let d = drawn(&mut r);
        println!("BUILT {seed} {i} {}", speaks(&document(&d, d.at).0));
    }
}

/// Prints both records of `node` about their first difference.
fn parted(
    doc: &ProfileDoc,
    leaf: &editor_core::analysis::ParamBox,
    witness: &Evaluation<f64>,
    node: RecipeNodeId,
) {
    use geom_core::k_stats::{Mark, Verdict};
    let walk = |verdicts: &[Verdict], marks: &[Mark]| -> Vec<String> {
        let mut out = Vec::new();
        let mut marks = marks.iter().peekable();
        for (k, v) in verdicts.iter().enumerate() {
            while let Some(m) = marks.next_if(|m| m.before <= k) {
                out.push(format!("  mark {} {:?}", m.site.name, m.item));
            }
            out.push(format!("{} {:?} {:?}", v.predicate, v.sign, v.role));
        }
        out.extend(marks.map(|m| format!("  mark {} {:?}", m.site.name, m.item)));
        out
    };
    let opts = editor_core::EvalOptions {
        param_box: Some(std::sync::Arc::new(leaf.clone())),
        ..editor_core::EvalOptions::default()
    };
    let mut dials = editor_core::drive::SymbolicDials::default();
    dials.rules.read_door = true;
    let over = geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, || {
        let ev: Evaluation<geom_core::Sym<geom_core::Interval>> = editor_core::evaluate(
            doc,
            None,
            &editor_core::CancelToken::new(),
            &opts,
            Tol::witness(),
        ).unwrap();
        let stand = ev.stand(node).ok().expect("the leaf's node stands");
        walk(stand.verdicts(), stand.marks())
    })
    .0;
    let stand = witness.stand(node).ok().expect("the witness's node stands");
    let point = walk(stand.verdicts(), stand.marks());
    let decided = |w: &[String]| -> Vec<usize> {
        (0..w.len())
            .filter(|&i| !w[i].starts_with("  mark") || w[i].contains("Stands"))
            .collect()
    };
    let (a, b) = (decided(&point), decided(&over));
    let at = a.iter().zip(&b).position(|(&i, &j)| point[i] != over[j]);
    println!(
        "steps {} at the witness, {} over the leaf",
        a.len(),
        b.len()
    );
    let at = at.unwrap_or_else(|| a.len().min(b.len()).saturating_sub(1));
    for (who, w, i) in [("WITNESS", &point, a[at]), ("LEAF", &over, b[at])] {
        println!("{who} step {i}");
        for step in &w[i.saturating_sub(14)..(i + 10).min(w.len())] {
            println!("    {step}");
        }
    }
}

/// The unit square prism and a triangular one 0.4 clear of it, their tops on
/// one plane, whose boxes meet for a slide of the triangle up to 0 alone.
fn apart_on_one_plane(op: u64, at: f64, half: f64) -> Drawn {
    let square = [(1.0, 2.0), (2.0, 2.0), (2.0, 3.0), (1.0, 3.0)];
    let triangle = [(2.0, 0.0), (2.5, 0.0), (2.5, 2.0)];
    let still = square.iter().map(|&(x, y)| (x, y, false)).collect();
    let slid = triangle.iter().map(|&(x, y)| (x, y, true)).collect();
    let members = vec![
        (Section::Poly(still), 1.0, 0.0),
        (Section::Poly(slid), 1.0, 0.0),
    ];
    Drawn {
        members,
        op,
        at,
        half,
    }
}

/// The same with a diamond for the square, so that no face stands on the
/// plane at which the boxes part.
fn a_diamond_apart(op: u64, at: f64, half: f64) -> Drawn {
    let diamond = [(1.0, 2.5), (1.5, 2.0), (2.0, 2.5), (1.5, 3.0)];
    let triangle = [(2.0, 0.0), (2.6, 0.0), (2.6, 2.9)];
    let still = diamond.iter().map(|&(x, y)| (x, y, false)).collect();
    let slid = triangle.iter().map(|&(x, y)| (x, y, true)).collect();
    let members = vec![
        (Section::Poly(still), 1.0, 0.0),
        (Section::Poly(slid), 1.0, 0.0),
    ];
    Drawn {
        members,
        op,
        at,
        half,
    }
}

/// An instrument, for two trees: each pose's certified leaves, how many
/// members build another body or another record, and what stands in the last
/// certified leaf and at its witness.
#[test]
#[ignore = "an instrument: prints what certifies about the slide at which two boxes part"]
fn what_certifies_where_two_boxes_part() {
    for (name, d) in [
        ("square", apart_on_one_plane(0, 0.0, 0.02)),
        ("square cut", apart_on_one_plane(1, 0.0, 0.02)),
        ("diamond", a_diamond_apart(0, 0.0, 0.02)),
        ("diamond", a_diamond_apart(0, -1e-3, 2e-3)),
        ("diamond", a_diamond_apart(0, 1e-3, 2e-3)),
        ("diamond cut", a_diamond_apart(1, -1e-3, 2e-3)),
    ] {
        let (says, wrong) = read(&d);
        let of = |k: &str| wrong.iter().filter(|w| w.starts_with(k)).count();
        println!(
            "POSE {name}, {} ± {}: {says}; members with another body {}, another record {}",
            d.at,
            d.half,
            of("BODY"),
            of("RECORD")
        );
        let (doc, node) = document(&d, d.at);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let mut config = DriveConfig {
            max_leaves: std::env::var("REVIEW_LEAVES").map_or(6, |v| v.parse().unwrap()),
            ..DriveConfig::default()
        };
        config.symbolic.rules.read_door = true;
        let stop = editor_core::Stop::default();
        let v = drive(&doc, &analyzed, &config, &stop, Tol::witness()).unwrap();
        let names = |marks: &[geom_core::k_stats::Mark]| -> Vec<String> {
            let glue = marks.iter().filter(|m| m.site.name == "bool_glue_pairs");
            glue.map(|m| format!("{:?}", m.item)).collect()
        };
        let ev = crate::blocks::run(&doc);
        println!(
            "  witness: {:?}",
            names(ev.stand(node).ok().unwrap().marks())
        );
        for l in v.certified() {
            let opts = editor_core::EvalOptions {
                param_box: Some(std::sync::Arc::new(l.box_.clone())),
                ..editor_core::EvalOptions::default()
            };
            let mut dials = editor_core::drive::SymbolicDials::default();
            dials.rules.read_door = true;
            let retry = dials.retry;
            let over =
                geom_core::sym::with_session_retry(dials.budget(), dials.rules, retry, || {
                    let ev: Evaluation<geom_core::Sym<geom_core::Interval>> = editor_core::evaluate(
                        &doc,
                        None,
                        &editor_core::CancelToken::new(),
                        &opts,
                        Tol::witness(),
                    ).unwrap();
                    names(ev.stand(node).ok().unwrap().marks())
                })
                .0;
            let span = l
                .box_
                .varying()
                .map(|(_, lo, hi)| (d.at + lo, d.at + hi))
                .next();
            println!("  leaf {span:?}: {over:?}");
        }
    }
}

/// **Red at 95f4a40c05, green on its base.** The two never touch, but at `f64`
/// the glue door puts the triangle's top and bottom on the square's records
/// where the two boxes meet (`work/oneround/a-face-the-other-operand-never-touches-…`).
/// So a member slid past 0 is another body than the witness at 0. A leaf that
/// lies wholly past 0 has boxes wide enough to meet, holds the glued pairs as
/// its witness does, and certifies for members none of which is glued.
#[test]
#[ignore = "red: a leaf certifies over members that glue otherwise than the witness"]
fn no_leaf_certifies_past_the_slide_at_which_the_boxes_part() {
    let mut bad = Vec::new();
    for op in [0, 1] {
        for (at, half) in [
            (0.0, 0.02),
            (0.0, 0.005),
            (-0.01, 0.03),
            (-1e-3, 2e-3),
            (0.0, 0.1),
        ] {
            let (says, wrong) = read(&apart_on_one_plane(op, at, half));
            let bodies = wrong.iter().filter(|w| w.starts_with("BODY")).count();
            println!("POSE op {op}, {at} ± {half}: {says}; {bodies} members build another body");
            bad.extend(wrong.into_iter().take(1));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// An instrument: one line for each parted leaf of the drawn documents.
#[test]
#[ignore = "an instrument: names what each parted leaf parts at"]
fn link_where_each_leaf_parts() {
    let env = |k: &str, or: u64| std::env::var(k).map_or(or, |v| v.parse().unwrap());
    let (seed, draws, from) = (
        env("REVIEW_SEED", 1),
        env("REVIEW_DRAWS", 6),
        env("REVIEW_FROM", 0),
    );
    let only: Option<Vec<(u64, u64)>> = std::env::var("REVIEW_ONLY").ok().map(|v| {
        v.split(',')
            .map(|p| p.split_once(':').unwrap())
            .map(|(s, i)| (s.parse().unwrap(), i.parse().unwrap()))
            .collect()
    });
    let picks = only.unwrap_or_else(|| (from..from + draws).map(|i| (seed, i)).collect());
    for (seed, i) in picks {
        let mut r = Draws((seed * 1_000_003 + i).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..8 {
            let _ = r.n(2);
        }
        let d = drawn(&mut r);
        let ran = std::panic::catch_unwind(|| link_line(seed, i, &d));
        if ran.is_err() {
            println!("DOC {seed} {i} PANIC");
        }
    }
}

fn link_line(seed: u64, i: u64, d: &Drawn) {
    let (doc, id) = document(d, d.at);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let mut config = DriveConfig {
        max_leaves: std::env::var("REVIEW_LEAVES").map_or(6, |v| v.parse().unwrap()),
        ..DriveConfig::default()
    };
    config.symbolic.rules.read_door = true;
    let stop = editor_core::Stop::default();
    let Ok(v) = drive(&doc, &analyzed, &config, &stop, Tol::witness()) else {
        println!("DOC {seed} {i} REFUSED");
        return;
    };
    let ev = crate::blocks::run(&doc);
    let witness = built(&ev, id);
    let (mut parted, mut other) = (0, 0);
    for l in v.certified() {
        println!(
            "CERT {seed} {i} {:?}",
            l.box_.varying().map(|(_, lo, hi)| (lo, hi)).next()
        );
    }
    for l in v.refused() {
        let RefusalReason::Parted { node, .. } = &l.reason else {
            other += 1;
            println!("OTHER {seed} {i} {:?} {}", l.box_.varying().map(|(_, lo, hi)| (lo, hi)).next(), format!("{:?}", l.reason).chars().take(600).collect::<String>());
            continue;
        };
        parted += 1;
        let (lo, hi) = l.box_.varying().map(|(_, lo, hi)| (lo, hi)).next().unwrap();
        let mut members: Vec<f64> = [0.0, 1.0, 0.5, 0.31, 0.77]
            .iter()
            .map(|f| lo + f * (hi - lo))
            .collect();
        for to in [0.0, 1e-10, -1e-10, 1e-6, -1e-6] {
            if (lo..=hi).contains(&(to - d.at)) {
                members.push(to - d.at);
            }
        }
        let turned = members
            .iter()
            .filter(|&&by| {
                let (doc, id) = document(d, d.at + by);
                built(&crate::blocks::run(&doc), id) != witness
            })
            .count();
        let (a, b, before) = first_difference(&doc, &l.box_, &ev, *node);
        println!(
            "PART {seed} {i} op{} bodies {turned}/{} | {a} | {b} | after {before}",
            d.op,
            members.len()
        );
    }
    println!(
        "DOC {seed} {i} certified {} parted {parted} other {other}",
        v.certified().len()
    );
}

/// The first standing decision in which the witness and the leaf differ, and
/// the three before it.
fn first_difference(
    doc: &ProfileDoc,
    leaf: &editor_core::analysis::ParamBox,
    witness: &Evaluation<f64>,
    node: RecipeNodeId,
) -> (String, String, String) {
    use geom_core::k_stats::{Mark, Verdict};
    let walk = |verdicts: &[Verdict], marks: &[Mark]| -> Vec<String> {
        let mut out = Vec::new();
        let mut marks = marks.iter().filter(|m| matches!(m.item, geom_core::k_stats::MarkItem::Named(..))).peekable();
        for (k, v) in verdicts.iter().enumerate() {
            while let Some(m) = marks.next_if(|m| m.before <= k) {
                out.push(format!("mark {}", m.site.name));
            }
            out.push(format!("{}:{:?}:{:?}", v.predicate, v.sign, v.role));
        }
        out.extend(marks.map(|m| format!("mark {}", m.site.name)));
        out
    };
    let opts = editor_core::EvalOptions {
        param_box: Some(std::sync::Arc::new(leaf.clone())),
        ..editor_core::EvalOptions::default()
    };
    let mut dials = editor_core::drive::SymbolicDials::default();
    dials.rules.read_door = true;
    let over = geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, || {
        let ev: Evaluation<geom_core::Sym<geom_core::Interval>> = editor_core::evaluate(
            doc,
            None,
            &editor_core::CancelToken::new(),
            &opts,
            Tol::witness(),
        ).unwrap();
        if std::env::var_os("LINK_SAY").is_some()
            && let Ok(stand) = ev.stand(node)
        {
            println!("SEQ escalations {:?}", stand.escalations());
        }
        ev.stand(node)
            .ok()
            .map(|stand| walk(stand.verdicts(), stand.marks()))
            .unwrap_or_default()
    })
    .0;
    let point = witness
        .stand(node)
        .ok()
        .map(|stand| walk(stand.verdicts(), stand.marks()))
        .unwrap_or_default();
    let n = point.iter().zip(&over).take_while(|(a, b)| a == b).count();
    if std::env::var_os("LINK_SAY").is_some() {
        for (who, w) in [("WITNESS", &point), ("LEAF", &over)] {
            println!("SEQ {who} of {} from {n}", w.len());
            for v in &w[n.saturating_sub(16)..(n + 14).min(w.len())] {
                println!("SEQ    {v}");
            }
        }
        println!(
            "SEQ box {:?}",
            leaf.varying().map(|(_, lo, hi)| (lo, hi)).next()
        );
    }
    let at = |w: &[String]| w.get(n).cloned().unwrap_or_else(|| "END".into());
    (
        at(&point),
        at(&over),
        point[n.saturating_sub(3)..n].join(" ; "),
    )
}
