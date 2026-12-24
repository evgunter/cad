//! Review probes of #10773: documents of the reviewer's own, the door on
//! its cuts against the door on the whole document.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::block;
use crate::fixture::{self, insert, len};
use editor_core::coincide::{self, NamedCoincidence, Proof};
use editor_core::{
    BodyRead, CancelToken, Coord, EvalOptions, Evaluation, Formula, Node, Operand, ProfileDoc,
    RecipeNodeId, Stop, TargetAxis, VarId,
};
use geom_core::Tol;

type Rows = Vec<(RecipeNodeId, Vec<NamedCoincidence>)>;

fn evaluated(doc: &ProfileDoc, opts: &EvalOptions) -> Evaluation<f64> {
    editor_core::evaluate(doc, None, &CancelToken::new(), opts, Tol::witness()).expect("ran")
}

fn rows(doc: &ProfileDoc, opts: &EvalOptions) -> Rows {
    let ev = evaluated(doc, opts);
    let decided = ev
        .order
        .iter()
        .filter_map(|&node| Some((node, ev.value(node)?.coincidences.to_vec())))
        .filter(|(_, rows)| !rows.is_empty());
    let at_rest = crate::coincidence_door::at_rest_rows(doc, &ev)
        .into_iter()
        .map(|(node, row)| (node, vec![row]));
    decided.chain(at_rest).collect()
}

fn lent(rows: &Rows) -> Vec<(RecipeNodeId, &[NamedCoincidence])> {
    rows.iter().map(|(n, r)| (*n, &r[..])).collect()
}

/// A copy of `body` in `of`'s space by `values`.
fn copy_in(
    doc: ProfileDoc,
    body: RecipeNodeId,
    of: RecipeNodeId,
    values: Vec<(Coord<Operand>, Formula)>,
) -> (ProfileDoc, RecipeNodeId) {
    let placed = editor_core::Placed::of(&doc, Vec::new(), values);
    let source = fixture::body_read(&doc, body.into());
    let target = Operand::Var(fixture::space(&doc, of));
    insert(
        doc,
        Node::place(BodyRead::plain(source), target, placed.bundle()),
    )
}

/// The union of `base` and every member of `family`.
fn on_base(
    doc: ProfileDoc,
    base: RecipeNodeId,
    family: RecipeNodeId,
) -> (ProfileDoc, RecipeNodeId) {
    let read = |node| {
        let out = doc.output(node, 0).expect("a body");
        BodyRead::plain(Operand::Var(out))
    };
    let members = editor_core::Bodies::Spelled(vec![
        editor_core::Spell::One(read(base)),
        editor_core::Spell::All(read(family)),
    ]);
    insert(doc, Node::Union { members })
}

/// **A binder of two indices, `rows` by `cols`, that yields a post which
/// reads only `reads`** (0: the first index, 1: the second, 2: both),
/// the posts standing on a slab, and the union of slab and posts.
fn posts(id: &str, (n, m): (i64, i64), reads: u8) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived(id, Tol::witness());
    let (doc, slab) = block(doc, (-1.0, 9.0), (-1.0, 9.0), 1.0);
    let (doc, post) = block(doc, (0.0, 1.0), (0.0, 1.0), 0.5);
    let (doc, i) = fixture::index(doc, "i", n);
    // No second index where `m` is none.
    let (doc, j) = match m {
        0 => (doc, i),
        _ => fixture::index_of(doc, "j", Formula::count(m), Some(i)),
    };
    let along = |k: VarId| Formula::mul(fixture::scalar_of(k), len(3.0)).expect("a length");
    let mut values = vec![(Coord::slide(TargetAxis::Z), len(1.0))];
    match reads {
        0 => values.push((Coord::slide(TargetAxis::X), along(i))),
        1 => values.push((Coord::slide(TargetAxis::Y), along(j))),
        _ => {
            values.push((Coord::slide(TargetAxis::X), along(i)));
            values.push((Coord::slide(TargetAxis::Y), along(j)));
        }
    }
    let (doc, copies) = copy_in(doc, post, slab, values);
    let doc = fixture::yielded(doc, copies);
    on_base(doc, slab, copies).0
}

/// [`posts`] reading the first index, the slab's depth and the height the
/// posts stand at one variable: each rest is one plane by construction of
/// the numbers.
fn posts_at_h(id: &str, (n, m): (i64, i64)) -> ProfileDoc {
    use editor_core::{Dimension, DocEdit, FreeVar, SlotId, VarDecl, VarName};
    let doc = ProfileDoc::empty_derived(id, Tol::witness());
    let h = || Formula::named(VarName::from_static("h"), Dimension::Length);
    let declare = DocEdit::DeclareVar {
        name: VarName::from_static("h"),
        def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 1.0)),
    };
    let doc = fixture::step(doc, declare).0;
    let (doc, slab) = block(doc, (-1.0, 9.0), (-1.0, 9.0), 1.0);
    let deep = DocEdit::SetParam {
        node: slab,
        slot: SlotId::Distance,
        value: h().into(),
        fresh: Vec::new(),
    };
    let doc = fixture::step(doc, deep).0;
    let (doc, post) = block(doc, (0.0, 1.0), (0.0, 1.0), 0.5);
    let (doc, i) = fixture::index(doc, "i", n);
    let (doc, _) = fixture::index_of(doc, "j", Formula::count(m), Some(i));
    let along = Formula::mul(fixture::scalar_of(i), len(3.0)).expect("a length");
    let values = vec![
        (Coord::slide(TargetAxis::X), along),
        (Coord::slide(TargetAxis::Z), h()),
    ];
    let (doc, copies) = copy_in(doc, post, slab, values);
    let doc = fixture::yielded(doc, copies);
    on_base(doc, slab, copies).0
}

/// [`posts`]'s `2x2` reading the first index, beside a second yield of
/// its binder that reads both and that no union takes.
fn beside_a_grid(id: &str) -> ProfileDoc {
    let doc = posts(id, (2, 2), 0);
    let find = |name| doc.var_named(name).expect("an index");
    let (i, j) = (find("i"), find("j"));
    let (doc, small) = block(doc.clone(), (0.0, 0.5), (0.0, 0.5), 0.5);
    let along = |k: VarId| Formula::mul(fixture::scalar_of(k), len(2.0)).expect("a length");
    let values = vec![
        (Coord::slide(TargetAxis::X), along(i)),
        (Coord::slide(TargetAxis::Y), along(j)),
        (Coord::slide(TargetAxis::Z), len(40.0)),
    ];
    let (doc, copies) = copy_in(doc, small, small, values);
    fixture::yielded(doc, copies)
}

/// One post of a `2x2` binder's that reads the first index, read alone
/// by both its indices, on a slab.
fn one_member(id: &str) -> ProfileDoc {
    let doc = posts(id, (2, 2), 0);
    let at = |want: fn(&Node<editor_core::ProfileProgram>) -> bool| {
        (doc.ids().into_iter())
            .filter(|&id| doc.node(id).is_some_and(want))
            .collect::<Vec<_>>()
    };
    let slab = at(|n| matches!(n, Node::Extrude { .. }))[0];
    let family = at(|n| matches!(n, Node::Place { .. }))[0];
    let one = vec![Formula::count(1), Formula::count(1)];
    let (doc, member) = fixture::member_at(doc.clone(), family, one);
    let read = |node| BodyRead::plain(Operand::Var(doc.output(node, 0).expect("a body")));
    let members = editor_core::Bodies::spelled(vec![read(slab), read(member)]);
    insert(doc.clone(), Node::Union { members }).0
}

/// **A housing, and a shaft and a collar both placed in it by values, a
/// third copy elsewhere mated onto the collar's axis**: the collar's
/// class holds a pose that no row's cut does.
fn chained(mated: bool) -> ProfileDoc {
    use crate::corpus::{Recorder, placed_in, revolved};
    use editor_core::{Dimension, ProgramStep, ProgramTarget};
    let two = |[x, y]: [f64; 2]| [len(x), len(y)];
    let rect = |inner: f64, outer: f64, (lo, hi): (f64, f64)| {
        let to = |x, y| ProgramTarget::Point(two([x, y]));
        vec![
            ProgramStep::At(two([inner, lo])),
            ProgramStep::LineTo(to(outer, lo)),
            ProgramStep::LineTo(to(outer, hi)),
            ProgramStep::LineTo(to(inner, hi)),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]
    };
    let none = || Formula::zero(Dimension::Angle);
    let by_values = |y: f64, spin: Formula| editor_core::Placed {
        mates: Vec::new(),
        values: vec![
            (Coord::slide(TargetAxis::X), len(0.0)),
            (Coord::slide(TargetAxis::Y), len(y)),
            (Coord::slide(TargetAxis::Z), len(0.0)),
            (Coord::Spin(Some(TargetAxis::X)), none()),
            (Coord::Spin(Some(TargetAxis::Y)), spin),
            (Coord::Spin(Some(TargetAxis::Z)), none()),
        ],
    };
    let mut r = Recorder::new();
    let housing = revolved(&mut r, rect(0.5, 1.0, (0.0, 1.0)));
    let shaft = revolved(&mut r, rect(0.0, 0.5, (-2.0, 1.5)));
    let quarter = Formula::turn_over(4).expect("a quarter turn");
    let shaft_copy = placed_in(
        &mut r,
        &housing.body(),
        shaft.body(),
        by_values(0.0, quarter),
    );
    let collar = revolved(&mut r, rect(0.5, 0.75, (0.0, 0.5)));
    let collar_copy = placed_in(
        &mut r,
        &housing.body(),
        collar.body(),
        by_values(-1.0, none()),
    );
    if mated {
        // The collar's outer wall, read in its copy.
        let wall = Operand::select(collar_copy, vec![collar.wall(&r, 2)]);
        let about = Operand::Pose(Box::new(editor_core::pose::PoseDef::Axis { of: wall }));
        let third = revolved(&mut r, rect(0.5, 0.75, (0.0, 0.5)));
        let placed = editor_core::Placed {
            mates: vec![crate::fixture::same(third.axis(), about)],
            values: vec![
                (Coord::slide(TargetAxis::Y), len(7.0)),
                (Coord::SPIN, none()),
            ],
        };
        placed_in(&mut r, &housing.body(), third.body(), placed);
    }
    r.insert(Node::Union {
        members: editor_core::Bodies::spelled(vec![
            BodyRead::plain(housing.body()),
            BodyRead::plain(Operand::output(collar_copy, 0)),
            BodyRead::plain(Operand::output(shaft_copy, 0)),
        ]),
    });
    r.doc
}

/// A document, by what makes it.
type Scene = (&'static str, fn() -> ProfileDoc);

/// Every document, by its name.
const SCENES: [Scene; 10] = [
    ("one index", || posts("r-one", (2, 1), 2)),
    ("2x1 reads i", || posts("r-2x1-i", (2, 1), 0)),
    ("2x2 reads i", || posts("r-2x2-i", (2, 2), 0)),
    ("2x2 reads j", || posts("r-2x2-j", (2, 2), 1)),
    ("2x2 reads both", || posts("r-2x2-ij", (2, 2), 2)),
    ("2x2 beside a grid", || beside_a_grid("r-beside")),
    ("at h, 2x1 reads i", || posts_at_h("r-at-h", (2, 1))),
    ("one member of 2x2", || one_member("r-member")),
    ("collar unmated", || chained(false)),
    ("collar mated onto", || chained(true)),
];

fn say(proofs: &[Vec<Proof>]) -> String {
    proofs
        .iter()
        .flatten()
        .map(|p| format!("{p:?}\n"))
        .collect()
}

/// Writes what this tree's door says of every scene to `$REVIEW_OUT`.
#[test]
#[ignore = "a dump, to compare two trees"]
fn review_dump() {
    let out = std::env::var("REVIEW_OUT").expect("REVIEW_OUT");
    let only = std::env::var("REVIEW_ONLY").unwrap_or_default();
    let mut text = String::new();
    for (name, made) in SCENES {
        if !name.contains(&only) {
            continue;
        }
        let doc = made();
        let opts = EvalOptions::default();
        let ev = evaluated(&doc, &opts);
        for id in doc.ids() {
            if let Some(e) = fixture::own_failure(&ev, id) {
                println!("{name}: {id:?} FAILED {:?}", e.kind.to_string());
            }
        }
        let rows = rows(&doc, &opts);
        let t = std::time::Instant::now();
        let proofs = coincide::prove(&doc, &lent(&rows), None, Tol::witness(), &Stop::default())
            .expect("ran");
        let n: usize = rows.iter().map(|(_, r)| r.len()).sum();
        let proven = proofs
            .iter()
            .flatten()
            .filter(|p| matches!(p, Proof::Structural(_)))
            .count();
        println!("{name}: {proven} of {n} proven, {:?}", t.elapsed());
        text.push_str(&format!("== {name}\n{}", say(&proofs)));
    }
    std::fs::write(out, text).unwrap();
}

/// **A proof on a cut says what one on the whole document says**, over
/// the scene `name`.
fn cut_is_whole(name: &str) {
    let (_, made) = SCENES
        .into_iter()
        .find(|(n, _)| *n == name)
        .expect("a scene");
    let doc = made();
    let opts = EvalOptions::default();
    let rows = rows(&doc, &opts);
    let said = |kept: &coincide::KeptProofs| {
        let stop = Stop::default();
        coincide::prove_keeping(&doc, &lent(&rows), None, Tol::witness(), &stop, kept).expect("ran")
    };
    let cut = said(&coincide::KeptProofs::default());
    let whole = said(&coincide::KeptProofs::uncut());
    let differ: Vec<_> = (cut.iter().flatten().zip(whole.iter().flatten()))
        .filter(|(a, b)| a != b)
        .collect();
    assert!(
        differ.is_empty(),
        "{name}: {} of {} rows differ, the first, on the cut then whole:\n{:#?}",
        differ.len(),
        cut.iter().flatten().count(),
        differ[0]
    );
}

#[test]
fn a_yield_reading_its_binders_first_index_of_two_with_one_member_of_the_second() {
    cut_is_whole("2x1 reads i");
}

#[test]
fn a_yield_reading_its_binders_first_index_of_two() {
    cut_is_whole("2x2 reads i");
}

#[test]
fn a_yield_reading_its_binders_second_index_of_two() {
    cut_is_whole("2x2 reads j");
}

#[test]
fn a_yield_reading_both_indices() {
    cut_is_whole("2x2 reads both");
}

#[test]
fn a_mate_elsewhere_onto_a_rows_copy() {
    cut_is_whole("collar mated onto");
}

#[test]
fn a_yield_beside_one_that_reads_more_indices() {
    cut_is_whole("2x2 beside a grid");
}

#[test]
fn one_member_of_a_yield_reading_the_first_index_of_two() {
    cut_is_whole("one member of 2x2");
}

#[test]
fn a_collar_nothing_is_mated_onto() {
    cut_is_whole("collar unmated");
}

/// **Each edit a finding names, made on the whole document, does what the
/// finding says**, in the scene where a mate elsewhere joins the class.
#[test]
fn the_edits_of_the_mated_collar_do_what_they_say_of_the_whole() {
    use crate::a_finding_names_an_edit_it_checked::{settled, unproven};
    let doc = chained(true);
    let (mut made, mut bad) = (0, Vec::new());
    for finding in unproven(&doc) {
        match settled(&doc, &finding) {
            Some(true) => made += 1,
            Some(false) => bad.push(finding.to_string()),
            None => {}
        }
    }
    assert!(
        made > 0 && bad.is_empty(),
        "{made} do; these do not: {bad:#?}"
    );
}

/// The rests here are proven on the whole document.
#[test]
fn a_proven_rest_of_a_yield_reading_the_first_index_of_two() {
    cut_is_whole("at h, 2x1 reads i");
}

/// Whether a row is proven and, where it is not, why: what may not depend
/// on the rows asked beside it (the edit may, by `prove`'s own words).
fn verdict(proof: &Proof) -> String {
    match proof {
        Proof::Structural(rung) => format!("{rung:?}"),
        Proof::Unproven { residual, .. } => format!(
            "{:?} {:?} {:?}",
            residual.constructions, residual.replay, residual.axes
        ),
    }
}

/// **A row is answered alike first, last, alone and among the rest**, each
/// from a store of its own.
#[test]
fn a_row_is_answered_alike_whatever_is_asked_beside_it() {
    let doc = posts("r-order", (1, 2), 1);
    let opts = EvalOptions::default();
    let all = rows(&doc, &opts);
    let said = |rows: &Rows| {
        let stop = Stop::default();
        coincide::prove(&doc, &lent(rows), None, Tol::witness(), &stop).expect("ran")
    };
    let together: Vec<String> = said(&all).iter().flatten().map(verdict).collect();
    let single: Rows = (all.iter())
        .flat_map(|(node, rows)| rows.iter().map(|row| (*node, vec![row.clone()])))
        .collect();
    assert_eq!(single.len(), together.len());
    for (at, one) in single.iter().enumerate() {
        // A row its site and cells tell from no other of its node's keeps
        // its place only among them.
        let twin = |(n, r): &&(RecipeNodeId, Vec<NamedCoincidence>)| {
            *n == one.0 && r[0].site == one.1[0].site
        };
        if single[..at].iter().any(|other| twin(&other)) {
            continue;
        }
        let alone = said(&vec![one.clone()]);
        assert_eq!(verdict(&alone[0][0]), together[at], "row {at} alone");
    }
    // The rows of one node keep their order, and the nodes swap theirs.
    let mut back = all.clone();
    back.reverse();
    let mut answered = said(&back);
    answered.reverse();
    let answered: Vec<String> = answered.iter().flatten().map(verdict).collect();
    assert_eq!(answered, together, "the nodes in the other order");
}

/// **A kept answer over a family whose yield leaves an index unread is the
/// whole document's**, after an edit beside it and its undo.
#[test]
fn a_kept_answer_over_an_index_no_yield_reads_is_the_whole_documents() {
    use editor_core::{DocEdit, FreeVar, VarDecl, VarName};
    let doc = posts("r-count", (2, 1), 0);
    let opts = EvalOptions::default();
    let kept = coincide::KeptProofs::default();
    let stop = Stop::default();
    let beside = fixture::step(
        doc.clone(),
        DocEdit::DeclareVar {
            name: VarName::from_static("beside"),
            def: VarDecl::Free(FreeVar::continuous(editor_core::Dimension::Length, 1.0)),
        },
    )
    .0;
    for doc in [&doc, &beside, &doc] {
        let rows = rows(doc, &opts);
        let ask = |kept| {
            coincide::prove_keeping(doc, &lent(&rows), None, Tol::witness(), &stop, kept)
                .expect("ran")
        };
        let t = std::time::Instant::now();
        let cut = ask(&kept);
        println!("kept door: {:?}, holding {}", t.elapsed(), kept.held());
        // A store a document: `uncut` keeps whole cuts by their seeds.
        assert!(
            cut == ask(&coincide::KeptProofs::uncut()),
            "a kept answer is not the whole document's"
        );
    }
}

/// **An index declared after a binder's last makes every family of the
/// binder another**, though it is no variable the cut held: a cut made
/// before it does not stand after it.
#[test]
fn an_index_declared_after_a_held_binders_changes_the_cut() {
    let doc = posts("r-added", (2, 0), 0);
    let i = doc.var_named("i").expect("the index");
    let added = fixture::index_of(doc.clone(), "j", Formula::count(1), Some(i)).0;
    let opts = EvalOptions::default();
    let kept = coincide::KeptProofs::default();
    let stop = Stop::default();
    for (what, doc) in [("before", &doc), ("after", &added), ("undone", &doc)] {
        let rows = rows(doc, &opts);
        let ask = |kept| {
            coincide::prove_keeping(doc, &lent(&rows), None, Tol::witness(), &stop, kept)
                .expect("ran")
        };
        let uncut = coincide::KeptProofs::uncut();
        let whole = ask(&uncut);
        assert!(
            ask(&kept) == whole,
            "{what}: the door says otherwise than of the whole"
        );
    }
}
