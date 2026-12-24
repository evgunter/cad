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
    for e in viewer::lists::of_the_product(doc) {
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

/// One line a press: the product's volume before and after, bodies the
/// product draws more than once, and whether undo and a reopen agree.
fn line(s: &mut DocSession, op: Result<SessionOp, String>, what: &str) -> Option<RecipeNodeId> {
    let op = match op {
        Ok(op) => op,
        Err(why) => {
            println!(
                "== {what}: HELD {}",
                why.chars().take(150).collect::<String>()
            );
            return None;
        }
    };
    let (before, was) = (s.committed_doc().clone(), vol(s));
    let out = s.perform(op);
    if let Some(r) = out.refusal {
        println!("== {what}: REFUSED {r}");
        return None;
    }
    s.pump();
    let doc = s.committed_doc().clone();
    let picture = viewer::world::Picture::of(&doc, &s.run_standing());
    let mut seen = std::collections::BTreeMap::new();
    for d in picture.drawn.iter().filter(|d| !d.within.is_empty()) {
        for b in 0..6 {
            if d.covers.covers(b) && !picture.is_outside(d.node, b) {
                *seen.entry((kind(&doc, d.node), b)).or_insert(0) += 1;
            }
        }
    }
    let twice: Vec<_> = seen.iter().filter(|(_, n)| **n > 1).collect();
    let stray: Vec<_> = picture
        .drawn
        .iter()
        .filter(|d| doc.node_space(d.node) == Some(VarId::WORLD) && picture.is_outside(d.node, 0))
        .map(|d| kind(&doc, d.node))
        .collect();
    let now = vol(s);
    let dir = common::tempdir("rv10530b");
    let path = dir.join("a.pncad");
    assert!(s.perform(SessionOp::Save(path.clone())).refusal.is_none());
    let mut r = common::inline_without_door(Doc::empty_derived("elsewhere", t()), t());
    r.perform(SessionOp::Open(path));
    r.pump();
    let same = vol(&r) == now && r.committed_doc().bit_eq(&doc);
    std::fs::remove_dir_all(&dir).expect("rm");
    s.perform(SessionOp::Undo);
    s.pump();
    let undone = s.committed_doc().bit_eq(&before) && vol(s) == was;
    println!(
        "== {what}: {was} -> {now}{}{}  world-outside {stray:?}{}",
        if twice.is_empty() {
            String::new()
        } else {
            format!("  TWICE {twice:?}")
        },
        if same && undone {
            ""
        } else {
            "  REOPEN/UNDO DIFFERS"
        },
        s.product_fault().map(|_| " FAULT").unwrap_or("")
    );
    out.made
}
fn go(s: &mut DocSession, spec: BooleanSpec, what: &str) -> Option<RecipeNodeId> {
    let op = combine(s, spec);
    line(s, op, what)
}
fn u(of: &[RecipeNodeId]) -> BooleanSpec {
    BooleanSpec::Union(of.iter().map(|&n| n.into()).collect())
}
fn cut(from: RecipeNodeId, tool: &[RecipeNodeId]) -> BooleanSpec {
    BooleanSpec::Subtract {
        from: from.into(),
        tool: tool.iter().map(|&n| n.into()).collect(),
    }
}
/// The four bodies of [`four`], each placed into the world.
fn four_in_world() -> (D, [RecipeNodeId; 4]) {
    let (mut doc, ids) = four();
    let ids = ids.map(|n| {
        let (dd, p) = common::inserted(&doc, common::world_place(n.into()), t());
        doc = dd;
        p
    });
    (doc, ids)
}

/// A `⊔` united with a body it lists, while something else shows or reads
/// that `⊔`.
#[test]
fn k1_the_list_is_read_elsewhere() {
    // A group's list, drawn by its copy.
    let (doc, [a, b, c, d]) = four();
    let (doc, l) = list(&doc, vec![one(b), one(c)]);
    let (doc, p) = place(&doc, l, [0.0; 3]);
    let mut s = session(&slot(&doc, p));
    go(
        &mut s,
        u(&[l, b]),
        "K1 group's list l=[b,c], product its copy: l ∪ b",
    );
    go(&mut s, u(&[b, l]), "K1 same: b ∪ l");
    go(&mut s, cut(l, &[b]), "K1 same: l - b");
    go(&mut s, u(&[l, a]), "K1 same: l ∪ a (a not listed)");
    go(&mut s, u(&[b, a]), "K1 same: b ∪ a");
    go(&mut s, cut(a, &[b]), "K1 same: a - b");
    let (doc2, m) = list(&doc, vec![one(a), one(d)]);
    let (doc2, p2) = place(&doc2, m, [0.0, 0.0, 0.3]);
    let (doc2, top) = list(&doc2, vec![one(p), one(p2)]);
    let mut s = session(&slot(&doc2, top));
    go(&mut s, u(&[l, b]), "K1 two groups: l ∪ b");
    go(&mut s, u(&[l, m]), "K1 two groups: l ∪ m");
    go(&mut s, u(&[l, a]), "K1 two groups: l ∪ a (a in the other)");
    // The world: l in the product and placed again beside it.
    let (doc, [a, b, c, d]) = four_in_world();
    let (doc, l) = list(&doc, vec![one(b), one(c)]);
    let (doc3, p) = place(&doc, l, [0.0, 0.0, 0.3]);
    let (doc3, top) = list(&doc3, vec![one(l), one(p)]);
    let mut s = session(&slot(&doc3, top));
    go(&mut s, u(&[l, b]), "K1 product [l, a copy of l]: l ∪ b");
    go(&mut s, u(&[b, l]), "K1 product [l, a copy of l]: b ∪ l");
    go(&mut s, cut(l, &[b]), "K1 product [l, a copy of l]: l - b");
    // The product shows what another feature made of l.
    let (doc4, x) = common::inserted(
        &doc,
        Node::Union {
            members: Bodies::Spelled(vec![one(l), one(d)]),
        },
        t(),
    );
    let mut s = session(&slot(&doc4, x));
    go(&mut s, u(&[l, b]), "K1 product x = l ∪ d: l ∪ b");
    go(&mut s, cut(l, &[b]), "K1 product x = l ∪ d: l - b");
    go(&mut s, u(&[a, b]), "K1 product x = l ∪ d: a ∪ b, a nowhere");
    let (doc5, m) = list(&doc4, vec![one(a)]);
    let mut s = session(&slot(&doc5, x));
    go(
        &mut s,
        u(&[a, b]),
        "K1 product x = l ∪ d, a in an unread list: a ∪ b",
    );
    go(
        &mut s,
        u(&[b, a]),
        "K1 product x = l ∪ d, a in an unread list: b ∪ a",
    );
    go(
        &mut s,
        cut(a, &[b]),
        "K1 product x = l ∪ d, a in an unread list: a - b",
    );
    println!("{m:?}");
}

/// One operand shown several times, and operands across several lists.
#[test]
fn k2_several_lists() {
    let (doc, [a, b, c, d]) = four();
    let build = |lists: &[(Vec<RecipeNodeId>, [f64; 3], bool)]| {
        let mut doc = doc.clone();
        let mut top = Vec::new();
        for (of, at, shown) in lists {
            let (dd, l) = list(&doc, of.iter().map(|&n| one(n)).collect());
            let (dd, p) = place(&dd, l, *at);
            doc = dd;
            if *shown {
                top.push(one(p));
            }
        }
        let (doc, t) = list(&doc, top);
        session(&slot(&doc, t))
    };
    let far = [0.0, 0.0, 0.3];
    let o = [0.0; 3];
    for (what, lists) in [
        (
            "[a,c] [a,d]@far",
            vec![(vec![a, c], o, true), (vec![a, d], far, true)],
        ),
        (
            "[a,c] [b,d]@far",
            vec![(vec![a, c], o, true), (vec![b, d], far, true)],
        ),
        (
            "[a,b] [b,d]@far",
            vec![(vec![a, b], o, true), (vec![b, d], far, true)],
        ),
        (
            "[a] [b]@far",
            vec![(vec![a], o, true), (vec![b], far, true)],
        ),
        (
            "unshown [a,c], shown [b,d]",
            vec![(vec![a, c], far, false), (vec![b, d], o, true)],
        ),
    ] {
        let mut s = build(&lists);
        for (w, spec) in [
            ("a ∪ b", u(&[a, b])),
            ("b ∪ a", u(&[b, a])),
            ("a - b", cut(a, &[b])),
            ("b - a", cut(b, &[a])),
            ("a ∩ b", BooleanSpec::Intersect(vec![a.into(), b.into()])),
        ] {
            go(&mut s, spec, &format!("K2 {what}: {w}"));
        }
    }
    let mut s = build(&[
        (vec![a], o, true),
        (vec![b], far, true),
        (vec![c, d], o, true),
    ]);
    go(
        &mut s,
        u(&[a, b, c]),
        "K2 three operands in three lists: a ∪ b ∪ c",
    );
    go(
        &mut s,
        u(&[c, b, a]),
        "K2 three operands in three lists: c ∪ b ∪ a",
    );
    go(
        &mut s,
        cut(a, &[b, c]),
        "K2 three operands in three lists: a - b - c",
    );
}

/// Nested lists, a list as an operand, and one body twice in one list.
#[test]
fn k3_nested() {
    let (doc, [a, b, c, d]) = four_in_world();
    let (doc, l) = list(&doc, vec![one(b), one(c)]);
    let (doc, m) = list(&doc, vec![one(l), one(d)]);
    let (doc1, top) = list(&doc, vec![one(m), one(a)]);
    let mut s = session(&slot(&doc1, top));
    for (w, spec) in [
        ("m ∪ b", u(&[m, b])),
        ("b ∪ m", u(&[b, m])),
        ("m ∪ a", u(&[m, a])),
        ("a ∪ m", u(&[a, m])),
        ("a - m", cut(a, &[m])),
        ("m - a", cut(m, &[a])),
        ("l ∪ a", u(&[l, a])),
        ("a - l", cut(a, &[l])),
        ("m ∪ l", u(&[m, l])),
        ("l ∪ m", u(&[l, m])),
        ("b - m", cut(b, &[m])),
        ("m - b", cut(m, &[b])),
        ("m ∩ b", BooleanSpec::Intersect(vec![m.into(), b.into()])),
        ("m ∪ b ∪ a", u(&[m, b, a])),
        ("m ∪ b ∪ c", u(&[m, b, c])),
        ("m ∪ l ∪ d", u(&[m, l, d])),
        ("m - l - b", cut(m, &[l, b])),
    ] {
        go(
            &mut s,
            spec,
            &format!("K3 product [m, a], m=[l, d], l=[b, c]: {w}"),
        );
    }
    let twice = Operand::source(BodyRead::plain(b));
    let (doc2, t2) = list(&doc, vec![one(b), one(c), one(twice)]);
    let mut s = session(&slot(&doc2, t2));
    go(&mut s, u(&[b, a]), "K3 one body twice in one list: b ∪ a");
    // l placed as well as listed.
    let (doc3, p) = place(&doc, l, [0.0, 0.0, 0.3]);
    let (doc3, top) = list(&doc3, vec![one(m), one(p)]);
    let mut s = session(&slot(&doc3, top));
    go(&mut s, u(&[m, b]), "K3 product [m, copy of l]: m ∪ b");
    go(&mut s, u(&[b, a]), "K3 product [m, copy of l]: b ∪ a");
}

/// Each member, the tool in the product and the family out of it.
#[test]
fn k4_each_member() {
    let Fam {
        doc,
        fam,
        b,
        beside,
    } = fam();
    let each = |s: &mut DocSession, tool: RecipeNodeId| {
        let r = s.perform(SessionOp::AddBoolean {
            spec: cut(fam, &[tool]),
            relates: Vec::new(),
        });
        match r.refusal {
            Some(viewer::session::Refusal::WrongNodeKind { each: Some(e), .. }) => {
                Ok(SessionOp::EachMember(e.creation))
            }
            o => Err(format!("{o:?}")),
        }
    };
    let m = |i| Spell::One(member(fam, i));
    for (what, product, other) in [
        ("product [b, beside]", vec![one(b), one(beside)], None),
        (
            "product [b, beside], an unread list [P1]",
            vec![one(b), one(beside)],
            Some(vec![m(1)]),
        ),
        (
            "product [b, beside, P1]",
            vec![one(b), one(beside), m(1)],
            None,
        ),
        (
            "product [P1], an unread list [P, b]",
            vec![m(1)],
            Some(vec![all(fam), one(b)]),
        ),
        ("product [P, b]", vec![all(fam), one(b)], None),
    ] {
        let mut doc = doc.clone();
        if let Some(o) = other {
            doc = list(&doc, o).0;
        }
        let (doc, l) = list(&doc, product);
        let mut s = session(&slot(&doc, l));
        let op = each(&mut s, b);
        line(&mut s, op, &format!("K4 {what}: each P - b"));
    }
    // A split of each, one half of one member used, split again, recount.
    let (doc, l) = list(&doc, vec![m(1), m(2), one(beside)]);
    let mut s = session(&slot(&doc, l));
    let plane = common::cut_across(&s, beside, 0.005);
    let op = SessionOp::EachMember(EachMember::Split {
        target: fam.into(),
        plane: plane.clone(),
    });
    let made = line(&mut s, Ok(op.clone()), "K4 [P1,P2,beside]: split each");
    println!("{made:?}");
    let made = s.perform(op).made.expect("split");
    s.pump();
    show(&s, "K4 after the split");
    let half = |port, i| {
        BodyRead::indexed(
            Operand::Output { node: made, port },
            vec![Formula::count(i)],
        )
    };
    for (p, i) in [(0, 1), (1, 1), (1, 2), (0, 0)] {
        go(
            &mut s,
            BooleanSpec::Union(vec![half(p, i), beside.into()]),
            &format!("K4 half {p} of member {i} ∪ beside"),
        );
    }
    go(
        &mut s,
        BooleanSpec::Union(vec![half(0, 1), half(1, 1)]),
        "K4 both halves of member 1",
    );
    go(
        &mut s,
        BooleanSpec::Union(vec![
            Operand::Output {
                node: made,
                port: 0,
            }
            .into(),
            beside.into(),
        ]),
        "K4 half 0 of every ∪ beside",
    );
    let lower = common::cut_across(&s, beside, 0.0025);
    for port in [0, 1] {
        let again = SessionOp::EachMember(EachMember::Split {
            target: Operand::Output { node: made, port },
            plane: lower.clone(),
        });
        line(&mut s, Ok(again), &format!("K4 half {port} split again"));
    }
    let k = s.committed_doc().binders();
    println!("{:?}", format!("{k:?}").len());
}

/// A piece as the body cut by a list that holds it.
#[test]
fn k5_a_piece_and_its_list() {
    let (doc, [_, b, c, d]) = four();
    let (doc, g) = list(&doc, vec![one(b), one(c)]);
    let (doc, p) = place(&doc, g, [0.0; 3]);
    let (doc, dw) = place(&doc, d, [0.0; 3]);
    let piece = || Operand::pick(Operand::Node(p), vec![doc.output(b, 0).expect("b")]);
    let (doc2, l) = list(&doc, vec![one(piece()), one(dw)]);
    let mut s = session(&slot(&doc2, l));
    go(
        &mut s,
        BooleanSpec::Subtract {
            from: piece().into(),
            tool: vec![l.into()],
        },
        "K5 piece - l, l lists it",
    );
    go(
        &mut s,
        BooleanSpec::Union(vec![piece().into(), l.into()]),
        "K5 piece ∪ l",
    );
    go(
        &mut s,
        BooleanSpec::Union(vec![l.into(), piece().into()]),
        "K5 l ∪ piece",
    );
    let (doc3, t3) = list(&doc, vec![one(p), one(dw)]);
    let mut s = session(&slot(&doc3, t3));
    go(
        &mut s,
        BooleanSpec::Union(vec![piece().into(), dw.into()]),
        "K5 product [copy of g, d]: a piece ∪ d",
    );
    go(
        &mut s,
        BooleanSpec::Union(vec![dw.into(), piece().into()]),
        "K5 product [copy of g, d]: d ∪ a piece",
    );
    go(
        &mut s,
        BooleanSpec::Subtract {
            from: dw.into(),
            tool: vec![piece().into()],
        },
        "K5 product [copy of g, d]: d - a piece",
    );
}

/// Every entry of a list united with the list.
#[test]
fn k6_the_list_and_all_it_lists() {
    let (doc, [_, b, c, d]) = four_in_world();
    let (doc, l) = list(&doc, vec![one(b), one(c)]);
    let mut s = session(&slot(&doc, l));
    go(&mut s, u(&[l, b, c]), "K6 product l=[b,c]: l ∪ b ∪ c");
    go(&mut s, u(&[b, c, l]), "K6 product l=[b,c]: b ∪ c ∪ l");
    go(&mut s, cut(l, &[b, c]), "K6 product l=[b,c]: l - b - c");
    let (doc, one_left) = list(&doc, vec![one(d)]);
    let mut s = session(&slot(&doc, one_left));
    go(&mut s, u(&[one_left, d]), "K6 product m=[d]: m ∪ d");
}

/// Files for the app: a family split member by member where the product
/// lists two of three, and a group in the product.
#[test]
fn z2_files() {
    let dir = std::path::PathBuf::from(std::env::var("RV_OUT").unwrap_or_else(|_| "/tmp".into()));
    let save = |s: &mut DocSession, name: &str| {
        let d = dir.join(name);
        std::fs::create_dir_all(&d).expect("dir");
        assert!(
            s.perform(SessionOp::Save(d.join("part.pncad")))
                .refusal
                .is_none()
        );
    };
    let Fam {
        doc, fam, beside, ..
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
    save(&mut s, "unsplit");
    let plane = common::cut_across(&s, beside, 0.005);
    s.perform(SessionOp::EachMember(EachMember::Split {
        target: fam.into(),
        plane,
    }));
    s.pump();
    save(&mut s, "split");
    let (doc, [_, b, c, _]) = four();
    let (doc, l) = list(&doc, vec![one(b), one(c)]);
    let (doc, p) = place(&doc, l, [0.0; 3]);
    let mut s = session(&slot(&doc, p));
    save(&mut s, "group");
}

/// A half of one member taken out of the product, the halves listed by
/// member.
#[test]
fn k7_take_a_half_out() {
    let Fam {
        doc, fam, beside, ..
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
    let plane = common::cut_across(&s, beside, 0.005);
    let split = s
        .perform(SessionOp::EachMember(EachMember::Split {
            target: fam.into(),
            plane,
        }))
        .made
        .expect("split");
    s.pump();
    for body in [None, Some(0), Some(1), Some(2), Some(3)] {
        line(
            &mut s,
            Ok(SessionOp::TakeFromProduct { node: split, body }),
            &format!("K7 take out split body {body:?}, each half 4"),
        );
    }
}

/// The scene's own answer for a split of each member: what the viewport
/// says it cannot draw, with the family in the product and in none.
#[test]
fn k8_is_a_split_of_each_drawn() {
    let Fam {
        doc, fam, beside, ..
    } = fam();
    let (listed, l) = list(&doc, vec![all(fam), one(beside)]);
    let (other, m) = list(&doc, vec![one(beside)]);
    let dir = std::path::PathBuf::from(std::env::var("RV_OUT").unwrap_or_else(|_| "/tmp".into()));
    for (name, doc) in [("k8listed", slot(&listed, l)), ("k8none", slot(&other, m))] {
        let mut s = session(&doc);
        let plane = common::cut_across(&s, beside, 0.005);
        s.perform(SessionOp::EachMember(EachMember::Split {
            target: fam.into(),
            plane,
        }));
        s.pump();
        let d = dir.join(name);
        std::fs::create_dir_all(&d).expect("dir");
        assert!(
            s.perform(SessionOp::Save(d.join("part.pncad")))
                .refusal
                .is_none()
        );
    }
}

/// Random lists, copies and features over four world bodies, a random
/// product, and combines of what is there. One line a press, the same
/// documents on every build, so that two builds can be compared.
fn sweep(seed: u64, rounds: usize) {
    let mut state = seed;
    let mut below = |n: usize| {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        usize::try_from((state >> 33) % (n as u64)).expect("small")
    };
    let (start, world) = four_in_world();
    for round in 0..rounds {
        let mut doc = start.clone();
        let mut all_of: Vec<(String, RecipeNodeId)> = ["a", "b", "c", "d"]
            .iter()
            .zip(world)
            .map(|(n, id)| ((*n).to_owned(), id))
            .collect();
        for _ in 0..2 + below(3) {
            let first = below(all_of.len());
            let mut second = below(all_of.len());
            if second == first {
                second = (first + 1) % all_of.len();
            }
            let ((n1, x), (n2, y)) = (all_of[first].clone(), all_of[second].clone());
            let name = format!("n{}", all_of.len());
            let pair = || Bodies::Spelled(vec![one(x), one(y)]);
            let (node, said) = match below(8) {
                0..=3 => (Node::Assemble { members: pair() }, format!("[{n1},{n2}]")),
                4 => (common::world_place(x.into()), format!("copy({n1})")),
                5 => (Node::Union { members: pair() }, format!("{n1}∪{n2}")),
                6 => (
                    Node::Subtract {
                        from: BodyRead::plain(x),
                        tool: Bodies::Spelled(vec![one(y)]),
                    },
                    format!("{n1}-{n2}"),
                ),
                _ => (
                    Node::Assemble {
                        members: Bodies::Spelled(vec![one(x)]),
                    },
                    format!("[{n1}]"),
                ),
            };
            let copy = matches!(node, Node::Place { .. });
            let (mut next, id) = common::inserted(&doc, node, t());
            if copy {
                next = drawn::pinned(next, id, &drawn::translated([0.0, 0.0, 0.3]));
            }
            doc = next;
            all_of.push((format!("{name}={said}"), id));
        }
        let shown = 4 + below(all_of.len() - 4);
        let mut s = session(&slot(&doc, all_of[shown].1));
        if vol(&s).contains("FAULT") {
            continue;
        }
        let said: Vec<_> = all_of[4..].iter().map(|(n, _)| n.as_str()).collect();
        let head = format!(
            "{} product {}",
            said.join(" "),
            all_of[shown].0.split('=').next().expect("a name")
        );
        for _ in 0..4 {
            let first = below(all_of.len());
            let mut second = below(all_of.len());
            if second == first {
                second = (first + 1) % all_of.len();
            }
            let ((n1, x), (n2, y)) = (&all_of[first], &all_of[second]);
            let short = |n: &str| n.split('=').next().expect("a name").to_owned();
            let (spec, op) = match below(3) {
                0 => (u(&[*x, *y]), "∪"),
                1 => (cut(*x, &[*y]), "-"),
                _ => (u(&[*y, *x]), "∪'"),
            };
            let was = vol(&s);
            let what = format!("#{seed}.{round} {head} | {}{op}{}", short(n1), short(n2));
            let out = match combine(&s, spec.clone()) {
                Err(_) => {
                    let why = s
                        .perform(SessionOp::AddBoolean {
                            spec,
                            relates: Vec::new(),
                        })
                        .refusal;
                    format!("NO {}", why.map_or_else(|| "?".into(), |w| w.to_string()))
                }
                Ok(op) => {
                    let before = s.committed_doc().clone();
                    let out = s.perform(op);
                    s.pump();
                    let now = out
                        .refusal
                        .map_or_else(|| vol(&s), |r| format!("REFUSED {r}"));
                    s.perform(SessionOp::Undo);
                    s.pump();
                    let same = s.committed_doc().bit_eq(&before);
                    format!(
                        "{was} -> {}{}",
                        now.chars().take(60).collect::<String>(),
                        if same { "" } else { " UNDO DIFFERS" }
                    )
                }
            };
            println!("@@ {what} => {out}");
        }
    }
}
#[test]
fn n1_sweep() {
    sweep(11, 45);
}
#[test]
fn n2_sweep() {
    sweep(222, 45);
}
#[test]
fn n3_sweep() {
    sweep(3333, 45);
}
#[test]
fn n4_sweep() {
    sweep(44444, 45);
}

/// Readers of an operand `⊔` that the lane may not have thought of.
#[test]
fn n5_readers() {
    use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};
    let (doc, [a, b, c, d]) = four_in_world();
    let (doc, l) = list(&doc, vec![one(b), one(c)]);
    let (doc, top) = list(&doc, vec![one(l), one(d)]);
    let doc = slot(&doc, top);
    let mut variants: Vec<(&str, D)> = vec![("nothing else", doc.clone())];
    let (dd, p) = place(&doc, l, [0.0, 0.0, 0.3]);
    let (dd, _) = place(&dd, p, [0.0, 0.0, 0.6]);
    variants.push(("a copy of a copy", dd));
    let mut s = session(&doc);
    s.perform(row(l.into(), TargetAxis::Y, 2, 0.5));
    s.pump();
    variants.push(("a pattern of l", s.committed_doc().clone()));
    let (dd, _) = common::inserted(
        &doc,
        Node::shell(BodyRead::plain(Operand::Node(l)), len(0.001), Vec::new()),
        t(),
    );
    variants.push(("an unread shell of l", dd));
    let (dd, sp) = common::inserted(&doc, common::world_place(a.into()), t());
    let _ = sp;
    variants.push(("an unrelated copy of a", dd));
    let named = common::inserted(
        &doc,
        Node::Union {
            members: Bodies::Spelled(vec![one(Operand::source(BodyRead::plain(l))), one(a)]),
        },
        t(),
    )
    .0;
    variants.push(("a union reading l through a source", named));
    let mut s = session(&doc);
    let o = s.perform(SessionOp::AssertSolids {
        of: viewer::session::AssertedSeat::Body(Operand::Node(l)),
        relation: pncad::document::AssertionRelation::Equal,
        bound: Formula::count(2),
    });
    println!("== assertion made: {:?}", o.refusal.map(|r| r.to_string()));
    s.pump();
    variants.push(("an assertion on l", s.committed_doc().clone()));
    let mut s = session(&doc);
    let cap = |node, end| StableName {
        kind: EntityKind::Face,
        node,
        path: vec![RoleSeg::Cap(end)],
    };
    let _ = cap;
    let _ = CapEnd::End;
    s.pump();
    for (what, doc) in variants {
        let mut s = session(&doc);
        for (w, spec) in [
            ("l ∪ b", u(&[l, b])),
            ("b ∪ l", u(&[b, l])),
            ("l - b", cut(l, &[b])),
        ] {
            let op = s.perform(SessionOp::AddBoolean {
                spec: spec.clone(),
                relates: Vec::new(),
            });
            match op.refusal {
                Some(r) => println!("== {what}: {w}: NO {r}"),
                None => {
                    s.perform(SessionOp::Undo);
                    s.pump();
                    go(&mut s, spec, &format!("{what}: {w}"));
                }
            }
        }
    }
}

/// A list that is a tool of a cut, through a union, and a mirror of it.
#[test]
fn n6_shapes() {
    let (doc, [a, b, c, d]) = four_in_world();
    let (doc, l) = list(&doc, vec![one(b), one(d)]);
    let sub = |doc: &D, tool: RecipeNodeId| {
        common::inserted(
            doc,
            Node::Subtract {
                from: BodyRead::plain(Operand::Node(a)),
                tool: Bodies::Spelled(vec![one(tool)]),
            },
            t(),
        )
    };
    let (d1, cut1) = sub(&doc, l);
    let (d2, x) = common::inserted(
        &doc,
        Node::Union {
            members: Bodies::Spelled(vec![one(l)]),
        },
        t(),
    );
    let (d2, cut2) = sub(&d2, x);
    for (what, doc, k) in [("a - l", d1, cut1), ("a - ∪(l)", d2, cut2)] {
        let (doc, top) = list(&doc, vec![one(k), one(c)]);
        let mut s = session(&slot(&doc, top));
        for (w, spec) in [
            ("c ∪ b", u(&[c, b])),
            ("b ∪ c", u(&[b, c])),
            ("c - b", cut(c, &[b])),
        ] {
            let r = s.perform(SessionOp::AddBoolean {
                spec: spec.clone(),
                relates: Vec::new(),
            });
            match r.refusal {
                Some(r) => println!("== product [{what}, c]: {w}: NO {r}"),
                None => {
                    s.perform(SessionOp::Undo);
                    s.pump();
                    go(&mut s, spec, &format!("product [{what}, c]: {w}"));
                }
            }
        }
    }
}

/// One list on both sides of a cut: itself, through a union, and as two
/// members of one pattern of it, the tool's `b` standing on the other's `c`.
#[test]
fn n7_the_list_on_both_sides() {
    let (doc, [_, b, c, d]) = four_in_world();
    let (doc, l) = list(&doc, vec![one(b), one(c)]);
    let mut s = session(&doc);
    let p = session_insert(&mut s, row(l.into(), TargetAxis::Y, 2, 0.1));
    let of = |doc: &D, from: BodyRead<Formula>, tool: BodyRead<Formula>| {
        common::inserted(
            doc,
            Node::Subtract {
                from,
                tool: Bodies::Spelled(vec![Spell::One(tool)]),
            },
            t(),
        )
    };
    let plain = |n: RecipeNodeId| BodyRead::plain(Operand::Node(n));
    let (d1, x1) = of(&doc, plain(l), plain(l));
    let (d2, m) = list(&doc, vec![one(l), one(d)]);
    let (d2, x2) = of(&d2, plain(m), plain(l));
    let (d3, x3) = of(s.committed_doc(), member(p, 0), member(p, 1));
    for (what, doc, x) in [
        ("l - l", d1, x1),
        ("[l,d] - l", d2, x2),
        ("P[0] - P[1], P of l", d3, x3),
    ] {
        let (doc, top) = list(&doc, vec![one(x), one(d)]);
        let mut s = session(&slot(&doc, top));
        for (w, spec) in [
            ("d ∪ b", u(&[d, b])),
            ("b ∪ d", u(&[b, d])),
            ("d - b", cut(d, &[b])),
        ] {
            let r = s.perform(SessionOp::AddBoolean {
                spec: spec.clone(),
                relates: Vec::new(),
            });
            match r.refusal {
                Some(r) => println!("== product [{what}, d]: {w}: NO {r}"),
                None => {
                    s.perform(SessionOp::Undo);
                    s.pump();
                    go(&mut s, spec, &format!("product [{what}, d]: {w}"));
                    let Ok(op) = combine(&s, u(&[d, b])) else {
                        continue;
                    };
                    let was = vol(&session(&slot(s.committed_doc(), x)));
                    s.perform(op);
                    let now = vol(&session(&slot(s.committed_doc(), x)));
                    s.perform(SessionOp::Undo);
                    s.pump();
                    println!("   the cut alone: {was} -> {now}");
                }
            }
        }
    }
}

/// A list that is a tool through a feature: a cut of it, and a shell.
#[test]
fn n8_a_tool_through_a_feature() {
    let (doc, [a, b, c, d]) = four_in_world();
    let (doc, l) = list(&doc, vec![one(b), one(d)]);
    let plain = |n: RecipeNodeId| BodyRead::plain(Operand::Node(n));
    let minus = |doc: &D, from: RecipeNodeId, tool: RecipeNodeId| {
        common::inserted(
            doc,
            Node::Subtract {
                from: plain(from),
                tool: Bodies::Spelled(vec![one(tool)]),
            },
            t(),
        )
    };
    let (d1, cut_l) = minus(&doc, l, c);
    let (d1, x1) = minus(&d1, a, cut_l);
    let (d2, shell) = common::inserted(&doc, Node::shell(plain(l), len(0.001), Vec::new()), t());
    let (d2, x2) = minus(&d2, a, shell);
    for (what, doc, x) in [("a - (l - c)", d1, x1), ("a - shell(l)", d2, x2)] {
        let (doc, top) = list(&doc, vec![one(x), one(c)]);
        let mut s = session(&slot(&doc, top));
        for (w, spec) in [("c ∪ b", u(&[c, b])), ("b ∪ c", u(&[b, c]))] {
            match combine(&s, spec.clone()) {
                Err(why) => println!(
                    "== product [{what}, c]: {w}: NO {}",
                    why.chars().take(60).collect::<String>()
                ),
                Ok(_) => {
                    go(&mut s, spec, &format!("product [{what}, c]: {w}"));
                }
            }
        }
    }
}

fn minus(doc: &D, from: BodyRead<Formula>, tool: BodyRead<Formula>) -> (D, RecipeNodeId) {
    common::inserted(
        doc,
        Node::Subtract {
            from,
            tool: Bodies::Spelled(vec![Spell::One(tool)]),
        },
        t(),
    )
}
fn plain(n: RecipeNodeId) -> BodyRead<Formula> {
    BodyRead::plain(Operand::Node(n))
}
/// The combines of `x` and `y` in both orders, and the first cut by the
/// second.
fn thrice(s: &mut DocSession, x: RecipeNodeId, y: RecipeNodeId, what: &str) {
    for (w, spec) in [
        ("e ∪ b", u(&[x, y])),
        ("b ∪ e", u(&[y, x])),
        ("e - b", cut(x, &[y])),
    ] {
        match combine(s, spec.clone()) {
            Err(_) => {
                let r = s
                    .perform(SessionOp::AddBoolean {
                        spec,
                        relates: Vec::new(),
                    })
                    .refusal;
                println!(
                    "== {what}: {w}: NO {}",
                    r.map_or_else(|| "?".into(), |r| r.to_string())
                );
            }
            Ok(_) => {
                go(s, spec, &format!("{what}: {w}"));
            }
        }
    }
}

/// PR 10758: what a piece reads, what the product does not show, a cut in a
/// cut's tool, an intersection.
#[test]
fn q1_shaping() {
    let (doc, [a, b, c, d]) = four_in_world();
    let top = |doc: &D, of: &[RecipeNodeId]| {
        let (doc, l) = list(doc, of.iter().map(|&n| one(n)).collect());
        slot(&doc, l)
    };
    // The tool is a piece of a copy of a group, and the piece a list.
    let (g, m) = list(&doc, vec![one(b), one(d)]);
    let (g, group) = list(&g, vec![one(m)]);
    let (g, p) = common::inserted(&g, common::world_place(group.into()), t());
    let pick = |doc: &D, of: RecipeNodeId| {
        BodyRead::plain(Operand::pick(
            Operand::Node(p),
            vec![doc.output(of, 0).expect("a body")],
        ))
    };
    let (g1, x) = minus(&g, plain(a), pick(&g, m));
    thrice(
        &mut session(&top(&g1, &[x, c])),
        c,
        b,
        "Q1 [a - (piece m of a copy), c], m=[b,d]",
    );
    let (g2, x) = minus(&g, plain(a), plain(p));
    thrice(
        &mut session(&top(&g2, &[x, c])),
        c,
        b,
        "Q1 [a - (the copy), c], m=[b,d]",
    );
    // The product is a piece.
    let (w, l) = list(&doc, vec![one(b), one(d)]);
    let (w, x) = minus(&w, plain(a), plain(l));
    let (w, both) = list(&w, vec![one(x), one(c)]);
    let (w, p) = common::inserted(&w, common::world_place(both.into()), t());
    let of = vec![w.output(x, 0).expect("x")];
    let piece = pncad::document::apply(
        &w,
        &DocEdit::SetProduct {
            product: Some(Operand::pick(Operand::Node(p), of)),
        },
        t(),
    )
    .expect("slot")
    .doc;
    thrice(
        &mut session(&piece),
        c,
        b,
        "Q1 product: the piece a - l of a copy",
    );
    let (w1, k) = list(
        &w,
        vec![
            Spell::One(BodyRead::plain(Operand::pick(
                Operand::Node(p),
                vec![w.output(x, 0).expect("x")],
            ))),
            one(d),
        ],
    );
    thrice(
        &mut session(&slot(&w1, k)),
        c,
        b,
        "Q1 product [the piece a - l of a copy, d]",
    );
    // Nothing in the product.
    let (w, l) = list(&doc, vec![one(b), one(d)]);
    let (w, x) = minus(&w, plain(a), plain(l));
    let (w, _) = list(&w, vec![one(c)]);
    let mut s = session(&w);
    for (what, spec) in [("e ∪ b", u(&[c, b])), ("b ∪ e", u(&[b, c]))] {
        match combine(&s, spec) {
            Err(why) => println!(
                "== Q1 no product, a - l drawn: {what}: NO {}",
                why.chars().take(50).collect::<String>()
            ),
            Ok(op) => {
                let was = vol(&session(&slot(s.committed_doc(), x)));
                s.perform(op);
                s.pump();
                println!(
                    "== Q1 no product, a - l drawn: {what}: a - l goes {was} -> {}",
                    vol(&session(&slot(s.committed_doc(), x)))
                );
                s.perform(SessionOp::Undo);
                s.pump();
            }
        }
    }
    // A cut in the tool of a cut.
    let (w, l) = list(&doc, vec![one(b), one(d)]);
    let (w, inner) = minus(&w, plain(a), plain(l));
    let (w, big) = common::inserted(
        &w,
        Node::Union {
            members: Bodies::Spelled(vec![one(a), one(b)]),
        },
        t(),
    );
    let (w, x) = minus(&w, plain(big), plain(inner));
    thrice(
        &mut session(&top(&w, &[x, c])),
        c,
        b,
        "Q1 [(a∪b) - (a - l), c]",
    );
    let (w, l) = list(&doc, vec![one(b), one(d)]);
    let (w, inner) = minus(&w, plain(a), plain(l));
    let (w, x) = minus(&w, plain(l), plain(inner));
    thrice(&mut session(&top(&w, &[x, c])), c, b, "Q1 [l - (a - l), c]");
    // Far copies of the list itself.
    let (w, l) = list(&doc, vec![one(b), one(d)]);
    let (w, far) = place(&w, l, [0.0, 0.0, 0.5]);
    let (w, x) = minus(&w, plain(l), plain(far));
    thrice(
        &mut session(&top(&w, &[x, c])),
        c,
        b,
        "Q1 [l - a far copy of l, c]",
    );
    // Intersections.
    for (what, others) in [("[l ∩ a, c]", vec![c]), ("[l ∩ a]", vec![])] {
        let (w, l) = list(&doc, vec![one(b), one(d)]);
        let (w, x) = common::inserted(
            &w,
            Node::Intersect {
                members: Bodies::Spelled(vec![one(l), one(a)]),
            },
            t(),
        );
        let mut of = vec![x];
        of.extend(others);
        thrice(
            &mut session(&top(&w, &of)),
            c,
            b,
            &format!("Q1 product {what}"),
        );
    }
    let (w, l) = list(&doc, vec![one(b), one(d)]);
    let (w, x) = minus(&w, plain(a), plain(l));
    thrice(
        &mut session(&top(&w, &[x])),
        c,
        b,
        "Q1 product [a - l], e in nothing",
    );
    thrice(
        &mut session(&top(&w, &[x, l])),
        c,
        b,
        "Q1 product [a - l, l], e in nothing",
    );
    thrice(
        &mut session(&top(&w, &[x, l, c])),
        c,
        b,
        "Q1 product [a - l, l, e]",
    );
}

/// [`sweep`] over documents that cut, share and shell, the product a list
/// of two of them.
fn shaped_sweep(seed: u64, rounds: usize) {
    let mut state = seed;
    let mut below = |n: usize| {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        usize::try_from((state >> 33) % (n as u64)).expect("small")
    };
    let (start, world) = four_in_world();
    for round in 0..rounds {
        let mut doc = start.clone();
        let mut nodes: Vec<(String, RecipeNodeId)> = ["a", "b", "c", "d"]
            .iter()
            .zip(world)
            .map(|(n, id)| ((*n).to_owned(), id))
            .collect();
        for step in 0..4 + below(2) {
            let first = below(nodes.len());
            let mut second = below(nodes.len());
            if second == first {
                second = (first + 1) % nodes.len();
            }
            let ((n1, x), (n2, y)) = (nodes[first].clone(), nodes[second].clone());
            let short = |n: &str| n.split('=').next().expect("a name").to_owned();
            let (n1, n2) = (short(&n1), short(&n2));
            let pair = || Bodies::Spelled(vec![one(x), one(y)]);
            let (node, said) = match if step == 0 { 0 } else { below(8) } {
                0 | 1 => (Node::Assemble { members: pair() }, format!("[{n1},{n2}]")),
                2 => (common::world_place(x.into()), format!("copy({n1})")),
                3 => (Node::Union { members: pair() }, format!("{n1}∪{n2}")),
                4 | 5 => (
                    Node::Subtract {
                        from: plain(x),
                        tool: Bodies::Spelled(vec![one(y)]),
                    },
                    format!("{n1}-{n2}"),
                ),
                6 => (Node::Intersect { members: pair() }, format!("{n1}∩{n2}")),
                _ => (
                    Node::shell(plain(x), len(0.001), Vec::new()),
                    format!("shell({n1})"),
                ),
            };
            let copy = matches!(node, Node::Place { .. });
            let (mut next, id) = common::inserted(&doc, node, t());
            if copy {
                next = drawn::pinned(next, id, &drawn::translated([0.0, 0.0, 0.3]));
            }
            doc = next;
            nodes.push((format!("n{}={said}", nodes.len()), id));
        }
        let (p, q) = (4 + below(nodes.len() - 4), below(4));
        let (next, top) = list(&doc, vec![one(nodes[p].1), one(nodes[q].1)]);
        let mut s = session(&slot(&next, top));
        if vol(&s).contains("FAULT") {
            continue;
        }
        let said: Vec<_> = nodes[4..].iter().map(|(n, _)| n.as_str()).collect();
        let short = |n: &str| n.split('=').next().expect("a name").to_owned();
        let head = format!(
            "{} product [{},{}]",
            said.join(" "),
            short(&nodes[p].0),
            nodes[q].0
        );
        for _ in 0..4 {
            let (first, mut second) = (below(4), below(4));
            if second == first {
                second = (first + 1) % 4;
            }
            let (spec, op) = if below(4) == 0 {
                (cut(nodes[first].1, &[nodes[second].1]), "-")
            } else {
                (u(&[nodes[first].1, nodes[second].1]), "∪")
            };
            let was = vol(&s);
            let out = match combine(&s, spec) {
                Err(why) => format!(
                    "NO {}",
                    why.split("why: ")
                        .nth(1)
                        .unwrap_or(&why)
                        .chars()
                        .take(24)
                        .collect::<String>()
                ),
                Ok(op) => {
                    let before = s.committed_doc().clone();
                    s.perform(op);
                    s.pump();
                    let now = vol(&s);
                    s.perform(SessionOp::Undo);
                    s.pump();
                    let same = s.committed_doc().bit_eq(&before);
                    format!(
                        "{was} -> {}{}",
                        now.chars().take(40).collect::<String>(),
                        if same { "" } else { " UNDO DIFFERS" }
                    )
                }
            };
            println!(
                "@@ #{seed}.{round} {head} | {}{op}{} => {out}",
                nodes[first].0, nodes[second].0
            );
        }
    }
}
#[test]
fn r1_sweep() {
    shaped_sweep(5, 60);
}
#[test]
fn r2_sweep() {
    shaped_sweep(66, 60);
}
#[test]
fn r3_sweep() {
    shaped_sweep(777, 60);
}
#[test]
fn r4_sweep() {
    shaped_sweep(8888, 60);
}

/// PR 10758, second look: the body cut shown through a copy or a feature,
/// the tool listed itself; and the volume of what showed the body cut.
#[test]
fn q3_where_the_result_stands() {
    let (doc, [a, b, c, d]) = four_in_world();
    let (doc, g) = list(&doc, vec![one(a), one(c)]);
    let (d1, copy) = place(&doc, g, [0.0, 0.0, 0.3]);
    let (d2, shell) = common::inserted(&doc, Node::shell(plain(g), len(0.001), Vec::new()), t());
    let (d3, less) = minus(&doc, plain(g), plain(d));
    let (d4, joined) = common::inserted(
        &doc,
        Node::Union {
            members: Bodies::Spelled(vec![one(g), one(d)]),
        },
        t(),
    );
    let (d5, k) = list(&doc, vec![one(g), one(d)]);
    let (d5, p) = place(&d5, k, [0.0, 0.0, 0.3]);
    let of = vec![d5.output(g, 0).expect("g")];
    let (d5, pick) = list(&d5, vec![one(Operand::pick(Operand::Node(p), of))]);
    for (what, doc, x) in [
        ("a far copy of g", d1, copy),
        ("shell(g)", d2, shell),
        ("g - d", d3, less),
        ("g ∪ d", d4, joined),
        ("a piece g of a copy", d5, pick),
    ] {
        let (doc, top) = list(&doc, vec![one(x), one(b)]);
        let mut s = session(&slot(&doc, top));
        for (w, spec) in [
            ("a - b", cut(a, &[b])),
            ("a ∪ b", u(&[a, b])),
            ("b ∪ a", u(&[b, a])),
            ("a ∩ b", BooleanSpec::Intersect(vec![a.into(), b.into()])),
        ] {
            let alone = |s: &DocSession| vol(&session(&slot(s.committed_doc(), x)));
            let op = combine(&s, spec.clone());
            let mut parts = String::new();
            if let Ok(op) = op {
                let was = alone(&s);
                let made = s.perform(op).made;
                s.pump();
                let top_reads: Vec<_> = s
                    .committed_doc()
                    .upstream(top)
                    .iter()
                    .map(|&n| kind(s.committed_doc(), n))
                    .collect();
                let in_g = made.is_some_and(|m| s.committed_doc().upstream(g).contains(&m));
                parts = format!(
                    "{was} -> {}; the result is in g: {in_g}; the product reads {top_reads:?}",
                    alone(&s)
                );
                s.perform(SessionOp::Undo);
                s.pump();
            }
            go(
                &mut s,
                spec,
                &format!("Q3 product [{what}, b], g=[a,c]: {w}"),
            );
            println!("   what showed a: {parts}");
        }
    }
}

/// [`shaped_sweep`] with picked pieces, unions of two loose bodies alone; a
/// line says LOWER where the product's volume falls.
fn pieced_sweep(seed: u64, rounds: usize) {
    let mut state = seed;
    let mut below = |n: usize| {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        usize::try_from((state >> 33) % (n as u64)).expect("small")
    };
    let (start, world) = four_in_world();
    for round in 0..rounds {
        let mut doc = start.clone();
        let mut nodes: Vec<(String, RecipeNodeId)> = ["a", "b", "c", "d"]
            .iter()
            .zip(world)
            .map(|(n, id)| ((*n).to_owned(), id))
            .collect();
        let short = |n: &str| n.split('=').next().expect("a name").to_owned();
        for step in 0..4 {
            let first = below(nodes.len());
            let mut second = below(nodes.len());
            if second == first {
                second = (first + 1) % nodes.len();
            }
            let ((n1, x), (n2, y)) = (nodes[first].clone(), nodes[second].clone());
            let (n1, n2) = (short(&n1), short(&n2));
            let pair = || Bodies::Spelled(vec![one(x), one(y)]);
            let (node, said) = match if step == 0 { 0 } else { below(8) } {
                0 | 1 => (Node::Assemble { members: pair() }, format!("[{n1},{n2}]")),
                2 => (common::world_place(x.into()), format!("copy({n1})")),
                3 => (Node::Union { members: pair() }, format!("{n1}∪{n2}")),
                4 | 5 => (
                    Node::Subtract {
                        from: plain(x),
                        tool: Bodies::Spelled(vec![one(y)]),
                    },
                    format!("{n1}-{n2}"),
                ),
                6 => (Node::Intersect { members: pair() }, format!("{n1}∩{n2}")),
                _ => {
                    // A group of the two, its copy, and the first as a piece.
                    let (next, group) = list(&doc, vec![one(x), one(y)]);
                    let (next, copy) =
                        common::inserted(&next, common::world_place(group.into()), t());
                    doc = next;
                    let Some(of) = doc.read_of_node(x) else {
                        continue;
                    };
                    let pick = Operand::pick(Operand::Node(copy), vec![of]);
                    if below(2) == 0 {
                        let third = below(4);
                        (
                            Node::Subtract {
                                from: plain(world[third]),
                                tool: Bodies::Spelled(vec![one(pick)]),
                            },
                            format!("{}-piece {n1} of copy[{n1},{n2}]", nodes[third].0),
                        )
                    } else {
                        (
                            Node::Assemble {
                                members: Bodies::Spelled(vec![one(pick)]),
                            },
                            format!("[piece {n1} of copy[{n1},{n2}]]"),
                        )
                    }
                }
            };
            let copy = matches!(node, Node::Place { .. });
            let (mut next, id) = common::inserted(&doc, node, t());
            if copy {
                next = drawn::pinned(next, id, &drawn::translated([0.0, 0.0, 0.3]));
            }
            doc = next;
            nodes.push((format!("n{}={said}", nodes.len()), id));
        }
        let (p, q) = (4 + below(nodes.len() - 4), below(4));
        let (next, top) = list(&doc, vec![one(nodes[p].1), one(nodes[q].1)]);
        let mut s = session(&slot(&next, top));
        if vol(&s).contains("FAULT") {
            continue;
        }
        let said: Vec<_> = nodes[4..].iter().map(|(n, _)| n.as_str()).collect();
        let head = format!(
            "{} product [{},{}]",
            said.join(" "),
            short(&nodes[p].0),
            nodes[q].0
        );
        for _ in 0..4 {
            let (first, mut second) = (below(4), below(4));
            if second == first {
                second = (first + 1) % 4;
            }
            let cuts = below(3) == 0;
            let spec = if cuts {
                cut(nodes[first].1, &[nodes[second].1])
            } else {
                u(&[nodes[first].1, nodes[second].1])
            };
            let was = vol(&s);
            let out = match combine(&s, spec) {
                Err(why) => format!(
                    "NO {}",
                    why.split("why: ")
                        .nth(1)
                        .unwrap_or(&why)
                        .chars()
                        .take(16)
                        .collect::<String>()
                ),
                Ok(op) => {
                    let before = s.committed_doc().clone();
                    let made = s.perform(op).made;
                    s.pump();
                    let now = vol(&s);
                    let after = s.committed_doc().clone();
                    let in_lists: Vec<_> = nodes
                        .iter()
                        .chain([&("top".to_owned(), top)])
                        .filter(|(_, n)| {
                            after.node(*n).is_some()
                                && matches!(after.node(*n), Some(Node::Assemble { .. }))
                                && made.is_some_and(|m| after.upstream(*n).contains(&m))
                        })
                        .map(|(n, _)| short(n))
                        .collect();
                    s.perform(SessionOp::Undo);
                    s.pump();
                    let same = s.committed_doc().bit_eq(&before);
                    let number = |v: &str| v.split(' ').next().and_then(|v| v.parse::<f64>().ok());
                    let lower = !cuts
                        && number(&now)
                            .zip(number(&was))
                            .is_some_and(|(n, w)| n < w - 1e-6);
                    format!(
                        "{was} -> {}{}{} in {in_lists:?}",
                        now.chars().take(40).collect::<String>(),
                        if same { "" } else { " UNDO DIFFERS" },
                        if lower { " LOWER" } else { "" }
                    )
                }
            };
            println!(
                "@@ #{seed}.{round} {head} | {}{}{} => {out}",
                nodes[first].0,
                if cuts { "-" } else { "∪" },
                nodes[second].0
            );
        }
    }
}
#[test]
fn w1_sweep() {
    pieced_sweep(91, 70);
}
#[test]
fn w2_sweep() {
    pieced_sweep(929, 70);
}
#[test]
fn w3_sweep() {
    pieced_sweep(9393, 70);
}
#[test]
fn w4_sweep() {
    pieced_sweep(94949, 70);
}

/// A plate in a list that is drilled, cut again by a second drill that the
/// product lists itself.
#[test]
fn q4_a_second_cut_keeps_the_first() {
    let (doc, [a, b, c, _]) = four_in_world();
    let (doc, first) = place(&doc, b, [0.02, 0.01, 0.0]);
    let (doc, g) = list(&doc, vec![one(a), one(c)]);
    let (doc, x) = minus(&doc, plain(g), plain(first));
    let (doc, top) = list(&doc, vec![one(x), one(b)]);
    let mut s = session(&slot(&doc, top));
    println!(
        "   the drilled list alone: {}",
        vol(&session(&slot(&doc, x)))
    );
    go(
        &mut s,
        cut(a, &[b]),
        "Q4 product [[a,c] - t, b], t in a: a - b",
    );
    go(&mut s, u(&[a, b]), "Q4 the same: a ∪ b");
}

/// PR 10758, the narrow look. A second drill that meets the first along an
/// edge, by the press and by hand, and one that stands clear of it.
#[test]
fn q5_a_second_cut() {
    let (doc, [a, b, c, _]) = four_in_world();
    let error = |s: &DocSession| {
        let (doc, ev) = s.landed_pair().expect("landed");
        doc.ids().into_iter().find_map(|n| {
            ev.node_error(n).map(|e| {
                let said = format!("{e:?}");
                let from = said.find("kind:").unwrap_or(0);
                format!(
                    "{}: {}",
                    kind(doc, n),
                    said[from..].chars().take(190).collect::<String>()
                )
            })
        })
    };
    for (what, at) in [
        ("along an edge", [0.02, 0.01, 0.0]),
        ("clear of it", [0.025, 0.01, 0.0]),
    ] {
        let (doc, t0) = place(&doc, b, at);
        let (doc, g) = list(&doc, vec![one(a), one(c)]);
        let (doc, x) = minus(&doc, plain(g), plain(t0));
        let (doc, top) = list(&doc, vec![one(x), one(b)]);
        let mut s = session(&slot(&doc, top));
        go(&mut s, cut(a, &[b]), &format!("Q5 drills {what}: a - b"));
        let op = combine(&s, cut(a, &[b])).expect("offered");
        s.perform(op);
        s.pump();
        println!("   by the press: {:?}", error(&s));
        let (hand, r) = minus(&doc, plain(a), plain(b));
        let (hand, g2) = list(&hand, vec![one(r), one(c)]);
        let (hand, x2) = minus(&hand, plain(g2), plain(t0));
        let s = session(&slot(&hand, x2));
        println!("   by hand: {} {:?}", vol(&s), error(&s));
    }
}

/// The body cut is a drill of the product, or in a list that feeds nothing
/// or another body.
#[test]
fn q6_the_body_cut_in_other_lists() {
    let (doc, [a, b, c, d]) = four_in_world();
    let top = |doc: &D, of: &[RecipeNodeId]| {
        let (doc, l) = list(doc, of.iter().map(|&n| one(n)).collect());
        slot(&doc, l)
    };
    let run = |doc: &D,
               from: RecipeNodeId,
               tool: RecipeNodeId,
               watch: &[(&str, RecipeNodeId)],
               what: &str| {
        let mut s = session(doc);
        let spec = cut(from, &[tool]);
        match combine(&s, spec.clone()) {
            Err(_) => {
                let r = s
                    .perform(SessionOp::AddBoolean {
                        spec,
                        relates: Vec::new(),
                    })
                    .refusal;
                println!(
                    "== {what}: NO {}",
                    r.map_or_else(|| "?".into(), |r| r.to_string())
                );
            }
            Ok(op) => {
                let of = |s: &DocSession| -> Vec<String> {
                    watch
                        .iter()
                        .map(|(n, x)| {
                            format!("{n} {}", vol(&session(&slot(s.committed_doc(), *x))))
                        })
                        .collect()
                };
                let was = of(&s);
                s.perform(op);
                s.pump();
                let now = of(&s);
                s.perform(SessionOp::Undo);
                s.pump();
                go(&mut s, spec, what);
                println!("   {was:?} -> {now:?}");
            }
        }
    };
    // The plate is `a`, the drill `b`; the press cuts the drill by the plate.
    let (w, g) = list(&doc, vec![one(a), one(c)]);
    let (w, l) = list(&w, vec![one(b), one(d)]);
    let (w, x) = minus(&w, plain(g), plain(l));
    run(
        &slot(&w, x),
        b,
        a,
        &[("x", x)],
        "Q6 product g - l, g=[a,c], l=[b,d]: b - a",
    );
    run(
        &top(&w, &[x, a]),
        b,
        a,
        &[("x", x)],
        "Q6 product [g - l, a]: b - a",
    );
    let (w2, x2) = minus(&doc, plain(a), plain(b));
    run(
        &top(&w2, &[x2, a]),
        b,
        a,
        &[("x", x2)],
        "Q6 product [a - b, a], no list of drills: b - a",
    );
    let (w3, l3) = list(&doc, vec![one(b), one(d)]);
    let (w3, x3) = minus(&w3, plain(a), plain(l3));
    run(
        &top(&w3, &[x3, a]),
        b,
        a,
        &[("x", x3)],
        "Q6 product [a - l, a]: b - a",
    );
    run(
        &top(&w3, &[x3, c]),
        b,
        c,
        &[("x", x3)],
        "Q6 product [a - l, c]: b - c",
    );
    let (w4, m) = common::inserted(
        &w3,
        Node::Intersect {
            members: Bodies::Spelled(vec![one(l3), one(a)]),
        },
        t(),
    );
    run(
        &top(&w4, &[m, a]),
        b,
        a,
        &[("l ∩ a", m)],
        "Q6 product [l ∩ a, a]: b - a",
    );
    // Lists outside the product that hold the body cut `a`.
    let (w, k) = list(&doc, vec![one(a), one(d)]);
    run(
        &top(&w, &[b, c]),
        a,
        b,
        &[("k", k)],
        "Q6 k=[a,d] feeds nothing: a - b",
    );
    let (w, y) = common::inserted(&w, Node::shell(plain(k), len(0.001), Vec::new()), t());
    run(
        &top(&w, &[b, c]),
        a,
        b,
        &[("shell(k)", y)],
        "Q6 shell(k) unread: a - b",
    );
    let mut s = session(&w);
    let block = common::xy_box_in(&mut s, [0.1, 0.1, 0.03]);
    let (w, block) = place(s.committed_doc(), block, [0.0, 0.0, -0.005]);
    let (w, y) = minus(&w, plain(block), plain(k));
    run(
        &top(&w, &[b, c]),
        a,
        b,
        &[("block - k", y)],
        "Q6 block - k unread: a - b",
    );
    let (w, y) = minus(&w, plain(b), plain(k));
    run(
        &top(&w, &[b, c]),
        a,
        b,
        &[("b - k", y)],
        "Q6 b - k unread, b listed: a - b",
    );
}
