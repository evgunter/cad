//! **Two faces that do not meet, across a slot one to two bands wide**
//! (`work/embed/two-faces-that-do-not-meet-a-slot-of-one-to-two-bands-apart-are-refused-by-budget.md`):
//! a block `[0, 3] × [0, 1] × [0, 1]` with a slot `w` wide and half deep
//! cut down its top along `y`, every face a plane and every edge its
//! faces' intersection. The two top faces are coplanar and `w` apart
//! across the slot, and so are its two walls; neither pair meets.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol};

use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use crate::polyhedron_by_euler_ops::{Faces, P, topology};
use crate::test_support_fixtures::{describe_as_intersections, line, plane_every_face};

fn tol() -> Tol {
    Tol::witness()
}

/// The slotted block, `w` wide, and its faces by name.
fn slotted(w: f64) -> crate::polyhedron_by_euler_ops::Built<f64> {
    let (a, b) = (1.5 - w / 2.0, 1.5 + w / 2.0);
    let corners: Vec<(&'static str, P)> = vec![
        ("o0", [0.0, 0.0, 0.0]),
        ("o1", [3.0, 0.0, 0.0]),
        ("o2", [3.0, 0.0, 1.0]),
        ("o3", [b, 0.0, 1.0]),
        ("o4", [b, 0.0, 0.5]),
        ("o5", [a, 0.0, 0.5]),
        ("o6", [a, 0.0, 1.0]),
        ("o7", [0.0, 0.0, 1.0]),
        ("i0", [0.0, 1.0, 0.0]),
        ("i1", [3.0, 1.0, 0.0]),
        ("i2", [3.0, 1.0, 1.0]),
        ("i3", [b, 1.0, 1.0]),
        ("i4", [b, 1.0, 0.5]),
        ("i5", [a, 1.0, 0.5]),
        ("i6", [a, 1.0, 1.0]),
        ("i7", [0.0, 1.0, 1.0]),
    ];
    let faces: &Faces = &[
        ("front", &["o0", "o1", "o2", "o3", "o4", "o5", "o6", "o7"]),
        ("back", &["i0", "i7", "i6", "i5", "i4", "i3", "i2", "i1"]),
        ("bottom", &["o0", "i0", "i1", "o1"]),
        ("right", &["o1", "i1", "i2", "o2"]),
        ("top_right", &["o2", "i2", "i3", "o3"]),
        ("wall_right", &["o3", "i3", "i4", "o4"]),
        ("floor", &["o4", "i4", "i5", "o5"]),
        ("wall_left", &["o5", "i5", "i6", "o6"]),
        ("top_left", &["o6", "i6", "i7", "o7"]),
        ("left", &["o7", "i7", "i0", "o0"]),
    ];
    let pos: std::collections::BTreeMap<&str, P> = corners.iter().copied().collect();
    let pt = |p: P| Point3::new(p[0], p[1], p[2]);
    let spec = |x: &str, y: &str| line(pt(pos[x]), pt(pos[y]));
    let (mut built, _) = topology(&corners, faces, &spec);
    plane_every_face(&mut built.body, tol());
    describe_as_intersections(&mut built.body, tol());
    built
}

/// The verdict door's answer on `names` of the slot `w` wide.
fn verdict(w: f64, names: &[&str]) -> Embedding {
    let built = slotted(w);
    let geometric = crate::geometric(&built.body, tol()).expect("tier 3 passes the slotted block");
    let faces = names.iter().map(|n| built.faces[n]).collect();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 1 << 16,
    };
    embedded(&geometric, faces, Band::linear(tol()).unwrap(), budgets).verdict
}

/// **The slot 1.5 bands wide is embedded**: its two coplanar top faces,
/// its two walls, and the whole block, each read `Embedded` (valid by
/// `[topology.tiers]`: more than the band apart). Red where placement's
/// margin leaves surface within a band past a trim undecided, which
/// sticks the walk's bound from below at the gap less a band.
#[test]
fn a_slot_one_and_a_half_bands_wide_is_embedded() {
    let w = 1.5 * Band::linear(tol()).unwrap().escalate();
    for names in [
        &["top_left", "top_right"][..],
        &["wall_left", "wall_right"][..],
    ] {
        let v = verdict(w, names);
        println!("slot {w:e}, {names:?}: {v:?}");
        assert!(matches!(v, Embedding::Embedded), "{names:?}: {v:?}");
    }
}
