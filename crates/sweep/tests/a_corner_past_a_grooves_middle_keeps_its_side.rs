//! **A moved corner keeps its own side of a shallow groove**: a block with a
//! round groove aslant one edge, which crosses the edge into the groove and out
//! of it. Moved, the groove slides along the edge, past its own middle and past
//! the whole of itself, and each corner stays where the edge leaves the block it
//! left before. The moved body is held to the one drawn so and cut afresh.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::FRAC_PI_4;

use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3, WorkAllowance};
use sweep::test_support::{finished, prism_at};
use topo::{AtRestBody, Body, BooleanResult, ChartMove, ReplaceFaceError};

/// The block `[-0.5, 0]² × [-0.5, long]` less a rod of radius `r`, `depth` into
/// the face `y = 0`, whose axis leans `lean` from `z` towards `x` and passes over
/// the edge `x = y = 0` at `z = 0`.
#[derive(Clone, Copy, Debug)]
struct Grooved {
    r: f64,
    depth: f64,
    long: f64,
    lean: f64,
}

impl Grooved {
    /// It with every face `out` farther out, the rod's wall too.
    fn drawn(self, out: f64) -> AtRestBody<f64> {
        let tol = Tol::witness();
        let (a, b) = (-0.5 - out, out);
        let square = [(a, a), (b, a), (b, b), (a, b)].map(|(x, y)| (Point2::new(x, y), 0.0));
        let block = prism_at(square.to_vec(), a, 0.5 + self.long + 2.0 * out, tol);
        let r = self.r - out;
        let round = vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)];
        let rod = prism_at(round, -3.0, 6.0, tol);
        let over = Affine3::translation(Vec3::new(0.0, self.r - self.depth, 0.0));
        let lean = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), self.lean);
        // The rod's two seams off the groove.
        let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 0.3);
        let place = geom_core::test_support::rigid(&(over * lean * turn), tol);
        let rod = topo::transform_rigid(&rod, &place).unwrap();
        let (block, rod) = (finished("block", block, tol), finished("rod", rod, tol));
        match topo::subtract(&block, &rod, tol) {
            Ok(BooleanResult::Body(cut)) => cut.body,
            other => panic!("{self:?} out {out}: {other:?}"),
        }
    }

    /// Half the groove's width along the edge.
    fn half(self) -> f64 {
        (self.r * self.r - (self.r - self.depth).powi(2)).sqrt() / self.lean.sin().abs()
    }
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    let tol = Tol::witness();
    topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure
        .volume
}

/// `body` with each face moved out by what `by` gives for its surface.
fn moved(
    body: &AtRestBody<f64>,
    by: impl Fn(&geom::Surface<f64>) -> f64,
) -> Result<AtRestBody<f64>, ReplaceFaceError<f64>> {
    let tol = Tol::witness();
    let mut charts: Vec<(_, ChartMove<f64>)> = Vec::new();
    for (key, face) in body.faces() {
        if let Some((_, chart)) = charts.iter_mut().find(|(s, _)| *s == face.surface) {
            chart.faces.push(key);
            continue;
        }
        let distance = face.sense.signed(by(body.face_surface(key).unwrap()));
        let faces = vec![key];
        charts.push((face.surface, ChartMove { faces, distance }));
    }
    let moves: Vec<_> = charts.into_iter().map(|(_, chart)| chart).collect();
    let mut out: Body<f64> = (**body).clone();
    let band = Band::linear(tol).unwrap();
    topo::offset_surfaces_together(&mut out, &moves, band, tol, WorkAllowance::ONE)?;
    Ok(finished("the moved body", out, tol))
}

/// `got` weighs `want`, to rounding and to the band's share of a groove's area.
#[track_caller]
fn weighs(got: f64, want: f64, pose: &str) {
    let slack = 1e-12 + Tol::witness().eps() * 1e-2;
    assert!((got - want).abs() < slack, "{pose}: {got}, want {want}");
}

/// A groove 200 zeros deep (never under 2e-7 m, where rounding along so shallow
/// an edge parts a corner's own roots by more than a least ε), shelled by a wall that slides it short of its
/// middle, past it, and past the whole of it. Red where a corner's sense is read
/// as a product of two sines, or its side as a length times one.
#[test]
fn a_shallow_groove_shells_however_far_its_corners_slide() {
    let tol = Tol::witness();
    let block = Grooved {
        r: 1.0,
        depth: 200.0 * tol.eps().max(1e-9),
        long: 0.1,
        lean: FRAC_PI_4,
    };
    let body = block.drawn(0.0);
    let whole = volume(&body);
    for by in [0.5, 1.3, 2.5] {
        let t = by * block.half();
        let shell = topo::shell(&body, t, tol, WorkAllowance::ONE)
            .unwrap_or_else(|e| panic!("{by}: {e:?}"));
        weighs(
            volume(&shell.body),
            whole - volume(&block.drawn(-t)),
            &format!("{by}"),
        );
    }
}

/// Every face moved out as far as in, and the groove leaning either way, so that
/// each of its two corners is the one that slides over it.
#[test]
fn a_groove_moved_out_or_in_and_leaning_either_way_keeps_its_corners() {
    for (lean, out) in [(0.9, 1.3), (-0.9, 1.3), (0.9, -2.5), (-0.9, -2.5)] {
        let block = Grooved {
            r: 0.3,
            depth: 1e-4,
            long: 0.2,
            lean,
        };
        let out = out * block.half() * block.lean.tan().abs();
        let pose = format!("{block:?} out {out}");
        let got = moved(&block.drawn(0.0), |_| out).unwrap_or_else(|e| panic!("{pose}: {e:?}"));
        weighs(volume(&got), volume(&block.drawn(out)), &pose);
    }
}

/// **A corner that slides off its edge refuses**: the end comes in to
/// z = -0.02 and the groove goes out to z = 0.05, where the edge has no place
/// for it. Leaning the other way it goes in with the end, and stays on.
#[test]
fn a_corner_that_slides_off_its_edge_refuses() {
    let block = |lean| Grooved {
        r: 0.3,
        depth: 1e-4,
        long: 0.03,
        lean,
    };
    let out = -0.05;
    let moved_in = |block: Grooved| moved(&block.drawn(0.0), |_| out).map(|body| volume(&body));
    let along = block(FRAC_PI_4);
    weighs(moved_in(along).unwrap(), volume(&along.drawn(out)), "along");
    let refused = moved_in(block(-FRAC_PI_4));
    assert!(
        matches!(
            refused,
            Err(ReplaceFaceError::MovedCornersPass { .. } | ReplaceFaceError::CornerSection { .. })
        ),
        "{refused:?}"
    );
}

/// **A groove that took the block's corner goes on as one wall.** The groove
/// holds the corner of the face `y = 0`, and the side `x = 0` moves out by 0.11 m.
/// An offset moves a face and lets its neighbours run on to it, so the groove's
/// wall rises past the face it was cut into, on the side where that face ended;
/// the rod cut afresh would leave the block there. The volume is the block's,
/// and the wall's height over the face, `r - depth - √(r² - u²)` from the
/// groove's near rim on, over the end face's rectangle.
///
/// Each corner's search lands on its own crossing here: what the row holds is
/// that none is moved to the other.
#[test]
fn a_groove_over_the_blocks_corner_runs_on_as_the_side_moves_out() {
    let block = Grooved {
        r: 0.3,
        depth: 0.004,
        long: 0.016,
        lean: -1.1,
    };
    let out = 0.11;
    let side = |s: &geom::Surface<f64>| match s {
        geom::Surface::Plane { frame, .. }
            if frame.axis().x.abs() > 0.9 && frame.origin().x.abs() < 1e-9 =>
        {
            out
        }
        _ => 0.0,
    };
    let got = moved(&block.drawn(0.0), side).unwrap();
    let (sin, cos) = block.lean.sin_cos();
    let high = block.r - block.depth;
    let rim = -(block.r * block.r - high * high).sqrt();
    // The height's second integral in `u = x cos - z sin`, by Simpson's rule.
    let twice = |u: f64| {
        let n = 2000;
        let step = (u - rim).max(0.0) / f64::from(n);
        let at = |k: i32| {
            let t = rim + step * f64::from(k);
            (u - t) * (high - (block.r * block.r - t * t).sqrt())
        };
        let inner: f64 = (1..n).map(|k| f64::from(2 + 2 * (k % 2)) * at(k)).sum();
        (at(0) + inner + at(n)) * step / 3.0
    };
    let corner = |x: f64, z: f64| twice(x * cos - z * sin);
    let (x, z) = ((-0.5, out), (-0.5, block.long));
    let over =
        (corner(x.0, z.1) + corner(x.1, z.0) - corner(x.1, z.1) - corner(x.0, z.0)) / (cos * sin);
    let want = 0.5 * (x.1 - x.0) * (z.1 - z.0) + over;
    let got = volume(&got);
    assert!((got - want).abs() < 1e-8, "{got}, want {want}");
}

/// **A groove across a rod's rim keeps its corners past its middle, and past the
/// whole of it.** A rod of radius 0.1 lies on the end of one of radius 1, half a
/// metre off its middle and 2e-4 m deep, and cuts the rim on one side in a groove
/// 0.015 long. Every face moved, the rod's wall slides the rim along it. Three
/// edges meet at a corner: the rim, the end's straight one, and the two round
/// walls', which is fitted and has the groove's other crossing nearest the old
/// corner. Red where that one is read before the other two, and where a round
/// edge's crossing found by a search places no corner.
#[test]
fn a_groove_across_a_rods_rim_keeps_its_corners() {
    let tol = Tol::witness();
    let drawn = |out: f64| {
        let disc = |r: f64| vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)];
        let rod = prism_at(disc(1.0 + out), -1.0 - out, 1.0 + 2.0 * out, tol);
        let tool = prism_at(disc(0.1 - out), 0.7 + out, 3.0, tol);
        let lie = Affine3::translation(Vec3::new(0.5, 0.0, 0.1 - 2e-4))
            * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), 2.0 * FRAC_PI_4)
            * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 0.9);
        let place = geom_core::test_support::rigid(&lie, tol);
        let tool = topo::transform_rigid(&tool, &place).unwrap();
        let (rod, tool) = (finished("rod", rod, tol), finished("tool", tool, tol));
        match topo::subtract(&rod, &tool, tol) {
            Ok(BooleanResult::Body(cut)) => cut.body,
            other => panic!("out {out}: {other:?}"),
        }
    };
    let measured = |body: &AtRestBody<f64>| {
        let at = topo::test_support::pinned_resolution(tol);
        let read = topo::mass_properties(body, tol, at).unwrap().enclosure;
        (read.volume, read.volume_pad)
    };
    let body = drawn(0.0);
    for out in [0.0137, -0.0137, 0.0253] {
        let got = moved(&body, |_| out).unwrap_or_else(|e| panic!("out {out}: {e:?}"));
        let ((got, pad), (want, beside)) = (measured(&got), measured(&drawn(out)));
        assert!(
            (got - want).abs() < pad + beside + 1e-12,
            "out {out}: {got}, want {want}"
        );
    }
}
