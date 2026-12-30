//! INTENT stage 3 D′3 acceptance — `⊔` is an operator, the product is
//! a slot, a placement copies one source and a reader of one piece of a
//! copy holds a pick (`docs/INTENT-STAGE3-SPEC.md` §5′.3, tests 19, 25
//! and 26).
//!
//! A copy carries its source's names as they are, and an operator keys
//! each operand's names by its read, so no name spells a placement. The
//! census runs at each `⊔`, between its operands, whether or not the
//! product slot reads it, and its verdict is kept on the `⊔`'s value: a
//! copy carries it, and an outer `⊔` or a host reading the copy as one
//! arrival decides nothing inside it. A body of several parts is an
//! ordinary operand: an operator reading one keeps the meetings inside
//! it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::fixture;
use editor_core::names::{EntityKey, EntityRef, Entry, Qualifier};
use editor_core::{
    Bodies, BodyRead, DocEdit, DocumentId, EditError, EntityKind, EvalOptions, Evaluation, NameRef,
    Node, Operand, ProfileDoc, RecipeNodeId, RoleSeg, RunLine, Sense, SplitHalf, StableName,
    ValuePayload, VarId, apply,
};
use fixture::{desc, len, on_frame, run, square};
use geom_core::Tol;

/// A block of half-width `half` centred at `(x, y)`, from `0` to
/// `height`, a construction in a space of its own.
fn block(doc: ProfileDoc, [x, y]: [f64; 2], half: f64, height: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(x, y, half)],
    );
    put(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(height),
            slide: editor_core::straight(),
        },
    )
}

/// A block brought into `of`'s space, raised to stand on `z`.
fn beside(
    doc: ProfileDoc,
    of: RecipeNodeId,
    [x, y, z]: [f64; 3],
    half: f64,
    height: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, body) = block(doc, [x, y], half, height);
    fixture::slid(doc, of, body, [0.0, 0.0, z])
}

/// A section, and its extent along z.
type Prism = (Vec<(f64, f64)>, [f64; 2]);

/// The section of a box of these extents along x and y.
fn oblong([x0, x1]: [f64; 2], [y0, y1]: [f64; 2]) -> Vec<(f64, f64)> {
    vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}

/// A prism on `section` from one z to the other, in `of`'s space.
fn laid_out(
    doc: ProfileDoc,
    of: RecipeNodeId,
    section: Vec<(f64, f64)>,
    [z0, z1]: [f64; 2],
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![section],
    );
    let (doc, body) = put(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(z1 - z0),
            slide: editor_core::straight(),
        },
    );
    fixture::slid(doc, of, body, [0.0, 0.0, z0])
}

/// Inserts `node` as written: the fixture's `insert` makes a world
/// placement join the product, and these rows say what the product is.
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

fn spelled(reads: &[RecipeNodeId]) -> Bodies<editor_core::Formula> {
    Bodies::spelled(reads.iter().map(|&r| r.into()).collect())
}

fn set_product(doc: &ProfileDoc, product: Option<Operand>) -> ProfileDoc {
    apply(doc, &DocEdit::SetProduct { product }, Tol::witness())
        .expect("the slot takes a body in the world")
        .doc
}

fn body_of(ev: &Evaluation<f64>, node: RecipeNodeId) -> topo::Body<f64> {
    match ev.value(node).map(|v| &v.payload) {
        Some(ValuePayload::Body(b)) => fixture::in_space(b),
        Some(ValuePayload::Boolean(editor_core::BooleanValue::Body { body, .. })) => {
            fixture::in_space(body)
        }
        other => panic!(
            "{node:?} reads one body, not {other:?}: {:?}",
            ev.stand(node)
        ),
    }
}

fn bounds(body: &topo::Body<f64>) -> ([f64; 3], [f64; 3]) {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for (_, p) in body.points() {
        for (k, c) in p.to_array().into_iter().enumerate() {
            lo[k] = lo[k].min(c);
            hi[k] = hi[k].max(c);
        }
    }
    (lo, hi)
}

fn solids(body: &topo::Body<f64>) -> usize {
    body.solids().count()
}

fn near(a: ([f64; 3], [f64; 3]), b: ([f64; 3], [f64; 3])) -> bool {
    a.0.iter()
        .chain(&a.1)
        .zip(b.0.iter().chain(&b.1))
        .all(|(x, y)| (x - y).abs() < 1e-12)
}

fn doc(label: &str) -> ProfileDoc {
    ProfileDoc::empty(DocumentId::derive(label), Tol::witness())
}

/// A copy of `node`'s value standing in the world.
fn in_world(
    doc: ProfileDoc,
    node: impl Into<BodyRead<editor_core::Formula>>,
) -> (ProfileDoc, RecipeNodeId) {
    put(doc, fixture::stood(node))
}

/// The `⊔` of `members`, inserted as written.
fn assembled(doc: ProfileDoc, members: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
    put(
        doc,
        Node::Assemble {
            members: spelled(members),
        },
    )
}

/// **The verdict the census at `node`'s door kept** on its value
/// (`editor_core::product::Census`).
fn kept<'e>(
    doc: &ProfileDoc,
    ev: &'e Evaluation<f64>,
    node: RecipeNodeId,
) -> &'e editor_core::Product<f64> {
    ev.value(node)
        .and_then(|value| value.carry.census.as_ref())
        .expect("the door keeps its census")
        .verdict(doc, Tol::witness())
        .expect("the census runs")
}

/// The `unproven-coincidence` findings the checks report.
fn unproven(doc: &ProfileDoc, ev: &Evaluation<f64>) -> usize {
    editor_core::run_checks(
        doc,
        ev,
        &editor_core::ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the checks run")
    .findings
    .iter()
    .filter(|f| f.check == editor_core::CheckId::UnprovenCoincidence)
    .count()
}

// ---- Test 19: picks ----

/// **Two placements of one body into one space, unioned, name each
/// operand by its read.** The union's names carried from an operand are
/// `From { read }` of that copy's read, and what each wraps is the
/// block's own name: a copy carries its source's names verbatim, so no
/// name spells the placement.
///
/// *Breaks if* a name spells the placement.
#[test]
fn two_copies_unioned_name_each_operand_by_its_read() {
    let doc = doc("dprime3-two-copies");
    let (doc, a) = block(doc, [0.0; 2], 0.5, 1.0);
    let (doc, near) = fixture::stood_in(doc, a, a);
    let (doc, far) = fixture::slid(doc, a, a, [0.5, 0.0, 0.0]);
    let (doc, union) = put(
        doc,
        Node::Union {
            members: spelled(&[near, far]),
        },
    );
    let ev = run(&doc, &EvalOptions::default());
    let reads = [doc.output(near, 0).unwrap(), doc.output(far, 0).unwrap()];
    let table = ev
        .table(doc.output(union, 0).unwrap())
        .expect("the union's table");
    let mut seen = std::collections::BTreeSet::new();
    for (name, _) in table.iter() {
        let Some(RoleSeg::From { read, of }) = name.path.first() else {
            continue;
        };
        assert!(reads.contains(read), "keyed by a member's read: {name:?}");
        assert_eq!(of.node, a, "a copy carries the block's names: {name:?}");
        seen.insert(*read);
    }
    assert_eq!(seen.len(), 2, "both copies' names reach the union");
}

/// **A pick of one piece of a copy of `bolt ⊔ plate` reads the bolt's
/// copy**; picking it twice gives two variables; a pick through a `∪`
/// refuses at the door.
///
/// *Breaks if* a reader reads one piece of a copy without a pick.
#[test]
fn a_pick_reads_one_piece_and_two_picks_are_two_variables() {
    let doc = doc("dprime3-pick");
    let (doc, bolt) = block(doc, [0.0; 2], 0.2, 1.0);
    let (doc, plate) = beside(doc, bolt, [2.0, 0.0, 0.0], 0.5, 0.2);
    let (doc, seat) = put(
        doc,
        Node::Assemble {
            members: spelled(&[bolt, plate]),
        },
    );
    let (doc, place) = put(doc, fixture::stood(seat));
    let bolt_var = doc.output(bolt, 0).unwrap();
    let pick = || BodyRead::plain(Operand::pick(Operand::Node(place), vec![bolt_var]));
    let (doc, first) = put(doc, fixture::stood(pick()));
    let (doc, second) = put(doc, fixture::stood(pick()));
    // Each placement reads its pick through a source of its own.
    let source = |at: RecipeNodeId| match doc.node(at) {
        Some(Node::Place { source, .. }) => doc.through_sources(source.read).read,
        other => panic!("a placement, not {other:?}"),
    };
    let (one, two) = (source(first), source(second));
    assert_ne!(one, two, "a pick authored twice is two variables");
    for var in [one, two] {
        let pick = doc.pick(var).expect("the source is a pick");
        assert_eq!(pick.of, vec![bolt_var], "the pick's path is the bolt");
    }
    let ev = run(&doc, &EvalOptions::default());
    for at in [first, second] {
        assert!(
            near(
                bounds(&body_of(&ev, at)),
                ([-0.2, -0.2, 0.0], [0.2, 0.2, 1.0])
            ),
            "the pick reads the bolt's copy alone"
        );
    }
    let (doc, fused) = put(
        doc,
        Node::Union {
            members: spelled(&[bolt, plate]),
        },
    );
    let (doc, through) = put(doc, fixture::stood(fused));
    let refused = fixture::insert_refused(
        &doc,
        fixture::stood(BodyRead::plain(Operand::pick(
            Operand::Node(through),
            vec![bolt_var],
        ))),
    );
    assert!(
        matches!(refused, EditError::PickPath { .. }),
        "a pick through a union refuses: {refused:?}"
    );
}

// ---- Test 25: each operator decides its operands' meetings ----

/// **`A ⊔ A` is a finding**: the census at the `⊔` reads two pieces in
/// one place, and the at-rest check reports it.
#[test]
fn one_body_assembled_twice_is_an_interference_finding() {
    let doc = doc("dprime3-twice");
    let (doc, a) = block(doc, [0.0; 2], 0.5, 1.0);
    let (doc, copy) = in_world(doc, a);
    let (doc, twice) = assembled(doc, &[copy, copy]);
    let doc = set_product(&doc, Some(Operand::Node(twice)));
    let ev = run(&doc, &EvalOptions::default());
    let product = editor_core::product_recorded(&doc, &ev, Tol::witness()).expect("it gathers");
    assert!(
        !product.census.is_empty(),
        "the census reads the two pieces meeting"
    );
    let (_, findings) = outcome(&doc, &ev);
    assert!(findings > 0, "the census's findings travel to the check");
}

/// **`A ∪ A` is `A`.**
#[test]
fn one_body_unioned_twice_is_that_body() {
    let doc = doc("dprime3-union-twice");
    let (doc, a) = block(doc, [0.0; 2], 0.5, 1.0);
    let (doc, twice) = put(
        doc,
        Node::Union {
            members: spelled(&[a, a]),
        },
    );
    let ev = run(&doc, &EvalOptions::default());
    let body = body_of(&ev, twice);
    assert_eq!(solids(&body), 1);
    assert!(near(bounds(&body), ([-0.5, -0.5, 0.0], [0.5, 0.5, 1.0])));
}

/// **`(p ⊔ q) − t` keeps two pieces**: a `⊔`'s result is an ordinary
/// operand, and a tool through both pieces cuts each.
#[test]
fn a_cut_through_an_assemble_keeps_its_pieces() {
    let doc = doc("dprime3-cut");
    let (doc, p) = block(doc, [0.0; 2], 0.5, 1.0);
    let (doc, q) = beside(doc, p, [2.0, 0.0, 0.0], 0.5, 1.0);
    let (doc, both) = put(
        doc,
        Node::Assemble {
            members: spelled(&[p, q]),
        },
    );
    let (doc, t) = beside(doc, p, [1.0, 0.0, 0.5], 2.0, 1.0);
    let (doc, cut) = put(
        doc,
        Node::Subtract {
            from: both.into(),
            tool: t.into(),
        },
    );
    let ev = run(&doc, &EvalOptions::default());
    let body = body_of(&ev, cut);
    assert_eq!(solids(&body), 2, "both pieces survive the cut");
    assert!(
        near(bounds(&body), ([-0.5, -0.5, 0.0], [2.5, 0.5, 0.5])),
        "{:?}",
        bounds(&body)
    );
}

/// **`h1 ⊔ h2` of a split's halves records the cut, and `h1 ∪ h2`
/// glues it.** The halves rest on the one tool plane, so the census at
/// the `⊔` records the meeting and the coincidence door proves it: no
/// `unproven-coincidence` finding. The union of the halves is the block
/// again.
#[test]
fn a_splits_halves_assembled_record_the_cut_and_unioned_glue_it() {
    let doc = doc("dprime3-halves");
    let (doc, a) = block(doc, [0.0; 2], 0.5, 1.0);
    // Split in the world, so the halves are the product's to read.
    let (doc, a) = in_world(doc, a);
    let tool = fixture::plane_on(&doc, a, [0.0, 0.0, 0.5], [0.0, 0.0, 1.0]);
    let (doc, split) = put(
        doc,
        Node::Split {
            target: a.into(),
            tool,
        },
    );
    let halves = Bodies::spelled(
        [SplitHalf::Above, SplitHalf::Below]
            .map(|h| BodyRead::plain(Operand::Var(doc.output(split, h.port()).unwrap())))
            .to_vec(),
    );
    let (doc, glued) = put(
        doc,
        Node::Union {
            members: halves.clone(),
        },
    );
    let (doc, assembled) = put(doc, Node::Assemble { members: halves });
    let doc = set_product(&doc, Some(Operand::Node(assembled)));
    let ev = run(&doc, &EvalOptions::default());
    let body = body_of(&ev, glued);
    assert_eq!(solids(&body), 1, "the union glues the cut");
    assert!(near(bounds(&body), ([-0.5, -0.5, 0.0], [0.5, 0.5, 1.0])));
    let product = editor_core::product_recorded(&doc, &ev, Tol::witness()).expect("it gathers");
    assert!(
        product.census.is_empty(),
        "the census leaves nothing: {:?}",
        product.census
    );
    assert!(
        !product.coincidences.is_empty() && !product.contacts().is_empty(),
        "the meeting is recorded: rows and the record citing them"
    );
    crate::fixture::could_look(&doc, &ev).expect("the halves assemble at rest");
    let report = editor_core::run_checks(
        &doc,
        &ev,
        &editor_core::ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the checks run");
    assert_eq!(
        report
            .findings
            .iter()
            .map(|f| (f.check, f.subject.clone()))
            .collect::<Vec<_>>(),
        [(
            editor_core::CheckId::Unused,
            editor_core::FindingSubject::Node(glued)
        )],
        "the cut is proved, and the union beside the product is used by nothing: {report}"
    );
}

/// A bolt standing on a plate, `bolt ⊔ plate`: two pieces that meet
/// over the bolt's foot.
fn seat(label: &str) -> (ProfileDoc, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    let doc = doc(label);
    let (doc, plate) = block(doc, [0.0; 2], 1.0, 0.2);
    let (doc, bolt) = beside(doc, plate, [0.0, 0.0, 0.2], 0.2, 1.0);
    let (doc, seat) = put(
        doc,
        Node::Assemble {
            members: spelled(&[bolt, plate]),
        },
    );
    (doc, seat, bolt, plate)
}

/// The reads `node`'s value holds pieces by, in order.
fn piece_reads(ev: &Evaluation<f64>, node: RecipeNodeId) -> Vec<VarId> {
    ev.value(node)
        .and_then(|v| v.carry.pieces.as_ref())
        .map(|p| p.pieces.iter().map(|piece| piece.read).collect())
        .unwrap_or_default()
}

/// The boolean refusal `node` failed with, by its kind.
fn refused(ev: &Evaluation<f64>, node: RecipeNodeId) -> Option<topo::BooleanErrorKind> {
    match ev.node_error(node).map(|e| &e.kind) {
        Some(editor_core::NodeErrorKind::Boolean { error: e, .. }) => Some(e.kind()),
        _ => None,
    }
}

/// **A cut through a seat cuts each piece and keeps both**: a pin down
/// through the bolt and the plate, through the face they meet over,
/// makes `(bolt − pin) ⊔ (plate − pin)`. Its pieces are keyed by the
/// reads the `⊔` read them through, and its names carry each piece's
/// names keyed by that read. A placement of the seat is cut the same
/// way where it stands.
///
/// *Breaks if* a cut re-decides the meeting inside the `⊔` it reads.
#[test]
fn a_cut_through_a_seat_cuts_each_piece_and_keeps_both() {
    let (doc, seat, bolt, plate) = seat("dprime3-seat-cut");
    let (doc, pin) = beside(doc, plate, [0.0, 0.0, -0.5], 0.1, 2.0);
    let (doc, cut) = put(
        doc,
        Node::Subtract {
            from: seat.into(),
            tool: pin.into(),
        },
    );
    let (doc, placed) = in_world(doc, seat);
    let (doc, pin_placed) = in_world(doc, pin);
    let (doc, cut_placed) = put(
        doc,
        Node::Subtract {
            from: placed.into(),
            tool: pin_placed.into(),
        },
    );
    let ev = run(&doc, &EvalOptions::default());
    let reads = [bolt, plate].map(|n| doc.output(n, 0).unwrap());
    for node in [cut, cut_placed] {
        let body = body_of(&ev, node);
        assert_eq!(solids(&body), 2, "the bolt and the plate, each holed");
        assert!(
            near(bounds(&body), ([-1.0, -1.0, 0.0], [1.0, 1.0, 1.2])),
            "{:?}",
            bounds(&body)
        );
        assert_eq!(piece_reads(&ev, node), reads, "keyed by the `⊔`'s reads");
        let table = ev
            .table(doc.output(node, 0).unwrap())
            .expect("the cut is named");
        for read in reads {
            assert!(
                table.iter().any(|(name, _)| matches!(
                    name.path.as_slice(),
                    [RoleSeg::From { read: r, .. }] if *r == read
                )),
                "a name keyed by {read:?}"
            );
        }
    }
}

/// **A cut that empties a piece drops it, and one that empties every
/// piece is the empty result**: `(p ⊔ q) − t` with `t` swallowing `q`
/// keeps `p` alone, and with `t` swallowing both keeps nothing.
#[test]
fn a_cut_drops_the_pieces_it_empties() {
    let doc = doc("dprime3-cut-empties");
    let (doc, p) = block(doc, [0.0; 2], 0.5, 1.0);
    let (doc, q) = beside(doc, p, [2.0, 0.0, 0.0], 0.5, 1.0);
    let (doc, both) = put(
        doc,
        Node::Assemble {
            members: spelled(&[p, q]),
        },
    );
    let (doc, over_q) = beside(doc, p, [2.0, 0.0, -1.0], 1.0, 3.0);
    let (doc, over_all) = beside(doc, p, [1.0, 0.0, -1.0], 3.0, 3.0);
    let (doc, one) = put(
        doc,
        Node::Subtract {
            from: both.into(),
            tool: over_q.into(),
        },
    );
    let (doc, none) = put(
        doc,
        Node::Subtract {
            from: both.into(),
            tool: over_all.into(),
        },
    );
    let ev = run(&doc, &EvalOptions::default());
    assert_eq!(solids(&body_of(&ev, one)), 1);
    assert_eq!(piece_reads(&ev, one), [doc.output(p, 0).unwrap()]);
    assert!(
        matches!(
            ev.value(none).map(|v| &v.payload),
            Some(ValuePayload::Boolean(editor_core::BooleanValue::Empty))
        ),
        "{:?}",
        ev.stand(none)
    );
}

/// **`∩` distributes over `⊔` on either side**: `(bolt ⊔ plate) ∩ t`
/// and `t ∩ (bolt ⊔ plate)`, `t` a post standing through the bolt's
/// foot, keep the part of each piece inside `t`, two pieces.
#[test]
fn a_meet_with_a_seat_meets_each_piece() {
    let (doc, seat, bolt, plate) = seat("dprime3-seat-meet");
    let (doc, t) = beside(doc, plate, [0.0, 0.0, 0.1], 0.1, 0.3);
    let (doc, after) = put(
        doc,
        Node::Intersect {
            members: spelled(&[seat, t]),
        },
    );
    let (doc, before) = put(
        doc,
        Node::Intersect {
            members: spelled(&[t, seat]),
        },
    );
    let ev = run(&doc, &EvalOptions::default());
    let reads = [bolt, plate].map(|n| doc.output(n, 0).unwrap());
    for node in [after, before] {
        let body = body_of(&ev, node);
        assert_eq!(solids(&body), 2, "{:?}", ev.stand(node));
        assert!(
            near(bounds(&body), ([-0.1, -0.1, 0.1], [0.1, 0.1, 0.4])),
            "{:?}",
            bounds(&body)
        );
        assert_eq!(piece_reads(&ev, node), reads);
    }
}

/// **A `⊔` read as a cut's tool is its material**: `t − (bolt ⊔ plate)`
/// is `t` less both pieces, the kernel fusing them on the seat's record
/// before it cuts (`crates/topo/README.md`, `[topo.cut-material]`).
/// A post standing through the bolt's foot is the typed empty result. A
/// cap over the whole foot keeps one solid above the plate, its floor a
/// piece of the plate's top and its hole the bolt's four sides, each
/// named through the read the `⊔` took its piece in by, and the foot's
/// outline four seams between the floor and the walls, where the fuse
/// joined the two pieces.
///
/// *Breaks if* the cut refuses at the seat, names a face of the fused
/// tool that is no piece's, or names a fused seam as an edge of one
/// piece.
#[test]
fn a_seat_as_a_cuts_tool_is_read_as_its_material() {
    let (doc, seat, bolt, plate) = seat("dprime3-seat-tool");
    let (doc, t) = beside(doc, plate, [0.0, 0.0, 0.1], 0.1, 0.3);
    let (doc, cap) = beside(doc, plate, [0.0, 0.0, 0.1], 0.5, 0.3);
    let (doc, cut) = put(
        doc,
        Node::Subtract {
            from: t.into(),
            tool: seat.into(),
        },
    );
    let (doc, capped) = put(
        doc,
        Node::Subtract {
            from: cap.into(),
            tool: seat.into(),
        },
    );
    let ev = run(&doc, &EvalOptions::default());
    assert!(
        matches!(
            ev.value(cut).map(|v| &v.payload),
            Some(ValuePayload::Boolean(editor_core::BooleanValue::Empty))
        ),
        "the post inside the seat's material is cut away: {:?}",
        ev.stand(cut)
    );
    let body = body_of(&ev, capped);
    assert_eq!(solids(&body), 1, "{:?}", ev.stand(capped));
    assert!(
        near(bounds(&body), ([-0.5, -0.5, 0.2], [0.5, 0.5, 0.4])),
        "{:?}",
        bounds(&body)
    );
    let table = ev
        .table(doc.output(capped, 0).unwrap())
        .expect("the cut is named");
    // Each face of the cut named as a face of `piece`, as the seat names
    // that piece's faces: its own path there.
    let seat_read = doc.output(seat, 0).unwrap();
    let of_piece = |piece: RecipeNodeId| {
        let read = doc.output(piece, 0).unwrap();
        table
            .iter()
            .filter(|(name, _)| name.kind == editor_core::EntityKind::Face)
            .filter_map(move |(name, _)| match name.path.as_slice() {
                [RoleSeg::From { read: s, of }] if *s == seat_read => match of.path.as_slice() {
                    [RoleSeg::From { read: r, of }] if *r == read => Some(of.path.clone()),
                    _ => None,
                },
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert!(
        of_piece(plate)
            .iter()
            .any(|path| matches!(path.as_slice(), [RoleSeg::Cap(editor_core::CapEnd::End)])),
        "the floor is the plate's top, named through the seat: {:?}",
        of_piece(plate)
    );
    assert_eq!(
        of_piece(bolt).len(),
        4,
        "the hole's four walls are the bolt's sides, named through the seat: {:?}",
        of_piece(bolt)
    );
    // The piece a face name of the cut names through the seat.
    let piece_of = |name: &editor_core::StableName| match name.path.as_slice() {
        [RoleSeg::From { read: s, of }] if *s == seat_read => match of.path.as_slice() {
            [RoleSeg::From { read: r, .. }] => Some(*r),
            _ => None,
        },
        _ => None,
    };
    // Where the fuse joined the bolt to the plate: the seams between the
    // floor and the walls, both the tool's faces.
    let [plate_read, bolt_read] = [plate, bolt].map(|n| doc.output(n, 0).unwrap());
    let fused_seams = table
        .iter()
        .filter(|(name, _)| {
            matches!(name.path.as_slice(), [RoleSeg::Seam { a, b }]
                if [a.name(), b.name()].map(piece_of) == [Some(plate_read), Some(bolt_read)]
                    || [a.name(), b.name()].map(piece_of) == [Some(bolt_read), Some(plate_read)])
        })
        .count();
    assert_eq!(
        fused_seams, 4,
        "the foot's outline is four seams between the plate's top and the bolt's sides"
    );
}

/// **A cut by `parts` put together as an `Assemble`**, in one document:
/// the assembly, its cut from `from`, the union of the same parts, which is
/// the same material, and `from` cut by that.
struct Fused {
    doc: ProfileDoc,
    parts: Vec<RecipeNodeId>,
    from: RecipeNodeId,
    seat: RecipeNodeId,
    union: RecipeNodeId,
    cut: RecipeNodeId,
    by_union: RecipeNodeId,
}

impl Fused {
    /// `parts` and `from`, each `(centre and bottom, half-width, height)`,
    /// on a plate 2 × 2 × 0.2, the last of the assembly's parts.
    fn of(label: &str, parts: &[([f64; 3], f64, f64)], from: ([f64; 3], f64, f64)) -> Self {
        let (doc, plate) = block(doc(label), [0.0; 2], 1.0, 0.2);
        let (doc, from) = beside(doc, plate, from.0, from.1, from.2);
        Self::cut(doc, plate, parts, from)
    }

    fn cut(
        mut doc: ProfileDoc,
        plate: RecipeNodeId,
        others: &[([f64; 3], f64, f64)],
        from: RecipeNodeId,
    ) -> Self {
        let mut parts = Vec::new();
        for &(at, half, height) in others {
            let part;
            (doc, part) = beside(doc, plate, at, half, height);
            parts.push(part);
        }
        parts.push(plate);
        Self::less(doc, parts, from)
    }

    /// `parts` and `from`, each by its extents along x, y and z.
    fn of_boxes(label: &str, parts: &[[[f64; 2]; 3]], from: [[f64; 2]; 3]) -> Self {
        let prism = |[x, y, z]: [[f64; 2]; 3]| (oblong(x, y), z);
        let parts = parts.iter().copied().map(prism).collect();
        Self::of_prisms(label, parts, prism(from))
    }

    /// `parts` cut from the union of the boxes `from`.
    fn from_boxes(label: &str, parts: &[[[f64; 2]; 3]], from: &[[[f64; 2]; 3]]) -> Self {
        let (mut doc, frame) = block(doc(label), [0.0; 2], 1.0, 1.0);
        let mut laid = Vec::new();
        for &[x, y, z] in parts.iter().chain(from) {
            let part;
            (doc, part) = laid_out(doc, frame, oblong(x, y), z);
            laid.push(part);
        }
        let from = laid.split_off(parts.len());
        let members = spelled(&from);
        let (doc, from) = put(doc, Node::Union { members });
        Self::less(doc, laid, from)
    }

    fn of_prisms(label: &str, parts: Vec<Prism>, from: Prism) -> Self {
        let (mut doc, frame) = block(doc(label), [0.0; 2], 1.0, 1.0);
        let mut laid = Vec::new();
        for (section, z) in parts.into_iter().chain([from]) {
            let part;
            (doc, part) = laid_out(doc, frame, section, z);
            laid.push(part);
        }
        let from = laid.pop().expect("the block is the last laid out");
        Self::less(doc, laid, from)
    }

    fn less(doc: ProfileDoc, parts: Vec<RecipeNodeId>, from: RecipeNodeId) -> Self {
        let subtract = |doc, tool: RecipeNodeId| {
            put(
                doc,
                Node::Subtract {
                    from: from.into(),
                    tool: tool.into(),
                },
            )
        };
        let (doc, seat) = assembled(doc, &parts);
        let (doc, union) = put(
            doc,
            Node::Union {
                members: spelled(&parts),
            },
        );
        let (doc, cut) = subtract(doc, seat);
        let (doc, by_union) = subtract(doc, union);
        Self {
            doc,
            parts,
            from,
            seat,
            union,
            cut,
            by_union,
        }
    }

    /// The document with the assembly's parts the other way round, every
    /// node keeping its id.
    fn turned(&self) -> ProfileDoc {
        self.ordered(self.parts.iter().rev().copied().collect())
    }

    fn ordered(&self, parts: Vec<RecipeNodeId>) -> ProfileDoc {
        fixture::step(
            self.doc.clone(),
            DocEdit::SetMembers {
                node: self.seat,
                members: spelled(&parts),
            },
        )
        .0
    }

    fn volume(ev: &Evaluation<f64>, node: RecipeNodeId) -> f64 {
        let body = crate::corpus::finished_of(ev, node);
        topo::test_support::pinned_volume("the cut", &body, Tol::witness()).volume
    }

    /// Each name of the cut and where the cells it names stand, checked to
    /// be the same with the parts the other way round, on the material of
    /// the cut by the union.
    fn names(&self, at: &str) -> BTreeMap<StableName, BTreeSet<String>> {
        let [names, turned] = [&self.doc, &self.turned()].map(|doc| {
            let ev = run(doc, &EvalOptions::default());
            let (got, want) = (
                Self::volume(&ev, self.cut),
                Self::volume(&ev, self.by_union),
            );
            assert!((got - want).abs() < 1e-9, "{at}: {got} against {want}");
            self.placed_names(&ev)
        });
        assert_eq!(names, turned, "{at}: the names follow the parts' order");
        names
    }

    /// Each name of the cut and where the cells it names stand.
    fn placed_names(&self, ev: &Evaluation<f64>) -> BTreeMap<StableName, BTreeSet<String>> {
        Self::placed(ev, self.cut)
    }

    /// Each name of `node` and where the cells it names stand.
    fn placed(ev: &Evaluation<f64>, node: RecipeNodeId) -> BTreeMap<StableName, BTreeSet<String>> {
        let body = body_of(ev, node);
        fixture::table(ev, node)
            .iter()
            .map(|(name, entry)| (name.clone(), corners(&body, entry)))
            .collect()
    }

    /// **How many vertices of the tool alone the cut holds**, of two kinds:
    /// the points that uniting the parts made, and the corners that several
    /// parts share. Each vertex that the cut by the parts' union takes from
    /// the union is checked to be the same in the cut by the parts, by the
    /// same lines, faces and senses, in every order of the parts.
    ///
    /// A vertex of the block with the tool is not compared: its name holds a
    /// face of the tool, which the union can hold in pieces.
    fn made_and_shared(&self, at: &str) -> [usize; 2] {
        let united = Self::placed(&run(&self.doc, &EvalOptions::default()), self.by_union);
        let of_union = |name: &StableName| match name.path.as_slice() {
            [RoleSeg::From { read, of }] if name.kind == EntityKind::Vertex => {
                (self.doc.output(self.union, 0) == Some(*read)).then(|| of.path.first().cloned())
            }
            _ => None,
        };
        let theirs: BTreeSet<&String> = (united.iter())
            .filter(|(name, _)| of_union(name).is_some())
            .flat_map(|(_, at)| at)
            .collect();
        let at_each = |node, names: &BTreeMap<StableName, BTreeSet<String>>| {
            let tool = self.doc.output(node, 0);
            let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for (name, at) in names.iter().filter(|(n, _)| n.kind == EntityKind::Vertex) {
                for p in at.iter().filter(|p| theirs.contains(p)) {
                    out.entry(p.clone()).or_default().push(said(name, tool));
                }
            }
            out.values_mut().for_each(|names| names.sort());
            out
        };
        let cut = at_each(self.seat, &self.one_table(at));
        assert_eq!(cut, at_each(self.union, &united), "{at}");
        let of_union = |made: fn(&RoleSeg) -> bool| {
            let first = united.keys().filter_map(of_union).flatten();
            first.filter(made).count()
        };
        [
            of_union(|seg| matches!(seg, RoleSeg::Crossing { .. } | RoleSeg::EdgeCrossing(_))),
            of_union(|seg| matches!(seg, RoleSeg::Merged(_))),
        ]
    }
}

/// `name` with every name that a cut's tool, `tool`, passed on said as the tool
/// says it: a cut by an assembly and one by the union of its parts say one
/// thing alike.
fn said(name: &StableName, tool: Option<VarId>) -> String {
    let set = |names: &[StableName]| {
        let mut each: Vec<String> = names.iter().map(|n| said(n, tool)).collect();
        each.sort();
        each.join(" + ")
    };
    let sense = |sense: &Sense| match sense {
        Sense::Through { entering } => {
            let mut each: Vec<String> = entering.iter().map(|n| said(n, tool)).collect();
            each.sort();
            format!("into {}", each.join(" + "))
        }
        touch => format!("{touch:?}"),
    };
    let seg = |seg: &RoleSeg| match seg {
        RoleSeg::From { read, of } if Some(*read) == tool => said(of, tool),
        RoleSeg::From { read, of } => format!("{read:?}.{}", said(of, tool)),
        RoleSeg::Merged(of) => format!("{{{}}}", set(of)),
        RoleSeg::Seam { a, b } => {
            let mut sides = [a, b].map(|side| said(side, tool));
            sides.sort();
            format!("seam({})", sides.join(" | "))
        }
        RoleSeg::Crossing {
            edge,
            face,
            sense: s,
        } => format!("{} x {} {}", said(edge, tool), said(face, tool), sense(s)),
        RoleSeg::EdgeCrossing(run) => {
            let line = |l: &RunLine| format!("{} {}", said(&l.line, tool), sense(&l.sense));
            let mut lines: Vec<String> = run.iter().map(line).collect();
            lines.sort();
            format!("[{}]", lines.join(" ; "))
        }
        RoleSeg::Fragment(Qualifier::Borders(walls)) => format!("<{}>", set(walls)),
        own => format!("{own:?}"),
    };
    let path: Vec<String> = name.path.iter().map(seg).collect();
    path.join("/")
}

/// The corners of the cells `entry` names, rounded.
fn corners(body: &topo::Body<f64>, entry: &Entry) -> BTreeSet<String> {
    let cells = match entry {
        Entry::Unique(cell) => std::slice::from_ref(cell),
        Entry::Tied(cells) => cells.as_slice(),
    };
    let of = |cell: &EntityRef| match cell.key {
        EntityKey::Vertex(v) => vec![v],
        EntityKey::Edge(e) => {
            let (a, b) = body.edge_vertices(e).unwrap();
            vec![a, b]
        }
        EntityKey::Face(f) => (body.vertices().map(|(v, _)| v))
            .filter(|&v| body.faces_of_vertex(v).unwrap().contains(&f))
            .collect(),
        _ => Vec::new(),
    };
    (cells.iter().flat_map(of))
        .map(|v| {
            let p = topo::readback::vertex_point(body, v).unwrap();
            let [x, y, z] = [p.x, p.y, p.z].map(|c| (c * 1e6).round() / 1e6 + 0.0);
            format!("({x} {y} {z})")
        })
        .collect()
}

/// The two faces of `name`'s seam, if it is one's line.
fn seam_of(name: &NameRef) -> Option<[&NameRef; 2]> {
    match name.name().path.as_slice() {
        [RoleSeg::Seam { a, b }] => Some([a, b]),
        _ => None,
    }
}

/// **A block cut by a bolt on its plate is named where its wall crosses
/// the outline of the bolt's foot.** The outline is a seam along which the
/// cut fused the two parts, an edge of neither. So where the block dips
/// into the plate the wall crosses two such seams, each cited by the
/// plate's top and the bolt's side that meet there, with the side whose
/// loop runs into the block: one way round at one, the other at the other.
/// Where the block's bottom lies on the plate's top, its own rim crosses
/// the bolt's sides.
///
/// *Breaks if* a crossing of a fused seam panics or refuses, is named as
/// the crossing of an edge of a part, or takes its name from the order of
/// the parts.
#[test]
fn a_block_cut_by_a_bolt_on_its_plate_names_the_foot_it_crosses() {
    for (bottom, crossed) in [(0.1, 2), (0.2, 0)] {
        let label = format!("dprime3-foot-{bottom}");
        let fused = Fused::of(
            &label,
            &[([0.0, 0.0, 0.2], 0.2, 0.5)],
            ([0.33, 0.0, bottom], 0.4, 0.3),
        );
        let names = fused.names(&label);
        let mut entering = BTreeSet::new();
        for (name, at) in &names {
            if let [RoleSeg::Crossing { edge, sense, .. }] = name.path.as_slice()
                && let Some(sides) = seam_of(edge)
            {
                let Sense::Through { entering: run_in } = sense else {
                    panic!("{label}: a wall crosses the seam: {sense:?}");
                };
                assert_eq!(run_in.len(), 1, "{label}: {run_in:?}");
                assert!(sides.contains(&&run_in[0]), "{label}: {run_in:?}");
                assert!(
                    at.iter()
                        .all(|p| ["(-0.07 -0.2 0.2)", "(-0.07 0.2 0.2)"].contains(&p.as_str())),
                    "{label}: {at:?}"
                );
                let plates_top = matches!(
                    run_in[0].name().path.as_slice(),
                    [RoleSeg::From { of, .. }] if matches!(
                        of.path.as_slice(),
                        [RoleSeg::From { of, .. }] if matches!(of.path.as_slice(), [RoleSeg::Cap(_)])
                    )
                );
                entering.insert(plates_top);
            }
        }
        assert_eq!(entering.len(), crossed, "{label}: {:?}", names.keys());
    }
}

/// **Three parts that touch each other two and two.** A bolt and a stop
/// beside it stand on the plate, and the block's wall crosses the foot of
/// the bolt on one side and of the bolt and the stop, one flush wall, on
/// the other.
///
/// *Breaks if* a seam beside a face merged of two parts is named by one of
/// them, or by the order of the parts.
#[test]
fn a_block_cut_by_three_parts_that_touch_is_named_in_every_order() {
    let fused = Fused::of(
        "dprime3-three",
        &[([0.0, 0.0, 0.2], 0.2, 0.5), ([0.5, 0.1, 0.2], 0.3, 0.3)],
        ([0.33, 0.0, 0.1], 0.4, 0.3),
    );
    let names = fused.names("three parts");
    let merged = names.keys().any(|name| {
        matches!(name.path.as_slice(), [RoleSeg::Seam { a, b }, ..]
            if [a, b].iter().any(|s| matches!(s.name().path.as_slice(), [RoleSeg::Merged(_)])))
    });
    assert!(
        merged,
        "a seam beside the two parts' flush wall: {:?}",
        names.keys()
    );
}

/// **A face merged of two parts and then divided is what is left of it.**
/// A bolt and a stop beside it share one bottom plane, so uniting the two
/// merges their bottoms under one of the keys. The plate then covers all
/// but the bolt's overhang, and the block is cut by that overhang alone.
///
/// *Breaks if* what is left is read as the part whose key it kept.
#[test]
fn a_cut_by_an_overhang_of_a_merged_face_names_the_part_it_is_of() {
    let fused = Fused::of(
        "dprime3-overhang",
        &[([-0.75, 0.0, 0.2], 0.15, 0.3), ([-1.1, 0.0, 0.2], 0.2, 0.5)],
        ([-1.15, 0.0, 0.1], 0.05, 0.3),
    );
    let bolt = fused.doc.output(fused.parts[1], 0).unwrap();
    let names = fused.names("the overhang");
    let floor = names.iter().find(|(name, at)| {
        name.kind == EntityKind::Face && at.len() == 4 && at.iter().all(|p| p.ends_with(" 0.2)"))
    });
    let read = floor.and_then(|(name, _)| match name.path.as_slice() {
        [RoleSeg::From { of, .. }] => match of.path.as_slice() {
            [RoleSeg::From { read, .. }] => Some(*read),
            _ => None,
        },
        _ => None,
    });
    assert_eq!(read, Some(bolt), "the bolt's bottom: {names:#?}");
}

/// **An edge of the block through the foot's outline.** The block is
/// turned so that its corner edge crosses the seam, which runs on into the
/// block: the vertex is the `EdgeCrossing` of the edge and the seam.
///
/// *Breaks if* the seam is left out of the run of lines that meet at the
/// point.
#[test]
fn an_edge_through_a_fused_seam_is_an_edge_crossing_of_both() {
    use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4, FRAC_PI_6};
    let band = fixture::band();
    let (doc, plate) = block(doc("dprime3-tilt"), [0.0; 2], 1.0, 0.2);
    let (doc, body) = block(doc, [0.15, 0.15], 0.15, 0.5);
    let down = 0.2 - 0.15 * FRAC_1_SQRT_2;
    let tilt =
        editor_core::rotate_then_translate([1.0, 0.0, 0.0], -FRAC_PI_4, [0.05, down, down], band);
    let spin = editor_core::rotate_then_translate([0.0, 0.0, 1.0], -FRAC_PI_6, [0.0; 3], band);
    let at = tilt.unwrap().compose(spin.unwrap()).unwrap();
    let (doc, from) = fixture::against(doc, plate, body, &at);
    let fused = Fused::cut(doc, plate, &[([0.0, 0.0, 0.2], 0.2, 0.5)], from);
    let names = fused.names("tilted");
    let runs: Vec<_> = (names.iter())
        .filter_map(|(name, at)| match name.path.as_slice() {
            [RoleSeg::EdgeCrossing(lines)] if lines.iter().any(|l| seam_of(&l.line).is_some()) => {
                Some((lines.len(), at.iter().cloned().collect::<Vec<_>>()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(runs, [(2, vec!["(0.05 0.2 0.2)".to_owned()])], "{names:#?}");
}

/// **A square bolt that overhangs its plate's edge.** Where the block holds
/// the point at which the bolt's bottom rim crosses the plate's top rim, the
/// cut names it for the two rims, as the parts' union does. Where it does
/// not, the plate's rim beyond the bolt is named by the plate's own edge.
///
/// *Breaks if* the point the fusing made panics or takes a name that says
/// nothing of its two rims, or a piece of the plate's edge with the bolt
/// between it and the edge's own key is lost.
#[test]
fn a_bolt_over_its_plates_edge_is_named_where_their_rims_cross() {
    let bolt = [([1.05, 0.0, 0.2], 0.2, 0.5)];
    let holds = Fused::of("dprime3-over", &bolt, ([1.0, 0.2, 0.1], 0.1, 0.3));
    assert_eq!(holds.made_and_shared("over the edge"), [1, 0]);
    for y in [-0.6, 0.6] {
        let beyond = Fused::of("dprime3-beyond", &bolt, ([1.0, y, 0.1], 0.1, 0.3));
        beyond.names("beyond the bolt");
    }
}

/// **A bar over the edges of what it lies on.** Its long bottom edges cross
/// a support's rim more than once, so uniting the parts splits each of them
/// again and again: a piece is split off a piece. A block that holds the
/// bar's whole length holds the points where its rims cross a support's too.
///
/// *Breaks if* a piece of a piece is given two parents, which panics: the
/// record of its split says the piece before it, and the tool's edge it is
/// read back to is another.
#[test]
fn a_bar_over_its_supports_edges_is_a_piece_of_a_piece() {
    let bar = [[-2.0, 2.0], [-0.2, 0.2], [0.2, 0.4]];
    let support = |x: [f64; 2]| [x, [-0.5, 0.5], [0.0, 0.2]];
    let one = [bar, support([-1.0, 1.0])];
    let three = [
        bar,
        support([-1.5, -1.0]),
        support([-0.25, 0.25]),
        support([1.0, 1.5]),
    ];
    for (label, parts, made) in [("one", &one[..], 4), ("three", &three[..], 12)] {
        let clear = [[1.6, 2.5], [-0.4, 0.4], [0.1, 0.3]];
        Fused::of_boxes("dprime3-bar", parts, clear).names(label);
        let wide = [[-3.0, 3.5], [-0.4, 0.4], [0.1, 0.3]];
        let wide = Fused::of_boxes("dprime3-bar-wide", parts, wide);
        assert_eq!(wide.made_and_shared(label), [made, 0], "{label}");
    }
}

/// **An edge that uniting two parts split, and uniting a third split again,
/// is on record as split from one edge.** A bar lies on two feet and a block is
/// cut by the three, whose bottom rims cross the feet's top ones inside it.
///
/// *Breaks if* the record gives such an edge a second parent.
#[test]
fn a_bar_on_two_feet_is_named_where_their_rims_cross() {
    let parts = [
        [[-1.5, -1.0], [-1.0, 1.0], [-0.1, 0.1]],
        [[1.0, 1.5], [-1.0, 1.0], [-0.1, 0.1]],
        [[-2.0, 2.0], [-0.2, 0.2], [0.1, 0.3]],
    ];
    let from = [[-3.0, 3.0], [-0.5, 0.5], [0.05, 0.4]];
    let cut = Fused::of_boxes("dprime3-feet", &parts, from);
    assert_eq!(cut.made_and_shared("two feet"), [8, 0]);
}

/// **A point that uniting a cut's tool made is named for what the tool's own
/// lines do there**, whatever of the block meets it, and as the union of the
/// parts names it. The parts are two bars that cross, one a little higher, so
/// that an edge of one runs into a side of the other; a bolt over its plate's
/// edge, whose rims cross where one lies on the other's face; two bars with
/// edges on one line, which a post's side takes from a point on; and three
/// boxes that share the corner of a pocket, each with one wall of it, where
/// no part's edge comes.
///
/// *Breaks if* the block's face, edge or corner is read into the name, a rim
/// that lies on a part's face is read as outside it, a part's edge that runs
/// on past the material's is left out, or a point of seams alone refuses.
#[test]
fn a_point_that_a_cuts_tool_made_is_named_for_the_tools_lines() {
    let bars = [
        [[-2.0, 2.0], [-0.5, 0.5], [0.0, 1.0]],
        [[-0.5, 0.5], [-2.0, 2.0], [0.25, 1.25]],
    ];
    let bolt = [
        [[-1.0, 1.0], [-1.0, 1.0], [0.0, 0.2]],
        [[0.8, 1.3], [-0.2, 0.2], [0.2, 0.7]],
    ];
    let pocket = [
        [[-1.0, 0.0], [-1.0, 1.0], [-1.0, 1.0]],
        [[-1.0, 1.0], [-1.0, 0.0], [-0.9, 0.9]],
        [[-0.9, 0.9], [-0.9, 0.9], [-1.0, 0.0]],
    ];
    let flush = [
        [[1.0, 3.0], [1.0, 4.0], [2.0, 4.0]],
        [[1.0, 2.0], [0.0, 3.0], [2.0, 3.0]],
        [[0.0, 1.0], [2.0, 3.0], [1.0, 3.0]],
    ];
    let wide = [[-1.5, 1.5], [-1.5, 1.5], [0.5, 2.5]];
    for (what, parts, from, made) in [
        ("crossed bars", &bars[..], wide, 4),
        // The bolt's bottom rim runs over the plate's edge at (1, 0.2, 0.2).
        (
            "inside the block",
            &bolt,
            [[0.9, 1.1], [0.1, 0.3], [0.1, 0.3]],
            1,
        ),
        (
            "on its face",
            &bolt,
            [[0.9, 1.0], [0.1, 0.3], [0.1, 0.3]],
            1,
        ),
        (
            "on its other face",
            &bolt,
            [[1.0, 1.1], [0.1, 0.3], [0.1, 0.3]],
            1,
        ),
        // The rest of the block runs on past the point along one rim.
        (
            "on its bottom",
            &bolt,
            [[0.9, 1.1], [0.1, 0.3], [0.2, 0.3]],
            0,
        ),
        ("on its top", &bolt, [[0.9, 1.1], [0.1, 0.3], [0.1, 0.2]], 0),
        (
            "on its edge",
            &bolt,
            [[0.9, 1.0], [0.2, 0.3], [0.1, 0.3]],
            1,
        ),
        // The two bars' bottom edges lie on one line, over different lengths,
        // and the post's side takes that line from (1, 2, 2) on: what is left
        // of it there is of the longer one.
        (
            "a line of two parts",
            &flush,
            [[0.5, 1.5], [1.5, 2.5], [1.5, 2.5]],
            1,
        ),
        (
            "a pocket of three",
            &pocket,
            [[-0.2, 0.2], [-0.2, 0.2], [-0.2, 0.2]],
            1,
        ),
    ] {
        let cut = Fused::of_boxes("dprime3-points", parts, from);
        assert_eq!(cut.made_and_shared(what), [made, 0], "{what}");
    }
    // The same two bars, and a post whose corner touches that line: it is of
    // both, and outside the post on each side, though the shorter bar's edge
    // starts past the end of what is left before the point.
    let part = |[x, y, z]: [[f64; 2]; 3]| (oblong(x, y), z);
    let post = vec![(1.0, 2.0), (2.0, 1.0), (3.0, 2.0), (2.0, 3.0)];
    let parts = vec![part(flush[0]), part(flush[1]), (post, [1.0, 3.0])];
    let from = part([[0.5, 1.5], [1.5, 2.5], [1.5, 2.5]]);
    let touch = Fused::of_prisms("dprime3-points", parts, from);
    assert_eq!(touch.made_and_shared("a touched line of two parts"), [1, 0]);
    // At a corner of the block the block's own vertex is there too, and the
    // cut has that one, under the block's name for it.
    let corner = [[1.0, 1.1], [0.2, 0.3], [0.2, 0.3]];
    let cut = Fused::of_boxes("dprime3-points", &bolt, corner);
    assert_eq!(cut.made_and_shared("at its corner"), [0, 0]);
    let there = |names: BTreeMap<StableName, BTreeSet<String>>| {
        let point = BTreeSet::from(["(1 0.2 0.2)".to_owned()]);
        let on = names.into_iter().filter(|(_, at)| *at == point);
        on.map(|(name, _)| name).collect::<Vec<_>>()
    };
    let own = Fused::placed(&run(&cut.doc, &EvalOptions::default()), cut.from);
    let own = there(own);
    assert_eq!(own.len(), 1);
    assert_eq!(there(cut.one_table("at its corner")), own);
}

/// **A point on an edge of a part that uniting the parts dropped refuses**,
/// in both orders. A round post and a round bar of one radius overlap, and
/// the edges between the halves of the post's wall touch the bar from outside.
/// The bar's end leaves the wall open, so the halves are one face and the edge
/// is gone, though the bar covers none of it. The bar moved across by 0.01
/// covers one of the two edges and leaves the other clear.
///
/// *Breaks if* an edge that the uniting dropped is read as one that a part
/// covers: the point is then named as a crossing.
#[test]
fn a_point_on_an_edge_that_uniting_a_cuts_tool_dropped_refuses() {
    let over = |across: f64| {
        let (mut doc, frame) = block(doc("dprime3-dropped"), [0.0; 2], 1.0, 1.0);
        let mut rods = Vec::new();
        for (at, [u, v], length) in [
            ([1.0, 1.5, 1.0], [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]], 2.0),
            (
                [0.5, 1.5 + across, 2.0],
                [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                4.0,
            ),
        ] {
            let mut section = desc(Vec::new());
            let circle = editor_core::LoopProgram::Circle {
                centre: [len(0.0), len(0.0)],
                radius: len(0.5),
            };
            section.loops.push(circle.into());
            let (d, profile) = put(doc, Node::Profile(section));
            let (profile, distance) = (profile.into(), len(length));
            let slide = editor_core::straight();
            let rod = Node::Extrude {
                profile,
                distance,
                slide,
            };
            let (d, rod) = put(d, rod);
            let placed;
            (doc, placed) = fixture::against(d, frame, rod, &fixture::axes_at(at, u, v));
            rods.push(placed);
        }
        let (doc, from) = laid_out(doc, frame, oblong([-0.5, 3.5], [0.0, 3.0]), [0.0, 2.8]);
        Fused::less(doc, rods, from)
    };
    let touch = over(0.0);
    for doc in [&touch.doc, &touch.turned()] {
        let ev = run(doc, &EvalOptions::default());
        let error = ev.node_error(touch.by_union);
        assert!(error.is_none(), "the way round builds: {error:?}");
        let said = ev
            .node_error(touch.cut)
            .expect("it refuses")
            .kind
            .to_string();
        assert!(said.contains("stands where parts"), "{said}");
    }
    let [made, _] = over(0.01).made_and_shared("moved across");
    assert_eq!(made, 5);
}

/// **A corner that several parts of a cut's tool share is the `Merged` of
/// them**, in every order of the parts.
///
/// *Breaks if* the cut names it by the key that uniting the parts kept, which
/// is of the part that came first.
#[test]
fn a_corner_that_parts_of_a_cuts_tool_share_is_of_all_of_them() {
    let two = [
        [[1.0, 4.0], [0.0, 3.0], [0.0, 3.0]],
        [[1.0, 3.0], [0.0, 4.0], [2.0, 3.0]],
    ];
    let three = [two[0], two[1], [[1.0, 2.0], [0.0, 1.0], [1.5, 3.0]]];
    for (what, parts) in [("two", &two[..]), ("three", &three)] {
        let cut = Fused::of_boxes(
            "dprime3-shared",
            parts,
            [[0.0, 3.0], [0.0, 2.0], [1.0, 4.0]],
        );
        assert_eq!(cut.made_and_shared(what)[1], 1, "{what}");
    }
}

/// **The same where a cut takes a slab out of the assembly first**: a post on
/// a plate, a slab cut out through both, and a block cut by what is left. It is
/// named, and the same in both orders of the parts.
#[test]
fn a_cut_by_an_assembly_that_was_cut_first_is_named() {
    let (mut doc, frame) = block(doc("dprime3-slotted"), [0.0; 2], 1.0, 1.0);
    let mut laid = Vec::new();
    for [x, y, z] in [
        [[-0.4, 0.4], [-0.4, 0.4], [0.0, 0.4]],
        [[-1.0, 1.0], [-1.0, 1.0], [-0.1, 0.1]],
        [[-0.2, 0.2], [-0.2, 0.2], [0.1, 0.5]],
        [[-1.0, 1.0], [-0.05, 0.05], [-1.0, 1.0]],
    ] {
        let part;
        (doc, part) = laid_out(doc, frame, oblong(x, y), z);
        laid.push(part);
    }
    let [from, plate, post, slab] = laid[..] else {
        unreachable!("four are laid out")
    };
    let subtract = |doc, from: RecipeNodeId, tool: RecipeNodeId| {
        let (from, tool) = (from.into(), tool.into());
        put(doc, Node::Subtract { from, tool })
    };
    let parts = vec![plate, post];
    let (doc, seat) = assembled(doc, &parts);
    let members = spelled(&parts);
    let (doc, union) = put(doc, Node::Union { members });
    let (doc, slotted) = subtract(doc, seat, slab);
    let (doc, whole) = subtract(doc, union, slab);
    let (doc, cut) = subtract(doc, from, slotted);
    let (doc, by_union) = subtract(doc, from, whole);
    let fused = Fused {
        doc,
        parts,
        from,
        seat,
        union,
        cut,
        by_union,
    };
    let names = fused.names("a slotted assembly");
    assert!(
        names.keys().any(|n| n.kind == EntityKind::Edge),
        "{names:#?}"
    );
}

/// **A part flush with its plate's edge.** The part's foot runs along the
/// plate's rim for a part of it, so the fusing splits the rim and joins a
/// piece of it to the part's edge.
///
/// *Breaks if* such an edge is given two parents, which panics.
#[test]
fn a_part_flush_with_its_plates_edge_is_named_in_both_orders() {
    let plate = [[-0.6, 0.6], [-0.6, 0.6], [0.0, 0.2]];
    let part = [[-0.3, 0.4], [0.2, 0.6], [0.2, 0.4]];
    let from = [[-2.0, 2.0], [-2.0, 2.0], [-0.1, 0.35]];
    Fused::of_boxes("dprime3-flush", &[plate, part], from).names("flush");
}

/// What an edge of a cut is named as: a piece of an edge of one of the
/// tool's parts, several of them `Merged`, or the seam of its two faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lies {
    Piece(RecipeNodeId),
    Merged(usize),
    Seam,
}

impl Fused {
    /// What the cut's names call its edge from `ends[0]` to `ends[1]`,
    /// checked with every name of the cut to be the same in every order of
    /// the parts.
    fn lies(&self, at: &str, ends: [[f64; 3]; 2]) -> Lies {
        let ends = ends.map(|[x, y, z]| format!("({x} {y} {z})"));
        let names = self.one_table(at);
        let found: Vec<_> = (names.iter())
            .filter(|(name, at)| name.kind == EntityKind::Edge && **at == ends.clone().into())
            .collect();
        let [(name, _)] = found[..] else {
            panic!("{at}: one edge {ends:?}: {names:#?}")
        };
        match name.path.first() {
            Some(RoleSeg::Seam { .. }) => Lies::Seam,
            Some(RoleSeg::Merged(of)) => Lies::Merged(of.len()),
            Some(RoleSeg::From { of, .. }) => {
                let Some(&RoleSeg::From { read, .. }) = of.path.first() else {
                    panic!("{at}: the tool names its edges by its parts: {of:?}")
                };
                let of_read = |&p: &RecipeNodeId| self.doc.output(p, 0) == Some(read);
                Lies::Piece(self.parts.iter().copied().find(of_read).expect("a part"))
            }
            other => panic!("{at}: an edge of the cut: {other:?}"),
        }
    }

    /// Each name of the cut and where the cells it names stand, checked to
    /// be the same in every order of the parts, on the material of the cut
    /// by the union.
    fn one_table(&self, at: &str) -> BTreeMap<StableName, BTreeSet<String>> {
        let places: Vec<usize> = (0..self.parts.len()).collect();
        let mut tables = Vec::new();
        for order in crate::emit_shared_rim_several::permutations(&places) {
            let ev = run(
                &self.ordered(order.iter().map(|&n| self.parts[n]).collect()),
                &EvalOptions::default(),
            );
            let (got, want) = (
                Self::volume(&ev, self.cut),
                Self::volume(&ev, self.by_union),
            );
            assert!((got - want).abs() < 1e-9, "{at} {order:?}: {got} / {want}");
            let table = self.placed_names(&ev);
            assert!(
                tables.first().is_none_or(|first| *first == table),
                "{at} {order:?}: the names follow the order of the parts"
            );
            tables.push(table);
        }
        tables.swap_remove(0)
    }
}

/// Two bars that make an L, z 0..1, and a prism of the same L on them,
/// z 1..2, cut from a block of extents `z`. The line (0.5, 0.2) is a seam
/// between the bars below 1, and an edge of the prism above.
fn ell_on_bars(z: [f64; 2]) -> Fused {
    let ell = vec![
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 0.2),
        (0.5, 0.2),
        (0.5, 1.0),
        (0.0, 1.0),
    ];
    let parts = vec![
        (oblong([0.0, 1.0], [0.0, 0.2]), [0.0, 1.0]),
        (oblong([0.0, 0.5], [0.2, 1.0]), [0.0, 1.0]),
        (ell, [1.0, 2.0]),
    ];
    Fused::of_prisms("dprime3-ell", parts, (oblong([0.3, 0.8], [0.1, 0.6]), z))
}

/// **An edge that the fusing joined is named by where the cut's own edge
/// lies.** Uniting the parts runs the seam between the bars and the edge of
/// the L on them into one edge, which keeps the key of either by the order
/// of the parts. A block that holds the L's stretch alone leaves a piece of
/// the L's edge. One that holds any of the seam leaves the seam of the two
/// walls, whether its end stands at the change-over or beside it.
///
/// *Breaks if* the edge is read by the key it kept, by the whole of the
/// tool's edge, or by its line alone.
#[test]
fn an_edge_the_fusing_joined_is_named_by_the_stretch_the_cut_holds() {
    for (z, of_the_ell) in [
        ([0.4, 0.6], false),
        ([1.3, 1.6], true),
        ([0.4, 1.6], false),
        ([0.4, 1.0], false),
        ([0.4, 0.99], false),
        ([0.4, 1.01], false),
        ([1.0, 1.6], true),
        ([1.01, 1.6], true),
        ([0.99, 1.6], false),
    ] {
        let cut = ell_on_bars(z);
        let at = format!("z {z:?}");
        let want = if of_the_ell {
            Lies::Piece(cut.parts[2])
        } else {
            Lies::Seam
        };
        assert_eq!(cut.lies(&at, z.map(|z| [0.5, 0.2, z])), want, "{at}");
    }
}

/// **A block that ends within the band of a change-over refuses in every
/// order**, to either side of it: whether its edge has any of the seam is
/// undecided, so no name is right. [`ell_on_bars`] has one at `z` = 1.
///
/// *Breaks if* an order names the edge for the part whose key it kept.
#[test]
fn a_block_that_ends_in_the_band_of_a_change_over_refuses_in_every_order() {
    for end in [1.0 - 3e-9, 1.0 + 3e-9] {
        let cut = ell_on_bars([0.4, end]);
        for order in crate::emit_shared_rim_several::permutations(&[0, 1, 2]) {
            let parts = order.iter().map(|&n| cut.parts[n]).collect();
            let ev = run(&cut.ordered(parts), &EvalOptions::default());
            let refused = ev.node_error(cut.cut).map(|e| e.kind.to_string());
            assert!(
                (refused.as_ref())
                    .is_some_and(|why| why.contains("lies inside the ambiguity band")),
                "{end} {order:?}: {refused:?}"
            );
        }
    }
}

/// **An edge along flush edges of several parts is `Merged` of them**, and
/// of one of them alone where the cut holds that part's stretch: equal
/// blocks stacked, a small one in the corner of a large one, and two halves
/// of a block side by side.
///
/// *Breaks if* one part is chosen over another.
#[test]
fn an_edge_along_several_parts_flush_edges_is_of_all_that_it_lies_on() {
    let on = |x: [f64; 2], z: [f64; 2]| [x, [-0.3, 0.3], z];
    let whole = [-0.3, 0.3];
    let equal = [
        on(whole, [0.0, 0.2]),
        on(whole, [0.2, 0.4]),
        on(whole, [0.4, 0.6]),
    ];
    for (z, of) in [
        ([0.1, 0.3], Err(2)),
        ([0.1, 0.5], Err(3)),
        ([0.21, 0.39], Ok(1)),
        ([0.2, 0.4], Ok(1)),
        ([0.19, 0.4], Err(2)),
    ] {
        let cut = Fused::of_boxes("dprime3-stack", &equal, [[0.0, 0.5], [0.0, 0.5], z]);
        let want = of.map_or_else(Lies::Merged, |i: usize| Lies::Piece(cut.parts[i]));
        let at = format!("stacked, z {z:?}");
        assert_eq!(cut.lies(&at, z.map(|z| [0.3, 0.3, z])), want, "{at}");
    }
    let corner = [on(whole, [0.0, 0.2]), [[0.0, 0.3], [0.0, 0.3], [0.2, 0.4]]];
    let from = [[0.1, 0.5], [0.1, 0.5], [0.1, 0.3]];
    let cut = Fused::of_boxes("dprime3-corner", &corner, from);
    let up = [0.1, 0.3].map(|z| [0.3, 0.3, z]);
    assert_eq!(cut.lies("in the corner", up), Lies::Merged(2));
    let halves = [on([-0.3, 0.0], [0.0, 0.2]), on([0.0, 0.3], [0.0, 0.2])];
    let from = [[-0.2, 0.2], [0.0, 0.5], [0.1, 0.3]];
    let cut = Fused::of_boxes("dprime3-halves", &halves, from);
    let along = [-0.2, 0.2].map(|x| [x, 0.3, 0.2]);
    assert_eq!(cut.lies("side by side", along), Lies::Merged(2));
}

/// **Bars that end flush with the plate under them**: the plate's rim at
/// their ends runs under each, and is in pieces between them. And a bar
/// flush with the plate's side for part of its length, with the block's end
/// where the bar's end is and to either side.
///
/// *Breaks if* a piece of the plate's rim is told as nothing in the orders
/// that join the plate last.
#[test]
fn bars_flush_with_their_plates_edge_are_named_in_every_order() {
    let plate = [[-1.0, 1.0], [-0.5, 0.5], [0.0, 0.2]];
    let bar = |y| [[-1.0, 1.0], y, [0.2, 0.4]];
    for (high, y) in [([0.2, 0.3], [-0.4, 0.4]), ([0.2, 0.5], [-0.4, 0.35])] {
        let parts = [plate, bar([-0.3, -0.2]), bar(high)];
        let cut = Fused::of_boxes("dprime3-bars", &parts, [[-1.2, 1.3], y, [0.1, 0.3]]);
        let between = [-0.2, 0.2].map(|y| [1.0, y, 0.2]);
        let want = Lies::Piece(cut.parts[0]);
        assert_eq!(cut.lies("between the bars", between), want);
    }
    let short = [plate, [[-1.0, 0.2], [0.3, 0.5], [0.2, 0.4]]];
    for x in [0.19, 0.2, 0.21] {
        let from = [[x, 0.7], [0.1, 0.8], [0.1, 0.3]];
        let cut = Fused::of_boxes("dprime3-short", &short, from);
        let beyond = [x.max(0.2), 0.7].map(|x| [x, 0.5, 0.2]);
        let want = Lies::Piece(cut.parts[0]);
        assert_eq!(cut.lies(&format!("short, x {x}"), beyond), want);
    }
}

/// **A part's edge that the fusing took is no edge to lie on.** Each block
/// has a wall or its bottom in the plane of a face where two of the tool's
/// parts meet, so an edge of the cut runs where one part had a rim and the
/// tool has none: it is a seam. The third's ends are corners of a part, and
/// the last's tool was itself cut.
///
/// *Breaks if* a rim is looked up on the parts as they stood.
#[test]
fn a_stepped_tools_glued_rim_names_no_edge_of_the_cut() {
    let stair = [
        [[-0.3, 0.3], [-0.3, 0.3], [0.0, 0.2]],
        [[-0.3, 0.1], [-0.3, 0.3], [0.2, 0.6]],
        [[-0.3, -0.1], [-0.3, 0.3], [0.6, 0.8]],
    ];
    let from = [[0.0, 0.5], [-0.5, 0.5], [0.2, 0.5]];
    Fused::of_boxes("dprime3-stair", &stair, from).one_table("the stair");

    let plate = [[-0.6, 0.6], [-0.6, 0.6], [0.0, 0.2]];
    let parts = [plate, [[-0.1, 0.6], [0.2, 1.0], [0.2, 0.3]]];
    let from = [[-0.3, 0.7], [-0.3, 0.4], [0.2, 0.6]];
    Fused::of_boxes("dprime3-past", &parts, from).one_table("past the edge");

    let post = [[0.0, 0.3], [-0.6, -0.1], [0.2, 0.5]];
    let from = [[-0.4, 0.7], [-0.9, 0.2], [0.2, 1.2]];
    let cut = Fused::of_boxes("dprime3-glued", &[plate, post], from);
    let foot = [0.0, 0.3].map(|x| [x, -0.6, 0.2]);
    assert_eq!(cut.lies("the post's foot", foot), Lies::Seam);

    let parts = [
        [[-1.0, 1.0], [-1.0, 1.0], [-0.1, 0.1]],
        [[-0.2, 0.2], [-0.2, 0.2], [0.1, 0.5]],
    ];
    let from = [[0.0, 0.6], [-0.4, 0.4], [0.1, 0.4]];
    let mut cut = Fused::of_boxes("dprime3-slotted", &parts, from);
    let slot = oblong([-1.0, 1.0], [-0.05, 0.05]);
    let (mut doc, slot) = laid_out(cut.doc.clone(), cut.parts[0], slot, [-1.0, 1.0]);
    for (cut_by, tool) in [(&mut cut.cut, cut.seat), (&mut cut.by_union, cut.union)] {
        let less = |from: RecipeNodeId, tool: RecipeNodeId| Node::Subtract {
            from: from.into(),
            tool: tool.into(),
        };
        let (d, slotted) = put(doc, less(tool, slot));
        (doc, *cut_by) = put(d, less(cut.from, slotted));
    }
    cut.doc = doc;
    cut.one_table("slotted");
}

/// **An edge that the cut itself joins lies along what the united tool
/// still has.** The block's bottom at `z` = 0.2 stands on the plate at one
/// end and hangs beside it at the other, and its walls at `y` = -0.6 meet
/// the plate's side below. So the two faces of the edge from `x` = 0 to 1
/// hold the two faces of the plate's rim. But a post stands flush on that
/// rim for `x` in 0..0.3, where the edge runs along no part's edge.
///
/// *Breaks if* a rim is counted where the uniting took it: the edge is then
/// `Merged` of the plate's rim and the block's own edge.
#[test]
fn an_edge_that_the_cut_joins_past_a_glued_rim_is_a_seam() {
    let parts = [
        [[-0.6, 0.6], [-0.6, 0.6], [0.0, 0.2]],
        [[0.0, 0.3], [-0.6, -0.1], [0.2, 0.8]],
    ];
    let from = [
        [[0.0, 1.2], [-0.9, -0.6], [0.2, 0.8]],
        [[0.0, 0.3], [-0.6, -0.2], [0.2, 0.8]],
        [[-0.4, 0.0], [-0.9, 0.0], [0.2, 0.8]],
        [[1.0, 1.2], [-0.9, -0.6], [-0.2, 0.2]],
        [[0.2, 1.0], [-0.9, -0.6], [-0.2, 0.1]],
    ];
    let cut = Fused::from_boxes("dprime3-hook", &parts, &from);
    let along = [0.0, 1.0].map(|x| [x, -0.6, 0.2]);
    assert_eq!(cut.lies("past the post", along), Lies::Seam);
}

/// **A block with a notch that two overlapping bars run flush along** has an
/// edge along both bars' edges. It is `Merged` of the two where the cut joins
/// it to the notch's own edge, and where the notch's upright edge ends it,
/// the point is the crossing of the two lines.
///
/// *Breaks if* one bar is chosen by its place in the tool, or if an edge of
/// the block that meets several flush edges at a point has no name for it.
#[test]
fn a_notch_flush_with_two_overlapping_bars_is_of_both() {
    let bar = |x| [x, [-0.6, 0.6], [0.0, 0.2]];
    let bars = [bar([0.0, 1.0]), bar([0.5, 1.5])];
    let whole = [[0.6, 0.8], [-1.0, 0.0], [-0.3, 0.5]];
    let behind = [[0.8, 0.95], [-1.0, -0.6], [-0.3, 0.5]];
    let above = [[0.8, 0.95], [-0.6, 0.0], [0.2, 0.5]];
    for (from, end) in [(&[whole, behind, above][..], 0.95), (&[whole, behind], 0.8)] {
        let cut = Fused::from_boxes("dprime3-notch", &bars, from);
        let along = [0.6, end].map(|x| [x, -0.6, 0.2]);
        let at = format!("to x = {end}");
        assert_eq!(cut.lies(&at, along), Lies::Merged(2), "{at}");
    }
}

/// **A cut names its edges the same where a copy carries the tool, or the
/// cut**: the tool of [`ell_on_bars`] copied and cut from a block at the
/// copy, and one copy of a row of such cuts.
///
/// *Breaks if* a copy's tool is read by the keys of its source.
#[test]
fn a_copy_of_a_joined_tool_is_named_in_every_order() {
    let mut cut = ell_on_bars([0.4, 1.6]);
    let of = cut.parts[0];
    let (doc, seat) = fixture::slid(cut.doc.clone(), of, cut.seat, [3.0, 0.0, 0.0]);
    let section = oblong([3.3, 3.8], [0.1, 0.6]);
    let (doc, from) = laid_out(doc, of, section, [0.4, 1.6]);
    let (from, tool) = (from.into(), seat.into());
    let (doc, copied) = put(doc, Node::Subtract { from, tool });
    let (doc, _, row) = fixture::linear(doc, cut.cut, [1.0, 0.0, 0.0], 3.0, 2);
    let (doc, second) = fixture::member(doc, row, 1);
    (cut.doc, cut.cut) = (doc, copied);
    let seam = [0.4, 1.6].map(|z| [3.5, 0.2, z]);
    assert_eq!(cut.lies("a copied tool", seam), Lies::Seam);
    cut.cut = second;
    cut.one_table("one of a row of cuts");

    let parts = [
        [[-0.6, 0.6], [-0.6, 0.6], [0.0, 0.2]],
        [[-0.2, 1.0], [-0.2, 0.2], [0.2, 0.5]],
    ];
    let from = [[-1.0, 0.9], [-1.0, 1.0], [0.1, 0.4]];
    let mut cut = Fused::of_boxes("dprime3-point-row", &parts, from);
    let (doc, _, row) = fixture::linear(cut.doc.clone(), cut.cut, [1.0, 0.0, 0.0], 5.0, 2);
    (cut.doc, cut.cut) = fixture::member(doc, row, 1);
    cut.one_table("points in one of a row of cuts");
}

/// **Two parts stacked on one round rim are cut as their union is, in both
/// orders**: two posts of one radius, and two plates with one bore through both.
/// A cut that holds the joint, and one that ends on it.
///
/// *Breaks if* the fold of the tool's parts is told of their seat alone, and not
/// that their round walls are flush.
#[test]
fn parts_stacked_on_one_round_rim_are_cut_as_their_union() {
    let round = || editor_core::LoopProgram::Circle {
        centre: [len(0.0), len(0.0)],
        radius: len(0.3),
    };
    for drilled in [false, true] {
        for z in [[0.1, 0.3], [0.2, 0.3]] {
            let (mut doc, frame) = block(doc("dprime3-round-stack"), [0.0; 2], 1.0, 1.0);
            let mut parts = Vec::new();
            for foot in [0.0, 0.2] {
                let mut section = if drilled {
                    desc(vec![oblong([-1.0, 1.0], [-1.0, 1.0])])
                } else {
                    desc(Vec::new())
                };
                section.loops.push(round().into());
                let (d, profile) = put(doc, Node::Profile(section));
                let (d, part) = put(
                    d,
                    Node::Extrude {
                        profile: profile.into(),
                        distance: len(0.2),
                        slide: editor_core::straight(),
                    },
                );
                let placed;
                (doc, placed) = fixture::slid(d, frame, part, [0.0, 0.0, foot]);
                parts.push(placed);
            }
            let (doc, from) = laid_out(doc, frame, oblong([-0.5, 0.5], [-0.5, 0.5]), z);
            let at = format!("drilled {drilled}, z {z:?}");
            let cut = Fused::less(doc, parts, from);
            cut.made_and_shared(&at);
        }
    }
}

/// A round part of a cut's tool.
#[derive(Clone, Copy)]
enum Round {
    /// Of this radius.
    Post(f64),
    /// Square, of this half-width, with a hole of this radius through it.
    Plate(f64, f64),
}

/// `parts`, each 0.2 thick and on the axis of z, stacked from z = 0 and cut
/// from a block that holds a piece of each joint, all of it moved by `pose`.
fn stacked(label: &str, parts: &[Round], pose: &geom_core::RigidMotion<f64>) -> Fused {
    use editor_core::LoopProgram;
    let circle = |radius| LoopProgram::Circle {
        centre: [len(0.0), len(0.0)],
        radius: len(radius),
    };
    let square = |half: f64| {
        LoopProgram::polygon(oblong([-half, half], [-half, half])).expect("finite corners")
    };
    let (mut doc, frame) = block(doc(label), [0.0; 2], 1.0, 1.0);
    let top = 0.2 * parts.len() as f64;
    let mut laid = Vec::new();
    for (k, part) in parts.iter().enumerate() {
        let loops = match *part {
            Round::Post(radius) => vec![circle(radius).into()],
            Round::Plate(half, hole) => vec![square(half).into(), circle(hole).into()],
        };
        let profile = editor_core::ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        };
        laid.push((Node::Profile(profile), 0.2 * k as f64, 0.2));
    }
    let profile = fixture::desc(vec![oblong([-0.1, 1.2], [-0.7, 0.8])]);
    laid.push((Node::Profile(profile), 0.1, top - 0.2));
    let mut placed = Vec::new();
    for (profile, z, height) in laid {
        let (d, profile) = put(doc, profile);
        let extrude = Node::Extrude {
            profile: profile.into(),
            distance: len(height),
            slide: editor_core::straight(),
        };
        let (d, body) = put(d, extrude);
        let at = pose.compose(editor_core::test_support::shift([0.0, 0.0, z]));
        let part;
        (doc, part) = fixture::against(d, frame, body, &at.unwrap());
        placed.push(part);
    }
    let from = placed.pop().expect("the block is the last laid out");
    Fused::less(doc, placed, from)
}

/// **A cut by round parts that rest on each other** builds and is named in
/// every order of them, as drawn and turned. The seat is on the assembly's
/// record. That the two walls which end at its rim run on into each other is on
/// none, so the cut reads it.
///
/// *Breaks if* the parts are united on their records alone: the one's rim is
/// then an edge that lies in the other's wall, and nothing says so.
#[test]
fn a_cut_by_round_parts_stacked_is_named_in_every_order() {
    use Round::{Plate, Post};
    let turned = editor_core::rotate_then_translate(
        [0.36, 0.48, 0.8],
        0.7,
        [0.3, -0.2, 0.1],
        fixture::band(),
    );
    let poses = [
        ("as drawn", editor_core::test_support::shift([0.0; 3])),
        ("turned", turned.unwrap()),
    ];
    // Beside each stack, how many of its walls are of two parts or more.
    for (what, parts, merged) in [
        ("posts of one radius", &[Post(0.3), Post(0.3)][..], 1),
        ("a head on a shank", &[Post(0.2), Post(0.3)], 0),
        ("three posts", &[Post(0.3), Post(0.3), Post(0.3)], 1),
        ("a waist", &[Post(0.3), Post(0.2), Post(0.3)], 0),
        ("plates of one hole", &[Plate(1.0, 0.3), Plate(1.0, 0.3)], 2),
        ("a smaller plate", &[Plate(1.0, 0.3), Plate(0.6, 0.3)], 1),
        ("a wider hole", &[Plate(1.0, 0.3), Plate(1.0, 0.4)], 1),
        (
            "a head on a drilled plate",
            &[Plate(1.0, 0.3), Post(0.5)],
            0,
        ),
    ] {
        for (posed, pose) in &poses {
            let at = format!("{what}, {posed}");
            let names = stacked("dprime3-stacked", parts, pose).one_table(&at);
            // The tool's part whose wall `name` is.
            let part = |name: &StableName| match name.path.first() {
                Some(RoleSeg::From { of, .. }) => match of.path.first() {
                    Some(&RoleSeg::From { read, .. }) => read,
                    other => panic!("{at}: the tool names its walls by its parts: {other:?}"),
                },
                other => panic!("{at}: a wall of the tool: {other:?}"),
            };
            let of_several = names.keys().filter(|name| match name.path.first() {
                Some(RoleSeg::Merged(of)) if name.kind == EntityKind::Face => {
                    of.iter().map(part).collect::<BTreeSet<_>>().len() > 1
                }
                _ => false,
            });
            assert_eq!(of_several.count(), merged, "{at}: {names:#?}");
        }
    }
}

/// **`(bolt ⊔ plate) ∪ bead` keeps the `⊔`'s pieces**: a bead against
/// the bolt alone fuses with it and leaves the plate a piece of its
/// own, the bolt–plate meeting not decided again.
///
/// A bead bridging bolt and plate makes one solid touching itself where
/// they met: the kernel reads the seat as one wall, unites the bead
/// with both pieces, and refuses the result whose one shell holds both
/// faces of the seat's record, `TouchesItself` naming the pair.
#[test]
fn a_seat_unioned_with_a_bead_keeps_its_pieces_and_a_bridge_touches_itself() {
    let (doc, seat, _, plate) = seat("dprime3-bead");
    let (doc, side) = beside(doc, plate, [0.25, 0.0, 0.6], 0.1, 0.2);
    let (doc, bridge) = beside(doc, plate, [0.25, 0.0, 0.1], 0.1, 0.3);
    let (doc, kept) = put(
        doc,
        Node::Union {
            members: spelled(&[seat, side]),
        },
    );
    let (doc, fused) = put(
        doc,
        Node::Union {
            members: spelled(&[seat, bridge]),
        },
    );
    let ev = run(&doc, &EvalOptions::default());
    assert_eq!(
        solids(&body_of(&ev, kept)),
        2,
        "the bolt and its bead, and the plate"
    );
    let Some(value) = ev.value(kept).filter(|v| {
        matches!(
            v.payload,
            ValuePayload::Boolean(editor_core::BooleanValue::Body { .. })
        )
    }) else {
        panic!("the union builds: {:?}", ev.stand(kept))
    };
    let contacts = &value.contacts();
    assert_eq!(
        contacts.face_face().count(),
        1,
        "the seat's record, the `⊔`'s decision, carried through the union: {contacts:?}"
    );
    assert_eq!(
        refused(&ev, fused),
        Some(topo::BooleanErrorKind::TouchesItself),
        "a bridged seat is one solid touching itself over the rest of the seat: {:?}",
        ev.node_error(fused)
    );
}

// ---- Test 26: the product is a slot ----

/// Three disjoint pieces in one space, `p ⊔ bolt ⊔ nut`, the product,
/// and a fourth body placed in the world that the slot does not read.
fn three_pieces(label: &str) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = doc(label);
    let (doc, p) = block(doc, [0.0; 2], 0.5, 0.2);
    let (doc, bolt) = beside(doc, p, [2.0, 0.0, 0.0], 0.2, 1.0);
    let (doc, nut) = beside(doc, p, [4.0, 0.0, 0.0], 0.3, 0.3);
    let (doc, three) = put(
        doc,
        Node::Assemble {
            members: spelled(&[p, bolt, nut]),
        },
    );
    let (doc, copy) = in_world(doc, three);
    let doc = set_product(&doc, Some(Operand::Node(copy)));
    let (doc, spare) = block(doc, [9.0, 0.0], 0.5, 0.5);
    let (doc, unread) = in_world(doc, spare);
    (doc, three, unread)
}

/// **The product is what the slot reads**: `p ⊔ bolt ⊔ nut` gathers
/// those three pieces and nothing else, however many other bodies are
/// placed in the world; a slot reading nothing is the empty product.
///
/// *Breaks if* the product is derived from which bodies go unread, or
/// an unread body is no finding.
#[test]
fn the_product_is_what_the_slot_reads() {
    let (doc, _, unread) = three_pieces("dprime3-slot");
    let ev = run(&doc, &EvalOptions::default());
    let product = editor_core::product(&doc, &ev, Tol::witness()).expect("it gathers");
    assert_eq!(solids(&product), 3, "the three pieces the slot reads");
    assert!(
        bounds(&product).1[0] < 9.0,
        "the body placed at x = 9 is not read, so not in the product"
    );
    assert!(
        ev.value(unread).is_some(),
        "the unread placement evaluates all the same"
    );
    assert_eq!(
        doc.unused().operations,
        vec![unread],
        "the unread placement is the `unused` check's finding"
    );
    let empty = set_product(&doc, None);
    let ev = run(&empty, &EvalOptions::default());
    assert!(matches!(
        editor_core::product(&empty, &ev, Tol::witness()),
        Err(editor_core::ProductError::EmptyProduct)
    ));
}

/// **An instance of a document defines one body**: the copy of its
/// product, all three pieces, and a pick of one piece reads it.
#[test]
fn an_instance_defines_one_body_of_its_parts_product() {
    let (part, three, _) = three_pieces("dprime3-instance-part");
    let bolt_var = match part.node(three) {
        Some(Node::Assemble {
            members: Bodies::Spelled(reads),
        }) => reads[1].read().read,
        other => panic!("the `⊔`, not {other:?}"),
    };
    let mut store = fixture::resolver::PartStore::default();
    let part_ref = store.insert(part, Tol::witness());
    let doc = doc("dprime3-instance");
    let (doc, instance) = put(
        doc,
        Node::instantiate_part(
            part_ref,
            Operand::Var(VarId::WORLD),
            editor_core::stand().bundle(),
        ),
    );
    assert_eq!(doc.outputs(instance).len(), 1, "one output, one body");
    let (doc, picked) = put(
        doc,
        fixture::stood(BodyRead::plain(Operand::pick(
            Operand::Node(instance),
            vec![bolt_var],
        ))),
    );
    let opts = fixture::resolver::with_resolver(store);
    let ev = run(&doc, &opts);
    assert_eq!(
        solids(&body_of(&ev, instance)),
        3,
        "the part's three pieces"
    );
    assert!(
        near(
            bounds(&body_of(&ev, picked)),
            ([1.8, -0.2, 0.0], [2.2, 0.2, 1.0])
        ),
        "the pick reads the bolt: {:?}",
        bounds(&body_of(&ev, picked))
    );
}

/// **An instance's census decisions are its part's, reported once**:
/// a bolt resting on a plate, `p ⊔ bolt`, is the part's product, and
/// the census at that `⊔` records the touch, which the part's
/// `unproven-coincidence` check reports. An instance of the part
/// carries that decision: the host's census decides the touch inside
/// the instance's copy no second time, and the host reports the part's
/// findings, each the part's, carried, and none of its own.
///
/// *Breaks if* an instance's census rows are decided again in the host.
#[test]
fn an_instances_census_decisions_are_its_parts() {
    let doc = doc("dprime3-carried-part");
    let (doc, p) = block(doc, [0.0; 2], 0.5, 0.2);
    let (doc, bolt) = beside(doc, p, [0.0, 0.0, 0.2], 0.2, 1.0);
    let (doc, p) = in_world(doc, p);
    let (doc, bolt) = in_world(doc, bolt);
    let (part, seat) = assembled(doc, &[p, bolt]);
    let part = set_product(&part, Some(Operand::Node(seat)));
    let ev = run(&part, &EvalOptions::default());
    let decided = editor_core::product_recorded(&part, &ev, Tol::witness()).expect("it gathers");
    assert!(
        !decided.coincidences.is_empty(),
        "the part's `⊔` records the touch"
    );
    let own = unproven(&part, &ev);
    assert!(own > 0, "and the part reports it");

    let mut store = fixture::resolver::PartStore::default();
    let part_ref = store.insert(part, Tol::witness());
    let doc = self::doc("dprime3-carried-host");
    let (doc, instance) = put(
        doc,
        Node::instantiate_part(
            part_ref,
            Operand::Var(VarId::WORLD),
            editor_core::stand().bundle(),
        ),
    );
    let doc = set_product(&doc, Some(Operand::Node(instance)));
    let ev = run(&doc, &fixture::resolver::with_resolver(store));
    let host = editor_core::product_recorded(&doc, &ev, Tol::witness()).expect("it gathers");
    assert!(
        host.coincidences.is_empty() && host.census.is_empty(),
        "the host decides nothing inside the instance's copy"
    );
    let reported = editor_core::run_checks(
        &doc,
        &ev,
        &editor_core::ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the checks run")
    .findings
    .into_iter()
    .filter(|f| f.check == editor_core::CheckId::UnprovenCoincidence)
    .collect::<Vec<_>>();
    assert_eq!(reported.len(), own, "the part's touch, once: {reported:?}");
    assert!(
        reported.iter().all(|f| matches!(
            &f.evidence,
            editor_core::CheckEvidence::CarriedCoincidence { finding }
                if finding.route.through == instance
        )),
        "each the part's, carried through the instance, none the host's: {reported:?}"
    );
    crate::fixture::could_look(&doc, &ev).expect("the host assembles");
}

/// **A placement of `bolt ⊔ plate` made the product is at rest** (fix
/// pass row (a)): the copy carries the census its source's door kept,
/// the seat's record with it, so the product's census reads the copy as
/// one arrival a door already decided and discards what it finds inside
/// it. The seat is reported once, at the `⊔` that decided it, as when
/// the slot reads the `⊔` itself.
///
/// *Breaks if* a placement of a `⊔` is censused again where it lands.
#[test]
fn a_placed_seat_made_the_product_is_at_rest() {
    let doc = doc("dprime3-placed-seat");
    let (doc, plate) = block(doc, [0.0; 2], 1.0, 0.2);
    let (doc, bolt) = beside(doc, plate, [0.0, 0.0, 0.2], 0.2, 1.0);
    let (doc, plate) = in_world(doc, plate);
    let (doc, bolt) = in_world(doc, bolt);
    let (doc, seat) = assembled(doc, &[bolt, plate]);
    let (doc, placed) = in_world(doc, seat);
    let direct = set_product(&doc, Some(Operand::Node(seat)));
    let doc = set_product(&doc, Some(Operand::Node(placed)));
    let ev = run(&doc, &EvalOptions::default());
    let product = editor_core::product_recorded(&doc, &ev, Tol::witness()).expect("it gathers");
    assert!(
        product.census.is_empty() && product.coincidences.is_empty(),
        "nothing inside the copy is decided again: {:?}",
        product.census
    );
    let decided = kept(&doc, &ev, seat);
    assert_eq!(
        decided.contacts().face_face().count(),
        1,
        "the `⊔` records the seat"
    );
    assert_eq!(
        product.contacts().face_face().count(),
        1,
        "and the copy carries that record"
    );
    crate::fixture::could_look(&doc, &ev).expect("a placed seat is at rest");
    let ev_direct = run(&direct, &EvalOptions::default());
    crate::fixture::could_look(&direct, &ev_direct).expect("the seat is at rest");
    assert_eq!(
        unproven(&doc, &ev),
        unproven(&direct, &ev_direct),
        "the seat is reported once, at its `⊔`, however the product reads it"
    );
}

/// A plate in the world, a bolt standing on it and a nut resting on it
/// beside the bolt, each a world copy.
fn seat_and_nut(label: &str) -> (ProfileDoc, [RecipeNodeId; 3]) {
    let doc = doc(label);
    let (doc, plate) = block(doc, [0.0; 2], 1.0, 0.2);
    let (doc, bolt) = beside(doc, plate, [0.0, 0.0, 0.2], 0.2, 1.0);
    let (doc, nut) = beside(doc, plate, [0.6, 0.0, 0.2], 0.15, 0.3);
    let (doc, plate) = in_world(doc, plate);
    let (doc, bolt) = in_world(doc, bolt);
    let (doc, nut) = in_world(doc, nut);
    (doc, [plate, bolt, nut])
}

/// **`(p ⊔ b) ⊔ n` is `p ⊔ b ⊔ n`** (fix pass row (b)): the bolt's seat
/// is the inner `⊔`'s decision and the nut's the outer's, so the nested
/// spelling records what the flat one records, each touch once. The
/// outer census reads `p ⊔ b` as one arrival its own door decided: it
/// decides the seat no second time and counts it no second time.
///
/// *Breaks if* an outer `⊔` re-decides or re-counts an inner one's
/// meeting.
#[test]
fn a_nested_assemble_records_what_the_flat_one_records_once() {
    let (flat, [p, b, n]) = seat_and_nut("dprime3-flat");
    let (flat, three) = assembled(flat, &[p, b, n]);
    let flat = set_product(&flat, Some(Operand::Node(three)));
    let ev_flat = run(&flat, &EvalOptions::default());
    let flat_product =
        editor_core::product_recorded(&flat, &ev_flat, Tol::witness()).expect("it gathers");

    let (nested, [p, b, n]) = seat_and_nut("dprime3-nested");
    let (nested, inner) = assembled(nested, &[p, b]);
    let (nested, outer) = assembled(nested, &[inner, n]);
    let nested = set_product(&nested, Some(Operand::Node(outer)));
    let ev = run(&nested, &EvalOptions::default());
    let product = editor_core::product_recorded(&nested, &ev, Tol::witness()).expect("it gathers");
    let inner_rows = kept(&nested, &ev, inner).coincidences.len();

    assert_eq!(
        flat_product.contacts().face_face().count(),
        2,
        "the seat and the nut"
    );
    assert_eq!(
        product.contacts().face_face().count(),
        2,
        "the outer carries the seat's record and records the nut's"
    );
    assert!(inner_rows > 0, "the inner `⊔` decides the seat");
    assert_eq!(
        product.coincidences.len() + inner_rows,
        flat_product.coincidences.len(),
        "each touch decided once: the outer decides none of the inner's"
    );
    assert!(product.census.is_empty() && flat_product.census.is_empty());
    crate::fixture::could_look(&flat, &ev_flat).expect("the flat stand is at rest");
    crate::fixture::could_look(&nested, &ev).expect("the nested stand is at rest");
    assert_eq!(
        unproven(&nested, &ev),
        unproven(&flat, &ev_flat),
        "and the checks report each touch once"
    );
}

/// What the at-rest check answers: whether it could look at every
/// pair, and how many findings it reports, carried ones included.
fn outcome(doc: &ProfileDoc, ev: &Evaluation<f64>) -> (bool, usize) {
    let findings = crate::fixture::at_rest(doc, ev).unwrap_or_else(|e| panic!("it gathers: {e}"));
    (
        findings.iter().all(|f| !f.evidence.could_not_look()),
        findings.len(),
    )
}

/// Two blocks overlapping in general position (no face of one on a face
/// of the other), each a world copy, in `doc`.
fn overlapping(doc: ProfileDoc) -> (ProfileDoc, [RecipeNodeId; 2]) {
    let (doc, a) = block(doc, [0.0; 2], 0.5, 1.0);
    let (doc, again) = beside(doc, a, [0.3, 0.2, 0.25], 0.5, 1.0);
    let (doc, a) = in_world(doc, a);
    let (doc, again) = in_world(doc, again);
    (doc, [a, again])
}

/// **An overlap inside an operand is reported once** (fix pass row (b),
/// interference): two blocks that overlap, `(a ⊔ a') ⊔ n`, report the
/// overlap as `a ⊔ a' ⊔ n` does, at the inner `⊔`, and the outer
/// census finds nothing inside its operand.
#[test]
fn an_overlap_inside_a_nested_assemble_is_reported_once() {
    let (base, [a, again]) = overlapping(doc("dprime3-nested-overlap"));
    let (base, n) = block(base, [5.0, 0.0], 0.3, 0.3);
    let (base, n) = in_world(base, n);
    let (flat, three) = assembled(base.clone(), &[a, again, n]);
    let flat = set_product(&flat, Some(Operand::Node(three)));
    let ev_flat = run(&flat, &EvalOptions::default());
    let (nested, inner) = assembled(base, &[a, again]);
    let (nested, outer) = assembled(nested, &[inner, n]);
    let nested = set_product(&nested, Some(Operand::Node(outer)));
    let ev = run(&nested, &EvalOptions::default());
    let product = editor_core::product_recorded(&nested, &ev, Tol::witness()).expect("it gathers");
    assert!(
        product.census.is_empty(),
        "the outer census finds nothing inside its operand: {:?}",
        product.census
    );
    let flat = outcome(&flat, &ev_flat);
    assert!(flat.1 > 0, "the overlap is a finding: {flat:?}");
    assert_eq!(outcome(&nested, &ev), flat, "reported once, nested or not");
}

/// **An overlap read along shared edge lines is discarded inside an
/// arrival too** (R1's delta probe,
/// `r1_nested_assemble_interference_reported_once`, on the census's own
/// pinwheel, `topo`'s `coincident_line_wedges`): two prisms whose
/// profiles both hold the unit square, their arms swept opposite ways,
/// double the square's material, and the census reports that on the
/// square's corner lines as `CoincidentWedgesOverlap` rows.
/// `(a ⊔ a') ⊔ n` decides those at the inner `⊔`, and the outer census,
/// and the census of a host reading an instance of `a ⊔ a'`, find none
/// of them.
///
/// *Breaks if* the in-arrival discard cannot place a
/// coincident-wedges finding on its two solids
/// (`checks::at_rest::finding_solids`), and so keeps it at the outer
/// door.
#[test]
fn an_overlap_along_shared_lines_inside_an_arrival_is_reported_once() {
    let wedges = |census: &[topo::ValidationError]| {
        census
            .iter()
            .filter(|f| matches!(f, topo::ValidationError::CoincidentWedgesOverlap { .. }))
            .count()
    };
    let prism = |doc: ProfileDoc, outline: &[(f64, f64)], height: f64| {
        let (doc, profile) = on_frame(
            doc,
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            vec![outline.to_vec()],
        );
        put(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(height),
                slide: editor_core::straight(),
            },
        )
    };
    let base = doc("dprime3-nested-lines");
    let (base, a) = prism(
        base,
        &[
            (-2.0, -2.0),
            (3.0, -2.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (3.0, 3.0),
            (-2.0, 3.0),
            (0.0, 1.0),
            (0.0, 0.0),
        ],
        1.0,
    );
    let (base, again) = prism(
        base,
        &[
            (0.0, 0.0),
            (1.0, 0.0),
            (3.0, -2.0),
            (3.0, 3.0),
            (1.0, 1.0),
            (0.0, 1.0),
            (-2.0, 3.0),
            (-2.0, -2.0),
        ],
        1.25,
    );
    let (base, again) = fixture::slid(base, a, again, [0.0, 0.0, 0.25]);
    let (base, n) = beside(base, a, [10.0, 0.0, 0.0], 0.3, 0.3);
    let (base, a) = in_world(base, a);
    let (base, again) = in_world(base, again);
    let (base, n) = in_world(base, n);

    let (part, both) = assembled(base.clone(), &[a, again]);
    let part = set_product(&part, Some(Operand::Node(both)));
    let ev = run(&part, &EvalOptions::default());
    let inner = editor_core::product_recorded(&part, &ev, Tol::witness()).expect("it gathers");
    assert!(
        wedges(&inner.census) > 0,
        "the overlap is read along the shared lines at the inner door: {:?}",
        inner.census
    );

    let (nested, inner) = assembled(base, &[a, again]);
    let (nested, outer) = assembled(nested, &[inner, n]);
    let nested = set_product(&nested, Some(Operand::Node(outer)));
    let ev = run(&nested, &EvalOptions::default());
    let product = editor_core::product_recorded(&nested, &ev, Tol::witness()).expect("it gathers");
    assert!(
        product.census.is_empty(),
        "the outer census finds nothing inside its operand: {:?}",
        product.census
    );

    let mut store = fixture::resolver::PartStore::default();
    let part_ref = store.insert(part, Tol::witness());
    let (host, instance) = put(
        doc("dprime3-nested-lines-host"),
        Node::instantiate_part(
            part_ref,
            Operand::Var(VarId::WORLD),
            editor_core::stand().bundle(),
        ),
    );
    let host = set_product(&host, Some(Operand::Node(instance)));
    let ev = run(&host, &fixture::resolver::with_resolver(store));
    let product = editor_core::product_recorded(&host, &ev, Tol::witness()).expect("it gathers");
    assert!(
        product.census.is_empty(),
        "the host decides nothing inside the instance's copy: {:?}",
        product.census
    );
}

/// **A kept verdict is reused only with its cone** (R1's N-B): the
/// verdict a `⊔`'s value keeps reads the document only inside the
/// `⊔`'s cone (what each member read resolves to, and an instance's
/// reference through it), and the gather reads the document's own id
/// and its assertions afresh. So an evaluation that reuses the `⊔`'s
/// value after an edit outside its cone reads the same verdict a fresh
/// evaluation runs, and an edit inside the cone runs a new one.
///
/// *Breaks if* the kept verdict reads the document outside the `⊔`'s
/// cone.
#[test]
fn a_kept_verdict_is_reused_only_with_its_cone() {
    let evaluate = |doc: &ProfileDoc, prior: Option<&Evaluation<f64>>| {
        editor_core::test_support::evaluate::<f64>(
            doc,
            prior,
            &editor_core::CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        )
    };
    let said = |doc: &ProfileDoc, ev: &Evaluation<f64>| {
        let product = editor_core::product_recorded(doc, ev, Tol::witness()).expect("it gathers");
        format!(
            "{:?} {:?} {:?}",
            product.document, product.coincidences, product.census
        )
    };
    let (base, [a, again]) = overlapping(doc("dprime3-kept-verdict"));
    let (base, both) = assembled(base, &[a, again]);
    let base = set_product(&base, Some(Operand::Node(both)));
    let first = evaluate(&base, None);
    let _ = said(&base, &first);
    let kept = |ev: &Evaluation<f64>| {
        ev.value(both)
            .and_then(|value| value.carry.census.clone())
            .expect("the `⊔` keeps its census")
    };

    // Outside the cone: a block nothing in the `⊔` reads.
    let (outside, _) = block(base.clone(), [9.0, 0.0], 0.5, 1.0);
    let again_ev = evaluate(&outside, Some(&first));
    assert!(
        Arc::ptr_eq(&kept(&first), &kept(&again_ev)),
        "the `⊔`'s value, and the verdict it keeps, are reused"
    );
    assert_eq!(
        said(&outside, &again_ev),
        said(&outside, &evaluate(&outside, None)),
        "the reused verdict is the one a fresh evaluation runs"
    );

    // Inside the cone: the second block's copy moved off the first.
    let inside = fixture::pin(
        base,
        again,
        &editor_core::test_support::shift([5.0, 0.0, 0.0]),
        &EvalOptions::default(),
    );
    let moved = evaluate(&inside, Some(&first));
    assert!(
        !Arc::ptr_eq(&kept(&first), &kept(&moved)),
        "an edit in the cone runs the census again"
    );
    assert_eq!(
        said(&inside, &moved),
        said(&inside, &evaluate(&inside, None))
    );
}

/// **A host does not re-decide an instance's self-overlap** (fix pass
/// row (c)): a part whose product `a ⊔ a'` overlaps itself reports the
/// overlap; an instance of it carries that finding up as the part's,
/// and the host's census, reading the instance's copy as one arrival
/// the part's census decided, finds nothing of its own inside it.
///
/// *Breaks if* a host's census re-decides an instance's meetings.
#[test]
fn a_host_does_not_redecide_an_instances_self_overlap() {
    let (part, [a, again]) = overlapping(doc("dprime3-overlap-part"));
    let (part, both) = assembled(part, &[a, again]);
    let part = set_product(&part, Some(Operand::Node(both)));
    let ev = run(&part, &EvalOptions::default());
    let (_, own) = outcome(&part, &ev);
    assert!(own > 0, "the part reports its overlap");

    let mut store = fixture::resolver::PartStore::default();
    let part_ref = store.insert(part, Tol::witness());
    let host = doc("dprime3-overlap-host");
    let (host, instance) = put(
        host,
        Node::instantiate_part(
            part_ref,
            Operand::Var(VarId::WORLD),
            editor_core::stand().bundle(),
        ),
    );
    let host = set_product(&host, Some(Operand::Node(instance)));
    let ev = run(&host, &fixture::resolver::with_resolver(store));
    let product = editor_core::product_recorded(&host, &ev, Tol::witness()).expect("it gathers");
    assert!(
        product.census.is_empty(),
        "the host decides nothing inside the instance's copy: {:?}",
        product.census
    );
    assert_eq!(
        outcome(&host, &ev).1,
        own,
        "the part's findings, carried up once as the part's, and none of the host's own"
    );
}

// ---- Every door holds the slot and the picks ----

/// **The slot reads a body in the world, at every door**: a re-target
/// of the copy the slot reads, out of the world, is reported
/// (`Maintenance::ProductOutsideWorld`, as a re-target leaving reads in
/// two spaces is), the gather refuses the slot typed, and the state
/// saves and loads as the doors left it.
#[test]
fn a_retarget_of_the_products_copy_out_of_the_world_is_reported_and_refused() {
    let d = doc("dprime3-retarget");
    let (d, a) = block(d, [0.0; 2], 0.5, 1.0);
    let (d, copy) = in_world(d, a);
    let d = set_product(&d, Some(Operand::Node(copy)));
    let (d, space) = put(d, Node::Space);
    let space = d.output(space, 0).unwrap();
    let moved = apply(
        &d,
        &DocEdit::SetParam {
            node: copy,
            slot: editor_core::SlotId::Operand(editor_core::OperandSlot::Space),
            value: Operand::Var(space).into(),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("a re-target is admitted");
    assert!(
        moved.maintenance.iter().any(|row| matches!(
            row,
            editor_core::Maintenance::ProductOutsideWorld { read, .. }
                if Some(read.id()) == d.product()
        )),
        "the edit reports the slot's body leaving the world: {:?}",
        moved.maintenance
    );
    let ev = run(&moved.doc, &EvalOptions::default());
    assert!(
        matches!(
            editor_core::product(&moved.doc, &ev, Tol::witness()),
            Err(editor_core::ProductError::ProductOutsideWorld { .. })
        ),
        "the gather refuses a slot outside the world"
    );
    let text = editor_core::persist::save(&moved.doc, Tol::witness()).unwrap();
    let loaded =
        editor_core::persist::load(&text, Tol::witness()).expect("what an edit leaves loads");
    assert_eq!(loaded.product(), moved.doc.product());
    // `SetProduct` itself refuses a read outside the world.
    let refused = apply(
        &moved.doc,
        &DocEdit::SetProduct {
            product: Some(Operand::Node(copy)),
        },
        Tol::witness(),
    );
    assert!(
        matches!(
            refused,
            Err(EditError::ProductRead {
                fault: editor_core::ProductReadFault::Space { .. },
                ..
            })
        ),
        "the slot's own door refuses a body outside the world: {:?}",
        refused.map(|a| a.doc.product())
    );
}

/// **The load door holds the slot as the edit doors do**: a stored
/// document whose slot reads a variable it never minted refuses typed; one
/// reading a body outside the world, a state an edit can leave, loads,
/// and the gather refuses it.
#[test]
fn the_load_door_holds_the_slot_as_the_edit_doors_do() {
    let d = doc("dprime3-load-slot");
    let (d, p) = block(d, [0.0; 2], 0.5, 0.5);
    let (d, copy) = in_world(d, p);
    let unset = d.clone();
    let d = set_product(&d, Some(Operand::Node(copy)));
    assert!(!d.bit_eq(&unset), "the replay comparator reads the slot");
    let text = editor_core::persist::save(&d, Tol::witness()).unwrap();
    let ser = |v: VarId| serde_json::to_string(&v).unwrap();
    let product = ser(d.product().unwrap());
    let needles = [
        format!("\"product\":{product}"),
        format!("\"product\": {product}"),
    ];
    assert!(
        needles.iter().any(|n| text.contains(n.as_str())),
        "the slot is on the wire"
    );
    let swapped = |to: &str| {
        needles.iter().fold(text.clone(), |t, n| {
            t.replace(n.as_str(), &n.replace(&product, to))
        })
    };
    let unminted = editor_core::persist::load(&swapped(&ser(VarId::new(999, 5))), Tol::witness());
    assert!(
        matches!(
            unminted,
            Err(editor_core::PersistError::Snapshot(
                editor_core::SnapshotError::ProductRead { .. }
            ))
        ),
        "a slot reading no variable loads: {:?}",
        unminted.map(|l| l.product())
    );
    let inner = editor_core::persist::load(&swapped(&ser(d.output(p, 0).unwrap())), Tol::witness())
        .expect("a slot reading a body outside the world loads");
    let ev = run(&inner, &EvalOptions::default());
    assert!(
        matches!(
            editor_core::product(&inner, &ev, Tol::witness()),
            Err(editor_core::ProductError::ProductOutsideWorld { .. })
        ),
        "the gather refuses it"
    );
}

/// **A pick of a pick walks the piece the inner pick kept**: through a
/// copy of the bolt's pick, the bolt is a piece and the plate is not.
#[test]
fn a_pick_through_a_pick_walks_the_piece_it_kept() {
    let d = doc("dprime3-pick-pick");
    let (d, bolt) = block(d, [0.0; 2], 0.2, 1.0);
    let (d, plate) = beside(d, bolt, [2.0, 0.0, 0.0], 0.5, 0.2);
    let (d, seat) = put(
        d,
        Node::Assemble {
            members: spelled(&[bolt, plate]),
        },
    );
    let (d, place) = in_world(d, seat);
    let [bolt_var, plate_var] = [bolt, plate].map(|n| d.output(n, 0).unwrap());
    let pick = |at: RecipeNodeId, of: Vec<VarId>| {
        fixture::stood(BodyRead::plain(Operand::pick(Operand::Node(at), of)))
    };
    let (d, kept) = put(d, pick(place, vec![bolt_var]));
    let (d, again) = in_world(d, kept);
    let insert = |node| {
        apply(
            &d,
            &DocEdit::InsertNode {
                node: Box::new(node),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
    };
    let plate_through_bolt = insert(pick(again, vec![plate_var]));
    assert!(
        matches!(
            plate_through_bolt,
            Err(EditError::PickPath { at: Some(0), .. })
        ),
        "the plate is no piece of the bolt's copy: {:?}",
        plate_through_bolt.map(|a| a.record.minted)
    );
    // The bolt's own copy holds no `⊔`, so no step names a piece of it.
    let bolt_through_bolt = insert(pick(again, vec![bolt_var]));
    assert!(
        matches!(
            bolt_through_bolt,
            Err(EditError::PickPath { at: Some(0), .. })
        ),
        "the bolt's copy has no pieces: {:?}",
        bolt_through_bolt.map(|a| a.record.minted)
    );
}

/// **A pick of a `⊔` reading one body twice, by that body, is
/// ambiguous and refuses**: two pieces answer to the read.
#[test]
fn a_pick_by_a_read_the_assemble_reads_twice_refuses() {
    let d = doc("dprime3-pick-twice");
    let (d, a) = block(d, [0.0; 2], 0.5, 1.0);
    let (d, twice) = put(
        d,
        Node::Assemble {
            members: spelled(&[a, a]),
        },
    );
    let (d, place) = in_world(d, twice);
    let a_var = d.output(a, 0).unwrap();
    let picked = apply(
        &d,
        &DocEdit::InsertNode {
            node: Box::new(fixture::stood(BodyRead::plain(Operand::pick(
                Operand::Node(place),
                vec![a_var],
            )))),
            fresh: Vec::new(),
        },
        Tol::witness(),
    );
    assert!(
        matches!(picked, Err(EditError::PickPath { at: Some(0), .. })),
        "two pieces answer to the read: {:?}",
        picked.map(|a| a.record.minted)
    );
}

/// **A pick into an instance's part is the evaluation's to answer**: the
/// edit door reads nothing across the seam (`DocEdit::UpdateReference`),
/// so a path naming no piece of the part is admitted and refuses at
/// evaluation, typed.
#[test]
fn a_pick_into_a_part_naming_no_piece_refuses_at_evaluation() {
    let part = doc("dprime3-pick-part");
    let (part, bolt) = block(part, [0.0; 2], 0.2, 1.0);
    let (part, bolt) = in_world(part, bolt);
    let part = set_product(&part, Some(Operand::Node(bolt)));
    let mut store = fixture::resolver::PartStore::default();
    let part_ref = store.insert(part, Tol::witness());
    let host = doc("dprime3-pick-part-host");
    let (host, inst) = put(
        host,
        Node::instantiate_part(
            part_ref,
            Operand::Var(VarId::WORLD),
            editor_core::stand().bundle(),
        ),
    );
    let (host, read) = put(
        host,
        fixture::stood(BodyRead::plain(Operand::pick(
            Operand::Node(inst),
            vec![VarId::WORLD],
        ))),
    );
    let ev = run(&host, &fixture::resolver::with_resolver(store));
    assert!(
        matches!(
            ev.node_error(read).map(|e| &e.kind),
            Some(editor_core::NodeErrorKind::NoSuchPiece { .. })
        ),
        "a pick naming no piece of the part: {:?}",
        ev.node_error(read)
    );
}

/// **A pick of a copy is a reader of the copy's source** (VARIABLES VR4):
/// a placement reads `pick(place, [bolt])` of the copy of `bolt ⊔ plate`;
/// redefining that copy's source `T` onto `bolt ∪ plate` would leave the
/// pick walking through a `∪`, which no pick reads. The definition door
/// asks the load's own whole-document check, so it refuses with the
/// load's pick fault (first found by PR 6856's re-check, round 2).
#[test]
fn a_pick_of_a_copy_whose_source_is_redefined_onto_a_union() {
    let doc = doc("r2-pick-redefine");
    let (doc, bolt) = block(doc, [0.0; 2], 0.2, 1.0);
    let (doc, plate) = beside(doc, bolt, [2.0, 0.0, 0.0], 0.5, 0.2);
    let (doc, seat) = put(
        doc,
        Node::Assemble {
            members: spelled(&[bolt, plate]),
        },
    );
    let (doc, place) = put(doc, fixture::stood(seat));
    let bolt_var = doc.output(bolt, 0).unwrap();
    let (doc, _first) = put(
        doc,
        fixture::stood(BodyRead::plain(Operand::pick(
            Operand::Node(place),
            vec![bolt_var],
        ))),
    );
    let (doc, fused) = put(
        doc,
        Node::Union {
            members: spelled(&[bolt, plate]),
        },
    );
    let source = doc.copied_read(place).expect("a source");
    let doc = doc
        .apply(
            &editor_core::DocEdit::RenameVar {
                var: source.into(),
                name: Some(editor_core::VarName::from_static("T")),
            },
            Tol::witness(),
        )
        .unwrap()
        .doc;
    let got = doc
        .apply(
            &editor_core::DocEdit::DefineVar {
                var: source.into(),
                def: editor_core::VarDecl::source(Operand::Node(fused)),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .map(|a| a.doc);
    assert!(
        matches!(
            &got,
            Err(editor_core::EditError::SourceReaderRefused { reader, .. })
                if matches!(
                    **reader,
                    editor_core::PersistError::Snapshot(editor_core::SnapshotError::PickPath { .. })
                )
        ),
        "{:?}",
        got.map(|_| ())
    );
}

/// **A cut or a meet over a `⊔` holding a seat decides the seat as it
/// does over the seat alone**: `((bolt ⊔ plate) ⊔ c) − t`, `t` a pin
/// through the plate clear of the bolt's foot, and `((bolt ⊔ plate) ⊔
/// c) ∩ p`, `p` a post standing through the foot and up through `c`,
/// in both orders of the outer `⊔`, each hold the record of the bolt
/// standing on the plate that `(bolt ⊔ plate) − t` and `(bolt ⊔ plate)
/// ∩ p` hold, and the census at the boolean's door reports the same
/// row for it, between the bolt's piece and the plate's.
///
/// *Breaks if* the boolean refuses or panics where a piece's records
/// cite the census it ran over that piece's pieces, or no census at its
/// door reports the seat.
#[test]
fn a_boolean_over_a_nested_seat_decides_it_as_over_the_seat() {
    let (doc, seat, bolt, plate) = seat("dprime3-nested-seat");
    let (doc, c) = beside(doc, plate, [0.0, 0.0, 2.0], 0.05, 0.2);
    let (doc, t) = beside(doc, plate, [0.7, 0.7, -0.5], 0.1, 2.0);
    let (doc, p) = beside(doc, plate, [0.0, 0.0, 0.1], 0.1, 2.4);
    let (doc, seat_c) = assembled(doc, &[seat, c]);
    let (doc, c_seat) = assembled(doc, &[c, seat]);
    let mut doc = doc;
    let mut cuts = Vec::new();
    let mut meets = Vec::new();
    for from in [seat, seat_c, c_seat] {
        let (next, cut) = put(
            doc,
            Node::Subtract {
                from: from.into(),
                tool: t.into(),
            },
        );
        let (next, meet) = put(
            next,
            Node::Intersect {
                members: spelled(&[from, p]),
            },
        );
        doc = next;
        cuts.push(cut);
        meets.push(meet);
    }
    let ev = run(&doc, &EvalOptions::default());
    let gathers = editor_core::assemble_gathers(&doc, &ev, Tol::witness(), None);
    // Every row a census at `node`'s door reports, each cell's name as
    // its read holds it: a cut passes it on, and a meet's is read below
    // the meet.
    let rows = |node: RecipeNodeId| -> Vec<editor_core::AtRestRow> {
        let var = doc.output(node, 0).unwrap();
        gathers
            .iter()
            .filter(|g| g.var == var)
            .flat_map(|g| {
                g.gather
                    .as_ref()
                    .unwrap_or_else(|e| panic!("{node:?}'s census runs: {e:?}"))
                    .coincidences
                    .clone()
            })
            .map(|mut row| {
                for cell in &mut row.row.cells {
                    if let editor_core::NamedCell::Entity { name, input } = cell {
                        if cuts.contains(&node) {
                            let table = ev.table(*input).expect("the read's table");
                            assert!(table.lookup(name).is_some(), "the read's own: {name}");
                        } else {
                            assert_eq!(name.node, node, "the meet names its cells");
                            name.node = seat;
                        }
                    }
                }
                row
            })
            .collect()
    };
    // The records `node`'s body holds, as its value cites them.
    let records = |node: RecipeNodeId| {
        let value = ev
            .value(node)
            .unwrap_or_else(|| panic!("{node:?} evaluates: {:?}", ev.stand(node)));
        let ValuePayload::Boolean(editor_core::BooleanValue::Body { body, .. }) = &value.payload
        else {
            panic!("{node:?} makes a body: {:?}", value.payload);
        };
        value.carry.contacts(body.holding().records()).len()
    };
    let reads = [bolt, plate].map(|n| doc.output(n, 0).unwrap());
    for (op, nodes) in [("cut", &cuts), ("meet", &meets)] {
        let [alone, nested @ ..] = &nodes[..] else {
            unreachable!()
        };
        let seat_rows = rows(*alone);
        assert!(
            !seat_rows.is_empty(),
            "{op}: the seat alone reports its seat"
        );
        for row in &seat_rows {
            let between = [row.copies.0.var, row.copies.1.var];
            assert!(
                reads.iter().all(|r| between.contains(r)),
                "{op}: each row is between the bolt's piece and the plate's"
            );
        }
        let held = records(*alone);
        assert!(held > 0, "{op}: the seat alone holds its seat");
        for &node in nested {
            assert_eq!(
                solids(&body_of(&ev, node)),
                3,
                "{op}: the bolt, the plate and c"
            );
            assert_eq!(
                records(node),
                held,
                "{op} {node:?}: holds the seat's records"
            );
            assert_eq!(
                rows(node),
                seat_rows,
                "{op} {node:?}: reports the seat's row"
            );
        }
    }
}

/// **Each census row at a boolean's door is cited at its own seat
/// alone**, where the door's own census records beside one it ran over
/// a piece's pieces: `((bolt ⊔ plate) ⊔ nut) − t` and `(nut ⊔ (bolt ⊔
/// plate)) − t`, the nut standing on the plate clear of the bolt, cite
/// the bolt's seat by the nested census's rows and the nut's by the
/// cut's own, never one row for both. A family of such cuts,
/// `{k in row: row[k] − t}` over a row of `(bolt ⊔ plate) ⊔ c`, reports
/// the seat once per member, from the census each member ran over its
/// nested piece.
///
/// *Breaks if* the door numbers its own census rows over a nested
/// census's, or a family door's members' nested censuses go unreported.
#[test]
fn a_census_row_is_cited_only_at_its_own_seat() {
    let (doc, seat, bolt, plate) = seat("dprime3-census-rows");
    let (doc, nut) = beside(doc, plate, [0.6, 0.0, 0.2], 0.15, 0.3);
    let (doc, c) = beside(doc, plate, [0.0, 0.0, 2.0], 0.05, 0.2);
    let (doc, t) = beside(doc, plate, [0.7, 0.7, -0.5], 0.1, 2.0);
    let (doc, seat_nut) = assembled(doc, &[seat, nut]);
    let (doc, nut_seat) = assembled(doc, &[nut, seat]);
    let (doc, seat_c) = assembled(doc, &[seat, c]);
    let mut doc = doc;
    let mut cuts = Vec::new();
    for from in [seat_nut, nut_seat] {
        let (next, cut) = put(
            doc,
            Node::Subtract {
                from: from.into(),
                tool: t.into(),
            },
        );
        doc = next;
        cuts.push(cut);
    }
    let (doc, _, row) = fixture::row(doc, seat_c, ("k", 2), editor_core::TargetAxis::X, 10.0);
    let from = fixture::member_here(&doc, Operand::Node(row));
    let (doc, each) = put(
        doc,
        Node::Subtract {
            from,
            tool: t.into(),
        },
    );
    let doc = fixture::yielded(doc, each);
    let ev = run(&doc, &EvalOptions::default());

    // Which seat a point is at: the nut's foot, or the bolt's.
    let at = |[x, y, _]: [f64; 3]| {
        if (0.44..=0.76).contains(&x) && y.abs() <= 0.16 {
            "nut"
        } else if x.abs() <= 0.21 && y.abs() <= 0.21 {
            "bolt"
        } else {
            "elsewhere"
        }
    };
    for cut in cuts {
        let value = ev
            .value(cut)
            .unwrap_or_else(|| panic!("{cut:?} evaluates: {:?}", ev.stand(cut)));
        let ValuePayload::Boolean(editor_core::BooleanValue::Body { body, .. }) = &value.payload
        else {
            panic!("{cut:?} makes a body: {:?}", value.payload);
        };
        let raw = body.body();
        let points: std::collections::HashMap<_, _> = raw.vertex_points().collect();
        let point = |v| points[&v].to_array();
        let face = |f| -> Vec<[f64; 3]> {
            raw.vertex_points()
                .filter(|&(v, _)| raw.faces_of_vertex(v).is_some_and(|fs| fs.contains(&f)))
                .map(|(_, p)| p.to_array())
                .collect()
        };
        let edge = |e| {
            let (a, b) = raw.edge_vertices(e).expect("a record's edge is the body's");
            vec![point(a), point(b)]
        };
        let extent = |ps: &[[f64; 3]]| -> f64 {
            (0..3)
                .map(|k| {
                    let lo = ps.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min);
                    let hi = ps.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max);
                    hi - lo
                })
                .sum()
        };
        // A record is at the seat its smaller cell's centre is at.
        let seat_of = |kind: topo::ContactKind| {
            use topo::ContactKind as K;
            let (x, y) = match kind {
                K::VertexVertex(a, _) | K::VertexEdge(a, _) | K::VertexFace(a, _) => {
                    (vec![point(a)], Vec::new())
                }
                K::EdgeEdge(a, b) => (edge(a), edge(b)),
                K::EdgeFace(a, b) => (edge(a), face(b)),
                K::FaceFace(a, b) => (face(a), face(b)),
            };
            let small = if y.is_empty() || extent(&x) <= extent(&y) {
                x
            } else {
                y
            };
            let n = small.len() as f64;
            at(small.iter().fold([0.0; 3], |c, p| {
                [c[0] + p[0] / n, c[1] + p[1] / n, c[2] + p[2] / n]
            }))
        };
        // The value lists every row its records cite, a census's among
        // them.
        let listed = &value.coincidences;
        let records = value.carry.contacts(body.holding().records()).into_owned();
        let mut cited: std::collections::BTreeMap<u32, std::collections::BTreeSet<&str>> =
            Default::default();
        for (record, kind) in records.rows().iter().zip(records.kinds()) {
            for backing in record.cites.iter() {
                let topo::Backing::Decided(k) = backing else {
                    continue;
                };
                let row = listed.get(k as usize).unwrap_or_else(|| {
                    panic!("{cut:?}: a record cites row {k} of {} listed", listed.len())
                });
                if row.site == topo::DecisionSite::CensusAtRest {
                    cited.entry(k).or_default().insert(seat_of(kind));
                }
            }
        }
        for (k, seats) in &cited {
            assert!(
                seats.len() == 1 && !seats.contains("elsewhere"),
                "{cut:?}: census row {k} is cited at one seat, not {seats:?}"
            );
        }
        let seats: std::collections::BTreeSet<&str> = cited.values().flatten().copied().collect();
        assert_eq!(
            seats,
            ["bolt", "nut"].into(),
            "{cut:?}: the bolt's seat and the nut's are each cited by a census row: {cited:?}"
        );
    }

    let gathers = editor_core::assemble_gathers(&doc, &ev, Tol::witness(), None);
    let var = doc.output(each, 0).unwrap();
    let reads = [bolt, plate].map(|n| doc.output(n, 0).unwrap());
    let rows: Vec<editor_core::AtRestRow> = gathers
        .iter()
        .filter(|g| g.var == var)
        .flat_map(|g| {
            g.gather
                .as_ref()
                .unwrap_or_else(|e| panic!("the family's censuses run: {e:?}"))
                .coincidences
                .clone()
        })
        .collect();
    assert!(
        !rows.is_empty() && rows.len().is_multiple_of(2),
        "the family reports the seat in each of its two members: {} rows",
        rows.len()
    );
    for row in &rows {
        let between = [row.copies.0.var, row.copies.1.var];
        assert!(
            reads.iter().all(|r| between.contains(r)),
            "each family row is between the bolt's piece and the plate's"
        );
    }
}

/// **A meeting with a picked piece is named by the pick** (D10
/// `[assertions]`): a block resting on the plate of a copy of
/// `bolt ⊔ plate`, assembled beside a pick of that copy's plate, meets
/// it at one row of the outer `⊔`. The pick is the arrival, so the row's
/// cell on the plate names the pick's read and its name down the pick's
/// path. The seat's own meeting is the seat's, reported once, at the
/// seat: neither the copy nor the pick of it reports it again.
///
/// *Breaks if* a cell of a picked piece is named through the copy or the
/// product rather than the pick it entered by, or if a pick of a copy of
/// a `⊔` reports that `⊔`'s meeting a second time.
#[test]
fn a_meeting_with_a_picked_piece_is_named_by_the_pick() {
    let (doc, seat, _, plate) = seat("dprime3-pick-meets");
    let (doc, placed) = in_world(doc, seat);
    let (doc, rest) = beside(doc, placed, [0.6, 0.6, 0.2], 0.2, 0.3);
    let plate_var = doc.output(plate, 0).unwrap();
    let members = Bodies::spelled(vec![
        BodyRead::plain(Operand::pick(Operand::Node(placed), vec![plate_var])),
        rest.into(),
    ]);
    let (doc, both) = put(doc, Node::Assemble { members });
    let doc = set_product(&doc, Some(Operand::Node(both)));
    let ev = run(&doc, &EvalOptions::default());
    let product = editor_core::product_recorded(&doc, &ev, Tol::witness()).expect("it gathers");
    let [row] = &product.coincidences[..] else {
        panic!(
            "the rest on the plate is the outer `⊔`'s one row: {:?}",
            product.coincidences
        );
    };
    let picked = [row.copies.0.var, row.copies.1.var]
        .into_iter()
        .find(|&var| doc.pick(var).is_some())
        .unwrap_or_else(|| panic!("one arrival is the pick: {:?}", row.copies));
    assert_eq!(
        doc.pick(picked).map(|pick| pick.of.clone()),
        Some(vec![plate_var]),
        "the pick reads the plate's piece"
    );
    let on_pick: Vec<_> = row
        .row
        .cells
        .iter()
        .filter_map(|cell| match cell {
            editor_core::NamedCell::Entity { input, name } if *input == picked => Some(name),
            _ => None,
        })
        .collect();
    assert!(
        !on_pick.is_empty(),
        "the row names a cell through the pick: {:?}",
        row.row
    );
    // The pick's name for a cell is the copy's, read down the pick's
    // path: the copy's name with the seat's key for the plate's read
    // taken off.
    let copy = ev
        .table(doc.output(placed, 0).unwrap())
        .expect("the copy's table");
    for name in on_pick {
        let held = copy
            .iter()
            .filter(|(held, _)| {
                matches!(
                    held.path.as_slice(),
                    [RoleSeg::From { read, of }] if *read == plate_var && &**of == name
                )
            })
            .count();
        assert_eq!(
            held, 1,
            "{name:?} is the plate's name as the pick reads it off the copy"
        );
    }
    assert_eq!(
        unproven(&doc, &ev),
        2,
        "the seat's meeting once, at the seat, and the rest once, at the outer `⊔`"
    );
}

/// **Inside an arrival no door censused, the census decides nothing and
/// confirms what the arrival carries** (D10 `[assertions]`): two blocks
/// meeting along one vertical edge unite as two solids, and the union
/// records their touch. Assembled beside a far block, that union is one
/// arrival: the census at the `⊔` confirms its records and finds nothing
/// to report inside it, mints no row of its own there, and the at-rest
/// check is quiet. The union's rows are its own door's, reported at the
/// union, and none is reported again against the `⊔`'s copies.
///
/// *Breaks if* the census decides a meeting inside one arrival (a row of
/// its own between the union's solids), reports a carried record's touch
/// as a finding, or the lint reports the union's rows a second time at
/// the `⊔`.
#[test]
fn inside_an_uncensused_arrival_the_census_confirms_its_records() {
    let d = doc("dprime3-edge-union");
    let (d, a) = block(d, [0.0; 2], 0.5, 1.0);
    let (d, b) = beside(d, a, [1.0, 1.0, 0.0], 0.5, 1.0);
    let (d, united) = put(
        d,
        Node::Union {
            members: spelled(&[a, b]),
        },
    );
    let (d, copy) = in_world(d, united);
    let (d, far) = block(d, [10.0, 0.0], 0.3, 0.3);
    let (d, far) = in_world(d, far);
    let (d, both) = assembled(d, &[copy, far]);
    let d = set_product(&d, Some(Operand::Node(both)));
    let ev = run(&d, &EvalOptions::default());
    assert_eq!(
        solids(&body_of(&ev, united)),
        2,
        "the edge keeps two solids"
    );
    let product = editor_core::product_recorded(&d, &ev, Tol::witness()).expect("it gathers");
    let contacts = product.contacts();
    assert!(
        !contacts.is_empty()
            && contacts.rows().iter().all(|record| record
                .cites
                .iter()
                .all(|backing| matches!(backing, topo::Backing::Carried { .. }))),
        "the union's touch is carried in, the union's records: {contacts:?}"
    );
    assert!(
        product.census.is_empty() && product.coincidences.is_empty(),
        "nothing decided or found inside the arrival: {:?} {:?}",
        product.census,
        product.coincidences
    );
    let report = editor_core::run_checks(
        &d,
        &ev,
        &editor_core::ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the checks run");
    assert!(
        report
            .findings
            .iter()
            .all(|f| f.check != editor_core::CheckId::AtRest),
        "the at-rest check is quiet: {report}"
    );
    let rows: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.check == editor_core::CheckId::UnprovenCoincidence)
        .map(|f| &f.subject)
        .collect();
    assert!(
        !rows.is_empty()
            && rows
                .iter()
                .all(|&subject| *subject == editor_core::FindingSubject::Node(united)),
        "the touch is the union's row, reported at the union alone: {report}"
    );
}
