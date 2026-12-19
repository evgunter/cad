//! **A finish carries the embedding facts of unchanged face pairs**
//! (`[topology.tiers]`): handed the finished operands it was built from,
//! the at-rest gate keeps the fact of each face pair it finds unchanged
//! in one of them and asks the rest, counted by
//! [`topo::pairs_asked_on_this_thread`].

#![allow(clippy::expect_used, clippy::panic)]
use geom_core::Tol;
use topo::test_support::brick;
use topo::{Assembled, AtRestBody, BooleanResult, Built, LeafBody};

/// The pairs of `n` faces, a face against itself one.
const fn pairs(n: usize) -> usize {
    n * (n + 1) / 2
}

/// What `f` returns, and the face pairs the finishes it ran asked.
fn asking<R>(f: impl FnOnce() -> R) -> (R, usize) {
    let before = topo::pairs_asked_on_this_thread();
    let r = f();
    let asked = topo::pairs_asked_on_this_thread() - before;
    (r, usize::try_from(asked).expect("a count"))
}

/// `a − b`, a body, and the face pairs its finishes asked.
fn less(a: &AtRestBody<f64>, b: &AtRestBody<f64>, tol: Tol) -> (AtRestBody<f64>, usize) {
    asking(|| match topo::subtract(a, b, tol) {
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("the cut builds: {other:?}"),
    })
}

/// A brick, finished.
fn fin(x: (f64, f64), y: (f64, f64), z: (f64, f64), tol: Tol) -> AtRestBody<f64> {
    topo::finish(Built::of(brick::<f64>(x, y, z, tol)), tol).expect("a brick finishes")
}

/// **A plate with slots cut one at a time**: step `k` asks only the
/// pairs with a face it made (the slot's four walls and floor) or
/// trimmed (the top, which gains the slot's rim); every pair of two
/// faces it left as they were is carried.
#[test]
fn a_slot_cut_plate_asks_only_its_new_and_trimmed_pairs() {
    let tol = Tol::witness();
    let mut plate = fin((0.0, 8.0), (0.0, 4.0), (0.0, 1.0), tol);
    for k in 1..=3_usize {
        let x = 2.0 * f64::from(u32::try_from(k).expect("k")) - 1.5;
        let slot = fin((x, x + 0.5), (1.0, 3.0), (0.5, 2.0), tol);
        let (next, asked) = less(&plate, &slot, tol);
        let n = next.faces().count();
        assert_eq!(n, 6 + 5 * k, "step {k}: the plate's faces");
        // The faces left as they were: all but the top.
        let kept = n - 5 - 1;
        assert_eq!(
            asked,
            pairs(n) - pairs(kept),
            "step {k}: {n} faces, {kept} left as they were; asked {asked}"
        );
        plate = next;
    }
}

/// **A Boolean asks nothing of a solid it leaves as it was**: of two
/// slots, a cutter takes the top off the first; the second, untouched,
/// carries every pair, and the first asks those with its new top or a
/// wall the cut trimmed, all but its floor's own.
#[test]
fn a_solid_a_boolean_leaves_as_it_was_asks_nothing() {
    let tol = Tol::witness();
    let slots = asking(|| {
        let mut asm = Assembled::<f64>::new();
        for x in [0.5, 3.5] {
            asm.graft_finished(&fin((x, x + 0.5), (1.0, 3.0), (0.5, 2.0), tol), None, tol)
                .expect("a slot grafts");
        }
        topo::finish_assembled(asm, tol)
            .expect("the slots finish")
            .body
    })
    .0;
    let cutter = fin((0.0, 2.0), (0.0, 4.0), (1.5, 3.0), tol);
    let (cut, asked) = less(&slots, &cutter, tol);
    assert_eq!(cut.solids().count(), 2, "two slots");
    assert_eq!(
        asked,
        pairs(6) - pairs(1),
        "the cut slot's pairs but its floor's own"
    );
}

/// **The `⊔` graft asks nothing**: two finished bricks, one placed by a
/// motion, grafted and finished, carry every pair (an isometry keeps a
/// verdict).
#[test]
fn a_graft_of_finished_arrivals_asks_nothing() {
    let tol = Tol::witness();
    let a = fin((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let b = fin((0.0, 1.0), (0.0, 2.0), (0.0, 0.5), tol);
    let motion = geom_core::RigidMotion::rotation_then_translation(
        geom_core::UnitVec3::exact_z(),
        0.3,
        geom_core::Vec3::new(5.0, 0.0, 0.0),
    )
    .expect("a rigid motion");
    let (graft, asked) = asking(|| {
        let mut asm = Assembled::<f64>::new();
        asm.graft_finished(&a, None, tol).expect("a grafts");
        asm.graft_finished(&b, Some(motion), tol).expect("b grafts");
        topo::finish_assembled(asm, tol)
            .expect("the graft finishes")
            .body
    });
    assert_eq!(graft.solids().count(), 2, "two arrivals");
    assert_eq!(asked, 0, "the graft carries every pair");
}

/// **A moved leaf asks nothing** ([`topo::LeafBody::moved_by`]): its
/// image is finished again, its source's facts carried.
#[test]
fn a_moved_leaf_asks_nothing() {
    let tol = Tol::witness();
    let a = fin((0.0, 1.0), (0.0, 2.0), (0.0, 0.5), tol);
    let motion = geom_core::RigidMotion::rotation_then_translation(
        geom_core::UnitVec3::exact_y(),
        0.7,
        geom_core::Vec3::new(1.0, 2.0, 3.0),
    )
    .expect("a rigid motion");
    let finishes = topo::finishes_on_this_thread();
    let (moved, asked) = asking(|| {
        LeafBody::moved_by(&a, &topo::Isometry::Proper(motion), tol).expect("the leaf moves")
    });
    assert_eq!(
        topo::finishes_on_this_thread() - finishes,
        1,
        "the image is finished again"
    );
    assert_eq!(moved.faces().count(), 6, "a brick");
    assert_eq!(asked, 0, "the image carries every pair");
}

/// **A cut by parts resting on each other carves each part and grafts
/// the material asking nothing** (`boolean/nary.rs`'s `carved`, the
/// graft in `boolean/material.rs`): two bricks resting end to end and a
/// third standing apart, cut out of a plate. The carved parts and the
/// material's graft ask no pair; the fold of the resting two into one
/// box asks all its pairs but its two ends' own (the ends come from two
/// operands, so their pair is asked), and the cut asks the plate's
/// pairs with a new face or its trimmed top. The glued class's re-chart
/// (one face of a part re-described onto its record's carrier, read once
/// over the operation's operands) asks that face against its part's six.
#[test]
fn a_cut_by_resting_parts_carves_and_grafts_asking_nothing() {
    let tol = Tol::witness();
    let plate = fin((0.0, 8.0), (0.0, 4.0), (0.0, 1.0), tol);
    let parts = [(0.5, 1.5), (1.5, 2.5), (5.5, 6.0)].map(|x| fin(x, (1.0, 3.0), (0.5, 2.0), tol));
    let mut asm = Assembled::<f64>::new();
    for p in &parts {
        asm.graft_finished(p, None, tol).expect("a part grafts");
    }
    let tool = topo::finish_assembled(asm, tol)
        .expect("the parts finish")
        .body;
    assert!(
        !tool.records().rows().is_empty(),
        "two parts rest on each other"
    );
    let (cut, asked) = less(&plate, &tool, tol);
    let n = cut.faces().count();
    assert_eq!(n, 6 + 2 * 5, "two pockets");
    assert_eq!(
        asked,
        6 + (pairs(6) - 2) + (pairs(n) - pairs(5)),
        "the re-chart's, the fold's and the cut's pairs alone"
    );
}

/// A ⊔ graft of `parts`, finished.
fn grafted(parts: &[AtRestBody<f64>], tol: Tol) -> AtRestBody<f64> {
    let mut asm = Assembled::<f64>::new();
    for p in parts {
        asm.graft_finished(p, None, tol).expect("a part grafts");
    }
    topo::finish_assembled(asm, tol)
        .expect("the parts finish")
        .body
}

/// `a ∪ b`, a body, and the face pairs its finishes asked.
fn joined(a: &AtRestBody<f64>, b: &AtRestBody<f64>, tol: Tol) -> (AtRestBody<f64>, usize) {
    asking(|| match topo::union(a, b, tol) {
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("the union builds: {other:?}"),
    })
}

/// **A pair from two operands is asked** (row point 3): a brick and a
/// brick poking out of its side, united. Five faces of the first and
/// the far end of the second are kept; each kept face's own pair is
/// carried, and so is every pair of the first's five, but no pair of a
/// face of the first with the second's end, though each matches.
#[test]
fn a_pair_of_two_operands_faces_is_asked() {
    let tol = Tol::witness();
    let a = fin((0.0, 2.0), (0.0, 2.0), (0.0, 2.0), tol);
    let b = fin((1.0, 3.0), (0.5, 1.5), (0.5, 1.5), tol);
    let (u, asked) = joined(&a, &b, tol);
    let n = u.faces().count();
    assert_eq!(n, 11, "the brick and its five-faced stub");
    assert_eq!(
        asked,
        pairs(n) - pairs(5) - 1,
        "the first's five and the stub's end"
    );
}

/// **A pair of two solids of one operand is asked**: two blocks grafted
/// apart, then joined by a bar into one solid. Each block keeps five
/// faces and carries their pairs; no pair of one block's face with the
/// other's is carried, though both are faces of one operand.
#[test]
fn a_pair_of_two_solids_of_one_operand_is_asked() {
    let tol = Tol::witness();
    let blocks = grafted(
        &[
            fin((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
            fin((3.0, 4.0), (0.0, 1.0), (0.0, 1.0), tol),
        ],
        tol,
    );
    let bar = fin((0.5, 3.5), (0.25, 0.75), (0.25, 0.75), tol);
    let (u, asked) = joined(&blocks, &bar, tol);
    assert_eq!(u.solids().count(), 1, "the bar joins the blocks");
    let n = u.faces().count();
    assert_eq!(n, 16, "two blocks and the bar's four walls");
    assert_eq!(asked, pairs(n) - 2 * pairs(5), "each block's five, apart");
}

/// **A ⊔ of leaf arrivals asks nothing where the leaf is finished** (the
/// point scalars): the leaf is the finished body, its every fact held.
#[test]
fn a_graft_of_leaf_arrivals_asks_nothing() {
    let tol = Tol::witness();
    let a = fin((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let b = fin((2.0, 3.0), (0.0, 1.0), (0.0, 1.0), tol);
    let (graft, asked) = asking(|| {
        let mut asm = Assembled::<f64>::new();
        asm.graft_leaf(&a, None, tol).expect("a grafts");
        asm.graft_leaf(&b, None, tol).expect("b grafts");
        topo::finish_assembled(asm, tol)
            .expect("the graft finishes")
            .body
    });
    assert_eq!(graft.solids().count(), 2, "two arrivals");
    assert_eq!(asked, 0, "the graft carries every pair");
}

/// **A split carries each side's untouched cap**: a brick cut across its
/// middle; each side's four walls are trimmed and its section is new, and
/// its far cap's own pair is carried.
#[test]
fn a_split_carries_each_sides_untouched_cap() {
    let tol = Tol::witness();
    let brick = fin((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let plane = topo::test_support::split_plane(
        geom_core::Point3::new(0.0, 0.0, 0.5),
        geom_core::Vec3::new(0.0, 0.0, 1.0),
        tol,
    );
    let (split, asked) = asking(|| topo::split(&brick, &plane, tol).expect("the brick splits"));
    for side in [&split.above, &split.below] {
        assert_eq!(side.body().expect("material").faces().count(), 6, "a brick");
    }
    assert_eq!(
        asked,
        2 * (pairs(6) - 1),
        "each side but its cap's own pair"
    );
}

/// **A shell's outer faces carry** (the row's "Not verified"): a brick
/// opened at its top and shelled inward keeps its five outer faces as
/// they were, and every pair of them is carried; the inner faces and the
/// rim are new. The shell also asks its cavity, the brick's moved clone
/// of six faces, the verdict door's question before it grafts it
/// (`topo::shell`'s `cavity_embedded`), and the count holds that ask's
/// every pair too.
#[test]
fn a_shells_outer_faces_carry() {
    let tol = Tol::witness();
    let brick = fin((0.0, 2.0), (0.0, 2.0), (0.0, 2.0), tol);
    let top = brick
        .faces()
        .map(|(f, _)| f)
        .find(|&f| {
            matches!(brick.face_surface(f), Ok(topo::Surface::Plane { frame })
                if frame.origin().z == 2.0 && frame.axis().z.abs() == 1.0)
        })
        .expect("a top face");
    let (shelled, asked) =
        asking(|| topo::shell_open(&brick, 0.25, &[top], tol).expect("the brick shells"));
    let n = shelled.body.faces().count();
    assert_eq!(n, 11, "five outer faces, five inner and the rim");
    assert_eq!(
        asked,
        pairs(n) - pairs(5) + pairs(6),
        "every pair of the outer five carried; the cavity's six faces asked"
    );
}
