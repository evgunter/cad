//! **A chord between two merged faces that lies on one member is named
//! as that member's edge.**
//!
//! `a` and `b` meet flush along x on all four families, so
//! their caps and y-walls merge. A third member folded in before `a`
//! splits `a`'s rim edge where `a` stands alone (x < 0.5); when `a`
//! then joins, a piece of that rim edge sits between the merged top
//! cap and the merged y-wall. Its key is `a`'s own, but its split
//! lineage died before the graft, so it is named from its faces — and
//! both faces are merged, each with a constituent on both sides. It is
//! read through to its key's side — `a`'s top cap and `a`'s y-wall —
//! and named as the rim they share, because it lies within that rim.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on, failure, run};
use crate::corpus::body_of;
use crate::emit_shared_rim_several::{construction, is_rim_piece, own_name};
use crate::fixture::{edge_of, table};

use editor_core::{
    CapEnd, EntityKind, NamingError, NodeErrorKind, ProfileDoc, RecipeNodeId, RoleSeg, StableName,
    names::Qualifier,
};
use geom_core::Tol;

/// Every ordering of `items`.
fn permutations(items: &[RecipeNodeId]) -> Vec<Vec<RecipeNodeId>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut out = Vec::new();
    for (i, &head) in items.iter().enumerate() {
        let mut rest = items.to_vec();
        rest.remove(i);
        for mut tail in permutations(&rest) {
            tail.insert(0, head);
            out.push(tail);
        }
    }
    out
}

type Bx = ((f64, f64), (f64, f64), f64, f64);

const A: Bx = ((0.0, 1.0), (0.0, 1.0), 0.0, 1.0);
const B: Bx = ((0.5, 1.5), (0.0, 1.0), 0.0, 1.0);

/// A slab through the far y-wall and out the top, over x = 0.3..0.4.
const CORNER: Bx = ((0.3, 0.4), (0.5, 2.0), 0.5, 3.0);

fn slab(x0: f64, x1: f64) -> Bx {
    ((x0, x1), (-1.0, 2.0), 0.5, 3.0)
}

/// `a`, `b` and the rest, in that creation order; `a` and `b` flush on
/// all four families. `a` is the root, and each later block a copy
/// placed against it.
fn document(rest: &[Bx]) -> (ProfileDoc, Vec<RecipeNodeId>) {
    let doc = ProfileDoc::empty_derived("emit_seam_edge_merged", Tol::witness());
    let (x, y, _, dz) = A;
    let (mut doc, a) = block(doc, x, y, dz);
    let mut ids = vec![a];
    for &(x, y, z0, dz) in [B].iter().chain(rest) {
        let (d, id) = block_on(doc, a, x, y, z0, dz);
        doc = d;
        ids.push(id);
    }
    (doc, ids)
}

/// **The chord is `a`'s top/far-wall rim edge**, in `[b, c, a]` and
/// `[c, b, a]` — each order pinned by name and by the span the name
/// answers to, so two orders wrong the same way cannot agree their way
/// past it — and the two orders publish one name set, which covers
/// every other entity of the body.
#[test]
fn a_chord_between_two_merged_faces_is_named_as_its_members_rim_edge() {
    let (doc, ids) = document(&[CORNER]);
    let (a, b, c) = (ids[0], ids[1], ids[2]);
    let mut name_sets = Vec::new();
    for order in [[b, c, a], [c, b, a]] {
        let (docx, union) = crate::fixture::union_over(doc.clone(), &order);
        let ev = run(&docx);
        assert!(
            failure(&ev, union).is_none(),
            "{order:?}: {:?}",
            failure(&ev, union)
        );
        assert_rim_pieces(&doc, &ev, union, (a, b), &order);
        name_sets.push(
            table(&ev, union)
                .iter()
                .map(|(n, _)| n.clone())
                .collect::<std::collections::BTreeSet<_>>(),
        );
    }
    assert_eq!(
        name_sets[0], name_sets[1],
        "[b, c, a] and [c, b, a] name the body differently"
    );
}

/// `a`'s rim between its top cap and its y = 1 wall publishes one
/// piece at y = z = 1, x = 0.0..0.3, named by its ends: x = 0.3..0.4 is
/// inside `c`, and x = 0.4..1.5 runs along `a`'s rim and on along
/// `b`'s, one edge named for the set of the two (`emit_union::Flush`),
/// which holds the rest of the rim, so the lone piece is not the rim
/// whole (N3), and each of the two states its ends (N2).
fn assert_rim_pieces(
    doc: &editor_core::ProfileDoc,
    ev: &editor_core::Evaluation<f64>,
    union: RecipeNodeId,
    (a, b): (RecipeNodeId, RecipeNodeId),
    order: &[RecipeNodeId],
) {
    let rim = |m: RecipeNodeId| {
        own_name(
            doc,
            m,
            EntityKind::Edge,
            vec![RoleSeg::RimEdge(
                CapEnd::End,
                crate::fixture::piece(doc, construction(doc, m), 0, 2).into(),
            )],
        )
    };
    let t = table(ev, union);
    let body = body_of(ev, union);
    let micro = |x: f64| (x * 1e6).round() as i64;
    let span = |n: &StableName| {
        let e = edge_of(t, "the rim piece", n);
        let edge = body.get_edge(e).unwrap();
        let x = |he| {
            let v = body.get_half_edge(he).unwrap().start;
            let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            assert!(
                (p.y - 1.0).abs() < 1e-12 && (p.z - 1.0).abs() < 1e-12,
                "{order:?}: {p:?}"
            );
            p.x
        };
        let (x0, x1) = (x(edge.he_plus), x(edge.he_minus));
        (micro(x0.min(x1)), micro(x0.max(x1)))
    };
    let pieces: Vec<StableName> = t
        .iter()
        .filter(|(n, _)| is_rim_piece(n, crate::fixture::out(doc, a), &rim(a)))
        .map(|(n, _)| n.clone())
        .collect();
    let whole =
        crate::fixture::member_entity(union, crate::fixture::out(doc, a), rim(a), EntityKind::Edge);
    let [piece] = pieces.as_slice() else {
        panic!("{order:?}: a's rim stands alone once: {pieces:?}");
    };
    assert!(
        matches!(
            piece.path.last(),
            Some(RoleSeg::Fragment(Qualifier::Ends(_)))
        ),
        "{order:?}: the piece is named by its ends: {piece:?}"
    );
    assert_eq!(span(piece), (0, micro(0.3)), "{order:?}: a's rim");
    let mut set = vec![
        whole,
        crate::fixture::member_entity(union, crate::fixture::out(doc, b), rim(b), EntityKind::Edge),
    ];
    set.sort();
    // The lone piece lies along one of the two rims, so the set's edge says
    // which stretch it is too (N2, "What a name cites bare").
    let joined: Vec<&StableName> = t
        .iter()
        .map(|(n, _)| n)
        .filter(|n| n.kind == EntityKind::Edge && n.path[0] == RoleSeg::Merged(set.clone()))
        .collect();
    let [joined] = joined[..] else {
        panic!("{order:?}: one edge is named for the set: {joined:?}");
    };
    assert!(
        matches!(joined.path[1..], [RoleSeg::Fragment(Qualifier::Ends(_))]),
        "{order:?}: it is named by its ends: {joined:?}"
    );
    assert_eq!(
        span(joined),
        (micro(0.4), micro(1.5)),
        "{order:?}: the set-named edge"
    );
}

/// **No order of the row's documents refuses with an `Emission`.**
/// Orders that refuse for reasons of their own — `SharedRim` (a
/// fragmented merged face,
/// `work/emit/shared-rim-several-is-a-missing-rule-legal-declared-unions-reach.md`)
/// — are other rows' subjects,
/// and what is asserted of them is that none of them reads as a kernel
/// bug.
#[test]
fn no_order_of_the_rows_documents_refuses_with_an_emission() {
    for (label, rest) in [
        ("corner", vec![CORNER]),
        ("two slabs", vec![slab(0.3, 0.4), slab(1.2, 1.3)]),
        (
            "three slabs",
            vec![slab(0.3, 0.4), slab(1.2, 1.3), slab(0.7, 0.8)],
        ),
    ] {
        let (doc, ids) = document(&rest);
        for order in permutations(&ids) {
            let (docx, union) = crate::fixture::union_over(doc.clone(), &order);
            let ev = run(&docx);
            if let Some(e) = failure(&ev, union) {
                assert!(
                    !matches!(e, NodeErrorKind::Naming(NamingError::Emission { .. })),
                    "{label} {order:?}: {e}"
                );
            }
        }
    }
}
