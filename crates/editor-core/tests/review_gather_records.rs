//! **A door's census reads its door's record, whoever asks first, and
//! each door's gather reads ALL of its value's registrations**: rows
//! beside `the_gather_reads_the_records_of_what_it_gathers`, over its
//! documents.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::test_support::evaluate;
use editor_core::{
    Bodies, BodyRead, CancelToken, DocEdit, EvalOptions, Evaluation, Node, Operand, ProfileDoc,
    RecipeNodeId,
};
use geom_core::sym::{DriveMemo, NodeRecord, with_session_memo_retry};
use geom_core::{Interval, Sym, SymRetry, SymRules, Tol};

use crate::fixture;
use crate::the_gather_reads_the_records_of_what_it_gathers as unit;

/// `node` inserted as written.
fn put(doc: ProfileDoc, node: editor_core::AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
    let (doc, minted) = fixture::step(
        doc,
        DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
    );
    (doc, minted.expect("the insert mints the node"))
}

fn options(doc: &ProfileDoc) -> EvalOptions {
    EvalOptions {
        param_box: Some(Arc::new(ParamBox::of(&analyzed_box(
            doc,
            &AnalysisPolicy::default(),
        )))),
        ..EvalOptions::default()
    }
}

/// `work` in a session of its own on a fresh table.
fn session<R>(work: impl FnOnce() -> R) -> R {
    let table = Arc::new(DriveMemo::new(unit::budget(), SymRules::shipped()));
    with_session_memo_retry(
        unit::budget(),
        SymRules::shipped(),
        SymRetry::kept_atom(),
        &table,
        work,
    )
    .0
}

/// What the census at `door` kept, and the record its gather left.
fn census_record(
    doc: &ProfileDoc,
    ev: &Evaluation<Sym<Interval>>,
    door: RecipeNodeId,
    tol: Tol,
) -> Arc<NodeRecord> {
    let census = ev
        .value(door)
        .and_then(|value| value.carry.census.as_ref())
        .expect("the door keeps its census");
    Arc::clone(&census.verdict(doc, tol).expect("the census runs").sym)
}

/// **One door's census, asked first by the product's gather and first
/// by a boolean reading a copy of the door, leaves one record**: two
/// cylinders under a `⊔` (the product), the `⊔` copied, and the copy
/// unioned with a third cylinder standing clear. In one replay the
/// union is built with the door, so its operand read
/// (`Carry::kept`) asks the door's census inside the union's scope,
/// before any gather; in the other the door is evaluated and gathered
/// first, then the union is added and built over the served door. The
/// census read the door's value's record in both (the count is the
/// door's own registrations and what the door read), and the served
/// door's census is the verdict the first replay kept.
///
/// The record the census LEAVES is not compared whole: its roots follow
/// the scope that asked first
/// (`work/borders/a-doors-census-logs-its-decisions-in-whichever-reader-runs-it-first`).
///
/// Red under a census handed no record (`product::census_of`'s), and a
/// panic under a door's census never handed its door's
/// (`eval::recorded`'s `door_closed`).
#[test]
fn a_doors_census_reads_one_record_whoever_asks_first() {
    let tol = Tol::witness();
    let (base, _) = unit::two_cylinders("review-gather-records-order", tol);
    let door = base
        .product()
        .and_then(|var| base.operation_of(var))
        .expect("the product is the `⊔` of the two copies");
    let (with_copy, copy) = put(base, fixture::stood(BodyRead::plain(Operand::Node(door))));
    let (with_third, third) = unit::cylinder(with_copy.clone(), [8.0, 0.0]);
    let (with_third, third) = put(
        with_third,
        fixture::stood(BodyRead::plain(Operand::Node(third))),
    );
    let (full, union) = put(
        with_third.clone(),
        Node::Union {
            members: Bodies::spelled(vec![copy.into(), third.into()]),
        },
    );

    // The union's read asks first.
    let (reader_first, door_reads) = session(|| {
        let ev: Evaluation<Sym<Interval>> =
            evaluate(&full, None, &CancelToken::new(), &options(&full), tol);
        assert!(
            ev.value(union).is_some(),
            "the union builds: {:?}",
            ev.stand(union)
        );
        let value = ev.value(door).expect("the door builds");
        (
            census_record(&full, &ev, door, tol),
            value.sym.read() + value.sym.registrations(),
        )
    });
    // The product's gather asks first, and the union reads the served
    // door.
    let gather_first = session(|| {
        let first: Evaluation<Sym<Interval>> = evaluate(
            &with_third,
            None,
            &CancelToken::new(),
            &options(&with_third),
            tol,
        );
        let asked = census_record(&with_third, &first, door, tol);
        let ev: Evaluation<Sym<Interval>> = evaluate(
            &full,
            Some(&first),
            &CancelToken::new(),
            &options(&full),
            tol,
        );
        assert!(
            ev.value(union).is_some(),
            "the union builds: {:?}",
            ev.stand(union)
        );
        let census = |ev: &Evaluation<Sym<Interval>>| {
            Arc::clone(
                ev.value(door)
                    .and_then(|value| value.carry.census.as_ref())
                    .expect("the door keeps its census"),
            )
        };
        assert!(
            Arc::ptr_eq(&census(&first), &census(&ev)),
            "the second replay is served the first's door"
        );
        let served = census_record(&full, &ev, door, tol);
        assert_eq!(asked, served, "a served door keeps its census's verdict");
        served
    });
    assert_eq!(
        reader_first.read(),
        gather_first.read(),
        "the census read one record in either order"
    );
    assert!(
        door_reads > 0,
        "the door's value was built over registrations"
    );
    assert_eq!(
        reader_first.read(),
        door_reads,
        "the census read its door's record whole: {reader_first:?}"
    );
}

/// **A pick's gather reads the record of the copy it walks, whole, and
/// a census its door's**: the pick of one cylinder's piece reads what
/// the census of both reads, twice what the plain read of one cylinder
/// does, and not the one cylinder's alone.
///
/// Red under a pick handed the record of the piece's own source (a
/// non-empty record that is not the copy's), under a pick or a plain
/// read handed an empty one, and under a gather that reads nothing.
#[test]
fn a_pick_reads_its_copys_record_and_not_its_pieces_sources() {
    let tol = Tol::witness();
    let one = unit::gather(
        &unit::one_cylinder("review-gather-records-one", tol),
        None,
        tol,
    );
    let census = unit::gather(
        &unit::two_cylinders("review-gather-records-two", tol).0,
        None,
        tol,
    );
    let pick = unit::gather(&unit::a_pick(tol), None, tol);
    assert!(one.sym.read() > 0, "a cylinder registers: {:?}", one.sym);
    assert_eq!(
        census.sym.read(),
        2 * one.sym.read(),
        "the census reads both cylinders' registrations"
    );
    assert_eq!(
        pick.sym.read(),
        census.sym.read(),
        "the pick reads its copy's record, which read the door's"
    );
}

/// **A family of `⊔` doors**: `{k: a[k] ⊔ b[k]}`, two cylinders slid
/// together by `k`, the family the product. The product's gather reads
/// the family's record, and each member's census (a door per member)
/// its own member's, written as the member's scope closed.
///
/// Red under a gather that reads nothing (`product::gather_sources`
/// without its `reads`), under a census handed an empty record, and a
/// panic under a door's census never handed its record. It does not
/// see a family read handed one member's record: the members here read
/// what the family reads.
#[test]
fn a_family_of_doors_gathers_over_records_that_registered() {
    use editor_core::{Coord, Formula, TargetAxis};
    let tol = Tol::witness();
    let doc = ProfileDoc::empty(
        editor_core::DocumentId::derive("review-gather-records-family"),
        tol,
    );
    let (doc, a) = unit::cylinder(doc, [0.0, 0.0]);
    let (doc, b) = unit::cylinder(doc, [3.0, 0.0]);
    let (mut doc, k) = fixture::index(doc, "k", 2);
    let slide = Formula::mul(fixture::scalar_of(k), fixture::len(8.0)).unwrap();
    let mut copies = Vec::new();
    for body in [a, b] {
        let placed = editor_core::Placed::of(
            &doc,
            Vec::new(),
            vec![(Coord::slide(TargetAxis::Y), slide.clone())],
        );
        let read = fixture::body_read(&doc, body.into());
        let node = fixture::place_node(&doc, BodyRead::plain(read), placed.bundle());
        let (next, copy) = put(doc, node);
        doc = next;
        copies.push(copy);
    }
    let (doc, door) = put(
        doc,
        Node::Assemble {
            members: Bodies::spelled(copies.iter().map(|&c| c.into()).collect()),
        },
    );
    let doc = fixture::yielded(doc, door);
    let doc = fixture::step(
        doc,
        DocEdit::SetProduct {
            product: Some(Operand::Node(door)),
        },
    )
    .0;
    let (product, censuses) = session(|| {
        let ev: Evaluation<Sym<Interval>> =
            evaluate(&doc, None, &CancelToken::new(), &options(&doc), tol);
        assert!(ev.built(door).is_ok(), "{:?}", ev.stand(door));
        let product =
            editor_core::product::product_recorded(&doc, &ev, tol).expect("the product gathers");
        let censuses: Vec<usize> = product
            .assembles
            .iter()
            .map(|g| {
                g.gather
                    .as_ref()
                    .expect("a member's census runs")
                    .sym
                    .read()
            })
            .collect();
        (product.sym.read(), censuses)
    });
    assert_eq!(censuses.len(), 2, "a door per member");
    assert!(product > 0, "the family's record registered");
    assert!(
        censuses.iter().all(|&read| read == product),
        "each member's census reads what the family's product reads: {censuses:?} against {product}"
    );
}
