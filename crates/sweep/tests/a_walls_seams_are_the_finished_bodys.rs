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
    type Shape = (&'static str, &'static [(f64, f64)], usize);
    let shapes: [Shape; 3] = [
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
        let cut = less(&cap, core::slice::from_ref(&again));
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

/// **A rod cut into its four quadrants unites again in every order**, and its
/// wall keeps the four rims where it was cut. *Breaks if* a fold step does not
/// know that two opposite quarters of the wall, whose boxes meet on the axis,
/// lie on one cylinder and are apart: the section walk then refuses them.
#[test]
fn quarters_of_a_rod_unite_alike_in_every_order() {
    let rod =
        sweep::test_support::cylinder_of_arcs_at(2, 1.0, Point2::new(0.0, 0.0), 0.0, 2.0, tol());
    let rod = finished("a rod", rod, tol());
    let (low, high) = ((-9.0, 0.0), (0.0, 9.0));
    let quarters = [(high, high), (low, high), (low, low), (high, low)].map(|(x, y)| {
        folded(
            NaryOp::Intersect,
            &[rod.clone(), block([x, y, (-1.0, 3.0)])],
            &[0, 1],
        )
    });
    for order in orders(4) {
        let united = folded(NaryOp::Union, &quarters, &order);
        assert_eq!(united.faces().count(), 6, "{order:?}");
    }
}

/// Two half rods stacked, and the half that closes them, as one union at `T`:
/// the finished body's faces.
fn a_half_stacked_and_closed<T>() -> usize
where
    T: geom_core::Decide + geom_core::Bounds + topo::AtRestPolicy,
{
    let at = |x: f64| T::from_f64(x);
    let half = |side: f64, from: f64, height: f64| {
        let end = |x: f64, bulge: f64| (Point2::new(at(x), at(0.0)), at(bulge));
        let outline = vec![end(side, 1.0), end(-side, 0.0)];
        let body = sweep::test_support::prism_at::<T>(outline, at(from), at(height), tol());
        topo::finish(topo::Built::of(body), tol()).expect("a half rod")
    };
    let halves = [
        half(1.0, 0.0, 1.0),
        half(1.0, 1.0, 1.0),
        half(-1.0, 0.0, 2.0),
    ];
    let members: Vec<NaryMember<'_, T>> = halves
        .iter()
        .zip(0..)
        .map(|(body, rank)| NaryMember { body, rank })
        .collect();
    let run = topo::nary_boolean(NaryOp::Union, &members, SweepStrategy::Realized, tol());
    let Some(built) = run.result() else {
        panic!("{:?}", run.end)
    };
    built
        .body
        .finished()
        .expect("the last step's")
        .faces()
        .count()
}

/// **A fold's cuts wait at a dual number too.** The wall is open after the
/// first step, which leaves the rim where the two members meet. *Breaks if*
/// a dual's gate reads that step's body as one whose cuts are settled: it then
/// refuses the rim as two faces that should be one.
#[test]
fn a_cut_waits_for_the_last_step_at_a_dual_number() {
    assert_eq!(a_half_stacked_and_closed::<f64>(), 5);
    assert_eq!(a_half_stacked_and_closed::<geom_core::DualInterval>(), 5);
}

/// **A wall that one run joins still carries the operand's record on it**
/// (`crates/topo/README.md`, `[topo.by-solid]`): half a rod, with a block that
/// overlaps it and a post whose edge stands on its wall, united with a quarter
/// that goes on along the wall. The half and the quarter are one run, and
/// their wall is one face there; the block and the post stand. *Breaks if* the
/// record of the post is read against the wall as the run found it, or if the
/// run's walls keep the rim where the two met.
#[test]
fn a_wall_joined_by_one_run_keeps_the_record_of_a_post_on_it() {
    use topo::{Backing, BooleanOp, Cell, FinishedBody};
    let rod = [(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (0.0, 2.0)];
    // The half is `z < 0`, and the quarter `x < 0 < z`.
    let (half, quarter) = (sector(&rod, 0.0, 180.0), sector(&rod, 180.0, 270.0));
    let through = block([(0.3, 0.5), (1.5, 3.0), (-0.5, -0.3)]);
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), 135_f64.to_radians());
    let onto = Affine3::translation(Vec3::new(0.0, 0.0, -1.0));
    let post = [turn, onto].iter().fold(
        topo::FinishedBody::into_body(block([(0.0, 0.5), (0.5, 1.5), (0.0, 0.5)])),
        |body, by| {
            topo::transform_rigid(&body, &geom_core::test_support::rigid(by, tol())).unwrap()
        },
    );
    let post = finished("a post", post, tol());
    let mut all = topo::Assembled::<f64>::new();
    for piece in [&half, &through, &post] {
        all.graft_finished(piece, None, tol())
            .expect("a piece grafts");
    }
    let all = topo::finish_assembled(all, tol())
        .expect("the assembly finishes")
        .body;

    let on_the_wall = |body: &AtRestBody<f64>| {
        let round = |c| {
            matches!(c, Cell::Face(f)
                if matches!(body.face_surface(f), Ok(geom::Surface::Cylinder { .. })))
        };
        let rows = body.records().rows().iter();
        rows.filter(|row| row.record.cells().into_iter().any(round))
            .cloned()
            .collect::<Vec<_>>()
    };
    let stood = on_the_wall(&all);
    assert!(
        !stood.is_empty(),
        "the post's edge is on record on the wall"
    );

    let sweep = SweepStrategy::Realized;
    let runs = topo::boolean_by_solid(BooleanOp::Union, &all, &quarter, sweep, tol())
        .unwrap_or_else(|e| panic!("refused: {e:?}"));
    assert_eq!(
        runs.runs.len(),
        3,
        "the half with the quarter, the block, the post"
    );
    let whole = runs.assembled.expect("a body");
    let walls = whole
        .faces()
        .filter(|&(f, _)| matches!(whole.face_surface(f), Ok(geom::Surface::Cylinder { .. })));
    assert_eq!(walls.count(), 1, "the run's wall is one face");
    let carried = on_the_wall(&whole);
    assert_eq!(carried.len(), stood.len(), "{carried:?}");
    let own = all.records().rows();
    for row in &carried {
        let of_the_operand = |b: &Backing| {
            matches!(b, Backing::Carried { input: 0, record }
                if stood.iter().any(|r| r.record == own[*record as usize].record))
        };
        assert!(row.cites.iter().any(|b| of_the_operand(&b)), "{row:?}");
    }
}
