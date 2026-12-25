//! **Where a curved wall keeps a seam turns on no order of members**
//! (`crates/topo/README.md`, `[topo.seams]`): sectors of one wall that
//! overlap, a wall that a later member closes, and a ring's cap, which keeps
//! the edge between its tube's two bands so that it can be cut again.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{brick, finished, revolved_about_y};
use topo::{AtRestBody, NaryMember, NaryOp, SweepStrategy};

use crate::germ_plane_torus_frame::{one_face_torus, torus};

type Box3 = [(f64, f64); 3];

fn tol() -> Tol {
    Tol::witness()
}

fn block([x, y, z]: Box3) -> AtRestBody<f64> {
    finished("a block", brick::<f64>(x, y, z, tol()), tol())
}

/// `bodies` in the order `order`, as one operation: its finished body.
fn folded(op: NaryOp, bodies: &[AtRestBody<f64>], order: &[usize]) -> AtRestBody<f64> {
    let members: Vec<NaryMember<'_, f64>> = order
        .iter()
        .zip(0..)
        .map(|(&i, rank)| NaryMember {
            body: &bodies[i],
            rank,
        })
        .collect();
    let run = topo::nary_boolean(op, &members, SweepStrategy::Realized, tol());
    let Some(built) = run.result() else {
        panic!("{op:?} {order:?}: {:?}", run.end)
    };
    built.body.finished().expect("the last step's").clone()
}

/// Faces, edges and vertices.
fn cells(b: &AtRestBody<f64>) -> [usize; 3] {
    [b.faces().count(), b.edges().count(), b.vertices().count()]
}

fn volume(b: &AtRestBody<f64>) -> (f64, f64) {
    let read = topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap()
        .enclosure;
    (read.volume, read.volume_pad)
}

fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![Vec::new()];
    }
    orders(n - 1)
        .into_iter()
        .flat_map(|o| {
            (0..n).map(move |at| {
                let mut o = o.clone();
                o.insert(at, n - 1);
                o
            })
        })
        .collect()
}

/// The turn from `from` to `to` degrees about `y` of the profile `verts`.
fn sector(verts: &[(f64, f64)], from: f64, to: f64) -> AtRestBody<f64> {
    let verts = verts
        .iter()
        .map(|&(x, y)| (Point2::new(x, y), 0.0))
        .collect();
    let turned = revolved_about_y(verts, Revolution::Partial((to - from).to_radians()), tol());
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), from.to_radians());
    let placed =
        topo::transform_rigid(&turned, &geom_core::test_support::rigid(&turn, tol())).unwrap();
    finished("a sector", placed, tol())
}

/// **Sectors of one wall unite alike in every order**, on a rod, a bored rod
/// and a cone: one that lies over the joint of the other two, one that lies
/// inside another, and a chain of three that overlap all the way round. A
/// wall that is linked all the way round is two faces. *Breaks if* a rim that
/// another member's wall goes on across is kept as a cut: the counts then turn
/// on the order.
#[test]
fn sectors_of_one_wall_unite_alike_in_every_order() {
    let shapes: [(&str, &[(f64, f64)], usize); 3] = [
        ("rod", &[(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (0.0, 2.0)], 1),
        ("bore", &[(0.5, 0.0), (1.0, 0.0), (1.0, 2.0), (0.5, 2.0)], 2),
        ("cone", &[(0.3, 0.0), (1.2, 0.0), (0.8, 2.0), (0.3, 2.0)], 2),
    ];
    let over = [(0.0, 180.0), (180.0, 360.0), (150.0, 210.0)];
    let inside = [(0.0, 180.0), (180.0, 360.0), (30.0, 90.0)];
    let chain = [(0.0, 200.0), (150.0, 300.0), (280.0, 360.0)];
    for (name, verts, walls) in shapes {
        for (how, spans) in [("over", over), ("inside", inside), ("chain", chain)] {
            let parts = spans.map(|(a, b)| sector(verts, a, b));
            for order in orders(3) {
                let united = folded(NaryOp::Union, &parts, &order);
                assert_eq!(
                    united.faces().count(),
                    2 + 2 * walls,
                    "{name}, {how}, {order:?}"
                );
            }
        }
    }
}

/// **A block less a ring's cap and a post across its seam is one body in both
/// orders**: the row's first post, the block cut below the ring's middle, and
/// a slab whose top lies just under the block's. *Breaks if* a wall is taken
/// to wind for the hole in it.
#[test]
fn a_block_less_a_ring_cap_and_a_post_is_one_body_in_both_orders() {
    let cap = less(
        &torus(1.0, 0.3),
        &[block([(-3.0, 0.8), (-1.0, 1.0), (-3.0, 3.0)])],
    );
    for (post, top) in [
        ([(0.9, 1.0), (-2.0, 2.0), (-0.2, 0.2)], 0.05),
        ([(0.9, 1.0), (-2.0, 2.0), (-0.2, 0.2)], -0.1),
        ([(0.6, 1.4), (-0.1, 0.02), (-0.9, 0.9)], 0.05),
    ] {
        let slab = block([(0.5, 3.0), (-1.0, top), (-2.0, 2.0)]);
        let parts = [slab, cap.clone(), block(post)];
        let [a, b] = [[0, 1, 2], [0, 2, 1]].map(|o| folded(NaryOp::Subtract, &parts, &o));
        let what = format!("the post {post:?}, the block's top at {top}");
        assert_eq!(cells(&a), cells(&b), "{what}");
        let ((a, da), (b, db)) = (volume(&a), volume(&b));
        assert!((a - b).abs() <= da + db, "{what}: {a} ± {da}, {b} ± {db}");
    }
}

fn less(a: &AtRestBody<f64>, tools: &[AtRestBody<f64>]) -> AtRestBody<f64> {
    let parts: Vec<_> = core::iter::once(a).chain(tools).cloned().collect();
    folded(
        NaryOp::Subtract,
        &parts,
        &(0..parts.len()).collect::<Vec<_>>(),
    )
}

/// **A ring's cap is cut again whatever is cut into it first**: bare, with a
/// slot through its tip, a flat tip, a dent, a dent off its middle, a hole
/// through and a pocket on top. The second section goes round the cap, inside
/// its wall, and starts at the edge between the tube's bands. The same of a
/// ring whose tube is one face closed both ways, bare, which has no such edge
/// and keeps its opened seams. *Breaks if* a wall on a torus is glued across
/// its author's cut.
#[test]
fn a_ring_cap_with_a_feature_on_it_is_cut_again() {
    let all = (-2.0, 2.0);
    let flat = block([(-3.0, 0.8), (-1.0, 1.0), (-3.0, 3.0)]);
    let again = block([(-3.0, 0.95), (-1.2, 1.2), (-3.0, 3.0)]);
    let features: [(&str, Option<Box3>); 7] = [
        ("bare", None),
        ("slot", Some([(1.2, 2.0), all, (-0.1, 0.1)])),
        ("flat", Some([(1.2, 2.0), all, all])),
        ("dent", Some([(1.2, 2.0), (-0.1, 0.1), (-0.1, 0.1)])),
        ("dent off", Some([(1.15, 2.0), (-0.02, 0.14), (0.12, 0.3)])),
        ("hole", Some([(1.02, 1.12), all, (-0.05, 0.06)])),
        ("pocket", Some([(1.0, 1.1), (0.2, 1.0), (-0.05, 0.06)])),
    ];
    let rings = [torus(1.0, 0.3), one_face_torus(1.0, 0.3, 0.7)];
    for (at, (what, feature)) in features.into_iter().enumerate() {
        for ring in &rings[..if at == 0 { 2 } else { 1 }] {
            let tools: Vec<_> = core::iter::once(flat.clone())
                .chain(feature.map(block))
                .collect();
            let cap = less(ring, &tools);
            let cut = less(&cap, &[again.clone()]);
            assert!(volume(&cut).0 < volume(&cap).0, "{what}");
        }
    }
}

/// **A groove that a ring cuts in a block's face keeps the ring's two bands**:
/// its wall winds, and the circle between them is the author's cut.
#[test]
fn a_ring_groove_keeps_its_two_bands() {
    let slab = block([(-3.0, 3.0), (0.1, 1.0), (-3.0, 3.0)]);
    let groove = less(&slab, &[torus(1.0, 0.3)]);
    let bands = groove
        .faces()
        .filter(|&(f, _)| matches!(groove.face_surface(f), Ok(geom::Surface::Torus { .. })))
        .count();
    assert_eq!(bands, 2);
}
