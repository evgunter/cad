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

use std::sync::Arc;

use crate::fixture;
use editor_core::{
    Bodies, BodyRead, DocEdit, DocumentId, EditError, EvalOptions, Evaluation, Node, Operand,
    ProfileDoc, RecipeNodeId, RoleSeg, SplitHalf, ValuePayload, VarId, apply,
};
use fixture::{len, on_frame, run, square};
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

fn spelled(reads: &[RecipeNodeId]) -> Bodies<BodyRead<editor_core::Formula>> {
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
            ev.result(node)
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
            .map(|f| (f.check, f.subject))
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
        ev.result(none)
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
        assert_eq!(solids(&body), 2, "{:?}", ev.result(node));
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
        ev.result(cut)
    );
    let body = body_of(&ev, capped);
    assert_eq!(solids(&body), 1, "{:?}", ev.result(capped));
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
        panic!("the union builds: {:?}", ev.result(kept))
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
        editor_core::evaluate::<f64>(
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
        &editor_core::Frame::translation([5.0, 0.0, 0.0]),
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
    let d = set_product(&d, Some(Operand::Node(copy)));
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
    // Every row a census at `node`'s door reports, each cell's name
    // read below the node that minted it.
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
                    if let editor_core::NamedCell::Entity { name, .. } = cell {
                        assert_eq!(name.node, node, "the boolean names its cells");
                        name.node = seat;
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
            .unwrap_or_else(|| panic!("{node:?} evaluates: {:?}", ev.result(node)));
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
            .unwrap_or_else(|| panic!("{cut:?} evaluates: {:?}", ev.result(cut)));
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

/// Review probe (B): every `Decided(k)` resolves on its value's list to
/// the census row of the seat that minted it, between the arrivals that
/// decided it, across nestings, a fold, a copy, a family and the
/// census products.
#[test]
fn probe_b_every_citation_names_its_row() {
    use std::collections::{BTreeMap, BTreeSet};
    let (doc, seat, bolt, plate) = seat("probe-b-cites");
    let (doc, nut) = beside(doc, plate, [0.6, 0.0, 0.2], 0.15, 0.3);
    let (doc, c) = beside(doc, plate, [0.0, 0.0, 2.0], 0.05, 0.2);
    // Flush with the plate's top and bottom: the plate's piece decides rows.
    let (doc, t) = beside(doc, plate, [0.9, 0.9, 0.0], 0.2, 0.2);
    let (doc, seat_nut) = assembled(doc, &[seat, nut]);
    let (doc, nut_seat) = assembled(doc, &[nut, seat]);
    let (doc, bn) = assembled(doc, &[bolt, nut]);
    let (doc, p_bn) = assembled(doc, &[plate, bn]);
    let (doc, seat_c) = assembled(doc, &[seat, c]);
    let (doc, three) = assembled(doc, &[seat_nut, c]);
    let (doc, fold) = put(
        doc,
        Node::Union {
            members: spelled(&[seat, nut, c]),
        },
    );
    let mut doc = doc;
    let mut cut_of = BTreeMap::new();
    for from in [seat, seat_nut, nut_seat, p_bn, seat_c, three] {
        let (next, cut) = put(
            doc,
            Node::Subtract {
                from: from.into(),
                tool: t.into(),
            },
        );
        doc = next;
        cut_of.insert(from, cut);
    }
    let (doc, row) = {
        let (doc, _, row) =
            fixture::row(doc, seat_nut, ("k", 2), editor_core::TargetAxis::X, 10.0);
        (doc, row)
    };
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
    let var = |n: RecipeNodeId| doc.output(n, 0).unwrap();
    let set = |ns: &[RecipeNodeId]| ns.iter().map(|&n| var(n)).collect::<BTreeSet<VarId>>();
    // node -> seat -> the reads the deciding census's row is between.
    let mut expect: BTreeMap<RecipeNodeId, BTreeMap<&str, BTreeSet<VarId>>> = BTreeMap::new();
    let both = |pairs: &[(&'static str, BTreeSet<VarId>)]| pairs.iter().cloned().collect();
    expect.insert(seat, both(&[("bolt", set(&[bolt, plate]))]));
    expect.insert(seat_nut, both(&[("nut", set(&[seat, nut]))]));
    expect.insert(nut_seat, both(&[("nut", set(&[nut, seat]))]));
    expect.insert(bn, both(&[]));
    expect.insert(p_bn, both(&[("bolt", set(&[plate, bn])), ("nut", set(&[plate, bn]))]));
    expect.insert(seat_c, both(&[]));
    expect.insert(three, both(&[]));
    expect.insert(cut_of[&seat], both(&[("bolt", set(&[bolt, plate]))]));
    for from in [seat_nut, seat_c, three] {
        let mut m = both(&[("bolt", set(&[bolt, plate]))]);
        if from != seat_c {
            m.insert("nut", set(&[seat, nut]));
        }
        expect.insert(cut_of[&from], m);
    }
    expect.insert(
        cut_of[&nut_seat],
        both(&[("bolt", set(&[bolt, plate])), ("nut", set(&[nut, seat]))]),
    );
    expect.insert(
        cut_of[&p_bn],
        both(&[("bolt", set(&[plate, bn])), ("nut", set(&[plate, bn]))]),
    );
    let at = |[x, y, _]: [f64; 3]| {
        if (0.44..=0.76).contains(&x) && y.abs() <= 0.16 {
            "nut"
        } else if x.abs() <= 0.21 && y.abs() <= 0.21 {
            "bolt"
        } else {
            "elsewhere"
        }
    };
    let seat_of = |raw: &topo::Body<f64>, kind: topo::ContactKind| -> &'static str {
        use topo::ContactKind as K;
        let points: std::collections::HashMap<_, _> = raw.vertex_points().collect();
        let point = |v| points[&v].to_array();
        let face = |f| -> Vec<[f64; 3]> {
            raw.vertex_points()
                .filter(|&(v, _)| raw.faces_of_vertex(v).is_some_and(|fs| fs.contains(&f)))
                .map(|(_, p)| p.to_array())
                .collect()
        };
        let edge = |e| {
            let (a, b) = raw.edge_vertices(e).unwrap();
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
    let inputs = |row: &editor_core::coincide::NamedCoincidence| -> BTreeSet<VarId> {
        row.cells
            .iter()
            .filter_map(|c| match c {
                editor_core::coincide::NamedCell::Entity { input, .. } => Some(*input),
                _ => None,
            })
            .collect()
    };
    let mut bad: Vec<String> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut check_value = |label: String,
                           value: &editor_core::NodeValue<f64>,
                           want: Option<&BTreeMap<&str, BTreeSet<VarId>>>| {
        let Some(Some(body)) = value.payload.one_body() else {
            return;
        };
        let raw = body.body();
        let records = value.carry.contacts(body.holding().records()).into_owned();
        let listed = &value.coincidences;
        let mut census_cited: BTreeMap<u32, usize> = BTreeMap::new();
        let mut order: Vec<u32> = Vec::new();
        for (record, kind) in records.rows().iter().zip(records.kinds()) {
            for backing in record.cites.iter() {
                let topo::Backing::Decided(k) = backing else {
                    continue;
                };
                let Some(row) = listed.get(k as usize) else {
                    bad.push(format!("{label}: cites {k} of {}", listed.len()));
                    continue;
                };
                if row.site != topo::DecisionSite::CensusAtRest {
                    continue;
                }
                *census_cited.entry(k).or_default() += 1;
                order.push(k);
                let s = seat_of(raw, kind);
                let got = inputs(row);
                match want.map(|w| w.get(s)) {
                    Some(Some(w)) if *w == got => {}
                    Some(w) => bad.push(format!(
                        "{label}: row {k} at seat {s} is between {got:?}, want {w:?}"
                    )),
                    None => {}
                }
            }
        }
        let census_rows: Vec<usize> = listed
            .iter()
            .enumerate()
            .filter(|(_, r)| r.site == topo::DecisionSite::CensusAtRest)
            .map(|(i, _)| i)
            .collect();
        seen.push(format!(
            "{label}: {} rows, census rows at {census_rows:?}, cited {census_cited:?}, order {order:?}",
            listed.len()
        ));
        if let Some(w) = want {
            for (s, _) in w {
                let hit = records.kinds().zip(records.rows()).any(|(kind, r)| {
                    seat_of(raw, kind) == *s
                        && r.cites.iter().any(|b| matches!(b, topo::Backing::Decided(k)
                            if listed.get(k as usize).is_some_and(|row| row.site == topo::DecisionSite::CensusAtRest)))
                });
                if !hit {
                    bad.push(format!("{label}: no census-cited record at seat {s}"));
                }
            }
        }
    };
    for id in doc.ids() {
        match ev.result(id) {
            Some(editor_core::NodeResult::Ok(value)) => {
                check_value(format!("{id:?}"), value, expect.get(&id))
            }
            Some(editor_core::NodeResult::Members(family)) => {
                for (i, (_, member)) in family.members.members.iter().enumerate() {
                    let want = (id == each).then(|| expect.get(&cut_of[&seat_nut])).flatten();
                    check_value(format!("{id:?}[{i}]"), member, want);
                }
            }
            _ => {}
        }
    }
    let _ = (fold, row);
    // The census products.
    for g in editor_core::assemble_gathers(&doc, &ev, Tol::witness(), None) {
        let Ok(product) = g.gather.as_ref() else {
            bad.push(format!("gather {:?} refused", g.var));
            continue;
        };
        let raw: &topo::Body<f64> = std::ops::Deref::deref(&product.body);
        let records = product.contacts();
        for (record, kind) in records.rows().iter().zip(records.kinds()) {
            for backing in record.cites.iter() {
                let topo::Backing::Decided(k) = backing else {
                    continue;
                };
                let Some(row) = product.coincidences.get(k as usize) else {
                    bad.push(format!("gather {:?}: cites {k} of {}", g.var, product.coincidences.len()));
                    continue;
                };
                let between: BTreeSet<VarId> = [row.copies.0.var, row.copies.1.var].into();
                seen.push(format!(
                    "gather {:?}: row {k} {:?} seat {} between {between:?}",
                    g.var,
                    row.row.site,
                    seat_of(raw, kind)
                ));
                if row.row.site != topo::DecisionSite::CensusAtRest {
                    bad.push(format!("gather {:?}: row {k} is {:?}", g.var, row.row.site));
                }
                if inputs(&row.row) != between {
                    bad.push(format!(
                        "gather {:?}: row {k} named {:?} but between {between:?}",
                        g.var,
                        inputs(&row.row)
                    ));
                }
            }
        }
    }
    for s in &seen {
        println!("{s}");
    }
    println!("vars: bolt {:?} plate {:?} nut {:?} seat {:?} bn {:?}", var(bolt), var(plate), var(nut), var(seat), var(bn));
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Review probe (B), claim 4: the `unproven-coincidence` findings over
/// world `⊔`s of several resting pairs, printed for a base/head diff.
#[test]
fn probe_b_unproven_counts() {
    let report = |label: &str, doc: &ProfileDoc| {
        let ev = run(doc, &EvalOptions::default());
        let checks = editor_core::run_checks(
            doc,
            &ev,
            &editor_core::ChecksConfig::default(),
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .expect("the checks run");
        let mut lines: Vec<String> = checks
            .findings
            .iter()
            .filter(|f| f.check == editor_core::CheckId::UnprovenCoincidence)
            .map(|f| format!("{:?} {:?}", f.subject, f.evidence))
            .collect();
        lines.sort();
        println!("PROBE4 {label}: {} unproven", lines.len());
        for l in lines {
            println!("PROBE4 {label}:   {l}");
        }
    };
    for product in [true, false] {
        let (flat, [p, b, n]) = seat_and_nut("probe-b-flat");
        let (flat, top) = beside(flat, p, [0.6, 0.0, 0.5], 0.1, 0.2);
        let (flat, top) = in_world(flat, top);
        let (flat, four) = assembled(flat, &[p, b, n, top]);
        let flat = set_product(&flat, product.then_some(Operand::Node(four)));
        report(&format!("flat4 product={product}"), &flat);

        let (nested, [p, b, n]) = seat_and_nut("probe-b-nested");
        let (nested, inner) = assembled(nested, &[p, b]);
        let (nested, outer) = assembled(nested, &[inner, n]);
        let nested = set_product(&nested, product.then_some(Operand::Node(outer)));
        report(&format!("nested product={product}"), &nested);

        let (cut, [p, b, n]) = seat_and_nut("probe-b-cut");
        let (cut, inner) = assembled(cut, &[p, b]);
        let (cut, outer) = assembled(cut, &[inner, n]);
        let (cut, t) = beside(cut, p, [0.9, 0.9, 0.0], 0.2, 0.2);
        let (cut, t) = in_world(cut, t);
        let (cut, minus) = put(
            cut,
            Node::Subtract {
                from: outer.into(),
                tool: t.into(),
            },
        );
        let cut = set_product(&cut, product.then_some(Operand::Node(minus)));
        report(&format!("cut product={product}"), &cut);
    }
}
