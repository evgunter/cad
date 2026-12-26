//! **Where a curved wall keeps a seam turns on no order of members**
//! (`crates/topo/README.md`, `[topo.seams]`): sectors of one wall that
//! overlap, and a wall that a later member closes. A torus is not under the
//! rule yet: what it holds here is that a ring's cap can be cut again.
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

fn less(a: &AtRestBody<f64>, tools: &[AtRestBody<f64>]) -> AtRestBody<f64> {
    let parts: Vec<_> = core::iter::once(a).chain(tools).cloned().collect();
    folded(
        NaryOp::Subtract,
        &parts,
        &(0..parts.len()).collect::<Vec<_>>(),
    )
}

/// `ring`'s cap, `x > 0.8`, bare and with each feature cut into it, is cut
/// again at `x = 0.95`: the second section goes round the cap, inside its wall.
/// The flat is itself a section that crosses no edge between the tube's two
/// bands, which meet at its top and bottom in [`torus`].
fn cut_again(ring: &AtRestBody<f64>) {
    let all = (-2.0, 2.0);
    let flat = block([(-3.0, 0.8), (-1.0, 1.0), (-3.0, 3.0)]);
    let again = block([(-3.0, 0.95), (-1.2, 1.2), (-3.0, 3.0)]);
    let features: [(&str, Option<Box3>); 5] = [
        ("bare", None),
        ("slot", Some([(1.2, 2.0), all, (-0.1, 0.1)])),
        ("flat", Some([(1.2, 2.0), all, all])),
        ("dent", Some([(1.2, 2.0), (-0.1, 0.1), (-0.1, 0.1)])),
        ("hole", Some([(1.02, 1.12), all, (-0.05, 0.06)])),
    ];
    for (what, feature) in features {
        let tools: Vec<_> = core::iter::once(flat.clone())
            .chain(feature.map(block))
            .collect();
        let cap = less(ring, &tools);
        let cut = less(&cap, &[again.clone()]);
        assert!(volume(&cut).0 < volume(&cap).0, "{what}");
    }
}

/// **A ring's cap is cut again whatever is cut into it first**, where the
/// ring's seam lies on the cap: a section that lies inside the wall starts
/// from the edges that the merge leaves there. *Breaks if* a wall on a torus
/// loses its cuts or its wrap edge: main built every one of these.
#[test]
fn a_ring_cap_with_a_feature_on_it_is_cut_again() {
    cut_again(&torus(1.0, 0.3));
}

/// **So is the cap of a ring whose tube is one face**, closed both ways, which
/// has no author's cut, and only its own two wrap edges to start from.
#[test]
fn the_cap_of_a_one_face_ring_is_cut_again() {
    cut_again(&one_face_torus(1.0, 0.3, 0.7));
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
