//! Review probe: the names of a floor that touches divide, as the touch moves along the wall.
use std::collections::BTreeMap;

use crate::blocks::{block, run};
use crate::corpus::body_of;
use crate::fixture::{against, axes_at, face_vertices, insert, len, on_frame, table, union_over};
use editor_core::{EntityKind, Node, ProfileDoc, RecipeNodeId, StableName, names::EntityKey, names::Entry};
use geom_core::Tol;

type Named = BTreeMap<String, Vec<[i64; 3]>>;

/// A name without the digests, which follow the document's numbers.
fn spelt(name: &StableName) -> String {
    let s = format!("{name:?}");
    let mut parts = s.split("digest: ");
    let mut out = parts.next().unwrap().to_string();
    for p in parts {
        out.push_str(p.trim_start_matches(|c: char| c.is_ascii_digit()));
    }
    out
}

/// Every face of the document's last body by its names, with the middle of its corners.
fn faces(kind: &str, s: f64, turn: usize, touches: usize) -> Result<Named, String> {
    let square = |h: f64| vec![(-h, -h), (h, -h), (h, h), (-h, h)];
    let mut hole = square(1.0);
    hole.reverse();
    let mut plug = vec![(1.0, s), (0.0, 1.0), (-1.0, 0.5 * s), (0.0, -1.0)];
    for p in plug.iter_mut().skip(touches) {
        *p = (0.5 * p.0, 0.5 * p.1);
    }
    plug.rotate_left(turn);
    let doc = ProfileDoc::empty_derived("rv_names", Tol::witness());
    let cut = kind.starts_with("cut");
    let (doc, plate) = block(doc, (-3.0, 3.0), (-3.0, 3.0), if cut { 2.0 } else { 1.0 });
    let stands = |doc: ProfileDoc, loops: Vec<Vec<(f64, f64)>>, z: f64, by: f64| -> (ProfileDoc, RecipeNodeId) {
        let (doc, profile) = on_frame(doc, [0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], loops);
        let (doc, body) = insert(doc, Node::Extrude { profile: profile.into(), distance: len(by), slide: editor_core::straight() });
        against(doc, plate, body, &axes_at([0.0, 0.0, z], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]))
    };
    let z = if kind.ends_with("through") { 0.0 } else { 1.0 };
    let h = if kind.ends_with("through") { 2.0 } else if kind.ends_with("void") { 0.5 } else { 1.0 };
    let (doc, frame) = stands(doc, vec![square(2.0), hole], z, h);
    let (doc, plug) = stands(doc, vec![plug], z, h);
    let (doc, mut last) = if cut {
        if kind.contains("each") {
            let (doc, once) = insert(doc, Node::Subtract { from: plate.into(), tool: frame.into() });
            insert(doc, Node::Subtract { from: once.into(), tool: plug.into() })
        } else {
        let (doc, lump) = union_over(doc, &[frame, plug]);
        if let Some(why) = crate::blocks::failure(&run(&doc), lump) { return Err(format!("the lump alone: {why:?}")); }
        println!("ids plate {plate:?} frame {frame:?} plug {plug:?} lump {lump:?}");
        insert(doc, Node::Subtract { from: plate.into(), tool: lump.into() })
        }
    } else if kind.contains("lump") {
        let (doc, lump) = union_over(doc, &[frame, plug]);
        if let Some(why) = crate::blocks::failure(&run(&doc), lump) { return Err(format!("the lump alone: {why:?}")); }
        union_over(doc, &[plate, lump])
    } else {
        union_over(doc, &[plate, frame, plug])
    };
    let mut doc = doc;
    if kind.contains("+") {
        // A later operation across two of the regions.
        let (d, slab) = stands(doc, vec![vec![(-4.0, 0.55), (4.0, 0.55), (4.0, 4.0), (-4.0, 4.0)]], -1.0, 5.0);
        let (d, n) = insert(d, Node::Subtract { from: last.into(), tool: slab.into() });
        doc = d;
        last = n;
    }
    let read = run(&doc);
    if let Some(why) = crate::blocks::failure(&read, last) {
        return Err(format!("{why:?}").chars().take(300).collect());
    }
    let Ok(body) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body_of(&read, last))) else {
        return Err("a node before it refuses".into());
    };
    let mut named = Named::new();
    for (name, entry) in table(&read, last).iter() {
        if name.kind != EntityKind::Face {
            continue;
        }
        let held: Vec<_> = match entry {
            Entry::Unique(one) => vec![one.key.clone()],
            other => {
                println!("{kind} {s}: not one face: {:.200}", format!("{other:?}"));
                Vec::new()
            }
        };
        for key in held {
            let EntityKey::Face(face) = key else { panic!() };
            let corners = face_vertices(&body, face);
            let p: Vec<_> = body.vertex_points().filter(|(v, _)| corners.contains(v)).map(|(_, p)| p).collect();
            let m = |of: fn(&geom_core::Point3<f64>) -> f64| (p.iter().map(of).sum::<f64>() / p.len() as f64 * 10.0).round() as i64;
            named.entry(spelt(name)).or_default().push([m(|p| p.x), m(|p| p.y), m(|p| p.z)]);
        }
    }
    let faces = body.faces().count();
    if named.len() != faces {
        println!("{kind} {s}: {} names for {faces} faces", named.len());
    }
    Ok(named)
}

#[test]
fn rv_names_as_the_touch_moves() {
    for kind in ["cut", "cut through", "cut void", "cut each void"] {
        for touches in 0..=4 {
            let first = match faces(kind, 0.0, 0, touches) {
                Ok(n) => n,
                Err(why) => {
                    println!("{kind}, {touches} touches: refuses {why}");
                    continue;
                }
            };
            println!("{kind}, {touches} touches: {} names", first.len());
            for (s, turn) in [(0.0, 1), (0.3, 0)] {
                match faces(kind, s, turn, touches) {
                    Err(why) => println!("    {s} turn {turn}: refuses {why}"),
                    Ok(n) => {
                        let same = n.keys().eq(first.keys());
                        let moved = n.iter().filter(|(k, at)| first.get(*k).is_some_and(|was| at.iter().zip(was).any(|(a, b)| (0..3).any(|i| (a[i] - b[i]).abs() > 3)))).count();
                        if !same || moved > 0 {
                            let lost: Vec<_> = first.iter().filter(|(k, _)| !n.contains_key(*k)).map(|(_, v)| v).collect();
                            let new: Vec<_> = n.iter().filter(|(k, _)| !first.contains_key(*k)).map(|(_, v)| v).collect();
                            println!("    {s} turn {turn}: names same {same}, moved {moved}, lost at {lost:?}, new at {new:?}");
                        }
                    }
                }
            }
        }
    }
    panic!("the table is above");
}
