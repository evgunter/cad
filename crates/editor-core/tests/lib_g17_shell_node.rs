//! **The `Shell` recipe node** — `Node::Shell` wires the verb seat's
//! `verbs::Shell` (`topo::shell_open`) over a target body and an
//! ORDERED designation of the faces to open into rims.
//!
//! The documents under test are `corpus/cup.rs` (a box with its top
//! opened; exact closed forms) and `corpus/vessel.rs` (a revolved pot
//! with its two-faced mouth opened). Both sit beside the corpus
//! registry rather than in it, so this module runs the rows the
//! registry would have run on them — both lanes, persistence, the
//! bump — and pins the reason they are outside: a dual has no shell
//! door. One row also shells `corpus/die_pips.rs`' revolved ball,
//! whose closed form is π-valued and so is metered, not equated.
//!
//! # The oracles, derived rather than measured
//!
//! `corpus/cup.rs`'s module docs derive the open cup's closed forms
//! for a blank `L × L × H` and wall `t`:
//!
//! ```text
//! V = L²H − (L−2t)²(H−t)
//! A = 2L² + 4LH + 4(L−2t)(H−t)
//! ```
//!
//! and the sealed hollow's (`open = []`), whose cavity is a complete
//! box `(L−2t) × (L−2t) × (H−2t)`:
//!
//! ```text
//! V = L²H − (L−2t)²(H−2t)
//! A = 2L² + 4LH + 2(L−2t)² + 4(L−2t)(H−2t)
//! ```
//!
//! Every dimension is dyadic, so both are exact in `f64` and asserted
//! with `==`, never metered. The ball's `4/3·π(R³ − (R−t)³)` is not.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus;
use crate::fixture;
use editor_core::AuthoredNode;

use corpus::{body_of, cup, eval, failures, vessel};
use editor_core::names::EntityKey;
use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, DocEdit, EntityKind, EvalOptions, Node, NodeErrorKind, PersistError, ProfileDoc,
    RecipeNodeId, RoleSeg, SlotId, StableName, apply, load, save,
};
use geom_core::{Dual64, Tol};
use topo::ShellError;
use topo::readback::euler_counts;

/// A name under the shell node wrapping one source name in a role.
fn shelled(shell: RecipeNodeId, kind: EntityKind, seg: RoleSeg) -> StableName {
    fixture::minted(kind, shell, seg)
}

/// The three names the cup's rows read: the rim of the top, the cavity
/// twin of the bottom, the outer wall's own.
fn cup_names(doc: &ProfileDoc, blank: RecipeNodeId, shell: RecipeNodeId) -> [StableName; 3] {
    [
        shelled(
            shell,
            EntityKind::Face,
            RoleSeg::Rim(cup::top(blank).into()),
        ),
        shelled(
            shell,
            EntityKind::Face,
            RoleSeg::Inner(cup::bottom(blank).into()),
        ),
        fixture::fname(blank, fixture::wall(doc, blank, 0)),
    ]
}

/// The blank the cup shells (its extrude node), found by kind.
fn blank_of(doc: &ProfileDoc) -> RecipeNodeId {
    doc.ids()
        .iter()
        .copied()
        .find(|&id| matches!(doc.node(id), Some(Node::Extrude { .. })))
        .expect("the cup's blank")
}

/// Exact mass equality against a dyadic oracle.
fn assert_exact(body: &topo::Body<f64>, pin: corpus::MassPin, what: &str) {
    let m = topo::mass_properties(
        &topo::test_support::finished("the measured body", topo::Body::clone(body), Tol::witness()),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect("mass properties");
    assert_eq!(
        m.enclosure.volume, pin.volume,
        "{what}: volume is not the closed form"
    );
    assert_eq!(
        Some(m.enclosure.surface_area),
        pin.area,
        "{what}: area is not the closed form"
    );
}

// ---------------------------------------------------------------
// 1. The cup: green, exact, named, rebuilt
// ---------------------------------------------------------------

/// **The f64 row**: the cup evaluates green, its head is a valid closed
/// solid with eleven faces, and its mass IS the closed form.
#[test]
fn the_cup_evaluates_green_and_is_exactly_its_closed_form() {
    let d = cup::document();
    let ev = eval::<f64>(&d.doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "cup:\n{}", bad.join("\n"));
    assert_eq!(ev.order.len(), d.len());

    let body = body_of(&ev, d.result.expect("the cup is the head"));
    assert_eq!(topo::validate(&body), Ok(()), "tier 1");
    assert_eq!(topo::validate_closed(&body), Ok(()), "closed");
    // Five outer faces, the rim annulus, the cavity floor and its four
    // walls: the opened top is a face that became a rim, not a hole.
    assert_eq!(body.faces().count(), 11, "5 outer + 1 rim + 5 cavity");
    assert_eq!(body.solids().count(), 1);
    assert_eq!(
        body.shells().count(),
        1,
        "the rim fused the cavity into the outer shell"
    );
    assert_exact(&body, d.pin.expect("the cup pins"), "cup");
}

/// **The interval row**: both documents, green at the certified
/// scalar — the lane the registry would have run.
#[test]
fn both_documents_evaluate_green_at_the_interval_scalar() {
    let d = cup::document();
    let ev = eval::<geom_core::Interval>(&d.doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "cup (interval):\n{}", bad.join("\n"));
    let v = vessel::document();
    let ev = eval::<geom_core::Interval>(&v.doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "vessel (interval):\n{}", bad.join("\n"));
}

/// **The sealed row**: an empty `open` is the sealed hollow — legal, a
/// closed thin solid with TWO shells in one solid, each of genus 0.
#[test]
fn an_empty_open_list_is_the_sealed_hollow() {
    let d = cup::document();
    let blank = blank_of(&d.doc);
    let (doc, sealed) = fixture::insert(
        d.doc.clone(),
        Node::shell(blank, fixture::len(cup::T), None),
    );
    let ev = eval::<f64>(&doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "sealed:\n{}", bad.join("\n"));
    let body = body_of(&ev, sealed);
    assert_eq!(topo::validate(&body), Ok(()), "tier 1");
    assert_eq!(topo::validate_closed(&body), Ok(()), "closed");
    assert_eq!(body.solids().count(), 1, "one solid");
    assert_eq!(
        body.shells().count(),
        2,
        "an outer shell and a cavity shell"
    );
    assert_eq!(body.faces().count(), 12, "two complete boxes");
    // Euler on the two boxes: genus 0 each, so V − E + F = 2 per shell —
    // 4 over the two, no rings, and the door's whole-body genus is 0.
    let counts = euler_counts(&body);
    assert_eq!(
        (
            counts.v - counts.e + counts.f,
            counts.r,
            counts.s,
            counts.h()
        ),
        (4, 0, 2, Ok(0)),
        "two genus-0 shells"
    );
    assert_exact(
        &body,
        cup::sealed_forms(cup::L, cup::H, cup::T),
        "sealed cup",
    );
    // Every face is a survivor or a cavity twin: no rim was minted.
    let table = ev.table_at(sealed).expect("a value");
    assert!(
        table.iter().all(|(n, _)| !matches!(
            n.path.first(),
            Some(RoleSeg::Rim(_) | RoleSeg::HoleRim { .. })
        )),
        "a sealed hollow mints no rim"
    );
}

/// **The naming row**: `Rim(top)`, `Inner(bottom)` and
/// the side's own name each resolve to exactly one face of the cup, the
/// designated face's own name VANISHES, and the table is total.
#[test]
fn the_rim_inner_and_outer_names_resolve() {
    let d = cup::document();
    let blank = blank_of(&d.doc);
    let shell = d.result.expect("head");
    let ev = eval::<f64>(&d.doc);
    let table = ev.table_at(shell).expect("the cup evaluated");
    for name in cup_names(&d.doc, blank, shell) {
        assert!(
            matches!(
                table.lookup(&name),
                Some(editor_core::names::Entry::Unique(_))
            ),
            "{name:?} must resolve to one face"
        );
    }
    // The designated face's own name is gone: what a selector says for
    // the mouth is `Rim(top)`, never `top`.
    assert!(
        table.lookup(&cup::top(blank)).is_none(),
        "the opened face's own name must vanish"
    );
    // Every role the cup can produce is produced, and nothing else.
    let mut roles: Vec<&'static str> = table
        .iter()
        .map(|(n, _)| match n.path.first().expect("a role path") {
            _ if n.node == blank => "survivor",
            RoleSeg::OutputBody => "body",
            RoleSeg::Inner(_) => "inner",
            RoleSeg::Rim(_) => "rim",
            RoleSeg::HoleRim { .. } => "hole rim",
            other => panic!("a non-shell role leaked into the shell's table: {other:?}"),
        })
        .collect();
    roles.sort_unstable();
    roles.dedup();
    assert_eq!(roles, ["body", "inner", "rim", "survivor"]);
    // The ring: the rim's inner loop is the cavity twins of the top's
    // four edges, named `Inner(⟨boundary edge⟩)` — no second role.
    let ring: usize = table
        .iter()
        .filter(|(n, _)| {
            n.kind == EntityKind::Edge
                && matches!(
                    n.path.first(),
                    Some(RoleSeg::Inner(src)) if matches!(src.path.first(), Some(RoleSeg::RimEdge(editor_core::CapEnd::End, _)))
                )
        })
        .count();
    assert_eq!(
        ring, 4,
        "the rim's ring is the top's four boundary edges, twinned"
    );
    let body = body_of(&ev, shell);
    assert_eq!(
        table.iter().count(),
        1 + 11 + 24 + 16,
        "body + faces + edges + vertices"
    );
    assert_eq!(body.edges().count(), 24);
    assert_eq!(body.vertices().count(), 16);
}

/// **The rebuild row, above all**: bump the blank's height AND the wall
/// through `DocEdit`, re-evaluate, and the same three names resolve to
/// the same roles while the closed forms move to the bumped values.
#[test]
fn a_rebuild_moves_the_forms_and_keeps_the_names() {
    let d = cup::document();
    let blank = blank_of(&d.doc);
    let shell = d.result.expect("head");
    let before = eval::<f64>(&d.doc);
    let names = cup_names(&d.doc, blank, shell);
    let resolved_before: Vec<_> = names
        .iter()
        .map(|n| before.table_at(shell).unwrap().lookup(n).cloned())
        .collect();

    let bumped = d.bumped();
    let bumped = apply(
        &bumped,
        &DocEdit::SetParam {
            node: shell,
            slot: SlotId::ShellThickness,
            value: fixture::len(cup::T_BUMPED).into(),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("the wall bumps")
    .doc;
    let after = eval::<f64>(&bumped);
    let bad = failures(&after);
    assert!(bad.is_empty(), "bumped cup:\n{}", bad.join("\n"));
    let body = body_of(&after, shell);
    assert_exact(
        &body,
        cup::closed_forms(cup::L, cup::H_BUMPED, cup::T_BUMPED),
        "bumped cup",
    );
    let table = after.table_at(shell).expect("the bumped cup evaluated");
    for (name, was) in names.iter().zip(&resolved_before) {
        let now = table.lookup(name).cloned();
        assert!(
            matches!(now, Some(editor_core::names::Entry::Unique(_))),
            "{name:?} must still resolve after the bump"
        );
        assert_eq!(
            &now, was,
            "{name:?} must resolve to the same entity after the bump"
        );
    }
    // The bump moved the key: a different body must not memo-hit.
    assert_ne!(
        before.value(shell).unwrap().content_key,
        after.value(shell).unwrap().content_key
    );
}

// ---------------------------------------------------------------
// 2. The vessel: the revolved mouth
// ---------------------------------------------------------------

/// **The revolved mouth**: the full revolve builds the mouth disc whole,
/// so it is designated alone, the rim is ONE annular face named for it,
/// and the body is a valid closed thin solid.
#[test]
fn the_vessel_opens_its_mouth_into_one_rim() {
    let d = vessel::document();
    let ev = eval::<f64>(&d.doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "vessel:\n{}", bad.join("\n"));
    let shell = d.result.expect("head");
    let body = body_of(&ev, shell);
    assert_eq!(topo::validate(&body), Ok(()), "tier 1");
    assert_eq!(topo::validate_closed(&body), Ok(()), "closed");
    // Outer: base, foot, belly, each one face; the rim; cavity: the
    // same three.
    assert_eq!(body.faces().count(), 7, "3 outer + 1 rim + 3 cavity");
    let pot = d.doc.upstream(shell)[0];
    let table = ev.table_at(shell).expect("evaluated");
    let rim = shelled(
        shell,
        EntityKind::Face,
        RoleSeg::Rim(editor_core::band(pot, vessel::mouth(&d.doc, pot)).into()),
    );
    assert!(
        matches!(
            table.lookup(&rim),
            Some(editor_core::names::Entry::Unique(_))
        ),
        "the rim is named for the designated mouth"
    );
    let rims = table
        .iter()
        .filter(|(n, _)| matches!(n.path.first(), Some(RoleSeg::Rim(_))))
        .count();
    assert_eq!(rims, 1, "one chart, one rim");
}

/// **A pole-touching cap opens from a document into a seamed band.**
/// The revolve wears the cap as one face whose seam ends at the pole,
/// and the document names it; the kernel keeps it as the band, its seam
/// cut short at the cavity's corner, and the name table names it through
/// the record's `rim`, with no face left unnamed. Tier 3 holds on the
/// evaluated body.
#[test]
fn the_capped_vessel_opens_its_cap_into_a_seamed_band() {
    let (doc, shell, pot) = vessel::capped_document();
    let ev = eval::<f64>(&doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "capped vessel:\n{}", bad.join("\n"));
    let body = body_of(&ev, shell);
    assert_eq!(
        topo::validate_geometric(&body, Tol::witness()),
        Ok(()),
        "tier 3"
    );
    // Outer: base, foot; the band; cavity: base, foot.
    assert_eq!(body.faces().count(), 5, "2 outer + the band + 2 cavity");
    let table = ev.table_at(shell).expect("evaluated");
    let cap = fixture::piece(&doc, pot, 0, vessel::SEG_CAP as usize);
    let rim = shelled(
        shell,
        EntityKind::Face,
        RoleSeg::Rim(editor_core::band(pot, cap).into()),
    );
    let Some(editor_core::names::Entry::Unique(named)) = table.lookup(&rim) else {
        panic!("the cap is named as the band, got {:?}", table.lookup(&rim))
    };
    let editor_core::names::EntityKey::Face(band) = named.key else {
        panic!("the band's name resolves to a face, got {named:?}")
    };
    assert!(
        matches!(body.face_surface(band), Ok(geom::Surface::Sphere { .. })),
        "the band is the cap's sphere face, got {:?}",
        body.face_surface(band)
    );
    for (face, _) in body.faces() {
        let entity = editor_core::names::EntityRef {
            body: named.body,
            key: editor_core::names::EntityKey::Face(face),
        };
        assert!(
            table.name_of(&entity).is_some(),
            "{face:?} is named ({:?})",
            body.face_surface(face)
        );
    }
}

/// **A planar void designation opens from a document.** The cup shelled
/// sealed, then opened at its void's ceiling — the cavity twin of its
/// top, `Inner(top)`. On a void the rim IS that cavity twin, and the
/// name table carries it once, as `Rim(Inner(top))`: the rim role, not
/// a second `Inner` row for the same face.
#[test]
fn a_planar_void_designation_opens_and_its_rim_is_named_for_it() {
    let (doc, sealed) = cup_with(|blank| Node::shell(blank, fixture::len(cup::T), None));
    let blank = blank_of(&doc);
    let ceiling = shelled(
        sealed,
        EntityKind::Face,
        RoleSeg::Inner(cup::top(blank).into()),
    );
    let (doc, opened) = fixture::insert(
        doc,
        Node::shell(
            sealed,
            fixture::len(cup::T / 4.0),
            crate::fixture::flat(vec![ceiling.clone()]),
        ),
    );
    let ev = eval::<f64>(&doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "the void-opened cup:\n{}", bad.join("\n"));
    let body = body_of(&ev, opened);
    assert_eq!(
        topo::validate_geometric(&body, Tol::witness()),
        Ok(()),
        "tier 3"
    );
    let table = ev.table_at(opened).expect("evaluated");
    let rim = shelled(opened, EntityKind::Face, RoleSeg::Rim(ceiling.into()));
    assert!(
        matches!(
            table.lookup(&rim),
            Some(editor_core::names::Entry::Unique(_))
        ),
        "the void's rim is named for the designated ceiling"
    );
}

// ---------------------------------------------------------------
// 3. The refusal families
// ---------------------------------------------------------------

/// The typed refusal a shell node produced at `f64`.
fn refusal(doc: &editor_core::ProfileDoc, node: RecipeNodeId) -> NodeErrorKind {
    let ev = evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    match crate::fixture::own_failure(&ev, node) {
        Some(e) => e.kind.clone(),
        None => panic!("expected a refusal at {node:?}, got {:?}", ev.stand(node)),
    }
}

/// A cup document whose shell node is replaced by `shell`.
fn cup_with(shell: impl FnOnce(RecipeNodeId) -> AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
    let d = cup::document();
    let blank = blank_of(&d.doc);
    fixture::insert(d.doc, shell(blank))
}

/// **The four document-layer refusals and the kernel's own, typed and
/// pinned as text** — the blends' `lib_g16_blend_messages.rs` shape.
/// Merged into one row: each rebuilds the cup, and the split would pay
/// the fixture five times over.
#[test]
fn the_refusals_are_typed_and_their_texts_pinned() {
    // (a) a name the target never minted — Vanished through N5.
    let piece = fixture::no_piece_of(&cup::document().doc);
    let ghost = |blank| fixture::fname(blank, RoleSeg::Lateral(piece.clone().into()));
    let (doc, n) = cup_with(|blank| {
        Node::shell(
            blank,
            fixture::len(cup::T),
            crate::fixture::flat(vec![ghost(blank)]),
        )
    });
    let e = refusal(&doc, n);
    let blank = test_utils::refusal::tag(blank_of(&doc).0.digest());
    let step = fixture::step_of(&piece);
    assert!(matches!(e, NodeErrorKind::SelectResolve { .. }), "{e:?}");
    assert_eq!(
        e.to_string(),
        format!(
            "a selected name failed to resolve: the side wall over piece 7 of the profile \
             step {step} of node {blank} no longer resolves in this evaluation: the recorded \
             reference disagrees with the recipe as it stands on the derivation path (node \
             {blank}'s definition differs). Recourse: rebind it"
        )
    );

    // (b) a name of the wrong KIND: an edge that really is there,
    // refused at the insert against the seat's kind, before anything
    // resolves.
    let d = cup::document();
    let blank = blank_of(&d.doc);
    let open = fixture::prism_edges(&d.doc, blank, 4)[0].clone();
    let err = fixture::insert_refused(
        &d.doc,
        Node::shell(
            blank,
            fixture::len(cup::T),
            crate::fixture::flat(vec![open]),
        ),
    );
    assert!(
        matches!(
            &err,
            editor_core::EditError::SelectionNameKind {
                at: 0,
                found: EntityKind::Edge,
                expected: EntityKind::Face,
                ..
            }
        ),
        "{err:?}"
    );

    // (c) a non-positive thickness: the kernel's gate, carried WITH its
    // number — at f64 the fold is the identity, so the value comes
    // back bit for bit.
    let (doc, n) = cup_with(|blank| {
        Node::shell(
            blank,
            fixture::len(-0.125),
            crate::fixture::flat(vec![cup::top(blank)]),
        )
    });
    let e = refusal(&doc, n);
    match &e {
        NodeErrorKind::Shell { error: inner, .. } => match **inner {
            ShellError::Thickness {
                thickness,
                refusal: topo::ThicknessRefusal::Size(geom_core::SizeRefusal::Negative { .. }),
            } => assert_eq!(thickness, -0.125),
            ref other => panic!("expected the thickness gate, got {other:?}"),
        },
        other => panic!("expected the shell op's refusal, got {other:?}"),
    }
    assert_eq!(
        e.to_string(),
        "the shell op refused: the wall thickness is no size: size -0.125 m is negative. \
         Recourse: supply a positive thickness"
    );

    // (d) half a chart: an extruded circle drawn as two arcs wears one
    // cylinder on two lateral faces, and the designation names one of
    // them, so the kernel's `OpenFaceChartPartial` names the face left
    // behind. (A full revolve's wall is one face, the whole chart.)
    let (doc, profile) = fixture::insert(
        ProfileDoc::empty_derived("lib_g17_half_chart", Tol::witness()),
        Node::Profile(editor_core::ProfileProgram {
            loops: vec![
                editor_core::LoopProgram::circle(0.0, 0.0, 1.0)
                    .expect("a finite circle")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, drum) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: fixture::len(1.0),
            slide: editor_core::straight(),
        },
    );
    let wall = fixture::fname(
        drum,
        RoleSeg::Lateral(fixture::piece(&doc, drum, 0, 0).into()),
    );
    let (doc, shell) = fixture::insert(
        doc,
        Node::shell(
            editor_core::Operand::output(drum, 0),
            fixture::len(0.1),
            crate::fixture::flat(vec![wall]),
        ),
    );
    let e = refusal(&doc, shell);
    match &e {
        NodeErrorKind::Shell { error: inner, .. } => match **inner {
            ShellError::OpenFaceChartPartial { .. } => {}
            ref other => panic!("expected the half-chart gate on the drum's wall, got {other:?}"),
        },
        other => panic!("expected the shell op's refusal, got {other:?}"),
    }
}

/// **The construction door keeps order and drops repeats keeping the
/// first**, and `Rebind` onto an already-designated face shrinks the
/// list the same way.
#[test]
fn the_shell_door_keeps_designation_order_and_drops_repeats() {
    let a = fixture::fname(
        RecipeNodeId::new(0, 1),
        RoleSeg::Lateral(fixture::leg(0).into()),
    );
    let b = fixture::fname(
        RecipeNodeId::new(0, 1),
        RoleSeg::Lateral(fixture::leg(1).into()),
    );
    let node: AuthoredNode = Node::shell(
        RecipeNodeId::new(0, 1),
        fixture::len(0.1),
        crate::fixture::flat(vec![b.clone(), a.clone(), b.clone(), a.clone()]),
    );
    let Node::Shell { open, .. } = &node else {
        panic!("the door builds a shell");
    };
    assert_eq!(
        fixture::authored_names(&open.opening().expect("an opened shell").faces),
        vec![b.clone(), a.clone()],
        "order kept, first occurrence kept"
    );
    let names: Vec<_> = node
        .selected_names()
        .into_iter()
        .map(|(_, name)| name)
        .collect();
    assert_eq!(names, vec![&b, &a]);
    assert_eq!(node.own_slots(), vec![SlotId::ShellThickness]);
    assert_eq!(
        SlotId::ShellThickness.dimension(),
        Some(editor_core::Dimension::Length)
    );
    assert_eq!(
        SlotId::ShellThickness.label(profile::ReadAs::Loops),
        "shell thickness"
    );
    assert!(!SlotId::ShellThickness.is_structural());
}

/// **The load door refuses a repeated `open` entry** as a corrupt file,
/// never quietly deduplicating it — through the one definition the
/// insert door asks too (`Select::fault`), so the two doors refuse
/// alike (`lib_g17_r2_probes::p2_*` is the insert door's half).
#[test]
fn a_repeated_open_entry_is_refused_at_load() {
    let d = cup::document();
    let text = save(&d.doc, Tol::witness()).expect("the cup saves");
    // The wire form of the open faces is the names' own serde encoding
    // inside the selection's `"names"` list; the one entry names the
    // blank's END cap, and the pin reads that spelling rather than
    // assuming it.
    let open = text
        .find("\"names\"")
        .expect("the open faces reach the wire");
    let start = open + text[open..].find('[').expect("a list");
    let mut depth = 0usize;
    let mut end = start;
    for (i, ch) in text[start..].char_indices() {
        match ch {
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    end = start + i;
                    break;
                }
            }
            _ => {}
        }
    }
    let entry = text[start + 1..end].trim().to_owned();
    assert!(
        entry.contains("\"Cap\": \"End\""),
        "the one designated face is the extrude's end cap: {entry}"
    );
    // Doubling the list's one entry: `[x]` → `[x, x]`.
    let corrupt = format!("{}[{entry}, {entry}]{}", &text[..start], &text[end + 1..]);
    match load(&corrupt, Tol::witness()) {
        Err(PersistError::Snapshot(editor_core::SnapshotError::SelectionShape {
            fault: editor_core::SelectionFault::Repeated { first: 0, again: 1 },
            ..
        })) => {}
        other => panic!("a repeated designation must refuse typed, got {other:?}"),
    }
    // The uncorrupted text round-trips, so the refusal above is the
    // repeat's and not the surgery's.
    let back = load(&text, Tol::witness()).expect("the cup loads");
    assert!(back.bit_eq(&d.doc));
}

/// **A dual has no shell door**: the reason the two documents sit
/// beside the registry, pinned as the typed refusal it is rather than
/// left to a red in another program's row.
#[test]
fn a_dual_evaluation_refuses_the_shell_typed() {
    for d in [cup::document(), vessel::document()] {
        let ev = eval::<Dual64>(&d.doc);
        let shell = d.result.expect("head");
        match crate::fixture::own_failure(&ev, shell) {
            Some(e) => {
                assert!(
                    matches!(
                        e.kind,
                        NodeErrorKind::ShellLaneUnsupported { scalar: "dual" }
                    ),
                    "{}: expected the lane refusal, got {:?}",
                    d.name,
                    e.kind
                );
            }
            None => panic!(
                "{}: expected a typed refusal at Dual64, got {:?}",
                d.name,
                ev.stand(shell)
            ),
        }
        // Everything else built or is poisoned through the shell (its
        // world placement): the refusal is the shell's alone.
        let upstream_bad: Vec<_> = failures(&ev)
            .into_iter()
            .filter(|s| {
                !s.starts_with(&format!("{shell:?}"))
                    && !s.ends_with(&format!("poisoned through {shell:?}"))
            })
            .collect();
        assert!(upstream_bad.is_empty(), "{}: {upstream_bad:?}", d.name);
    }
}

/// **Both documents round-trip through persistence**, the tube pair's
/// row: the wire form of an ordered `open` list comes back bit for bit.
#[test]
fn both_documents_round_trip_through_persistence() {
    for d in [cup::document(), vessel::document()] {
        let text = save(&d.doc, Tol::witness()).expect("saves");
        let back = load(&text, Tol::witness()).expect("loads");
        assert!(back.bit_eq(&d.doc), "{}: loaded document", d.name);
        assert_eq!(
            save(&back, Tol::witness()).expect("re-saves"),
            text,
            "{}: save bytes not canonical",
            d.name
        );
        assert!(
            back.ids()
                .iter()
                .any(|&id| matches!(back.node(id), Some(Node::Shell { .. }))),
            "{}: the round-tripped recipe carries no shell",
            d.name
        );
    }
}

/// **The pole-touching ball row**: a sealed `Shell` over the revolved
/// half disc (`die_pips`' ball: one bulge-1 arc pole to pole, closed on
/// the axis) evaluates green, tier-3 valid at the difference of two
/// balls `4/3·π(R³ − (R−t)³)` — the route a user takes from a revolve.
#[test]
fn a_sealed_shell_over_a_revolved_ball_is_the_difference_of_two_balls() {
    use corpus::die_pips::PIP_R;
    let d = corpus::die_pips::document();
    let ball = d
        .doc
        .ids()
        .iter()
        .copied()
        .find(|&id| matches!(d.doc.node(id), Some(Node::Revolve { .. })))
        .expect("the pip ball");
    let t = 0.01;
    let (doc, sealed) = fixture::insert(
        d.doc,
        Node::shell(editor_core::Operand::output(ball, 0), fixture::len(t), None),
    );
    let ev = eval::<f64>(&doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "shelled ball:\n{}", bad.join("\n"));
    let body = topo::test_support::finished(
        "body",
        topo::Body::clone(&(body_of(&ev, sealed))),
        Tol::witness(),
    );
    assert_eq!(
        topo::validate_geometric(&body, Tol::witness()),
        Ok(()),
        "tier 3"
    );
    assert_eq!(body.shells().count(), 2, "an outer and a cavity shell");
    let m = topo::mass_properties(
        &body,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect("mass properties");
    let want = 4.0 / 3.0 * std::f64::consts::PI * (PIP_R.powi(3) - (PIP_R - t).powi(3));
    // `sweep`'s `pole_ball_shells` rule: rounding scales with R³, the
    // pad is the quadrature's own bound.
    assert!(
        (m.enclosure.volume - want).abs() <= 1e-12 * PIP_R.powi(3) + m.enclosure.volume_pad,
        "volume {} vs the closed form {want}",
        m.enclosure.volume
    );
}

/// **A tube's wall opens from a document into two seamed bands.** The
/// full revolve of an annular meridian wears its outer wall on one face
/// walking its seam between the two caps' circles; opened, the wall's rim
/// is a band at each circle. The name table carries the first band as
/// `Rim(wall)` and the second as the rim's hole `0`; the seam the surgery
/// divided is named as two pieces of itself, each by its ends, so no face
/// or edge is left unnamed. Tier 3 holds on the evaluated body.
#[test]
fn a_tubes_wall_opens_into_two_bands_and_its_seam_pieces_are_named() {
    use editor_core::{LoopProgram, ProfileProgram, ProgramStep, ProgramTarget, names::Qualifier};
    let mut r = corpus::Recorder::new();
    let meridian = LoopProgram::Chain(vec![
        ProgramStep::Start(fixture::len2([0.25, 0.0])),
        ProgramStep::LineTo(ProgramTarget::Point(fixture::len2([0.5, 0.0]))),
        ProgramStep::LineTo(ProgramTarget::Point(fixture::len2([0.5, 0.375]))),
        ProgramStep::LineTo(ProgramTarget::Point(fixture::len2([0.25, 0.375]))),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![meridian.into()],
        ids: Vec::new(),
        on: None,
    }));
    let tube = r.insert(fixture::revolve_about(
        profile,
        (0.0, 0.0),
        crate::fixture::along_y(),
        fixture::ang(std::f64::consts::TAU),
    ));
    // The outer wall: the meridian's second segment, at r = 1/2.
    let wall_piece = fixture::piece(&r.doc, tube, 0, 1);
    let wall = editor_core::band(tube, wall_piece.clone());
    let shell = r.insert(Node::shell(
        editor_core::Operand::output(tube, 0),
        fixture::len(0.0625),
        crate::fixture::flat(vec![wall.clone()]),
    ));
    let ev = eval::<f64>(&r.doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "the opened tube:\n{}", bad.join("\n"));
    let body = body_of(&ev, shell);
    assert_eq!(
        topo::validate_geometric(&body, Tol::witness()),
        Ok(()),
        "tier 3"
    );
    let table = ev.table_at(shell).expect("evaluated");
    for (which, seg) in [
        ("the first band", RoleSeg::Rim(wall.clone().into())),
        (
            "the second band",
            RoleSeg::HoleRim {
                of: wall.into(),
                hole: 0,
            },
        ),
    ] {
        assert!(
            matches!(
                table.lookup(&shelled(shell, EntityKind::Face, seg)),
                Some(editor_core::names::Entry::Unique(_))
            ),
            "{which} is named"
        );
    }
    let pieces: Vec<_> = table
        .iter()
        .filter(|(n, _)| {
            n.kind == EntityKind::Edge
                && matches!(n.path.last(), Some(RoleSeg::Fragment(Qualifier::Ends(_))))
        })
        .collect();
    assert_eq!(pieces.len(), 2, "the divided seam's two pieces: {pieces:?}");
    // The line both hang off is the wall's own seam: the revolve's seam
    // edge swept from the wall's meridian piece, carried through.
    let wall_seam = StableName {
        kind: EntityKind::Edge,
        node: tube,
        path: vec![RoleSeg::Meridian(
            editor_core::MeridianEnd::Seam,
            wall_piece.into(),
        )],
    };
    for (name, _) in &pieces {
        assert_eq!(
            (name.node, &name.path[0]),
            (wall_seam.node, &wall_seam.path[0]),
            "each is a piece of the wall's own seam: {name:?}"
        );
    }
    for (name, _) in &pieces {
        assert!(
            matches!(
                table.lookup(name),
                Some(editor_core::names::Entry::Unique(_))
            ),
            "each piece resolves alone: {name:?}"
        );
    }
}

/// The meridian `outline` turned all the way round and shelled at 1/16 with
/// the wall of its first segment open: each name of the shell's table, and how
/// it reads with the document's own ids told by what they are of (a segment by
/// its place, a node by what it makes), as two documents' names compare.
fn opened_round_wall(outline: &[(f64, f64)]) -> Vec<(StableName, String)> {
    use editor_core::{LoopProgram, ProfileProgram};
    let mut r = corpus::Recorder::new();
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon(outline.iter().copied())
                .unwrap()
                .into(),
        ],
        ids: Vec::new(),
        on: None,
    }));
    let part = r.insert(fixture::revolve_about(
        profile,
        (0.0, 0.0),
        crate::fixture::along_y(),
        fixture::ang(std::f64::consts::TAU),
    ));
    let piece = fixture::piece(&r.doc, part, 0, 0);
    let wall = editor_core::band(part, piece);
    let shell = r.insert(Node::shell(
        editor_core::Operand::output(part, 0),
        fixture::len(0.0625),
        crate::fixture::flat(vec![wall.clone()]),
    ));
    let ev = eval::<f64>(&r.doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "{outline:?}:\n{}", bad.join("\n"));
    let body = body_of(&ev, shell);
    assert_eq!(topo::validate_geometric(&body, Tol::witness()), Ok(()));
    let segments = (0..outline.len()).map(|i| {
        let piece = fixture::piece(&r.doc, part, 0, i);
        (format!("{piece:?}"), format!("segment {i}"))
    });
    let nodes = [(part, "the part"), (shell, "the shell")];
    let nodes = nodes.map(|(node, what)| (format!("{node:?}"), what.to_string()));
    let ids: Vec<_> = segments.chain(nodes).collect();
    let table = ev.table_at(shell).expect("evaluated");
    let names: Vec<_> = table
        .iter()
        .map(|(name, entry)| {
            let one = matches!(entry, editor_core::names::Entry::Unique(_));
            assert!(one, "{name:?} is one entity's");
            let read = ids.iter().fold(format!("{name:?}"), |read, (id, what)| {
                read.replace(id.as_str(), what)
            });
            assert!(!read.contains("digest"), "an id is left in {read}");
            (name.clone(), read)
        })
        .collect();
    let cells = body.faces().count() + body.edges().count() + body.vertices().count();
    assert_eq!(names.len(), cells + 1, "each cell, and the body");
    names
}

/// **A tube's plain end is named as if its other end had no flange, and the
/// flange's end is a wall's end**: the band at the plain end, the piece of the
/// wall's seam in it and that piece's corners. Under the flange the hollow
/// goes on, so the band there is no rim of the opened face, and its piece is
/// the seam's twin's. With a flange at each end neither band is a rim.
#[test]
fn a_flange_leaves_the_names_at_a_tubes_other_end() {
    use editor_core::names::Qualifier;
    // The wall first, so that it and the plain end have the same pieces.
    let plain = [(0.5, 0.5), (0.5, 1.5), (0.25, 1.5), (0.25, 0.5)];
    let flanged = [
        (0.5, 0.5),
        (0.5, 1.5),
        (0.25, 1.5),
        (0.25, 0.0),
        (1.0, 0.0),
        (1.0, 0.5),
    ];
    let bobbin = [
        (0.5, 0.5),
        (0.5, 1.5),
        (1.0, 1.5),
        (1.0, 2.0),
        (0.25, 2.0),
        (0.25, 0.0),
        (1.0, 0.0),
        (1.0, 0.5),
    ];
    // A cone's tip on a wider disc: one wall's end, on an uncut seam.
    let tip = [(0.5, 0.5), (0.0, 1.0), (0.0, 0.0), (1.0, 0.0), (1.0, 0.5)];

    /// How each name that `is` one reads.
    fn those(names: &[(StableName, String)], is: impl Fn(&StableName) -> bool) -> Vec<&str> {
        let found = names.iter().filter(|(name, _)| is(name));
        found.map(|(_, read)| read.as_str()).collect()
    }
    let is_rim = |name: &StableName| {
        let last = name.path.last();
        matches!(last, Some(RoleSeg::Rim(_) | RoleSeg::HoleRim { .. }))
    };
    let is_end = |name: &StableName| matches!(name.path.last(), Some(RoleSeg::WallEnd(_)));
    let is_piece = |name: &StableName, twin: bool| {
        let cut = matches!(
            name.path.last(),
            Some(RoleSeg::Fragment(Qualifier::Ends(_)))
        );
        cut && matches!(name.path[0], RoleSeg::Inner(_)) == twin
    };
    let [of_plain, of_flanged, of_bobbin, of_tip] =
        [&plain[..], &flanged, &bobbin, &tip].map(opened_round_wall);
    for (what, names, faces, pieces) in [
        ("plain", &of_plain, (2, 0), (2, 0)),
        ("flanged", &of_flanged, (1, 1), (1, 1)),
        ("a bobbin", &of_bobbin, (0, 2), (0, 2)),
        ("a tip", &of_tip, (0, 1), (0, 0)),
    ] {
        let got = (those(names, is_rim).len(), those(names, is_end).len());
        assert_eq!(got, faces, "{what}: rims and walls' ends");
        let own = those(names, |name| is_piece(name, false)).len();
        let twins = those(names, |name| is_piece(name, true)).len();
        assert_eq!((own, twins), pieces, "{what}: pieces of seams");
    }

    let rim = those(&of_flanged, is_rim)[0];
    assert!(
        those(&of_plain, is_rim).contains(&rim),
        "the plain end's rim: {rim}"
    );
    let own = |name: &StableName| is_piece(name, false);
    let (piece, pieces) = (those(&of_flanged, own)[0], those(&of_plain, own));
    assert!(
        pieces.contains(&piece),
        "the piece at the plain end: {piece}, of {pieces:#?}"
    );
}

/// A prism of `outline`, 2 high, shelled at 1/8 with its side `side` open.
fn opened_side(outline: &[(f64, f64)], side: u32) -> (ProfileDoc, StableName, RecipeNodeId) {
    use editor_core::{LoopProgram, ProfileProgram};
    let mut r = corpus::Recorder::new();
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon(outline.iter().copied())
                .unwrap()
                .into(),
        ],
        ids: Vec::new(),
        on: None,
    }));
    let prism = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: fixture::len(2.0),
        slide: editor_core::straight(),
    });
    let open = fixture::fname(prism, fixture::wall(&r.doc, prism, side));
    let shell = r.insert(Node::shell(
        prism,
        fixture::len(0.125),
        crate::fixture::flat(vec![open.clone()]),
    ));
    (r.doc, open, shell)
}

/// **An edit that cuts the opened face's part of the rim in two leaves its
/// old name on neither**: the rim of an L's side is `Rim` of the side, and
/// once a second wall rises across it the name has vanished: a reader is told
/// so, with where it was, and is offered neither half.
#[test]
fn a_rim_that_an_edit_cuts_in_two_loses_its_name() {
    use editor_core::resolve::{Resolution, ResolveError, RunCtx, resolve, resolve_with_prior};
    // The wall at the floor's far end goes down to 1, and once edited up
    // to 4.
    let outline = |far: f64| {
        [
            (4.5, 1.5),
            (1.5, 1.5),
            (1.5, 4.0),
            (0.0, 4.0),
            (0.0, 0.0),
            (6.0, 0.0),
            (6.0, far),
            (4.5, far),
        ]
    };
    let (doc, open, shell) = opened_side(&outline(1.0), 0);
    let (profile, drawn) = doc
        .ids()
        .into_iter()
        .find_map(|id| match doc.node(id) {
            Some(Node::Profile(p)) => Some((id, p.kept_in_place())),
            _ => None,
        })
        .expect("the outline's node");
    let edited = editor_core::apply(
        &doc,
        &editor_core::DocEdit::SetProgram {
            node: profile,
            loops: vec![
                editor_core::LoopProgram::polygon(outline(4.0))
                    .unwrap()
                    .into(),
            ],
            ids: drawn,
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("the far wall is raised")
    .doc;
    let (before, after) = (eval::<f64>(&doc), eval::<f64>(&edited));
    let rim = fixture::fname(shell, RoleSeg::Rim(open.into()));
    let at = fixture::out(&doc, shell);
    let (prior, new) = (
        RunCtx {
            doc: &doc,
            eval: &before,
        },
        RunCtx {
            doc: &edited,
            eval: &after,
        },
    );
    assert!(matches!(
        resolve(prior, at, &rim),
        Ok(Resolution::Resolved(_))
    ));
    let Ok(Resolution::Failed(failed)) = resolve_with_prior(new, prior, at, &rim) else {
        panic!("the name still finds a face");
    };
    let ResolveError::Vanished { last_good, .. } = failed.error else {
        panic!("{:?}", failed.error);
    };
    assert!(last_good.is_some(), "where it was");
    assert!(failed.offers.is_empty(), "neither half is offered");
}

/// How many faces of the shell are named `Rim(of)`, `RimStrip` and
/// `WallEnd`, and how many vertices `RimCrossing`. Each name is one
/// entity's, and each made of edges' names holds just those of the edges
/// that bound the face, a piece of one as its edge.
fn rim_names(
    what: &str,
    body: &topo::Body<f64>,
    table: &editor_core::names::NameTable,
    of: &StableName,
) -> [usize; 4] {
    use editor_core::names::Entry;
    // A piece's name is by its own ends, and not by the piece it was cut
    // from, so two are the same edge's where they agree without them.
    let whole = |mut name: StableName| {
        if matches!(name.path.last(), Some(RoleSeg::Fragment(_))) {
            name.path.pop();
        }
        name
    };
    let mut found = [0; 4];
    for (name, entry) in table.iter() {
        let Entry::Unique(at) = entry else {
            panic!("{what}: {name:?} is one entity's, and not {entry:?}")
        };
        let edges = match &name.path[..] {
            [RoleSeg::Rim(source)] if source.name() == of => {
                found[0] += 1;
                continue;
            }
            [RoleSeg::RimStrip(edges)] => {
                found[1] += 1;
                edges
            }
            [RoleSeg::WallEnd(edges)] => {
                found[2] += 1;
                edges
            }
            [RoleSeg::RimCrossing { edge, hollow, .. }] => {
                found[3] += 1;
                let EntityKey::Vertex(vertex) = at.key else {
                    panic!("{what}: {name:?} is a vertex")
                };
                let of_hollow = |name: &StableName| match &name.path[..] {
                    [RoleSeg::Inner(of)] => Some(whole(of.name().clone())),
                    // Several twins in one stand for the set of their edges.
                    [RoleSeg::Merged(twins)] => {
                        let of = twins.iter().map(|twin| match &twin.path[..] {
                            [RoleSeg::Inner(of)] => Some(of.name().clone()),
                            _ => None,
                        });
                        let path = vec![RoleSeg::Merged(of.collect::<Option<_>>()?)];
                        Some(StableName {
                            path,
                            ..name.clone()
                        })
                    }
                    _ => None,
                };
                let here: Vec<StableName> = body
                    .edges()
                    .filter(|&(edge, _)| {
                        let ends = body.edge_vertices(edge);
                        ends.is_some_and(|(from, to)| from == vertex || to == vertex)
                    })
                    .map(|(edge, _)| {
                        let key = editor_core::names::EntityRef {
                            body: 0,
                            key: EntityKey::Edge(edge),
                        };
                        whole(table.name_of(&key).expect("a named edge").clone())
                    })
                    .collect();
                let own = whole(edge.name().clone());
                assert!(here.contains(&own), "{what}: {own:?} ends at {name:?}");
                let twin = whole(hollow.name().clone());
                assert!(
                    here.iter()
                        .any(|name| of_hollow(name).as_ref() == Some(&twin)),
                    "{what}: the twin of {twin:?} ends at {name:?}"
                );
                continue;
            }
            _ => continue,
        };
        let EntityKey::Face(face) = at.key else {
            panic!("{what}: {name:?} is a face")
        };
        let mut bounds: Vec<StableName> = body
            .edges()
            .filter(|(_, edge)| {
                let halves = [edge.he_plus, edge.he_minus];
                halves
                    .iter()
                    .any(|&he| body.face_of_half_edge(he) == Some(face))
            })
            .map(|(edge, _)| {
                let key = editor_core::names::EntityRef {
                    body: 0,
                    key: EntityKey::Edge(edge),
                };
                let name = table.name_of(&key).expect("a named edge").clone();
                whole(name)
            })
            .collect();
        bounds.sort();
        bounds.dedup();
        let mut edges: Vec<StableName> = edges.iter().cloned().map(whole).collect();
        edges.sort();
        edges.dedup();
        assert_eq!(edges, bounds, "{what}: {name:?}");
    }
    found
}

/// A block 6 by 4 by 3, bored through at each of `bores`, with a pocket down to
/// `z = 1` over `y`, opened at the pocket's floor at 0.125.
struct Pocket {
    doc: ProfileDoc,
    /// The node of the pocket's drawing.
    drawn: RecipeNodeId,
    floor: StableName,
    shell: RecipeNodeId,
}

fn rect(x: (f64, f64), y: (f64, f64)) -> [(f64, f64); 4] {
    [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

fn pocket(y: (f64, f64), bores: &[[(f64, f64); 4]]) -> Pocket {
    use editor_core::{LoopProgram, ProfileProgram};
    let mut r = corpus::Recorder::new();
    let prism = |r: &mut corpus::Recorder, outlines: Vec<[(f64, f64); 4]>, high| {
        let loops = outlines.into_iter();
        let profile = r.insert(Node::Profile(ProfileProgram {
            loops: loops
                .map(|outline| LoopProgram::polygon(outline).unwrap().into())
                .collect(),
            ids: Vec::new(),
            on: None,
        }));
        let solid = r.insert(Node::Extrude {
            profile: profile.into(),
            distance: fixture::len(high),
            slide: editor_core::straight(),
        });
        (profile, solid)
    };
    let outlines = core::iter::once(rect((0.0, 6.0), (0.0, 4.0))).chain(bores.iter().copied());
    let (_, block) = prism(&mut r, outlines.collect(), 3.0);
    let (drawn, tool) = prism(&mut r, vec![rect((2.0, 4.0), y)], 3.0);
    let up = geom_core::RigidMotion::translation(geom_core::Vec3::new(0.0, 0.0, 1.0)).unwrap();
    let tool = r.against(block, tool, &up);
    let cut = r.insert(Node::Subtract {
        from: block.into(),
        tool: tool.into(),
    });
    let ev = eval::<f64>(&r.doc);
    let body = body_of(&ev, cut);
    let on_floor = |face| {
        matches!(body.face_surface(face), Ok(geom::Surface::Plane { frame })
            if frame.axis().z.abs() > 0.9 && (frame.origin().z - 1.0).abs() < 1e-9)
    };
    let mut faces = body.faces().map(|(face, _)| face);
    let floor = editor_core::names::EntityRef {
        body: 0,
        key: EntityKey::Face(faces.find(|&f| on_floor(f)).expect("the pocket's floor")),
    };
    let floor = ev.table_at(cut).unwrap().name_of(&floor).unwrap().clone();
    let shell = r.insert(Node::shell(
        cut,
        fixture::len(0.125),
        fixture::flat(vec![floor.clone()]),
    ));
    Pocket {
        doc: r.doc,
        drawn,
        floor,
        shell,
    }
}

impl Pocket {
    /// The document with the pocket drawn over `y`, as an edit of this one.
    fn redrawn(&self, y: (f64, f64)) -> ProfileDoc {
        let Some(Node::Profile(program)) = self.doc.node(self.drawn) else {
            panic!("the pocket's drawing")
        };
        let edit = editor_core::DocEdit::SetProgram {
            node: self.drawn,
            loops: vec![
                editor_core::LoopProgram::polygon(rect((2.0, 4.0), y))
                    .unwrap()
                    .into(),
            ],
            ids: program.kept_in_place(),
            fresh: Vec::new(),
        };
        editor_core::apply(&self.doc, &edit, Tol::witness())
            .expect("the pocket is drawn again")
            .doc
    }

    /// The names of the rim's faces in `doc`, each with the middle of the box
    /// round its face, in `y`.
    fn rims(&self, what: &str, doc: &ProfileDoc) -> Vec<(StableName, f64)> {
        let ev = eval::<f64>(doc);
        let bad = failures(&ev);
        assert!(bad.is_empty(), "{what}:\n{}", bad.join("\n"));
        let body = body_of(&ev, self.shell);
        assert_eq!(
            topo::validate_geometric(&body, Tol::witness()),
            Ok(()),
            "{what}: tier 3"
        );
        let table = ev.table_at(self.shell).expect("evaluated");
        let mut rims = Vec::new();
        for (name, entry) in table.iter() {
            if !matches!(
                name.path[..],
                [RoleSeg::Rim(_) | RoleSeg::HoleRim { .. } | RoleSeg::RimStrip(_)]
            ) {
                continue;
            }
            let editor_core::names::Entry::Unique(at) = entry else {
                panic!("{what}: {name:?} is one face's, and not {entry:?}")
            };
            let EntityKey::Face(face) = at.key else {
                panic!("{what}: {name:?} is a face's")
            };
            let mut reach = (f64::MAX, f64::MIN);
            for (edge, data) in body.edges() {
                let mut halves = [data.he_plus, data.he_minus].into_iter();
                if halves.any(|he| body.face_of_half_edge(he) == Some(face)) {
                    let (from, to) = body.edge_vertices(edge).expect("a live edge");
                    for (vertex, at) in body.vertex_points() {
                        if vertex == from || vertex == to {
                            reach = (reach.0.min(at.y), reach.1.max(at.y));
                        }
                    }
                }
            }
            rims.push((name.clone(), (reach.0 + reach.1) / 2.0));
        }
        rims
    }
}

/// **An edit that breaks a pocket out through the block's side does not turn
/// its wall's end into the face's rim**: the end is a `WallEnd` before, when
/// it stands all of the way round and the floor has no rim, and after.
#[test]
fn a_pocket_broken_out_keeps_its_walls_end_apart_from_the_rim() {
    for (what, from, want) in [
        ("a pocket", 1.0, [0, 0, 1, 0]),
        ("a pocket broken out", -1.0, [1, 0, 1, 2]),
    ] {
        let Pocket {
            doc, floor, shell, ..
        } = pocket((from, 3.0), &[]);
        let ev = eval::<f64>(&doc);
        let bad = failures(&ev);
        assert!(bad.is_empty(), "{what}:\n{}", bad.join("\n"));
        let table = ev.table_at(shell).expect("evaluated");
        let found = rim_names(what, &body_of(&ev, shell), table, &floor);
        assert_eq!(found, want, "{what}");
    }
}

/// **A rim's name says which outline it stands at, and an edit never hands it
/// to the face at another.** A pocket with a square bore through its floor,
/// broken out through the block's side, has a rim at the side and one round
/// the bore. With its near wall drawn inside the block it has the bore's
/// alone, whole, and with the wall nearer to the bore than the wall is thick
/// the bore's cut short, which the floor's outer boundary bounds as well.
#[test]
fn a_rims_name_stays_at_its_outline_as_a_pocket_moves() {
    use editor_core::resolve::{Resolution, ResolveError, RunCtx, resolve_with_prior};
    let made = pocket((-1.0, 3.0), &[rect((2.9, 3.2), (1.05, 1.4))]);
    let rim = RoleSeg::Rim(made.floor.clone().into());
    let bore = RoleSeg::HoleRim {
        of: made.floor.clone().into(),
        hole: 0,
    };
    let [rim, bore] = [rim, bore].map(|seg| fixture::fname(made.shell, seg));
    let docs = [
        made.doc.clone(),
        made.redrawn((0.5, 3.0)),
        made.redrawn((1.0, 3.0)),
    ];
    // The bore's rim runs from y = 0.925 to 1.525, and from the wall on where
    // that is nearer.
    let at_side = (&rim, 0.0625);
    let want = [
        vec![at_side, (&bore, 1.225)],
        vec![(&bore, 1.225)],
        vec![(&bore, 1.2625)],
    ];
    for (i, (doc, want)) in docs.iter().zip(&want).enumerate() {
        let what = format!("document {i}");
        let found = made.rims(&what, doc);
        assert_eq!(found.len(), want.len(), "{what}: {found:?}");
        for &(name, y) in want {
            let at = found.iter().find(|(n, _)| n == name);
            let at = at
                .unwrap_or_else(|| panic!("{what}: no {name:?} in {found:?}"))
                .1;
            assert!(
                (at - y).abs() < 1e-9,
                "{what}: {name:?} is at {at}, not {y}"
            );
        }
    }
    let evals: Vec<_> = docs.iter().map(eval::<f64>).collect();
    let at = fixture::out(&made.doc, made.shell);
    for (from, to, name, stays) in [
        (0, 1, &rim, false),
        (0, 2, &rim, false),
        (0, 1, &bore, true),
        (0, 2, &bore, true),
        (1, 2, &bore, true),
    ] {
        let ctx = |i: usize| RunCtx {
            doc: &docs[i],
            eval: &evals[i],
        };
        let found = resolve_with_prior(ctx(to), ctx(from), at, name);
        let what = format!("{name:?} from document {from} in {to}: {found:?}");
        match found {
            Ok(Resolution::Resolved(_)) => assert!(stays, "{what}"),
            Ok(Resolution::Failed(failed)) => assert!(
                !stays && matches!(failed.error, ResolveError::Vanished { .. }),
                "{what}"
            ),
            _ => panic!("{what}"),
        }
    }
}

/// A face with several holes has no `HoleRim`: the rim round each is a
/// `RimStrip`, so filling one hole does not hand its name to the other.
#[test]
fn the_rims_round_two_holes_are_named_for_their_edges() {
    let bores = [2.4, 3.2].map(|x| rect((x, x + 0.3), (1.5, 1.8)));
    let Pocket {
        doc, floor, shell, ..
    } = pocket((1.0, 3.0), &bores);
    let ev = eval::<f64>(&doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    let table = ev.table_at(shell).expect("evaluated");
    let found = rim_names("two bores", &body_of(&ev, shell), table, &floor);
    assert_eq!(found, [0, 2, 1, 0]);
    let of_hole = |(name, _): &(&StableName, _)| matches!(name.path[..], [RoleSeg::HoleRim { .. }]);
    assert_eq!(table.iter().filter(of_hole).count(), 0);
}

/// **A rim's name goes where its outline does**: a pocket broken out through
/// one side of the block and then through the other has the floor's rim at
/// the side that it is open to.
#[test]
fn a_rims_name_follows_the_side_a_pocket_is_open_to() {
    let made = pocket((-1.0, 3.0), &[]);
    let rim = fixture::fname(made.shell, RoleSeg::Rim(made.floor.clone().into()));
    for (y, at) in [((-1.0, 3.0), 0.0625), ((1.0, 5.0), 3.9375)] {
        let found = made.rims("open to a side", &made.redrawn(y));
        let [(name, middle)] = &found[..] else {
            panic!("one face at the floor's outer boundary, and not {found:?}")
        };
        assert_eq!(name, &rim);
        assert!((middle - at).abs() < 1e-9, "{middle}, not {at}");
    }
}

/// **An opening beside a wall that rises from it**, in an L, a T and a
/// channel, whose rim is several faces. The one part at the opened side's
/// outer boundary is its `Rim`, one of several is a `RimStrip` and a wall's
/// end a `WallEnd`,
/// named for the edges that bound it, and so are the vertices where the two
/// outlines cross; each answers to one entity, and so does each piece of an
/// edge that a crossing divides.
#[test]
fn an_opening_beside_a_risen_wall_names_each_of_its_rims_faces() {
    let ell = [
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 1.5),
        (1.5, 1.5),
        (1.5, 4.0),
        (0.0, 4.0),
    ];
    let channel = [
        (0.0, 0.0),
        (6.0, 0.0),
        (6.0, 4.0),
        (4.5, 4.0),
        (4.5, 1.5),
        (1.5, 1.5),
        (1.5, 4.0),
        (0.0, 4.0),
    ];
    // The opened side's index, and how many faces are a `Rim`, a `RimStrip`
    // and a `WallEnd`, and how many vertices a crossing.
    for (what, outline, side, want) in [
        ("an L", &ell[..], 2, [1, 0, 1, 2]),
        ("an L's other side", &ell[..], 3, [1, 0, 1, 2]),
        ("a channel", &channel[..], 4, [0, 2, 2, 4]),
    ] {
        let (doc, open, shell) = opened_side(outline, side);
        let ev = eval::<f64>(&doc);
        let bad = failures(&ev);
        assert!(bad.is_empty(), "{what}:\n{}", bad.join("\n"));
        let certified = failures(&eval::<geom_core::Interval>(&doc));
        assert!(
            certified.is_empty(),
            "{what} (interval):\n{}",
            certified.join("\n")
        );
        let body = body_of(&ev, shell);
        assert_eq!(
            topo::validate_geometric(&body, Tol::witness()),
            Ok(()),
            "{what}: tier 3"
        );
        let table = ev.table_at(shell).expect("evaluated");
        let found = rim_names(what, &body, table, &open);
        assert_eq!(found, want, "{what}");
        // Of the two ends of a side of the opened face under a wall, walked
        // with the face on its left, the first runs into the hollow.
        for (name, entry) in table.iter() {
            let [RoleSeg::RimCrossing { enters, .. }] = &name.path[..] else {
                continue;
            };
            let editor_core::names::Entry::Unique(at) = entry else {
                unreachable!("asserted above")
            };
            let EntityKey::Vertex(at) = at.key else {
                panic!("{what}: a crossing is a vertex")
            };
            let at = body.vertex_points().find(|(v, _)| *v == at).unwrap().1;
            let low = at.z < 1.0;
            let first = if side == 3 || at.x > 4.0 { !low } else { low };
            assert_eq!(*enters, first, "{what}: at {at:?}");
        }
    }
}

/// **An opening's rim is named for the edges that the inset parted**: a rod's
/// seam that slides past a corner of its end makes two arcs of the cavity one,
/// or one two (`sweep::test_support::slid_seam`, drawn here as a document). The
/// one is the `Merged` set of the two arcs' twins, and the pieces are of the
/// arc's twin, by their ends. A wall rises beside the end and crosses that arc.
#[test]
fn a_rim_is_named_for_the_arcs_a_seam_slid_between() {
    use editor_core::program::DrawnOn;
    use editor_core::test_support::{axes_at, frame_on};
    use editor_core::{Bodies, LoopProgram, Operand, ProfileProgram};
    use fixture::{ang, len, len2};
    let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let round = |r, n, phase: f64| LoopProgram::CircleSplit {
        centre: len2([0.0, 0.0]),
        radius: len(r),
        n,
        phase: ang(phase.to_radians()),
    };
    let block = |x, y| LoopProgram::polygon(rect(x, y)).unwrap();
    for groove in [true, false] {
        let what = if groove { "a groove" } else { "a bar" };
        let mut r = corpus::Recorder::new();
        let mut solid = |outline: LoopProgram<_>, on: Option<(RecipeNodeId, _)>, high| {
            let on = on.map(|(body, at)| DrawnOn {
                frame: frame_on(&r.doc, &Operand::output(body, 0), &at, Tol::witness()),
                faces: Vec::new(),
            });
            let profile = r.insert(Node::Profile(ProfileProgram {
                loops: vec![outline.into()],
                ids: Vec::new(),
                on,
            }));
            r.insert(Node::Extrude {
                profile: profile.into(),
                distance: len(high),
                slide: editor_core::straight(),
            })
        };
        let rod = solid(round(0.1, 2, if groove { 40.1 } else { 35.45 }), None, 0.6);
        let up = |z| axes_at([0.0, 0.0, z], x, y);
        let across = |half: f64| axes_at([-half, 0.0, 0.6], y, z);
        let low = solid(block((-0.2, 0.2), (-0.2, 0.0)), Some((rod, up(0.57))), 0.2);
        let (crossing, post) = if groove {
            let post = block((-0.03, 0.03), (0.075, 0.14));
            (
                solid(round(0.06, 2, 0.0), Some((rod, across(0.3))), 0.6),
                Some(solid(post, Some((rod, up(0.5))), 0.2)),
            )
        } else {
            let bar = round(0.06, 2, 0.0);
            (solid(bar, Some((rod, across(0.2))), 0.4), None)
        };
        let cut = |from: RecipeNodeId, tool: RecipeNodeId| Node::Subtract {
            from: from.into(),
            tool: tool.into(),
        };
        let with = |a: RecipeNodeId, b: RecipeNodeId| Node::Union {
            members: Bodies::spelled(vec![a.into(), b.into()]),
        };
        let lowered = r.insert(cut(rod, low));
        let part = match post {
            Some(post) => {
                let grooved = r.insert(cut(lowered, crossing));
                r.insert(with(grooved, post))
            }
            None => r.insert(with(lowered, crossing)),
        };
        // The end's face, by the name that the cuts left it.
        let before = eval::<f64>(&r.doc);
        let solid = body_of(&before, part);
        let ends = solid.faces().map(|(face, _)| face).filter(|&face| {
            topo::face_normal::face_plane(&solid, face).is_some_and(|plane| {
                plane.normal.z > 1.0 - 1e-9 && (plane.origin.z - 0.6).abs() < 1e-9
            })
        });
        let [end] = ends.collect::<Vec<_>>()[..] else {
            panic!("{what}: one face at the end")
        };
        let key = editor_core::names::EntityRef {
            body: 0,
            key: EntityKey::Face(end),
        };
        let table = before.table_at(part).expect("evaluated");
        let end = table.name_of(&key).expect("a named face").clone();
        let shell = r.insert(Node::shell(
            Operand::output(part, 0),
            len(0.01),
            fixture::flat(vec![end.clone()]),
        ));
        let ev = eval::<f64>(&r.doc);
        assert!(
            failures(&ev).is_empty(),
            "{what}: {}",
            failures(&ev).join("\n")
        );
        let (body, table) = (body_of(&ev, shell), ev.table_at(shell).expect("evaluated"));
        let [rims, strips, ends, crossings] = rim_names(what, &body, table, &end);
        assert_eq!(rims + strips, 1, "{what}: one part of the end");
        assert_eq!((ends, crossings), (1, 2), "{what}");

        // The arcs of the end, by the part's own names.
        let source = ev.table_at(part).expect("evaluated");
        let solid_part = body_of(&ev, part);
        let arcs: Vec<StableName> = solid_part
            .edges()
            .filter(|&(edge, _)| {
                let curve = solid_part.edge(edge).unwrap().certified().unwrap();
                let (a, b) = curve.params();
                let at = [a, (a + b) / 2.0, b].map(|t| curve.carrier().eval(t));
                at.iter()
                    .all(|p| (p.z - 0.6).abs() < 1e-9 && (p.x.hypot(p.y) - 0.1).abs() < 1e-9)
            })
            .map(|(edge, _)| {
                let key = editor_core::names::EntityRef {
                    body: 0,
                    key: EntityKey::Edge(edge),
                };
                source.name_of(&key).expect("a named edge").clone()
            })
            .collect();
        let twin = |of: &StableName| {
            fixture::minted(EntityKind::Edge, shell, RoleSeg::Inner(of.clone().into()))
        };
        let crossed: Vec<&StableName> = table
            .iter()
            .filter_map(|(name, _)| match &name.path[..] {
                [RoleSeg::RimCrossing { hollow, .. }] => Some(hollow.name()),
                _ => None,
            })
            .collect();
        if groove {
            let set = |names: &[StableName]| {
                let mut names = names.to_vec();
                names.sort();
                fixture::minted(EntityKind::Edge, shell, RoleSeg::Merged(names))
            };
            let slid: Vec<&StableName> = crossed
                .iter()
                .copied()
                .filter(|name| matches!(name.path[0], RoleSeg::Merged(_)))
                .collect();
            let [slid] = slid[..] else {
                panic!("one crossing is on the arc that two are: {crossed:?}")
            };
            let RoleSeg::Merged(of) = &slid.path[0] else {
                unreachable!("read above")
            };
            assert_eq!(of.len(), 2, "{of:?}");
            assert!(of.iter().all(|of| arcs.contains(of)), "{of:?}, {arcs:?}");
            let twins: Vec<StableName> = of.iter().map(twin).collect();
            let of_run = |name: &StableName| {
                let whole = set(&twins);
                name.path.first() == whole.path.first()
            };
            let pieces = table.iter().filter(|(name, _)| of_run(name)).count();
            assert_eq!(pieces, 2, "the crossing cuts the one in two");
            for twin in &twins {
                assert!(table.lookup(twin).is_none(), "no edge is one arc's alone");
            }
        } else {
            let [arc] = &arcs[..] else {
                panic!("one arc, and not {arcs:?}")
            };
            assert_eq!(
                crossed,
                [arc, arc],
                "each is on a piece of the one arc's twin"
            );
            let whole = twin(arc);
            assert!(table.lookup(&whole).is_none(), "the twin is in pieces");
            let of_twin = |name: &StableName| name.path.first() == whole.path.first();
            let pieces = table.iter().filter(|(name, _)| of_twin(name)).count();
            assert_eq!(pieces, 4, "cut by the seam once and the bar twice");
        }
        let tol = Tol::witness();
        assert_eq!(topo::validate_geometric(&body, tol), Ok(()), "{what}");
        let closed = topo::test_support::finished(what, body, tol);
        let mesh = mesh::tessellate(&closed, 1e-4, tol).expect("it meshes");
        assert_eq!(mesh::validate::check_mesh(&mesh), Ok(()), "{what}");
    }
}
