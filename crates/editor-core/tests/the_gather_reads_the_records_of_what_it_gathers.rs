//! **The product's gather reads the records of what it gathers**
//! (ERROR-DESIGN E12: a registration is read by the node that made it
//! and the nodes it feeds; the values a gather gathers feed it). The
//! gather decides in a scope of its own (`geom_core::sym::apart`), and
//! that scope reads, through `geom_core::sym::reads`, the record of the
//! value each of its sources came from: the read value's at the plain
//! read, the copy's a pick walks, and a door's census's door's.
//!
//! The documents are cylinders, whose extrude registers its arcs'
//! landing and radial facts, so each value the gather reads was built
//! over registrations.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DEFAULT_SYM_MAX_DEGREE, DEFAULT_SYM_MAX_TERMS};
use editor_core::{
    BodyRead, CancelToken, DocEdit, EvalOptions, Evaluation, Operand, Product, ProfileDoc,
    RecipeNodeId, evaluate,
};
use geom_core::sym::{DriveMemo, with_session_memo_retry};
use geom_core::{Interval, Sym, SymBudget, SymRetry, SymRules, Tol};

use crate::fixture;

/// A circle of radius 1 about `centre`, extruded 1: its extrude
/// registers.
fn cylinder(doc: ProfileDoc, centre: [f64; 2]) -> (ProfileDoc, RecipeNodeId) {
    use editor_core::{LoopProgram, Node, ProfileProgram};
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Circle {
                centre: centre.map(fixture::len),
                radius: fixture::len(1.0),
            }],
            ids: Vec::new(),
            on: None,
        }),
    );
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: fixture::len(1.0),
        },
    )
}

fn empty(label: &str, tol: Tol) -> ProfileDoc {
    ProfileDoc::empty(editor_core::DocumentId::derive(label), tol)
}

/// **The plain read**: one cylinder placed in the world, the product
/// its copy.
fn one_cylinder(label: &str, tol: Tol) -> ProfileDoc {
    let (doc, body) = cylinder(empty(label, tol), [0.0, 0.0]);
    fixture::place(doc, body).0
}

/// **A door's census**: two cylinders apart, each placed in the world,
/// the product the `⊔` of the two copies. Answers the doc and the
/// first copy.
fn two_cylinders(label: &str, tol: Tol) -> (ProfileDoc, RecipeNodeId) {
    let (doc, a) = cylinder(empty(label, tol), [0.0, 0.0]);
    let (doc, b) = cylinder(doc, [3.0, 0.0]);
    let (doc, first) = fixture::place(doc, a);
    (fixture::place(doc, b).0, first)
}

/// **A pick**: [`two_cylinders`]' `⊔` copied into the world, the
/// product a pick of the first cylinder's piece of that copy.
fn a_pick(tol: Tol) -> ProfileDoc {
    let (doc, first) = two_cylinders("gather-records-pick", tol);
    let assemble = doc
        .product()
        .and_then(|var| doc.operation_of(var))
        .expect("the product is the `⊔` of the two copies");
    let (doc, copy) = fixture::step(
        doc,
        DocEdit::InsertNode {
            node: Box::new(fixture::stood(BodyRead::plain(Operand::Node(assemble)))),
            fresh: Vec::new(),
        },
    );
    let copy = copy.expect("the insert mints the copy");
    let piece = doc.output(first, 0).expect("the first copy's output");
    fixture::step(
        doc,
        DocEdit::SetProduct {
            product: Some(Operand::pick(Operand::Node(copy), vec![piece])),
        },
    )
    .0
}

#[derive(Debug)]
struct OneDoc(ProfileDoc);

impl editor_core::PartResolver for OneDoc {
    fn resolve(
        &self,
        _doc_ref: &editor_core::DocRef,
        _tol: Tol,
    ) -> Result<ProfileDoc, editor_core::ResolveFailure> {
        Ok(self.0.clone())
    }
}

/// **Through an instance**: [`one_cylinder`] as a part, instanced
/// `count` times; one instance is the product's plain read, two are
/// a `⊔`'s census.
fn instancing(part: &ProfileDoc, count: usize, tol: Tol) -> ProfileDoc {
    let pin = editor_core::content_pin(part, tol).expect("the pin computes");
    let doc_ref = editor_core::DocRef { id: part.id(), pin };
    let mut doc = empty(&format!("gather-records-instances-{count}"), tol);
    for _ in 0..count {
        doc = fixture::insert(doc, fixture::mated_instance(doc_ref)).0;
    }
    fixture::assemble_world_copies(doc)
}

fn budget() -> SymBudget {
    SymBudget {
        max_terms: DEFAULT_SYM_MAX_TERMS,
        max_degree: DEFAULT_SYM_MAX_DEGREE,
    }
}

/// One leaf over the document's whole box at `Sym<Interval>`, in a
/// session of its own on a fresh table, and the product gathered in
/// it.
fn gather(
    doc: &ProfileDoc,
    resolver: Option<Arc<dyn editor_core::PartResolver>>,
    tol: Tol,
) -> Product<Sym<Interval>> {
    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::of(&analyzed_box(
            doc,
            &AnalysisPolicy::default(),
        )))),
        resolver,
        ..EvalOptions::default()
    };
    let table = Arc::new(DriveMemo::new(budget(), SymRules::shipped()));
    let (product, _) = with_session_memo_retry(
        budget(),
        SymRules::shipped(),
        SymRetry::kept_atom(),
        &table,
        || {
            let ev: Evaluation<Sym<Interval>> =
                evaluate(doc, None, &CancelToken::new(), &opts, tol);
            editor_core::product::product_recorded(doc, &ev, tol)
        },
    );
    product.expect("the product gathers")
}

/// A document, what it is called, and its part resolver.
type Door = (
    &'static str,
    ProfileDoc,
    Option<Arc<dyn editor_core::PartResolver>>,
);

/// The documents, one per door, each with its resolver.
fn doors(tol: Tol) -> Vec<Door> {
    let part = one_cylinder("gather-records-part", tol);
    let resolver = || Some(Arc::new(OneDoc(part.clone())) as Arc<dyn editor_core::PartResolver>);
    vec![
        (
            "the plain read",
            one_cylinder("gather-records-plain", tol),
            None,
        ),
        (
            "a door's census",
            two_cylinders("gather-records-census", tol).0,
            None,
        ),
        ("a pick", a_pick(tol), None),
        (
            "the plain read of an instance",
            instancing(&part, 1, tol),
            resolver(),
        ),
        (
            "a door's census over two instances",
            instancing(&part, 2, tol),
            resolver(),
        ),
    ]
}

/// **A product whose sources register reads them, at every door**: the
/// product's record (`Product::sym`) was built over the registrations
/// of the value its sources came from, at the plain read, a door's
/// census and a pick, and through an instance, whose record holds its
/// part's identities.
///
/// Mutants, each red at its own documents: a gather that reads no
/// record (`product::gather_sources` without its `reads`) at all five;
/// a plain read whose sources hold an empty record
/// (`gather_value`'s `sym`) at the two plain reads; a census whose
/// sources hold one (`census_of`'s) at the two censuses; a pick's
/// (`gather_pick`'s) at the pick; a door's census never handed its
/// door's record (`eval::recorded`'s `door_closed`) panics at the two
/// censuses.
#[test]
fn each_door_reads_the_records_of_what_it_gathers() {
    let tol = Tol::witness();
    for (label, doc, resolver) in doors(tol) {
        let product = gather(&doc, resolver, tol);
        assert!(
            product.sym.read() > 0,
            "{label}: the gather read the registrations its sources were built over: {:?}",
            product.sym
        );
    }
}

/// **One document, one record**: two replays of the census and the
/// pick, each in a session of its own on a table of its own, hand the
/// gather the same records, and the product's record is the same
/// record (`NodeRecord`'s identity is a digest of its content and of
/// what it was built over, in order).
///
/// A floor, not an ordering pin: every source of one gather comes from
/// one value and holds that value's record, so there is one record for
/// a reordering to move.
#[test]
fn a_document_replayed_twice_hands_its_gather_the_same_records() {
    let tol = Tol::witness();
    for (label, doc, resolver) in doors(tol) {
        let first = gather(&doc, resolver.clone(), tol);
        let second = gather(&doc, resolver, tol);
        assert_eq!(first.sym, second.sym, "{label}: one record");
        assert!(first.sym.read() > 0, "{label}: built over registrations");
    }
}

/// **No session, no record**: at plain `Interval` the gather opens no
/// scope and reads nothing, and the product's record is empty at every
/// door. A floor: outside a session there is no registry for a record
/// to enter.
#[test]
fn at_a_numeric_scalar_the_gather_reads_and_records_nothing() {
    let tol = Tol::witness();
    for (label, doc, resolver) in doors(tol) {
        let opts = EvalOptions {
            param_box: Some(Arc::new(ParamBox::of(&analyzed_box(
                &doc,
                &AnalysisPolicy::default(),
            )))),
            resolver,
            ..EvalOptions::default()
        };
        let ev: Evaluation<Interval> = evaluate(&doc, None, &CancelToken::new(), &opts, tol);
        let product =
            editor_core::product::product_recorded(&doc, &ev, tol).expect("the product gathers");
        assert_eq!(
            *product.sym,
            geom_core::sym::NodeRecord::default(),
            "{label}: an empty record"
        );
    }
}
