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

/// `(document, node's place in the evaluation order, digest)` for every placement the
/// registry holds, in registry then document order, the same at the
/// default, `1e-6` and `1e-12` ε rows. No mint id is in it. A point
/// landing in another arena slot moves the word with no geometry moving.
///
/// A copy is its source's body under its frame, so each word digests
/// the copy composed into its space through `in_space`, and moves with
/// any bit of any coordinate that a motion or a rebuilt source moves; a
/// row is added with every placement the registry gains.
/// The PR that moves a row says which copies moved, by how many points
/// and why.
///
/// A turn's diagonal that names its cosine once (`Mat3::rodrigues`) moved
/// eight: five of `die_composed_tour`'s, `hollow_tube_elbow`'s and both of
/// `path_sweeps`', whose documents' vertices moved by at most 1.2e-16,
/// 5.6e-17 and 8.9e-16 m.
// Main's for the eighteen documents that moved apart from `path_sweeps`,
// unjudged: `work/green/main-red-eighteen-corpus-documents-placed-bits-and-persisted-text-moved-after-8d4547cd.md`.
const PINNED: &[(&str, usize, u64)] = &[
    ("die", 14, 0x7c2e38a1bb0b30a8),
    ("die", 16, 0x4ccf0b3366ec7dc0),
    ("die", 18, 0x31b62889a4f2b458),
    ("die", 20, 0x9a0e18aab5968408),
    ("die", 22, 0x1d94493c9f3bff78),
    ("die", 24, 0x59fa228fa57ddbac),
    ("die", 26, 0xabc0403093f45fc0),
    ("die", 28, 0xbe4b2179cbd04ba0),
    ("die", 30, 0x3aa6f2708e0343e8),
    ("die", 32, 0x1b7bb640ea08c758),
    ("die", 34, 0xbf1ae56d18575a78),
    ("die", 36, 0x79727e00a10cdfc8),
    ("die", 38, 0x37d74d75cf55a870),
    ("die", 40, 0x0d92b5ce91bfd6c8),
    ("die", 42, 0xd003092a60b72018),
    ("die", 44, 0xd99670a3646c6008),
    ("die", 46, 0x6506be9c5563bfa8),
    ("die", 48, 0x989c61b76ef852e0),
    ("die", 50, 0x746456efd9b187a0),
    ("die", 52, 0x8e608e127966fc18),
    ("die", 54, 0x33e3fcd231ee6228),
    ("die", 56, 0xcd555ebca45a7906),
    ("corner_table", 4, 0x84b61f85a903c248),
    ("corner_table", 8, 0x41b1c85c83e38c08),
    ("corner_table", 12, 0x2c0df40d407b6d28),
    ("corner_table", 16, 0x3f7f2fa0d9dfea88),
    ("corner_table", 18, 0x6deb31cbc4e165e8),
    ("heat_sink", 4, 0x699b33f7495d70bc),
    ("heat_sink", 6, 0xc7e5be17b0d619ed),
    ("heat_sink", 7, 0x699b33f7495d70bc),
    ("crossing_slots", 4, 0x449d98eb36d80588),
    ("crossing_slots", 8, 0xa5ba279fde3bd068),
    ("crossing_slots", 10, 0x534acbe4fa022e68),
    ("nested_islands_105", 6, 0x81a086cb80aae7e8),
    ("nested_islands_105", 8, 0x30130018ff36c0c8),
    ("nested_islands_105", 12, 0x1e64d0942c6b8a80),
    ("nested_islands_105", 14, 0xa40a239781375713),
    ("nested_islands_106_depth1", 6, 0x81a086cb80aae7e8),
    ("nested_islands_106_depth1", 8, 0x30130018ff36c0c8),
    ("nested_islands_106_depth1", 12, 0x74624339e7f13bd0),
    ("nested_islands_106_depth1", 14, 0xd500772a9211c128),
    ("nested_islands_106_depth2", 6, 0x81a086cb80aae7e8),
    ("nested_islands_106_depth2", 8, 0x30130018ff36c0c8),
    ("nested_islands_106_depth2", 12, 0x1e64d0942c6b8a80),
    ("nested_islands_106_depth2", 16, 0x74624339e7f13bd0),
    ("nested_islands_106_depth2", 18, 0x8a59f18fefae295d),
    ("declared_tangency", 4, 0x74728053a5e13385),
    ("declared_tangency", 5, 0x028e62f873fff301),
    ("kitchen_sink", 4, 0xd46a47820ba55298),
    ("kitchen_sink", 7, 0xa6c096c0a81e5594),
    ("kitchen_sink", 8, 0x9531593e87ebd9ca),
    ("kitchen_sink", 10, 0x010f847516018618),
    ("kitchen_sink", 14, 0xa7e0599f7b476818),
    ("kitchen_sink", 15, 0xe1f6329799cef588),
    ("kitchen_sink", 16, 0x6dfc7ef38903a2b8),
    ("kitchen_sink", 17, 0x9531593e87ebd9ca),
    ("kitchen_sink", 18, 0x3b867887c36ae648),
    ("cut_cylinder", 3, 0x143e75e7e7b54807),
    ("cut_cylinder", 4, 0x86f0ae7cd934a1e7),
    ("measured_web", 6, 0x23be57a614de0f74),
    ("measured_web", 9, 0xf91fee7e62dce610),
    ("boss_union", 4, 0x4a53f339181b1f34),
    ("boss_union", 6, 0xc44d15ba7a1ddb26),
    ("die_fillet", 3, 0x98182ccd88a481d8),
    ("die_chamfer", 3, 0x98182ccd88a481d8),
    ("die_pips", 4, 0x2b14a06ec75725f0),
    ("die_pips", 6, 0x88ed53c724d9ad59),
    ("heat_sink_fins", 2, 0xb665591c01b39d7c),
    ("heat_sink_fins", 4, 0xea37ba0c8ebbc234),
    ("die_tool", 4, 0xe50a344bdec6df7c),
    ("die_tool", 5, 0x2b14a06ec75725f0),
    ("die_tool", 6, 0x2f9fe3043118fa1a),
    ("die_tool", 7, 0xa8cbe4e263c2c430),
    ("die_tool", 8, 0x6ec61c4df2c1f5da),
    ("die_tool", 9, 0x88a5d47a0b210a34),
    ("die_tool", 10, 0x083ea4cb8f82e22e),
    ("die_tool", 13, 0xbaf1dc84db9ce3de),
    ("face_sketch", 4, 0x0a99b8fdc93c8068),
    ("face_sketch", 6, 0x859c9e7d411b4029),
    ("part_select", 4, 0xf902752aefcdb64a),
    ("part_select", 5, 0x096838fd6dcdea08),
    ("part_select", 6, 0x25eec90bff97cb88),
    ("symmetric_plate", 4, 0xe633181a41dbc348),
    ("loft_prism", 4, 0x9dfcf27df48fd148),
    ("die_composed", 4, 0x2b14a06ec75725f0),
    ("die_composed", 7, 0xac4924621eaa09a4),
    ("die_composed_tour", 5, 0x2b14a06ec75725f0),
    ("die_composed_tour", 6, 0x0c795ac984cb6e6a),
    ("die_composed_tour", 7, 0xe966358a7cc4c182),
    ("die_composed_tour", 8, 0x95e3ce183cc8068e),
    ("die_composed_tour", 9, 0x18ede71c119a2fae),
    ("die_composed_tour", 10, 0xa84f84c7c1b15222),
    ("die_composed_tour", 11, 0x9e195781db5b3c66),
    ("die_composed_tour", 12, 0x49e082a08761dfcc),
    ("die_composed_tour", 13, 0x6d5f9461a9f2f54c),
    ("die_composed_tour", 14, 0x3574ebed41062796),
    ("die_composed_tour", 15, 0xa7aa062396092e8e),
    ("die_composed_tour", 16, 0xffbcb7436449c2ee),
    ("die_composed_tour", 17, 0xd2f3cc87bb009f52),
    ("die_composed_tour", 18, 0x6436dbbe736c4a8e),
    ("die_composed_tour", 19, 0xd79e9cb02d7d8914),
    ("die_composed_tour", 20, 0xfb0d4d824bdacbac),
    ("die_composed_tour", 21, 0x88a5d47a0b210a34),
    ("die_composed_tour", 22, 0xabf9644324ef3efe),
    ("die_composed_tour", 23, 0xba5af48182f1936a),
    ("die_composed_tour", 24, 0xd5e5838a3551a062),
    ("die_composed_tour", 25, 0x193bd5ddead38536),
    ("die_composed_tour", 30, 0x7d38146180146f51),
    ("plate_param", 4, 0xa6ba759a38735748),
    ("plate_param", 6, 0xfbf94d36374f5fe4),
    ("kiss_carry", 4, 0x1dad861844ef5088),
    ("kiss_carry", 8, 0x37fe5ce01296d368),
    ("kiss_carry", 10, 0x37c6606d212920f0),
    ("tube_ring", 1, 0x0b801139be9bea1b),
    ("tube_arc", 1, 0xd4a5c8b2689d2b0d),
    ("hollow_tube_elbow", 1, 0xec62c8bade563a3a),
    // Re-cut: PR 9413 mints a full revolve's copied vertices on their originals' points, so the same points, bit for bit, land in another arena order.
    ("hollow_tube_ring", 1, 0xcbd018234b7928af),
    ("reshaped_rod", 3, 0xd58e32936d31f898),
    ("pin_in_bore", 4, 0x13a0dc059272fb4c),
    ("pin_in_bore", 5, 0x0e63b4692967ece9),
    ("pin_in_bore", 10, 0xec3ce629d4e29a00),
    ("pin_in_bore", 11, 0x049da37a64fd6e89),
    ("axis_projection", 2, 0xe4bba215d0cf9ef6),
    // Re-cut: PR 9413 mints a full revolve's copied vertices on their originals' points, so the same points, bit for bit, land in another arena order.
    ("axis_projection", 4, 0xd6d2a78c881f484e),
    ("blocks_on_one_floor", 4, 0x2094b6dd03eda288),
    ("blocks_on_one_floor", 7, 0x467f37992b52eb88),
    ("blocks_on_one_floor", 9, 0x2c1789bc98137f98),
    ("blocks_on_one_floor", 10, 0x333e4afe65671a08),
    ("revolves_on_one_axis", 4, 0x2c9fcfd1cd532f4c),
    // Re-cut: PR 9413 mints a full revolve's copied vertices on their originals' points, so the same points, bit for bit, land in another arena order.
    ("revolves_on_one_axis", 6, 0x13d127cbcd3fb748),
    ("path_sweeps", 6, 0xb67e9bea077987b4),
    ("path_sweeps", 7, 0x136bd4a89c6fe5ec),
];

#[test]
fn every_corpus_placement_places_its_body_by_the_pinned_bits() {
    let mut got: Vec<(&'static str, usize, u64)> = Vec::new();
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
        for (place, id) in ev
            .order
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, id)| placements.contains(id))
        {
            let digest = placed_body_digest(&ev, id);
            assert!(
                digest.is_some(),
                "{} node {id}: a placement's value is a body or a family",
                doc.name
            );
            let (word, fed) = digest.unwrap_or_default();
            assert!(fed > 0, "{} node {}: nothing was digested", doc.name, id);
            got.push((doc.name, place, word));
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
