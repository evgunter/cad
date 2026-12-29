//! **Half a torus, cut again.** A plane through a torus's hole leaves two exact
//! ovals (`Spiric`) round the halves' flat faces. A block whose faces cross
//! such an oval cuts it where they meet, and a block with a face in the ovals'
//! own plane takes the ovals as lying in it, from either side of the plane.
//! Each volume is held to a sum that no kernel code computes.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Tol};
use sweep::Revolution;
use sweep::test_support::{arc_polygon, brick, revolved_about_y};
use topo::test_support::{finished, volume_at};
use topo::{AtRestBody, BooleanError, BooleanResult};

type Block = [(f64, f64); 3];

/// Where the torus is halved: the half is its part at `x > CUT`.
const CUT: f64 = 0.5;

/// The width a volume is asked at, in metres of mean displacement of its
/// boundary.
const WIDTH: f64 = 1e-4;

fn block([x, y, z]: Block, tol: Tol) -> AtRestBody<f64> {
    finished("the block", brick::<f64>(x, y, z, tol), tol)
}

/// The part at `x > CUT` of the torus of radii 2 and 1 about `y`.
fn half(tol: Tol) -> AtRestBody<f64> {
    let ring = arc_polygon(2, 1.0, Point2::new(2.0, 0.0));
    let torus = revolved_about_y(ring, Revolution::Full, tol);
    let torus = finished("the torus", torus, tol);
    let past = block([(CUT, 5.0), (-3.0, 3.0), (-5.0, 5.0)], tol);
    match topo::intersect(&torus, &past, tol) {
        Ok(BooleanResult::Body(half)) => half.body,
        other => panic!("the half: {other:?}"),
    }
}

/// How much of the half a block holds: over the ring's plane the torus is a
/// lens of half height `√(1 − (ρ − 2)²)`.
fn held([x, y, z]: Block) -> f64 {
    let (x, z) = ((x.0.max(CUT), x.1.min(3.0)), (z.0.max(-3.0), z.1.min(3.0)));
    if x.1 <= x.0 {
        return 0.0;
    }
    let n = 1200;
    let [dx, dz] = [x, z].map(|(lo, hi)| (hi - lo) / f64::from(n));
    let mut sum = 0.0;
    for i in 0..n {
        for j in 0..n {
            let (px, pz) = (
                x.0 + dx * (f64::from(i) + 0.5),
                z.0 + dz * (f64::from(j) + 0.5),
            );
            let square = 1.0 - (px.hypot(pz) - 2.0).powi(2);
            if square > 0.0 {
                let h = square.sqrt();
                sum += (h.min(y.1) - (-h).max(y.0)).max(0.0);
            }
        }
    }
    sum * dx * dz
}

fn volume_of(at: Block) -> f64 {
    at.iter().map(|(lo, hi)| hi - lo).product()
}

/// `got` holds `volume`, or nothing where that is none.
fn holds(what: &str, got: Result<BooleanResult<f64>, BooleanError>, volume: f64, tol: Tol) {
    match got {
        Ok(BooleanResult::Body(got)) => {
            let read = volume_at(what, &got.body, tol, WIDTH);
            let off = (read.volume - volume).abs();
            // The sum's own error, over the lens's upright rim.
            assert!(
                off <= read.volume_pad + 1e-4,
                "{what}: {off:e} off, pad {:e}",
                read.volume_pad
            );
        }
        // A sum less another leaves a rounding where nothing is left.
        Ok(BooleanResult::Empty) => {
            assert!(volume.abs() < 1e-9, "{what}: empty, not {volume}");
        }
        other => panic!("{what}: {other:?}"),
    }
}

const WHOLE: Block = [(CUT, 5.0), (-3.0, 3.0), (-5.0, 5.0)];

/// **A block whose faces cross the ovals cuts the half**, and the two parts are
/// the half between them. Red where the planar lane asks for a spline.
#[test]
fn a_block_across_the_ovals_cuts_the_half() {
    let tol = Tol::witness();
    let half = half(tol);
    let whole = held(WHOLE);
    for (what, at) in [
        ("level", [(-5.0, 5.0), (0.3, 3.0), (-5.0, 5.0)]),
        ("a corner", [(-5.0, 1.3), (0.3, 3.0), (-5.0, 5.0)]),
        ("across one oval", [(0.0, 1.3), (-3.0, 0.3), (1.7, 5.0)]),
    ] {
        let tool = block(at, tol);
        let (inside, own) = (held(at), volume_of(at));
        for (op, got, volume) in [
            ("less", topo::subtract(&half, &tool, tol), whole - inside),
            (
                "taken from",
                topo::subtract(&tool, &half, tol),
                own - inside,
            ),
            ("in", topo::intersect(&half, &tool, tol), inside),
            ("holding", topo::intersect(&tool, &half, tol), inside),
            ("and", topo::union(&half, &tool, tol), whole + own - inside),
            (
                "under",
                topo::union(&tool, &half, tol),
                whole + own - inside,
            ),
        ] {
            holds(&format!("the half {op} {what}"), got, volume, tol);
        }
    }
}

/// **An oval in the plane of a block's face is read from both its sides**: a
/// block on the far side of that plane holds none of the half and one on the
/// half's own side holds what the sum says, whether the ovals stand inside its
/// face, round it, or across its edges. Red where the oval's side of the block's
/// edge there is read as the other, or the edge's of the oval.
#[test]
fn a_block_flush_with_the_halfs_ovals_holds_what_is_on_its_side() {
    let tol = Tol::witness();
    let half = half(tol);
    let whole = held(WHOLE);
    let (inside, across, over) = (
        [(-0.3, 0.3), (1.7, 2.2)],
        [(-3.0, 0.3), (1.7, 5.0)],
        [(-3.0, 3.0), (0.0, 5.0)],
    );
    for (what, [y, z]) in [("inside", inside), ("across", across), ("over", over)] {
        for (side, x) in [("far", (-1.0, CUT)), ("own", (CUT, 1.3))] {
            let at = [x, y, z];
            let (tool, held) = (block(at, tol), held(at));
            holds(
                &format!("less, {side} side, {what}"),
                topo::subtract(&half, &tool, tol),
                whole - held,
                tol,
            );
            holds(
                &format!("in, {side} side, {what}"),
                topo::intersect(&half, &tool, tol),
                held,
                tol,
            );
            // Past an oval on the half's own side, the block first has a germ
            // along the oval, which no join reads yet:
            // `work/sectarms/a-brick-flush-on-a-seam-cut-in-one-torus-refuses-at-the-germ-frame.md`.
            if side == "far" || what == "inside" {
                holds(
                    &format!("in, the block first, {side} side, {what}"),
                    topo::intersect(&tool, &half, tol),
                    held,
                    tol,
                );
                holds(
                    &format!("the block less the half, {side} side, {what}"),
                    topo::subtract(&tool, &half, tol),
                    volume_of(at) - held,
                    tol,
                );
            }
        }
    }
    let past = block(WHOLE, tol);
    holds(
        "in its own cut",
        topo::intersect(&half, &past, tol),
        whole,
        tol,
    );
    holds(
        "less its own cut",
        topo::subtract(&half, &past, tol),
        0.0,
        tol,
    );
}

/// **A cut within the band of an oval's end is the right body or a refusal**:
/// at the ovals' far and near ends along `z`, where the half's plane section is
/// `√(ρ² − ¼)` for `ρ = 3` and `1`, and at their top and bottom, where the
/// plane touches the torus too. The cut stands 0, 0.5, 3 and 30 zeros to either
/// side of each.
#[test]
fn a_cut_that_grazes_an_oval_is_never_a_wrong_body() {
    let tol = Tol::witness();
    let half = half(tol);
    let whole = held(WHOLE);
    let zero = Band::linear(tol).unwrap().zero();
    let end = |rho: f64| (rho * rho - CUT * CUT).sqrt();
    type At = fn(f64) -> Block;
    let along_z: At = |c| [(-5.0, 5.0), (-3.0, 3.0), (c, 5.0)];
    let along_y: At = |c| [(-5.0, 5.0), (c, 3.0), (-5.0, 5.0)];
    let mut built = 0;
    for (end, at, c) in [
        ("far", along_z, end(3.0)),
        ("near", along_z, end(1.0)),
        ("top", along_y, 1.0),
        ("bottom", along_y, -1.0),
    ] {
        for n in [-30.0, -3.0, -0.5, 0.0, 0.5, 3.0, 30.0] {
            let at = at(c + n * zero);
            let (tool, inside) = (block(at, tol), held(at));
            for (op, got, volume) in [
                ("less", topo::subtract(&half, &tool, tol), whole - inside),
                ("in", topo::intersect(&half, &tool, tol), inside),
            ] {
                let what = format!("{op}, the {end} end, {n} zeros");
                let (volume_read, pad) = match &got {
                    Ok(BooleanResult::Body(got)) => {
                        let read = volume_at(&what, &got.body, tol, WIDTH);
                        (read.volume, read.volume_pad)
                    }
                    Ok(BooleanResult::Empty) => (0.0, 0.0),
                    Ok(other) => panic!("{what}: {other:?}"),
                    Err(_) => continue,
                };
                built += 1;
                let off = (volume_read - volume).abs();
                assert!(off <= pad + 1e-4, "{what}: {off:e} off, pad {pad:e}");
            }
        }
    }
    assert!(built >= 8, "{built} built");
}
