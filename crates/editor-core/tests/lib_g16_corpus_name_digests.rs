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
use crate::fixture::digest::names_digest;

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
/// with no arena key, mint id or geometry
/// ([`fixture::digest::names_digest`]), so a renumbered arena, a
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
const PINNED: &[(&str, u64)] = &[
    ("die", 0x2290dbc386fe3d98),
    ("corner_table", 0x897107d560257cde),
    ("heat_sink", 0x6d6291f2efe63241),
    ("crossing_slots", 0x0e4ce790c11dcfa6),
    ("nested_islands_105", 0x86607e8620dbf240),
    ("nested_islands_106_depth1", 0x02caefa2df3fcfa6),
    ("nested_islands_106_depth2", 0xb7f54738ac4fc41e),
    // Main's, unjudged: `work/green/main-red-declared-tangencys-name-table-moved-on-12-06.md`.
    ("declared_tangency", 0x43499a328a8783de),
    ("kitchen_sink", 0x40f81b759a6f240d),
    ("cut_cylinder", 0x1a3685fe64ea9e97),
    ("measured_web", 0x3d78f1831d3fe914),
    ("boss_union", 0x7747210903a4969f),
    ("die_fillet", 0x04d8c79227c9122f),
    ("die_chamfer", 0x04d8c79227c9122f),
    ("die_pips", 0xca4dbc52738ff613),
    ("heat_sink_fins", 0x25c8e048a5e3b102),
    ("die_tool", 0x8c4423fe64ac23f4),
    ("face_sketch", 0x4ba0e2844eb5cda1),
    ("part_select", 0x3aad755f00d32fd7),
    ("symmetric_plate", 0x93b3377e60ab0be2),
    ("loft_prism", 0xdfef733e459f0bba),
    ("die_composed", 0x9136baabdaba0cde),
    ("die_composed_tour", 0xd1fd408dffb863ca),
    ("plate_param", 0xbbb56edd4f759c2b),
    ("kiss_carry", 0xf43251b20f425d1c),
    ("tube_ring", 0xb33f785634fb18d3),
    ("tube_arc", 0x5e5eabe61e58dc59),
    ("hollow_tube_elbow", 0x7b2c39f3d46457d5),
    ("hollow_tube_ring", 0xc8b8154003bbf363),
    ("reshaped_rod", 0x97e5b29f0bf8285e),
    ("pin_in_bore", 0x63b27086ec7f56f2),
    ("axis_projection", 0xa922cba15a60e195),
    ("blocks_on_one_floor", 0xe193f87c191db888),
    ("revolves_on_one_axis", 0x7fbf27ac5251bb9c),
    ("path_sweeps", 0x9a18c479bb861058),
];

#[test]
fn every_corpus_documents_name_tables_are_golden() {
    let got: Vec<(String, u64)> = corpus::documents()
        .iter()
        .map(|d| {
            let ev = corpus::eval::<f64>(&d.doc);
            (d.name.to_owned(), names_digest(&ev))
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
