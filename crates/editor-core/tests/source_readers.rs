//! **What reads a source is asked again when the source is redefined**
//! (VARIABLES VR3, VR4): a selection of a source depends on the source's
//! body, so a cycle through it is refused and it evaluates after the
//! body; every definition and seat reading a redefined source, at any
//! depth, is held to what the load holds it to; a delete leaving a
//! source stranded writes what loads. Rows first written as the
//! re-check probes of PR 6856's fix pass (lane `placing-recheck-6856`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::block;
use crate::fixture::{insert, len, out, step};

use editor_core::{
    BodyRead, CapEnd, DocEdit, EditError, EntityKind, Formula, Node, Operand, ProfileDoc,
    StableName, VarDecl, VarId, VarName,
};
use geom_core::Tol;

fn placed(read: Operand) -> editor_core::AuthoredNode {
    Node::place(
        BodyRead::plain(read),
        Operand::Var(VarId::WORLD),
        editor_core::stand().bundle(),
    )
}

fn declared(doc: ProfileDoc, name: &'static str, decl: VarDecl) -> ProfileDoc {
    step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static(name),
            def: decl,
        },
    )
    .0
}

fn define(doc: &ProfileDoc, name: &'static str, decl: VarDecl) -> Result<ProfileDoc, EditError> {
    doc.apply(
        &DocEdit::DefineVar {
            var: VarName::from_static(name).into(),
            def: decl,
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .map(|a| a.doc)
}

fn name(n: &'static str) -> Operand {
    Operand::Name(VarName::from_static(n))
}

/// What `doc` writes saves and loads back.
fn round_trips(what: &str, doc: &ProfileDoc) {
    let text = editor_core::save(doc, Tol::witness())
        .unwrap_or_else(|e| panic!("{what}: save refuses: {e:?}"));
    let loaded = editor_core::load(&text, Tol::witness());
    assert!(
        loaded.is_ok(),
        "{what}: load refuses: {:?}",
        loaded.map(|_| ())
    );
}

fn evaluated(doc: &ProfileDoc) -> editor_core::Evaluation<f64> {
    editor_core::test_support::evaluate(
        doc,
        None,
        &editor_core::CancelToken::new(),
        &editor_core::EvalOptions::default(),
        Tol::witness(),
    )
}

fn top(doc: &editor_core::ProfileDoc, b: editor_core::RecipeNodeId) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: b,
        path: vec![editor_core::test_support::cap_role(
            doc,
            b,
            CapEnd::End,
            geom_core::Tol::witness(),
        )],
    }
}

/// The reader refusal a redefinition answers: the load's own refusal of
/// the definition reading the source.
fn reader_refusal(got: Result<ProfileDoc, EditError>) -> editor_core::SnapshotError {
    match got {
        Err(EditError::SourceReaderRefused { reader, .. }) => match *reader {
            editor_core::PersistError::Snapshot(fault) => fault,
            other => panic!("the load's refusal is no snapshot fault: {other:?}"),
        },
        other => panic!("expected SourceReaderRefused: {:?}", other.map(|_| ())),
    }
}

/// `a = B`, `b = a`, `c = b`, then `a = c`: a three-long source cycle.
#[test]
fn a_three_long_source_cycle_is_refused() {
    let doc = ProfileDoc::empty_derived("rc-three", Tol::witness());
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let doc = declared(doc, "a", VarDecl::source(Operand::Node(b)));
    let doc = declared(doc, "b", VarDecl::source(name("a")));
    let doc = declared(doc, "c", VarDecl::source(name("b")));
    let (doc, _) = insert(doc, placed(name("c")));
    let got = define(&doc, "a", VarDecl::source(name("c")));
    assert!(
        matches!(got, Err(EditError::DefinitionCycle { .. })),
        "{:?}",
        got.map(|_| ())
    );
    let got = define(&doc, "b", VarDecl::source(name("b")));
    assert!(
        matches!(got, Err(EditError::DefinitionCycle { .. })),
        "{:?}",
        got.map(|_| ())
    );
}

/// A source cycle through a member read: `a = row`, `b = a[0]`, then
/// `a = b`.
#[test]
fn a_cycle_through_a_member_read_is_refused() {
    let doc = ProfileDoc::empty_derived("rc-member-cycle", Tol::witness());
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, _, row) = crate::fixture::row(doc, b, ("k", 2), editor_core::TargetAxis::X, 2.0);
    let doc = declared(doc, "a", VarDecl::source(Operand::Node(row)));
    let doc = declared(
        doc,
        "b",
        VarDecl::source(BodyRead::indexed(name("a"), vec![Formula::count(0)])),
    );
    let got = define(&doc, "a", VarDecl::source(name("b")));
    assert!(
        matches!(got, Err(EditError::DefinitionCycle { .. })),
        "{:?}",
        got.map(|_| ())
    );
}

/// **A selection of a source depends on the source's body**: `a = B`; a
/// shell of `a.top`; `a = shell` is a cycle through the shell, refused.
#[test]
fn a_cycle_through_a_selection_of_the_source_is_refused() {
    let doc = ProfileDoc::empty_derived("rc-select-cycle", Tol::witness());
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let doc = declared(doc, "a", VarDecl::source(Operand::Node(b)));
    let (doc, shell) = insert(
        doc.clone(),
        Node::Shell {
            thickness: len(0.1),
            open: Operand::select(name("a"), vec![top(&doc, b)]),
        },
    );
    assert_eq!(doc.upstream(shell), vec![b], "the shell reads a's body");
    let got = define(&doc, "a", VarDecl::source(Operand::Node(shell)));
    assert!(
        matches!(got, Err(EditError::WouldCycle { .. })),
        "{:?}",
        got.map(|_| ())
    );
}

/// A source declared as a member of a family source: `S = row`,
/// `u = S[0]`. Redefining `S` onto one body leaves `u` reading a member
/// of no family: refused by the load's own check of `u`, placed or not.
#[test]
fn a_member_source_of_a_family_source_redefined_onto_a_body() {
    let doc = ProfileDoc::empty_derived("rc-member-of-source", Tol::witness());
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, d) = block(doc, (0.0, 2.0), (0.0, 1.0), 1.0);
    let (doc, _, row) = crate::fixture::row(doc, b, ("k", 2), editor_core::TargetAxis::X, 2.0);
    let doc = declared(doc, "S", VarDecl::source(Operand::Node(row)));
    let doc = declared(
        doc,
        "u",
        VarDecl::source(BodyRead::indexed(name("S"), vec![Formula::count(0)])),
    );
    let u = doc.var_named("u").expect("u");
    let refused = reader_refusal(define(&doc, "S", VarDecl::source(Operand::Node(d))));
    assert!(
        matches!(&refused, editor_core::SnapshotError::SourceReadKind { var, .. } if var.id() == u),
        "{refused:?}"
    );
    let (doc, _) = insert(doc, placed(name("u")));
    let refused = reader_refusal(define(&doc, "S", VarDecl::source(Operand::Node(d))));
    assert!(
        matches!(&refused, editor_core::SnapshotError::SourceReadKind { var, .. } if var.id() == u),
        "{refused:?}"
    );
}

/// A selection of a member of a family source: a shell of `S[0].top`.
/// Redefining `S` onto one body leaves the selection reading a member of
/// no family: refused by the load's own check of the selection.
#[test]
fn a_member_selection_of_a_family_source_redefined_onto_a_body() {
    let doc = ProfileDoc::empty_derived("rc-select-member", Tol::witness());
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, d) = block(doc, (0.0, 2.0), (0.0, 1.0), 1.0);
    let (doc, _, row) = crate::fixture::row(doc, b, ("k", 2), editor_core::TargetAxis::X, 2.0);
    let doc = declared(doc, "S", VarDecl::source(Operand::Node(row)));
    let (doc, _) = insert(
        doc.clone(),
        Node::Shell {
            thickness: len(0.1),
            open: Operand::select(
                BodyRead::indexed(name("S"), vec![Formula::count(0)]),
                vec![top(&doc, b)],
            ),
        },
    );
    let refused = reader_refusal(define(&doc, "S", VarDecl::source(Operand::Node(d))));
    assert!(
        matches!(
            refused,
            editor_core::SnapshotError::SelectionShape { .. }
                | editor_core::SnapshotError::SelectionBody { .. }
        ),
        "{refused:?}"
    );
}

/// Through a chain: `S = row`, `T = S`, `m = place(T[0])`; `S = D` is
/// refused at the member's seat.
#[test]
fn a_chain_member_placement_redefined_onto_a_body() {
    let doc = ProfileDoc::empty_derived("rc-chain-member", Tol::witness());
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, d) = block(doc, (0.0, 2.0), (0.0, 1.0), 1.0);
    let (doc, _, row) = crate::fixture::row(doc, b, ("k", 2), editor_core::TargetAxis::X, 2.0);
    let doc = declared(doc, "S", VarDecl::source(Operand::Node(row)));
    let doc = declared(doc, "T", VarDecl::source(name("S")));
    let (doc, _) = insert(
        doc,
        Node::place(
            BodyRead::indexed(name("T"), vec![Formula::count(0)]),
            Operand::Var(VarId::WORLD),
            editor_core::stand().bundle(),
        ),
    );
    let got = define(&doc, "S", VarDecl::source(Operand::Node(d)));
    assert!(
        matches!(got, Err(EditError::SlotVarKind { .. })),
        "{:?}",
        got.map(|_| ())
    );
}

/// `S = row`, `m = place(S[0])`, the family under it deleted.
fn member_over_a_deleted_family(
    named: bool,
) -> (
    ProfileDoc,
    editor_core::RecipeNodeId,
    editor_core::RecipeNodeId,
) {
    let doc = ProfileDoc::empty_derived("rc-delete-family", Tol::witness());
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, _, row) = crate::fixture::row(doc, b, ("k", 2), editor_core::TargetAxis::X, 2.0);
    let (doc, m) = if named {
        let doc = declared(doc, "S", VarDecl::source(Operand::Node(row)));
        insert(
            doc,
            Node::place(
                BodyRead::indexed(name("S"), vec![Formula::count(0)]),
                Operand::Var(VarId::WORLD),
                editor_core::stand().bundle(),
            ),
        )
    } else {
        crate::fixture::member(doc, row, 0)
    };
    (doc, row, m)
}

/// **A delete strands a source, and writes what loads** (VR7): the
/// family under a member placement deleted, its source reads a body no
/// operation defines, which the member's seat is asked no kind and no
/// rank of at rest; the member refuses at evaluation. The delete by
/// continuation (DM6) takes the member with its family, and what it
/// writes loads too. (A source it hands over is a `DefineVar` through
/// the definition door, which asks every reader again.)
#[test]
fn deleting_the_family_under_a_member_placement() {
    for named in [true, false] {
        let (doc, row, m) = member_over_a_deleted_family(named);
        let after = doc
            .apply(&DocEdit::DeleteNode { id: row }, Tol::witness())
            .expect("a delete strands its readers")
            .doc;
        round_trips("delete row", &after);
        assert!(
            crate::blocks::failure(&evaluated(&after), m).is_some(),
            "the stranded member refuses at evaluation"
        );
        let splice = editor_core::continuation::splice(&doc, row)
            .expect("plans")
            .expect("row is live");
        assert!(
            splice.deleted.contains(&m),
            "the member goes with its family"
        );
        let mut run = editor_core::Recording::start(&doc, Tol::witness());
        splice.apply(&mut run).expect("the splice lands");
        round_trips("delete by continuation", run.doc());
    }
}

/// A hand-written file with an anonymous source cycle under a placement:
/// the placement's anonymous source re-pointed at itself.
#[test]
fn the_load_refuses_an_anonymous_self_source() {
    let doc = ProfileDoc::empty_derived("rc-anon-self", Tol::witness());
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, c) = insert(doc, placed(Operand::Node(b)));
    let s = doc.copied_read(c).expect("a source");
    let text = editor_core::save(&doc, Tol::witness()).expect("saves");
    let spell = |var: VarId| serde_json::to_string(&var).expect("an id spells");
    let needle = format!("\"Source\": {}", spell(out(&doc, b)));
    assert_eq!(text.matches(&needle).count(), 1);
    let edited = text.replace(&needle, &format!("\"Source\": {}", spell(s)));
    let loaded = editor_core::load(&edited, Tol::witness());
    assert!(
        matches!(
            loaded,
            Err(editor_core::PersistError::Snapshot(
                editor_core::SnapshotError::DefinitionCycle { .. }
            ))
        ),
        "{:?}",
        loaded.map(|_| ())
    );
}

/// A member placement of a 1-D family's source, the source redefined onto
/// a 2-D family: the member's one index no longer matches the rank.
#[test]
fn a_member_source_redefined_onto_a_family_of_another_rank() {
    use crate::fixture::{family_of, index, scalar_of};
    let doc = ProfileDoc::empty_derived("rc-rank", Tol::witness());
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, _, row) = crate::fixture::row(doc, b, ("k", 2), editor_core::TargetAxis::X, 2.0);
    let (doc, i) = index(doc, "i", 2);
    let (doc, j) = crate::fixture::index_of(doc, "j", Formula::count(2), Some(i));
    let (doc, grid) = family_of(
        doc,
        b,
        vec![
            (
                editor_core::Coord::slide(editor_core::TargetAxis::X),
                Formula::mul(scalar_of(i), len(2.0)).unwrap(),
            ),
            (
                editor_core::Coord::slide(editor_core::TargetAxis::Y),
                Formula::mul(scalar_of(j), len(2.0)).unwrap(),
            ),
        ],
    );
    let doc = declared(doc, "S", VarDecl::source(Operand::Node(row)));
    let (doc, _) = insert(
        doc,
        Node::place(
            BodyRead::indexed(name("S"), vec![Formula::count(0)]),
            Operand::Var(VarId::WORLD),
            editor_core::stand().bundle(),
        ),
    );
    let got = define(&doc, "S", VarDecl::source(Operand::Node(grid)));
    assert!(
        matches!(got, Err(EditError::IndexedRead { .. })),
        "{:?}",
        got.map(|_| ())
    );
}

/// A pattern of a plain copy of a body source, the source redefined onto a
/// family a binder yields: the copy's placement takes one body (D10
/// `[repetition]`), so the redefinition is refused by kind at it.
#[test]
fn a_pattern_of_a_copy_whose_source_becomes_a_family() {
    let doc = ProfileDoc::empty_derived("rc-pattern-of-copy", Tol::witness());
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, _, row) = crate::fixture::row(doc, b, ("k", 2), editor_core::TargetAxis::X, 2.0);
    let doc = declared(doc, "S", VarDecl::source(Operand::Node(b)));
    let (doc, c) = insert(doc, placed(name("S")));
    let (doc, _, _) = crate::fixture::row(doc, c, ("m", 2), editor_core::TargetAxis::Y, 2.0);
    let got = define(&doc, "S", VarDecl::source(Operand::Node(row)));
    assert!(
        matches!(
            got,
            Err(EditError::SlotVarKind {
                found: editor_core::VarKind::Bodies,
                ..
            })
        ),
        "{:?}",
        got.map(|_| ())
    );
}

/// **A member placement's `on` side selecting its member source**: `u =
/// row[2]` (VARIABLES VR4), `m = place(u)` into the world, its mate `on`
/// side a plane of `u.bottom`, onto the floor: admitted, and it
/// evaluates. A family reads whole (D10 `[repetition]`), so the side
/// reads the member through its own source.
#[test]
fn a_member_placements_on_side_in_its_member_source() {
    use crate::fixture::{floor, fname, opposed, plane, squared};
    let doc = ProfileDoc::empty_derived("rc-member-on", Tol::witness());
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, _, row) = crate::fixture::row(doc, b, ("k", 3), editor_core::TargetAxis::X, 2.0);
    let (doc, ground, _) = floor(doc, Vec::new());
    let doc = declared(
        doc,
        "u",
        VarDecl::source(BodyRead::indexed(
            Operand::Node(row),
            vec![Formula::count(2)],
        )),
    );
    let (doc, copy) = insert(
        doc,
        Node::place(
            BodyRead::plain(name("u")),
            Operand::Var(VarId::WORLD),
            editor_core::stand().bundle(),
        ),
    );
    let bottom = fname(
        b,
        editor_core::test_support::cap_role(&doc, b, CapEnd::Start, geom_core::Tol::witness()),
    );
    let on = Operand::select(name("u"), vec![bottom]);
    let placed_by = squared(&doc, opposed(plane(on), ground), &[]);
    let written = doc
        .apply(
            &DocEdit::SetConstraints {
                placement: copy,
                constraints: placed_by.bundle(),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .expect("admitted");
    let ev = evaluated(&written.doc);
    assert!(
        crate::blocks::failure(&ev, copy).is_none(),
        "the member evaluates: {:?}",
        crate::blocks::failure(&ev, copy)
    );
}

/// **A selection of a source is an edge to the source's body**: `a = B`;
/// a shell of `a.top`; a copy `c` of B inserted after the shell; `a = c`.
/// The shell now depends on `c`, and evaluates after it.
#[test]
fn a_selection_of_a_source_orders_after_the_sources_body() {
    let doc = ProfileDoc::empty_derived("rc-select-order", Tol::witness());
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let doc = declared(doc, "a", VarDecl::source(Operand::Node(b)));
    let (doc, shell) = insert(
        doc.clone(),
        Node::Shell {
            thickness: len(0.1),
            open: Operand::select(name("a"), vec![top(&doc, b)]),
        },
    );
    let (doc, c) = insert(doc, placed(Operand::Node(b)));
    let after = define(&doc, "a", VarDecl::source(Operand::Node(c))).expect("admitted");
    assert!(
        after.upstream(shell).contains(&c),
        "the shell depends on c: {:?}",
        after.upstream(shell)
    );
    assert!(
        crate::blocks::failure(&evaluated(&after), shell).is_none(),
        "the shell evaluates after c"
    );
}

/// **A family of two indices of `b`**, `i` and `j` within it.
fn grid(doc: ProfileDoc, b: editor_core::RecipeNodeId) -> (ProfileDoc, editor_core::RecipeNodeId) {
    use crate::fixture::{family_of, index, index_of, scalar_of};
    let (doc, i) = index(doc, "i", 2);
    let (doc, j) = index_of(doc, "j", Formula::count(2), Some(i));
    family_of(
        doc,
        b,
        vec![
            (
                editor_core::Coord::slide(editor_core::TargetAxis::X),
                Formula::mul(scalar_of(i), len(2.0)).unwrap(),
            ),
            (
                editor_core::Coord::slide(editor_core::TargetAxis::Y),
                Formula::mul(scalar_of(j), len(2.0)).unwrap(),
            ),
        ],
    )
}

/// **A member source is read at its family's rank**, at both doors: `u =
/// grid[0]` (one index of a family of two) refuses at the declaration, and
/// `S = row`, `u = S[0]`, then `S = grid` refuses as the load refuses the
/// file (`SourceReadRank`), never evaluating to `MemberOutOfRange`.
#[test]
fn a_member_source_redefined_onto_another_rank() {
    let doc = ProfileDoc::empty_derived("r2-member-rank", Tol::witness());
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, _, row) = crate::fixture::row(doc, b, ("k", 2), editor_core::TargetAxis::X, 2.0);
    let (doc, grid) = grid(doc, b);
    let doc = declared(doc, "S", VarDecl::source(Operand::Node(row)));
    let doc = declared(
        doc,
        "u",
        VarDecl::source(BodyRead::indexed(name("S"), vec![Formula::count(0)])),
    );
    let direct = define(
        &doc,
        "u",
        VarDecl::source(BodyRead::indexed(
            Operand::Node(grid),
            vec![Formula::count(0)],
        )),
    );
    assert!(
        matches!(
            direct,
            Err(EditError::SourceRead {
                fault: editor_core::SourceFault::IndexRank { found: 1, rank: 2 },
                ..
            })
        ),
        "{:?}",
        direct.map(|_| ())
    );
    let (doc, _) = insert(doc, placed(name("u")));
    let refused = reader_refusal(define(&doc, "S", VarDecl::source(Operand::Node(grid))));
    assert!(
        matches!(
            refused,
            editor_core::SnapshotError::SourceReadRank {
                found: 1,
                rank: 2,
                ..
            }
        ),
        "{refused:?}"
    );
}

/// A selection through a chain: `S = row`, `T = S`, a shell of
/// `T[0].top`; `S = D` refuses as the load refuses the selection.
#[test]
fn a_member_selection_through_a_chain() {
    let doc = ProfileDoc::empty_derived("r2-select-chain", Tol::witness());
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, d) = block(doc, (0.0, 2.0), (0.0, 1.0), 1.0);
    let (doc, _, row) = crate::fixture::row(doc, b, ("k", 2), editor_core::TargetAxis::X, 2.0);
    let doc = declared(doc, "S", VarDecl::source(Operand::Node(row)));
    let doc = declared(doc, "T", VarDecl::source(name("S")));
    let (doc, _) = insert(
        doc.clone(),
        Node::Shell {
            thickness: len(0.1),
            open: Operand::select(
                BodyRead::indexed(name("T"), vec![Formula::count(0)]),
                vec![top(&doc, b)],
            ),
        },
    );
    let refused = reader_refusal(define(&doc, "S", VarDecl::source(Operand::Node(d))));
    assert!(
        matches!(
            refused,
            editor_core::SnapshotError::SelectionShape { .. }
                | editor_core::SnapshotError::SelectionBody { .. }
        ),
        "{refused:?}"
    );
}

/// No member of a member is written: `S = grid`, and `u = S[0]` (one
/// index of a family of two, which would leave `u` a family whose member
/// `u[1]` is a member of a member) refuses its rank at its declaration.
#[test]
fn a_member_of_a_member_source_refuses() {
    let doc = ProfileDoc::empty_derived("r2-member-member", Tol::witness());
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, grid) = grid(doc, b);
    let doc = declared(doc, "S", VarDecl::source(Operand::Node(grid)));
    let u = doc.apply(
        &DocEdit::DeclareVar {
            name: VarName::from_static("u"),
            def: VarDecl::source(BodyRead::indexed(name("S"), vec![Formula::count(0)])),
        },
        Tol::witness(),
    );
    assert!(
        matches!(
            u,
            Err(EditError::SourceRead {
                fault: editor_core::SourceFault::IndexRank { .. },
                ..
            })
        ),
        "{:?}",
        u.map(|_| ())
    );
}

/// **What the redefinition door costs as the document grows**: N blocks,
/// each a named source, a placement and a shell of its top, and one
/// `DefineVar` of the first source (the edit the re-point offer's dry run
/// writes). A measurement, run on request
/// (`cargo nextest run -p editor-core --run-ignored only -E
/// 'test(=source_readers::the_redefinition_door_cost_scales)'`): it
/// prints the time per door run, and asserts only that the door admits.
#[test]
#[ignore = "a measurement, printed; run on request"]
fn the_redefinition_door_cost_scales() {
    for n in [10usize, 40, 160] {
        let mut doc = ProfileDoc::empty_derived("r2-cost", Tol::witness());
        let names: Vec<&'static str> = (0..n)
            .map(|i| &*Box::leak(format!("s{i}").into_boxed_str()))
            .collect();
        let mut blocks = Vec::new();
        for (i, nm) in names.iter().enumerate() {
            let x = i as f64 * 3.0;
            let (d, b) = block(doc.clone(), (x, x + 1.0), (0.0, 1.0), 1.0);
            let d = declared(d, nm, VarDecl::source(Operand::Node(b)));
            let (d, _) = insert(d, placed(name(nm)));
            let (d, _) = insert(
                d,
                Node::Shell {
                    thickness: len(0.1),
                    open: Operand::select(name(nm), vec![top(&doc, b)]),
                },
            );
            doc = d;
            blocks.push(b);
        }
        let t = std::time::Instant::now();
        let reps = 5;
        for _ in 0..reps {
            define(&doc, names[0], VarDecl::source(Operand::Node(blocks[0]))).expect("admitted");
        }
        let door = t.elapsed() / reps;
        let t = std::time::Instant::now();
        for _ in 0..reps {
            editor_core::save(&doc, Tol::witness()).expect("saves");
        }
        eprintln!(
            "N = {n} ({} nodes): one DefineVar door run {door:?}; one save (the load's \
             whole check, and the writing) {:?}",
            doc.ids().len(),
            t.elapsed() / reps
        );
    }
}
