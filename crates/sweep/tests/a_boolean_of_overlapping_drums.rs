//! **A cut by an assembly of overlapping round pieces cuts by their
//! material** (DESIGN `[operations.operators]`; `crates/topo/README.md`,
//! `[topo.cut-material]`, `[topo.body-material]`): two drums that cross, a
//! drum and a bar through it, and two drums side by side that share a lens,
//! held to closed forms. The planar
//! rows are `topo`'s `a_boolean_of_overlapping_solids`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::cavity::brick;
use crate::common::germ_pair::{cyl, spin};
use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Point3, Tol, Vec3};
use sweep::test_support::finished;
use topo::{AtRestBody, BooleanError, BooleanOp, BooleanResult, Censused, Operand, SweepStrategy};

/// `⊔` of `pieces`.
fn assembled(pieces: &[&AtRestBody<f64>]) -> AtRestBody<f64> {
    censused(pieces).body
}

/// `⊔` of `pieces`, with what its census found between them.
fn censused(pieces: &[&AtRestBody<f64>]) -> Censused<f64> {
    let tol = Tol::witness();
    let mut all = topo::Assembled::<f64>::new();
    for piece in pieces {
        all.graft_finished(piece, None, tol)
            .expect("a piece grafts");
    }
    topo::finish_assembled(all, tol)
        .unwrap_or_else(|e| panic!("the `⊔` finishes: {:?}", e.as_slice()))
}

/// The solids of `a op tool`, their shells and their volume.
fn built(
    what: &str,
    op: BooleanOp,
    a: &AtRestBody<f64>,
    tool: &AtRestBody<f64>,
) -> (Vec<usize>, f64) {
    let tol = Tol::witness();
    match topo::boolean_op_with(op, a, tool, SweepStrategy::Realized, tol) {
        Ok(BooleanResult::Empty) => (Vec::new(), 0.0),
        Ok(BooleanResult::Body(out)) => (
            out.body.solids().map(|(_, s)| s.shells.len()).collect(),
            topo::test_support::volume_at(what, &out.body, tol, 1e-6).volume,
        ),
        Err(e) => panic!("{what}: refused: {e:?}"),
    }
}

fn block(lo: [f64; 3], hi: [f64; 3]) -> AtRestBody<f64> {
    let at = |p: [f64; 3]| Point3::new(p[0], p[1], p[2]);
    finished("a block", brick(at(lo), at(hi)), Tol::witness())
}

/// The drum about `z` of radius `r` over `[-half, half]`, moved by `by`.
fn drum(r: f64, half: f64, by: Vec3<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let moved = topo::transform_rigid(
        &cyl(r, half),
        &geom_core::test_support::rigid(&Affine3::translation(by), tol),
    )
    .unwrap();
    finished("a drum", moved, tol)
}

/// **Blocks inside one of two crossed drums alone** are cut away whole and
/// met whole. Red where a point is asked of both drums' faces at once.
#[test]
fn a_block_inside_one_of_two_crossed_drums_is_cut_away_and_met_whole() {
    let tol = Tol::witness();
    let up = finished("the first drum", cyl(0.5, 1.5), tol);
    let across = spin(&cyl(0.4, 1.5), Vec3::unit_x(), FRAC_PI_2);
    let across = finished("the second", across, tol);
    for pieces in [[&up, &across], [&across, &up]] {
        let tool = assembled(&pieces);
        // In the upright drum past the other, and in the other past it.
        for lo in [[-0.1, -0.1, 0.6], [-0.1, 0.6, -0.1], [-0.1, -0.8, -0.1]] {
            let inner = block(lo, lo.map(|x| x + 0.2));
            let cut = built("an inner block cut", BooleanOp::Subtract, &inner, &tool);
            assert_eq!(cut, (Vec::new(), 0.0), "{lo:?}: nothing is left");
            let (shells, volume) = built("an inner block met", BooleanOp::Intersect, &inner, &tool);
            assert_eq!(shells, [1], "{lo:?}: met whole");
            assert!((volume - 0.008).abs() < 1e-6, "{lo:?}: {volume}");
        }
    }
}

/// A drum and a bar through its middle, drilled through a cube.
#[test]
fn a_cut_by_a_drum_and_a_bar_through_it_drills_their_material() {
    let tol = Tol::witness();
    let (r, h) = (0.5, 0.2_f64);
    let drum = finished("the drum", cyl(r, 1.5), tol);
    let bar = block([-1.5, -h, -0.3], [1.5, h, 0.3]);
    let cube = block([-1.0; 3], [1.0; 3]);
    // The drum's cross-section within `h` of its middle.
    let strip = 2.0 * (h * (r * r - h * h).sqrt() + r * r * (h / r).asin());
    let want = 8.0 - (2.0 * PI * r * r + 0.6 * (2.0 * 2.0 * h - strip));
    for pieces in [[&drum, &bar], [&bar, &drum]] {
        let (shells, volume) = built(
            "the drilled cube",
            BooleanOp::Subtract,
            &cube,
            &assembled(&pieces),
        );
        assert_eq!(shells, [1], "one solid of one shell");
        assert!((volume - want).abs() < 1e-5, "{volume} against {want}");
    }
}

/// Two drums side by side, sharing a lens, drilled through a plate.
#[test]
fn a_cut_by_drums_that_share_a_lens_drills_their_material() {
    let (r, d) = (0.5, 0.6_f64);
    let tool = assembled(&[
        &drum(r, 1.0, Vec3::new(0.0, 0.0, 0.0)),
        &drum(r, 1.0, Vec3::new(d, 0.0, 0.0)),
    ]);
    let plate = block([-1.0, -1.0, -0.25], [2.0, 1.0, 0.25]);
    let lens = 2.0 * r * r * (d / (2.0 * r)).acos() - 0.5 * d * (4.0 * r * r - d * d).sqrt();
    let want = 0.5 * (6.0 - (2.0 * PI * r * r - lens));
    let (shells, volume) = built("the drilled plate", BooleanOp::Subtract, &plate, &tool);
    assert_eq!(shells, [1], "one solid of one shell");
    assert!((volume - want).abs() < 1e-5, "{volume} against {want}");
}

/// **Crossed drums cut and met solid by solid** (`crates/topo/README.md`,
/// `[topo.by-solid]`): a slab through both leaves two ends of each, and a
/// block in the crossing hollows each and is met once with each. Each run is
/// held to its own drum's closed form.
#[test]
fn crossed_drums_are_cut_and_met_each_by_itself() {
    let tol = Tol::witness();
    let up = finished("the first drum", cyl(0.5, 1.5), tol);
    let across = spin(&cyl(0.4, 1.5), Vec3::unit_x(), FRAC_PI_2);
    let across = finished("the second", across, tol);
    let drums = assembled(&[&up, &across]);
    let solids: Vec<_> = drums.solids().map(|(solid, _)| solid).collect();
    let whole = [PI * 0.25 * 3.0, PI * 0.16 * 3.0];
    let slab = block([-2.0, -2.0, 0.05], [2.0, 2.0, 0.25]);
    // A disc's area between its centre and a chord `h` from it.
    let to = |r: f64, h: f64| h * (r * r - h * h).sqrt() + r * r * (h / r).asin();
    let through = [PI * 0.25 * 0.2, 3.0 * (to(0.4, 0.25) - to(0.4, 0.05))];
    let core = block([-0.1; 3], [0.1; 3]);
    let less = |x: [f64; 2]| [whole[0] - x[0], whole[1] - x[1]];
    // The shells of each solid that a drum's run leaves.
    let rows: [(&str, _, _, &[usize], [f64; 2]); 4] = [
        (
            "cut by the slab",
            BooleanOp::Subtract,
            &slab,
            &[1, 1],
            less(through),
        ),
        (
            "met with the slab",
            BooleanOp::Intersect,
            &slab,
            &[1],
            through,
        ),
        (
            "cut by the core",
            BooleanOp::Subtract,
            &core,
            &[2],
            less([0.008; 2]),
        ),
        (
            "met with the core",
            BooleanOp::Intersect,
            &core,
            &[1],
            [0.008; 2],
        ),
    ];
    for (what, op, tool, shells, want) in rows {
        let out = topo::boolean_by_solid(op, &drums, tool, SweepStrategy::Realized, tol)
            .unwrap_or_else(|e| panic!("{what}: refused: {e:?}"));
        let read: Vec<_> = out.runs.iter().map(|run| run.solids[0].clone()).collect();
        assert_eq!(
            read,
            [vec![solids[0]], vec![solids[1]]],
            "{what}: a run a drum"
        );
        for (run, want) in out.runs.iter().zip(want) {
            let body = run.left.body();
            let left: Vec<usize> = body.solids().map(|(_, s)| s.shells.len()).collect();
            assert_eq!(left, shells, "{what}");
            let volume = topo::test_support::volume_at(what, body, tol, 1e-6).volume;
            assert!(
                (volume - want).abs() < 1e-5,
                "{what}: {volume} against {want}"
            );
        }
        let all = out.assembled.expect("something is left");
        assert_eq!(all.solids().count(), 2 * shells.len(), "{what}: their ⊔");
    }
}

/// A post of radius `r` standing on a plate, and a bar that overlaps the plate
/// away from it.
fn post_on_a_plate(r: f64) -> AtRestBody<f64> {
    assembled(&[
        &block([-1.0, -1.0, -0.5], [1.0, 1.0, 0.0]),
        &drum(r, 0.5, Vec3::new(0.0, 0.0, 0.5)),
        &block([0.7, -2.0, -0.4], [0.9, 2.0, -0.1]),
    ])
}

/// **A record between two pieces that the carry cannot read refuses the
/// Boolean by solid, and is not dropped**: a round hole through a post and the
/// plate it stands on, which two runs cut, leaves a circle on their rest, and
/// no reading yet confirms a circle that lies in a plane
/// (`work/heldrecords/a-curved-edge-lying-in-a-face-is-recorded-by-its-ends-alone.md`).
/// A square hole builds. When that row lands, so does the round one: hold it
/// then to the square one's asserts.
#[test]
fn a_hole_through_a_post_and_its_plate_keeps_their_rest_or_refuses() {
    let tol = Tol::witness();
    let both = post_on_a_plate(0.4);
    let cut = |tool: &AtRestBody<f64>| {
        topo::boolean_by_solid(
            BooleanOp::Subtract,
            &both,
            tool,
            SweepStrategy::Realized,
            tol,
        )
    };
    let square = cut(&block([-0.1, -0.1, -1.0], [0.1, 0.1, 2.0])).expect("a square hole");
    assert_eq!(square.runs.len(), 3);
    let all = square.assembled.expect("a body");
    let records = topo::FinishedBody::records(&all);
    let faces = |c| matches!(c, topo::Cell::Face(_));
    let rests = records.rows().iter();
    let rests = rests.filter(|row| row.record.cells().into_iter().all(faces));
    assert_eq!(rests.count(), 1, "{records:?}");
    assert!(square.unread.is_empty(), "{:?}", square.unread);
    let round = cut(&drum(0.1, 2.0, Vec3::new(0.0, 0.0, 0.0))).map(drop);
    assert!(
        matches!(round, Err(BooleanError::CarryRefused { .. })),
        "{round:?}"
    );
}

/// **What the gate cannot read between two runs is said**: a shaft in a bore of
/// its own radius, which no reading at rest parts, cut across. Each is cut by
/// itself, and how the rims that the cut made stand to each other is not
/// decided.
#[test]
fn a_cut_across_a_shaft_in_its_bore_says_what_it_did_not_read() {
    let tol = Tol::witness();
    let around = block([-1.0, -1.0, 0.0], [1.0, 1.0, 1.0]);
    let bore = drum(0.3, 1.0, Vec3::new(0.0, 0.0, 0.5));
    let sweep = SweepStrategy::Realized;
    let Ok(BooleanResult::Body(ring)) =
        topo::boolean_op_with(BooleanOp::Subtract, &around, &bore, sweep, tol)
    else {
        panic!("a block with a bore");
    };
    let shaft = drum(0.3, 0.5, Vec3::new(0.0, 0.0, 0.5));
    let both = assembled(&[&ring.body, &shaft]);
    let half = block([0.05, -3.0, -1.0], [3.0, 3.0, 2.0]);
    let runs = topo::boolean_by_solid(BooleanOp::Subtract, &both, &half, sweep, tol)
        .expect("each is cut by itself");
    assert_eq!(runs.runs.len(), 2);
    assert!(!runs.unread.is_empty(), "nothing is said");
}

/// **A Boolean by solid settles how the pieces that it joins meet, or refuses**
/// (DESIGN `[topology.tiers]`), as the pair Boolean does: two balls that kiss,
/// where no record says so, joined by a bar over both, and cut out of a block.
/// Clear of each other, both build.
#[test]
fn a_boolean_by_solid_refuses_to_join_pieces_whose_touch_nothing_states() {
    let tol = Tol::witness();
    let ball = |x: f64| {
        let at = Vec3::new(x, 0.0, 0.0);
        finished(
            "a ball",
            sweep::test_support::ball_poled_z_at(0.4, at, tol),
            tol,
        )
    };
    let bar = block([-0.2, -0.1, 0.2], [1.0, 0.1, 0.6]);
    let around = block([-2.0; 3], [2.0; 3]);
    for (gap, kiss) in [(0.0, true), (0.01, false)] {
        let two = assembled(&[&ball(0.0), &ball(0.8 + gap)]);
        for (what, op, a, b, side) in [
            ("a union", BooleanOp::Union, &two, &bar, Operand::A),
            ("a cut", BooleanOp::Subtract, &around, &two, Operand::B),
        ] {
            let sweep = SweepStrategy::Realized;
            let by_solid = topo::boolean_by_solid(op, a, b, sweep, tol).map(drop);
            let pair = topo::boolean_op_with(op, a, b, sweep, tol).map(drop);
            for (door, end) in [("by solid", by_solid), ("one run", pair)] {
                match end {
                    Ok(()) => assert!(!kiss, "{what}, {door}: built"),
                    Err(BooleanError::JoinedTouchUnsettled { operand, .. }) => {
                        assert!(kiss && operand == side, "{what}, {door}");
                    }
                    Err(e) => panic!("{what}, {door}, {gap}: {e:?}"),
                }
            }
        }
    }
}

/// **Round pieces that the census leaves undecided are cut out as they
/// stand**: two balls, a ball and a rod, two rods that cross, each pair inside
/// a block and set askew, so that their boxes meet. A direction along which one
/// ends where the other begins says that they hold nothing in common, and
/// their union is not asked.
///
/// Twelve ε apart, a gap that the faces' own error brings into the band, the
/// census leaves each pair open and each piece leaves a cavity. So does each
/// twenty ε apart, whatever the census makes of them. Tangent at a point, the two would be
/// two walls of one solid that touch where nothing states it, so the cut
/// refuses and names them (DESIGN `[topology.tiers]`). Red where every pair not
/// certified apart is united first: the union refuses the touch in its own
/// words.
#[test]
fn a_cut_by_round_pieces_near_each_other_leaves_a_cavity_each_unless_they_kiss() {
    let tol = Tol::witness();
    let block = block([-2.0; 3], [2.0; 3]);
    let of_a_ball = 4.0 / 3.0 * PI * 0.064;
    let of_a_rod = PI * 0.16 * 1.8;
    let ball = |d: f64| {
        let at = Vec3::new(d * 0.6_f64.cos(), d * 0.6_f64.sin(), 0.0);
        let ball = sweep::test_support::ball_poled_z_at(0.4, at, tol);
        finished("a ball", ball, tol)
    };
    let rod = drum(0.4, 0.9, Vec3::new(0.0, 0.0, 0.0));
    let across = |d: f64| {
        let lying = spin(&cyl(0.4, 0.9), Vec3::unit_x(), FRAC_PI_2);
        let by = Affine3::translation(Vec3::new(d, 0.0, 0.0));
        let by = geom_core::test_support::rigid(&by, tol);
        let beside = topo::transform_rigid(&lying, &by).unwrap();
        finished("a rod across", spin(&beside, Vec3::unit_z(), 0.6), tol)
    };
    for (gap, open) in [(0.0, true), (12.0, true), (20.0, false)] {
        let gap = gap * tol.eps();
        let d = 0.8 + gap;
        for (what, x, y, less) in [
            ("two balls", ball(0.0), ball(d), 2.0 * of_a_ball),
            (
                "a ball and a rod",
                ball(d),
                rod.clone(),
                of_a_ball + of_a_rod,
            ),
            ("two rods across", rod.clone(), across(d), 2.0 * of_a_rod),
        ] {
            for pieces in [[&x, &y], [&y, &x]] {
                let what = format!("{what}, {gap:e} apart");
                let tool = censused(&pieces);
                if open {
                    assert!(!tool.findings.is_empty(), "{what}: the census decides it");
                }
                let tool = tool.body;
                if gap > 0.0 {
                    let (shells, volume) = built(&what, BooleanOp::Subtract, &block, &tool);
                    assert_eq!(shells, [3], "{what}: two cavities");
                    assert!((volume - (64.0 - less)).abs() < 1e-5, "{what}: {volume}");
                    continue;
                }
                let sweep = SweepStrategy::Realized;
                let cut = topo::boolean_op_with(BooleanOp::Subtract, &block, &tool, sweep, tol);
                let Err(BooleanError::JoinedTouchUnsettled {
                    operand: Operand::B,
                    solids,
                    ..
                }) = cut
                else {
                    panic!("{what}: {cut:?}")
                };
                let both: Vec<_> = tool.solids().map(|(solid, _)| solid).collect();
                assert!(
                    both.iter().all(|s| solids.contains(s)),
                    "{what}: {solids:?}"
                );
            }
        }
    }
}
