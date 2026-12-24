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
// Main's for the eighteen documents that moved apart from `path_sweeps`,
// unjudged: `work/green/main-red-eighteen-corpus-documents-placed-bits-and-persisted-text-moved-after-8d4547cd.md`.
const PINNED: &[(&str, u32, u64)] = &[
    ("die", 161, 0x77737c331fa6eac1),
    ("die", 198, 0x63591838551f0567),
    ("die", 235, 0x7ef177c1fcb74bce),
    ("die", 272, 0x49af05f4d2b10c75),
    ("die", 309, 0x39284c914e0a8ff2),
    ("die", 346, 0x912ebf281ef24c48),
    ("die", 397, 0xa7b7cb3a3ca0e868),
    ("die", 448, 0x6906c24195418403),
    ("die", 492, 0xfe2f276e4ab23a0c),
    ("die", 536, 0xabe71aac11bac0f4),
    ("die", 580, 0xc01a5635dd896b63),
    ("die", 624, 0xc503e5b4dd8bec89),
    ("die", 668, 0x893291827f75e1ce),
    ("die", 719, 0xfef6c80a049af60e),
    ("die", 770, 0xf0d9b79bd809340a),
    ("die", 821, 0xa52545fa3a6dfdf4),
    ("die", 858, 0x0ae8b5b8d7da17bd),
    ("die", 895, 0x6a0c1411bf56111c),
    ("die", 932, 0x71b51308ae63e46e),
    ("die", 969, 0xf938df65a164d5f6),
    ("die", 1013, 0x7252b30a1c0979e7),
    ("die", 1025, 0xba7fcf5128656f8b),
    ("corner_table", 51, 0x54a3e30522b9337d),
    ("corner_table", 90, 0xcab2e01006771cc3),
    ("corner_table", 129, 0xdb24a45c32f6ab4e),
    ("corner_table", 168, 0x4a6aa87e2f171660),
    ("corner_table", 183, 0xf3580716c08ef219),
    ("heat_sink", 49, 0x663eadb9dd98810a),
    ("heat_sink", 66, 0x11ae9d3b5ff90926),
    ("heat_sink", 81, 0x644b8bd7658ea54d),
    ("crossing_slots", 51, 0x11d3a5e1ad9e8a30),
    ("crossing_slots", 90, 0xa79bf8f3a9cc9a47),
    ("crossing_slots", 105, 0x6cbccfcc7bbca7f1),
    ("nested_islands_105", 70, 0x2b285a7fab59380e),
    ("nested_islands_105", 90, 0x431e67f9f57d04df),
    ("nested_islands_105", 129, 0xabe6dfc96ceb9621),
    ("nested_islands_105", 144, 0xc79763bf4f73dc1d),
    ("nested_islands_106_depth1", 70, 0x2b285a7fab59380e),
    ("nested_islands_106_depth1", 90, 0x431e67f9f57d04df),
    ("nested_islands_106_depth1", 129, 0x6a86ded7a1a27c97),
    ("nested_islands_106_depth1", 144, 0x9f26fe4f5006a3b6),
    ("nested_islands_106_depth2", 70, 0x2b285a7fab59380e),
    ("nested_islands_106_depth2", 90, 0x431e67f9f57d04df),
    ("nested_islands_106_depth2", 129, 0xabe6dfc96ceb9621),
    ("nested_islands_106_depth2", 168, 0x86bd9897f5420117),
    ("nested_islands_106_depth2", 183, 0x1db5bfa7681e720e),
    ("declared_tangency", 67, 0x5d488b82d0f46dd5),
    ("declared_tangency", 82, 0x3f94e6eff5ef5394),
    ("kitchen_sink", 65, 0xe75bce54231f76e7),
    ("kitchen_sink", 90, 0xa763df9b60c36139),
    ("kitchen_sink", 105, 0x2abf9776f5a1451a),
    ("kitchen_sink", 126, 0xb402212c781da82e),
    ("kitchen_sink", 172, 0xe3f34f977492f9fa),
    ("kitchen_sink", 187, 0xe395fce674d130aa),
    ("kitchen_sink", 204, 0x56a1a2e3836981f6),
    ("kitchen_sink", 221, 0xd23cf7bee86367b2),
    ("kitchen_sink", 238, 0xf1cb0c4477ccd6d4),
    ("cut_cylinder", 46, 0x6b4672c6e1f02a46),
    ("cut_cylinder", 61, 0xdd0d1457d05da9dc),
    ("measured_web", 47, 0xbbc6aa4928828856),
    ("measured_web", 67, 0xa9926a563552b4bf),
    ("boss_union", 43, 0xef7786f92db10d34),
    ("boss_union", 58, 0xd15f6ba346287c8d),
    ("die_fillet", 31, 0xa20b770f7459b422),
    ("die_chamfer", 31, 0x051eace346f77503),
    ("die_pips", 82, 0x741d9310ae8bfa56),
    ("die_pips", 96, 0xc78bf716ce6e2171),
    ("heat_sink_fins", 30, 0x3f4ba4ad51b388e3),
    ("heat_sink_fins", 47, 0xa5a521b9acc74e38),
    ("die_tool", 54, 0x85121e8a6326e2e3),
    ("die_tool", 66, 0x9422a988395d80bc),
    ("die_tool", 81, 0x8c713182ba9f66f1),
    ("die_tool", 96, 0x7656e44856041c16),
    ("die_tool", 111, 0xf7ef3e180b9222cc),
    ("die_tool", 126, 0xc8c35a002d6e5b2a),
    ("die_tool", 141, 0x745d1f4f6646a23c),
    ("die_tool", 160, 0x73d0017577dcbb03),
    ("face_sketch", 46, 0x918724b83abb47bf),
    ("face_sketch", 74, 0xab4cd4d94b5bbe31),
    ("part_select", 42, 0xc3fc7496331d125a),
    ("part_select", 57, 0x02d1bd3735f9904f),
    ("part_select", 73, 0xddbaf94e5d07d2cc),
    ("symmetric_plate", 39, 0xfa92edb74a6cfedc),
    ("loft_prism", 62, 0xa7380ec1516edd23),
    ("die_composed", 82, 0x741d9310ae8bfa56),
    ("die_composed", 100, 0x6e89215c967d0e74),
    ("die_composed_tour", 100, 0x351af8264838db29),
    ("die_composed_tour", 176, 0xf7a616847fca2245),
    ("die_composed_tour", 252, 0x3a81586768c03db9),
    ("die_composed_tour", 328, 0xe3a0eb78e55b2817),
    ("die_composed_tour", 404, 0x76ffb8e35c985e7c),
    ("die_composed_tour", 480, 0xd5830661994edc1c),
    ("die_composed_tour", 556, 0x8b4dcbd8840d9c14),
    ("die_composed_tour", 632, 0x254cca7cda2dc804),
    ("die_composed_tour", 708, 0x73e8f2c695b3f851),
    ("die_composed_tour", 784, 0xd035e42c920303c5),
    ("die_composed_tour", 860, 0xd145fc834f38a99b),
    ("die_composed_tour", 936, 0x740c760c2544fe8e),
    ("die_composed_tour", 1012, 0x6d264ad43041f02f),
    ("die_composed_tour", 1088, 0xbb50f2ef17dfc556),
    ("die_composed_tour", 1164, 0x2470bda00531403a),
    ("die_composed_tour", 1240, 0x2fd93d84afa3f92e),
    ("die_composed_tour", 1316, 0xe1ec5ffa4aa1d630),
    ("die_composed_tour", 1392, 0x651ada720ffbea6d),
    ("die_composed_tour", 1468, 0xe6839ae18a4b6c67),
    ("die_composed_tour", 1544, 0xcf093411362686b9),
    ("die_composed_tour", 1620, 0x95f4ee155b952720),
    ("die_composed_tour", 1644, 0x9b9aa728f1815a89),
    ("plate_param", 58, 0xdc180c9cd2599b70),
    ("plate_param", 73, 0xdf8bbc838b81c6fd),
    ("kiss_carry", 51, 0xda798df7ae94617d),
    ("kiss_carry", 90, 0xedac06e25f46b55f),
    ("kiss_carry", 105, 0xed5d7b99604ebfe7),
    ("tube_ring", 13, 0xe368bae2d2d3a790),
    ("tube_arc", 15, 0x9eafa4ac86440422),
    ("hollow_tube_elbow", 16, 0x8816821ca6acd21b),
    // Re-cut: PR 9413 mints a full revolve's copied vertices on their originals' points, so the same points, bit for bit, land in another arena order.
    ("hollow_tube_ring", 14, 0x9968a61c2c469842),
    ("reshaped_rod", 56, 0x8d8279a5f7a0a723),
    ("pin_in_bore", 60, 0x286646566f49c89b),
    ("pin_in_bore", 75, 0xb70d3b0aca9e2c88),
    ("pin_in_bore", 153, 0x1cdb113c2f253ecb),
    ("pin_in_bore", 170, 0x6ec3f86125e28df3),
    ("axis_projection", 40, 0x5db1815c97f7144b),
    // Re-cut: PR 9413 mints a full revolve's copied vertices on their originals' points, so the same points, bit for bit, land in another arena order.
    ("axis_projection", 54, 0xb5dda3dfcdb842a9),
    ("blocks_on_one_floor", 46, 0x14e5f356936d20f2),
    ("blocks_on_one_floor", 91, 0x5ddfbabd7f54d52f),
    ("blocks_on_one_floor", 119, 0xc4fd22eca56d5f37),
    ("blocks_on_one_floor", 134, 0x5ee6689eb3df8813),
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
