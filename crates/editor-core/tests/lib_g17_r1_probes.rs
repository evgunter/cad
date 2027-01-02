//! **The R1 review's rows for the shell door**, adopted into the suite:
//! each attacks one claim of the door and asserts what it found.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus;
use crate::fixture;

use corpus::{body_of, cup, eval, failures};
use editor_core::test_support::evaluate;
use editor_core::{
    DocEdit, EntityKind, Node, ProfileDoc, RecipeNodeId, RoleSeg, SlotId, StableName, apply,
};
use geom_core::Tol;

fn blank_of(doc: &ProfileDoc) -> RecipeNodeId {
    doc.ids()
        .iter()
        .copied()
        .find(|&id| matches!(doc.node(id), Some(Node::Extrude { .. })))
        .expect("blank")
}

/// CLAIM: a `Rebind` onto an already-designated face shrinks the list
/// keeping the EARLIER position. Unexercised by the unit's suite.
#[test]
fn a_rebind_onto_a_designated_face_shrinks_keeping_the_earlier() {
    let d = cup::document();
    let blank = blank_of(&d.doc);
    let top = cup::top(&d.doc, blank);
    let bottom = cup::bottom(&d.doc, blank);
    let (doc, shell) = fixture::insert(
        d.doc.clone(),
        Node::shell(
            blank,
            fixture::len(cup::T),
            crate::fixture::flat(vec![top.clone(), bottom.clone()]),
        ),
    );
    // Rebind the SECOND (bottom) onto the FIRST (top).
    let out = apply(
        &doc,
        &DocEdit::Rebind {
            body: doc.output(blank, 0),
            from: bottom.clone(),
            to: top.clone(),
        },
        Tol::witness(),
    )
    .expect("rebind applies");
    let Some(Node::Shell { open, .. }) = out.doc.node(shell) else {
        panic!("shell gone")
    };
    assert_eq!(
        fixture::selected(&out.doc, open.opening().expect("an opened shell").faces),
        vec![top.clone()],
        "shrank to the earlier position"
    );

    // And the other direction: rebind the FIRST onto the SECOND.
    let out2 = apply(
        &doc,
        &DocEdit::Rebind {
            body: doc.output(blank, 0),
            from: top.clone(),
            to: bottom.clone(),
        },
        Tol::witness(),
    )
    .expect("rebind applies");
    let Some(Node::Shell { open, .. }) = out2.doc.node(shell) else {
        panic!("shell gone")
    };
    // Both entries become `bottom`; first occurrence kept => position 0.
    assert_eq!(
        fixture::selected(&out2.doc, open.opening().expect("still opened").faces),
        vec![bottom.clone()],
        "collapsed at position 0"
    );
}

/// A bump of the wall across the topology's edge: at `t < L/2` the
/// hollow builds and is exactly its closed form; at `t ≥ L/2` the two
/// facing offsets cross and the kernel's clearance gate refuses,
/// typed, with the gap and the need it metered.
#[test]
fn a_thick_wall_bump_builds_below_half_the_side_and_refuses_at_it() {
    for t in [0.4_f64, 0.5, 0.6] {
        let d = cup::document();
        let shell = d.result.unwrap();
        let bumped = apply(
            &d.doc,
            &DocEdit::SetParam {
                node: shell,
                slot: SlotId::ShellThickness,
                value: fixture::len(t).into(),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .expect("edit applies")
        .doc;
        let ev = eval::<f64>(&bumped);
        match (ev.usable(shell), fixture::own_failure(&ev, shell)) {
            (Ok(_), _) => {
                assert!(t < cup::L / 2.0, "t={t} must not build");
                let b = topo::test_support::finished(
                    "b",
                    topo::Body::clone(&(body_of(&ev, shell))),
                    Tol::witness(),
                );
                let m = topo::mass_properties(
                    &b,
                    Tol::witness(),
                    topo::test_support::pinned_resolution(Tol::witness()),
                )
                .unwrap();
                let want = cup::closed_forms(cup::L, cup::H, t);
                assert_eq!(b.faces().count(), 11);
                assert_eq!(b.shells().count(), 1);
                assert_eq!(m.enclosure.volume, want.volume, "t={t}");
            }
            (_, Some(e)) => {
                assert!(t >= cup::L / 2.0, "t={t} must build, got {}", e.kind);
                match &e.kind {
                    editor_core::NodeErrorKind::Shell { error: inner, .. } => match **inner {
                        topo::ShellError::WallClearance { gap, needed, .. } => {
                            assert_eq!(gap, cup::L);
                            assert_eq!(needed, 2.0 * t);
                        }
                        ref other => panic!("t={t}: expected the clearance gate, got {other:?}"),
                    },
                    other => panic!("t={t}: not the shell's refusal: {other:?}"),
                }
            }
            (other, None) => panic!("t={t}: {other:?}"),
        }
    }
}

/// ATTACK the rebuild row: change WHICH face is designated.
#[test]
fn designating_a_side_wall_opens_the_cup_on_its_side() {
    let d = cup::document();
    let blank = blank_of(&d.doc);
    let (doc, n) = fixture::insert(
        d.doc.clone(),
        Node::shell(
            blank,
            fixture::len(cup::T),
            crate::fixture::flat(vec![fixture::fname(blank, fixture::wall(&d.doc, blank, 0))]),
        ),
    );
    let ev = eval::<f64>(&doc);
    match ev.usable(n) {
        Ok(_) => {
            let b = body_of(&ev, n);
            let table = ev.table_at(n).unwrap();
            let rims: Vec<_> = table
                .iter()
                .filter(|(nm, _)| matches!(nm.path.first(), Some(RoleSeg::Rim(_))))
                .map(|(nm, _)| nm.clone())
                .collect();
            // The cup on its side: the same eleven faces, the rim named
            // for the wall it replaced.
            assert_eq!(b.faces().count(), 11);
            assert_eq!(
                rims,
                vec![StableName {
                    kind: EntityKind::Face,
                    node: n,
                    path: vec![RoleSeg::Rim(
                        fixture::fname(blank, fixture::wall(&doc, blank, 0)).into()
                    )],
                }]
            );
        }
        other => panic!("side wall designation refused: {other:?}"),
    }
}

/// COVARIANCE: move the target's upstream so the target's own names
/// move, and see whether the shell's names move WITH them.
#[test]
fn the_rim_follows_a_rebound_designation() {
    // Rebind inside the cup: rename nothing, but re-point the shell's
    // designation from the End cap to the Start cap and check the rim
    // name follows.
    let d = cup::document();
    let blank = blank_of(&d.doc);
    let shell = d.result.unwrap();
    let out = apply(
        &d.doc,
        &DocEdit::Rebind {
            body: d.doc.output(blank, 0),
            from: cup::top(&d.doc, blank),
            to: cup::bottom(&d.doc, blank),
        },
        Tol::witness(),
    )
    .expect("rebind")
    .doc;
    // The world copy stood on the face the rebind designates.
    let out = re_stood(out, shell);
    let ev = eval::<f64>(&out);
    assert!(failures(&ev).is_empty(), "{:?}", failures(&ev));
    let table = ev.table_at(shell).unwrap();
    let rim = StableName {
        kind: EntityKind::Face,
        node: shell,
        path: vec![RoleSeg::Rim(cup::bottom(&d.doc, blank).into())],
    };
    let stale = StableName {
        kind: EntityKind::Face,
        node: shell,
        path: vec![RoleSeg::Rim(cup::top(&d.doc, blank).into())],
    };
    assert!(table.lookup(&rim).is_some(), "rim followed the rebind");
    assert!(table.lookup(&stale).is_none(), "old rim name is gone");
}

/// The thickness slot is NOT fed by `feed_shell` (`flow_bearing`
/// answers false for `ShellThickness`, its flow row being empty), so
/// the key must move on the SLOT VALUE alone — otherwise a wall edit
/// would serve the old body out of the memo.
#[test]
fn a_thickness_only_edit_moves_the_content_key_and_the_memo() {
    let d = cup::document();
    let shell = d.result.unwrap();
    let bumped = apply(
        &d.doc,
        &DocEdit::SetParam {
            node: shell,
            slot: SlotId::ShellThickness,
            value: fixture::len(cup::T_BUMPED).into(),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("edit applies")
    .doc;
    let a = eval::<f64>(&d.doc);
    let b = eval::<f64>(&bumped);
    assert_ne!(
        a.value(shell).unwrap().content_key,
        b.value(shell).unwrap().content_key,
        "a thickness-only edit must move the shell's key"
    );
    // And through the memo: the prior must not be served.
    let with_prior = evaluate::<f64>(
        &bumped,
        Some(&a),
        &editor_core::CancelToken::new(),
        &editor_core::EvalOptions::default(),
        Tol::witness(),
    );
    let body = topo::test_support::finished(
        "body",
        topo::Body::clone(&(body_of(&with_prior, shell))),
        Tol::witness(),
    );
    let m = topo::mass_properties(
        &body,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap();
    assert_eq!(
        m.enclosure.volume,
        cup::closed_forms(cup::L, cup::H, cup::T_BUMPED).volume,
        "the memo served the pre-edit hollow"
    );
}

/// `doc` with `body`'s world placement written afresh: a copy standing
/// over the body as it now is.
fn re_stood(doc: ProfileDoc, body: RecipeNodeId) -> ProfileDoc {
    let stale: Vec<RecipeNodeId> = doc
        .placements()
        .into_iter()
        .filter(|&p| {
            matches!(doc.node(p), Some(Node::Place { source, .. })
                if doc.operation_of(source.read) == Some(body))
        })
        .collect();
    let doc = stale.into_iter().fold(doc, |doc, p| {
        crate::fixture::step(doc, DocEdit::DeleteNode { id: p }).0
    });
    crate::fixture::place(doc, body).0
}
