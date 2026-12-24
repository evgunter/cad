//! **Per-document NAME-TABLE digests over the whole corpus registry,
//! pinned** — adopted from the LIB-G16 R2 review probe, which printed
//! them for a cross-tree comparison and so expired with it
//! (implementer-discipline §8).
//!
//! What earns it a permanent seat is the hole it fills. Two corpus-wide
//! goldens already exist and neither is this one: `m10_p_fence` pins
//! every body POINT's bits and says nothing about names, and
//! `m4_pr3_names_ci` pins a name digest for the die FIXTURE only. So
//! until now no committed number covered "the registry's name tables",
//! which is exactly the surface an emitter change moves — LIB-G16
//! re-shaped `emit_fillet` onto the shared tie deferral and had to
//! measure that claim by hand, against a checkout of main, because
//! nothing in the tree would have caught it.
//!
//! It is a golden in the ordinary sense: when one of these moves the
//! question is whether the NEW names are right, never how to restore
//! the old number. A document added to or removed from the registry
//! moves its own row and no other, which is what makes a diff here
//! readable.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus;

/// FNV-1a 64 over every node's names by what they say
/// (`fixture::digest::name_shapes`): each name, its node ids spelled by
/// place, with its entry's shape — no arena key, no mint id and no
/// geometry.
fn digest(ev: &editor_core::Evaluation<f64>) -> u64 {
    let mut h = crate::fixture::digest::Fnv::new();
    for (place, id) in ev.order.iter().enumerate() {
        h.feed(format!("@node{place}").as_bytes());
        for row in crate::fixture::digest::name_shapes(ev, *id) {
            h.feed(row.as_bytes());
            h.feed(b";");
        }
    }
    h.finish()
}

/// The pinned digest per registered document, in registry order.
///
/// `die_composed_tour` is the row this file was built to be able to
/// take. The measurement that motivated the gate — "do two documents
/// with the same recipe have the same name table" — had to be made by
/// hand against the demo tour's composed die, because that document
/// lived only in `demos/tour` and no registered document was its
/// equal. LIB-CORPUS-DIE registered it (as committed bytes the tour
/// regenerates — `corpus::die_composed_tour`), so the hand
/// measurement is now this number: forty-two rim arcs and twelve box
/// edges, in one pin.
///
/// The digest reads each name by what it says and its entry's shape,
/// with no arena key, mint id or geometry, so a renumbered arena, a
/// re-minted id or a moved body moves no row; a renamed role, a new
/// name or a new tie does. Which cell a name denotes is the seat
/// digests' (`fixture::digest::digest`), which read it by its geometry.
///
/// `die_composed` and `die_composed_tour` are the only registered
/// documents that carve a CLOSED chain, so they are the only two whose
/// tables carry the rim-phase roles at all (eight band-trim names and
/// 168 respectively, each said in the blend's table and its world copy's; every other row's tables have none). A
/// change to the rim vocabulary therefore moves exactly these two
/// numbers, and a change that moves a third is not about rims.
///
/// That census is not prose to be trusted: it is computed by
/// `blend5_r1_probes::the_recorded_band_trim_counts_are_executable`
/// (and again by `blend5_r2_probes`'s), which walks the same registry
/// and fails if any of the three numbers drifts. Read the claim here,
/// believe it there.
///
/// `die_fillet` and `die_chamfer` differ in their blend's minting node
/// and nothing else, and that is what RECIPE-DOORS D3 says should
/// happen. The two documents are the same three-node recipe with the
/// blend swapped, so D3 having ruled the role vocabulary shared, the
/// blend composes the same `RoleSeg`s off the same upstream names. Its
/// node id is minted from the node itself (N1), so a fillet and a
/// chamfer mint two ids and their names differ in `node` alone; read by
/// place, those are the same names.
/// `emit_blend.rs`'s tie probe asserts the within-one-document case,
/// where the two nodes differ and the names must be disjoint.
///
/// A row moves when its document's names move, and a row is added with every document the registry gains.
/// The PR that moves a row says which documents moved and why.
/// [`every_corpus_documents_name_tables_are_golden`] reads it.
///
/// RE-PINNED when a cap's name came to say its region (`Cap(end,
/// region)`): with the region left out of the names and of the mint's
/// preimage,
/// this gives the value it held before, at every ε row, so nothing else
/// moved.
// Main's for the eight documents that revolve, unjudged:
// `work/green/main-red-eight-corpus-documents-persisted-text-moved-with-a-revolves-axis.md`.
const PINNED: &[(&str, u64)] = &[
    ("die", 0x51e440f2cd8e174b),
    ("corner_table", 0xe26422a5176fdc4a),
    ("heat_sink", 0x2056cdbc42206c17),
    ("crossing_slots", 0x33660de13134d520),
    ("nested_islands_105", 0x7b5c9ca31c91f5ee),
    ("nested_islands_106_depth1", 0xcec081af9ab623a0),
    ("nested_islands_106_depth2", 0xb8087a9890007572),
    // Main's, unjudged: `work/green/main-red-declared-tangencys-name-table-moved-on-12-06.md`.
    ("declared_tangency", 0x251220459b81745e),
    ("kitchen_sink", 0x0b43a2d56e1a5595),
    ("cut_cylinder", 0x13f9808e80a4efad),
    ("measured_web", 0xb81375ef739c3198),
    ("boss_union", 0xfd7445a9635d4823),
    ("die_fillet", 0x322c6553bba27bc7),
    ("die_chamfer", 0x322c6553bba27bc7),
    ("die_pips", 0x24f76a3302753325),
    ("heat_sink_fins", 0x2b7bd0e39f6981b2),
    ("die_tool", 0x8c6e153136eac9f2),
    ("face_sketch", 0x0b69740c0b044f17),
    ("part_select", 0x5349600e268eeec9),
    ("symmetric_plate", 0x14695ba74e785a56),
    ("loft_prism", 0xe839514226fd549a),
    ("die_composed", 0x2eee4a3c706c043c),
    ("die_composed_tour", 0x9cac79edf8c78616),
    ("plate_param", 0xd37d9db893be8ba1),
    ("kiss_carry", 0xc879bab4cdca31e8),
    ("tube_ring", 0xb33f785634fb18d3),
    ("tube_arc", 0x5e5eabe61e58dc59),
    ("hollow_tube_elbow", 0x7b2c39f3d46457d5),
    ("hollow_tube_ring", 0xc8b8154003bbf363),
    ("reshaped_rod", 0xef3e3df1664a7efc),
    ("pin_in_bore", 0x7dc9d7c04b60214b),
    ("axis_projection", 0xfd24fadf9ce850f5),
    ("blocks_on_one_floor", 0xd84e7754fbd1d848),
    ("revolves_on_one_axis", 0x9ab209fbc3ee0b84),
    ("path_sweeps", 0x38d94ecd22d92092),
];

#[test]
fn every_corpus_documents_name_tables_are_golden() {
    let got: Vec<(String, u64)> = corpus::documents()
        .iter()
        .map(|d| {
            let ev = corpus::eval::<f64>(&d.doc);
            (d.name.to_owned(), digest(&ev))
        })
        .collect();
    let want: Vec<(String, u64)> = PINNED.iter().map(|(n, h)| ((*n).to_owned(), *h)).collect();
    let render = |v: &[(String, u64)]| {
        v.iter()
            .map(|(n, h)| format!("    (\"{n}\", 0x{h:016x}),"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(
        got,
        want,
        "the corpus's name tables moved. Decide whether the NEW names \
         are right; if they are, this is the fresh table:\n{}",
        render(&got)
    );
}
