//! **Every corpus placement places its body by the same bits** — the
//! value channel of each `Node::Place` in the registry, pinned per node.
//!
//! The digest is the fixture's value channel (`placed_body_digest`):
//! the placed bodies' arena counts and every stored point where the
//! copy stands, composed into its space through `in_space` (a copy is
//! its source's body under its frame), so a motion that moved one bit
//! of one coordinate moves the word. A golden in the
//! ordinary sense: when one moves, the question is whether the new
//! motion is right, never how to restore the old number.

use crate::corpus;
use crate::fixture::value_channel::placed_body_digest;
use corpus::{eval, failures};
use editor_core::Node;

/// `(document, node's mint ordinal, digest)` for every placement the
/// registry holds, in registry then document order, the same at the
/// default, `1e-6` and `1e-12` ε rows. The digest feeds the node id, so
/// a re-minted id moves the word with no geometry moving; so does a
/// point landing in another arena slot.
///
/// A copy is its source's body under its frame, so each word digests
/// the copy composed into its space through `in_space`, and moves with
/// any bit of any coordinate a motion, a rebuilt source or a re-minted
/// id moves; a row is added with every placement the registry gains.
/// The PR that moves a row says which copies moved, by how many points
/// and why.
///
/// Every row whose node an extrude precedes was re-cut when an extrude
/// came to hold its far end's two slides, two more minted constants: no
/// copy moved. With the node's id left out of the word, all 132 words
/// are what they were.
///
/// The eight documents that hold a revolve moved with them: main had come
/// to store the line a revolve turns about as a variable, one more id.
/// What this row reads without the ids did not move by that either.
// Main's for the eighteen documents that moved apart from `path_sweeps`,
// unjudged: `work/green/main-red-eighteen-corpus-documents-placed-bits-and-persisted-text-moved-after-8d4547cd.md`.
const PINNED: &[(&str, u32, u64)] = &[
    ("die", 175, 0x42f1789c67d6d64e),
    ("die", 212, 0x769048bf88f61bc4),
    ("die", 249, 0x2463d99fb56e99ae),
    ("die", 286, 0x4d51b2c9d6c74837),
    ("die", 323, 0x7b3ab64a43494516),
    ("die", 360, 0x26bb531203bb217e),
    ("die", 411, 0xd4cf346b146574bc),
    ("die", 462, 0x87fd641efab0b078),
    ("die", 506, 0x2683e26ff1ae7771),
    ("die", 550, 0xd243cdad53169aa2),
    ("die", 594, 0x5159502914ddb690),
    ("die", 638, 0xb4d207aa4f42c794),
    ("die", 682, 0x611d9d56b8dfb4e7),
    ("die", 733, 0x0d39cd8a1ac1123c),
    ("die", 784, 0x9b68127a7719310d),
    ("die", 835, 0x527dca1c773ee65e),
    ("die", 872, 0x5bc935bc961b87c9),
    ("die", 909, 0x60f0d480d100c075),
    ("die", 946, 0xf5008317945af5bd),
    ("die", 983, 0xed713ed71bc23c7f),
    ("die", 1027, 0xb309bf7630cc61a8),
    ("die", 1039, 0xb15401eb6ff0f6e4),
    ("corner_table", 55, 0xc48b9bcaaeb38eee),
    ("corner_table", 96, 0x16544d7f47e8503d),
    ("corner_table", 137, 0x02b498303013f0c0),
    ("corner_table", 178, 0x8b0a367eb059a916),
    ("corner_table", 193, 0x5c83b0702e7948d5),
    ("heat_sink", 53, 0x6d30f2a08808ec5a),
    ("heat_sink", 70, 0xe53447e32e9c1ba7),
    ("heat_sink", 85, 0x5537e48225d2063b),
    ("crossing_slots", 55, 0x866c805d2b5a61aa),
    ("crossing_slots", 96, 0x4d1b4793953db4b2),
    ("crossing_slots", 111, 0x54d74c58489d4f71),
    ("nested_islands_105", 76, 0xcc9556dfbb94c462),
    ("nested_islands_105", 96, 0x267fbb05d39905c6),
    ("nested_islands_105", 137, 0xb247859dd07d9662),
    ("nested_islands_105", 152, 0x5801fcc8b66397b6),
    ("nested_islands_106_depth1", 76, 0xcc9556dfbb94c462),
    ("nested_islands_106_depth1", 96, 0x267fbb05d39905c6),
    ("nested_islands_106_depth1", 137, 0x8b0b47b1a526432a),
    ("nested_islands_106_depth1", 152, 0xfcb4fd50e6133fae),
    ("nested_islands_106_depth2", 76, 0xcc9556dfbb94c462),
    ("nested_islands_106_depth2", 96, 0x267fbb05d39905c6),
    ("nested_islands_106_depth2", 137, 0xb247859dd07d9662),
    ("nested_islands_106_depth2", 178, 0xf1938b72d5a6c8ee),
    ("nested_islands_106_depth2", 193, 0x5b9204c829d3efdf),
    ("declared_tangency", 71, 0x49f0a8ed2130b8d1),
    ("declared_tangency", 86, 0xb31a4cff6158fbb7),
    ("kitchen_sink", 69, 0x0d7e88cad16ed3e4),
    ("kitchen_sink", 94, 0xb902f8d182ac7134),
    ("kitchen_sink", 109, 0xff1b2fc61a53a2bd),
    ("kitchen_sink", 132, 0xeff8d6c74e6e8e68),
    ("kitchen_sink", 178, 0xceb3ea78fea19e46),
    ("kitchen_sink", 193, 0x5054240706fe444b),
    ("kitchen_sink", 210, 0x895aa4291da1c295),
    ("kitchen_sink", 227, 0x715d90ef1248b6ed),
    ("kitchen_sink", 244, 0x7ca5a834d5227f25),
    ("cut_cylinder", 48, 0x76250a97869a51ed),
    ("cut_cylinder", 63, 0xeeafa9a7f2ed863d),
    ("measured_web", 53, 0x2292d37c305cd22c),
    ("measured_web", 73, 0xcf6a1876af24145f),
    ("boss_union", 47, 0xec02d5a6d642c4b3),
    ("boss_union", 62, 0xde7c189335b63f84),
    ("die_fillet", 33, 0x5047eabc1f066c0c),
    ("die_chamfer", 33, 0x05818aa10b59ba28),
    ("die_pips", 84, 0xda8623436803bd41),
    ("die_pips", 98, 0x19cada39d419d787),
    ("heat_sink_fins", 32, 0xc893264e2e9de775),
    ("heat_sink_fins", 49, 0x2e262f33e386c043),
    ("die_tool", 56, 0x63965af19b71687b),
    ("die_tool", 68, 0xbcc76bc300206e62),
    ("die_tool", 83, 0x4186d8dd3401ef04),
    ("die_tool", 98, 0x5eddea23153f4745),
    ("die_tool", 113, 0x13d9da75be502769),
    ("die_tool", 128, 0xfde714f05f53ce6d),
    ("die_tool", 143, 0x2c7e65951874227f),
    ("die_tool", 162, 0xa74549cb24be12d0),
    ("face_sketch", 50, 0x56ea229a05bd1ed1),
    ("face_sketch", 78, 0xf627bc6b522febcb),
    ("part_select", 44, 0x0bde37764dd8585f),
    ("part_select", 59, 0x9fe5da55ddab8780),
    ("part_select", 75, 0xc1a4c5ae0f8b9e74),
    ("symmetric_plate", 41, 0xe26c602c15ec65bd),
    ("loft_prism", 62, 0xa7380ec1516edd23),
    ("die_composed", 84, 0xda8623436803bd41),
    ("die_composed", 102, 0x0ec04b5037972948),
    ("die_composed_tour", 102, 0x07236c4bf7fdebcc),
    ("die_composed_tour", 178, 0xbb4d8298886236bf),
    ("die_composed_tour", 254, 0x5fa66678ed15c3c6),
    ("die_composed_tour", 330, 0x20a7f0f4f8eb5aae),
    ("die_composed_tour", 406, 0x076def3d2d0ebcc5),
    ("die_composed_tour", 482, 0x32a465b246ae155c),
    ("die_composed_tour", 558, 0xe03c17a716a0e5d4),
    ("die_composed_tour", 634, 0x81372d2b98c499bf),
    ("die_composed_tour", 710, 0xc4135cab9e2bfea4),
    ("die_composed_tour", 786, 0x293a3aaac6524c41),
    ("die_composed_tour", 862, 0x9dfe8293647af56d),
    ("die_composed_tour", 938, 0x2de08255506c29af),
    ("die_composed_tour", 1014, 0x038035ceab7dcb39),
    ("die_composed_tour", 1090, 0x9f3c7bc26d91363b),
    ("die_composed_tour", 1166, 0xd93dfe3d65d2d295),
    ("die_composed_tour", 1242, 0x5d9dfbf42f7d8704),
    ("die_composed_tour", 1318, 0x5661f5e7d70a371b),
    ("die_composed_tour", 1394, 0x3307e059b83452b8),
    ("die_composed_tour", 1470, 0xe5101f7bf97eb7b0),
    ("die_composed_tour", 1546, 0xfe603162057b787a),
    ("die_composed_tour", 1622, 0xe7707d155dd291e1),
    ("die_composed_tour", 1646, 0x70633d1adc704efe),
    ("plate_param", 62, 0xf7543133d2d8e4ec),
    ("plate_param", 77, 0x8efeb93b232cfa59),
    ("kiss_carry", 55, 0x62fdb2e919f316a9),
    ("kiss_carry", 96, 0xa8700abe36433685),
    ("kiss_carry", 111, 0xc852ace4cd3d663a),
    ("tube_ring", 13, 0xe368bae2d2d3a790),
    ("tube_arc", 15, 0x9eafa4ac86440422),
    ("hollow_tube_elbow", 16, 0x8816821ca6acd21b),
    // Re-cut: PR 9413 mints a full revolve's copied vertices on their originals' points, so the same points, bit for bit, land in another arena order.
    ("hollow_tube_ring", 14, 0x9968a61c2c469842),
    ("reshaped_rod", 58, 0xe97b9b0cd4ee397c),
    ("pin_in_bore", 60, 0x286646566f49c89b),
    ("pin_in_bore", 75, 0xb70d3b0aca9e2c88),
    ("pin_in_bore", 153, 0x1cdb113c2f253ecb),
    ("pin_in_bore", 170, 0x6ec3f86125e28df3),
    ("axis_projection", 40, 0x5db1815c97f7144b),
    // Re-cut: PR 9413 mints a full revolve's copied vertices on their originals' points, so the same points, bit for bit, land in another arena order.
    ("axis_projection", 54, 0xb5dda3dfcdb842a9),
    ("blocks_on_one_floor", 50, 0x94be8dd05ab7c630),
    ("blocks_on_one_floor", 97, 0x084ee35b29af18a8),
    ("blocks_on_one_floor", 125, 0x3eb3eee8f28e0b2c),
    ("blocks_on_one_floor", 140, 0xda25aee0115a671d),
    ("revolves_on_one_axis", 54, 0xa5cc9192fd528032),
    // Re-cut: PR 9413 mints a full revolve's copied vertices on their originals' points, so the same points, bit for bit, land in another arena order.
    ("revolves_on_one_axis", 71, 0x01179c70eca4cdf5),
    ("path_sweeps", 82, 0x5118eb981f1cde34),
    ("path_sweeps", 97, 0xa735970d1285ec7c),
];

#[test]
fn every_corpus_placement_places_its_body_by_the_pinned_bits() {
    let mut got: Vec<(&'static str, u32, u64)> = Vec::new();
    for doc in corpus::documents() {
        let placements: Vec<_> = doc
            .doc
            .ids()
            .iter()
            .copied()
            .filter(|id| matches!(doc.doc.node(*id), Some(Node::Place { .. })))
            .collect();
        if placements.is_empty() {
            continue;
        }
        let ev = eval::<f64>(&doc.doc);
        let bad = failures(&ev);
        assert!(bad.is_empty(), "{} failed to evaluate: {bad:?}", doc.name);
        for id in ev
            .order
            .iter()
            .copied()
            .filter(|id| placements.contains(id))
        {
            let digest = placed_body_digest(&ev, id);
            assert!(
                digest.is_some(),
                "{} node {id}: a placement's value is a body or a family",
                doc.name
            );
            let (word, fed) = digest.unwrap_or_default();
            assert!(fed > 0, "{} node {}: nothing was digested", doc.name, id);
            got.push((doc.name, id.0.ordinal(), word));
        }
    }
    for (name, id, word) in &got {
        println!("    (\"{name}\", {id}, {word:#018x}),");
    }
    assert_eq!(
        got.as_slice(),
        PINNED,
        "a corpus placement's placed body moved"
    );
}
