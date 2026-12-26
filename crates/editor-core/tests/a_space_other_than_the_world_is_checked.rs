//! **A space other than the world is checked as the world is** (DESIGN
//! `[assertions]`: "a finding belongs to the `⊔` whose census decided it
//! and is reported once there, however many times its body is placed or
//! read, and a `⊔` the product does not read is checked all the same").
//!
//! Each document here holds a pair of blocks assembled in a new space,
//! read by nothing, beside a world whose own product is clean. The pair
//! overlaps, or stands inside the sliver band, which the census cannot
//! look at. Its findings are asked for in the document itself, and where
//! the document is a part: placed once and twice, standing in a space of
//! its host that no `⊔` reads, and read by a boolean.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::resolver::{PartStore, with_resolver};
use crate::fixture::{insert, len, on_frame, pin, square, step};
use crate::intent_s5_b_interference::{gap_at_copies, minus_x, plus_x};
use editor_core::{
    AssertionRelation, AtRestEvidence, Bodies, BodyRead, CarriedAtRestFinding, CarriedInterference,
    CheckEvidence, CheckFinding, DocEdit, EvalOptions, FindingSubject, Node, Operand, ProfileDoc,
    RecipeNodeId, VarId,
};
use geom_core::Tol;

/// [`loose_block`], its copy read by the world's `⊔`.
fn block(
    doc: ProfileDoc,
    at: (f64, f64),
    h: f64,
    height: f64,
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, body, copy) = loose_block(doc, at, h, height);
    (crate::fixture::assemble_world_copies(doc), body, copy)
}

/// A block on a square of half-side `h` at `x`, `height` tall, its copy
/// in the world `z` up and read by nothing: its body and its placement.
fn loose_block(
    doc: ProfileDoc,
    (x, z): (f64, f64),
    h: f64,
    height: f64,
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(x, 0.0, h)],
    );
    let (doc, body) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(height),
            slide: editor_core::straight(),
        },
    );
    let up = editor_core::test_support::shift([0.0, 0.0, z]);
    let (doc, copy) = editor_core::test_support::in_world(doc, body, &up, Tol::witness());
    (doc, body, copy)
}

/// `placement`, its bundle kept, moved into `space`.
fn into_space(doc: ProfileDoc, placement: RecipeNodeId, space: VarId) -> ProfileDoc {
    step(
        doc,
        DocEdit::SetParam {
            node: placement,
            slot: editor_core::SlotId::Operand(editor_core::OperandSlot::Space),
            value: editor_core::SlotValue::Read(Operand::Var(space)),
            fresh: Vec::new(),
        },
    )
    .0
}

/// A pair of blocks in a new space: a unit block, and a smaller one whose
/// −x wall stands at `x` against the first's +x wall at 0.5.
struct Pair {
    doc: ProfileDoc,
    /// The blocks' bodies and placements.
    bodies: [RecipeNodeId; 2],
    copies: [RecipeNodeId; 2],
    /// The read of the space's `⊔`.
    read: VarId,
}

/// `doc` with a [`Pair`] assembled in a new space; the product is still
/// the world's copies.
fn pair(doc: ProfileDoc, x: f64) -> Pair {
    let (doc, a, p) = block(doc, (0.0, 0.0), 0.5, 1.0);
    let (doc, b, q) = block(doc, (x + 0.3, 0.25), 0.3, 0.5);
    let (doc, space) = insert(doc, Node::Space);
    let space = doc.output(space, 0).expect("a space");
    let doc = into_space(into_space(doc, p, space), q, space);
    let doc = crate::fixture::assemble_world_copies(doc);
    let members = [p, q]
        .map(|copy| BodyRead::plain(Operand::Var(doc.output(copy, 0).expect("a copy"))))
        .to_vec();
    let (doc, group) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(members),
        },
    );
    Pair {
        read: doc.output(group, 0).expect("the `⊔`'s body"),
        doc,
        bodies: [a, b],
        copies: [p, q],
    }
}

/// A document of one clean block in the world, and a [`Pair`] at `x` in
/// a space beside it.
fn beside_a_clean_world(label: &str, x: f64) -> Pair {
    let doc = ProfileDoc::empty_derived(label, Tol::witness());
    let (doc, ..) = block(doc, (50.0, 0.0), 0.5, 1.0);
    pair(doc, x)
}

/// Overlapping by 0.05.
const OVERLAPS: f64 = 0.45;

/// Three ε apart, inside the sliver band.
fn in_band() -> f64 {
    0.5 + 3.0 * Tol::witness().eps()
}

fn at_rest(doc: &ProfileDoc, opts: &EvalOptions) -> Vec<CheckFinding> {
    crate::fixture::at_rest(doc, &crate::fixture::run(doc, opts)).expect("the check runs")
}

fn overlap(finding: &CheckFinding) -> &CarriedInterference {
    match &finding.evidence {
        CheckEvidence::CarriedInterference { finding } => finding,
        other => panic!("the part's overlap: {other:?}"),
    }
}

fn unread(finding: &CheckFinding) -> &CarriedAtRestFinding {
    match &finding.evidence {
        CheckEvidence::AtRest {
            evidence: AtRestEvidence::Carried(row),
        } => row,
        other => panic!("what the part could not look at: {other:?}"),
    }
}

/// A resolver holding `part`, and its reference.
fn held(part: &ProfileDoc) -> (editor_core::DocRef, EvalOptions) {
    let mut store = PartStore::new();
    let part = store.insert(part.clone(), Tol::witness());
    (part, with_resolver(store))
}

/// **Every host of a part reports what the part's space holds, once, as
/// the part's.** Hosts: one copy in the world; two, the second 9 m off;
/// one in a new space, which neither the product nor a `⊔` reads, beside
/// a clean world block; and one that a union with a far block reads, the
/// union the product. Each reports the overlap, or the pair the census
/// could not look at, exactly once: verbatim, against the first instance,
/// by the route through it, a could-not-look finding by the space's `⊔`.
///
/// *Breaks if* a host reads its parts' findings off the bodies that its
/// own `⊔`s or product gather: the last two then report nothing.
#[test]
fn a_host_reports_what_its_parts_space_holds_once_wherever_the_part_stands() {
    for (kind, x) in [("overlap", OVERLAPS), ("in-band", in_band())] {
        let part = beside_a_clean_world(&format!("space-part-{kind}"), x);
        let own = at_rest(&part.doc, &EvalOptions::default());
        let [own] = own.as_slice() else {
            panic!("{kind}: the part reports its space's pair once: {own:?}")
        };
        assert_eq!(
            own.subject,
            FindingSubject::Census { read: part.read },
            "{kind}: under the space's `⊔`"
        );
        let (part_ref, opts) = held(&part.doc);
        let empty = |host: &str| {
            ProfileDoc::empty_derived(&format!("space-host-{kind}-{host}"), Tol::witness())
        };
        let instance = |doc| insert(doc, crate::fixture::mated_instance(part_ref));

        let (once, once_id) = instance(empty("once"));
        let once = pin(once, once_id, &geom_core::RigidMotion::identity(), &opts);
        let once = crate::fixture::assemble_world_copies(once);

        let (twice, twice_id) = instance(once.clone());
        let twice = pin(
            twice,
            twice_id,
            &editor_core::test_support::shift([0.0, 9.0, 0.0]),
            &opts,
        );
        let twice = crate::fixture::assemble_world_copies(twice);

        let (unread_host, ..) = block(empty("unread"), (0.0, 0.0), 0.5, 1.0);
        let (unread_host, unread_id) = instance(unread_host);
        let (unread_host, _) = crate::fixture::into_new_space(unread_host, unread_id);

        let (union, _, far) = block(once.clone(), (-50.0, 0.0), 0.5, 1.0);
        let members = [once_id, far]
            .map(|n| BodyRead::plain(Operand::Var(union.output(n, 0).unwrap())))
            .to_vec();
        let (union, joined) = insert(
            union,
            Node::Union {
                members: Bodies::spelled(members),
            },
        );
        let (union, _) = step(
            union,
            DocEdit::SetProduct {
                product: Some(Operand::output(joined, 0)),
            },
        );

        for (host, doc, through) in [
            ("once", once, once_id),
            ("twice", twice, once_id),
            ("unread", unread_host, unread_id),
            ("union", union, once_id),
        ] {
            let found = at_rest(&doc, &opts);
            let [found] = found.as_slice() else {
                panic!("{kind}, {host}: the part's finding, once: {found:#?}")
            };
            assert_eq!(
                found.subject,
                FindingSubject::Node(through),
                "{kind}, {host}"
            );
            let route = match &own.evidence {
                CheckEvidence::Interference { finding } => {
                    let carried = overlap(found);
                    assert_eq!(&carried.finding, &**finding, "{host}: verbatim");
                    assert_eq!(carried.read, part.read, "{host}: by the space's `⊔`");
                    &carried.route
                }
                CheckEvidence::AtRest { evidence } => {
                    let carried = unread(found);
                    assert_eq!(&carried.finding, evidence, "{host}: verbatim");
                    assert_eq!(carried.read, part.read, "{host}: by the space's `⊔`");
                    &carried.route
                }
                other => panic!("{other:?}"),
            };
            assert_eq!(
                (route.through, route.of, route.via.len()),
                (through, part.doc.id(), 0),
                "{kind}, {host}"
            );
        }
    }
}

/// **Two spaces of a part are two findings in its host**, told apart by
/// the `⊔` each is of, though each pair is one shape: and the document
/// two up reports the same two, by the whole route.
///
/// *Breaks if* a could-not-look finding crosses without its `⊔`.
#[test]
fn a_parts_two_spaces_are_told_apart_in_every_document_above() {
    let one = beside_a_clean_world("two-spaces-part", in_band());
    let two = pair(one.doc, in_band());
    let reads = vec![one.read, two.read];
    let (part, opts) = held(&two.doc);
    let mid = ProfileDoc::empty_derived("two-spaces-mid", Tol::witness());
    let (mid, inner) = insert(mid, crate::fixture::mated_instance(part));
    let mid = pin(mid, inner, &geom_core::RigidMotion::identity(), &opts);
    let mid = crate::fixture::assemble_world_copies(mid);
    let mut store = PartStore::new();
    store.insert(two.doc.clone(), Tol::witness());
    let mid_ref = store.insert(mid.clone(), Tol::witness());
    let deep = with_resolver(store);
    let top = ProfileDoc::empty_derived("two-spaces-top", Tol::witness());
    let (top, outer) = insert(top, crate::fixture::mated_instance(mid_ref));
    let (top, _) = crate::fixture::into_new_space(top, outer);
    let (top, ..) = block(top, (0.0, 0.0), 0.5, 1.0);
    for (doc, opts, through, via) in [
        (&mid, &opts, inner, vec![]),
        (&top, &deep, outer, vec![inner]),
    ] {
        let found = at_rest(doc, opts);
        let rows: Vec<_> = found.iter().map(unread).collect();
        assert_eq!(rows.iter().map(|r| r.read).collect::<Vec<_>>(), reads);
        for row in rows {
            let hops: Vec<_> = row.route.via.iter().map(|hop| hop.node.id()).collect();
            assert_eq!((row.route.through, hops), (through, via.clone()));
        }
        assert_ne!(
            found[0].to_string(),
            found[1].to_string(),
            "the sentence says which"
        );
    }
}

/// **The part's own assertion quiets its space's overlap, in the part
/// and in a host that does not read it.**
///
/// *Breaks if* an overlap in a space crosses without the verdict of the
/// part's assertions.
#[test]
fn a_parts_assertion_in_its_space_quiets_the_finding_in_every_host() {
    let part = beside_a_clean_world("quiet-space-part", OVERLAPS);
    let [a, b] = part.bodies;
    let [p, q] = part.copies;
    let walls = (plus_x(&part.doc, a), minus_x(&part.doc, b));
    let (doc, assertion) = gap_at_copies(
        part.doc,
        (p, walls.0),
        (q, walls.1),
        AssertionRelation::AtMost,
        -0.01,
    );
    let quiet = |found: &[CheckFinding]| found.iter().map(|f| f.quiet).collect::<Vec<_>>();
    assert_eq!(
        quiet(&at_rest(&doc, &EvalOptions::default())),
        [Some(assertion)],
        "in the part"
    );
    let (part_ref, opts) = held(&doc);
    let host = ProfileDoc::empty_derived("quiet-space-host", Tol::witness());
    let (host, ..) = block(host, (0.0, 0.0), 0.5, 1.0);
    let (host, id) = insert(host, crate::fixture::mated_instance(part_ref));
    let (host, _) = crate::fixture::into_new_space(host, id);
    assert_eq!(
        quiet(&at_rest(&host, &opts)),
        [Some(assertion)],
        "in the host"
    );
}

/// **A boolean over an instance reports its part's findings once, and so
/// does an instance that several nodes read.** A part holds an
/// overlapping, or an in-band, pair in a space beside its clean product,
/// or in its product. It stands in a host once, read by a union with a
/// far block, by a cut whose tool nicks a corner clear of the pair, by a
/// `⊔` beside the union, or by all three. The part's finding is reported
/// once each time, through the instance.
///
/// Where the pair is in the copy that the product's boolean reads, that
/// boolean's own census finds it again among its pieces and reports it
/// under its own read
/// (`work/atrest/a-cut-of-an-instances-copy-reports-its-census-row-in-the-parts-reads.md`).
///
/// *Breaks if* a host reads its parts' findings off the bodies that its
/// product and its `⊔`s gather, or reports a finding once for each value
/// it is reached through.
#[test]
fn a_parts_finding_is_reported_once_whichever_nodes_read_its_instance() {
    let in_product = |label: &str, x: f64| {
        let part = ProfileDoc::empty_derived(label, Tol::witness());
        let (part, ..) = block(part, (0.0, 0.0), 0.5, 1.0);
        block(part, (x + 0.3, 0.25), 0.3, 0.5).0
    };
    let space = |label: &str, x: f64| beside_a_clean_world(label, x).doc;
    // `(union, cut, assemble)`: a union refuses a copy whose own pieces
    // overlap, so the overlap in the product is read by no union.
    let every = [
        (true, false, false),
        (false, true, false),
        (true, false, true),
        (true, true, true),
    ];
    let no_union = [(false, true, false), (false, true, true)];
    // The part, the −x wall of its block in the product, and its readers.
    for (kind, part, wall, reads) in [
        ("overlap", space("read-overlap", OVERLAPS), 49.5, &every[..]),
        ("in-band", space("read-in-band", in_band()), 49.5, &every),
        (
            "overlap",
            in_product("read-own-overlap", OVERLAPS),
            -0.5,
            &no_union,
        ),
        (
            "in-band",
            in_product("read-own-in-band", in_band()),
            -0.5,
            &every,
        ),
    ] {
        let (part_ref, opts) = held(&part);
        for &(union, cut, assemble) in reads {
            let readers =
                format!("{kind} by {wall}: union {union}, cut {cut}, assemble {assemble}");
            let host = ProfileDoc::empty_derived(&readers, Tol::witness());
            let (host, id) = insert(host, crate::fixture::mated_instance(part_ref));
            let host = pin(host, id, &geom_core::RigidMotion::identity(), &opts);
            let (host, _, far) = loose_block(host, (-50.0, 0.0), 0.5, 1.0);
            let (host, tool, _) = loose_block(host, (wall, 0.25), 0.1, 0.5);
            let instance = Operand::Var(host.output(id, 0).expect("the copy"));
            let members = |host: &ProfileDoc| {
                let far = Operand::Var(host.output(far, 0).expect("a copy"));
                Bodies::spelled(vec![
                    BodyRead::plain(instance.clone()),
                    BodyRead::plain(far),
                ])
            };
            let mut doc = host;
            let mut last = None;
            if assemble {
                let members = members(&doc);
                let (next, at) = insert(doc, Node::Assemble { members });
                (doc, last) = (next, Some(at));
            }
            if union {
                let members = members(&doc);
                let (next, at) = insert(doc, Node::Union { members });
                (doc, last) = (next, Some(at));
            }
            if cut {
                let tool = doc.placements_of(tool)[0];
                let tool = Operand::Var(doc.output(tool, 0).expect("the tool's copy"));
                let (next, at) = insert(
                    doc,
                    Node::Subtract {
                        from: instance.clone().into(),
                        tool: tool.into(),
                    },
                );
                (doc, last) = (next, Some(at));
            }
            let read = Operand::output(last.expect("a reader"), 0);
            let (doc, _) = step(
                doc,
                DocEdit::SetProduct {
                    product: Some(read),
                },
            );
            let ev = crate::fixture::run(&doc, &opts);
            assert!(
                ev.value(last.expect("a reader")).is_some(),
                "{readers}: the premise, the product evaluates"
            );
            let found = at_rest(&doc, &opts);
            let (parts, own): (Vec<_>, Vec<_>) = found
                .iter()
                .partition(|f| f.subject == FindingSubject::Node(id));
            assert_eq!(parts.len(), 1, "{readers}: the part's, once: {found:#?}");
            match kind {
                "overlap" => assert_eq!(overlap(parts[0]).route.of, part.id()),
                _ => assert_eq!(unread(parts[0]).route.of, part.id()),
            }
            // Of the host's own, only the product boolean's second report of
            // a pair that its operand's pieces make.
            let last = doc.output(last.expect("a reader"), 0).expect("its body");
            let again = (wall < 0.0).then_some(FindingSubject::Census { read: last });
            assert_eq!(
                own.iter().map(|f| f.subject.clone()).collect::<Vec<_>>(),
                Vec::from_iter(again),
                "{readers}: the host's own: {own:#?}"
            );
        }
    }
}
