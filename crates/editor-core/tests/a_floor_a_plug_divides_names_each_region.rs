//! **A floor that a plug divides names each of its regions.** A frame and a plug
//! stand on a plate, and the plug's four corners touch the middles of the frame's
//! four inner sides, so the plate's top is five faces: the one round about the
//! frame, and a triangle in each corner of its hole (`topo`'s
//! `boolean::loop_touch`).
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

/// Each face at the height of the plate's top that its region stands on or
/// about, by its one name, with the middle of its corners; the members united
/// in the order `order` picks, the plug standing `high`.
fn floor(order: &[usize], high: f64) -> BTreeMap<StableName, [i64; 2]> {
    let square = |h: f64| vec![(-h, -h), (h, -h), (h, h), (-h, h)];
    let mut hole = square(1.0);
    hole.reverse();
    let plug = vec![(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
    let doc = ProfileDoc::empty_derived("a_floor_a_plug_divides", Tol::witness());
    let (doc, plate) = block(doc, (-3.0, 3.0), (-3.0, 3.0), 1.0);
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
    let (doc, plug) = stands(doc, vec![plug], high);
    let members = [plate, frame, plug];
    let ordered: Vec<_> = order.iter().map(|&i| members[i]).collect();
    let (doc, union) = union_over(doc, &ordered);
    let read = run(&doc);
    let body = body_of(&read, union);
    let mut named = BTreeMap::new();
    for (name, entry) in table(&read, union).iter() {
        if name.kind != EntityKind::Face {
            continue;
        }
        let Entry::Unique(held) = entry else {
            panic!("{order:?}: {name:?} is of several faces")
        };
        let EntityKey::Face(face) = held.key else {
            panic!("{name:?} names no face")
        };
        let corners = face_vertices(&body, face);
        let points = body.vertex_points().filter(|(v, _)| corners.contains(v));
        let points: Vec<_> = points.map(|(_, p)| p).collect();
        if points.iter().all(|p| (p.z - 1.0).abs() < 1e-9) {
            let middle = |of: fn(&geom_core::Point3<f64>) -> f64| {
                let sum: f64 = points.iter().map(of).sum();
                (sum / points.len() as f64 * 1e6).round() as i64
            };
            named.insert(name.clone(), [middle(|p| p.x), middle(|p| p.y)]);
        }
    }
    named
}

/// **Each region has a name of its own**, one table whichever member comes first,
/// and the name stays on its region where the plug is drawn higher. Red where a
/// face divided off is named for nothing or for its sibling.
#[test]
fn each_region_of_a_floor_that_a_plug_divides_keeps_its_name() {
    let named = floor(&[0, 1, 2], 1.0);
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
    for order in permutations(&[0, 1, 2]) {
        assert_eq!(floor(&order, 1.0), named, "united in the order {order:?}");
    }
    assert_eq!(floor(&[0, 1, 2], 0.5), named, "a lower plug");
}
