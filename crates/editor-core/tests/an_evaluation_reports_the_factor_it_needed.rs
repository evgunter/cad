//! **An evaluation says what work factor its answers needed**
//! (`Evaluation::work_need`, `Stand::need`), from the document door.
//!
//! The document has two shells. One is of a block cut out of a loft whose
//! `x` wall bows out along its height: the offset of that wall has no
//! exact form, and its fit gets to 1.8e-9 m within its sample cap and
//! under the default ε within twice it. The block's other walls are
//! planes, so the shell builds from there. The other shell is of a box,
//! which asks no question that the factor reaches. All of it is drawn at
//! a size that scales with ε, as the fit's bound does, so it needs the
//! same factor whatever ε the run is at.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{Recorder, desc, insert, len, own_failure};
use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::eval::testing::Store;
use editor_core::test_support::{evaluate, evaluate_to_a_stop};
use editor_core::{
    AtRestEvidence, AuthoredNode, Axis3, Bodies, CancelToken, CheckEvidence, EvalOptions,
    Evaluation, Formula, Frame, LoftSection, Node, ProfileDoc, RecipeNodeId, StationMove,
};
use geom_core::Tol;

fn times(factor: u32) -> EvalOptions {
    EvalOptions {
        allowance: geom_core::test_support::work_factor(factor),
        ..EvalOptions::default()
    }
}

/// The scale of the document: its box's half side.
fn scale() -> f64 {
    5e8 * Tol::witness().eps()
}

/// A rectangle about the `x` axis, in units of [`scale`].
fn rectangle(left: f64, right: f64, half: f64) -> AuthoredNode {
    let corners = [(left, -half), (right, -half), (right, half), (left, half)];
    let at = corners.map(|(x, y)| (x * scale(), y * scale()));
    Node::Profile(desc(vec![at.to_vec()]))
}

/// The document, the solid whose shell needs 2, and the box.
fn two_solids() -> (Recorder, RecipeNodeId, RecipeNodeId) {
    let mut r = Recorder::new();
    let [first, middle, last] = [1.0, 1.1, 1.0].map(|right| r.insert(rectangle(-1.0, right, 1.0)));
    let up = |profile: RecipeNodeId, height: f64| LoftSection {
        id: None,
        profile: profile.into(),
        station: vec![StationMove::Slide {
            along: Axis3::Z,
            by: len(height * scale()),
        }],
    };
    let loft = r.insert(Node::Loft {
        first: first.into(),
        then: vec![up(middle, 0.5), up(last, 1.0)],
        matching: editor_core::LoftMatch::InOrder,
        v_degree: Formula::count(2),
        first_id: None,
    });
    let mut slab = |half: f64| {
        let profile = r.insert(rectangle(0.5, 2.0, half));
        r.insert(Node::Extrude {
            profile: profile.into(),
            distance: len(0.4 * scale()),
            slide: editor_core::straight(),
        })
    };
    let [cutter, block] = [0.2, 0.3].map(&mut slab);
    let above = Frame::translation([0.0, 0.0, 0.3 * scale()]);
    let cutter = r.against(loft, cutter, &above);
    let bowed = r.insert(Node::Intersect {
        members: Bodies::spelled(vec![loft.into(), cutter.into()]),
    });
    (r, bowed, block)
}

fn shell_of(solid: RecipeNodeId) -> AuthoredNode {
    Node::Shell {
        thickness: len(0.05 * scale()),
        open: editor_core::Operand::select(solid, vec![]),
    }
}

/// The document, the shell that needs 2 and the shell that needs 1.
fn two_shells() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (mut r, bowed, block) = two_solids();
    let [needs_2, needs_1] = [bowed, block].map(|solid| r.insert(shell_of(solid)));
    (r.doc, needs_2, needs_1)
}

fn run(doc: &ProfileDoc, prior: Option<&Evaluation<f64>>, opts: &EvalOptions) -> Evaluation<f64> {
    evaluate(doc, prior, &CancelToken::new(), opts, Tol::witness())
}

/// What `ev` reports: of the whole, then of each of `nodes`.
fn needs<const N: usize>(ev: &Evaluation<f64>, nodes: [RecipeNodeId; N]) -> (u32, [u32; N]) {
    let of = |id| {
        let stand = ev.stand(id);
        stand
            .unwrap_or_else(|e| panic!("{e:?}: {:?}", own_failure(ev, id).map(|e| &e.kind)))
            .need()
            .factor()
            .get()
    };
    (ev.work_need().factor().get(), nodes.map(of))
}

/// **The need is the least factor that gives every answer held**: below it
/// the shell refuses with the cap it reached, and at it and above it the
/// shell is the same body with the same report. Each node reports its own,
/// and the whole reports the larger. The run at 2 is a build of record.
///
/// A run at 1 over the run at 3 is served the shell with the need that it
/// was made with, though it could not have built it. And the run at 1 on its
/// own, whose shell refused, reports what its answers needed: nothing. A
/// run that stops reports for the nodes that settled, and the kernel's own
/// offset door reports for the wall that needs it.
///
/// Mutants: a need read off the work budget, or rounded down, reports 1; a
/// served value whose need is dropped reports 1 over the prior; and so do a
/// stopped run and an `OffsetOutcome` whose need is 1 always.
#[test]
fn a_run_at_the_need_answers_and_a_run_below_it_refuses() {
    let (doc, needs_2, needs_1) = two_shells();
    let below = run(&doc, None, &times(1));
    let kind = &own_failure(&below, needs_2).expect("refused at 1").kind;
    assert_eq!(
        kind.capped().expect("a cap reached").ran_out().cap(),
        geom_brep::offset_fit::OFFSET_FIT_SAMPLE_CAP
    );
    assert_eq!(needs(&below, [needs_1]), (1, [1]));

    let at = run(&doc, None, &times(2).of_record());
    let above = run(&doc, None, &times(3));
    for ev in [&at, &above] {
        assert_eq!(needs(ev, [needs_2, needs_1]), (2, [2, 1]));
    }
    let bits = |ev: &Evaluation<f64>| {
        let value = ev.value(needs_2).expect("built");
        format!(
            "{:?}",
            value.payload.one_body().flatten().expect("one body")
        )
    };
    assert_eq!(bits(&at), bits(&above));

    // The bowed wall alone, moved by the door that offsets a face.
    let solid = at.value(doc.upstream(needs_2)[0]).expect("built");
    let solid = solid.payload.one_body().flatten().expect("one body");
    let mut moved = topo::Body::clone(solid.body());
    let wall = moved
        .faces()
        .map(|(face, _)| face)
        .find(|&face| matches!(moved.face_surface(face), Ok(geom::Surface::Nurbs(_))))
        .expect("the bowed wall");
    let outcome = topo::replace_face_offset(
        &mut moved,
        wall,
        -0.05 * scale(),
        Tol::witness(),
        times(3).allowance,
    )
    .expect("the wall moves");
    assert_eq!(outcome.need.factor().get(), 2);

    let served = run(&doc, Some(&above), &times(1));
    assert_eq!(served.reused, served.order.len(), "every node is served");
    assert_eq!(needs(&served, [needs_2, needs_1]), (2, [2, 1]));

    // Stopped by a listing it has no budget for, over the run at 3.
    let (doc, k) = crate::fixture::index_of(doc, "k", Formula::count(2), None);
    let thickness = Formula::mul(
        Formula::count_to_scalar(Formula::var(k, editor_core::Dimension::Count)).unwrap(),
        len(0.05 * scale()),
    )
    .unwrap();
    let solid = doc.upstream(needs_1)[0];
    let (doc, family) = insert(
        doc,
        Node::Shell {
            thickness,
            open: editor_core::Operand::select(solid, vec![]),
        },
    );
    let doc = crate::fixture::yielded(doc, family);
    let opts = EvalOptions {
        member_budget: 1,
        ..times(1)
    };
    let stopped = evaluate_to_a_stop(
        &doc,
        Some(&above),
        &CancelToken::new(),
        &opts,
        Tol::witness(),
    );
    assert_eq!(stopped.reused(), above.order.len(), "all before the family");
    assert_eq!(stopped.work_need().factor().get(), 2);
}

/// **A drive's node store serves a value with its need**, and a family
/// needs what its members need together: the shell is a family of one
/// member, whose thickness reads an index.
///
/// Mutant: a family that reports its own node's need alone reports 1.
#[test]
fn a_store_serves_a_familys_need() {
    let (r, bowed, _) = two_solids();
    let (doc, k) = crate::fixture::index_of(r.doc, "k", Formula::count(1), None);
    let count = Formula::add(
        Formula::var(k, editor_core::Dimension::Count),
        Formula::count(1),
    )
    .unwrap();
    let thickness = Formula::mul(
        Formula::count_to_scalar(count).unwrap(),
        len(0.05 * scale()),
    )
    .unwrap();
    let (doc, family) = insert(
        doc,
        Node::Shell {
            thickness,
            open: editor_core::Operand::select(bowed, vec![]),
        },
    );
    let doc = crate::fixture::yielded(doc, family);
    let opts = times(2);
    let store = Store::<f64>::new(&doc, &opts, None);
    let box_ = ParamBox::of(&analyzed_box(&doc, &AnalysisPolicy::default()));
    let serve = || store.serve_at(&doc, &box_, &opts, Tol::witness());
    let (filling, served) = (serve(), serve());
    assert_eq!(filling.reused, 0);
    assert_eq!(served.reused, served.order.len(), "every node is served");
    for ev in [&filling, &served] {
        assert_eq!(needs(ev, [family]), (2, [2]));
    }
}

/// A host of one instance of `part`, whose product is `product`: the
/// document, the instance, and the options of a run at a factor.
fn host(
    part: ProfileDoc,
    product: RecipeNodeId,
) -> (ProfileDoc, RecipeNodeId, impl Fn(u32) -> EvalOptions) {
    let tol = Tol::witness();
    let mut store = crate::fixture::resolver::PartStore::default();
    let doc_ref = store.insert(crate::fixture::place(part, product).0, tol);
    let resolved = crate::fixture::resolver::with_resolver(store);
    let doc = ProfileDoc::empty_derived("needing-part-host", tol);
    let (doc, instance) = insert(doc, crate::fixture::mated_instance(doc_ref));
    let doc = crate::fixture::assemble_world_copies(doc);
    let at = move |factor| EvalOptions {
        resolver: resolved.resolver.clone(),
        ..times(factor)
    };
    (doc, instance, at)
}

/// **An instance needs what its part's run needed**: 2 where its product
/// is a copy of the shell that needs it, from a run at 2 and from one at 1
/// that is served it.
///
/// Mutant: an instance that reports its own node's need alone reports 1.
#[test]
fn an_instance_needs_what_its_parts_product_needed() {
    let (part, needs_2, _) = two_shells();
    let (doc, instance, at) = host(part, needs_2);
    let fresh = run(&doc, None, &at(2));
    let served = run(&doc, Some(&fresh), &at(1));
    assert_eq!(served.reused, served.order.len(), "every node is served");
    for ev in [&fresh, &served] {
        assert_eq!(needs(ev, [instance]), (2, [2]));
    }
}

/// A part whose product is the shell that needs 1, and beside it a `⊔` of
/// the shell that needs 2 and a block that overlaps it: the document, its
/// product and the shell that needs 2.
fn overlap_beside_the_product() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (part, needs_2, needs_1) = two_shells();
    // Stood against the shell's operand, whose space the shell is in and
    // which has a value at 1.
    let (bowed, block) = (part.upstream(needs_2)[0], part.upstream(needs_1)[0]);
    let (part, over) = crate::fixture::slid(part, bowed, block, [0.0; 3]);
    let (part, _) = insert(
        part,
        Node::Assemble {
            members: Bodies::spelled(vec![needs_2.into(), over.into()]),
        },
    );
    (part, needs_1, needs_2)
}

/// **An instance needs what its findings were read off as well**, and so
/// carries the same ones from a run at its need.
///
/// Mutant: an instance that reports what its product was built from
/// reports 1, where the `⊔` has no value and the overlap is not found.
#[test]
fn an_instance_at_its_need_carries_the_findings_that_it_carried() {
    let (part, product, _) = overlap_beside_the_product();
    let (doc, instance, at) = host(part, product);
    let findings = |ev: &Evaluation<f64>| {
        let findings = &ev.value(instance).expect("it answers").carry.findings;
        let overlaps = findings.interference.iter();
        let overlaps: Vec<String> = overlaps.map(|row| format!("{:?}", row.finding)).collect();
        (overlaps, findings.at_rest.len())
    };
    let held = run(&doc, None, &at(3));
    let (_, [need]) = needs(&held, [instance]);
    let at_need = run(&doc, None, &at(need));
    assert_eq!(findings(&held).0.len(), 1, "the overlap is found");
    assert_eq!(findings(&at_need), findings(&held), "at {need}");
    assert_eq!(need, 2);
}

/// **What a cap kept a part from looking at is said by every document
/// that uses it**: below the need the overlap is not found, and the at-rest
/// check of the host says once that the part's shell reached its cap. So does
/// a host of two instances of that host: a part's finding is the part's,
/// however often it is placed. At the need the overlap takes its place, and
/// nothing is said of a cap.
///
/// Mutants: with no finding for a refused node the hosts are silent at 1;
/// with one for each node that has no value the `⊔` is a second; and
/// with a finding kept once for each instance the outer host has two.
#[test]
fn what_a_cap_refused_beside_a_parts_product_is_said_through_every_host() {
    let (part, product, needs_2) = overlap_beside_the_product();
    let (inner, _, at) = host(part.clone(), product);
    let said = |doc: &ProfileDoc, opts: &EvalOptions| {
        let ev = run(doc, None, opts);
        let report = editor_core::run_checks(
            doc,
            &ev,
            &editor_core::ChecksConfig::default(),
            &editor_core::Stop::default(),
            Tol::witness(),
        );
        let mut overlaps = 0;
        let mut capped = Vec::new();
        for finding in &report.expect("the check runs").findings {
            match &finding.evidence {
                CheckEvidence::CarriedInterference { .. } => overlaps += 1,
                CheckEvidence::AtRest {
                    evidence: AtRestEvidence::Carried(row),
                } => {
                    let AtRestEvidence::CapReached { node, capped: cap } = row.finding else {
                        panic!("{:?}", row.finding);
                    };
                    assert_eq!(cap.factor().get(), 1);
                    capped.push((node, row.route.via.len(), finding.to_string()));
                }
                _ => {}
            }
        }
        (overlaps, capped)
    };
    assert_eq!(said(&inner, &at(2)), (1, vec![]));
    let (overlaps, capped) = said(&inner, &at(1));
    let [(node, 0, sentence)] = &capped[..] else {
        panic!("{capped:?}");
    };
    assert_eq!((overlaps, *node), (0, needs_2));
    assert!(sentence.contains("may have more to report"), "{sentence}");
    assert!(sentence.contains("a work factor above 1"), "{sentence}");

    let tol = Tol::witness();
    let mut store = crate::fixture::resolver::PartStore::default();
    store.insert(crate::fixture::place(part, product).0, tol);
    let inner = store.insert(inner, tol);
    let resolved = crate::fixture::resolver::with_resolver(store);
    let outer = ProfileDoc::empty_derived("needing-part-outer-host", tol);
    // Two instances apart along `x`.
    let outer = [0.0, 5.0].into_iter().fold(outer, |outer, x| {
        let mut placed = editor_core::stand();
        for (coord, by) in &mut placed.values {
            if *coord == editor_core::Coord::slide(editor_core::TargetAxis::X) {
                *by = len(x * scale());
            }
        }
        let world = editor_core::Operand::Var(editor_core::VarId::WORLD);
        let instance = Node::instantiate_part(inner, world, placed.bundle());
        insert(outer, instance).0
    });
    let outer = crate::fixture::assemble_world_copies(outer);
    let opts = EvalOptions {
        resolver: resolved.resolver,
        ..times(1)
    };
    let (overlaps, capped) = said(&outer, &opts);
    assert!(
        matches!(&capped[..], [(node, 1, _)] if (overlaps, *node) == (0, needs_2)),
        "{capped:?}"
    );
}

/// **A shell of a body of two solids needs the larger of their needs**,
/// whichever solid is moved first: the shell moves each solid by a door of
/// its own.
///
/// Mutant: `need = moved.need` in the shell's walk over the solids keeps
/// the last one's.
#[test]
fn a_shell_of_two_solids_needs_the_larger() {
    let (r, bowed, block) = two_solids();
    let (doc, apart) = crate::fixture::slid(r.doc, bowed, block, [0.0, 3.0 * scale(), 0.0]);
    let shell = |members: [RecipeNodeId; 2]| {
        let (doc, both) = insert(
            doc.clone(),
            Node::Union {
                members: Bodies::spelled(members.map(Into::into).to_vec()),
            },
        );
        let (doc, shell) = insert(doc, shell_of(both));
        needs(&run(&doc, None, &times(2)), [shell])
    };
    let (first, last) = (shell([bowed, apart]), shell([apart, bowed]));
    assert_eq!([first, last], [(2, [2]); 2]);
}

/// What a cap stopped in a part, as a host's at-rest check says it.
#[derive(Debug, PartialEq)]
struct Stopped {
    /// The refused node, its output as the finding holds it, and the
    /// document of both.
    node: RecipeNodeId,
    read: editor_core::VarId,
    of: editor_core::DocumentId,
    factor: u32,
    hops: usize,
}

/// What `doc`'s at-rest check carries over `ev`: the count of overlaps,
/// each cap's stop, and every sentence.
fn carried(doc: &ProfileDoc, ev: &Evaluation<f64>) -> (usize, Vec<Stopped>, Vec<String>) {
    let report = editor_core::run_checks(
        doc,
        ev,
        &editor_core::ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the check runs");
    let (mut overlaps, mut stopped, mut said) = (0, Vec::new(), Vec::new());
    for finding in &report.findings {
        match &finding.evidence {
            CheckEvidence::CarriedInterference { .. } => overlaps += 1,
            CheckEvidence::AtRest {
                evidence: AtRestEvidence::Carried(row),
            } => {
                let AtRestEvidence::CapReached { node, capped } = row.finding else {
                    panic!("{:?}", row.finding);
                };
                stopped.push(Stopped {
                    node,
                    read: row.read,
                    of: row.route.of,
                    factor: capped.factor().get(),
                    hops: row.route.via.len(),
                });
            }
            _ => continue,
        }
        said.push(finding.to_string());
    }
    (overlaps, stopped, said)
}

/// The stop of `node` of `of` at 1, `hops` documents below the host's part.
fn stopped_at_1(of: &ProfileDoc, node: RecipeNodeId, hops: usize) -> Stopped {
    Stopped {
        node,
        read: of.first_output(node).expect("a body"),
        of: of.id(),
        factor: 1,
        hops,
    }
}

/// A document of one instance of each of `parts`, apart along `x`.
fn host_of(label: &str, parts: &[editor_core::DocRef]) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived(label, Tol::witness());
    let doc = parts.iter().zip([0.0, 5.0]).fold(doc, |doc, (&part, x)| {
        let mut placed = editor_core::stand();
        for (coord, by) in &mut placed.values {
            if *coord == editor_core::Coord::slide(editor_core::TargetAxis::X) {
                *by = len(x * scale());
            }
        }
        let world = editor_core::Operand::Var(editor_core::VarId::WORLD);
        insert(doc, Node::instantiate_part(part, world, placed.bundle())).0
    });
    crate::fixture::assemble_world_copies(doc)
}

/// **A cap's stop goes with its factor, two seams up**: a document that
/// holds the part through another and by itself says it once at 1, as the
/// part names it, and a run at 2 over that run reports what a fresh run at
/// 2 does.
///
/// Mutants: the finding crossing with the product's read, with no words
/// kept of the part's node, or as the document's between.
#[test]
fn a_caps_stop_two_seams_up_goes_with_its_factor() {
    let tol = Tol::witness();
    let (part, product, needs_2) = overlap_beside_the_product();
    let part = crate::fixture::place(part, product).0;
    let mut store = crate::fixture::resolver::PartStore::default();
    let held = store.insert(part.clone(), tol);
    let inner = store.insert(host_of("caps-inner", &[held]), tol);
    let outer = host_of("caps-outer", &[inner, held]);
    let resolved = crate::fixture::resolver::with_resolver(store);
    let at = |factor| EvalOptions {
        resolver: resolved.resolver.clone(),
        ..times(factor)
    };
    let at_1 = run(&outer, None, &at(1));
    let (overlaps, stopped, said) = carried(&outer, &at_1);
    assert_eq!(
        (overlaps, stopped),
        (0, vec![stopped_at_1(&part, needs_2, 1)])
    );
    assert!(said[0].contains("its Shell "), "{said:?}");
    let fresh = run(&outer, None, &at(2));
    let over = run(&outer, Some(&at_1), &at(2));
    let at_2 = carried(&outer, &fresh);
    assert_eq!((at_2.0, &at_2.1), (1, &vec![]));
    assert_eq!(at_2, carried(&outer, &over));
}

/// **A part refused at a cap inside a part is said at its instance**: the
/// inner part has no product at 1, and the middle one holds it beside its
/// own.
///
/// Mutant: a `cap_readings` that reads the caps of its own document's
/// operations alone is silent.
#[test]
fn a_part_refused_at_a_cap_inside_a_part_is_said_at_its_instance() {
    let tol = Tol::witness();
    let (part, needs_2, _) = two_shells();
    let mut store = crate::fixture::resolver::PartStore::default();
    let part = store.insert(crate::fixture::place(part, needs_2).0, tol);
    let middle = ProfileDoc::empty_derived("caps-middle", tol);
    let (middle, profile) = insert(middle, rectangle(-1.0, 1.0, 1.0));
    let (middle, block) = insert(
        middle,
        Node::Extrude {
            profile: profile.into(),
            distance: len(scale()),
            slide: editor_core::straight(),
        },
    );
    let (middle, instance) = insert(middle, crate::fixture::mated_instance(part));
    let (middle, _) = crate::fixture::into_new_space(middle, instance);
    let middle = crate::fixture::place(middle, block).0;
    let held = store.insert(middle.clone(), tol);
    let doc = host_of("caps-refused-inside", &[held]);
    let resolved = crate::fixture::resolver::with_resolver(store);
    let opts = EvalOptions {
        resolver: resolved.resolver,
        ..times(1)
    };
    let (_, stopped, said) = carried(&doc, &run(&doc, None, &opts));
    assert_eq!(
        stopped,
        vec![stopped_at_1(&middle, instance, 0)],
        "{said:?}"
    );
}

/// **A capped node that nothing reads is said too**, and the run that
/// answers it puts nothing in its place: the part is the two shells, with
/// no `⊔` beside its product.
#[test]
fn a_lone_capped_node_is_said_and_nothing_takes_its_place() {
    let (part, needs_2, needs_1) = two_shells();
    let (doc, _, at) = host(part, needs_1);
    let (overlaps, stopped, _) = carried(&doc, &run(&doc, None, &at(1)));
    assert_eq!((overlaps, stopped.len()), (0, 1));
    assert_eq!(stopped[0].node, needs_2);
    assert_eq!(carried(&doc, &run(&doc, None, &at(2))), (0, vec![], vec![]));
}
