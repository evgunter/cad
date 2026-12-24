//! Reviewer probes for PR 10530: they print, and judge nothing.
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common::{self, drawn, len, session_insert};
use pncad::document::{
    Bodies, BodyRead, Doc, DocEdit, Formula, Node, Operand, ProfileProgram, RecipeNodeId, Spell,
    TargetAxis, VarId,
};
use pncad::geom_core::Tol;
use viewer::session::{BooleanSpec, DocSession, EachMember, PatternRuleSpec, SessionOp};

type D = Doc<ProfileProgram>;
type Entry = Spell<BodyRead<Formula>>;

fn one(read: impl Into<Operand>) -> Entry {
    Spell::One(BodyRead::plain(read))
}
fn all(read: impl Into<Operand>) -> Entry {
    Spell::All(BodyRead::plain(read))
}
fn member(f: RecipeNodeId, at: i64) -> BodyRead<Formula> {
    viewer::combine::member_read(f, &[at])
}
fn t() -> Tol {
    Tol::witness()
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
fn place(doc: &D, n: RecipeNodeId, at: [f64; 3]) -> (D, RecipeNodeId) {
    let (doc, c) = common::inserted(doc, common::world_place(n.into()), t());
    (drawn::pinned(doc, c, &drawn::translated(at)), c)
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
fn row(input: Operand, axis: TargetAxis, count: i64, spacing: f64) -> SessionOp {
    SessionOp::AddPattern {
        input,
        count,
        rule: PatternRuleSpec::Linear {
            direction: viewer::PatternDirection::Axis(axis),
            spacing: len(spacing),
        },
    }
}
fn vol(s: &DocSession) -> String {
    let Some((doc, ev)) = s.landed_pair() else {
        return "not landed".into();
    };
    match pncad::document::product(doc, ev, t()) {
        Err(f) => format!("FAULT {f:?}").chars().take(260).collect(),
        Ok(b) => {
            let b = topo::Built::of(pncad::topo::Body::clone(&b));
            match pncad::topo::finish(b, t()) {
                Err(e) => format!("TIER3 {e:?}").chars().take(260).collect(),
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
fn kind(doc: &D, n: RecipeNodeId) -> String {
    let k: String = format!("{:?}", doc.node(n).expect("node"))
        .chars()
        .take_while(|c| c.is_alphanumeric())
        .collect();
    let id: String = format!("{n:?}")
        .chars()
        .filter(|c| c.is_ascii_hexdigit())
        .take(12)
        .collect();
    format!("{k}#{id}")
}
fn show(s: &DocSession, what: &str) {
    let doc = s.committed_doc();
    let p = viewer::world::Picture::of(doc, &s.run_standing());
    println!(
        "-- {what}\n   product {}  fault {:?}",
        vol(s),
        s.product_fault()
            .map(|f| format!("{f:?}").chars().take(200).collect::<String>())
    );
    for e in viewer::lists::product(doc) {
        let r = viewer::lists::shows(doc, RecipeNodeId::WORLD, &e.reads);
        println!(
            "   entry {:?}",
            r.map(|r| (kind(doc, r.node), r.covers, r.piece.is_some()))
        );
    }
    for d in &p.drawn {
        let n =
            viewer::world::members_of(doc, d.node).map_or(doc.outputs(d.node).len(), |m| m.len());
        let out: Vec<u32> = (0..u32::try_from(n).expect("n"))
            .filter(|&b| d.covers.covers(b) && p.is_outside(d.node, b))
            .collect();
        println!(
            "   drawn {} {:?} within {:?} outside {:?} world {}",
            kind(doc, d.node),
            d.covers,
            d.within.iter().map(|&w| kind(doc, w)).collect::<Vec<_>>(),
            out,
            doc.node_space(d.node) == Some(VarId::WORLD)
        );
    }
}
fn press(s: &mut DocSession, op: SessionOp, what: &str) -> Option<RecipeNodeId> {
    let before = s.committed_doc().clone();
    show(s, &format!("{what}: BEFORE"));
    let out = s.perform(op);
    if let Some(r) = out.refusal {
        println!("-- {what}: REFUSED {r}");
        return None;
    }
    s.pump();
    show(s, &format!("{what}: AFTER"));
    let after = s.committed_doc().clone();
    // save and reopen
    let dir = common::tempdir("rv10530");
    let path = dir.join("a.pncad");
    let v = vol(s);
    assert!(s.perform(SessionOp::Save(path.clone())).refusal.is_none());
    let mut r = common::inline_without_door(Doc::empty_derived("elsewhere", t()), t());
    let o = r.perform(SessionOp::Open(path));
    r.pump();
    println!(
        "   reopened: refusal {:?} volume same {} doc same {}",
        o.refusal.map(|r| r.to_string()),
        vol(&r) == v,
        r.committed_doc().bit_eq(&after)
    );
    std::fs::remove_dir_all(&dir).expect("rm");
    s.perform(SessionOp::Undo);
    s.pump();
    println!("   undo exact {}", s.committed_doc().bit_eq(&before));
    out.made
}
fn combine(s: &DocSession, spec: BooleanSpec) -> Result<SessionOp, String> {
    s.combine_offer(&spec).op.map_err(|h| format!("{h:?}"))
}
fn try_combine(s: &mut DocSession, spec: BooleanSpec, what: &str) {
    match combine(s, spec) {
        Ok(op) => {
            press(s, op, what);
        }
        Err(why) => println!(
            "-- {what}: NOT OFFERED {}",
            why.chars().take(400).collect::<String>()
        ),
    }
}

/// a, b meet; c and d stand apart. All in ONE own space.
fn four() -> (D, [RecipeNodeId; 4]) {
    let mut s = common::inline_without_door(Doc::empty_derived("rv", t()), t());
    let a = common::xy_box_in(&mut s, [0.04, 0.02, 0.01]);
    let doc = s.committed_doc().clone();
    let space = doc.node_space(a).expect("space");
    // copies into a's space, so all four stand together
    let mut doc = doc;
    let mut ids = vec![a];
    for (size, at) in [
        ([0.02, 0.01, 0.02], [0.0, 0.0, 0.0]),
        ([0.01, 0.01, 0.01], [0.0, 0.1, 0.0]),
        ([0.01, 0.01, 0.01], [0.0, 0.2, 0.0]),
    ] {
        let mut s = common::inline_without_door(doc, t());
        let n = common::xy_box_in(&mut s, size);
        let (d, c) = common::inserted(
            s.committed_doc(),
            Node::place(
                BodyRead::plain(Operand::Node(n)),
                Operand::Var(space),
                pncad::document::stand().bundle(),
            ),
            t(),
        );
        doc = drawn::pinned(d, c, &drawn::translated(at));
        ids.push(c);
    }
    (doc, [ids[0], ids[1], ids[2], ids[3]])
}
fn specs(a: RecipeNodeId, b: RecipeNodeId) -> Vec<(&'static str, BooleanSpec)> {
    vec![
        ("union a,b", BooleanSpec::Union(vec![a.into(), b.into()])),
        ("union b,a", BooleanSpec::Union(vec![b.into(), a.into()])),
        (
            "a - b",
            BooleanSpec::Subtract {
                from: a.into(),
                tool: vec![b.into()],
            },
        ),
        (
            "b - a",
            BooleanSpec::Subtract {
                from: b.into(),
                tool: vec![a.into()],
            },
        ),
    ]
}

/// Item 1: two lists in one space, each placed.
#[test]
fn p1_two_lists() {
    for (how, at) in [
        ("both at identity", [0.0; 3]),
        ("second moved", [0.3, 0.0, 0.0]),
    ] {
        let (doc, [a, b, c, d]) = four();
        let (doc, l1) = list(&doc, vec![one(a), one(c)]);
        let (doc, l2) = list(&doc, vec![one(b), one(d)]);
        let (doc, p1) = place(&doc, l1, [0.0; 3]);
        let (doc, p2) = place(&doc, l2, at);
        let (doc, l) = list(&doc, vec![one(p1), one(p2)]);
        let mut s = session(&slot(&doc, l));
        for (w, spec) in specs(a, b) {
            try_combine(&mut s, spec, &format!("P1 {how}: {w}"));
        }
    }
}

/// Item 1: product list and a list in the world, nested or beside.
#[test]
fn p1_world_lists() {
    let (doc, [a, b, c, d]) = four();
    let mut doc = doc;
    let mut w = Vec::new();
    for n in [a, b, c, d] {
        let (dd, p) = common::inserted(&doc, common::world_place(n.into()), t());
        doc = dd;
        w.push(p);
    }
    let [a, b, c, d] = [w[0], w[1], w[2], w[3]];
    let (doc, inner) = list(&doc, vec![one(b), one(d)]);
    let (nested, l) = list(&doc, vec![one(a), one(c), one(inner)]);
    let mut s = session(&slot(&nested, l));
    for (w, spec) in specs(a, b) {
        try_combine(&mut s, spec, &format!("P2 nested: {w}"));
    }
    let (beside, l) = list(&doc, vec![one(a), one(c)]);
    let mut s = session(&slot(&beside, l));
    for (w, spec) in specs(a, b) {
        try_combine(&mut s, spec, &format!("P2 beside: {w}"));
    }
    // One list listing one body twice through a source, and a body inside and outside.
    try_combine(
        &mut s,
        BooleanSpec::Union(vec![inner.into(), b.into()]),
        "P2 beside: inner ∪ b",
    );
    let (doc, both) = list(&doc, vec![one(b), one(inner)]);
    let mut s = session(&slot(&doc, both));
    try_combine(
        &mut s,
        BooleanSpec::Union(vec![inner.into(), a.into()]),
        "P2 inner∪a, product [b, inner]",
    );
}

/// Claim 5: a union with what it lists.
#[test]
fn p5_listed() {
    let (doc, [a, b, c, d]) = four();
    let mut doc = doc;
    let mut w = Vec::new();
    for n in [a, b, c, d] {
        let (dd, p) = common::inserted(&doc, common::world_place(n.into()), t());
        doc = dd;
        w.push(p);
    }
    let [a, b, c, _d] = [w[0], w[1], w[2], w[3]];
    let (doc, l) = list(&doc, vec![one(a), one(b), one(c)]);
    let mut s = session(&slot(&doc, l));
    for (what, spec) in [
        ("l ∪ a", BooleanSpec::Union(vec![l.into(), a.into()])),
        ("a ∪ l", BooleanSpec::Union(vec![a.into(), l.into()])),
        (
            "l - a",
            BooleanSpec::Subtract {
                from: l.into(),
                tool: vec![a.into()],
            },
        ),
        (
            "a - l",
            BooleanSpec::Subtract {
                from: a.into(),
                tool: vec![l.into()],
            },
        ),
        ("a ∩ l", BooleanSpec::Intersect(vec![a.into(), l.into()])),
    ] {
        try_combine(&mut s, spec, &format!("P5 {what}"));
    }
    // Product [l, c'] with l nested; a in l; and another list with a.
    let (doc, m) = list(&doc, vec![one(a), one(c)]);
    let (doc, p) = place(&doc, m, [0.0, 0.0, 0.3]);
    let (doc, top) = list(&doc, vec![one(l), one(p)]);
    let mut s = session(&slot(&doc, top));
    try_combine(
        &mut s,
        BooleanSpec::Union(vec![l.into(), a.into()]),
        "P5 nested l ∪ a, a in a second placed list",
    );
}

struct Fam {
    doc: D,
    fam: RecipeNodeId,
    b: RecipeNodeId,
    beside: RecipeNodeId,
}
/// The family's source stands at a pose that is not the identity.
fn fam() -> Fam {
    let mut s = common::inline_without_door(Doc::empty_derived("rvf", t()), t());
    let a = common::xy_box_in(&mut s, [0.04, 0.02, 0.01]);
    let b = common::xy_box_in(&mut s, [0.02, 0.01, 0.02]);
    let d = common::xy_box_in(&mut s, [0.01, 0.01, 0.01]);
    let doc = s.committed_doc().clone();
    let (doc, a) = place(&doc, a, [0.5, 0.0, 0.0]);
    let (doc, b) = place(&doc, b, [0.5, 0.0, 0.0]);
    let (doc, beside) = place(&doc, d, [0.0, 0.1, 0.0]);
    let mut s = common::inline_without_door(doc, t());
    let fam = session_insert(&mut s, row(a.into(), TargetAxis::X, 3, 0.08));
    Fam {
        doc: s.committed_doc().clone(),
        fam,
        b,
        beside,
    }
}

/// Members, splices, repeats, through a group's copy; each entry kind.
#[test]
fn p3_families() {
    let Fam {
        doc,
        fam,
        b,
        beside,
    } = fam();
    let forms: Vec<(&str, Vec<Entry>)> = vec![
        ("splice", vec![all(fam), one(beside), one(b)]),
        (
            "members",
            vec![
                Spell::One(member(fam, 0)),
                Spell::One(member(fam, 2)),
                one(beside),
                one(b),
            ],
        ),
    ];
    for (form, entries) in forms {
        let (doc, l) = list(&doc, entries);
        let doc = slot(&doc, l);
        let mut s = session(&doc);
        try_combine(
            &mut s,
            BooleanSpec::Union(vec![member(fam, 0), b.into()]),
            &format!("P3 {form}: one member ∪ b"),
        );
        try_combine(
            &mut s,
            BooleanSpec::Union(vec![fam.into(), b.into()]),
            &format!("P3 {form}: family ∪ b"),
        );
        try_combine(
            &mut s,
            BooleanSpec::Union(vec![member(fam, 0), member(fam, 1), b.into()]),
            &format!("P3 {form}: two members ∪ b"),
        );
        try_combine(
            &mut s,
            BooleanSpec::Subtract {
                from: b.into(),
                tool: vec![fam.into()],
            },
            &format!("P3 {form}: b - family"),
        );
        let plane = common::cut_across(&s, beside, 0.005);
        press(
            &mut s,
            SessionOp::EachMember(EachMember::Split {
                target: fam.into(),
                plane: plane.clone(),
            }),
            &format!("P3 {form}: split each"),
        );
        press(
            &mut s,
            SessionOp::EachMember(EachMember::Mirror {
                body: fam.into(),
                plane,
            }),
            &format!("P3 {form}: mirror each"),
        );
        press(
            &mut s,
            row(beside.into(), TargetAxis::Y, 2, 0.05),
            &format!("P3 {form}: pattern beside"),
        );
        for body in [None, Some(0), Some(1), Some(2)] {
            press(
                &mut s,
                SessionOp::TakeFromProduct { node: fam, body },
                &format!("P3 {form}: take fam {body:?}"),
            );
            press(
                &mut s,
                SessionOp::AddToProduct { node: fam, body },
                &format!("P3 {form}: add fam {body:?}"),
            );
        }
        press(
            &mut s,
            SessionOp::DeleteNode { node: beside },
            &format!("P3 {form}: delete beside"),
        );
        press(
            &mut s,
            SessionOp::DeleteNode { node: fam },
            &format!("P3 {form}: delete fam"),
        );
    }
}

/// Two mated pairs in one space, each added to the product by its own
/// press: a person's path, session ops alone.
#[test]
fn g1_two_groups_by_hand() {
    use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};
    let cap = |node, end| StableName {
        kind: EntityKind::Face,
        node,
        path: vec![RoleSeg::Cap(end)],
    };
    let mut s = common::inline_without_door(Doc::empty_derived("rvg", t()), t());
    let bolt = common::xy_box_in(&mut s, [0.005, 0.005, 0.02]);
    s.pump();
    let mut copies = Vec::new();
    for _ in 0..4 {
        let op = common::place_named(s.committed_doc(), bolt, "bracket");
        let o = s.perform(op);
        assert!(o.refusal.is_none(), "{:?}", o.refusal);
        s.pump();
        copies.push(o.made.expect("copy"));
    }
    let lift = common::placed_with(&mut s, copies[2], &common::slides([0.005, 0.0, 0.0]));
    assert!(s.perform(lift).refusal.is_none());
    s.pump();
    for (c, on) in [(copies[1], copies[0]), (copies[3], copies[2])] {
        common::commit_mate(
            &mut s,
            SessionOp::AddMate {
                placement: c,
                mate: Box::new(crate::fixture::rest(
                    Operand::select(Operand::Node(bolt), vec![cap(bolt, CapEnd::Start)]),
                    Operand::select(Operand::Node(on), vec![cap(bolt, CapEnd::End)]),
                )),
                values: Vec::new(),
            },
        );
        s.pump();
    }
    for c in [copies[0], copies[2]] {
        let o = s.perform(SessionOp::AddToProduct {
            node: c,
            body: None,
        });
        assert!(o.refusal.is_none(), "{:?}", o.refusal);
        s.pump();
    }
    let (a, b) = (copies[0], copies[2]);
    for (w, spec) in specs(a, b) {
        try_combine(&mut s, spec, &format!("G1 {w}"));
    }
    let op = combine(&s, BooleanSpec::Union(vec![a.into(), b.into()])).expect("offered");
    s.perform(op);
    s.pump();
    println!(
        "   findings after union: {:?}",
        s.checks().map(|r| r
            .findings
            .iter()
            .map(|f| format!("{:?}", f.evidence)
                .chars()
                .take(90)
                .collect::<String>())
            .collect::<Vec<_>>())
    );
}

/// Claim 5 over bodies that do not meet.
#[test]
fn g2_listed_apart() {
    let (doc, [_, b, c, d]) = four();
    let mut doc = doc;
    let mut w = Vec::new();
    for n in [b, c, d] {
        let (dd, p) = common::inserted(&doc, common::world_place(n.into()), t());
        doc = dd;
        w.push(p);
    }
    let [b, c, d] = [w[0], w[1], w[2]];
    let (doc, l) = list(&doc, vec![one(b), one(c)]);
    let mut s = session(&slot(&doc, l));
    let two = |x: RecipeNodeId, y: RecipeNodeId| vec![x.into(), y.into()];
    for (what, spec) in [
        ("l ∪ b", BooleanSpec::Union(two(l, b))),
        ("b ∪ l", BooleanSpec::Union(two(b, l))),
        (
            "l - b",
            BooleanSpec::Subtract {
                from: l.into(),
                tool: vec![b.into()],
            },
        ),
    ] {
        try_combine(&mut s, spec, &format!("G2 {what}"));
    }
    let (doc2, top) = list(&doc, vec![one(l), one(d)]);
    let mut s = session(&slot(&doc2, top));
    try_combine(&mut s, BooleanSpec::Union(two(l, b)), "G2 nested l ∪ b");
    try_combine(
        &mut s,
        BooleanSpec::Union(two(b, d)),
        "G2 nested b ∪ d (one in the inner list, one in the outer)",
    );
    try_combine(&mut s, BooleanSpec::Union(two(d, b)), "G2 nested d ∪ b");
    // l listed by the product, and b listed by the product again (one body twice before).
    let (doc3, m) = list(&doc, vec![one(b), one(d)]);
    let (doc3, m2) = list(&doc3, vec![one(m), one(c)]);
    let mut s = session(&slot(&doc3, m2));
    try_combine(
        &mut s,
        BooleanSpec::Union(two(m, b)),
        "G2 m ∪ b, m=[b,d] in m2=[m,c], l=[b,c] in the world",
    );
    try_combine(
        &mut s,
        BooleanSpec::Union(two(m2, b)),
        "G2 m2 ∪ b, b two lists down",
    );
    try_combine(
        &mut s,
        BooleanSpec::Union(two(b, m2)),
        "G2 b ∪ m2, b two lists down",
    );
}

/// A list of some members, and each member cut by the offered press.
#[test]
fn g3_each_over_some_members() {
    let Fam {
        doc,
        fam,
        b,
        beside,
    } = fam();
    let (doc, l) = list(
        &doc,
        vec![
            Spell::One(member(fam, 1)),
            Spell::One(member(fam, 2)),
            one(beside),
        ],
    );
    let mut s = session(&slot(&doc, l));
    let refused = s.perform(SessionOp::AddBoolean {
        spec: BooleanSpec::Subtract {
            from: fam.into(),
            tool: vec![b.into()],
        },
        relates: Vec::new(),
    });
    if let Some(viewer::session::Refusal::WrongNodeKind {
        each: Some(each), ..
    }) = refused.refusal
    {
        press(
            &mut s,
            SessionOp::EachMember(each.creation),
            "G3 subtract each, product [P1, P2, beside]",
        );
    } else {
        println!("G3: {:?}", refused.refusal);
    }
    let plane = common::cut_across(&s, beside, 0.005);
    press(
        &mut s,
        SessionOp::EachMember(EachMember::Split {
            target: fam.into(),
            plane,
        }),
        "G3 split each, product [P1, P2, beside]",
    );
    try_combine(
        &mut s,
        BooleanSpec::Union(vec![member(fam, 1), b.into()]),
        "G3 P1 ∪ b",
    );
    press(
        &mut s,
        SessionOp::AddFusedPattern {
            input: beside.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(TargetAxis::Y),
                spacing: len(0.01),
            },
        },
        "G3 fused pattern beside",
    );
    press(
        &mut s,
        SessionOp::Place {
            body: fam.into(),
            target: Operand::Var(VarId::WORLD),
            name: None,
        },
        "G3 place the family",
    );
    press(
        &mut s,
        row(fam.into(), TargetAxis::Y, 2, 0.2),
        "G3 pattern of the pattern",
    );
}

/// A combined pair whose lists differ, deleted.
#[test]
fn g4_delete_after() {
    let (doc, [a, b, c, d]) = four();
    let (doc, l1) = list(&doc, vec![one(a), one(c)]);
    let (doc, l2) = list(&doc, vec![one(b), one(d)]);
    let (doc, p1) = place(&doc, l1, [0.0; 3]);
    let (doc, p2) = place(&doc, l2, [0.3, 0.0, 0.0]);
    let (doc, l) = list(&doc, vec![one(p1), one(p2)]);
    let mut s = session(&slot(&doc, l));
    let op = combine(&s, BooleanSpec::Union(vec![a.into(), b.into()])).expect("op");
    let r = session_insert(&mut s, op);
    s.pump();
    press(
        &mut s,
        SessionOp::DeleteNode { node: r },
        "G4 delete the union of two lists' bodies",
    );
    press(
        &mut s,
        SessionOp::TakeFromProduct {
            node: r,
            body: None,
        },
        "G4 take the result out",
    );
}

/// Why the product fails after a ⊔ is united with a body it lists that
/// another entry touches or overlaps.
#[test]
fn h1_listed_touching() {
    for (how, at) in [("overlapping", 0.0), ("touching", 0.04), ("apart", 0.05)] {
        let mut s = common::inline_without_door(Doc::empty_derived("rvh", t()), t());
        let a = common::xy_box_in(&mut s, [0.04, 0.02, 0.01]);
        let b = common::xy_box_in(&mut s, [0.02, 0.02, 0.01]);
        let doc = s.committed_doc().clone();
        let (doc, a) = place(&doc, a, [0.0; 3]);
        let (doc, b) = place(&doc, b, [at, 0.0, 0.0]);
        let (doc, l) = list(&doc, vec![one(a), one(b)]);
        let mut s = session(&slot(&doc, l));
        for (what, spec) in [
            ("l ∪ a", BooleanSpec::Union(vec![l.into(), a.into()])),
            ("a ∪ l", BooleanSpec::Union(vec![a.into(), l.into()])),
        ] {
            let what = format!("H1 {how} {what}");
            let op = match combine(&s, spec) {
                Ok(op) => op,
                Err(why) => {
                    println!(
                        "-- {what} NOT OFFERED {}",
                        why.chars().take(200).collect::<String>()
                    );
                    continue;
                }
            };
            let was = vol(&s);
            let made = s.perform(op).made.expect("made");
            s.pump();
            let why = s.landed_pair().and_then(|(_, ev)| {
                ev.node_error(made)
                    .map(|e| format!("{e:?}").chars().take(500).collect::<String>())
            });
            println!("-- {what}: {was} -> {}\n   union says {why:?}", vol(&s));
            s.perform(SessionOp::Undo);
            s.pump();
        }
    }
}

/// Files for the app: a pattern spliced into the product beside a boss
/// that stands in member 0, and the same with its members written out.
#[test]
fn z_files() {
    let Fam {
        doc,
        fam,
        b,
        beside,
    } = fam();
    let dir = std::path::PathBuf::from(std::env::var("RV_OUT").unwrap_or_else(|_| "/tmp".into()));
    for (name, entries) in [
        ("splice", vec![all(fam), one(beside), one(b)]),
        (
            "members",
            vec![
                Spell::One(member(fam, 0)),
                Spell::One(member(fam, 1)),
                Spell::One(member(fam, 2)),
                one(beside),
                one(b),
            ],
        ),
        (
            "some",
            vec![
                Spell::One(member(fam, 1)),
                Spell::One(member(fam, 2)),
                one(beside),
            ],
        ),
    ] {
        let (doc, l) = list(&doc, entries);
        let mut s = session(&slot(&doc, l));
        assert!(
            s.perform(SessionOp::Save({
                let d = dir.join(name);
                std::fs::create_dir_all(&d).expect("dir");
                d.join("part.pncad")
            }))
            .refusal
            .is_none()
        );
    }
}

/// A body cut by the `⊔` that lists it, offered now.
#[test]
fn h2_cut_by_its_own_list() {
    let (doc, [_, b, c, _]) = four();
    let (doc, b) = common::inserted(&doc, common::world_place(b.into()), t());
    let (doc, c) = common::inserted(&doc, common::world_place(c.into()), t());
    let (doc, l) = list(&doc, vec![one(b), one(c)]);
    let mut s = session(&slot(&doc, l));
    try_combine(
        &mut s,
        BooleanSpec::Subtract {
            from: b.into(),
            tool: vec![l.into()],
        },
        "H2 b - l",
    );
}
