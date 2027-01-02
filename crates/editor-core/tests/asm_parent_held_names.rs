//! **A parent's names of a child document's pieces, across the child's
//! reshaping and the parent's pin update.**
//!
//! An assembly holds a part's entities by the part's own names, read at
//! the instantiate node whose copy carries them: each is the name the
//! part document mints, so a swept wall's is spelled by the piece its
//! profile step drew — the
//! step's minted id and its role (`names/README.md`, "N1, the profile
//! pieces"). A reshaping that keeps the step keeps the id, so the
//! parent's name needs nothing from the part's edit door, which never
//! sees it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus;
use crate::fixture;

use std::collections::BTreeMap;
use std::sync::Arc;

use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, ContentPin, DocEdit, DocRef, DocumentId, EvalOptions, Evaluation, LoopProgram,
    Node, ProfileDoc, ProfileProgram, RecipeNodeId, ResolveFailure, ResolveFault, RoleSeg,
    StableName, appearance::Attr, appearance::Rgba8, apply, content_pin,
};
use fixture::{insert, len, point, table, tol};
use geom_core::Tol;

/// A resolver over an in-memory shelf keyed by the full reference.
#[derive(Debug, Default)]
struct VersionShelf {
    docs: BTreeMap<(DocumentId, ContentPin), ProfileDoc>,
}

impl VersionShelf {
    fn shelve(&mut self, doc: ProfileDoc) -> DocRef {
        let pin = content_pin(&doc, Tol::witness()).expect("the pin computes");
        let id = doc.id();
        self.docs.insert((id, pin), doc);
        DocRef { id, pin }
    }
}

impl editor_core::PartResolver for VersionShelf {
    fn resolve(&self, doc_ref: &DocRef, _tol: Tol) -> Result<ProfileDoc, ResolveFailure> {
        self.docs
            .get(&(doc_ref.id, doc_ref.pin))
            .cloned()
            .ok_or_else(|| ResolveFailure {
                fault: ResolveFault::Unresolved,
                message: "no such version on the shelf".into(),
            })
    }
}

fn run(doc: &editor_core::ProfileDoc, shelf: &Arc<VersionShelf>) -> Evaluation<f64> {
    let opts = EvalOptions {
        resolver: Some(shelf.clone() as Arc<dyn editor_core::PartResolver>),
        ..EvalOptions::default()
    };
    evaluate::<f64>(doc, None, &CancelToken::new(), &opts, Tol::witness())
}

/// The part: a 2 × 2 square extruded 1 tall and placed in its world;
/// `(doc, profile, extrude, placement)`.
fn part() -> (ProfileDoc, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty(DocumentId::derive("held-names-part"), Tol::witness());
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon([(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)])
                    .unwrap()
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, ext) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, placement) = fixture::place(doc, ext);
    (doc, profile, ext, placement)
}

/// The part's wall at canonical segment `k` of its one loop, as the
/// part names it: the piece its profile draws there.
fn part_wall(doc: &editor_core::ProfileDoc, ext: RecipeNodeId, k: u32) -> StableName {
    fixture::fname(ext, fixture::wall(doc, ext, k))
}

/// The corners of the face a parent-held name denotes, sorted.
fn corners(
    ev: &Evaluation<f64>,
    instance: RecipeNodeId,
    name: &StableName,
) -> Vec<(f64, f64, f64)> {
    let body = corpus::body_of(ev, instance);
    let face = fixture::face_of(table(ev, instance), "held wall", name);
    let mut out: Vec<(f64, f64, f64)> = fixture::face_vertices(&body, face)
        .into_iter()
        .map(|v| {
            let p = point(&body, v);
            (p.x, p.y, p.z)
        })
        .collect();
    out.sort_by(|a, b| a.partial_cmp(b).unwrap());
    out
}

/// **A part reshaped under a parent that holds one of its walls.** The
/// part inserts a leg before the step that draws its wall 1 (the leg
/// to `(2,2)`, drawn from `(2,0)`), keeping every step it had. The
/// parent paints that wall through its instance, then moves its pin
/// to the reshaped version.
///
/// The held name spells the step that draws the leg to `(2,2)`, by the
/// id it was minted with, and the reshaping kept the step, so after
/// the pin update the name denotes the leg that step draws now —
/// `(3,1)→(2,2)`, still ending at the corner its step targets — and
/// never the inserted leg `(2,0)→(3,1)`, which is a new step's piece.
/// Neither door has anything to report: nothing the name denotes was
/// removed.
#[test]
fn a_parents_held_name_follows_its_step_across_a_pin_update() {
    let (v1, profile, ext, _) = part();
    let wall = part_wall(&v1, ext, 1);
    let v1_painted = apply(
        &v1,
        &DocEdit::SetAppearance {
            body: crate::fixture::painted_in(&v1, &wall),
            name: wall.clone(),
            attr: Attr::Color(Rgba8::opaque(1, 2, 3)),
        },
        tol(),
    )
    .unwrap()
    .doc;
    let kept: Vec<Option<editor_core::StepId>> = match v1_painted.node(profile) {
        Some(Node::Profile(p)) => p.kept_in_place().remove(0),
        other => panic!("the part's profile: {other:?}"),
    };
    // The new leg is step 2 of the six: `start`, `line_to(2,0)`, the new
    // `line_to(3,1)`, then the four old ones' remainder.
    let mut ids = kept;
    ids.insert(2, None);
    let reshaped = apply(
        &v1_painted,
        &DocEdit::SetProgram {
            node: profile,
            loops: vec![
                LoopProgram::polygon([(0.0, 0.0), (2.0, 0.0), (3.0, 1.0), (2.0, 2.0), (0.0, 2.0)])
                    .unwrap()
                    .into(),
            ],
            ids: vec![ids],
            fresh: Vec::new(),
        },
        tol(),
    )
    .unwrap();
    assert_eq!(
        crate::fixture::without_anonymous(&reshaped.maintenance),
        Vec::new(),
        "a reshaping that keeps every step has nothing to report"
    );
    let mut shelf = VersionShelf::default();
    let r1 = shelf.shelve(v1_painted);
    let r2 = shelf.shelve(reshaped.doc);
    let shelf = Arc::new(shelf);

    let parent = ProfileDoc::empty(DocumentId::derive("held-names-parent"), Tol::witness());
    let (parent, instance) = insert(parent, crate::fixture::mated_instance(r1));
    let name = crate::fixture::marked(instance, wall.clone());
    let parent = apply(
        &parent,
        &DocEdit::SetAppearance {
            body: parent.output(instance, 0).expect("the instance's copy"),
            name: name.clone(),
            attr: Attr::Color(Rgba8::opaque(200, 30, 30)),
        },
        tol(),
    )
    .unwrap()
    .doc;
    let before = corners(&run(&parent, &shelf), instance, &name);
    assert!(
        before.contains(&(2.0, 0.0, 0.0)) && before.contains(&(2.0, 2.0, 0.0)),
        "the held name is the part's wall (2,0)→(2,2): {before:?}"
    );

    let updated = apply(
        &parent,
        &DocEdit::UpdateReference {
            node: instance,
            new_pin: r2.pin,
        },
        tol(),
    )
    .unwrap();
    let after_ev = run(&updated.doc, &shelf);
    let after = corners(&after_ev, instance, &name);
    assert!(
        after.contains(&(3.0, 1.0, 0.0)) && after.contains(&(2.0, 2.0, 0.0)),
        "the held name denotes the leg its step draws now, (3,1)→(2,2): {after:?}"
    );
    assert!(
        !after.contains(&(2.0, 0.0, 0.0)),
        "and never the inserted leg (2,0)→(3,1): {after:?}"
    );
    assert_eq!(
        crate::fixture::without_anonymous(&updated.maintenance),
        Vec::new(),
        "nothing is reported"
    );
}

/// The part's profile step ids, loop 0.
fn step_ids(doc: &ProfileDoc, profile: RecipeNodeId) -> Vec<editor_core::StepId> {
    match doc.node(profile) {
        Some(Node::Profile(p)) => p.ids[0].clone(),
        other => panic!("the part's profile: {other:?}"),
    }
}

/// `base` with one leg inserted into its square at program position
/// `at`, the new step minted by the door: the square's corners with
/// `corner` spliced in as corner `at`.
fn with_leg(base: &ProfileDoc, profile: RecipeNodeId, at: usize, corner: (f64, f64)) -> ProfileDoc {
    let mut corners = vec![(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
    corners.insert(at, corner);
    let mut ids = match base.node(profile) {
        Some(Node::Profile(p)) => p.kept_in_place().remove(0),
        other => panic!("the part's profile: {other:?}"),
    };
    ids.insert(at, None);
    let doc = apply(
        base,
        &DocEdit::SetProgram {
            node: profile,
            loops: vec![LoopProgram::polygon(corners).unwrap().into()],
            ids: vec![ids],
            fresh: Vec::new(),
        },
        tol(),
    )
    .unwrap()
    .doc;
    // The part's world mate reads its frame off an edge and a vertex of
    // the body, which the reshape may move: the placement is pinned
    // again where the reshaped body stands in its own coordinates.
    let [placement] = doc.placements()[..] else {
        panic!("the part places its body once")
    };
    let doc = fixture::stand_again(doc, placement);
    fixture::pinned(doc, placement, &editor_core::EvalOptions::default())
}

/// **Two versions of one part that branch from one value.** Version A
/// inserts a leg to `(3,1)` after the corner `(2,0)`; version B, made
/// from the same base (an undo and a different edit, or a second
/// `apply` on the base), inserts a leg to `(1,3)` after `(2,2)`
/// instead. A step id is minted from the document's mint chain, which
/// each branch extends by its own edit, so the two legs get different
/// ids. The parent pins A and paints A's new leg, then moves its pin to
/// B — the version a store holds once B is saved over A
/// (`pncad::workspace::update_to_store`). The held name spells a step B
/// never minted: it denotes nothing there and the evaluation reports
/// the paint `Vanished`, rather than re-denoting B's leg.
#[test]
fn sibling_versions_mint_different_step_ids_and_a_held_name_vanishes_across_them() {
    let (base, profile, ext, _) = part();
    let a = with_leg(&base, profile, 2, (3.0, 1.0));
    let b = with_leg(&base, profile, 3, (1.0, 3.0));
    let a_new = step_ids(&a, profile)[2];
    let b_new = step_ids(&b, profile)[3];
    assert_ne!(
        a_new, b_new,
        "each branch mints its new step from its own chain"
    );
    assert!(
        !b.mint().has_step(a_new),
        "B's mint log does not hold A's new step"
    );
    let again = with_leg(&base, profile, 2, (3.0, 1.0));
    assert_eq!(
        step_ids(&again, profile),
        step_ids(&a, profile),
        "one edit from one base mints one set of ids (D9)"
    );

    let mut shelf = VersionShelf::default();
    let ra = shelf.shelve(a);
    let rb = shelf.shelve(b);
    let shelf = Arc::new(shelf);

    let wall = |step| {
        fixture::fname(
            ext,
            RoleSeg::Lateral(
                editor_core::ProfileEdgeRef::Piece {
                    step,
                    role: editor_core::PieceRole::Leg,
                    member: Vec::new(),
                }
                .into(),
            ),
        )
    };
    let parent = ProfileDoc::empty(DocumentId::derive("held-names-parent"), Tol::witness());
    let (parent, instance) = insert(parent, crate::fixture::mated_instance(ra));
    let name = crate::fixture::marked(instance, wall(a_new).clone());
    let parent = apply(
        &parent,
        &DocEdit::SetAppearance {
            body: parent.output(instance, 0).expect("the instance's copy"),
            name: name.clone(),
            attr: Attr::Color(Rgba8::opaque(200, 30, 30)),
        },
        tol(),
    )
    .unwrap()
    .doc;
    let before_ev = run(&parent, &shelf);
    let before = corners(&before_ev, instance, &name);
    assert!(
        before.contains(&(2.0, 0.0, 0.0)) && before.contains(&(3.0, 1.0, 0.0)),
        "at A the held name is A's leg (2,0)→(3,1): {before:?}"
    );
    assert_eq!(
        before_ev.appearance.losses,
        Vec::new(),
        "at A the paint lands"
    );

    let updated = apply(
        &parent,
        &DocEdit::UpdateReference {
            node: instance,
            new_pin: rb.pin,
        },
        tol(),
    )
    .unwrap();
    assert_eq!(
        crate::fixture::without_anonymous(&updated.maintenance),
        Vec::new(),
        "the storeless update reads neither version and reports nothing"
    );
    let after_ev = run(&updated.doc, &shelf);
    assert!(
        table(&after_ev, instance).lookup(&name).is_none(),
        "at B the held spelling denotes nothing"
    );
    let b_leg = corners(
        &after_ev,
        instance,
        &crate::fixture::marked(instance, wall(b_new).clone()),
    );
    assert!(
        b_leg.contains(&(2.0, 2.0, 0.0)) && b_leg.contains(&(1.0, 3.0, 0.0)),
        "B's leg (2,2)→(1,3) is drawn, under B's own id: {b_leg:?}"
    );
    match after_ev.appearance.losses.as_slice() {
        [loss] => {
            assert_eq!(loss.name, name, "the lost paint is the held name's");
            // No candidate: an offer here could only point at the
            // sibling's leg, which is the rebind this row refuses.
            assert_eq!(
                loss.cause,
                editor_core::appearance::AppearanceLossCause::Vanished {
                    candidates: Vec::new()
                },
                "and it is lost as Vanished, with nothing offered"
            );
        }
        other => panic!("one appearance loss, the held name's: {other:?}"),
    }
}

/// **Node ids branch the same way.** Two inserts applied to one base
/// mint two `RecipeNodeId`s for their two different nodes, and neither
/// branch has minted the other's, so a name minted by either node and
/// carried to the other branch resolves as a node that branch never
/// had: `NodeGone` blaming `ForeignNode`, never another node's face.
#[test]
fn sibling_versions_mint_two_node_ids_and_neither_resolves_the_others_names() {
    let (base, profile, _, _) = part();
    let (a, tall) = insert(
        base.clone(),
        Node::Extrude {
            profile: profile.into(),
            distance: len(3.0),
            slide: editor_core::straight(),
        },
    );
    let (b, taller) = insert(
        base,
        Node::Extrude {
            profile: profile.into(),
            distance: len(5.0),
            slide: editor_core::straight(),
        },
    );
    assert_ne!(tall, taller, "each branch mints its own node's id");
    assert!(
        !a.has_minted(taller) && !b.has_minted(tall),
        "and neither branch has minted the other's"
    );
    for (what, doc, made_in, carried) in [
        ("A's top on B", &b, &a, tall),
        ("B's top on A", &a, &b, taller),
    ] {
        let eval = corpus::eval::<f64>(doc);
        let top = fixture::fname(
            carried,
            editor_core::test_support::cap_role(
                made_in,
                carried,
                editor_core::CapEnd::End,
                geom_core::Tol::witness(),
            ),
        );
        match crate::fixture::resolve_at_mint(editor_core::RunCtx { doc, eval: &eval }, &top) {
            editor_core::Resolution::Failed(f) => assert!(
                matches!(
                    &f.error,
                    editor_core::ResolveError::NodeGone {
                        edit: editor_core::resolve::RecipeEditRef::ForeignNode { node },
                        ..
                    } if *node == carried
                ),
                "{what}: expected NodeGone(ForeignNode), got {:?}",
                f.error
            ),
            other => panic!("{what}: expected a NodeGone failure, got {other:?}"),
        }
    }
}
