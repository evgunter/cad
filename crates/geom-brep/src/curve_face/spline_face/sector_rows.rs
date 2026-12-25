//! The sector at an end ([`super::Pair::sector`]): a line ending on the
//! rim of the full rational cylinder `x² + y² = 1`, `z ∈ [0, 1]`, at its
//! rim `z = 0`. Leaving the rim straight down it is tangent to the wall
//! there and runs off its side, and is cleared, on a crease of the chart
//! (the joint of two arcs) and off one. Leaving up along the wall, or up
//! into the cylinder, it departs to the face's side, and is never
//! cleared.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::FRAC_1_SQRT_2;

use geom::{Curve3, NurbsSurface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};

use super::{ChartMeeting, SplineFaceRefusal};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The full rational cylinder, `u` around it with creases at its arcs'
/// joints `u = ¼, ½, ¾` and its seam at `(1, 0, z)`, `v` up it.
fn cylinder() -> NurbsSurface<f64> {
    let ku = KnotVector::clamped(
        vec![
            0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
        ],
        2,
    )
    .unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let ring = [
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    let control = ring
        .into_iter()
        .flat_map(|(x, y)| [Point3::new(x, y, 0.0), Point3::new(x, y, 1.0)])
        .collect();
    let weights = (0..9)
        .flat_map(|i| {
            let w = if i % 2 == 0 { 1.0 } else { FRAC_1_SQRT_2 };
            [w, w]
        })
        .collect();
    NurbsSurface::new(ku, kv, control, weights).unwrap()
}

fn read(
    carrier: &Curve3<f64>,
    params: (f64, f64),
) -> Result<Vec<ChartMeeting<f64>>, SplineFaceRefusal> {
    crate::NurbsLane::<f64>::certified().chart_meetings(carrier, params, &cylinder(), band())
}

/// The line from the rim point at chart `u` (`v = 0`) along `dir`, read
/// from the rim, or toward it where `toward`.
fn from_rim(
    u: f64,
    dir: Vec3<f64>,
    toward: bool,
) -> Result<Vec<ChartMeeting<f64>>, SplineFaceRefusal> {
    let at = cylinder().eval(u, 0.0);
    if toward {
        read(
            &Curve3::line(at - dir * 0.5, geom::stated_direction(dir)),
            (0.0, 0.5),
        )
    } else {
        read(
            &Curve3::Line(geom::Line {
                origin: at,
                dir: geom::stated_direction(dir),
            }),
            (0.0, 0.5),
        )
    }
}

/// **A span leaving the rim tangent to the wall, off the face's side, is
/// cleared**, at either end of the span, on the crease at `u = ¼` (the
/// klein loop's arc joint) and between creases. Without the sector the
/// walk reads past the end along the wall and refuses.
#[test]
fn a_line_leaving_a_rim_tangent_and_away_from_the_face_is_cleared() {
    for u in [0.25, 0.125] {
        for toward in [false, true] {
            let dir = if toward {
                Vec3::unit_z()
            } else {
                -Vec3::unit_z()
            };
            let got = from_rim(u, dir, toward);
            assert!(
                matches!(got.as_deref(), Ok([])),
                "u = {u}, the rim the span's {}: cleared, got {got:?}",
                if toward { "end" } else { "start" }
            );
        }
    }
}

/// **A span leaving the rim to the face's side is never cleared**. Up
/// along the wall it lies on the face, and refuses. Up and into the
/// cylinder it leaves the wall at once, but on the face's side of the
/// rim, so the sector certifies nothing; on the crease no end's box can
/// read the end either, so it refuses, where a sector read the wrong way
/// round would clear it.
#[test]
fn a_line_leaving_a_rim_into_the_faces_side_is_not_cleared() {
    for u in [0.25, 0.125] {
        let got = from_rim(u, Vec3::unit_z(), false);
        assert!(
            matches!(got, Err(SplineFaceRefusal::Unsettled(_))),
            "u = {u}, up along the wall: a span lying on the face refuses, got {got:?}"
        );
    }
    let at = cylinder().eval(0.25, 0.0);
    let inward = Vec3::new(-at.x, -at.y, 1.0).normalize();
    let got = from_rim(0.25, inward, false);
    assert!(
        matches!(got, Err(SplineFaceRefusal::Unsettled(_))),
        "into the cylinder from the crease: refused, never cleared, got {got:?}"
    );
}

/// A hook extruded along `y ∈ [0, 10]` (`u`): in `xz` a cubic (`v`) that
/// leaves its rim `x = z = 0` straight up, curls over and comes down
/// past the rim's height within a few centimetres.
fn hook() -> NurbsSurface<f64> {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let curl = [(0.0, 0.0), (0.0, 0.02), (0.04, 0.02), (0.04, -0.04)];
    let control = [0.0, 10.0]
        .into_iter()
        .flat_map(|y| curl.map(|(x, z)| Point3::new(x, y, z)))
        .collect();
    NurbsSurface::new(ku, kv, control, vec![1.0; 8]).unwrap()
}

/// **A crossing within the sector's reach is the walk's, not the end's.**
/// The line leaves the hook's rim off its side, down and out, and the
/// hook comes down across it a few centimetres on. Read over the window,
/// the face's departure enclosure holds the hook's descent, so no sector
/// reaching the crossing certifies; read at the rim alone it would, and
/// the crossing would be dropped.
#[test]
fn a_crossing_within_the_sectors_reach_is_found() {
    let chart = hook();
    let out = Curve3::line(
        Point3::new(0.0, 5.0, 0.0),
        geom_core::UnitVec3::squared(Vec3::new(1.0, 0.0, -0.5)),
    );
    let got = crate::NurbsLane::<f64>::certified().chart_meetings(&out, (0.0, 2.0), &chart, band());
    let found = got.unwrap_or_else(|e| panic!("the crossing reads: {e:?}"));
    assert_eq!(found.len(), 1, "one crossing past the end: {found:?}");
    let m = found[0];
    assert!(
        (m.point - chart.eval(m.uv.0, m.uv.1)).norm() <= band().zero() && m.t > 0.03 && m.t < 0.06,
        "on the hook's descent, a few centimetres on: {m:?}"
    );
}

/// **An end at a corner of the chart reads its sector on either edge.**
/// A line leaves the hook's rim straight down at a corner of its chart,
/// where the rim `v = 0` meets an end edge `u = 0` or `u = 1` (`y = 0` or
/// `y = 10`), tangent to the hook's wall there and off its side. The end's
/// foot stands on both edges, and which reads nearer by a float is the
/// projection's rounding. The sector holds on the rim edge, not on the
/// end edge, so a walk that tried only the edge read nearest refused
/// where the foot landed a float inside the rim. Every edge is tried,
/// nearest first, and the span is cleared. (The klein bottle's rim
/// circles end at such a corner:
/// `work/oneround/the-tours-loop-to-bulb-union-refuses-since-the-loop-stops-landed.md`.)
#[test]
fn an_end_at_a_corner_of_the_chart_is_cleared_on_its_rim_edge() {
    let chart = hook();
    for y in [0.0, 10.0] {
        let down = Curve3::Line(geom::Line {
            origin: Point3::new(0.0, y, 0.0),
            dir: geom::stated_direction(-Vec3::unit_z()),
        });
        let got =
            crate::NurbsLane::<f64>::certified().chart_meetings(&down, (0.0, 0.5), &chart, band());
        assert!(
            matches!(got.as_deref(), Ok([])),
            "y = {y}: the corner the span starts at is cleared, got {got:?}"
        );
    }
}

/// The flat triangle `(0, 0), (1, 0), (1, 1)` in `z = 0`, its whole row
/// `u = 0` the one point at the origin: a loft's wall at a pinned corner.
fn fan() -> NurbsSurface<f64> {
    let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = [(0.0, 0.0), (0.0, 0.0), (1.0, 0.0), (1.0, 1.0)]
        .map(|(x, y)| Point3::new(x, y, 0.0))
        .to_vec();
    NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap()
}

/// **A span leaving a row that is one point, away from the face, is
/// cleared**, at either end of the span; one leaving along the face is not.
/// The two rims of a pinned circle's halves meet so. Without the sector
/// over the whole row there is no direction along the rim to read, and the
/// walk refuses at its floor.
#[test]
fn a_line_leaving_a_collapsed_row_away_from_the_face_is_cleared() {
    let read = |dir: Vec3<f64>, toward: bool| {
        let line = if toward {
            Curve3::line(Point3::origin() - dir * 0.5, geom::stated_direction(dir))
        } else {
            Curve3::line(Point3::origin(), geom::stated_direction(dir))
        };
        crate::NurbsLane::<f64>::certified().chart_meetings(&line, (0.0, 0.5), &fan(), band())
    };
    for toward in [false, true] {
        let way = |d: Vec3<f64>| if toward { -d } else { d };
        let away = read(way(Vec3::new(-0.8, 0.0, 0.6)), toward);
        assert!(matches!(away.as_deref(), Ok([])), "away: {away:?}");
        let flat = read(way(-Vec3::unit_x()), toward);
        assert!(
            matches!(flat.as_deref(), Ok([])),
            "in its plane, away: {flat:?}"
        );
        let on = read(way(Vec3::new(0.8, 0.6, 0.0)), toward);
        assert!(
            matches!(on, Err(SplineFaceRefusal::Unsettled(_))),
            "along the face: {on:?}"
        );
    }
}
