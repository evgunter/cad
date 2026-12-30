//! **Two tall blocks side by side whose touching sides lean within ε are cut
//! across their seam as flush ones are.** The tool's edge crosses the seam at
//! half the height, so its foot runs over both sides at one point: whether the
//! sides are one carrier, whether their walls overlap and how the germs lie
//! round that point are each asked over what the faces run, and not over the
//! blocks' height.

#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Point3, Tol, Vec3};
use topo::splitting::split;
use topo::test_support::{finished, prism, prism_z, split_plane, volume_at};
use topo::{Assembled, AtRestBody, BooleanError, BooleanResult, SplitPart, finish_assembled};

/// Two blocks `height` tall, their sides on `x = 1.5` from `y = 1` to
/// `y = 1.5`, the second's leaning `lean` into the first at its far end;
/// whole, or cut back to `y = 1.4`.
fn blocks(height: f64, lean: f64, cut: bool) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let first = [(1.0, 1.0), (1.5, 1.0), (1.5, 1.5), (1.0, 1.5)];
    let second = [(1.5, 1.0), (2.0, 1.0), (2.0, 1.5), (1.5 - lean, 1.5)];
    let mut both = Assembled::<f64>::new();
    for section in [first, second] {
        let block = finished("a block", prism::<f64>(&section, height, tol).body, tol);
        both.graft_finished(&block, None, tol).expect("a solid");
    }
    let both = finish_assembled(both, tol).expect("two solids").body;
    if !cut {
        return both;
    }
    let plane = split_plane(Point3::new(0.0, 1.4, 0.0), Vec3::new(0.0, 1.0, 0.0), tol);
    match split(&both, &plane, tol).expect("cuts").below {
        SplitPart::Body(near) => near,
        SplitPart::Empty => panic!("the near half is a body"),
    }
}

/// The faces and the volume of what an operation built, or its refusal.
fn read(out: Result<BooleanResult<f64>, BooleanError>) -> Result<(usize, f64), BooleanError> {
    out.map(|out| match out {
        BooleanResult::Body(out) => {
            let volume = volume_at("the result", &out.body, Tol::witness(), 1e-6).volume;
            (out.body.faces().count(), volume)
        }
        BooleanResult::Empty => (0, 0.0),
    })
}

/// A prism with an edge 30 long either way over the seam at `bearing`
/// degrees, its foot at half the blocks' `height`.
fn tool(height: f64, bearing: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let (sin, cos) = bearing.to_radians().sin_cos();
    let (c, s) = (30.0 * cos, 30.0 * sin);
    let section = [(1.5 - c, 1.0 - s), (1.5 + c, 1.0 + s), (1.5 - s, 1.0 + c)];
    let tool = prism_z::<f64>(&section, 0.5 * height, 1.5 * height, tol).body;
    finished("the tool", tool, tol)
}

/// Blocks 2 tall, whose germs at 285° part in band over half the height, and by
/// no more than 0.9 ε over their own runs. The faces and the volume are the
/// flush blocks'.
#[test]
fn a_tool_over_the_seam_of_two_leaning_blocks_cuts_them() {
    let tol = Tol::witness();
    let cut = topo::subtract(&blocks(2.0, 0.9 * tol.eps(), false), &tool(2.0, 285.0), tol);
    let (faces, volume) = read(cut).expect("cuts");
    assert_eq!(faces, 14);
    // Over the foot, 1 high, the tool takes the first block's side of a line that
    // leaves the seam at 15° into the second, and keeps the rest.
    let wedge = 0.5 * 0.5 * 0.5 * 15.0_f64.to_radians().tan();
    let want = 1.0 - 0.25 - wedge;
    assert!((volume - want).abs() < 1e-5, "{volume}, {want}");
}

/// Both cuts at both bearings, on whole blocks and on blocks cut back.
#[test]
fn a_tool_over_the_seam_of_two_leaning_blocks_cuts_them_as_flush_ones() {
    let tol = Tol::witness();
    for height in [2.0, 20.0] {
        for (bearing, cut) in [(255.0, false), (255.0, true), (285.0, false), (285.0, true)] {
            let tool = tool(height, bearing);
            let cuts = |lean: f64| {
                let blocks = blocks(height, lean * tol.eps(), cut);
                [
                    read(topo::subtract(&blocks, &tool, tol)),
                    read(topo::intersect(&blocks, &tool, tol)),
                ]
                .map(|out| {
                    out.unwrap_or_else(|why| {
                        panic!("{height} tall, {bearing}°, cut {cut}, {lean} ε: {why:?}")
                    })
                })
            };
            let flush = cuts(0.0);
            for lean in [0.9, -0.9] {
                for (got, want) in cuts(lean).into_iter().zip(flush) {
                    let pose = format!("{height} tall, {bearing}°, cut {cut}, {lean} ε");
                    assert_eq!(got.0, want.0, "{pose}: faces");
                    let slack = 1e-9 + height * tol.eps();
                    assert!((got.1 - want.1).abs() < slack, "{pose}: {got:?}, {want:?}");
                }
            }
        }
    }
}
