//! DOCM-4 — an evaluation carries the identity of the document it is
//! of, and every door taking a (document, evaluation) pair refuses a
//! mismatch typed (`crates/editor-core/IDENTITY.md` DI3).
//!
//! The defect these rows close is silent: node ids are minted from the
//! edits that inserted them and not from the document's identity, so
//! two documents built from one recipe carry the SAME ids with the SAME
//! content keys. A gather, an
//! at-rest gate or a memo lookup handed the wrong evaluation therefore
//! misses nothing — it answers, in full, about other geometry. The
//! collision rows below are built to be that case rather than to hope
//! for it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, DocEdit, DocRef, DocumentId, EvalOptions, Evaluation, MateFault, Node,
    ProductError, ProfileDoc, RecipeNodeId, product, product_named, product_recorded,
};
use fixture::resolver::{PartStore, with_resolver};
use fixture::{insert, len, on_frame, solve, square};
use geom_core::Tol;

// ---- Fixtures ----

/// A one-solid part document under `label`'s derived id: a `side`-wide
/// square extruded 1 tall, placed in its world.
fn part(label: &str, side: f64) -> ProfileDoc {
    part_of(DocumentId::derive(label), side)
}

/// The SAME recipe as [`part`], under a caller-chosen id — the twin
/// that makes an id collision a construction rather than a hope.
fn part_of(id: DocumentId, side: f64) -> ProfileDoc {
    let doc = ProfileDoc::empty(id, Tol::witness());
    let (doc, profile) = on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(0.0, 0.0, side / 2.0)],
    );
    let (doc, body) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    fixture::place(doc, body).0
}

/// An assembly-shaped document under `id`: two instances of `part_ref`,
/// the second translated, both pinned to the world. `o` reaches the
/// part.
fn assembly_of(
    id: DocumentId,
    part_ref: DocRef,
    o: &EvalOptions,
) -> (ProfileDoc, Vec<RecipeNodeId>) {
    let doc = ProfileDoc::empty(id, Tol::witness());
    let (doc, a) = fixture::insert_pinned(doc, crate::fixture::mated_instance(part_ref), o);
    let (doc, b) = insert(doc, crate::fixture::mated_instance(part_ref));
    let doc = fixture::pin(
        doc,
        b,
        &editor_core::test_support::shift([4.0, 0.0, 0.0]),
        o,
    );
    (doc, vec![a, b])
}

/// `placement` pinned to the world at `pose`: its bundle replaced by
/// one world mate.
fn pinned_at(
    doc: ProfileDoc,
    placement: RecipeNodeId,
    pose: &geom_core::RigidMotion<f64>,
    o: &EvalOptions,
) -> ProfileDoc {
    let doc = fixture::stand_again(doc, placement);
    fixture::pin(doc, placement, pose, o)
}

fn plain(doc: &editor_core::ProfileDoc, prior: Option<&Evaluation<f64>>) -> Evaluation<f64> {
    fixture::run_after(doc, prior, &EvalOptions::default())
}

fn volume_bits(body: &topo::Body<f64>) -> u64 {
    topo::test_support::pinned_volume(
        "mass properties",
        &topo::test_support::finished("the measured body", topo::Body::clone(body), Tol::witness()),
        Tol::witness(),
    )
    .volume
    .to_bits()
}

/// A product's shape as a comparable value: the topological census
/// plus the volume's bits.
///
/// Volume ALONE is a weak pin and would be a bad one here — this is
/// the control for the pairing refusal, so what it has to exclude is
/// "the door let a different body through", and two different bodies
/// can agree on a scalar. The counts are what a swap would move: a
/// gather over other geometry is a different face/edge/vertex census
/// long before it is the same volume by accident. Bits, not a
/// tolerance compare, because the claim is that the SAME gather over
/// the same inputs is deterministic — anything else is a fact about
/// the kernel that belongs in the kernel's own suite.
fn product_shape(body: &topo::Body<f64>) -> (usize, usize, usize, u64) {
    (
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
        volume_bits(body),
    )
}

// ---- A1: the stamp ----

/// A1 — `evaluate` stamps the evaluating document's id, and nothing
/// else: two documents of one recipe are told apart by it.
#[test]
fn every_evaluation_carries_its_document() {
    let a = part("docm4-a1-a", 1.0);
    let b = part_of(DocumentId::derive("docm4-a1-b"), 1.0);
    let ev_a = plain(&a, None);
    let ev_b = plain(&b, None);

    assert_eq!(ev_a.document, a.id());
    assert_eq!(ev_b.document, b.id());
    assert_ne!(ev_a.document, ev_b.document, "two documents, two ids");
    assert_eq!(ev_a.prior_refused, None, "no prior, nothing refused");
    assert_eq!(ev_a.order, ev_b.order, "one recipe, one set of node ids");
}

/// A1 — the OTHER construction site: an all-nodes refusal is still an
/// evaluation of the document it refused about. A recorded ε that
/// disagrees with the process ε is the reachable one.
#[test]
fn an_all_nodes_refusal_carries_its_document_too() {
    let doc = part("docm4-a1-eps", 1.0);
    let retol = editor_core::apply(
        &doc,
        &DocEdit::SetTolerance {
            eps: Tol::witness().eps() * 2.0,
        },
        Tol::witness(),
    )
    .expect("SetTolerance applies as a pure doc edit")
    .doc;
    let ev = plain(&retol, None);
    assert!(
        ev.stands().all(|(id, _)| matches!(
            crate::fixture::own_failure(&ev, id),
            Some(e) if matches!(e.kind, editor_core::NodeErrorKind::ToleranceConflict { .. })
        )),
        "the eps conflict refuses every node"
    );
    assert_eq!(ev.document, retol.id(), "a refusal is still OF a document");
    assert_eq!(ev.prior_refused, None);
}

/// C1 — the receipt for "no fourth constructor", as a real CENSUS:
/// every `Evaluation` struct literal in every source file of this
/// crate stamps `document`.
///
/// Read from the source, because the claim is about the CODE — a
/// value-level test can only speak for the constructors it happens to
/// reach, and the risk here is the one it cannot reach. The walk is
/// the whole `src` tree ([`test_utils::source::rust_sources`]), not
/// one file, and it finds the literal by BRACKET STRUCTURE rather than
/// by an indented needle: `Evaluation {`, `Evaluation::<f64> {` and a
/// literal at any indentation all answer, which the string-split this
/// replaced could not say — it required exactly four spaces, missed a
/// turbofish, and read one file.
///
/// The exclusions are the three non-literal shapes the same two tokens
/// spell — a `struct` definition, an `impl` header, a return type —
/// and each is checked against the text BEFORE the name on its line,
/// so a new one of those does not silently join the census as a site
/// with no `document:` in it.
///
/// **What this row is actually for, measured both ways.** The
/// `document:` half is BELT AND BRACES: [`Evaluation`] derives no
/// `Default` and no literal in the crate uses a struct-update source,
/// so a literal that omits the field is `error[E0063]: missing field
/// document` and never reaches a test. The half the compiler cannot
/// make is the COUNT — "no fourth constructor" is a claim about how
/// many places mint an `Evaluation` at all, and a new stamped one
/// compiles fine. Both directions were mutated against this row while
/// it was written: an unstamped literal failed to compile, and a third
/// stamped one (turbofished, eight-space-indented, inside a nested
/// block — every shape the string-split predecessor missed) failed
/// HERE, on the count.
#[test]
fn every_evaluation_literal_stamps_the_document() {
    let src_dir = test_utils::source::crate_dir(env!("CARGO_MANIFEST_DIR")).join("src");
    let files = test_utils::source::rust_sources(&src_dir);
    assert!(
        files.len() > 20,
        "the crate's source walk found {} files: too few to be the whole tree",
        files.len()
    );

    let mut sites: Vec<String> = Vec::new();
    for path in &files {
        let text = std::fs::read_to_string(path).expect("a readable source file");
        // The CODE view: a struct literal quoted in a doc comment is
        // prose, and a census that counted it would report on prose.
        let code = test_utils::source::code_only(&text);
        let mut from = 0usize;
        while let Some(hit) = code[from..].find("Evaluation") {
            let at = from + hit;
            from = at + "Evaluation".len();
            // A word boundary on the left: `PartEvaluation` is another
            // name, not this one.
            if code[..at]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric() || c == '_')
            {
                continue;
            }
            // Skip the turbofish or the generic argument list, if any.
            let mut cursor = from;
            if code[cursor..].starts_with("::") {
                cursor += 2;
            }
            if code[cursor..].starts_with('<') {
                match test_utils::source::angle_end(&code, cursor) {
                    Some(end) => cursor = end + 1,
                    None => continue,
                }
            }
            let rest = code[cursor..].trim_start();
            if !rest.starts_with('{') {
                continue;
            }
            // The three non-literal shapes these tokens also spell.
            let before = &code[test_utils::source::line_start(&code, at)..at];
            if before.contains("struct ") || before.contains("impl") || before.contains("->") {
                continue;
            }
            let open = cursor + code[cursor..].len() - rest.len();
            let end = test_utils::source::balanced_end(&code, open)
                .expect("a struct literal's braces close");
            let body = &code[open..=end];
            let line = code[..at].matches('\n').count() + 1;
            let name = path.strip_prefix(&src_dir).unwrap_or(path).display();
            assert!(
                body.contains("document:"),
                "an `Evaluation` literal that does not stamp its document: \
                 {name}:{line}"
            );
            sites.push(format!("{name}:{line}"));
        }
    }
    // NOT VACUOUS, and the count is the claim: two literals, the whole
    // refusal's in `eval/mod.rs` and a run's in `eval/underway.rs`. A
    // third would be another constructor and has to be read before this
    // list moves.
    sites.sort();
    assert_eq!(sites.len(), 2, "the constructor sites moved: {sites:?}");
    for (site, file) in sites.iter().zip(["eval/mod.rs:", "eval/underway.rs:"]) {
        assert!(site.starts_with(file), "the sites moved: {sites:?}");
    }
}

// ---- A2: a foreign prior is refused, not mined ----

/// A2 row 1 — a prior of another document is dropped whole: zero
/// reuse, every node recomputed, and the refusal recorded typed on the
/// value the caller already reads.
#[test]
fn a_foreign_prior_is_refused_not_mined() {
    let a = part("docm4-a2-a", 1.0);
    let b = part("docm4-a2-b", 2.0);
    let ev_a = plain(&a, None);
    let ev_b = plain(&b, Some(&ev_a));

    assert_eq!(
        ev_b.reused, 0,
        "nothing may be served from another document"
    );
    assert_eq!(ev_b.recomputed, b.len(), "every node ran its op");
    assert_eq!(
        ev_b.prior_refused,
        Some(editor_core::PriorRefusal::Document(
            editor_core::Mispaired {
                expected: b.id(),
                found: a.id(),
            }
        ))
    );
}

/// A2 row 2 — the sharp one. Two documents of ONE recipe: the same
/// node ids, and the same content and naming keys node for node, so
/// every memo lookup would have hit. The refusal is what makes the
/// reuse zero, not luck.
#[test]
fn a_twin_recipe_collides_on_every_key_and_is_still_refused() {
    let a = part_of(DocumentId::derive("docm4-a2-twin-a"), 1.0);
    let b = part_of(DocumentId::derive("docm4-a2-twin-b"), 1.0);
    assert_ne!(a.id(), b.id(), "two documents");

    let ev_a = plain(&a, None);
    let ev_b_cold = plain(&b, None);
    assert_eq!(ev_a.order, ev_b_cold.order, "the same ids");
    for &id in &ev_a.order {
        let (Ok(x), Ok(y)) = (ev_a.usable(id), ev_b_cold.usable(id)) else {
            panic!("both documents evaluate {id:?} green");
        };
        assert_eq!(x.content_key, y.content_key, "{id:?}: content key");
        assert_eq!(x.naming_key, y.naming_key, "{id:?}: naming key");
    }

    let ev_b = plain(&b, Some(&ev_a));
    assert_eq!(ev_b.reused, 0, "a collision is not a hit");
    assert_eq!(ev_b.recomputed, b.len());
    assert_eq!(
        ev_b.prior_refused,
        Some(editor_core::PriorRefusal::Document(
            editor_core::Mispaired {
                expected: b.id(),
                found: a.id(),
            }
        ))
    );
}

// ---- A3: the doors refuse ----

/// A3 — the three product doors refuse a foreign evaluation, naming
/// both documents, before a root is read.
#[test]
fn the_product_doors_refuse_an_evaluation_of_another_document() {
    let a = part_of(DocumentId::derive("docm4-a3-a"), 1.0);
    let b = part_of(DocumentId::derive("docm4-a3-b"), 1.0);
    let ev_a = plain(&a, None);

    let expect = |err: ProductError| match err {
        ProductError::EvaluationOfAnotherDocument { expected, found } => {
            assert_eq!(expected, b.id());
            assert_eq!(found, a.id());
            let shown = err_text(&ProductError::EvaluationOfAnotherDocument { expected, found });
            assert!(shown.contains(&expected.hex()), "{shown}");
            assert!(shown.contains(&found.hex()), "{shown}");
        }
        other => panic!("expected the pairing refusal, got {other:?}"),
    };
    expect(product(&b, &ev_a, Tol::witness()).expect_err("refuses"));
    expect(product_named(&b, &ev_a, Tol::witness()).expect_err("refuses"));
    expect(product_recorded(&b, &ev_a, Tol::witness()).expect_err("refuses"));
}

fn err_text(err: &ProductError) -> String {
    format!("{err}")
}

/// A3 — the at-rest check refuses through the gather: the pairing is
/// checked on the ONE path that reaches the census, so no predicate here
/// ever runs on a mispaired argument.
#[test]
fn the_at_rest_check_refuses_an_evaluation_of_another_document() {
    let mut store = PartStore::default();
    let part_ref = store.insert(part("docm4-a3-asm-part", 1.0), Tol::witness());
    let opts = with_resolver(store);
    let (a, _) = assembly_of(DocumentId::derive("docm4-a3-asm-a"), part_ref, &opts);
    let (b, _) = assembly_of(DocumentId::derive("docm4-a3-asm-b"), part_ref, &opts);
    let ev_a = fixture::run_after(&a, None, &opts);

    match crate::fixture::at_rest(&b, &ev_a).expect_err("refuses") {
        editor_core::ChecksError::EvaluationOfAnotherDocument { expected, found } => {
            assert_eq!((expected, found), (b.id(), a.id()));
        }
        other => panic!("expected the pairing refusal, got {other:?}"),
    }
}

/// A3 — a solve is a solve OF a document, and the door that reads a
/// document back refuses another one's, naming both.
#[test]
fn solved_poses_placement_refuses_another_document() {
    let mut store = PartStore::default();
    let part_ref = store.insert(part("docm4-a3-poses-part", 1.0), Tol::witness());
    let o = with_resolver(store);
    let (a, ids_a) = assembly_of(DocumentId::derive("docm4-a3-poses-a"), part_ref, &o);
    let (b, _) = assembly_of(DocumentId::derive("docm4-a3-poses-b"), part_ref, &o);

    let poses = solve(&a, &o, Tol::witness());
    assert_eq!(poses.document(), a.id());
    poses
        .placement(&a, ids_a[1])
        .expect("its own document places");

    match poses.placement(&b, ids_a[1]).expect_err("refuses") {
        editor_core::PoseRefusal::Mate(fault)
            if matches!(*fault, MateFault::PosesOfAnotherDocument { .. }) =>
        {
            let MateFault::PosesOfAnotherDocument { expected, found } = *fault else {
                unreachable!("matched above")
            };
            assert_eq!((expected, found), (b.id(), a.id()));
        }
        other => panic!("expected the pairing refusal, got {other:?}"),
    }
}

/// A3's other half — none of the doors refuses a MATCH, and what a
/// matched pair gathers is bit-identical run to run. The die is the
/// tour's own document; the assembly-shaped one is two instances of a
/// stored part.
#[test]
fn a_matched_pair_gathers_bit_identically() {
    let die = crate::corpus::die::document();
    let one = plain(&die.doc, None);
    let two = plain(&die.doc, Some(&one));
    assert_eq!(one.document, die.doc.id());
    assert_eq!(two.prior_refused, None, "its own prior is no refusal");
    let a = product(&die.doc, &one, Tol::witness()).expect("gathers");
    let b = product(&die.doc, &two, Tol::witness()).expect("gathers");
    assert_eq!(product_shape(&a), product_shape(&b), "the die's product");
    let (faces, edges, verts, _) = product_shape(&a);
    assert!(
        faces > 0 && edges > 0 && verts > 0,
        "the die's product is a real body: {faces} faces, {edges} edges, {verts} vertices"
    );

    let mut store = PartStore::default();
    let part_ref = store.insert(part("docm4-a3-match-part", 1.0), Tol::witness());
    let opts = with_resolver(store);
    let (asm, _) = assembly_of(DocumentId::derive("docm4-a3-match-asm"), part_ref, &opts);
    let cold = fixture::run_after(&asm, None, &opts);
    let warm = fixture::run_after(&asm, Some(&cold), &opts);
    let p1 = product(&asm, &cold, Tol::witness()).expect("gathers");
    let p2 = product(&asm, &warm, Tol::witness()).expect("gathers");
    assert_eq!(
        product_shape(&p1),
        product_shape(&p2),
        "the assembly's product"
    );
    crate::fixture::could_look(&asm, &warm).expect("the matched pair is at rest");
}

// ---- A2, the options: a prior is a prior UNDER its run's options ----

/// A second computing frame: a turn by an irrational angle about an
/// irrational axis, then a translation off every axis.
fn twist() -> editor_core::ComputingTwist {
    let n = 6.0_f64.sqrt();
    editor_core::ComputingTwist {
        axis: [1.0 / n, 2.0_f64.sqrt() / n, 3.0_f64.sqrt() / n],
        angle: std::f64::consts::FRAC_1_SQRT_2,
        by: [0.37, -1.25, 2.5],
    }
}

/// Every node's result, as text: what a run over a prior is held to a
/// fresh run by, node for node.
fn results(ev: &Evaluation<f64>) -> Vec<String> {
    ev.order
        .iter()
        .map(|id| {
            format!(
                "{:?} {:?}",
                ev.stand(*id),
                crate::fixture::own_failure(ev, *id)
            )
        })
        .collect()
}

/// **`doc` at `opts` over a prior run at `prior_opts` is the fresh run
/// at `opts`**, node for node, the prior refused for its options and
/// nothing reused; and the fresh run differs from the prior, so the row
/// sees a node served from it. The run over the prior.
fn refused_for_its_options(
    doc: &ProfileDoc,
    prior_opts: &EvalOptions,
    opts: &EvalOptions,
    what: &str,
) -> Evaluation<f64> {
    let prior = fixture::run_after(doc, None, prior_opts);
    let fresh = fixture::run_after(doc, None, opts);
    assert_ne!(
        results(&prior),
        results(&fresh),
        "{what}: the two runs differ, or the row sees nothing"
    );
    let served = fixture::run_after(doc, Some(&prior), opts);
    assert_eq!(
        results(&served),
        results(&fresh),
        "{what}: the run over the prior is the fresh run"
    );
    assert_eq!(served.reused, 0, "{what}: nothing is served");
    assert_eq!(
        served.prior_refused,
        Some(editor_core::PriorRefusal::Options),
        "{what}: the prior is refused for its options"
    );
    served
}

/// **A prior built in another computing frame is refused**
/// (`EvalOptions::computing_twist`): a construction's body is built in
/// the frame the run's twist turns and no key hashes the twist, so every
/// key of the untwisted run is the twisted run's. Red if the memo's door
/// compares no frame: the extrude is then served as the prior built it,
/// in its own frame.
#[test]
fn a_prior_built_in_another_computing_frame_is_refused() {
    let doc = part("docm4-options-twist", 1.0);
    let twisted = EvalOptions {
        computing_twist: Some(twist()),
        ..EvalOptions::default()
    };
    refused_for_its_options(&doc, &EvalOptions::default(), &twisted, "a second frame");
    let again = fixture::run_after(
        &doc,
        Some(&fixture::run_after(&doc, None, &twisted)),
        &twisted,
    );
    assert_eq!(again.prior_refused, None, "a prior in this run's frame");
    assert_eq!(again.reused, doc.len(), "and it is all memo");
}

/// **A prior whose booleans ran the other candidate generation is
/// refused** (`EvalOptions::boolean_sweep`): the keys are the same, by
/// design, and so are the results, but for a pair the tree prunes that the
/// brute force meets in band. Here one block's bottom stands within the
/// band of the other's top, five away from it: the brute force refuses
/// that side test, which the pruned run never asks. Red if the memo's door
/// compares no strategy: the subtract is then served built in a run whose
/// strategy refuses it.
#[test]
fn a_prior_whose_booleans_ran_the_other_sweep_is_refused() {
    let (doc, cube) = crate::eval6_placers_over_instances::cube_doc("docm4-options-sweep");
    let (doc, other) = crate::m4_pr4_resolve::block(doc, (5.0, 6.0), (0.0, 1.0), 1.0);
    let graze = 1.0 + 3.0 * Tol::witness().eps();
    let (doc, other) = fixture::slid(doc, cube, other, [0.0, 0.0, graze]);
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: other.into(),
            tool: cube.into(),
        },
    );
    let ideal = EvalOptions {
        boolean_sweep: topo::SweepStrategy::Idealized,
        ..EvalOptions::default()
    };
    let served = refused_for_its_options(&doc, &EvalOptions::default(), &ideal, "brute force");
    let pruned = fixture::run_after(&doc, None, &EvalOptions::default());
    assert!(pruned.value(cut).is_some(), "the pruned run builds the cut");
    assert!(served.value(cut).is_none(), "the brute force refuses it");
}

/// **A prior's part rows are its run's** (`eval::parts`): a part is
/// evaluated under the run's frame, strategy and symbols, and its row
/// is keyed by its reference and ε alone. Here the frame differs; the
/// strategy and the symbols have a row each below. Red if the memo's
/// door compares no frame: the instance is then served, or rebuilt over
/// the part as the prior's frame built it, and the part is not
/// evaluated.
#[test]
fn a_prior_under_other_options_carries_no_part_row() {
    let mut store = PartStore::default();
    let part_ref = store.insert(part("docm4-options-part", 1.0), Tol::witness());
    let opts = with_resolver(store);
    let (asm, _) = assembly_of(DocumentId::derive("docm4-options-asm"), part_ref, &opts);
    let twisted = EvalOptions {
        computing_twist: Some(twist()),
        ..opts.clone()
    };
    let served = refused_for_its_options(&asm, &opts, &twisted, "a part under a second frame");
    assert_eq!(
        served.part_evaluations,
        fixture::run_after(&asm, None, &twisted).part_evaluations,
        "the part is evaluated in this run's frame"
    );
    assert!(served.part_evaluations > 0, "and it is evaluated");
}

/// **`asm`'s part rows are not carried from a prior under `prior_opts`
/// into a run at `opts`**: the prior is refused for its options, nothing
/// is served, and the part is evaluated in this run as often as a fresh
/// run evaluates it. The two runs differ in the one option the caller
/// varies.
fn carries_no_part_row(asm: &ProfileDoc, prior_opts: &EvalOptions, opts: &EvalOptions, what: &str) {
    let prior = fixture::run_after(asm, None, prior_opts);
    assert!(
        prior.part_evaluations > 0,
        "{what}: the prior built the part"
    );
    let served = fixture::run_after(asm, Some(&prior), opts);
    assert_eq!(
        served.prior_refused,
        Some(editor_core::PriorRefusal::Options),
        "{what}: the prior is refused for its options"
    );
    assert_eq!(served.reused, 0, "{what}: nothing is served");
    assert_eq!(
        served.part_evaluations,
        fixture::run_after(asm, None, opts).part_evaluations,
        "{what}: the part is evaluated in this run"
    );
    assert!(served.part_evaluations > 0, "{what}: and it is evaluated");
}

/// **A prior's part rows are its run's, under the other sweep too**: a
/// part's booleans run the strategy its instancing run does. Red if the
/// memo's door compares no strategy: the row is carried and the part is
/// not evaluated.
#[test]
fn a_prior_under_the_other_sweep_carries_no_part_row() {
    let mut store = PartStore::default();
    let part_ref = store.insert(part("docm4-options-part-sweep", 1.0), Tol::witness());
    let opts = with_resolver(store);
    let (asm, _) = assembly_of(
        DocumentId::derive("docm4-options-asm-sweep"),
        part_ref,
        &opts,
    );
    let ideal = EvalOptions {
        boolean_sweep: topo::SweepStrategy::Idealized,
        ..opts.clone()
    };
    carries_no_part_row(&asm, &opts, &ideal, "a part under the other sweep");
}

/// **A prior run with every variable a symbol is refused by a run with
/// none, and the other way** (`EvalOptions::symbols`): a part's own run
/// binds its variables by it, and its row is keyed by its reference and
/// ε alone. At `Sym<f64>`, in one replay session. Red if the memo's door
/// compares no `symbols`: the prior is read, and its part row carried.
#[test]
fn a_prior_under_the_other_symbols_setting_is_refused() {
    type S = geom_core::Sym<f64>;
    let mut store = PartStore::default();
    let part_ref = store.insert(part("docm4-options-part-symbols", 1.0), Tol::witness());
    let plain = with_resolver(store);
    let (asm, _) = assembly_of(
        DocumentId::derive("docm4-options-asm-symbols"),
        part_ref,
        &plain,
    );
    let symbols = EvalOptions {
        symbols: true,
        ..plain.clone()
    };
    let at = |prior: Option<&Evaluation<S>>, o: &EvalOptions| -> Evaluation<S> {
        evaluate(&asm, prior, &CancelToken::new(), o, Tol::witness())
    };
    let ((), _) = editor_core::coincide::with_replay_session(symbols.clone(), |symbols| {
        for (prior_opts, opts) in [(&plain, symbols), (symbols, &plain)] {
            let prior = at(None, prior_opts);
            let served = at(Some(&prior), opts);
            assert_eq!(
                served.prior_refused,
                Some(editor_core::PriorRefusal::Options),
                "symbols {} over a prior at {}",
                opts.symbols,
                prior_opts.symbols
            );
            assert_eq!(served.reused, 0, "nothing is served");
            assert_eq!(
                served.part_evaluations,
                at(None, opts).part_evaluations,
                "the part is evaluated under this run's setting"
            );
            let again = at(Some(&served), opts);
            assert_eq!(again.prior_refused, None, "a prior under this setting");
        }
    });
}

// ---- A4: the memo still works ----

/// A4 — a same-document re-evaluation reuses exactly what it did
/// before the pairing door existed: the whole document when nothing
/// moved, the cone complement when one node did. The corpus suite pins
/// the per-document numbers; this row pins the shape at the seam the
/// change touched.
#[test]
fn the_memo_still_serves_a_same_document_re_evaluation() {
    let mut store = PartStore::default();
    let part_ref = store.insert(part("docm4-a4-part", 1.0), Tol::witness());
    let opts = with_resolver(store);
    let (asm, ids) = assembly_of(DocumentId::derive("docm4-a4-asm"), part_ref, &opts);

    let cold = fixture::run_after(&asm, None, &opts);
    assert_eq!(cold.reused, 0, "a cold run has nothing to reuse");
    let warm = fixture::run_after(&asm, Some(&cold), &opts);
    assert_eq!(warm.reused, asm.len(), "an unedited document is all memo");
    assert_eq!(warm.recomputed, 0);
    assert_eq!(warm.part_evaluations, 0, "a memo hit crosses no seam");
    assert_eq!(warm.prior_refused, None);

    let moved = pinned_at(
        asm.clone(),
        ids[1],
        &editor_core::test_support::shift([9.0, 0.0, 0.0]),
        &opts,
    );
    let after = fixture::run_after(&moved, Some(&warm), &opts);
    assert_eq!(
        after.recomputed, 2,
        "the moved instance re-keys: it is its own placement, and the product's `⊔` reads it"
    );
    assert_eq!(after.reused, moved.len() - 2, "and nothing else does");
}
