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
