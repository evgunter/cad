//! M4 PR 4 spec D3: the `Rebind` DocEdit (explicit, recorded,
//! one-shot rewrite; every refusal door typed; the auto-menu is
//! EMPTY — nothing here follows anything).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::{
    CapEnd, DocEdit, EditError, EntityKind, EvalOptions, Node, ProfileDoc, RecipeNodeId,
    Resolution, RoleSeg, RunCtx, StableName, appearance::Attr, appearance::Rgba8,
};
use fixture::{insert, len, on_frame, step};
use geom_core::Tol;

fn block(
    doc: ProfileDoc,
    (x0, x1): (f64, f64),
    (y0, y1): (f64, f64),
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, p) = on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]],
    );
    let (doc, e) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    (doc, p, e)
}

/// The end cap of a node no document here has minted.
fn unminted(node: u64) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: RecipeNodeId::new(0, node),
        path: vec![editor_core::test_support::synthetic_cap(CapEnd::End)],
    }
}

fn cap(doc: &editor_core::ProfileDoc, node: RecipeNodeId) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node,
        path: vec![editor_core::test_support::cap_role(
            doc,
            node,
            CapEnd::End,
            geom_core::Tol::witness(),
        )],
    }
}

/// Disjoint blocks A, B, C, with a colour attached to A's cap and to
/// B's: two reference sites no selection holds, which a body-less
/// `Rebind` repairs.
struct Three {
    doc: ProfileDoc,
    a: RecipeNodeId,
    b: RecipeNodeId,
    c: RecipeNodeId,
}

fn red() -> Attr {
    Attr::Color(Rgba8::opaque(200, 30, 30))
}

fn three() -> Three {
    let doc = ProfileDoc::empty_derived("m4_pr4_edits", Tol::witness());
    let (doc, _, a) = block(doc, (0.0, 1.0), (0.0, 1.0));
    let (doc, _, b) = block(doc, (2.0, 3.0), (0.0, 1.0));
    let (doc, _, c) = block(doc, (4.0, 5.0), (0.0, 1.0));
    // Each cap painted in its own block's read (NAMES N1).
    let (doc, _) = step(
        doc.clone(),
        DocEdit::SetAppearance {
            body: crate::fixture::out(&doc, a),
            name: cap(&doc, a),
            attr: red(),
        },
    );
    let (doc, _) = step(
        doc.clone(),
        DocEdit::SetAppearance {
            body: crate::fixture::out(&doc, b),
            name: cap(&doc, b),
            attr: red(),
        },
    );
    Three { doc, a, b, c }
}

// ---- Rebind: semantics ----

#[test]
fn rebind_moves_a_reference_one_shot() {
    let t = three();
    let applied = t
        .doc
        .apply(
            &DocEdit::Rebind {
                body: None,
                from: cap(&t.doc, t.b),
                to: cap(&t.doc, t.c),
            },
            Tol::witness(),
        )
        .unwrap();
    // The key keeps its read and takes the new name (a Rebind repairs
    // the name, never the site).
    let b_read = crate::fixture::out(&t.doc, t.b);
    assert!(
        applied
            .doc
            .appearance_of(b_read, &cap(&t.doc, t.b))
            .is_none()
    );
    assert!(
        applied
            .doc
            .appearance_of(b_read, &cap(&t.doc, t.c))
            .is_some()
    );
    // One-shot: no alias table — a SECOND rebind of the same source
    // now finds no references.
    assert_eq!(
        applied
            .doc
            .apply(
                &DocEdit::Rebind {
                    body: None,
                    from: cap(&t.doc, t.b),
                    to: cap(&t.doc, t.a),
                },
                Tol::witness()
            )
            .unwrap_err(),
        EditError::RebindNoReferences {
            name: applied.doc.spoken_name(&cap(&t.doc, t.b))
        }
    );
    // Purity: the input document is untouched.
    assert!(t.doc.appearance_of(b_read, &cap(&t.doc, t.b)).is_some());
    assert!(t.doc.appearance_of(b_read, &cap(&t.doc, t.c)).is_none());
}

#[test]
fn a_key_whose_read_went_is_repaired_by_re_attachment() {
    let t = three();
    let b_read = crate::fixture::out(&t.doc, t.b);
    // Delete B: cap(b) strands, and its read goes with the node.
    let (doc, _) = step(t.doc.clone(), DocEdit::DeleteNode { id: t.b });
    let ev = fixture::run_after(&doc, None, &EvalOptions::default());
    assert!(matches!(
        crate::fixture::resolve_at_mint(RunCtx { doc: &doc, eval: &ev }, &cap(&t.doc, t.b)),
        Resolution::Failed(f) if matches!(f.error, editor_core::ResolveError::NodeGone { .. })
    ));
    // A Rebind keeps a key's read, and that read is gone: the repair is
    // the re-attachment, Set in C's read and Clear in B's (ruling d).
    let c_read = crate::fixture::out(&doc, t.c);
    let (doc, _) = step(
        doc,
        DocEdit::SetAppearance {
            body: c_read,
            name: cap(&t.doc, t.c),
            attr: red(),
        },
    );
    let (doc, _) = step(
        doc.clone(),
        DocEdit::ClearAppearance {
            body: b_read,
            name: cap(&t.doc, t.b),
            kind: editor_core::AttrKind::Color,
        },
    );
    assert!(doc.appearance_of(b_read, &cap(&t.doc, t.b)).is_none());
    assert!(doc.appearance_of(c_read, &cap(&t.doc, t.c)).is_some());
    let ev = fixture::run_after(&doc, None, &EvalOptions::default());
    assert!(ev.appearance.is_lossless(), "{:?}", ev.appearance.losses);
    assert!(matches!(
        crate::fixture::resolve_at_mint(
            RunCtx {
                doc: &doc,
                eval: &ev
            },
            &cap(&t.doc, t.c)
        ),
        Resolution::Resolved(_)
    ));
}

// ---- Rebind: every refusal door ----

#[test]
fn rebind_refusal_doors_are_typed_and_specific() {
    let t = three();
    // Identity.
    assert_eq!(
        t.doc
            .apply(
                &DocEdit::Rebind {
                    body: None,
                    from: cap(&t.doc, t.b),
                    to: cap(&t.doc, t.b),
                },
                Tol::witness()
            )
            .unwrap_err(),
        EditError::RebindIdentity {
            name: t.doc.spoken_name(&cap(&t.doc, t.b))
        }
    );
    // Kind mismatch: a face reference cannot become a body.
    let body_c = StableName {
        kind: EntityKind::Body,
        node: t.c,
        path: vec![RoleSeg::OutputBody],
    };
    assert_eq!(
        t.doc
            .apply(
                &DocEdit::Rebind {
                    body: None,
                    from: cap(&t.doc, t.b),
                    to: body_c,
                },
                Tol::witness()
            )
            .unwrap_err(),
        EditError::RebindKindMismatch {
            from: EntityKind::Face,
            to: EntityKind::Body,
        }
    );
    // Target node not live.
    let (doc_del, _) = step(t.doc.clone(), DocEdit::DeleteNode { id: t.c });
    assert_eq!(
        doc_del
            .apply(
                &DocEdit::Rebind {
                    body: None,
                    from: cap(&t.doc, t.b),
                    to: cap(&t.doc, t.c),
                },
                Tol::witness()
            )
            .unwrap_err(),
        EditError::RebindTargetMissingNode {
            name: doc_del.spoken_name(&cap(&t.doc, t.c))
        }
    );
    // Never-minted source id: a typo, not a NodeGone repair.
    let foreign = unminted(9999);
    assert_eq!(
        t.doc
            .apply(
                &DocEdit::Rebind {
                    body: None,
                    from: foreign.clone(),
                    to: cap(&t.doc, t.c),
                },
                Tol::witness()
            )
            .unwrap_err(),
        EditError::RebindUnknownName {
            name: t.doc.spoken_name(&foreign)
        }
    );
    // Zero document sites.
    assert_eq!(
        t.doc
            .apply(
                &DocEdit::Rebind {
                    body: None,
                    from: cap(&t.doc, t.a), // A's cap carries a colour; it IS referenced
                    to: cap(&t.doc, t.c),
                },
                Tol::witness()
            )
            .map(|_| ())
            .err(),
        None,
        "an appearance key is a reference"
    );
    assert_eq!(
        t.doc
            .apply(
                &DocEdit::Rebind {
                    body: None,
                    from: cap(&t.doc, t.c), // referenced nowhere
                    to: cap(&t.doc, t.a),
                },
                Tol::witness()
            )
            .unwrap_err(),
        EditError::RebindNoReferences {
            name: t.doc.spoken_name(&cap(&t.doc, t.c))
        }
    );
}
