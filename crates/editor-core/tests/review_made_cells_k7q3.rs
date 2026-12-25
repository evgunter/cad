//! **Reviewer probes of what a split and a shell say of the cells they
//! made** (`docs/DESIGN.md` `[topology.tiers]`, "An op answers only for
//! what it made"). Each prints what a reader of the output is told.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on};
use crate::fixture::{self, insert, len, plane_on};
use editor_core::{Bodies, BodyRead, Evaluation, Node, Operand, ProfileDoc, RecipeNodeId};
use geom_core::{Interval, Tol};

/// `body` stood in the world, where the product reads it.
fn stand(doc: ProfileDoc, body: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let read = fixture::body_read(&doc, body.into());
    insert(doc, fixture::stood(BodyRead::plain(read)))
}

/// `doc` with `of` split by the plane through `origin` along `normal`.
fn split(
    doc: ProfileDoc,
    of: RecipeNodeId,
    origin: [f64; 3],
    normal: [f64; 3],
) -> (ProfileDoc, RecipeNodeId) {
    let tool = plane_on(&doc, of, origin, normal);
    insert(
        doc,
        Node::Split {
            target: of.into(),
            tool,
        },
    )
}

/// The verb `op` (`−`, `∪` or `∩`) of `a` and `t`.
fn boolean(doc: ProfileDoc, op: char, a: Operand, t: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let node = match op {
        '−' => Node::Subtract {
            from: BodyRead::plain(a),
            tool: Bodies::spelled(vec![t.into()]),
        },
        '∪' => Node::Union {
            members: Bodies::spelled(vec![BodyRead::plain(a), t.into()]),
        },
        '∩' => Node::Intersect {
            members: Bodies::spelled(vec![BodyRead::plain(a), t.into()]),
        },
        other => panic!("no verb {other}"),
    };
    insert(doc, node)
}

fn framed<T: geom_core::Decide + topo::AtRestPolicy>(
    ev: &Evaluation<T>,
    id: RecipeNodeId,
    port: u8,
) -> &editor_core::Framed<T> {
    ev.value(id)
        .and_then(|v| v.payload.output_body(u32::from(port)).ok())
        .unwrap_or_else(|| panic!("{id:?} holds no body at {port}"))
}

/// The refusal `id` evaluated to, spelled, if it refused.
fn refusal<T: geom_core::Decide + topo::AtRestPolicy>(
    ev: &Evaluation<T>,
    id: RecipeNodeId,
) -> Option<String> {
    crate::fixture::own_failure(ev, id).map(|e| format!("{:?}", e.kind))
}

/// `of` hollowed to walls 0.1 thick, sealed.
fn shell(doc: ProfileDoc, of: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Shell {
            thickness: len(0.1),
            open: Operand::select(of, Vec::new()),
        },
    )
}

/// A prism over `ring` on its own xy, `dz` tall.
fn prism(doc: ProfileDoc, ring: Vec<(f64, f64)>, dz: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = insert(doc, Node::Profile(fixture::desc(vec![ring])));
    insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(dz),
            slide: editor_core::straight(),
        },
    )
}

fn assemble(doc: ProfileDoc, of: Vec<Operand>) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(of.into_iter().map(BodyRead::plain).collect()),
        },
    )
}

fn port(node: RecipeNodeId, port: u8) -> Operand {
    Operand::Output { node, port }
}

/// What a reader is told of `id`'s output `port`: solids and records at
/// f64 and Interval, and every finding but the unused-variable ones.
struct Told {
    solids: usize,
    records: usize,
    interval: Result<(usize, usize), String>,
    interference: usize,
    unread: Vec<String>,
    touches: Vec<String>,
}

fn told(what: &str, doc: &ProfileDoc, id: RecipeNodeId, p: u8) -> Told {
    let ev = crate::blocks::run(doc);
    if let Some(why) = refusal(&ev, id) {
        panic!("{what}: refused: {why}");
    }
    let value = framed(&ev, id, p);
    let (solids, records) = (
        value.body().solids().count(),
        value.holding().records().len(),
    );
    let rows: Vec<String> = (value.holding().records().rows().iter())
        .map(|r| format!("{:?} {:?}", r.record.cells(), r.cites))
        .collect();
    let iv = crate::corpus::eval::<Interval>(doc);
    let interval = match refusal(&iv, id) {
        Some(why) => Err(why),
        None => {
            let v = framed(&iv, id, p);
            Ok((v.body().solids().count(), v.holding().records().len()))
        }
    };
    let doc = doc
        .apply(
            &editor_core::DocEdit::SetProduct {
                product: Some(port(id, p)),
            },
            Tol::witness(),
        )
        .unwrap()
        .doc;
    let ev = crate::blocks::run(&doc);
    let report = editor_core::run_checks(
        &doc,
        &ev,
        &editor_core::ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap();
    let mut out = Told {
        solids,
        records,
        interval,
        interference: fixture::interference(&report.findings).len(),
        unread: Vec::new(),
        touches: Vec::new(),
    };
    for f in report.findings {
        let short = |s: String| s.chars().take(420).collect::<String>();
        match f.evidence {
            editor_core::CheckEvidence::AtRest { evidence } => out
                .unread
                .push(short(format!("{:?} {evidence:?}", f.subject))),
            editor_core::CheckEvidence::UnprovenCoincidence { row, .. }
                if row.site == topo::DecisionSite::CensusAtRest =>
            {
                out.touches
                    .push(short(format!("{:?} {:?}", f.subject, row.relation)));
            }
            _ => {}
        }
    }
    println!(
        "## {what}: solids {} records {} interval {:?} | interference {} unread {} touches {}",
        out.solids,
        out.records,
        out.interval,
        out.interference,
        out.unread.len(),
        out.touches.len()
    );
    for r in &rows {
        println!("   record {r}");
    }
    for u in &out.unread {
        println!("   unread {u}");
    }
    for t in &out.touches {
        println!("   touch {t}");
    }
    out
}

/// Two triangular prisms, each with a 129° corner on the z axis, over
/// z `[0, 1]` and `[lift, lift + 1]`: their materials overlap below
/// `y = 0` and, above it, meet only along the axis.
fn wedges(lift: f64) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("wedges", Tol::witness());
    let (doc, x) = prism(doc, vec![(0.0, 0.0), (-0.4, -2.0), (2.0, 1.0)], 1.0);
    let (doc, x) = stand(doc, x);
    let (doc, y) = prism(doc, vec![(0.0, 0.0), (-2.0, 1.0), (0.4, -2.0)], 1.0);
    let (doc, y) = fixture::slid(doc, x, y, [0.0, 0.0, lift]);
    assemble(doc, vec![x.into(), y.into()])
}

/// **A split through an edge two pieces share parts their overlap from a
/// touch**: above the plane the two wedges meet only along the axis.
#[test]
fn a_split_through_a_shared_corner_edge_records_the_touch_it_leaves() {
    for lift in [0.25, 0.0] {
        let (doc, asm) = wedges(lift);
        told(&format!("wedges {lift} ⊔"), &doc, asm, 0);
        let tool = fixture::plane_on_frame(&doc, asm, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let (doc, cut) = insert(
            doc,
            Node::Split {
                target: asm.into(),
                tool,
            },
        );
        let above = told(&format!("wedges {lift} above"), &doc, cut, 0);
        told(&format!("wedges {lift} below"), &doc, cut, 1);
        assert!(
            above.records > 0,
            "above y = 0 the pieces touch along the axis, and the split says nothing"
        );
    }
}

/// The same wedges, the touch reached by a Boolean's distribution.
#[test]
fn the_same_touch_left_by_a_cut_is_recorded() {
    let (doc, asm) = wedges(0.25);
    let (doc, t) = block_on(doc, asm, (-3.0, 3.0), (-3.0, 0.0), -1.0, 4.0);
    let (doc, cut) = boolean(doc, '−', asm.into(), t);
    let said = told("wedges − lower half", &doc, cut, 0);
    assert!(said.records > 0);
}

/// `q` buried in `p` at the shell's thickness from its floor: hollowed,
/// `q` stands on the floor of `p`'s cavity.
fn buried(z0: f64) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("buried", Tol::witness());
    let (doc, p) = block(doc, (-1.0, 1.0), (-1.0, 1.0), 2.0);
    let (doc, p) = stand(doc, p);
    let (doc, q) = block_on(doc, p, (-0.5, 0.5), (-0.5, 0.5), z0, 0.75);
    assemble(doc, vec![p.into(), q.into()])
}

#[test]
fn a_shell_that_leaves_a_piece_standing_on_its_cavity_floor_records_it() {
    let (doc, asm) = buried(0.1);
    told("buried ⊔", &doc, asm, 0);
    let (doc, s) = shell(doc, asm);
    let said = told("buried shelled", &doc, s, 0);
    let (d, cut) = split(doc.clone(), s, [0.1, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let a = told("buried shelled, split above", &d, cut, 0);
    let (d, t) = block_on(d, asm, (-3.0, 3.0), (0.2, 3.0), -1.0, 4.0);
    let (d, less) = boolean(d, '−', port(cut, 0), t);
    let b = told("buried shelled, split, cut", &d, less, 0);
    let (d, again) = shell2(doc.clone(), s, 0.02);
    told("buried shelled twice", &d, again, 0);
    let (d, copy) = fixture::slid(doc, asm, s, [5.0, 0.0, 0.0]);
    let c = told("buried shelled, placed", &d, copy, 0);
    assert!(said.records > 0 && a.records > 0 && b.records > 0 && c.records > 0);
}

fn shell2(doc: ProfileDoc, of: RecipeNodeId, t: f64) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Shell {
            thickness: len(t),
            open: Operand::select(of, Vec::new()),
        },
    )
}

/// The crossed bars split at their corner line; `side` in later doors.
fn corner() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("corner", Tol::witness());
    let (doc, x) = block(doc, (-2.0, 2.0), (-0.5, 0.5), 1.0);
    let (doc, x) = stand(doc, x);
    let (doc, y) = block_on(doc, x, (-0.5, 0.5), (-2.0, 2.0), 0.25, 1.0);
    let (doc, asm) = assemble(doc, vec![x.into(), y.into()]);
    let tool = fixture::plane_on_frame(&doc, asm, [0.5, 0.5, 0.5], [1.0, 1.0, 0.0]);
    let (doc, cut) = insert(
        doc,
        Node::Split {
            target: asm.into(),
            tool,
        },
    );
    (doc, x, cut)
}

#[test]
fn a_split_touch_survives_later_doors() {
    let (doc, x, cut) = corner();
    told("corner above", &doc, cut, 0);
    // Split again through the touch line, across it.
    let tool = plane_on(&doc, port(cut, 0), [0.0, 0.0, 0.6], [0.0, 0.0, 1.0]);
    let (d, c2) = insert(
        doc.clone(),
        Node::Split {
            target: port(cut, 0).into(),
            tool,
        },
    );
    told("corner above, split z 0.6, above", &d, c2, 0);
    told("corner above, split z 0.6, below", &d, c2, 1);
    let (d, t) = block_on(doc.clone(), x, (1.0, 3.0), (-3.0, 3.0), -1.0, 4.0);
    let (d, less) = boolean(d, '−', port(cut, 0), t);
    told("corner above − tool", &d, less, 0);
    let (d, copy) = fixture::slid(doc.clone(), x, port(cut, 0), [5.0, 0.0, 0.0]);
    told("corner above placed", &d, copy, 0);
    let (d, far) = block_on(doc.clone(), x, (8.0, 9.0), (8.0, 9.0), 0.0, 1.0);
    let (d, more) = assemble(d, vec![port(cut, 0), far.into()]);
    told("corner above ⊔ far block", &d, more, 0);
    let (d, both) = assemble(d, vec![port(cut, 0), port(cut, 1)]);
    told("corner above ⊔ below", &d, both, 0);
    let (d, s) = shell2(d, more, 0.05);
    told("(corner above ⊔ far) shelled", &d, s, 0);
}

/// Hollow pieces: a hollow box and a rod crossing it, split and shelled.
#[test]
fn hollow_and_many_pieces() {
    let doc = ProfileDoc::empty_derived("hollow", Tol::witness());
    let (doc, p) = block(doc, (-1.0, 1.0), (-1.0, 1.0), 2.0);
    let (doc, p) = stand(doc, p);
    let (doc, h) = shell2(doc, p, 0.4);
    let (doc, q) = block_on(doc, p, (-3.0, 3.0), (-0.25, 0.25), 0.9, 0.3);
    let (doc, asm) = assemble(doc, vec![h.into(), q.into()]);
    told("hollow ⊔ rod", &doc, asm, 0);
    let (d, cut) = split(doc.clone(), asm, [0.1, 0.0, 0.0], [1.0, 0.0, 0.0]);
    told("hollow ⊔ rod split x above", &d, cut, 0);
    told("hollow ⊔ rod split x below", &d, cut, 1);
    let (d, cut) = split(doc.clone(), asm, [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    told("hollow ⊔ rod split z above", &d, cut, 0);
    let (d, s) = shell2(doc, asm, 0.05);
    told("hollow ⊔ rod shelled", &d, s, 0);
    let tool = plane_on(&d, s, [0.1, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let (d, cut) = insert(
        d,
        Node::Split {
            target: s.into(),
            tool,
        },
    );
    told("hollow ⊔ rod shelled split", &d, cut, 0);
}

/// Every way round of the shared-corner split: which wedge is listed
/// first, which way the tool faces, and how far one is lifted.
#[test]
fn the_shared_corner_split_answers_alike_every_way_round() {
    let x = vec![(0.0, 0.0), (-0.4, -2.0), (2.0, 1.0)];
    let y = vec![(0.0, 0.0), (-2.0, 1.0), (0.4, -2.0)];
    let mut said = Vec::new();
    for lift in [0.25, 0.0] {
        for swap in [false, true] {
            for up in [1.0, -1.0] {
                for (tx, ty) in [(0, 0), (1, 0), (0, 1), (1, 1), (2, 2), (2, 1), (1, 2)] {
                    let doc = ProfileDoc::empty_derived("round", Tol::witness());
                    let (mut a, mut b) = (x.clone(), y.clone());
                    a.rotate_left(tx);
                    b.rotate_left(ty);
                    if swap {
                        core::mem::swap(&mut a, &mut b);
                    }
                    let (doc, a) = prism(doc, a, 1.0);
                    let (doc, a) = stand(doc, a);
                    let (doc, b) = prism(doc, b, 1.0);
                    let (doc, b) = fixture::slid(doc, a, b, [0.0, 0.0, lift]);
                    let (doc, asm) = assemble(doc, vec![a.into(), b.into()]);
                    let tool = fixture::plane_on_frame(&doc, asm, [0.0, 0.0, 0.0], [0.0, up, 0.0]);
                    let (doc, cut) = insert(
                        doc,
                        Node::Split {
                            target: asm.into(),
                            tool,
                        },
                    );
                    let side = u8::from(up < 0.0);
                    let what = format!("lift {lift} swap {swap} up {up} turn {tx}{ty}");
                    if let Some(why) = refusal(&crate::blocks::run(&doc), cut) {
                        said.push(format!("{what}: REFUSED {why}"));
                        continue;
                    }
                    let t = told(&what, &doc, cut, side);
                    said.push(format!(
                        "{what}: {} records, {} touches, {} unread",
                        t.records,
                        t.touches.len(),
                        t.unread.len()
                    ));
                }
            }
        }
    }
    println!("SAID\n{}", said.join("\n"));
    let wrong: Vec<_> = (said.iter())
        .filter(|s| !s.ends_with(": 3 records, 3 touches, 0 unread"))
        .collect();
    assert!(
        wrong.is_empty(),
        "{} of {}: {wrong:#?}",
        wrong.len(),
        said.len()
    );
}

/// The upper halves of the wedges, assembled as they are: what a `⊔`
/// says of the same touch.
#[test]
fn the_upper_halves_assembled() {
    for lift in [0.25, 0.0] {
        let doc = ProfileDoc::empty_derived("halves", Tol::witness());
        let (doc, x) = prism(doc, vec![(0.0, 0.0), (1.2, 0.0), (2.0, 1.0)], 1.0);
        let (doc, x) = stand(doc, x);
        let (doc, y) = prism(doc, vec![(0.0, 0.0), (-2.0, 1.0), (-1.2, 0.0)], 1.0);
        let (doc, y) = fixture::slid(doc, x, y, [0.0, 0.0, lift]);
        let (doc, asm) = assemble(doc, vec![x.into(), y.into()]);
        told(&format!("halves {lift} ⊔"), &doc, asm, 0);
    }
}

/// **A touch the cut makes is recorded on whichever side it is left**:
/// the crossed bars split by `x + y = 1`, the tool facing back, so the
/// two stubs that touch lie on the side below.
#[test]
fn the_corner_line_touch_is_recorded_on_the_side_below_too() {
    let doc = ProfileDoc::empty_derived("corner-back", Tol::witness());
    let (doc, x) = block(doc, (-2.0, 2.0), (-0.5, 0.5), 1.0);
    let (doc, x) = stand(doc, x);
    let (doc, y) = block_on(doc, x, (-0.5, 0.5), (-2.0, 2.0), 0.25, 1.0);
    let (doc, asm) = assemble(doc, vec![x.into(), y.into()]);
    let tool = fixture::plane_on_frame(&doc, asm, [0.5, 0.5, 0.5], [-1.0, -1.0, 0.0]);
    let (doc, cut) = insert(
        doc,
        Node::Split {
            target: asm.into(),
            tool,
        },
    );
    let below = told("crossed bars, tool facing back, below", &doc, cut, 1);
    assert_eq!((below.solids, below.records), (2, 3));
}

/// Every finding of `doc`'s checks, by kind, but the unused ones.
fn kinds(what: &str, doc: &ProfileDoc, opts: &editor_core::EvalOptions) -> Vec<String> {
    let ev = editor_core::test_support::evaluate::<f64>(
        doc,
        None,
        &editor_core::CancelToken::new(),
        opts,
        Tol::witness(),
    );
    let report = editor_core::run_checks(
        doc,
        &ev,
        &editor_core::ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap();
    let mut out: Vec<String> = (report.findings.iter())
        .map(|f| format!("{:?}", f.evidence))
        .map(|e| e.split([' ', '{', '(']).next().unwrap().to_owned())
        .collect();
    out.sort();
    println!("## {what}: {out:?}");
    out
}

/// **What a part's split made is said once in the part, and once per
/// copy or once in a host**: the corner touch, and a shell's undecided
/// curved pair, in a part stood twice.
#[test]
fn a_parts_made_touch_crosses_into_its_host() {
    use crate::fixture::resolver::{PartStore, with_resolver};
    let (doc, _, cut) = corner();
    let part = doc
        .apply(
            &editor_core::DocEdit::SetProduct {
                product: Some(port(cut, 0)),
            },
            Tol::witness(),
        )
        .unwrap()
        .doc;
    kinds("the part", &part, &editor_core::EvalOptions::default());
    for n in [1u8, 2] {
        let mut store = PartStore::new();
        let doc_ref = store.insert(part.clone(), Tol::witness());
        let opts = with_resolver(store);
        let mut doc = ProfileDoc::empty_derived("host", Tol::witness());
        for i in 0..n {
            let (next, id) = insert(doc, fixture::mated_instance(doc_ref));
            let at = editor_core::Frame::translation([8.0 * f64::from(i), 0.0, 0.0]);
            doc = fixture::pin(next, id, &at, &opts);
        }
        let doc = fixture::assemble_world_copies(doc);
        kinds(&format!("the host of {n}"), &doc, &opts);
    }
}

/// A mirror of a side whose touch a split made, and a second split of
/// the mirror clear of it.
#[test]
fn a_mirror_of_a_side_keeps_its_touch() {
    let (doc, x, cut) = corner();
    let plane = plane_on(&doc, x, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let (doc, m) = insert(
        doc,
        Node::Mirror {
            body: BodyRead::plain(port(cut, 0)),
            plane,
        },
    );
    told("corner above mirrored", &doc, m, 0);
    let tool = plane_on(&doc, m, [1.2, 0.0, -0.5], [1.0, 0.0, 0.0]);
    let (doc, c) = insert(
        doc,
        Node::Split {
            target: m.into(),
            tool,
        },
    );
    told("corner above mirrored, split x 1.2, below", &doc, c, 1);
}

/// **A pair that overlaps in one place and rests in another, the overlap
/// split away**: `q` rests on `p`'s wall over y `[0, 3]` and runs into it
/// over `[3, 4]`. The side of y = 2 without the overlap holds two pieces
/// that only rest on each other.
#[test]
fn a_rest_beside_an_overlap_is_said_when_the_overlap_is_split_away() {
    let doc = ProfileDoc::empty_derived("rest-and-overlap", Tol::witness());
    let (doc, p) = prism(
        doc,
        vec![(0.0, 0.0), (1.0, 0.0), (1.0, 4.0), (0.0, 4.0)],
        1.0,
    );
    let (doc, p) = stand(doc, p);
    let ring = vec![
        (1.0, 0.5),
        (3.0, 0.5),
        (3.0, 3.5),
        (0.5, 3.5),
        (0.5, 3.0),
        (1.0, 3.0),
    ];
    let (doc, q) = prism(doc, ring, 0.5);
    let (doc, q) = fixture::slid(doc, p, q, [0.0, 0.0, 0.25]);
    let (doc, asm) = assemble(doc, vec![p.into(), q.into()]);
    told("rest and overlap ⊔", &doc, asm, 0);
    let (doc, cut) = split(doc, asm, [0.5, 2.0, 0.0], [0.0, -1.0, 0.0]);
    let rest = told("rest and overlap, split, the rest's side", &doc, cut, 0);
    let (doc, far) = block_on(doc, p, (9.0, 10.0), (0.0, 1.0), 0.0, 1.0);
    let (doc, more) = assemble(doc, vec![port(cut, 0), far.into()]);
    told("that side ⊔ a far block", &doc, more, 0);
    assert!(rest.records > 0);
}

/// The wedges stacked: they rest on each other over an area below
/// `y = 0`, and above it share one point.
#[test]
fn stacked_wedges_share_one_point_above_the_cut() {
    let (doc, asm) = wedges(1.0);
    told("stacked wedges ⊔", &doc, asm, 0);
    let tool = fixture::plane_on_frame(&doc, asm, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let (doc, cut) = insert(
        doc,
        Node::Split {
            target: asm.into(),
            tool,
        },
    );
    let why = refusal(&crate::blocks::run(&doc), cut).expect("refused, as at the merge base");
    assert!(why.contains("ContactCarry"), "{why}");
}

/// **Two blocks at rest, split across**: the plainest assembly, its one
/// touch recorded by the `⊔`. Three rests: walls equal, one wall inside
/// the other, and walls half off each other.
#[test]
fn a_split_of_two_blocks_at_rest_builds_and_says_the_one_touch() {
    let mut said = Vec::new();
    for (rest, ys, z0, dz) in [
        ("equal", (0.0, 1.0), 0.0, 1.0),
        ("inside", (0.25, 0.75), 0.25, 0.5),
        ("half off", (0.5, 1.5), 0.0, 1.0),
        ("half off, lifted", (0.5, 1.5), 0.25, 1.0),
    ] {
        for (cut_at, origin, normal) in [
            ("y", [0.5, 0.6, 0.5], [0.0, 1.0, 0.0]),
            ("z", [0.5, 0.5, 0.5], [0.0, 0.0, 1.0]),
            ("x", [0.5, 0.5, 0.5], [1.0, 0.0, 0.0]),
            ("slant", [1.0, 0.6, 0.5], [0.0, 1.0, 1.0]),
        ] {
            let doc = ProfileDoc::empty_derived("rest", Tol::witness());
            let (doc, p) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
            let (doc, p) = stand(doc, p);
            let (doc, q) = block_on(doc, p, (1.0, 2.0), ys, z0, dz);
            let (doc, asm) = assemble(doc, vec![p.into(), q.into()]);
            let tool = fixture::plane_on_frame(&doc, asm, origin, normal);
            let (doc, cut) = insert(
                doc,
                Node::Split {
                    target: asm.into(),
                    tool,
                },
            );
            for side in [0, 1] {
                let what = format!("rest {rest}, cut {cut_at}, side {side}");
                if let Some(why) = refusal(&crate::blocks::run(&doc), cut) {
                    said.push(format!("{what}: REFUSED {why}"));
                    continue;
                }
                let t = told(&what, &doc, cut, side);
                said.push(format!(
                    "{what}: {} records, {} touches, {} unread, Interval {:?}",
                    t.records,
                    t.touches.len(),
                    t.unread.len(),
                    t.interval
                ));
            }
        }
    }
    println!("SAID\n{}", said.join("\n"));
}

/// **A rest carried away from an overlap is not lost**: `q` rests on
/// `p`'s wall over y `[0.5, 1.5]`, stands off it, and runs into it over
/// `[3, 3.5]`. The `⊔` says its overlap alone. The side of y = 2 that
/// holds the rest has no cell the cut made near it, and the pieces there
/// touch over an area: some record or finding has to say so.
#[test]
fn a_carried_rest_whose_pair_overlapped_elsewhere_is_said_somewhere() {
    let doc = ProfileDoc::empty_derived("rest-carried", Tol::witness());
    let (doc, p) = prism(
        doc,
        vec![(0.0, 0.0), (1.0, 0.0), (1.0, 4.0), (0.0, 4.0)],
        1.0,
    );
    let (doc, p) = stand(doc, p);
    let ring = vec![
        (1.0, 0.5),
        (3.0, 0.5),
        (3.0, 3.5),
        (0.5, 3.5),
        (0.5, 3.0),
        (2.0, 3.0),
        (2.0, 1.5),
        (1.0, 1.5),
    ];
    let (doc, q) = prism(doc, ring, 0.5);
    let (doc, q) = fixture::slid(doc, p, q, [0.0, 0.0, 0.25]);
    let (doc, asm) = assemble(doc, vec![p.into(), q.into()]);
    told("carried rest ⊔", &doc, asm, 0);
    let (doc, cut) = split(doc, asm, [0.5, 2.0, 0.0], [0.0, -1.0, 0.0]);
    let rest = told("carried rest, split, its side", &doc, cut, 0);
    assert_eq!(rest.solids, 2);
    assert!(
        rest.records + rest.unread.len() + rest.touches.len() > 0,
        "two pieces rest on each other over an area, and nothing says so"
    );
}
