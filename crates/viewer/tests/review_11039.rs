//! Reviewer probes for PR 11039, a split of each member drawn: they print,
//! and judge nothing.
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common::{self, drawn, len, session_insert};
use pncad::document::{
    Bodies, BodyRead, Doc, DocEdit, Formula, Node, Operand, ProfileProgram, RecipeNodeId, Spell,
    TargetAxis, VarId,
};
use pncad::geom_core::Tol;
use pncad::select::Resolution;
use viewer::props::SlotValue;
use viewer::session::{
    BooleanSpec, DocSession, EachMember, PatternDirection, PatternRuleSpec, SessionOp, ToolPlane,
};
use viewer::world::{half_at, half_body};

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

fn alone(s: &DocSession, n: RecipeNodeId) -> String {
    vol(&session(&slot(s.committed_doc(), n)))
}

fn error(s: &DocSession, n: RecipeNodeId) -> Option<String> {
    let (_, ev) = s.landed_pair()?;
    ev.node_error(n)
        .map(|e| e.to_string().chars().take(260).collect())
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

fn f_raw(s: &DocSession, f: RecipeNodeId) -> RecipeNodeId {
    let mut n = f;
    while let Some(read) = viewer::world::made_of(s.committed_doc(), n).first() {
        n = read.node;
    }
    n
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

/// A box in the world and a row of `n` of it along `axis`.
fn a_row(axis: TargetAxis, n: i64, step: f64) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let mut s = common::inline_without_door(Doc::empty_derived("rv", t()), t());
    let raw = common::xy_box_in(&mut s, [0.02, 0.02, 0.01]);
    let (doc, body) = place(s.committed_doc(), raw, [0.0; 3]);
    let mut s = session(&doc);
    let family = session_insert(&mut s, row(body, axis, n, step));
    s.pump();
    (s, body, family)
}
fn split(target: impl Into<Operand>, plane: ToolPlane) -> SessionOp {
    SessionOp::EachMember(EachMember::Split {
        target: target.into(),
        plane,
    })
}
fn half(split: RecipeNodeId, port: u8) -> Operand {
    Operand::Output { node: split, port }
}
/// What the product lists: the kind of node, and the bodies shown.
fn shown(s: &DocSession) -> String {
    let doc = s.committed_doc();
    viewer::lists::of_the_product(doc)
        .iter()
        .map(|e| {
            viewer::lists::shows(doc, RecipeNodeId::WORLD, &e.reads).map_or_else(
                || "?".into(),
                |r| {
                    let kind: String = format!("{:?}", doc.node(r.node))
                        .chars()
                        .skip(5)
                        .take_while(|c| c.is_alphanumeric())
                        .collect();
                    format!("{kind}{:?}", r.covers)
                },
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}
/// The bodies of `n` that the viewport draws, of its first `of`.
fn seen(s: &DocSession, n: RecipeNodeId, of: u32) -> Vec<u32> {
    let index = common::plate_index(s);
    if !index.undrawn().is_empty() {
        println!("   UNDRAWN {:?}", index.undrawn());
    }
    (0..of)
        .filter(|&b| !index.ids_in(n, b).is_empty())
        .collect()
}
/// `op` pressed: volume, lists, reopen, undo; left pressed.
fn whole(s: &mut DocSession, op: SessionOp, what: &str) -> Option<RecipeNodeId> {
    let before = s.committed_doc().clone();
    let was = (vol(s), shown(s));
    let made = does(s, op, what);
    if s.committed_doc().bit_eq(&before) {
        return made;
    }
    let (now, after) = (vol(s), s.committed_doc().clone());
    let dir = common::tempdir("rv11039");
    let path = dir.join("a.pncad");
    assert!(s.perform(SessionOp::Save(path.clone())).refusal.is_none());
    let mut r = common::inline_without_door(Doc::empty_derived("elsewhere", t()), t());
    r.perform(SessionOp::Open(path));
    r.pump();
    let same = r.committed_doc().bit_eq(&after) && vol(&r) == now && shown(&r) == shown(s);
    std::fs::remove_dir_all(&dir).expect("rm");
    s.perform(SessionOp::Undo);
    s.pump();
    let undone = s.committed_doc().bit_eq(&before);
    s.perform(SessionOp::Redo);
    s.pump();
    println!(
        "   {} -> {now}; reopen same {same}; undo exact {undone}\n   {} -> {}",
        was.0,
        was.1,
        shown(s)
    );
    made
}

/// Every reader of a half's index, asked of every half: they agree or not.
#[test]
fn e1_one_index() {
    let (s, body, f) = a_row(X, 3, 0.05);
    let mut s = session(&slot(s.committed_doc(), f));
    let plane = common::cut_across(&s, body, 0.004);
    let sp = whole(&mut s, split(f, plane), "E1 a split of each").expect("lands");
    let index = common::plate_index(&s);
    // Paint a face of each half, in the half's own read.
    let mut doc = s.committed_doc().clone();
    let mut painted = Vec::new();
    for member in 0..3u32 {
        let x = 0.05 * f64::from(member);
        for (port, ray) in (0u8..).zip([common::down_at(x, 0.0), common::up_at(x, 0.0)]) {
            let met = common::displayed_face_at(&s, &index, &ray);
            let (_, eval) = s.landed_pair().expect("landed");
            let want = half_body(member, port);
            let found = viewer::nodes::pick_resolution(&doc, eval, met.node, met.body, &met.name);
            let says = match found {
                Resolution::Resolved(r) => format!("{} of {:?}", r.entity.body, r.node == sp),
                other => format!("{other:?}").chars().take(120).collect(),
            };
            let lit = viewer::marks::highlight(
                &index,
                &viewer::session::Selection::Face(met.clone()),
                None,
            )
            .selected;
            let on: Vec<u32> = (0..6)
                .filter(|&b| index.ids_in(sp, b).contains(&lit))
                .collect();
            println!(
                "   member {member} port {port}: picked body {}, want {want}; resolve says body {says}; lit is on {on:?}; said {:?}; seat {:?}",
                met.body,
                viewer::nodes::spelled_body(&doc, met.node, met.body),
                viewer::world::seat_member(&doc, met.node, met.body).map(|x| x.1),
            );
            let read = doc.read_of_body(sp, met.body).expect("a read");
            doc = common::edited(
                &doc,
                DocEdit::SetAppearance {
                    body: read,
                    name: met.name.clone(),
                    attr: editor_core::appearance::Attr::Color(
                        editor_core::appearance::Rgba8::opaque(10, 20, want as u8),
                    ),
                },
                t(),
            )
            .0;
            painted.push(want);
        }
    }
    let s = session(&doc);
    let (_, eval) = s.landed_pair().expect("landed");
    println!("   losses {:?}", eval.appearance.losses.len());
    for (ent, attrs) in eval.appearance.resolved.get(&sp).into_iter().flatten() {
        println!(
            "   painted (the last number is the half meant): body {} {attrs:?}",
            ent.body
        );
    }
}

/// Lists: whole, less one, single members, a group, a list outside the
/// product; then a delete, by volume.
#[test]
fn e2_lists() {
    let (s, body, f) = a_row(X, 3, 0.05);
    let raw = f_raw(&s, f);
    let (doc, d) = place(s.committed_doc(), raw, [0.0, 0.3, 0.0]);
    for (what, entries) in [
        ("[…P, d] 16", vec![all(f), one(d)]),
        ("[…P less 1, d] 12", vec![without(f, &[&[1]]), one(d)]),
        ("[P1, P2, d] 12", vec![m(f, &[1]), m(f, &[2]), one(d)]),
        ("[…P] 12", vec![all(f)]),
        ("[P1] 4", vec![m(f, &[1])]),
    ] {
        let (doc, l) = list(&doc, entries.clone());
        let (grouped, g) = list(&doc, vec![one(l)]);
        let (copied, c) = place(&doc, l, [0.0, 0.0, 0.3]);
        let (aside, other) = list(&doc, vec![one(d)]);
        for (way, doc, p) in [
            ("in the slot", doc, l),
            ("in a group", grouped, g),
            ("in a placed copy", copied, c),
            ("outside the product", aside, other),
        ] {
            let mut s = session(&slot(&doc, p));
            let plane = common::cut_across(&s, body, 0.004);
            let Some(sp) = whole(&mut s, split(f, plane), &format!("E2 {what}, {way}")) else {
                continue;
            };
            println!(
                "   the list alone {}; drawn {:?}",
                alone(&s, l),
                seen(&s, sp, 6)
            );
            whole(&mut s, SessionOp::DeleteNode { node: sp }, "E2   deleted");
        }
    }
}

/// Members that the plane misses, a family of one, counts and steps
/// changed later.
#[test]
fn e3_missed() {
    // Boxes at z 0..10, 20..30, 40..50 mm; the plane at 25 cuts the second.
    for (what, entries) in [
        ("[…P]", None),
        ("[…P less 1]", Some(vec![1i64])),
        ("[P0, P2]", Some(vec![])),
    ] {
        let (s, body, f) = a_row(Z, 3, 0.02);
        let entries = match entries {
            None => vec![all(f)],
            Some(less) if !less.is_empty() => vec![without(f, &[&less])],
            Some(_) => vec![m(f, &[0]), m(f, &[2])],
        };
        let (doc, l) = list(s.committed_doc(), entries);
        let mut s = session(&slot(&doc, l));
        let plane = common::cut_across(&s, body, 0.025);
        let Some(sp) = whole(
            &mut s,
            split(f, plane),
            &format!("E3 {what}, one cut of three"),
        ) else {
            continue;
        };
        println!("   error {:?}; drawn {:?}", error(&s, l), seen(&s, sp, 6));
        let k = index(&s, f);
        for n in [5, 2, 1] {
            let told = set(&mut s, k, n);
            println!(
                "   count {n}: {told}; {}; split {:?}; list {:?}; drawn {:?}",
                vol(&s),
                error(&s, sp),
                error(&s, l),
                seen(&s, sp, 10)
            );
            s.perform(SessionOp::Undo);
            s.pump();
        }
        whole(&mut s, SessionOp::DeleteNode { node: sp }, "E3   deleted");
    }
    // A plane that misses all of them, and one that cuts all.
    for by in [0.5, -0.5] {
        let (s, body, f) = a_row(X, 3, 0.05);
        let mut s = session(&slot(s.committed_doc(), f));
        let plane = common::cut_across(&s, body, by);
        if let Some(sp) = whole(&mut s, split(f, plane), &format!("E3 the plane at {by}")) {
            println!("   drawn {:?}", seen(&s, sp, 6));
            for port in [0, 1] {
                let mut s = session(s.committed_doc());
                let op = SessionOp::AddBoolean {
                    spec: BooleanSpec::Union(vec![BodyRead::plain(half(sp, port))]),
                    relates: Vec::new(),
                };
                if let Some(u) = whole(&mut s, op, &format!("E3   port {port} united")) {
                    println!("   {:?}", error(&s, u));
                }
            }
        }
    }
    // A family of one, whole and by its member.
    for single in [false, true] {
        let (s, body, f) = a_row(X, 1, 0.05);
        let entries = vec![if single { m(f, &[0]) } else { all(f) }];
        let (doc, l) = list(s.committed_doc(), entries);
        let mut s = session(&slot(&doc, l));
        let plane = common::cut_across(&s, body, 0.004);
        let what = format!("E3 a family of one, by its member {single}");
        let Some(sp) = whole(&mut s, split(f, plane), &what) else {
            continue;
        };
        println!("   drawn {:?}", seen(&s, sp, 2));
        let k = index(&s, f);
        println!("   count 3: {}; {}", set(&mut s, k, 3), vol(&s));
        println!("   drawn {:?}; {}", seen(&s, sp, 6), shown(&s));
    }
}

/// What is made of the halves: each cut, split again, one taken, a copy.
#[test]
fn e4_halves_used() {
    let start = || {
        let (s, body, f) = a_row(X, 3, 0.05);
        let raw = f_raw(&s, f);
        // A drill of 1 cm2 through the corner of member 0 alone: it is at
        // each member, moved with none.
        let (doc, drill) = place(s.committed_doc(), raw, [0.01, 0.01, 0.0]);
        let (doc, l) = list(&doc, vec![all(f)]);
        let mut s = session(&slot(&doc, l));
        let plane = common::cut_across(&s, body, 0.004);
        let sp = whole(&mut s, split(f, plane), "E4 split").expect("lands");
        (s, body, sp, drill)
    };
    for port in [0u8, 1] {
        let (mut s, _, sp, drill) = start();
        let op = SessionOp::EachMember(EachMember::Subtract {
            from: half(sp, port),
            tool: vec![plain(drill)],
            relates: Vec::new(),
        });
        println!("   (the drill meets 1 cm2 of member 0: 0.6 above, 0.4 below)");
        if let Some(c) = whole(&mut s, op, &format!("E4 each half {port} cut")) {
            println!(
                "   drawn {:?} of the split, {:?} of the cut",
                seen(&s, sp, 6),
                seen(&s, c, 3)
            );
        }
        let (mut s, body, sp, _) = start();
        let height = if port == 0 { 0.007 } else { 0.002 };
        let plane = common::cut_across(&s, body, height);
        if let Some(c) = whole(
            &mut s,
            split(half(sp, port), plane),
            &format!("E4 each half {port} split again"),
        ) {
            println!(
                "   drawn {:?} of the first, {:?} of the second",
                seen(&s, sp, 6),
                seen(&s, c, 6)
            );
            whole(
                &mut s,
                SessionOp::DeleteNode { node: c },
                "E4   the second deleted",
            );
        }
        for member in [0i64, 1, 2] {
            let (mut s, _, sp, drill) = start();
            let read = BodyRead::indexed(half(sp, port), vec![Formula::count(member)]);
            let op = SessionOp::AddBoolean {
                spec: BooleanSpec::Subtract {
                    from: read.clone(),
                    tool: vec![plain(drill)],
                },
                relates: Vec::new(),
            };
            let what = format!("E4 half {port} of member {member} cut");
            if let Some(c) = whole(&mut s, op, &what) {
                println!(
                    "   drawn {:?} of the split; cut alone {}",
                    seen(&s, sp, 6),
                    alone(&s, c)
                );
                repicks(&s, c);
                whole(
                    &mut s,
                    SessionOp::DeleteNode { node: c },
                    "E4   the cut deleted",
                );
            }
        }
    }
    // One half of one member, and another of another, united; a pattern of a
    // half; a mirror.
    let (mut s, _, sp, _) = start();
    let of = |port, i| BodyRead::indexed(half(sp, port), vec![Formula::count(i)]);
    let op = SessionOp::AddBoolean {
        spec: BooleanSpec::Union(vec![of(0, 1), of(1, 2)]),
        relates: Vec::new(),
    };
    if let Some(u) = whole(&mut s, op, "E4 above[1] and below[2] united (2.4 + 1.6)") {
        println!("   alone {}; drawn {:?}", alone(&s, u), seen(&s, sp, 6));
        repicks(&s, u);
    }
    let (mut s, _, sp, _) = start();
    does(
        &mut s,
        row(half(sp, 0), Y, 2, 0.05),
        "E4 the upper halves patterned",
    );
    // Out of the product and back in, half by half.
    for body in 0..6u32 {
        let (mut s, _, sp, _) = start();
        println!("   half {:?}", half_at(body));
        whole(
            &mut s,
            SessionOp::TakeFromProduct {
                node: sp,
                body: Some(body),
            },
            &format!("E4 body {body} taken out"),
        );
        whole(
            &mut s,
            SessionOp::AddToProduct {
                node: sp,
                body: Some(body),
            },
            &format!("E4 body {body} put back"),
        );
    }
}

/// A grid's split.
#[test]
fn e5_a_grid() {
    let (s, body, f) = a_row(X, 3, 0.05);
    let mut s = session(&slot(s.committed_doc(), f));
    let g = does(&mut s, row(f, Y, 2, 0.05), "E5 a grid").expect("lands");
    let plane = common::cut_across(&s, body, 0.004);
    let sp = whole(&mut s, split(g, plane), "E5 split").expect("lands");
    println!("   drawn {:?}", seen(&s, sp, 12));
    let index = common::plate_index(&s);
    let (_, eval) = s.landed_pair().expect("landed");
    for (i, j) in [(0u32, 1u32), (1, 0), (2, 1)] {
        let (x, y) = (0.05 * f64::from(i), 0.05 * f64::from(j));
        for (port, ray) in (0u8..).zip([common::down_at(x, y), common::up_at(x, y)]) {
            let met = common::displayed_face_at(&s, &index, &ray);
            let on = viewer::nodes::DrawnBody::new(met.node, met.body);
            println!(
                "   ({i},{j}) port {port}: body {} (want {}), seat {:?}, named {}",
                met.body,
                half_body(i * 2 + j, port),
                viewer::world::seat_member(s.committed_doc(), met.node, met.body).map(|x| x.1),
                viewer::marks::named_at(eval, on)
                    .and_then(|at| eval.table_at(at))
                    .is_some_and(|table| table.lookup(&met.name).is_some())
            );
        }
    }
    let of = BodyRead::indexed(half(sp, 1), vec![Formula::count(2), Formula::count(1)]);
    let op = SessionOp::AddBoolean {
        spec: BooleanSpec::Union(vec![of]),
        relates: Vec::new(),
    };
    whole(&mut s, op, "E5 below[2,1] alone made a union");
    println!("   drawn {:?}", seen(&s, sp, 12));
    let copies = common::var_of(s.committed_doc(), "copies");
    for n in [4, 2] {
        let told = set(&mut s, copies, n);
        println!("   copies {n}: {told}; {}; {}", vol(&s), shown(&s));
        s.perform(SessionOp::Undo);
        s.pump();
    }
    whole(
        &mut s,
        SessionOp::DeleteNode { node: sp },
        "E5 the split deleted",
    );
}

/// A distance between a face of one member's half and one of another's,
/// and a clearance of two halves.
#[test]
fn e6_measured() {
    use pncad::document::{AssertionRelation, PairMeasure};
    use viewer::session::{AssertedClaim, AssertedSeat};
    let (s, body, f) = a_row(X, 3, 0.05);
    let mut s = session(&slot(s.committed_doc(), f));
    let plane = common::cut_across(&s, body, 0.004);
    let sp = whole(&mut s, split(f, plane), "E6 split").expect("lands");
    let index = common::plate_index(&s);
    let top = |i: f64| common::displayed_face_at(&s, &index, &common::down_at(0.05 * i, 0.0));
    let foot = |i: f64| common::displayed_face_at(&s, &index, &common::up_at(0.05 * i, 0.0));
    let (a, b) = (top(1.0), foot(2.0));
    println!("   {} and {}", a.body, b.body);
    for (bound, want) in [(0.010, "holds"), (0.011, "fails")] {
        let mut s = session(s.committed_doc());
        let made = does(
            &mut s,
            SessionOp::AddAssertion {
                a: AssertedSeat::Face(a.clone()),
                b: AssertedSeat::Face(b.clone()),
                claim: AssertedClaim::Value {
                    measure: PairMeasure::Distance,
                    relation: AssertionRelation::AtLeast,
                    bound: len(bound),
                },
            },
            &format!("E6 top of member 1 to foot of member 2 at least {bound}: {want}"),
        );
        let Some(made) = made else { continue };
        let (doc, eval) = s.landed_pair().expect("landed");
        println!(
            "   {:?} {:?}",
            error(&s, made),
            eval.usable(made).map(|v| format!("{:?}", v.payload)
                .chars()
                .take(200)
                .collect::<String>())
        );
        let _ = doc;
    }
    let _ = (
        sp,
        Bodies::<Formula>::Spelled(Vec::new()),
        DocEdit::<ProfileProgram>::SetProduct { product: None },
    );
}

/// What the re-pick tool holds as it opens on each slot of `n`: written
/// again, whether the slot reads what it read.
fn repicks(s: &DocSession, n: RecipeNodeId) {
    use viewer::combine::RepickTool;
    let doc = s.committed_doc();
    for (slot, _) in doc.node(n).expect("live").operand_rows() {
        let Some(tool) = RepickTool::aimed(doc, n, slot, t()) else {
            continue;
        };
        let tool = tool.reading(doc, s.evaluation());
        let Some(pick) = tool.reads(doc, s.evaluation()) else {
            println!("      re-pick {}: opens empty", slot.label());
            continue;
        };
        let mut again = session(doc);
        let refused = again
            .perform(SessionOp::Repick {
                node: n,
                slot,
                pick,
            })
            .refusal;
        println!(
            "      re-pick {}: refused {:?}; reads as before {}",
            slot.label(),
            refused.map(|r| r.to_string()),
            vol(&again) == vol(s) && shown(&again) == shown(s) && alone(&again, n) == alone(s, n)
        );
    }
}

/// A split of one body, and of one member, that the plane misses.
#[test]
fn e7_one_missed() {
    for by_member in [false, true] {
        for by in [0.004, 0.5] {
            let (s, body, f) = a_row(X, 3, 0.05);
            let target = if by_member {
                Operand::source(at(f, &[1]))
            } else {
                Operand::Node(body)
            };
            let of = if by_member { f } else { body };
            let mut s = session(&slot(s.committed_doc(), of));
            let plane = common::cut_across(&s, body, by);
            let op = SessionOp::AddSplit { target, plane };
            let what = format!("E7 a split of one, by member {by_member}, at {by}");
            if let Some(sp) = whole(&mut s, op, &what) {
                println!("   drawn {:?}", seen(&s, sp, 2));
            }
        }
    }
}

/// A piece of a copied list: which body the pick is said to be of.
#[test]
fn e8_a_piece_of_a_copy() {
    let (s, body, f) = a_row(X, 3, 0.05);
    let (doc, l) = list(s.committed_doc(), vec![all(f)]);
    let (doc, c) = place(&doc, l, [0.0, 0.0, 0.3]);
    let mut s = session(&slot(&doc, c));
    let say = |s: &DocSession, what: &str| {
        let index = common::plate_index(s);
        for i in 0..3 {
            let met =
                common::displayed_face_at(s, &index, &common::down_at(0.05 * f64::from(i), 0.0));
            println!(
                "   {what} member {i}: met copy {} body {}; picked {:?}",
                met.node == c,
                met.body,
                viewer::group::body_picked(
                    s.committed_doc(),
                    met.node,
                    Some(met.body),
                    Some(&met.name)
                )
                .1
            );
        }
    };
    say(&s, "the row");
    let plane = common::cut_across(&s, body, 0.004);
    whole(&mut s, split(f, plane), "E8 split").expect("lands");
    say(&s, "the split");
}
