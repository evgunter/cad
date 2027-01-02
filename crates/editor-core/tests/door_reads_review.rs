//! **What the coincidence door answers does not depend on what is asked
//! beside a row**: a node's rows asked alone are answered as they are
//! asked with every other row of the document, and the alone ask runs
//! only that row's reads. The two asks replay two different node sets, so
//! a proof that reads a node its own rows do not name answers them
//! differently, or stops the door.
//!
//! One thing does depend on it: the edit an unproven row names. A mate is
//! tried only on a copy no row the ask proved reads, so a row asked alone
//! can name one that the whole ask leaves untried, and says so
//! ([`the_same_but_for_an_untried_mate`]). The check asks every row at
//! once.
//!
//! The documents are ones whose rows reach far or little: cells that came
//! in through chains of features, mirrors of mirrors, a `⊔` one member of
//! which decided nothing, families, and parts.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use crate::blocks::{block, block_on};
use crate::fixture::{self, insert, len};
use editor_core::{
    Bodies, Coord, EvalCounters, EvalOptions, Evaluation, NamedCoincidence, Node, Operand,
    ProfileDoc, Proof, RecipeNodeId, TargetAxis, VarId, coincide,
};
use geom_core::Tol;
use topo::DecisionSite;

type Asked = (RecipeNodeId, Vec<NamedCoincidence>);

/// Every row set the `unproven-coincidence` check could ask of `doc`: each
/// evaluated value's own rows, a `⊔`'s census among them, and each at-rest
/// row of the product and its `⊔`s under its first copy's placement.
fn every_row(doc: &ProfileDoc, ev: &Evaluation<f64>) -> Vec<Asked> {
    let own = ev
        .order
        .iter()
        .filter_map(|&node| ev.value(node).map(|v| (node, v.coincidences.to_vec())))
        .filter(|(_, rows)| !rows.is_empty());
    let product = editor_core::product_recorded(doc, ev, Tol::witness());
    let at_rest = product.iter().flat_map(|product| {
        product
            .coincidences
            .iter()
            .chain(
                product
                    .assembles
                    .iter()
                    .filter_map(|a| a.gather.as_ref().ok())
                    .flat_map(|g| g.coincidences.iter()),
            )
            .map(|r| (r.copies.0.node, vec![r.row.clone()]))
    });
    own.chain(at_rest).collect()
}

/// The door's answers to `asked`, and the nodes it evaluated for them.
fn door(doc: &ProfileDoc, opts: &EvalOptions, asked: &[Asked]) -> (Vec<Vec<Proof>>, u64) {
    let nodes: Vec<(RecipeNodeId, &[NamedCoincidence])> =
        asked.iter().map(|(n, rows)| (*n, &rows[..])).collect();
    let before = EvalCounters::on_this_thread();
    let proofs = coincide::prove(
        doc,
        &nodes,
        opts.resolver.as_ref(),
        Tol::witness(),
        &editor_core::Stop::default(),
    )
    .expect("an uncanceled door");
    (
        proofs,
        EvalCounters::on_this_thread().since(before).nodes_run,
    )
}

/// What [`agrees`] found, for a row to hold its scene to.
struct Read {
    /// How many rows of each site were asked.
    sites: BTreeMap<String, usize>,
    /// The most nodes one row set cost alone, of those answered as beside
    /// the others: a mate tried is not what the row reads.
    alone: u64,
    /// The document's nodes.
    live: u64,
}

/// `alone`, and what `together` answers the same rows: the same proof, and
/// for an unproven row the same recourse, unless `together` left a mate
/// untried because of a row beside it. Then all but the edit is the same.
fn the_same_but_for_an_untried_mate(alone: &[Proof], together: &[Proof]) -> bool {
    alone.len() == together.len()
        && alone
            .iter()
            .zip(together)
            .all(|(alone, together)| match (alone, together) {
                (Proof::Unproven { residual: one, .. }, Proof::Unproven { residual: all, .. })
                    if !all.untried.is_empty() =>
                {
                    (&one.constructions, &one.replay, one.axes)
                        == (&all.constructions, &all.replay, all.axes)
                }
                _ => alone == together,
            })
}

/// Holds `doc`'s door to one answer, asked at once and a row set at a time.
fn agrees(what: &str, doc: &ProfileDoc, opts: &EvalOptions) -> Read {
    let ev = fixture::run(doc, opts);
    assert_eq!(
        crate::corpus::failures(&ev),
        Vec::<String>::new(),
        "{what} evaluates"
    );
    let asked = every_row(doc, &ev);
    assert!(!asked.is_empty(), "{what} decides a row");
    let (together, batch) = door(doc, opts, &asked);
    let mut sites = BTreeMap::new();
    let mut most = 0;
    for (one, together) in asked.iter().zip(&together) {
        let (alone, ran) = door(doc, opts, core::slice::from_ref(one));
        assert!(
            the_same_but_for_an_untried_mate(&alone[0], together),
            "{what}: {:?} asked alone: {:?}, together: {together:?}",
            one.0,
            alone[0]
        );
        // A mate the whole ask leaves untried costs this one its trial.
        assert!(
            ran <= batch || alone[0] != *together,
            "{what}: alone {ran}, together {batch}"
        );
        if alone[0] == *together {
            most = most.max(ran);
        }
        for row in &one.1 {
            *sites.entry(format!("{:?}", row.site)).or_default() += 1;
        }
    }
    let live = doc.ids().len() as u64;
    Read {
        sites,
        alone: most,
        live,
    }
}

fn holds(read: &Read, site: DecisionSite) -> bool {
    read.sites.contains_key(&format!("{site:?}"))
}

/// A unit block with one upright edge filleted, then a pocket cut in its
/// top: a body every cell of which came in through three features or more.
fn worked(doc: ProfileDoc, at: usize) -> (ProfileDoc, RecipeNodeId) {
    let (doc, base) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    // Each side's two rims, then the upright edge at its start.
    let upright = fixture::prism_edges(&doc, base, 4).swap_remove(3 * at + 2);
    let (doc, round) = insert(
        doc,
        Node::Fillet {
            radius: len(0.05),
            selection: Operand::select(base, vec![upright]),
        },
    );
    let (doc, tool) = block_on(doc, round, (0.3, 0.6), (0.3, 0.6), 0.5, 1.0);
    insert(
        doc,
        Node::Subtract {
            from: round.into(),
            tool: tool.into(),
        },
    )
}

/// `body` stood in the world `x` along.
fn stand(doc: ProfileDoc, body: RecipeNodeId, x: f64) -> (ProfileDoc, RecipeNodeId) {
    fixture::in_world(doc, body, &editor_core::test_support::shift([x, 0.0, 0.0]))
}

fn empty(id: &str) -> ProfileDoc {
    ProfileDoc::empty_derived(id, Tol::witness())
}

/// Two bodies of a fillet and a cut each, flush in the world, beside a
/// third far off: each at-rest row reads both chains and not the third's.
#[test]
fn cells_through_several_features() {
    let (doc, a) = worked(empty("door-review-features"), 0);
    let (doc, b) = worked(doc, 0);
    let (doc, c) = worked(doc, 1);
    let (doc, _) = stand(doc, a, 0.0);
    let (doc, _) = stand(doc, b, 1.0);
    let (doc, _) = stand(doc, c, 5.0);
    let read = agrees("features", &doc, &EvalOptions::default());
    assert!(holds(&read, DecisionSite::CensusAtRest));
    assert!(
        0 < read.alone && read.alone < read.live,
        "the third body is not read"
    );
}

/// A block mirrored across its side, the image across its top, and the
/// union of the source and both images' union: rows whose cells came in
/// through one mirror, two mirrors and none.
#[test]
fn mirrors_of_mirrors() {
    let (doc, src) = block(empty("door-review-mirrors"), (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, src) = {
        let (doc, tool) = block_on(doc, src, (0.4, 1.0), (0.3, 1.0), 0.5, 0.5);
        insert(
            doc,
            Node::Subtract {
                from: src.into(),
                tool: tool.into(),
            },
        )
    };
    let across = |doc: ProfileDoc, body: RecipeNodeId, origin, normal| {
        let plane = fixture::plane_on(&doc, body, origin, normal);
        insert(
            doc,
            Node::Mirror {
                body: body.into(),
                plane,
            },
        )
    };
    let (doc, once) = across(doc, src, [0.0, 0.5, 0.5], [-1.0, 0.0, 0.0]);
    let (doc, half) = fixture::union_over(doc, &[src, once]);
    let (doc, twice) = across(doc, half, [0.0, 0.5, 0.0], [0.0, 0.0, -1.0]);
    let (doc, whole) = fixture::union_over(doc, &[half, twice]);
    let (doc, back) = across(doc, twice, [0.0, 0.5, 0.0], [0.0, 0.0, 1.0]);
    let (doc, _) = stand(doc, whole, 0.0);
    let (doc, _) = stand(doc, back, 7.0);
    let read = agrees("mirrors", &doc, &EvalOptions::default());
    assert!(read.alone < read.live);
}

/// A `⊔` of three blocks, two of them stacked and the third clear, and the
/// union of the two: one pair of members asks, the third is read by the
/// `⊔`'s own ask alone.
#[test]
fn an_assembly_one_pair_of_which_asks() {
    let (doc, a) = block(empty("door-review-assembly"), (0.0, 2.0), (0.0, 2.0), 1.0);
    let (doc, b) = block_on(doc, a, (0.5, 1.5), (0.5, 1.5), 1.0, 1.0);
    let (doc, clear) = block_on(doc, a, (9.0, 10.0), (0.0, 1.0), 0.0, 1.0);
    let (doc, asm) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![a.into(), b.into(), clear.into()]),
        },
    );
    let (doc, _) = stand(doc, asm, 0.0);
    let read = agrees("assembly", &doc, &EvalOptions::default());
    assert!(holds(&read, DecisionSite::CensusAtRest));
}

/// A row of four blocks at a pitch of their width, each stood in the
/// world, one more block flush with the last, and the family's union:
/// at-rest rows between members of one family, and between a member and a
/// body outside it.
#[test]
fn a_family_and_one_beside_it() {
    let (doc, body) = block(empty("door-review-family"), (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, _, row) = fixture::row(doc, body, ("k", 4), TargetAxis::X, 1.0);
    let (doc, joined) = fixture::union_of_families(doc, &[row]);
    let (doc, _) = fixture::place_each(doc, row);
    let (doc, far) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, _) = stand(doc, far, 4.0);
    let (doc, _) = stand(doc, joined, 20.0);
    let read = agrees("family", &doc, &EvalOptions::default());
    assert!(holds(&read, DecisionSite::CensusAtRest));
}

/// An instance of `part` stood in the world `x` along, by its six values.
fn instance(doc: ProfileDoc, part: editor_core::DocRef, x: f64) -> (ProfileDoc, RecipeNodeId) {
    let spins = [TargetAxis::X, TargetAxis::Y, TargetAxis::Z]
        .map(|axis| (Coord::Spin(Some(axis)), fixture::ang(0.0)));
    let slides = [
        (TargetAxis::X, x),
        (TargetAxis::Y, 0.0),
        (TargetAxis::Z, 0.0),
    ]
    .map(|(axis, by)| (Coord::slide(axis), len(by)));
    let placed = editor_core::Placed {
        mates: Vec::new(),
        values: spins.into_iter().chain(slides).collect(),
    };
    insert(
        doc,
        Node::instantiate_part(part, Operand::Var(VarId::WORLD), placed.bundle()),
    )
}

/// Two instances of one part flush with each other and with a body of this
/// document, beside an instance of another part no row reads.
#[test]
fn copies_of_parts() {
    let mut store = fixture::resolver::PartStore::new();
    let (part, _) = store.insert_part(
        block(empty("door-review-part"), (0.0, 1.0), (0.0, 1.0), 1.0),
        Tol::witness(),
    );
    let (other, _) = store.insert_part(worked(empty("door-review-other"), 0), Tol::witness());
    let opts = fixture::resolver::with_resolver(store);
    let (doc, _) = instance(empty("door-review-host"), part, 0.0);
    let (doc, _) = instance(doc, part, 1.0);
    let (doc, _) = instance(doc, other, 9.0);
    let (doc, own) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, _) = stand(doc, own, 2.0);
    let doc = fixture::assemble_world_copies(doc);
    let read = agrees("parts", &doc, &opts);
    assert!(holds(&read, DecisionSite::CensusAtRest));
}

/// **A part's file written over since leaves the check's findings as the
/// picture has them.** Two copies of a part flush in the world; the part's
/// file is then written over, so the store no longer holds the pin, and the
/// document is evaluated again on the first run, which keeps the part. The
/// check says of the second run what it said of the first.
///
/// Red where the door resolves the parts from the store: it finds none, and
/// answers that the copies did not build.
#[test]
fn a_parts_file_written_over_leaves_the_findings() {
    let mut store = fixture::resolver::PartStore::new();
    let id = "door-review-moved";
    let (part, _) = store.insert_part(
        block(empty(id), (0.0, 1.0), (0.0, 1.0), 1.0),
        Tol::witness(),
    );
    let before = fixture::resolver::with_resolver(store.clone());
    store.insert_part(
        block(empty(id), (0.0, 1.0), (0.0, 1.0), 2.0),
        Tol::witness(),
    );
    let after = fixture::resolver::with_resolver(store);
    let (doc, _) = instance(empty("door-review-moved-host"), part, 0.0);
    let (doc, _) = instance(doc, part, 1.0);
    let doc = fixture::assemble_world_copies(doc);
    let run = |opts: &EvalOptions, prior: Option<&Evaluation<f64>>| {
        editor_core::test_support::evaluate::<f64>(
            &doc,
            prior,
            &editor_core::CancelToken::new(),
            opts,
            Tol::witness(),
        )
    };
    let landed = run(&before, None);
    let again = run(&after, Some(&landed));
    let said = |ev: &Evaluation<f64>| {
        assert_eq!(crate::corpus::failures(ev), Vec::<String>::new());
        editor_core::run_checks(
            &doc,
            ev,
            &editor_core::ChecksConfig::default(),
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .expect("the checks run")
        .findings
    };
    let (first, second) = (said(&landed), said(&again));
    assert!(!first.is_empty(), "the flush pair is a finding");
    assert_eq!(second, first, "the picture is the same");
}

/// **A landing asks no row its own budget kept it from**: with a ring past
/// the member budget before the blocks, the run stops at the ring,
/// nothing after it runs, and there is no evaluation to land. So a landing's door, held to the
/// landing's budget, is never asked beside a ring that would exhaust it
/// before a row's own nodes.
#[test]
fn a_ring_past_the_budget_leaves_no_row_to_ask() {
    let (doc, far) = block(empty("door-review-budget"), (4.0, 5.0), (-0.5, 0.5), 1.0);
    let (doc, k, _) = fixture::ring(doc, far, ("k", 2), TargetAxis::Z);
    let (doc, a) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, b) = block_on(doc, a, (0.0, 1.0), (0.0, 1.0), 1.0, 1.0);
    let (doc, _) = fixture::union_over(doc, &[a, b]);
    let (doc, _) = stand(doc, a, 0.0);
    let (doc, _) = stand(doc, b, 1.0);
    let ev = fixture::run(&doc, &EvalOptions::default());
    assert!(!every_row(&doc, &ev).is_empty(), "small, it asks");
    let doc = fixture::recount(doc, k, editor_core::Formula::count(i64::from(u32::MAX)));
    let run = editor_core::test_support::evaluate_to_a_stop::<f64>(
        &doc,
        None,
        &editor_core::CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    assert!(matches!(
        run.halted(),
        Some(editor_core::Halted::Exhausted { .. })
    ));
    let owed = |id| run.owed(id) == Some(editor_core::Owed::Stopped);
    assert!(owed(a) && owed(b), "nothing after the ring ran");
}
