//! Review probes (prints): what the members of a certified leaf decide and
//! build, over documents whose topology changes inside the box.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use crate::fixture::{insert, len, slid, step};
use crate::m10_3_driver_interval::uniform;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, RefusalReason, drive};
use editor_core::{
    Bodies, BodyRead, BooleanValue, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node,
    Operand, ProfileDoc, ProfileProgram, UnitSym, ValuePayload, VarName,
};
use geom_core::Tol;

#[derive(Clone, Copy)]
enum E {
    L(f64),
    A,
    B,
}
use E::{A, B, L};

type Tools = Vec<Vec<[E; 2]>>;

/// The unit block less each prism in turn, over `a` and `b`.
fn doc([a, b]: [f64; 2], half: f64, tools: &Tools) -> ProfileDoc {
    let mut doc = ProfileDoc::empty_derived("review-two-leaves", Tol::witness());
    for (name, value) in [("aa", a), ("bb", b)] {
        doc = step(
            doc,
            DocEdit::DeclareVar {
                name: VarName::from_static(name),
                def: editor_core::VarDecl::Free(FreeVar::Continuous {
                    dim: Dimension::Length,
                    value,
                    display_unit: UnitSym::canonical_for(Dimension::Length),
                    distribution: Some(uniform(half)),
                }),
            },
        )
        .0;
    }
    let of = |e| match e {
        L(x) => len(x),
        A => Formula::named(VarName::from_static("aa"), Dimension::Length),
        B => Formula::named(VarName::from_static("bb"), Dimension::Length),
    };
    let square = vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]];
    let (d, p) = insert(doc, Node::Profile(crate::fixture::desc(square)));
    let (mut doc, mut at) = insert(d, Node::Extrude { profile: p.into(), distance: len(1.0) });
    for t in tools {
        let poly = t.iter().map(|[x, y]| [of(*x), of(*y)]);
        let (d, q) = insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![LoopProgram::polygon_expr(poly.collect::<Vec<_>>())],
                ids: Vec::new(),
                on: None,
            }),
        );
        let (d, tool) = insert(d, Node::Extrude { profile: q.into(), distance: len(3.0) });
        let (d, placed) = slid(d, at, tool, [0.0, 0.0, -1.0]);
        let (d, cut) = insert(
            d,
            Node::Subtract {
                from: BodyRead::plain(Operand::Node(at)),
                tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(placed))]),
            },
        );
        (doc, at) = (d, cut);
    }
    doc
}

type Record = BTreeMap<(usize, String, String), i64>;

/// The last node's body, by cells and volume, and every node's decisions.
fn member(at: [f64; 2], half: f64, tools: &Tools) -> (String, Record) {
    let doc = doc(at, half, tools);
    let ev = crate::blocks::run(&doc);
    let mut record = Record::new();
    for (i, &n) in ev.order.iter().enumerate() {
        if let Ok(stand) = ev.stand(n) {
            for v in stand.verdicts().iter() {
                let sign = format!("{:?} {:?}", v.sign, v.role);
                *record.entry((i, v.predicate.to_string(), sign)).or_default() += 1;
            }
        }
    }
    let last = *ev.order.last().unwrap();
    let body = match ev.value(last).map(|v| &v.payload) {
        Some(ValuePayload::Boolean(BooleanValue::Body { body, .. })) => {
            let b = body.body();
            format!(
                "F{} E{} V{} S{}",
                b.faces().count(),
                b.edges().count(),
                b.vertices().count(),
                b.solids().count()
            )
        }
        other => format!("none: {:.60}", format!("{other:?}")),
    };
    (body, record)
}

fn study(what: &str, at: [f64; 2], half: f64, leaves: usize, tools: &Tools) {
    let start = std::time::Instant::now();
    let d = doc(at, half, tools);
    let analyzed = analyzed_box(&d, &AnalysisPolicy::default());
    let config = DriveConfig { max_leaves: leaves, ..DriveConfig::default() };
    let v = match drive(&d, &analyzed, &config, &editor_core::Stop::default(), Tol::witness()) {
        Ok(v) => v,
        Err(e) => return println!("{what}: no drive {e:?}"),
    };
    let mut reasons = BTreeMap::<String, usize>::new();
    for l in v.refused() {
        let r = match &l.reason {
            RefusalReason::Parted { .. } => "Parted".to_owned(),
            RefusalReason::FlipCrossing { .. } => "Flip".to_owned(),
            r => format!("{r:?}").chars().take(60).collect(),
        };
        *reasons.entry(r).or_default() += 1;
    }
    let (body, record) = member(at, half, tools);
    println!(
        "{what}: {} certified, refused {reasons:?}, {:?}; witness {body}",
        v.certified().len(),
        start.elapsed()
    );
    let (mut parted, mut other, mut turned) = (0, 0, BTreeMap::<String, usize>::new());
    for l in v.certified() {
        let mut spans = l.box_.varying().map(|(_, lo, hi)| (lo, hi)).collect::<Vec<_>>();
        spans.resize(2, (0.0, 0.0));
        let ts = [0.0, 0.25, 0.5, 0.75, 1.0];
        let second: &[f64] = if spans[1] == (0.0, 0.0) { &[0.0] } else { &ts };
        for &s in &ts {
            for &t in second {
                let pt = |(lo, hi): (f64, f64), k: f64| lo + k * (hi - lo);
                let off = [pt(spans[0], s), pt(spans[1], t)];
                let (b, r) = member([at[0] + off[0], at[1] + off[1]], half, tools);
                if b != body {
                    other += 1;
                    println!("  !! member {off:?} of the leaf {spans:?} builds {b}");
                }
                if r != record {
                    parted += 1;
                    let keys: std::collections::BTreeSet<_> =
                        r.keys().chain(record.keys()).cloned().collect();
                    for k in keys {
                        let n = |m: &Record| m.get(&k).copied().unwrap_or(0);
                        if n(&r) != n(&record) {
                            let way = if n(&r) > n(&record) { "more" } else { "fewer" };
                            *turned.entry(format!("{k:?} {way}")).or_default() += 1;
                        }
                    }
                }
            }
        }
    }
    println!("  members of certified leaves: {parted} of another record, {other} of another body");
    for (k, n) in turned {
        println!("    {k}: {n} members");
    }
}

fn wall(y0: E, y1: E) -> Vec<[E; 2]> {
    vec![[L(-1.0), y0], [L(2.0), y1], [L(2.0), L(3.0)], [L(-1.0), L(3.0)]]
}
fn slot(x0: E, x1: E, roof: E) -> Vec<[E; 2]> {
    vec![[x0, L(-1.0)], [x1, L(-1.0)], [x1, roof], [x0, roof]]
}

macro_rules! studies {
    ($($name:ident: $at:expr, $half:expr, $leaves:expr, $tools:expr;)*) => {$(
        #[test]
        fn $name() { study(stringify!($name), $at, $half, $leaves, &$tools); }
    )*};
}
studies! {
    s1_pocket_below: [-0.1, 0.0], 0.2, 64, vec![wall(A, L(0.9)), slot(L(0.4), L(0.6), L(0.2))];
    s2_pocket_breaks_through: [-0.1, 0.0], 0.2, 48, vec![wall(A, L(0.9)), slot(L(0.4), L(0.6), L(0.42))];
    s3_roof_and_wall_apart: [0.7, 0.55], 0.1, 48, vec![wall(A, A), slot(L(0.4), L(0.6), B)];
    s4_two_slots_apart: [0.45, 0.55], 0.08, 48, vec![slot(L(0.2), A, L(0.5)), slot(B, L(0.8), L(0.5))];
    s5_equal_brackets: [0.5, 0.45], 0.1, 48, vec![wall(L(0.8), L(0.8)), slot(A, L(0.9), B)];
    s6_wall_leaves_the_block: [0.95, 0.5], 0.1, 48, vec![wall(A, A)];
    s7_wedge_over_a_corner: [0.2, 0.0], 0.3, 48, vec![wall(A, L(0.5))];
}
