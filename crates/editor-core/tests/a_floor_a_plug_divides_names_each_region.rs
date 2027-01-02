//! **A plane that a plug divides names each of its regions.** A frame and a plug
//! stand on a plate, or are cut out of it whole, and the plug's four corners touch
//! the middles of the frame's four inner sides. So the plate's top is five faces:
//! the one round about the frame, and a triangle in each corner of its hole
//! (`topo`'s `boolean::cut_apart`).
#![allow(clippy::unwrap_used, clippy::panic)]

use std::collections::BTreeMap;

use crate::blocks::{block, run};
use crate::corpus::body_of;
use crate::emit_shared_rim_several::permutations;
use crate::fixture::{against, axes_at, face_vertices, insert, len, on_frame, table, union_over};
use editor_core::{
    EntityKind, Node, ProfileDoc, RecipeNodeId, StableName, names::EntityKey, names::Entry,
};
use geom_core::Tol;

type Outline = Vec<(f64, f64)>;

/// How a document takes the frame and the plug to the plate.
#[derive(Clone, Copy, Debug)]
enum To<'o> {
    /// The plate, the frame and the plug united, in this order.
    Stand(&'o [usize]),
    /// The frame and the plug united, in this order, and cut out of the plate,
    /// flush with its top.
    Cut(&'o [usize]),
}

/// Each face at the height of the plate's top, by its one name, with the middle
/// of its corners.
fn floor(to: To<'_>) -> BTreeMap<StableName, [i64; 2]> {
    let square = |h: f64| vec![(-h, -h), (h, -h), (h, h), (-h, h)];
    let mut hole = square(1.0);
    hole.reverse();
    let plug = vec![(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
    let doc = ProfileDoc::empty_derived("a_floor_a_plug_divides", Tol::witness());
    let top = match to {
        To::Stand(_) => 1.0,
        To::Cut(_) => 2.0,
    };
    let (doc, plate) = block(doc, (-3.0, 3.0), (-3.0, 3.0), top);
    let stands = |doc: ProfileDoc, loops: Vec<Outline>, by: f64| -> (ProfileDoc, RecipeNodeId) {
        let (doc, profile) = on_frame(doc, [0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], loops);
        let (doc, body) = insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(by),
                slide: editor_core::straight(),
            },
        );
        let on_top = axes_at([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        against(doc, plate, body, &on_top)
    };
    let (doc, frame) = stands(doc, vec![square(2.0), hole], 1.0);
    let (doc, plug) = stands(doc, vec![plug], 1.0);
    let (doc, union) = match to {
        To::Stand(order) => {
            let members = [plate, frame, plug];
            let ordered: Vec<_> = order.iter().map(|&i| members[i]).collect();
            union_over(doc, &ordered)
        }
        To::Cut(order) => {
            let members = [frame, plug];
            let ordered: Vec<_> = order.iter().map(|&i| members[i]).collect();
            let (doc, lump) = union_over(doc, &ordered);
            insert(
                doc,
                Node::Subtract {
                    from: plate.into(),
                    tool: lump.into(),
                },
            )
        }
    };
    let read = run(&doc);
    let body = body_of(&read, union);
    let mut named = BTreeMap::new();
    for (name, entry) in table(&read, union).iter() {
        if name.kind != EntityKind::Face {
            continue;
        }
        let Entry::Unique(held) = entry else {
            panic!("{to:?}: {name:?} is of several faces")
        };
        let EntityKey::Face(face) = held.key else {
            panic!("{name:?} names no face")
        };
        let corners = face_vertices(&body, face);
        let points = body.vertex_points().filter(|(v, _)| corners.contains(v));
        let points: Vec<_> = points.map(|(_, p)| p).collect();
        if points.iter().all(|p| (p.z - top).abs() < 1e-9) {
            let middle = |of: fn(&geom_core::Point3<f64>) -> f64| {
                let sum: f64 = points.iter().map(of).sum();
                (sum / points.len() as f64 * 1e6).round() as i64
            };
            named.insert(name.clone(), [middle(|p| p.x), middle(|p| p.y)]);
        }
    }
    named
}

/// **Each region has a name of its own**, one table whichever member comes first.
/// Red where a face divided off is named for nothing or for its sibling.
#[test]
fn each_region_of_a_floor_that_a_plug_divides_keeps_its_name() {
    each_region_is_named(&floor(To::Stand(&[0, 1, 2])));
    for order in permutations(&[0, 1, 2]) {
        let named = floor(To::Stand(&order));
        assert_eq!(named, floor(To::Stand(&[0, 1, 2])), "united in {order:?}");
    }
}

/// **So has each of the top that is left where the two are cut out as one lump.**
/// Red where a face is divided at a record's point alone, which refuses the cut.
#[test]
fn each_region_of_a_top_that_a_lump_is_cut_out_of_is_named() {
    let named = floor(To::Cut(&[0, 1]));
    each_region_is_named(&named);
    assert_eq!(floor(To::Cut(&[1, 0])), named, "united the other way round");
}

/// Holds `named` to five faces: one round about the frame, and a triangle in each
/// corner of its hole.
fn each_region_is_named(named: &BTreeMap<StableName, [i64; 2]>) {
    let mut at: Vec<_> = named.values().copied().collect();
    at.sort_unstable();
    let third = 666_667;
    let corners = [
        [-third, -third],
        [-third, third],
        [third, -third],
        [third, third],
    ];
    let round_about = [0, 0];
    assert_eq!(
        at,
        [corners[0], corners[1], round_about, corners[2], corners[3]]
    );
}
