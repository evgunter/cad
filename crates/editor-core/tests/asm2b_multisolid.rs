//! ASM-2B acceptance — multi-solid referenced products.
//!
//! ASM-2A shipped instantiation with one deliberate restriction: a
//! referenced document whose product held N ≠ 1 solids refused. This
//! suite is the lifted door: a part is its product, however many solids
//! that product holds, and the instantiate path takes all N through
//! `transform_rigid` + the keyed graft as ONE unit.
//!
//! The kernel half (`fixture::resolver`'s store, the substrate
//! ASM-2A's D-3 promises); the
//! workspace/two-process half lives in `pncad`'s own suite.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::{
    DocEdit, DocRef, DocumentId, EntityKind, EvalOptions, Evaluation, Frame, Node, ProfileDoc,
    RecipeNodeId, RoleSeg, StableName, content_pin, load, product, save,
};
use fixture::resolver::{PartStore, with_resolver};
use fixture::{insert, len, on_frame, run, square, step};
use geom_core::Tol;

// ---- Evaluation through the shared part store ----

/// A one-solid part: a unit square extruded 1 tall, centered at `cx`,
/// placed in its world.
fn part(label: &str, cx: f64) -> ProfileDoc {
    let doc = ProfileDoc::empty(DocumentId::derive(label), Tol::witness());
    let (doc, profile) = on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(cx, 0.0, 0.5)],
    );
    let (doc, body) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    fixture::place(doc, body).0
}

/// An assembly instantiating `refs` in order, each pinned to the world,
/// the i-th displaced `spacing * i` along +x so the solids stay
/// disjoint. `store` holds the parts.
fn assembly(
    label: &str,
    refs: &[DocRef],
    spacing: f64,
    store: &PartStore,
) -> (ProfileDoc, Vec<RecipeNodeId>) {
    let o = with_resolver(store.clone());
    let mut doc = ProfileDoc::empty(DocumentId::derive(label), Tol::witness());
    let mut ids = Vec::new();
    for (i, r) in refs.iter().enumerate() {
        #[allow(clippy::cast_precision_loss)]
        let dx = spacing * i as f64;
        let (next, id) = insert(doc, fixture::mated_instance(*r));
        doc = fixture::pin(next, id, &Frame::translation([dx, 0.0, 0.0]), &o);
        ids.push(id);
    }
    (fixture::assemble_world_copies(doc), ids)
}

/// `placement`'s bundle replaced by one world mate at `translation`.
fn repinned(
    doc: ProfileDoc,
    placement: RecipeNodeId,
    translation: [f64; 3],
    o: &EvalOptions,
) -> ProfileDoc {
    let doc = fixture::stand_again(doc, placement);
    fixture::pin(doc, placement, &Frame::translation(translation), o)
}

fn volume(body: &topo::Body<f64>) -> f64 {
    topo::test_support::pinned_volume(
        "mass properties",
        &topo::test_support::finished("the measured body", topo::Body::clone(body), Tol::witness()),
        Tol::witness(),
    )
    .volume
}

/// Every x of a body's vertices in ascending total order — the
/// rigid-motion probe: a translation along +x preserves that order, so
/// comparing the two sorted lists pairs each vertex with its own moved
/// self, and every difference must be the translation exactly.
fn xs(body: &topo::Body<f64>) -> Vec<f64> {
    let mut v: Vec<f64> = body.vertex_points().map(|(_, p)| p).map(|p| p.x).collect();
    v.sort_by(f64::total_cmp);
    v
}

fn names_of(ev: &Evaluation<f64>, node: RecipeNodeId) -> Vec<StableName> {
    ev.table_at(node)
        .expect("the node evaluated")
        .iter()
        .map(|(n, _)| n.clone())
        .collect()
}

// ---- Row 2: the doubly-nested sub-assembly ----

/// The 2B fixture family: part P (one solid), sub-assembly B (two
/// instances of P), assembly A (two instances of B). A's product holds
/// FOUR solids, and every name in it is P's own, carried through both
/// instances as B's product keys it.
fn nested_fixture() -> (PartStore, ProfileDoc, ProfileDoc, DocRef, Vec<RecipeNodeId>) {
    let mut store = PartStore::default();
    let p = store.insert(part("asm2b-p", 0.0), Tol::witness());
    let (b_doc, _) = assembly("asm2b-b", &[p, p], 3.0, &store);
    let b_doc = crate::fixture::assemble_world_copies(b_doc);
    let b = store.insert(b_doc.clone(), Tol::witness());
    let (a_doc, a_ids) = assembly("asm2b-a", &[b, b], 100.0, &store);
    (store, a_doc, b_doc, b, a_ids)
}

/// Row 2 (kernel half) — a sub-assembly instantiates: A's product is
/// four solids, its volume bit-exactly 4× the part's, and two
/// evaluations of the same recipe agree bit for bit (D9).
#[test]
fn row2_a_sub_assembly_instantiates_into_four_solids() {
    let (store, a_doc, _, _, a_ids) = nested_fixture();
    let opts = with_resolver(store);

    let ev = run(&a_doc, &opts);
    let body = product(&a_doc, &ev, Tol::witness()).expect("the product gathers");
    assert_eq!(body.solids().count(), 4, "two sub-assemblies of two parts");

    let p_doc = part("asm2b-p", 0.0);
    let p_ev = run(&p_doc, &EvalOptions::default());
    let p_body = product(&p_doc, &p_ev, Tol::witness()).expect("the part's product");
    assert_eq!(
        volume(&body).to_bits(),
        (4.0 * volume(&p_body)).to_bits(),
        "four copies, bit-exactly"
    );

    // The instance value itself is the multi-solid body — the lift's
    // whole content: one rigid map over N solids, not N maps.
    let solids_of = |node: RecipeNodeId| match ev.value(node).map(|v| &v.payload) {
        Some(editor_core::ValuePayload::Body(b)) => b.body().solids().count(),
        other => panic!("an instance's value is its copies, got {other:?}"),
    };
    assert_eq!(solids_of(a_ids[0]), 2, "each instance carries both solids");
    assert_eq!(solids_of(a_ids[1]), 2);

    // The sub-assembly evaluates ONCE for both instances, and the part
    // once inside it: the memo crosses the second seam too.
    assert_eq!(ev.part_evaluations, 2, "one B evaluation, one P inside it");

    let ev2 = run(&a_doc, &opts);
    let body2 = product(&a_doc, &ev2, Tol::witness()).expect("the product gathers again");
    assert_eq!(
        volume(&body).to_bits(),
        volume(&body2).to_bits(),
        "two evaluations agree bit for bit (D9)"
    );
    assert_eq!(
        xs(&body).iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
        xs(&body2).iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
        "and the positions with them"
    );
}

// ---- Row 3: names across all N solids, doubly wrapped ----

/// Row 3 — every name of a doubly-nested instance is the sub-assembly's
/// product's under the instance's mark: P's own name under its instance's
/// mark in B, keyed by the read B assembled it through, beside the
/// instance's own body row; the four copies' name sets are pairwise
/// disjoint; and each name resolves to its own copy (the cross-wiring
/// probe).
#[test]
fn row3_doubly_wrapped_names_are_distinct_and_resolve_to_their_own_copy() {
    let (store, a_doc, _, _, a_ids) = nested_fixture();
    let opts = with_resolver(store);
    let ev = run(&a_doc, &opts);

    let a = names_of(&ev, a_ids[0]);
    let b = names_of(&ev, a_ids[1]);
    assert!(!a.is_empty(), "an instance has names at all");
    assert_eq!(a.len(), b.len(), "the two instances name the same entities");
    // Under its instance's mark, each holds the sub-assembly's product
    // names, beside its own body row.
    let under = |at: RecipeNodeId, name: &StableName| -> StableName {
        crate::fixture::in_the_part(at, name)
            .unwrap_or_else(|| panic!("a mark over the part's name: {name:?}"))
            .clone()
    };
    let entities =
        |at: RecipeNodeId, names: &[StableName]| -> std::collections::BTreeSet<StableName> {
            names
                .iter()
                .filter(|n| n.kind != EntityKind::Body)
                .map(|name| under(at, name))
                .collect()
        };
    assert_eq!(
        entities(a_ids[0], &a),
        entities(a_ids[1], &b),
        "the two instances copied one table"
    );
    assert!(
        a.iter().all(|name| !b.contains(name)),
        "no name is both copies'"
    );

    // Shape: the body name is the instance's own output; every other
    // name is the sub-assembly's product's, which keys each of its two
    // pieces by the read it assembled.
    let mut inner_reads = std::collections::BTreeSet::new();
    for (names, node) in [(&a, a_ids[0]), (&b, a_ids[1])] {
        for name in names {
            assert_eq!(name.node, node, "the instance's own: {name:?}");
            if matches!(name.path[..], [RoleSeg::OutputBody]) {
                assert_eq!(name.kind, EntityKind::Body);
                continue;
            }
            let inner = under(node, name);
            let [RoleSeg::From { read, of }] = &inner.path[..] else {
                panic!("keyed by the piece it came from: {inner:?}");
            };
            assert_eq!(of.kind, name.kind, "the key preserves the kind");
            assert!(
                of.copied().is_some(),
                "marked by the sub-assembly's instance: {of:?}"
            );
            inner_reads.insert(*read);
        }
    }
    assert_eq!(
        inner_reads.len(),
        2,
        "the two solids come from the sub-assembly's two placements"
    );

    // Cross-wiring probe: one part-local vertex name, under each of the
    // sub-assembly's two instances and each of the assembly's, lands in
    // FOUR distinct positions — one per copy.
    let part_local = |name: &StableName| -> StableName {
        let inner = under(a_ids[0], name);
        let [RoleSeg::From { of, .. }] = &inner.path[..] else {
            panic!("keyed: {inner:?}");
        };
        crate::fixture::unmarked(of).clone()
    };
    let vertex = a
        .iter()
        .find(|n| n.kind == EntityKind::Vertex)
        .expect("a vertex name");
    let core = part_local(vertex);
    let inners: Vec<StableName> = a
        .iter()
        .filter(|n| n.kind == EntityKind::Vertex && part_local(n) == core)
        .cloned()
        .collect();
    assert_eq!(inners.len(), 2, "one key per piece: {inners:?}");
    let mut seen = std::collections::BTreeSet::new();
    for outer in &a_ids {
        for inner in &inners {
            let p = editor_core::vertex_position(
                &ev,
                *outer,
                &crate::fixture::marked(*outer, under(a_ids[0], inner)),
            )
            .expect("resolves");
            assert!(seen.insert(p.x.to_bits()), "each copy has its own position");
        }
    }
    assert_eq!(seen.len(), 4, "four copies, four distinct positions");
}

/// Row 3 (persistence half) — a doubly-wrapped name survives the wire
/// verbatim as an appearance key.
#[test]
fn row3_doubly_wrapped_names_round_trip_persistence() {
    let (store, a_doc, _, _, a_ids) = nested_fixture();
    let opts = with_resolver(store);
    let ev = run(&a_doc, &opts);
    let name = names_of(&ev, a_ids[0])
        .into_iter()
        .find(|n| n.kind == EntityKind::Face)
        .expect("a face name");

    let read = a_doc.read_of_node(a_ids[0]).expect("the instance's copy");
    let (doc, _) = step(
        a_doc,
        DocEdit::SetAppearance {
            body: read,
            name: name.clone(),
            attr: editor_core::appearance::Attr::Color(editor_core::appearance::Rgba8 {
                r: 9,
                g: 8,
                b: 7,
                a: 255,
            }),
        },
    );
    let text = save(&doc, Tol::witness()).expect("saves");
    let loaded = load(&text, Tol::witness()).expect("loads");
    assert!(
        loaded.appearance().keys().any(|k| k.name == name),
        "a doubly-wrapped name survives the wire verbatim"
    );
    assert!(loaded.bit_eq(&doc), "the whole document round-trips");
}

// ---- Row 4: placements over a multi-solid instance ----

/// Row 4 — pinning a multi-solid instance to the world at another pose
/// moves ALL of its solids rigidly (every vertex x by exactly the translation, volume
/// unchanged bit for bit), and the document's content pin moves with
/// the edit.
#[test]
fn row4_a_placement_moves_every_solid_of_a_multi_solid_instance() {
    let mut store = PartStore::default();
    let p = store.insert(part("asm2b-r4-p", 0.0), Tol::witness());
    let (b_doc, _) = assembly("asm2b-r4-b", &[p, p], 3.0, &store);
    let b_doc = crate::fixture::assemble_world_copies(b_doc);
    let b = store.insert(b_doc, Tol::witness());
    let (doc, ids) = assembly("asm2b-r4-a", &[b], 0.0, &store);
    let opts = with_resolver(store);

    let before = run(&doc, &opts);
    let body0 = crate::fixture::product_in_world(&doc, &before, Tol::witness()).expect("gathers");
    let pin0 = content_pin(&doc, Tol::witness()).expect("pins");

    let moved = repinned(doc, ids[0], [7.0, 0.0, 0.0], &opts);
    assert_ne!(
        content_pin(&moved, Tol::witness()).expect("pins"),
        pin0,
        "the pin moves"
    );

    let after = run(&moved, &opts);
    let body1 = crate::fixture::product_in_world(&moved, &after, Tol::witness()).expect("gathers");
    assert_eq!(body1.solids().count(), 2, "both solids came along");
    assert_eq!(
        volume(&body0).to_bits(),
        volume(&body1).to_bits(),
        "a rigid motion changes no volume"
    );
    let (x0, x1) = (xs(&body0), xs(&body1));
    assert_eq!(x0.len(), x1.len(), "same vertices, moved");
    for (a, b) in x0.iter().zip(x1.iter()) {
        assert_eq!((b - a).to_bits(), 7.0_f64.to_bits(), "moved by exactly 7");
    }
}

// ---- Row 5: the single-solid path is bit-identical ----

/// FNV-1a 64 over an evaluation's name tables in node order, arena
/// keys included — the replay-identity digest (M4 PR 3's shape).
///
/// The assembly's own node ids are read as their positions in its
/// evaluation order: an instance's id is minted from its insert, which
/// states the part's content pin, and the pin covers the part's
/// recorded ε, so the id itself moves with CI's ε row.
fn digest(ev: &Evaluation<f64>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |s: &str| {
        for byte in s.bytes() {
            h ^= u64::from(byte);
            h = h.wrapping_mul(0x1000_0000_01b3);
        }
    };
    let at_position = |text: String| {
        ev.order.iter().enumerate().fold(text, |text, (at, id)| {
            text.replace(&format!("{id:?}"), &format!("RecipeNodeId(@{at})"))
        })
    };
    for (at, id) in ev.order.iter().enumerate() {
        feed(&format!("#{at}"));
        for t in crate::fixture::tables(ev, *id) {
            for (n, e) in t.iter() {
                feed(&at_position(format!("{n:?}={e:?};")));
            }
        }
    }
    h
}

/// The pinned single-solid assembly digests, CAPTURED ON MAIN BEFORE
/// this unit's lift and unchanged by it. The invariant: lifting the
/// multi-solid refusal is a widening — the single-solid path takes the
/// same code, allocates the same arena keys, and yields the same
/// product bits (D9, D-3's bit-identity row). A drift here is a
/// regression in the shipped path, never a re-pin.
///
/// Both quantities are ε-INVARIANT, which is what makes them pinnable
/// under CI's eps sweep. The saved BYTES are not: an assembly's text
/// embeds its references' content pins, a part's pin covers that
/// document's own recorded ε, and CI's eps rows sweep the ambient ε by
/// design — so the bytes legitimately move per run. Persistence is
/// pinned byte-wise where it is ε-free (`pncad`'s `plate_param`
/// fixture) and observed here as a round-trip.
///
/// The digest feeds node ids and `StableName`s, so it moves whenever
/// the mint gives the part's nodes or steps other ids; the VOLUME bits
/// and the solid count beside it are id-free, which is the half of this
/// row that is about geometry.
/// INTENT-LITERALS PR C moved it — a node's id is minted from slots
/// holding variable ids — and only it. INTENT stage 2 C moved it again
/// (the world placements are nodes of their own, and a part's names
/// reach an instance under its placement's copy) with the volume bits
/// and the solid count held. INTENT stage 3 B moved it once more — an
/// instance is its own placement, so a part's names reach it with no
/// copy wrapper of the assembly's, and the world is scheduled nowhere,
/// so every node's position in the order is one earlier — again
/// holding both. INTENT stage 3 C moved both: each instance is pinned
/// by a mate whose frame is read off its own edge and vertex, so its
/// bundle's selections are names of the evaluation, and the second
/// copy's pose at x = 5 is re-composed from the world read's lengths
/// and angles, which rounds — the volume lands one ulp above 2.
/// INTENT stage 3 D moved the digest alone: the part's extrude has no
/// side and its profile no frame, and its copy stands by `mate::stand`'s
/// plane mate where C's world pin held it, so their mint preimages, and every id and
/// name drawn after them, moved; the volume bits and the solid count
/// held.
///
/// FLUX's spiric-budget unit moved the volume back to exactly 2, the
/// digest held: each face is read about a vertex of its own shell
/// rather than the world origin, so the second copy's faces at x = 5
/// carry no lever of 5 m into the sum. Measured merging main at
/// `be82e5ad6b` into D, the two moves add: D's digest, main's volume.
///
/// D′1 moved the digest alone: each construction defines its space
/// beside its body, so every id and name drawn after one moved; the
/// volume bits and the solid count held.
///
/// D′2 moved the digest alone: each instance is pinned by values on the
/// world's axes rather than a mate read off its geometry, so its
/// bundle's constraints, and every id and name drawn after them, moved;
/// the volume bits and the solid count held.
///
/// D′3 moved the digest alone: an instance's copy carries its part's
/// names verbatim, with no layer naming the instance, and the document's product
/// is a `⊔` of its two copies, a node the ids after it count; the
/// volume bits and the solid count held.
///
/// The digest is pinned per ε: a document's tolerance is part of what
/// its ids are minted from, so each eps row mints its own (the
/// msolve14 posture), and every row's volume bits are the same.
// Re-measured when a placement came to read its body through a source
// it mints (VARIABLES VR4): one more minted variable per placement moves
// every id the digest feeds; the volume did not move.
const SINGLE_SOLID_NAMES_DIGEST: [(&str, u64); 3] = [
    ("1e-9", 17_883_205_110_766_293_039),
    ("1e-6", 9_077_399_503_172_850_497),
    ("least", 17_228_918_796_442_647_451),
];
const SINGLE_SOLID_VOLUME_BITS: u64 = 4_611_686_018_427_387_904; // 2.0

#[test]
fn row5_the_single_solid_path_is_bit_identical_across_the_lift() {
    let mut store = PartStore::default();
    let p = store.insert(part("asm2b-r5-p", 0.0), Tol::witness());
    let (doc, _) = assembly("asm2b-r5-a", &[p, p], 5.0, &store);
    let opts = with_resolver(store);

    let ev = run(&doc, &opts);
    let body = product(&doc, &ev, Tol::witness()).expect("gathers");
    let text = save(&doc, Tol::witness()).expect("saves");
    let loaded = load(&text, Tol::witness()).expect("loads");
    assert!(loaded.bit_eq(&doc), "the assembly round-trips");

    let eps = Tol::witness().eps();
    let (_, names) = SINGLE_SOLID_NAMES_DIGEST
        .into_iter()
        .find(|(e, _)| *e == test_utils::eps_row(eps))
        .unwrap_or_else(|| panic!("no digest was measured at ε = {eps:e}"));
    assert_eq!(
        (digest(&ev), volume(&body).to_bits(), body.solids().count()),
        (names, SINGLE_SOLID_VOLUME_BITS, 2),
        "the single-solid path is bit-identical across the lift"
    );
}

// ---- The at-rest gate over instances: what it does and does not see ----

/// A PRE-EXISTING gap, probed here so the lift is not blamed for it:
/// two instances placed so their solids INTERPENETRATE gather into a
/// product without complaint — `topo::validate_geometric` does not do
/// solid-solid interference detection (tier 3 is a per-edge/per-face
/// LOCAL battery; detection is planned as tier-3′ census growth, issue
/// #382), and the gather's module docs state exactly that boundary.
///
/// The row is written both ways on purpose: the SINGLE-solid case is
/// ASM-2A behaviour, untouched by this unit, and the MULTI-solid case
/// is the same code reaching the same decision — the lift widened what
/// may be grafted, not what counts as valid. Should the gate ever learn
/// interference, both assertions flip together, here.
#[test]
fn the_at_rest_gate_does_not_see_instance_interference_single_or_multi() {
    let mut store = PartStore::default();
    let p = store.insert(part("asm2b-ov-p", 0.0), Tol::witness());
    // ASM-2A's shape: two copies of a one-solid part, 0.25 apart.
    let (single, _) = assembly("asm2b-ov-single", &[p, p], 0.25, &store);
    // 2B's shape: two copies of a two-solid sub-assembly, placed so a
    // solid of each lands inside a solid of the other.
    let (b_doc, _) = assembly("asm2b-ov-b", &[p, p], 3.0, &store);
    let b_doc = crate::fixture::assemble_world_copies(b_doc);
    let b = store.insert(b_doc, Tol::witness());
    let (multi, _) = assembly("asm2b-ov-multi", &[b, b], 3.25, &store);
    let opts = with_resolver(store);

    let single_ev = run(&single, &opts);
    let multi_ev = run(&multi, &opts);
    assert_eq!(
        product(&single, &single_ev, Tol::witness())
            .map(|b| b.solids().count())
            .ok(),
        Some(2),
        "ASM-2A's own shape: interference is not caught at rest"
    );
    assert_eq!(
        product(&multi, &multi_ev, Tol::witness())
            .map(|b| b.solids().count())
            .ok(),
        Some(4),
        "and a multi-solid instance reaches exactly the same decision"
    );
}
