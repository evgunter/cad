//! **Point inversion onto a spline surface, all answers**
//! (`NurbsSurface::invert_within`): every foot within a radius, on a
//! folded wall, at a closed wall's seam and on a wall cut into many
//! cells, where the one-seed projection answers one foot or the wrong
//! one.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{NurbsSurface, SurfaceInversionRefusal};
use geom_core::Point3;
use geom_core::spline::KnotVector;

/// A hairpin: the cubic profile from `(0, 0)` out along `x` and back to
/// `(0.3, gap)` above its start, extruded along `y`. Its two sheets stand
/// `gap` apart, far nearer than a step of the projection's seed grid.
fn folded_wall(gap: f64) -> NurbsSurface<f64> {
    let profile = [(0.0, 0.0), (3.0, 0.0), (1.5, gap), (0.3, gap)];
    let mut control = Vec::new();
    for (x, z) in profile {
        for y in [0.0, 1.0] {
            control.push(Point3::new(x, y, z));
        }
    }
    NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; 8],
    )
    .unwrap()
}

/// The whole unit cylinder over `z ∈ [0, 1]` in four rational quadratic
/// quarter arcs: closed along `u`, its seam the ruling at azimuth 0.
fn closed_wall() -> NurbsSurface<f64> {
    let w = core::f64::consts::FRAC_1_SQRT_2;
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
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for (j, (x, y)) in ring.into_iter().enumerate() {
        for z in [0.0, 1.0] {
            control.push(Point3::new(x, y, z));
            weights.push(if j % 2 == 1 { w } else { 1.0 });
        }
    }
    let ku = vec![
        0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
    ];
    NurbsSurface::new(
        KnotVector::clamped(ku, 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        weights,
    )
    .unwrap()
}

/// **On a folded wall the door answers the sheet the point is on, and
/// both sheets once the radius reaches the other.** A point of the upper
/// sheet at `u = 0.8`: the one-seed projection reads the lower sheet
/// (the row's own check). Within a hundredth of the gap the door answers
/// one foot, the point's own chart point. Within twice the gap it
/// answers two, the second on the lower sheet. The same holds with the
/// lower sheet's chart cut into 400 cells, which moves the seed grid and
/// nothing the door reads.
///
/// Red against: a discard on anything but the control hull (a cell's
/// centre farther than the radius drops the upper sheet's cell, whose
/// centre is across the fold), and the answer taken from the seed grid.
#[test]
fn a_folded_walls_point_is_answered_on_its_own_sheet() {
    let gap = 0.02;
    for dense in [0_u32, 400] {
        let base = folded_wall(gap);
        let add: Vec<f64> = (1..dense)
            .map(|i| 0.45 * f64::from(i) / f64::from(dense))
            .collect();
        let wall = if add.is_empty() {
            base
        } else {
            base.refine_knots_u(&add).unwrap()
        };
        let (u, v) = (0.8, 0.3);
        let p = wall.eval(u, v);
        let seeded = wall.project(p).unwrap();
        assert!(
            seeded.distance > 0.5 * gap,
            "the fixture ({dense} cuts): the seed grid's foot is on the far sheet, {:e} m off",
            seeded.distance
        );
        let near = wall.invert_within(p, 0.01 * gap).unwrap();
        assert!(near.unsettled.is_empty(), "every leaf settles");
        let [own] = near.feet.as_slice() else {
            panic!("{dense} cuts: one foot within a hundredth of the gap: {near:?}");
        };
        assert!(
            (own.u - u).abs() <= 1e-9 && (own.v - v).abs() <= 1e-9 && own.distance <= 1e-12,
            "{dense} cuts: the foot is the point's own chart point: {own:?}"
        );
        let wide = wall.invert_within(p, 2.0 * gap).unwrap();
        assert!(wide.unsettled.is_empty(), "every leaf settles");
        assert!(
            wide.feet.len() == 2
                && wide.feet.iter().any(|f| f.u > 0.5 && f.distance <= 1e-12)
                && wide
                    .feet
                    .iter()
                    .any(|f| f.u < 0.5 && f.distance > 0.5 * gap && f.distance <= gap),
            "{dense} cuts: both sheets within twice the gap: {wide:?}"
        );
    }
}

/// **At a closed wall's seam the door answers both chart points.** A
/// point of the seam ruling of the closed cylinder is the wall's point
/// at `u = 0` and at `u = 1`; a point a millimetre of arc past it is one
/// chart point, on the side it is on.
///
/// Red against: feet of one space point merged (the seam's two chart
/// points are one answer, and a path through the seam has one side).
#[test]
fn a_seam_point_is_answered_at_both_chart_points() {
    let wall = closed_wall();
    let on = wall
        .invert_within(Point3::new(1.0, 0.0, 0.5), 1e-9)
        .unwrap();
    let mut us: Vec<f64> = on.feet.iter().map(|f| f.u).collect();
    us.sort_by(f64::total_cmp);
    assert!(
        on.unsettled.is_empty() && us.len() == 2 && us[0] <= 1e-9 && us[1] >= 1.0 - 1e-9,
        "the seam point has two chart points: {on:?}"
    );
    for (azimuth, low) in [(1e-3_f64, true), (-1e-3, false)] {
        let p = Point3::new(azimuth.cos(), azimuth.sin(), 0.5);
        let beside = wall.invert_within(p, 1e-9).unwrap();
        let [foot] = beside.feet.as_slice() else {
            panic!("a point {azimuth} rad off the seam has one chart point: {beside:?}");
        };
        assert!(
            (foot.u < 0.5) == low && foot.distance <= 1e-12,
            "it is on its own side of the seam: {foot:?}"
        );
    }
}

/// **A point farther than the radius has no answer, and a radius that
/// is no length is refused.** The cylinder's axis point is a metre from
/// the wall everywhere: within half a metre nothing survives and nothing
/// is unsettled.
///
/// Red against: a leaf answered without the radius (Newton from any cell
/// reaches a foot a metre away).
#[test]
fn a_point_off_the_wall_has_no_foot_within_the_radius() {
    let wall = closed_wall();
    let off = wall
        .invert_within(Point3::new(0.0, 0.0, 0.5), 0.5)
        .unwrap();
    assert!(
        off.feet.is_empty() && off.unsettled.is_empty(),
        "nothing of the wall is within half a metre of its axis: {off:?}"
    );
    for radius in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(
            matches!(
                wall.invert_within(Point3::new(1.0, 0.0, 0.5), radius),
                Err(SurfaceInversionRefusal::Radius { .. })
            ),
            "a radius of {radius} is refused"
        );
    }
}
