//! **The product's gather reads the records of what it gathers**
//! (ERROR-DESIGN E12: a registration is read by the node that made it
//! and the nodes it feeds; the values a gather gathers feed it). The
//! gather decides in a scope of its own (`geom_core::sym::apart`), and
//! that scope reads, through `geom_core::sym::reads`, the record of the
//! one value its sources came from: the read value's at the plain read,
//! the copy's a pick walks, and a door's census's door's.
//!
//! The documents are cylinders, whose extrude registers its arcs'
//! landing and radial facts, so each value the gather reads was built
//! over registrations.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DEFAULT_SYM_MAX_DEGREE, DEFAULT_SYM_MAX_TERMS};
use editor_core::test_support::evaluate;
use editor_core::{
    BodyRead, CancelToken, DocEdit, EvalOptions, Evaluation, Operand, Product, ProfileDoc,
    RecipeNodeId,
};
use geom_core::sym::{DriveMemo, with_session_memo_retry};
use geom_core::{Interval, Sym, SymBudget, SymRetry, SymRules, Tol};

use crate::fixture;

/// A circle of radius 1 about `centre`, extruded 1: its extrude
/// registers.
pub(crate) fn cylinder(doc: ProfileDoc, centre: [f64; 2]) -> (ProfileDoc, RecipeNodeId) {
    use editor_core::{LoopProgram, Node, ProfileProgram};
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Circle {
                    centre: centre.map(fixture::len).into(),
                    radius: fixture::len(1.0),
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: fixture::len(1.0),
            slide: editor_core::straight(),
        },
    )
}

fn empty(label: &str, tol: Tol) -> ProfileDoc {
    ProfileDoc::empty(editor_core::DocumentId::derive(label), tol)
}

/// **The plain read**: one cylinder placed in the world, the product
/// its copy.
pub(crate) fn one_cylinder(label: &str, tol: Tol) -> ProfileDoc {
    let (doc, body) = cylinder(empty(label, tol), [0.0, 0.0]);
    fixture::place(doc, body).0
}

/// **A door's census**: two cylinders apart, each placed in the world,
/// the product the `⊔` of the two copies. Answers the doc and the
/// first copy.
pub(crate) fn two_cylinders(label: &str, tol: Tol) -> (ProfileDoc, RecipeNodeId) {
    let (doc, a) = cylinder(empty(label, tol), [0.0, 0.0]);
    let (doc, b) = cylinder(doc, [3.0, 0.0]);
    let (doc, first) = fixture::place(doc, a);
    (fixture::place(doc, b).0, first)
}

/// **A pick**: [`two_cylinders`]' `⊔` copied into the world, the
/// product a pick of the first cylinder's piece of that copy.
pub(crate) fn a_pick(tol: Tol) -> ProfileDoc {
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

pub(crate) fn budget() -> SymBudget {
    SymBudget {
        max_terms: DEFAULT_SYM_MAX_TERMS,
        max_degree: DEFAULT_SYM_MAX_DEGREE,
    }
}

/// One leaf over the document's whole box at `Sym<Interval>`, in a
/// session of its own on a fresh table, and the product gathered in
/// it.
pub(crate) fn gather(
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

/// **A product whose sources register reads them, at every door.** The
/// product's record (`Product::sym`) was built over the registrations
/// of the one value its sources came from, at the plain read, a door's
/// census and a pick, and through an instance, whose record holds its
/// part's identities.
///
/// Mutants, each red at its own documents: a gather that reads no
/// record (`product::gather_sources` without its `reads`) at all five;
/// a plain read handed an empty record (`gather_value`'s) at the two
/// plain reads; a census handed one (`census_of`'s) at the two
/// censuses; a pick's (`gather_pick`'s) at the pick; a door's census
/// never handed its door's record (`eval::recorded`'s `door_closed`)
/// panics at the two censuses. A pick handed a wrong record that is not
/// empty is `review_gather_records`'
/// `a_pick_reads_its_copys_record_and_not_its_pieces_sources`.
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

/// **A family read whole reads the family's record, not a member's**:
/// a circle extruded `1 + k/2` under `k`, each member placed in the
/// world, the product the family of copies. Each member's extrude
/// registers its own identities, so each member's record holds only its
/// own, and the family's holds every member's.
///
/// Mutant: `gather_family` handed one member's record in place of the
/// family's reads one member's registrations, short of the family's.
#[test]
fn a_family_read_whole_reads_every_members_registrations() {
    use editor_core::{Formula, LoopProgram, Node, ProfileProgram, Stand};
    let tol = Tol::witness();
    let doc = empty("gather-records-family-read", tol);
    let (doc, k) = fixture::index(doc, "k", 2);
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Circle {
                    centre: [fixture::len(0.0), fixture::len(0.0)].into(),
                    radius: fixture::len(1.0),
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let grown = Formula::mul(fixture::scalar_of(k), fixture::len(0.5)).expect("a length");
    let distance = Formula::add(fixture::len(1.0), grown).expect("a length");
    let (doc, extrude) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance,
            slide: editor_core::straight(),
        },
    );
    let doc = fixture::yielded(doc, extrude);
    let (doc, placed) = fixture::place_each(doc, extrude);
    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::of(&analyzed_box(
            &doc,
            &AnalysisPolicy::default(),
        )))),
        ..EvalOptions::default()
    };
    let table = Arc::new(DriveMemo::new(budget(), SymRules::shipped()));
    let ((product, members), _) = with_session_memo_retry(
        budget(),
        SymRules::shipped(),
        SymRetry::kept_atom(),
        &table,
        || {
            let ev: Evaluation<Sym<Interval>> =
                evaluate(&doc, None, &CancelToken::new(), &opts, tol);
            let Ok(Stand::Family(family)) = ev.stand(placed) else {
                panic!(
                    "the copies are a family: {:?}",
                    ev.stand(placed).map(|r| r.value().is_some())
                )
            };
            let members: Vec<usize> = family
                .members
                .members
                .iter()
                .map(|(_, member)| member.sym.read())
                .collect();
            let product = editor_core::product::product_recorded(&doc, &ev, tol)
                .expect("the product gathers");
            (product.sym.read(), members)
        },
    );
    assert_eq!(members.len(), 2, "two members");
    assert!(
        members.iter().all(|&read| read > 0 && read < product),
        "the gather read every member's registrations ({product}), more than any one \
         member's ({members:?})"
    );
}

/// **A family whose members are census doors**: two cylinders' copies
/// in the world under a `⊔`, a row of two copies of it, each less a third cylinder that
/// misses it (`{k in row: row[k] − tool}`). Each member's cut is a door
/// that keeps its operand's pieces and censuses them, so the family
/// holds one census per member, at the family's node.
fn a_family_of_census_doors(tol: Tol) -> (ProfileDoc, RecipeNodeId) {
    use editor_core::{Node, TargetAxis};
    let (doc, a) = cylinder(empty("gather-records-family-of-doors", tol), [0.0, 0.0]);
    let (doc, b) = cylinder(doc, [3.0, 0.0]);
    let (doc, tool) = cylinder(doc, [0.0, 10.0]);
    let (doc, a) = fixture::place(doc, a);
    let (doc, b) = fixture::place(doc, b);
    let (doc, tool) = fixture::place(doc, tool);
    let (doc, pair) = fixture::insert(
        doc,
        Node::Assemble {
            members: editor_core::Bodies::spelled(vec![a.into(), b.into()]),
        },
    );
    let (doc, _, row) = fixture::row(doc, pair, ("k", 2), TargetAxis::Y, 0.5);
    let from = fixture::member_here(&doc, Operand::Node(row));
    let (doc, cut) = fixture::insert(
        doc,
        Node::Subtract {
            from,
            tool: BodyRead::plain(Operand::Node(tool)).into(),
        },
    );
    (fixture::yielded(doc, cut), cut)
}

/// **Each member's census reads its own member's record**: a family's
/// members are values, each handed its own record as it closes, and
/// each member's census gathers over that record. The at-rest door asks
/// every member's census ([`editor_core::product::assemble_gathers`]),
/// and each read the registrations its member was built over.
///
/// Mutant: the family's record written over its members' censuses when
/// the family closes (`eval::eval_node_in`'s family arm handing the
/// family's record to `Carry::door_closed`) panics, a census handed two
/// records of its door.
#[test]
fn each_member_of_a_family_of_doors_reads_its_own_record() {
    let tol = Tol::witness();
    let (doc, cut) = a_family_of_census_doors(tol);
    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::of(&analyzed_box(
            &doc,
            &AnalysisPolicy::default(),
        )))),
        ..EvalOptions::default()
    };
    let table = Arc::new(DriveMemo::new(budget(), SymRules::shipped()));
    let (reads, _) = with_session_memo_retry(
        budget(),
        SymRules::shipped(),
        SymRetry::kept_atom(),
        &table,
        || {
            let ev: Evaluation<Sym<Interval>> =
                evaluate(&doc, None, &CancelToken::new(), &opts, tol);
            assert!(
                matches!(ev.stand(cut), Ok(editor_core::Stand::Family(_))),
                "the cut is a family: {:?}",
                ev.stand(cut).map(|r| r.value().is_some())
            );
            editor_core::product::assemble_gathers(&doc, &ev, tol, None)
                .iter()
                .filter(|kept| doc.operation_of(kept.var) == Some(cut))
                .map(|kept| {
                    kept.gather
                        .as_ref()
                        .map(|product| product.sym.read())
                        .map_err(|e| format!("{e:?}"))
                })
                .collect::<Vec<_>>()
        },
    );
    assert_eq!(reads.len(), 2, "one census per member: {reads:?}");
    for (i, read) in reads.iter().enumerate() {
        let read = read.as_ref().expect("the member's census gathers");
        assert!(*read > 0, "member {i}'s census read its member's record");
    }
}
