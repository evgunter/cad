//! Reviewer probes for PR 10938, a pattern of a pattern: they print, and
//! judge nothing.
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common::{self, drawn, len, session_insert};
use pncad::document::{
    Bodies, BodyRead, Doc, DocEdit, Formula, Node, Operand, ProfileProgram, RecipeNodeId, Spell,
    TargetAxis, VarDecl, VarId, VarName,
};
use pncad::geom_core::Tol;
use viewer::props::SlotValue;
use viewer::session::{
    BooleanSpec, DocSession, EachMember, PatternDirection, PatternRuleSpec, Refusal, SessionOp,
};

type D = Doc<ProfileProgram>;
type Entry = Spell<Formula>;
const X: TargetAxis = TargetAxis::X;
const Y: TargetAxis = TargetAxis::Y;
const Z: TargetAxis = TargetAxis::Z;

fn t() -> Tol {
    Tol::witness()
}
fn one(read: impl Into<Operand>) -> Entry {
    Spell::One(BodyRead::plain(read))
}
fn all(read: impl Into<Operand>) -> Entry {
    Spell::all(BodyRead::plain(read))
}
fn at(f: RecipeNodeId, at: &[i64]) -> BodyRead<Formula> {
    viewer::combine::member_read(f, at)
}
fn plain(n: RecipeNodeId) -> BodyRead<Formula> {
    BodyRead::plain(Operand::Node(n))
}
fn list(doc: &D, m: Vec<Entry>) -> (D, RecipeNodeId) {
    common::inserted(
        doc,
        Node::Assemble {
            members: Bodies::Spelled(m),
        },
        t(),
    )
}
fn place(doc: &D, n: RecipeNodeId, by: [f64; 3]) -> (D, RecipeNodeId) {
    let (doc, c) = common::inserted(doc, common::world_place(n.into()), t());
    (drawn::pinned(doc, c, &drawn::translated(by)), c)
}
fn session(doc: &D) -> DocSession {
    let mut s = common::inline_without_door(doc.clone(), t());
    s.pump();
    s
}
fn slot(doc: &D, p: RecipeNodeId) -> D {
    pncad::document::apply(
        doc,
        &DocEdit::SetProduct {
            product: Some(p.into()),
        },
        t(),
    )
    .expect("slot")
    .doc
}
fn row(input: impl Into<Operand>, axis: TargetAxis, count: i64, spacing: f64) -> SessionOp {
    SessionOp::AddPattern {
        input: input.into(),
        count,
        rule: PatternRuleSpec::Linear {
            direction: PatternDirection::Axis(axis),
            spacing: len(spacing),
        },
    }
}
fn ring(input: impl Into<Operand>, count: i64, step: f64) -> SessionOp {
    SessionOp::AddPattern {
        input: input.into(),
        count,
        rule: PatternRuleSpec::Circular {
            axis: PatternDirection::Axis(Z),
            step: Formula::literal(step, pncad::document::Dimension::Angle).expect("an angle"),
        },
    }
}
fn vol(s: &DocSession) -> String {
    let Some((doc, ev)) = s.landed_pair() else {
        return "not landed".into();
    };
    if doc.product().is_none() {
        return "no product".into();
    }
    match pncad::document::product(doc, ev, t()) {
        Err(f) => format!("FAULT {f:?}").chars().take(160).collect(),
        Ok(b) => {
            let b = topo::Built::of(pncad::topo::Body::clone(&b));
            match pncad::topo::finish(b, t()) {
                Err(e) => format!("TIER3 {e:?}").chars().take(160).collect(),
                Ok(b) => std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    1e6 * pncad::topo::test_support::pinned_volume("m", &b, t()).volume
                }))
                .map_or_else(
                    |_| "no volume read (empty?)".into(),
                    |v| format!("{v:.3} cm3"),
                ),
            }
        }
    }
}
/// The volume of `n` alone, as the product of the same document.
fn alone(s: &DocSession, n: RecipeNodeId) -> String {
    vol(&session(&slot(s.committed_doc(), n)))
}
fn error(s: &DocSession, n: RecipeNodeId) -> Option<String> {
    let (_, ev) = s.landed_pair()?;
    ev.node_error(n)
        .map(|e| e.to_string().chars().take(260).collect())
}
/// Each member's key and least corner, in its space.
fn corners(s: &DocSession, f: RecipeNodeId) -> Result<Vec<(Vec<u32>, [f64; 3])>, String> {
    let ev = s.evaluation().expect("landed");
    let stand = ev
        .stand(f)
        .ok()
        .ok_or_else(|| error(s, f).unwrap_or_else(|| "no stand".into()))?;
    let family = stand.family().ok_or("no family")?;
    Ok(family
        .members
        .members
        .iter()
        .map(|(at, value)| {
            let Some(body) = value.payload.one_body().flatten() else {
                return (at.clone(), [f64::NAN; 3]);
            };
            let placed = pncad::document::in_space(body);
            let least = body
                .body()
                .vertex_points()
                .map(|(_, p)| placed.map_or(p, |map| map.transform_point(p)))
                .fold([f64::INFINITY; 3], |m, p| {
                    [m[0].min(p.x), m[1].min(p.y), m[2].min(p.z)]
                });
            (at.clone(), least.map(|v| (v * 1e5).round() / 1e2))
        })
        .collect())
}
fn said(s: &DocSession, f: RecipeNodeId) -> String {
    match corners(s, f) {
        Err(why) => format!("ERROR {why}"),
        Ok(all) => all
            .iter()
            .map(|(at, p)| format!("{at:?}@({},{},{})", p[0], p[1], p[2]))
            .collect::<Vec<_>>()
            .join(" "),
    }
}
fn does(s: &mut DocSession, op: SessionOp, what: &str) -> Option<RecipeNodeId> {
    let out = s.perform(op);
    s.pump();
    match out.refusal {
        Some(r) => {
            println!("== {what}: REFUSED {r}");
            None
        }
        None => {
            println!("== {what}: lands");
            out.made
        }
    }
}
/// `op` pressed: what it says, undo, save and reopen.
fn whole(s: &mut DocSession, op: SessionOp, what: &str) -> Option<RecipeNodeId> {
    let before = s.committed_doc().clone();
    let was = vol(s);
    let made = does(s, op.clone(), what)?;
    let (now, after, stand) = (vol(s), s.committed_doc().clone(), said(s, made));
    let dir = common::tempdir("rv10938");
    let path = dir.join("a.pncad");
    assert!(s.perform(SessionOp::Save(path.clone())).refusal.is_none());
    let mut r = common::inline_without_door(Doc::empty_derived("elsewhere", t()), t());
    r.perform(SessionOp::Open(path));
    r.pump();
    let same = r.committed_doc().bit_eq(&after) && vol(&r) == now && said(&r, made) == stand;
    std::fs::remove_dir_all(&dir).expect("rm");
    s.perform(SessionOp::Undo);
    s.pump();
    let undone = s.committed_doc().bit_eq(&before);
    s.perform(SessionOp::Redo);
    s.pump();
    println!(
        "   product {was} -> {now}; reopen same {same}; undo exact {undone}; {}",
        stand.chars().take(330).collect::<String>()
    );
    Some(made)
}
/// A box in the world, off the origin by `by`, and a row of `n` of it.
fn a_row(by: [f64; 3], n: i64, step: f64) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let mut s = common::inline_without_door(Doc::empty_derived("rv", t()), t());
    let raw = common::xy_box_in(&mut s, [0.02, 0.02, 0.01]);
    let (doc, body) = place(s.committed_doc(), raw, by);
    let mut s = session(&doc);
    let family = session_insert(&mut s, row(body, X, n, step));
    s.pump();
    (s, body, family)
}
fn set(s: &mut DocSession, var: VarId, n: i64) -> String {
    let out = s.perform(SessionOp::SetVariable {
        var,
        value: SlotValue::Count(n),
    });
    s.pump();
    out.refusal
        .map_or_else(|| "set".into(), |r| format!("REFUSED {r}"))
}
fn index(s: &DocSession, f: RecipeNodeId) -> VarId {
    common::family_index(s.committed_doc(), f)
}
fn names(doc: &D) -> Vec<String> {
    doc.vars()
        .iter()
        .filter_map(|(&v, _)| doc.var_name(v).map(|n| n.as_str().to_owned()))
        .collect()
}

/// Claim 1: overlapping copies, a body off its origin, feeding something.
#[test]
fn a1_lands() {
    for (what, step) in [("apart", 0.05), ("touching", 0.02), ("overlapping", 0.015)] {
        let (mut s, _, f) = a_row([0.3, 0.1, 0.0], 3, step);
        s = session(&slot(s.committed_doc(), f));
        whole(
            &mut s,
            row(f, Y, 2, 0.04),
            &format!("A1 {what}, in the slot: along y"),
        );
        s.perform(SessionOp::Undo);
        s.pump();
        whole(
            &mut s,
            ring(f, 3, core::f64::consts::FRAC_PI_2),
            &format!("A1 {what}: about z"),
        );
        s.perform(SessionOp::Undo);
        s.pump();
        whole(
            &mut s,
            row(f, X, 2, 0.05),
            &format!("A1 {what}: along the row, lying over it"),
        );
    }
    // Fused grids, and a grid that feeds a cut and a shell.
    let (mut s, _, f) = a_row([0.0; 3], 3, 0.015);
    let fused = SessionOp::AddFusedPattern {
        input: f.into(),
        count: 2,
        rule: PatternRuleSpec::Linear {
            direction: PatternDirection::Axis(Y),
            spacing: len(0.015),
        },
    };
    if let Some(n) = whole(&mut s, fused, "A1 fused, overlapping both ways") {
        println!(
            "   fused volume {} (0.05 x 0.035 x 0.01 = 17.5)",
            alone(&s, n)
        );
    }
    // The row feeds a union, a copy and a list before the press.
    let (s, _, f) = a_row([0.0; 3], 3, 0.05);
    let (doc, un) = common::inserted(
        s.committed_doc(),
        Node::Union {
            members: Bodies::Spelled(vec![all(f)]),
        },
        t(),
    );
    let (doc, copy) = place(&doc, un, [0.0, 0.0, 0.2]);
    let mut s = session(&slot(&doc, copy));
    whole(
        &mut s,
        row(f, Y, 2, 0.04),
        "A1 the row feeds a union whose copy is the product",
    );
}

/// Claim 2: names, written-out expressions, existing variables.
#[test]
fn a2_the_count() {
    let name = |n: &str| VarName::new(n).expect("a name");
    let declare = |s: &DocSession, n: &str, def: VarDecl| {
        session(
            &pncad::document::apply(
                s.committed_doc(),
                &DocEdit::DeclareVar { name: name(n), def },
                t(),
            )
            .expect("declared")
            .doc,
        )
    };
    let text = |s: &mut DocSession, var, text: &str| {
        let out = s.perform(SessionOp::SetVariableText {
            var,
            text: text.into(),
        });
        s.pump();
        println!(
            "   typed {text:?}: {}",
            out.refusal.map_or_else(|| "set".into(), |r| r.to_string())
        );
    };
    // An existing `copies`, read by nothing here.
    let (s, _, f) = a_row([0.0; 3], 3, 0.05);
    let mut s = declare(
        &s,
        "copies",
        VarDecl::Free(pncad::document::FreeVar::Count { value: 7 }),
    );
    whole(&mut s, row(f, Y, 2, 0.04), "A2 a `copies` of 7 exists");
    println!("   names {:?}", names(s.committed_doc()));
    // The count typed as an expression of numbers.
    let (mut s, _, f) = a_row([0.0; 3], 3, 0.05);
    let k = index(&s, f);
    text(&mut s, k, "2 * 3");
    println!(
        "   the row's count reads {:?}",
        viewer::props::index_count_row(s.committed_doc(), k).map(|r| r.definition.formula)
    );
    let doc = s.committed_doc();
    println!(
        "   said: {:?}",
        viewer::combine::KeyBinder::family(doc, &[k])
            .expect("keys")
            .said(doc)
    );
    does(&mut s, row(f, Y, 2, 0.04), "A2 the count was typed 2 * 3");
    println!(
        "   copies is {:?}",
        s.committed_doc()
            .var(common::var_of(s.committed_doc(), "copies"))
            .map(|v| format!("{:?}", v.def()))
    );
    // The count reads a variable, and an expression of one.
    for formula in ["n", "n + 1"] {
        let (s, _, f) = a_row([0.0; 3], 3, 0.05);
        let mut s = declare(
            &s,
            "n",
            VarDecl::Free(pncad::document::FreeVar::Count { value: 3 }),
        );
        let k = index(&s, f);
        text(&mut s, k, formula);
        if let Some(g) = does(
            &mut s,
            row(f, Y, 2, 0.04),
            &format!("A2 the count reads {formula}"),
        ) {
            println!(
                "   names {:?}; the grid has {:?}",
                names(s.committed_doc()),
                corners(&s, g).map(|c| c.len())
            );
            let n = common::var_of(s.committed_doc(), "n");
            println!(
                "   n=5 {}; the grid has {:?}",
                set(&mut s, n, 5),
                corners(&s, g).map(|c| c.len())
            );
        }
    }
    // Two grids of one row, then the row's variable renamed and deleted.
    let (mut s, _, f) = a_row([0.0; 3], 3, 0.05);
    let g = does(&mut s, row(f, Y, 2, 0.04), "A2 a grid").expect("lands");
    let copies = common::var_of(s.committed_doc(), "copies");
    let deletes = SessionOp::DeleteVar { var: copies };
    does(&mut s, deletes, "A2 `copies` deleted");
    println!("   row {}; grid {}", said(&s, f), said(&s, g));
}

/// Claim 3: counts that change, 1 and 0.
#[test]
fn a3_counts() {
    let (mut s, _, f) = a_row([0.0; 3], 3, 0.05);
    let g = does(&mut s, row(f, Y, 2, 0.04), "A3 a grid of 3 by 2").expect("lands");
    s = session(&slot(s.committed_doc(), g));
    let copies = common::var_of(s.committed_doc(), "copies");
    let own = *s
        .committed_doc()
        .node_reach(g)
        .chain()
        .expect("keys")
        .last()
        .expect("one");
    let k = index(&s, f);
    for (what, var, n) in [
        ("copies", copies, 1),
        ("copies", copies, 0),
        ("copies", copies, 4),
        ("the grid's own", own, 0),
        ("the grid's own", own, 1),
        ("the grid's own", own, 3),
        ("the row's own", k, 2),
        ("the row's own", k, 6),
        ("the row's own", k, 0),
        ("copies", copies, 0),
        ("copies", copies, -1),
    ] {
        let set = set(&mut s, var, n);
        println!(
            "== A3 {what} = {n}: {set}; product {}; row {:?}; grid {}",
            vol(&s),
            corners(&s, f).map(|c| c.len()),
            corners(&s, g).map_or_else(|e| format!("ERROR {e}"), |c| c.len().to_string())
        );
    }
    // A row of one, and of none, patterned.
    for n in [1, 0] {
        let (mut s, _, f) = a_row([0.0; 3], 3, 0.05);
        let k = index(&s, f);
        println!("== A3 a row of {n}: {}", set(&mut s, k, n));
        println!(
            "   the measure: {:?}",
            s.step_clear_of(&f.into()).map_err(|r| r.to_string())
        );
        whole(
            &mut s,
            row(f, Y, 2, 0.04),
            &format!("A3 a row of {n}, patterned"),
        );
    }
}

/// Claim 4: deeper, and of cut, chamfered, split, united and swept bodies.
#[test]
fn a4_of_what() {
    let (mut s, _, f) = a_row([0.1, 0.0, 0.0], 2, 0.05);
    let g = whole(&mut s, row(f, Y, 2, 0.04), "A4 two").expect("lands");
    let h = whole(&mut s, row(g, Z, 2, 0.03), "A4 three").expect("lands");
    let i = whole(&mut s, ring(h, 2, core::f64::consts::PI), "A4 four").expect("lands");
    println!(
        "   names {:?}; {:?} members",
        names(s.committed_doc()),
        corners(&s, i).map(|c| c.len())
    );
    // Every member split, cut and mirrored, then patterned.
    let (s, _, f) = a_row([0.0; 3], 3, 0.05);
    let mut s = s;
    let plane = common::cut_across(&s, f_raw(&s, f), 0.005);
    let split = does(
        &mut s,
        SessionOp::EachMember(EachMember::Split {
            target: f.into(),
            plane: plane.clone(),
        }),
        "A4 each split",
    );
    if let Some(split) = split {
        for port in [0, 1] {
            whole(
                &mut s,
                row(Operand::Output { node: split, port }, Y, 2, 0.04),
                &format!("A4 half {port} of each, patterned"),
            );
            println!(
                "   the measure: {:?}",
                s.step_clear_of(&Operand::Output { node: split, port })
                    .map_err(|r| r.to_string())
            );
        }
        whole(&mut s, row(split, Y, 2, 0.04), "A4 the split itself");
    }
    // A grid, each member cut, that patterned, and a member of a grid.
    let (mut s, _, f) = a_row([0.0; 3], 2, 0.05);
    let g = does(&mut s, row(f, Y, 2, 0.04), "A4 a grid").expect("lands");
    let drill = common::xy_box_in(&mut s, [0.01, 0.01, 0.05]);
    let (doc, drill) = place(s.committed_doc(), drill, [0.0; 3]);
    let mut s = session(&slot(&doc, g));
    let spec = BooleanSpec::Subtract {
        from: g.into(),
        tool: vec![drill.into()],
    };
    let r = s.perform(SessionOp::AddBoolean {
        spec,
        relates: Vec::new(),
    });
    match r.refusal {
        Some(Refusal::WrongNodeKind {
            each: Some(each), ..
        }) => {
            let cut = whole(
                &mut s,
                SessionOp::EachMember(each.creation),
                "A4 each of a grid cut",
            );
            if let Some(cut) = cut {
                whole(&mut s, row(cut, X, 2, 0.2), "A4 the cut grid patterned");
            }
        }
        o => println!("== A4 {o:?}"),
    }
    let un = common::inserted(
        s.committed_doc(),
        Node::Union {
            members: Bodies::Spelled(vec![Spell::One(at(g, &[1, 1])), one(drill)]),
        },
        t(),
    );
    let mut s = session(&un.0);
    whole(
        &mut s,
        row(un.1, Y, 2, 0.1),
        "A4 a union with one member of a grid, patterned",
    );
    whole(
        &mut s,
        row(Operand::source(at(g, &[1, 0])), Y, 2, 0.1),
        "A4 one member of a grid, patterned",
    );
}
fn f_raw(s: &DocSession, f: RecipeNodeId) -> RecipeNodeId {
    let mut n = f;
    while let Some(read) = viewer::world::made_of(s.committed_doc(), n).first() {
        n = read.node;
    }
    n
}

/// A triangular family from the API, patterned: `{i in 0..3, j in 0..i+1}`.
#[test]
fn a4b_a_triangle() {
    let (s, body, _) = a_row([0.0; 3], 1, 0.05);
    let name = |n: &str| VarName::new(n).expect("a name");
    let (i, j) = (name("i"), name("j"));
    let mut doc = s.committed_doc().clone();
    let more = Formula::add(
        Formula::named(i.clone(), pncad::document::Dimension::Count),
        Formula::count(1),
    )
    .expect("a count");
    for edit in [
        pncad::pattern::index_decl(i.clone(), Formula::count(3), None),
        pncad::pattern::index_decl(j.clone(), more, Some(&i)),
    ] {
        doc = pncad::document::apply(&doc, &edit, t())
            .expect("an index")
            .doc;
    }
    let along = |axis, by| (pncad::pattern::RowDirection::Axis(axis), len(by));
    let grid = pncad::pattern::grid(
        (&i, along(X, 0.05)),
        (&j, along(Y, 0.04)),
        plain(body),
        Operand::Var(VarId::WORLD),
        None,
    )
    .expect("a grid");
    let (doc, g) = common::inserted(&doc, grid, t());
    let yields = pncad::pattern::yields_edit(
        doc.var_named("i").expect("i"),
        &[doc.output(g, 0).expect("out")],
    );
    let doc = pncad::document::apply(&doc, &yields, t())
        .expect("yields")
        .doc;
    let mut s = session(&doc);
    println!("   the triangle: {}", said(&s, g));
    whole(&mut s, row(g, Z, 2, 0.03), "A4b a triangle, patterned");
    println!("   names {:?}", names(s.committed_doc()));
}

/// Claim 5: the default spacing, off the origin, turned, and of a ring.
#[test]
fn a5_spacing() {
    let clear = |s: &DocSession, f: RecipeNodeId, what: &str| {
        let step = s.step_clear_of(&f.into()).map_err(|r| r.to_string());
        println!("== A5 {what}: {step:?}  {}", said(s, f));
        step.ok()
    };
    for by in [[0.0; 3], [0.3, 0.2, 0.1], [-0.5, 0.0, 0.0]] {
        let (mut s, _, f) = a_row(by, 3, 0.05);
        clear(&s, f, &format!("a row at {by:?} (0.12 wide)"));
        let r = does(
            &mut s,
            ring(f, 4, core::f64::consts::FRAC_PI_3),
            "A5 a ring of it",
        )
        .expect("lands");
        if let Some(step) = clear(&s, r, "the ring of the row") {
            does(&mut s, row(r, X, 2, step), "A5 a row of the ring");
            let ev = s.evaluation().expect("landed");
            let b = s
                .committed_doc()
                .ids()
                .into_iter()
                .next_back()
                .expect("one");
            let spread = |f: RecipeNodeId| {
                let stand = ev.stand(f).ok().expect("stands");
                let xs: Vec<(Vec<u32>, f64, f64)> = stand
                    .family()
                    .expect("fam")
                    .members
                    .members
                    .iter()
                    .map(|(at, v)| {
                        let body = v.payload.one_body().flatten().expect("body");
                        let map = pncad::document::in_space(body);
                        let xs: Vec<f64> = body
                            .body()
                            .vertex_points()
                            .map(|(_, p)| map.map_or(p, |m| m.transform_point(p)).x)
                            .collect();
                        (
                            at.clone(),
                            xs.iter().copied().fold(f64::INFINITY, f64::min),
                            xs.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                        )
                    })
                    .collect();
                xs
            };
            let all = spread(b);
            let end = |k: u32, hi: bool| {
                all.iter()
                    .filter(|(at, ..)| at.last() == Some(&k))
                    .map(|x| if hi { x.2 } else { x.1 })
                    .fold(
                        if hi { f64::NEG_INFINITY } else { f64::INFINITY },
                        |a, b| if hi { a.max(b) } else { a.min(b) },
                    )
            };
            println!(
                "   first copy of the ring ends at x {:.4}, the second starts at {:.4}",
                end(0, true),
                end(1, false)
            );
        }
    }
    // A row in a space of its own, never placed in the world.
    let mut s = common::inline_without_door(Doc::empty_derived("rv", t()), t());
    let raw = common::xy_box_in(&mut s, [0.02, 0.02, 0.01]);
    s.pump();
    let f = does(&mut s, row(raw, X, 3, 0.05), "A5 a row in its own space").expect("lands");
    clear(&s, f, "a row in its own space");
}

/// Claim 6: lists that show some of the row, or a feature of one member.
#[test]
fn a6_lists() {
    let (s, body, f) = a_row([0.0; 3], 3, 0.05);
    let doc = s.committed_doc().clone();
    let (doc, shell) =
        common::inserted(&doc, Node::shell(at(f, &[1]), len(0.002), Vec::new()), t());
    let (doc, loose) = place(&doc, f_raw(&s, f), [0.0, 0.3, 0.0]);
    let _ = body;
    let show = |s: &DocSession| -> String {
        viewer::lists::of_the_product(s.committed_doc())
            .iter()
            .map(|e| {
                let r = viewer::lists::shows(s.committed_doc(), RecipeNodeId::WORLD, &e.reads)
                    .expect("a body");
                format!(
                    "{}{:?}",
                    format!("{:?}", s.committed_doc().node(r.node))
                        .chars()
                        .skip(5)
                        .take_while(|c| c.is_alphanumeric())
                        .collect::<String>(),
                    r.covers
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    for (what, entries) in [
        ("[…P, d]", vec![all(f), one(loose)]),
        (
            "[P0, P1, P2]",
            (0..3).map(|i| Spell::One(at(f, &[i]))).collect(),
        ),
        (
            "[P1, P2, d]",
            vec![Spell::One(at(f, &[1])), Spell::One(at(f, &[2])), one(loose)],
        ),
        (
            "[P0, shell(P1), P2]",
            vec![Spell::One(at(f, &[0])), one(shell), Spell::One(at(f, &[2]))],
        ),
        ("[…P, shell(P1)]", vec![all(f), one(shell)]),
        (
            "[source of P1, d]",
            vec![one(Operand::source(at(f, &[1]))), one(loose)],
        ),
    ] {
        let (doc, l) = list(&doc, entries);
        let mut s = session(&slot(&doc, l));
        let was = show(&s);
        whole(&mut s, row(f, Y, 2, 0.04), &format!("A6 product {what}"));
        println!("   {was} -> {}", show(&s));
        let (doc2, copy) = place(&doc, l, [0.0, 0.0, 0.3]);
        let mut s = session(&slot(&doc2, copy));
        whole(&mut s, row(f, Y, 2, 0.04), &format!("A6 a copy of {what}"));
    }
    // A drill list.
    let mut s = session(&doc);
    let block = common::xy_box_in(&mut s, [0.6, 0.6, 0.005]);
    let (doc, block) = place(s.committed_doc(), block, [0.0, 0.0, 0.002]);
    let (doc, l) = list(&doc, vec![all(f)]);
    let (doc, x) = common::inserted(
        &doc,
        Node::Subtract {
            from: plain(block),
            tool: Bodies::Spelled(vec![one(l)]),
        },
        t(),
    );
    let mut s = session(&slot(&doc, x));
    whole(
        &mut s,
        row(f, Y, 2, 0.04),
        "A6 block - […P] (1800 less 3 of 2, then 6)",
    );
}

/// The gestures on the members of a grid: picks, a delete, each member.
#[test]
fn a7_members() {
    let (mut s, _, f) = a_row([0.0; 3], 3, 0.05);
    let g = does(&mut s, row(f, Y, 2, 0.04), "A7 a grid").expect("lands");
    let doc = s.committed_doc();
    for body in 0..6 {
        println!(
            "   body {body} is member {:?}",
            viewer::world::seat_member(doc, g, body)
        );
    }
    let ev = s.evaluation().expect("landed");
    let out = doc.output(g, 0).expect("out");
    let edges: Vec<_> = pncad::select::all_edges(ev, g)
        .into_iter()
        .filter(|n| {
            pncad::select::member_entity(ev, out, n).is_some_and(|(at, _)| at == [2, 1])
                && format!("{n:?}").contains("LateralEdge")
        })
        .collect();
    println!("   member [2,1] has {} upright edges", edges.len());
    let edge = edges[0].clone();
    let mut p = session(&slot(s.committed_doc(), g));
    let op = SessionOp::AddChamfer {
        target: g,
        distance: len(0.002),
        selection: vec![edge],
    };
    if let Some(ch) = whole(
        &mut p,
        op,
        "A7 member [2,1] chamfered, the grid in the product",
    ) {
        println!("   the chamfer alone {}", alone(&p, ch));
        whole(&mut p, row(g, Z, 2, 0.03), "A7 that grid patterned after");
    }
    // Deletes: the grid, then the row under it.
    for n in [g, f] {
        let mut s = session(&slot(s.committed_doc(), g));
        let out = s.perform(SessionOp::DeleteNode { node: n });
        s.pump();
        println!(
            "== A7 delete {}: {}; product {}; left {:?}; row {}",
            if n == g { "the grid" } else { "the row" },
            out.refusal
                .map_or_else(|| "lands".into(), |r| r.to_string()),
            vol(&s),
            names(s.committed_doc()),
            s.committed_doc()
                .node(f)
                .map_or_else(|| "gone".into(), |_| said(&s, f))
        );
        println!(
            "   findings {:?}",
            s.checks().map(|r| r
                .findings
                .iter()
                .map(|f| format!("{:?}", f.evidence)
                    .chars()
                    .take(80)
                    .collect::<String>())
                .collect::<Vec<_>>())
        );
    }
}

/// How long the measure and the press take for a large grid.
#[test]
fn a8_large() {
    let (mut s, _, f) = a_row([0.0; 3], 20, 0.05);
    let clock = std::time::Instant::now();
    println!(
        "== A8 a row of 20 measured {:?} in {:?}",
        s.step_clear_of(&f.into()).map_err(|r| r.to_string()),
        clock.elapsed()
    );
    let clock = std::time::Instant::now();
    let g = does(&mut s, row(f, Y, 20, 0.04), "A8 20 by 20").expect("lands");
    println!("   pressed and run in {:?}", clock.elapsed());
    let clock = std::time::Instant::now();
    println!(
        "   the grid measured {:?} in {:?}",
        s.step_clear_of(&g.into()).map_err(|r| r.to_string()),
        clock.elapsed()
    );
}

/// What a plain pattern does where a grid does the same, to compare.
#[test]
fn b1_beside_a_plain_pattern() {
    // Delete of a pattern that took its body's place in the product.
    let (s, body, _) = a_row([0.0; 3], 1, 0.05);
    let mut s = session(&slot(s.committed_doc(), body));
    let p = does(
        &mut s,
        row(body, X, 3, 0.05),
        "B1 a body in the product, patterned",
    )
    .expect("lands");
    println!("   product {}", vol(&s));
    does(
        &mut s,
        SessionOp::DeleteNode { node: p },
        "B1 that pattern deleted",
    );
    println!(
        "   product {}; names {:?}",
        vol(&s),
        names(s.committed_doc())
    );
    // A plain pattern of one member that the product lists.
    let (s, _, f) = a_row([0.0; 3], 3, 0.05);
    let (doc, l) = list(
        s.committed_doc(),
        vec![Spell::One(at(f, &[1])), Spell::One(at(f, &[2]))],
    );
    let mut s = session(&slot(&doc, l));
    whole(
        &mut s,
        row(Operand::source(at(f, &[1])), Y, 2, 0.04),
        "B1 product [P1, P2]: member 1 patterned",
    );
}

/// A number typed at the grid's own copy of the row's count.
#[test]
fn b2_the_grids_copy_of_the_count() {
    let (mut s, _, f) = a_row([0.0; 3], 3, 0.05);
    let g = does(&mut s, row(f, Y, 2, 0.04), "B2 a grid").expect("lands");
    let keys = s
        .committed_doc()
        .node_reach(g)
        .chain()
        .expect("keys")
        .to_vec();
    for &k in &keys {
        println!(
            "   the panel's row of {}: {:?}",
            viewer::nodes::spelled_var(&s.committed_doc().spoken_var(k)),
            viewer::props::index_count_row(s.committed_doc(), k).map(|r| r.definition.formula)
        );
    }
    for n in [2, 5] {
        println!(
            "== B2 {n} typed there: {}; row {:?}; grid {}",
            set(&mut s, keys[0], n),
            corners(&s, f).map(|c| c.len()),
            corners(&s, g).map_or_else(|e| format!("ERROR {e}"), |c| c.len().to_string())
        );
    }
    println!(
        "   findings {:?}",
        s.checks().map(|r| r
            .findings
            .iter()
            .map(|f| format!("{:?}", f.evidence)
                .chars()
                .take(80)
                .collect::<String>())
            .collect::<Vec<_>>())
    );
}

/// Each member split or cut in one space, then patterned.
#[test]
fn b3_families_that_are_no_copies() {
    let mut s = common::inline_without_door(Doc::empty_derived("rv", t()), t());
    let raw = common::xy_box_in(&mut s, [0.02, 0.02, 0.01]);
    s.pump();
    let f = does(&mut s, row(raw, X, 3, 0.05), "B3 a row in its own space").expect("lands");
    let plane = common::cut_across(&s, raw, 0.005);
    let split = does(
        &mut s,
        SessionOp::EachMember(EachMember::Split {
            target: f.into(),
            plane: plane.clone(),
        }),
        "B3 each split",
    );
    if let Some(split) = split {
        for read in [
            Operand::Node(split),
            Operand::Output {
                node: split,
                port: 0,
            },
        ] {
            println!(
                "   the measure: {:?}",
                s.step_clear_of(&read).map_err(|r| r.to_string())
            );
            does(&mut s, row(read, Y, 2, 0.04), "B3 it patterned");
        }
    }
    let mirror = does(
        &mut s,
        SessionOp::EachMember(EachMember::Mirror {
            body: f.into(),
            plane,
        }),
        "B3 each mirrored",
    );
    if let Some(m) = mirror {
        does(&mut s, row(m, Y, 2, 0.04), "B3 the images patterned");
    }
    let doc = s.committed_doc().clone();
    let (doc, shell) =
        common::inserted(&doc, Node::shell(at(f, &[1]), len(0.002), Vec::new()), t());
    let mut s = session(&doc);
    whole(
        &mut s,
        row(shell, Y, 2, 0.04),
        "B3 the shell of one member patterned",
    );
}

/// A pick through a copy of the group that shows the row.
#[test]
fn b4_a_pick_through_a_group() {
    let (s, _, f) = a_row([0.0; 3], 3, 0.05);
    let (doc, l) = list(s.committed_doc(), vec![all(f)]);
    let (doc, copy) = place(&doc, l, [0.0, 0.0, 0.3]);
    let of = vec![doc.output(f, 0).expect("the row")];
    let (doc, un) = common::inserted(
        &doc,
        Node::Union {
            members: Bodies::Spelled(vec![one(Operand::pick(Operand::Node(copy), of))]),
        },
        t(),
    );
    let mut s = session(&slot(&doc, un));
    println!("   product {}  {:?}", vol(&s), error(&s, un));
    whole(
        &mut s,
        row(f, Y, 2, 0.04),
        "B4 the row, while a union reads it as a piece of a copy",
    );
}

/// `copies` renamed: both patterns read it still.
#[test]
fn b5_renamed() {
    let (mut s, _, f) = a_row([0.0; 3], 3, 0.05);
    let g = does(&mut s, row(f, Y, 2, 0.04), "B5 a grid").expect("lands");
    let copies = common::var_of(s.committed_doc(), "copies");
    does(
        &mut s,
        SessionOp::RenameVar {
            var: copies,
            name: Some(VarName::new("bosses").expect("a name")),
        },
        "B5 renamed bosses",
    );
    println!(
        "   bosses = 5: {}; row {:?}, grid {:?}",
        set(&mut s, copies, 5),
        corners(&s, f).map(|c| c.len()),
        corners(&s, g).map(|c| c.len())
    );
    whole(&mut s, row(f, Z, 2, 0.04), "B5 a second grid of that row");
    println!("   names {:?}", names(s.committed_doc()));
}

fn without(f: RecipeNodeId, keys: &[&[i64]]) -> Entry {
    let less = keys
        .iter()
        .map(|key| key.iter().map(|&i| Formula::count(i)).collect())
        .collect();
    Spell::less(BodyRead::plain(Operand::Node(f)), less)
}
fn m(f: RecipeNodeId, key: &[i64]) -> Entry {
    Spell::One(at(f, key))
}
fn fused(input: RecipeNodeId, axis: TargetAxis, count: i64, spacing: f64) -> SessionOp {
    let SessionOp::AddPattern { input, count, rule } = row(input, axis, count, spacing) else {
        unreachable!("a pattern")
    };
    SessionOp::AddFusedPattern { input, count, rule }
}
/// What the lists get in each case: a second pattern, then a third of that.
#[test]
fn c1_partial_lists() {
    let (s, _, f) = a_row([0.0; 3], 3, 0.05);
    let doc = s.committed_doc().clone();
    let (doc, loose) = place(&doc, f_raw(&s, f), [0.0, 0.3, 0.0]);
    let shell = |doc: &D, i: i64| {
        common::inserted(doc, Node::shell(at(f, &[i]), len(0.002), Vec::new()), t())
    };
    let (doc, sh0) = shell(&doc, 0);
    let (doc, sh1) = shell(&doc, 1);
    let union = |doc: &D, v: Vec<Entry>| {
        common::inserted(
            doc,
            Node::Union {
                members: Bodies::Spelled(v),
            },
            t(),
        )
    };
    let (doc, u0) = union(&doc, vec![m(f, &[0]), one(loose)]);
    let (doc, u01) = union(&doc, vec![m(f, &[0]), m(f, &[1])]);
    let (doc, bit) = place(&doc, f_raw(&s, f), [0.01, 0.01, 0.0]);
    let (doc, cut0) = common::inserted(
        &doc,
        Node::Subtract {
            from: at(f, &[0]),
            tool: Bodies::Spelled(vec![one(bit)]),
        },
        t(),
    );
    let (doc, sec0) = common::inserted(
        &doc,
        Node::Intersect {
            members: Bodies::Spelled(vec![m(f, &[0]), one(bit)]),
        },
        t(),
    );
    let (doc, away) =
        common::inserted(&doc, common::world_place(Operand::source(at(f, &[0]))), t());
    let doc = drawn::pinned(doc, away, &drawn::translated([0.0, 0.0, 0.2]));
    let (doc, again) =
        common::inserted(&doc, common::world_place(Operand::source(at(f, &[0]))), t());
    let doc = drawn::pinned(doc, again, &drawn::translated([0.0; 3]));
    let (doc, copy_sh) = place(&doc, sh0, [0.0, 0.0, 0.2]);
    let (doc, inner) = list(&doc, vec![without(f, &[&[1]])]);
    let (doc, inner_sh) = list(&doc, vec![one(sh1)]);
    let cases: Vec<(&str, Vec<Entry>)> = vec![
        ("[P1,P2,d] 12->20", vec![m(f, &[1]), m(f, &[2]), one(loose)]),
        (
            "[src P1,d] 8->12",
            vec![one(Operand::source(at(f, &[1]))), one(loose)],
        ),
        (
            "[P0,sh1,P2] 8s->16s",
            vec![m(f, &[0]), one(sh1), m(f, &[2])],
        ),
        ("[P less 1, sh1] 8s->?", vec![without(f, &[&[1]]), one(sh1)]),
        (
            "[P less 1, d] 12->20",
            vec![without(f, &[&[1]]), one(loose)],
        ),
        (
            "[P less 0,1, sh1]",
            vec![without(f, &[&[0], &[1]]), one(sh1)],
        ),
        ("[P less 0, P0 u d]", vec![without(f, &[&[0]]), one(u0)]),
        (
            "[P less 0,1, P0 u P1]",
            vec![without(f, &[&[0], &[1]]), one(u01)],
        ),
        ("[P less 0, P0 - bit]", vec![without(f, &[&[0]]), one(cut0)]),
        ("[P less 0, P0 n bit]", vec![without(f, &[&[0]]), one(sec0)]),
        (
            "[P less 0, P0 moved up]",
            vec![without(f, &[&[0]]), one(away)],
        ),
        (
            "[P less 0, a copy on P0]",
            vec![without(f, &[&[0]]), one(again)],
        ),
        (
            "[P less 0, sh0 moved up]",
            vec![without(f, &[&[0]]), one(copy_sh)],
        ),
        ("[[P less 1], sh1]", vec![one(inner), one(sh1)]),
        (
            "[P less 1, [sh1]]",
            vec![without(f, &[&[1]]), one(inner_sh)],
        ),
        ("[P0 moved up, d]", vec![one(away), one(loose)]),
        ("[P0 moved up, P1]", vec![one(away), m(f, &[1])]),
        ("[sh1 alone]", vec![one(sh1)]),
        ("[P1, sh0]", vec![m(f, &[1]), one(sh0)]),
        ("[P0 u d, P1, P2]", vec![one(u0), m(f, &[1]), m(f, &[2])]),
    ];
    for (what, entries) in cases {
        let (doc, l) = list(&doc, entries);
        let doc = slot(&doc, l);
        let mut s = session(&doc);
        println!("\n   said {:?}", s.copies_written_out(&f.into()));
        let Some(g) = whole(&mut s, row(f, Y, 2, 0.04), &format!("C1 {what}")) else {
            continue;
        };
        println!("   said of the grid {:?}", s.copies_written_out(&g.into()));
        whole(
            &mut s,
            row(g, Z, 2, 0.05),
            "C1   a third pattern, of that grid",
        );
        let mut s = session(&doc);
        whole(&mut s, fused(f, Y, 2, 0.04), "C1   fused");
    }
}

/// A count changed after a partial list was taken over.
#[test]
fn c2_counts_after() {
    for (what, less) in [("[P1,P2,d]", false), ("[P less 0, d]", true)] {
        let (s, _, f) = a_row([0.0; 3], 3, 0.05);
        let (doc, loose) = place(s.committed_doc(), f_raw(&s, f), [0.0, 0.3, 0.0]);
        let entries = if less {
            vec![without(f, &[&[0]]), one(loose)]
        } else {
            vec![m(f, &[1]), m(f, &[2]), one(loose)]
        };
        let (doc, l) = list(&doc, entries);
        let mut s = session(&slot(&doc, l));
        println!("\n   {what}: said {:?}", s.copies_written_out(&f.into()));
        let g = whole(&mut s, row(f, Y, 2, 0.04), "C2").expect("lands");
        let k = common::var_of(s.committed_doc(), "k2");
        for n in [3, 1] {
            let told = set(&mut s, k, n);
            println!(
                "   the grid's count {n}: {told}; {} {:?}",
                vol(&s),
                error(&s, l)
            );
            offers(&mut s, l);
            s.perform(SessionOp::Undo);
            s.pump();
        }
        let copies = common::var_of(s.committed_doc(), "copies");
        for n in [4, 2] {
            let told = set(&mut s, copies, n);
            println!("   copies {n}: {told}; {} {:?}", vol(&s), error(&s, l));
            offers(&mut s, l);
            s.perform(SessionOp::Undo);
            s.pump();
        }
    }
}
fn offers(s: &mut DocSession, n: RecipeNodeId) -> Vec<SessionOp> {
    let rows = s.tried_out(DocSession::node_rows);
    let mut ops = Vec::new();
    for offer in &common::row_of(&rows, n).offers {
        if let viewer::recourse::Offer::Commit(offer) = offer {
            println!("      offer {:?}", offer.label);
            ops.push(offer.op.clone());
        } else {
            println!("      an offer that is no commit");
        }
    }
    ops
}
fn typed(s: &mut DocSession, var: VarId, text: &str) {
    let out = s.perform(SessionOp::SetVariableText {
        var,
        text: text.into(),
    });
    s.pump();
    println!(
        "   typed {text:?}: {}",
        out.refusal.map_or_else(|| "set".into(), |r| r.to_string())
    );
}
/// "Set copies to N": the number and the variable.
#[test]
fn c3_the_offer() {
    let sizes = |s: &DocSession, all: &[RecipeNodeId]| -> Vec<Option<usize>> {
        all.iter()
            .map(|&n| viewer::world::members_of(s.committed_doc(), n).map(|m| m.len()))
            .collect()
    };
    let press = |s: &mut DocSession, n: RecipeNodeId, all: &[RecipeNodeId]| {
        println!("   {:?} {:?}", sizes(s, all), error(s, n));
        for op in offers(s, n) {
            let out = s.perform(op);
            s.pump();
            println!(
                "      pressed: {:?} {:?} {:?} names {:?}",
                out.refusal.map(|r| r.to_string()),
                sizes(s, all),
                all.iter().map(|&n| error(s, n)).collect::<Vec<_>>(),
                names(s.committed_doc())
            );
        }
    };
    // Two grids and a second row share the variable.
    let (mut s, body, f) = a_row([0.0; 3], 3, 0.05);
    let g = does(&mut s, row(f, Y, 2, 0.04), "C3 grid").expect("lands");
    let h = does(&mut s, row(f, Z, 2, 0.04), "C3 second grid").expect("lands");
    let r = does(&mut s, row(body, Y, 3, 0.05), "C3 a second row").expect("lands");
    let kr = index(&s, r);
    typed(&mut s, kr, "copies");
    let k = index(&s, f);
    set(&mut s, k, 2);
    press(&mut s, g, &[f, g, h, r]);
    println!("   the second grid now: {:?}", error(&s, h));
    // The grid's own copy of the count typed larger.
    let (mut s, _, f) = a_row([0.0; 3], 3, 0.05);
    let g = does(&mut s, row(f, Y, 2, 0.04), "C3 grid, k1 typed 5").expect("lands");
    let k1 = common::var_of(s.committed_doc(), "k1");
    set(&mut s, k1, 5);
    press(&mut s, g, &[f, g]);
    // A grid of a grid, the row and then the grid's own count smaller.
    for of_grid in [false, true] {
        let (mut s, _, f) = a_row([0.0; 3], 3, 0.05);
        let g = does(&mut s, row(f, Y, 3, 0.04), "C3 grid of a grid").expect("lands");
        let h = does(&mut s, row(g, Z, 2, 0.04), "C3   third").expect("lands");
        println!("   names {:?}", names(s.committed_doc()));
        let var = if of_grid {
            common::var_of(s.committed_doc(), "k2")
        } else {
            index(&s, f)
        };
        set(&mut s, var, 2);
        println!("   g {:?}", error(&s, g));
        press(&mut s, if of_grid { h } else { g }, &[f, g, h]);
        println!("   h {:?}", error(&s, h));
        offers(&mut s, h);
    }
    // `copies` is a formula.
    for formula in ["2 * 3", "n", "n + 1"] {
        let (s, _, f) = a_row([0.0; 3], 3, 0.05);
        let def = VarDecl::Free(pncad::document::FreeVar::Count { value: 4 });
        let name = VarName::new("n").expect("a name");
        let doc =
            pncad::document::apply(s.committed_doc(), &DocEdit::DeclareVar { name, def }, t());
        let mut s = session(&doc.expect("declared").doc);
        let k = index(&s, f);
        typed(&mut s, k, formula);
        let g = does(&mut s, row(f, Y, 2, 0.04), "C3 a formula").expect("lands");
        set(&mut s, k, 2);
        press(&mut s, g, &[f, g]);
    }
}
/// "Unite them into one body first", for each family that is no copies.
#[test]
fn c4_unite_first() {
    let mut s = common::inline_without_door(Doc::empty_derived("rv", t()), t());
    let raw = common::xy_box_in(&mut s, [0.02, 0.02, 0.01]);
    s.pump();
    let f = does(&mut s, row(raw, X, 3, 0.05), "C4 a row in its own space").expect("lands");
    let plane = common::cut_across(&s, raw, 0.005);
    for (what, op) in [
        (
            "mirror",
            SessionOp::EachMember(EachMember::Mirror {
                body: f.into(),
                plane: plane.clone(),
            }),
        ),
        (
            "split",
            SessionOp::EachMember(EachMember::Split {
                target: f.into(),
                plane: plane.clone(),
            }),
        ),
    ] {
        let mut s = session(s.committed_doc());
        let Some(e) = does(&mut s, op, &format!("C4 {what} each")) else {
            continue;
        };
        does(&mut s, row(e, Y, 2, 0.04), "C4   a pattern of it");
        println!(
            "   step_clear {:?}",
            s.step_clear_of(&e.into()).map_err(|r| r.to_string())
        );
        for port in 0..s.committed_doc().outputs(e).len() {
            let mut s = session(s.committed_doc());
            let op = SessionOp::AddBoolean {
                spec: BooleanSpec::Union(vec![BodyRead::plain(Operand::Output {
                    node: e,
                    port: u8::try_from(port).expect("a port"),
                })]),
                relates: Vec::new(),
            };
            if let Some(u) = does(&mut s, op, &format!("C4   output {port} united")) {
                println!("   {:?}", error(&s, u));
                println!(
                    "   step_clear {:?}",
                    s.step_clear_of(&u.into()).map_err(|r| r.to_string())
                );
                whole(&mut s, row(u, Y, 2, 0.04), "C4   the union patterned");
            }
        }
    }
}

/// What the sentence before the press costs, as the pane asks it each frame.
#[test]
fn c5_each_frame() {
    for n in [3, 50, 200, 400] {
        let (s, _, f) = a_row([0.0; 3], n, 0.05);
        let written: Vec<Entry> = (0..n - 1).map(|i| m(f, &[i])).collect();
        let others: Vec<Entry> = vec![without(f, &[&[0]])];
        for (what, entries) in [("written out", written), ("less one", others)] {
            let (doc, l) = list(s.committed_doc(), entries);
            let mut s = session(&slot(&doc, l));
            let time = |f: &mut dyn FnMut()| {
                let at = std::time::Instant::now();
                f();
                at.elapsed().as_secs_f64() * 1e3
            };
            let says = time(&mut || drop(s.copies_written_out(&f.into())));
            let press = time(&mut || drop(s.perform(row(f, Y, 5, 0.04))));
            println!("   {n} {what}: said in {says:.2} ms, pressed in {press:.1} ms");
        }
    }
}
