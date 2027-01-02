//! **Point inversion onto a spline surface, all answers**
//! (`NurbsSurface::invert_within`): every foot within a radius, on a
//! folded wall, at a closed wall's seam and on a wall cut into many
//! cells, where the one-seed projection answers one foot or the wrong
//! one.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::test_support::walls::{
    apex_wall, closed_wall, flat_wall_of_cells, folded_wall, tent_wall,
};
use geom::{Along, SurfaceInversionRefusal, SurfaceProjection, SurfaceProjectionRun};
use geom_core::Point3;

/// The band these rows read a Newton run at, in metres.
const BAND: f64 = 1e-12;

/// A run read as a foot at [`BAND`], as `geom_brep::stopped_foot::foot`
/// reads one at a caller's band: its distance within the band, or every
/// free residual along the surface within it and every edge's fall into
/// the domain at most it.
fn foot(run: SurfaceProjectionRun<f64>) -> Option<SurfaceProjection<f64>> {
    let best = run.best?;
    let stationary = best.along.iter().all(|along| match along {
        Along::Free(r) => r.abs() <= BAND,
        Along::Edge(fall) => *fall <= BAND,
    });
    (best.distance <= BAND || stationary).then_some(best)
}

/// **On a folded wall the door answers the sheet the point is on, and
/// both sheets once the radius reaches the other.** A point of the upper
/// sheet at `u = 0.8`: the run from the nearest place of the seed
/// grid reads the lower sheet (the row's own check), and the projection,
/// which asks this door, the point's own. Within a hundredth of the gap the door answers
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
        let (su, sv) = wall.project_seed(p);
        let seeded = wall.project_from_seed(p, su, sv).best.unwrap();
        assert!(
            seeded.distance > 0.5 * gap,
            "the fixture ({dense} cuts): the seed grid's foot is on the far sheet, {:e} m off",
            seeded.distance
        );
        let projected = wall.project(p).best.unwrap();
        assert!(
            (projected.u - u).abs() <= 1e-9 && (projected.v - v).abs() <= 1e-9,
            "{dense} cuts: the projection is on the point's own sheet: {projected:?}"
        );
        let near = wall.invert_within(p, 0.01 * gap, foot).unwrap();
        assert!(near.unsettled.is_empty(), "every leaf settles");
        let [own] = near.feet.as_slice() else {
            panic!("{dense} cuts: one foot within a hundredth of the gap: {near:?}");
        };
        assert!(
            (own.u - u).abs() <= 1e-9 && (own.v - v).abs() <= 1e-9 && own.distance <= 1e-12,
            "{dense} cuts: the foot is the point's own chart point: {own:?}"
        );
        let wide = wall.invert_within(p, 2.0 * gap, foot).unwrap();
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
        .invert_within(Point3::new(1.0, 0.0, 0.5), 1e-9, foot)
        .unwrap();
    let mut us: Vec<f64> = on.feet.iter().map(|f| f.u).collect();
    us.sort_by(f64::total_cmp);
    assert!(
        on.unsettled.is_empty() && us.len() == 2 && us[0] <= 1e-9 && us[1] >= 1.0 - 1e-9,
        "the seam point has two chart points: {on:?}"
    );
    for (azimuth, low) in [(1e-3_f64, true), (-1e-3, false)] {
        let p = Point3::new(azimuth.cos(), azimuth.sin(), 0.5);
        let beside = wall.invert_within(p, 1e-9, foot).unwrap();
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
        .invert_within(Point3::new(0.0, 0.0, 0.5), 0.5, foot)
        .unwrap();
    assert!(
        off.feet.is_empty() && off.unsettled.is_empty(),
        "nothing of the wall is within half a metre of its axis: {off:?}"
    );
    for radius in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(
            matches!(
                wall.invert_within(Point3::new(1.0, 0.0, 0.5), radius, foot),
                Err(SurfaceInversionRefusal::Radius { .. })
            ),
            "a radius of {radius} is refused"
        );
    }
}

/// **A point of a wall is its own foot at every radius, and a wider
/// radius loses no foot.** A point of the hairpin's upper sheet has
/// three feet: itself, the lower sheet's point under it, and the fold's
/// tip, where the distance is stationary too. Within a radius that holds
/// the whole wall in one cell (3 and 5 metres) all three are answered.
///
/// Red against: a cell answered by wherever Newton lands from its centre
/// (from the whole wall's centre it runs to the tip, and the point's own
/// foot and the lower sheet's are lost with nothing unsettled), and a
/// cell cut only until it is no wider than the radius.
#[test]
fn an_on_wall_point_is_its_own_foot_at_every_radius() {
    let wall = folded_wall(0.02);
    let p = wall.eval(0.7, 0.5);
    let mut seen = 0;
    for r in [1e-8, 0.01, 0.1, 1.0, 3.0, 5.0] {
        let got = wall.invert_within(p, r, foot).unwrap();
        assert!(got.unsettled.is_empty(), "r = {r}: {got:?}");
        assert!(
            got.feet
                .iter()
                .any(|f| f.distance <= 1e-12 && (f.u - 0.7).abs() <= 1e-9),
            "r = {r}: the point is its own foot: {:?}",
            got.feet
        );
        assert!(
            got.feet.len() >= seen,
            "r = {r}: a wider radius lost a foot: {:?}",
            got.feet
        );
        seen = got.feet.len();
    }
    assert_eq!(seen, 3, "the point, the lower sheet under it and the tip");
}

/// **A point just off a wall whose chart collapses to an apex has its
/// one foot at every radius.** [`apex_wall`] is flat and its chart
/// degenerate toward the apex, so across the cell the squared distance's
/// Hessian in the chart keeps a positive first entry while its
/// determinant does not keep a sign. A point `4.4e-10` over the chart
/// point `(0.8306, 0.7269)` has the wall point under it for its one
/// foot, from the entry's radius to one that holds the wall.
///
/// Red against: the one-foot proof read on the Hessian's first entry
/// alone, without its determinant (the cell is "proved" to hold one
/// foot, Newton from its centre does not land in it, and the answer is
/// no foot with nothing unsettled).
#[test]
fn a_point_off_an_apex_wall_has_its_foot_at_every_radius() {
    let wall = apex_wall();
    let (u, v, h) = (0.8306, 0.7269, 4.4e-10);
    let on = wall.eval(u, v);
    let p = Point3::new(on.x, on.y, on.z + h);
    for r in [1e-8, 1e-3, 0.1, 0.5, 2.0] {
        let got = wall.invert_within(p, r, foot).unwrap();
        assert!(got.unsettled.is_empty(), "r = {r}: {got:?}");
        assert!(
            got.feet.iter().any(|f| (f.distance - h).abs() <= 1e-15
                && (f.u - u).abs() <= 1e-6
                && (f.v - v).abs() <= 1e-6),
            "r = {r}: the wall point under it is its foot: {:?}",
            got.feet
        );
    }
}

/// **A foot farther than the radius is no answer, though its cell is
/// read.** The lower sheet under a point of the upper one is a foot
/// `d` away. Within `0.99·d` the answer is the point alone; within
/// `1.01·d` it is both.
///
/// Red against: every foot Newton reaches kept (the lower sheet's cell
/// survives the discard at the smaller radius, its hull being nearer
/// than its foot).
#[test]
fn a_foot_past_the_radius_is_not_an_answer() {
    let wall = folded_wall(0.02);
    let p = wall.eval(0.8, 0.3);
    let both = wall.invert_within(p, 0.04, foot).unwrap();
    let d = both.feet.iter().map(|f| f.distance).fold(0.0_f64, f64::max);
    assert!(both.feet.len() == 2 && d > 0.01, "the fixture: {both:?}");
    let near = wall.invert_within(p, 0.99 * d, foot).unwrap();
    assert!(
        near.feet.len() == 1 && near.feet[0].distance <= 1e-12 && near.unsettled.is_empty(),
        "within less than the lower sheet's distance: {near:?}"
    );
    let far = wall.invert_within(p, 1.01 * d, foot).unwrap();
    assert_eq!(far.feet.len(), 2, "within more: {far:?}");
}

/// **Feet a ten-thousandth of the chart apart are two answers.** Over a
/// parabolic trough `z = x²`, a point on its axis a little past the
/// focus has three feet: the trough's bottom, where the distance is
/// greatest, and one either side of it, `2.5e-3` of the chart away.
///
/// Red against: feet merged within a thousandth of the chart (one or two
/// answers).
#[test]
fn feet_a_little_apart_in_the_chart_are_each_an_answer() {
    use geom::NurbsSurface;
    use geom_core::spline::KnotVector;
    // `z = x²` over `x ∈ [−1, 1]` as a quadratic, extruded along `y`.
    let mut control = Vec::new();
    for (x, z) in [(-1.0, 1.0), (0.0, -1.0), (1.0, 1.0)] {
        for y in [0.0, 1.0] {
            control.push(Point3::new(x, y, z));
        }
    }
    let wall = NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; 6],
    )
    .unwrap();
    // The feet beside the bottom are at `x² = h − ½`.
    let x0 = 5e-3_f64;
    let p = Point3::new(0.0, 0.5, 0.5 + x0 * x0);
    let got = wall.invert_within(p, 0.6, foot).unwrap();
    let mut us: Vec<f64> = got.feet.iter().map(|f| f.u).collect();
    us.sort_by(f64::total_cmp);
    assert!(
        got.unsettled.is_empty()
            && us.len() == 3
            && (us[0] - (0.5 - 0.5 * x0)).abs() <= 1e-5
            && (us[1] - 0.5).abs() <= 1e-5
            && (us[2] - (0.5 + 0.5 * x0)).abs() <= 1e-5,
        "three feet, {x0} apart in x: {got:?}"
    );
}

/// **A wall of many cells costs what survives, not what it has.** A flat
/// bicubic of 260 × 260 knot cells, more than the door's budget of
/// cells: a point of it has one foot within a small radius, and the
/// blocks of cells far from the point are discarded whole.
///
/// Red against: every knot cell restricted and counted (the budget is
/// spent before the first foot, after tens of seconds).
#[test]
fn a_wall_of_many_cells_is_answered_by_what_survives() {
    let wall = flat_wall_of_cells(260);
    let p = Point3::new(0.4321, 0.6789, 0.0);
    let got = wall.invert_within(p, 1e-8, foot).unwrap();
    let [foot] = got.feet.as_slice() else {
        panic!("one foot: {got:?}");
    };
    assert!(
        got.unsettled.is_empty()
            && foot.distance <= 1e-12
            && (foot.u - 0.4321).abs() <= 1e-9
            && (foot.v - 0.6789).abs() <= 1e-9,
        "{got:?}"
    );
}

/// **A foot on the line two cells share, or just past it, is answered in
/// few Newton runs**, whether a halving drew the line or a knot. A
/// biquadratic wall whose chart is sheared twenty to one, so that the cells
/// beside the foot's are not told from it by their hulls, and points on it
/// at `u = 1/8`, where every third halving draws a line, and at
/// `v = 5/16`, on a line of every fourth halving, or `1e-10` above it. The
/// second wall is the same surface with a knot in v at 5/16.
///
/// Red against: a proved cell whose Newton lands past its edge cut again
/// with nothing read of what the foot reached says of it (every neighbour
/// is cut down to the floor: 630 runs on the halving line, 1149 beside it
/// and 696 beside the knot), and only a foot on the cell's own side of a
/// knot line weighed (694 beside the knot). On the knot itself every
/// version takes 7.
#[test]
fn a_foot_beside_a_line_two_cells_share_is_answered_in_few_newton_runs() {
    use geom_core::spline::KnotVector;
    let shear = 20.0;
    let (u, line) = (0.125, 0.3125);
    let plain = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let knotted = vec![0.0, 0.0, 0.0, line, 1.0, 1.0, 1.0];
    for along_v in [plain.clone(), knotted] {
        // Each control point is the surface's blossom at two knots of each
        // direction: of `u + shear·v`, `v` and `(u + shear·v)²`.
        let pairs = |knots: &[f64]| -> Vec<(f64, f64)> {
            (1..knots.len() - 2)
                .map(|i| (knots[i], knots[i + 1]))
                .collect()
        };
        let control: Vec<_> = pairs(&plain)
            .into_iter()
            .flat_map(|(a, b)| {
                pairs(&along_v).into_iter().map(move |(c, d)| {
                    let (u, v) = (0.5 * (a + b), 0.5 * (c + d));
                    let square = a * b + shear * shear * c * d + 2.0 * shear * u * v;
                    Point3::new(u + shear * v, v, square / (2.0 * shear))
                })
            })
            .collect();
        let weights = vec![1.0; control.len()];
        let wall = geom::NurbsSurface::new(
            KnotVector::clamped(plain.clone(), 2).unwrap(),
            KnotVector::clamped(along_v.clone(), 2).unwrap(),
            control,
            weights,
        )
        .unwrap();
        for v in [line, line + 1e-10] {
            let runs = core::cell::Cell::new(0_u32);
            let got = wall
                .invert_within(wall.eval(u, v), 1e-8, |run| {
                    runs.set(runs.get() + 1);
                    foot(run)
                })
                .unwrap();
            let [own] = got.feet.as_slice() else {
                panic!("one foot: {got:?}");
            };
            assert!(
                got.unsettled.is_empty()
                    && own.distance <= BAND
                    && (own.u - u).abs() <= 1e-9
                    && (own.v - v).abs() <= 1e-9,
                "the point's own chart point: {got:?}"
            );
            assert!(
                runs.get() <= 200,
                "{} Newton runs at v = {v} over {along_v:?}",
                runs.get()
            );
        }
    }
}

/// **A foot reached on a crease says nothing of the piece on its other
/// side.** A quadratic wall creased at `u = 1/2`, its right half flat, and
/// a point with a foot on each piece: one on the crease, where the flat
/// half's distance is least, and a nearer one inside the left piece,
/// `2.8e-3` of the chart from the crease. Newton from a cell of the left
/// piece runs to the crease and is read there on the right one.
///
/// Red against: a run that ends on a crease taken for the one foot of the
/// cell on its lower side (the nearer foot is dropped, with nothing
/// unsettled).
#[test]
fn a_foot_reached_on_a_crease_hides_none_beside_it() {
    use geom_core::spline::KnotVector;
    let rows = [
        (-0.555_740_406_453_372_3, 0.213_024_831_926_361_46),
        (-1.200_619_780_640_997_3, 0.044_595_330_411_897_23),
        (0.0, 0.0),
        (0.5, 0.0),
        (1.0, 0.0),
    ];
    let wall = geom::NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        rows.iter()
            .flat_map(|&(x, z)| {
                [-0.012_420_862_614_009_098, 1.978_893_501_933_651_8].map(|y| Point3::new(x, y, z))
            })
            .collect(),
        vec![1.0; 10],
    )
    .unwrap();
    let p = Point3::new(0.0, 0.983_236_319_659_821_3, 0.350_970_367_930_714_84);
    let got = wall
        .invert_within(p, 0.371_992_553_857_106_06, foot)
        .unwrap();
    let on = |u: f64| got.feet.iter().find(|f| (f.u - u).abs() <= 1e-4);
    let (Some(crease), Some(beside)) = (on(0.5), on(0.497_212)) else {
        panic!("a foot on the crease and one beside it: {got:?}");
    };
    assert!(
        got.feet.len() == 2 && got.unsettled.is_empty() && beside.distance < crease.distance,
        "two feet, the nearer one beside the crease: {got:?}"
    );
}

/// **A foot clamped to a side is kept where Newton from its cell reached
/// another.** A quadratic wall creased at `u = 1/10`, ruled from `y = −0.8`
/// to `y = 1` with the ruling leant along x, and a point with two feet: one
/// on the side `v = 0` of the narrow piece, the nearer one inside the wide
/// piece.
///
/// Red against: the places a clamped foot can be left out of where a
/// cell's feet can lie (the foot on the side is dropped, with nothing
/// unsettled).
#[test]
fn a_foot_clamped_to_a_side_is_kept_beside_a_nearer_one() {
    use geom_core::spline::KnotVector;
    let rows = [
        (1.57, 0.96),
        (1.07, 1.17),
        (2.31, 0.0),
        (3.13, -0.02),
        (5.07, 1.24),
    ];
    let wall = geom::NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.1, 0.1, 1.0, 1.0, 1.0], 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        rows.iter()
            .flat_map(|&(x, z)| [Point3::new(x, -0.8, z), Point3::new(x - 5.5, 1.0, z)])
            .collect(),
        vec![1.0; 10],
    )
    .unwrap();
    let got = wall
        .invert_within(Point3::new(2.54, -0.8, 0.79), 1.0, foot)
        .unwrap();
    let on = |u: f64, v: f64| {
        got.feet
            .iter()
            .any(|f| (f.u - u).abs() <= 1e-6 && (f.v - v).abs() <= 1e-6)
    };
    assert!(
        got.feet.len() == 2 && on(0.087_668, 0.0) && on(0.700_096_2, 0.223_587_7),
        "the foot on the side and the one inside: {got:?}"
    );
}

/// **A foot on a crease is not read, and is not passed over in
/// silence.** A point above the ridge of a tent, nearer the ridge than
/// either panel's own foot of it: its foot is on the ridge, where the
/// distance is stationary on neither side. The door reads no foot and
/// reports the cells beside the ridge
/// (`work/sectarms/a-wall-image-refuses-a-carrier-along-a-crease-of-its-wall.md`).
/// On a panel, off the ridge, the foot is read.
///
/// Red against: a cell beside the ridge proved empty on its partial's
/// sign (no foot and nothing unsettled: the wall reads as farther than
/// the radius).
#[test]
fn a_foot_on_a_crease_is_reported_unsettled() {
    let wall = tent_wall(0.25);
    let above = Point3::new(0.5, 0.5, 0.25 + 1e-9);
    let got = wall.invert_within(above, 1e-8, foot).unwrap();
    assert!(
        got.feet.is_empty() && !got.unsettled.is_empty(),
        "the ridge's foot: {got:?}"
    );
    let on_panel = wall.eval(0.3, 0.5);
    let got = wall.invert_within(on_panel, 1e-8, foot).unwrap();
    assert!(
        got.feet.len() == 1 && got.unsettled.is_empty(),
        "a panel's foot: {got:?}"
    );
}

/// **A wall far longer than the radius, and no wider than it, is
/// answered.** A half cylinder of radius `r = 1.25e-11` m, a metre long,
/// and the point half a radius inside its arc at mid-length, read within
/// `r / 1.25`: one foot, on the arc's middle, half a radius away. Along
/// its length the chart tells cells apart no finer than a nanometre, a
/// hundred times the radius, and across it the wall is as wide as the
/// radius, so a cell is cut along each direction only while it runs
/// farther than the floor that way.
///
/// Red against: a cell at its floor only where its whole box is under
/// the floor (the strips a nanometre long are cut across down to the
/// chart's floor, and the door refuses on its budget); and a cell
/// settled wherever its Newton lands (the one foot is answered again
/// from each cell whose Newton runs to it, a rounding apart each time).
#[test]
fn a_wall_far_longer_than_the_radius_is_answered() {
    use geom_core::spline::KnotVector;
    let r = 1.25e-11_f64;
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for (x, y, w) in [
        (0.0, -r, 1.0),
        (r, -r, s),
        (r, 0.0, 1.0),
        (r, r, s),
        (0.0, r, 1.0),
    ] {
        for z in [0.0, 1.0] {
            control.push(Point3::new(x, y, z));
            weights.push(w);
        }
    }
    let wall = geom::NurbsSurface::new(ku, kv, control, weights).unwrap();
    let found = wall
        .invert_within(Point3::new(0.5 * r, 0.0, 0.5), r / 1.25, foot)
        .expect("the door answers");
    assert!(found.unsettled.is_empty(), "nothing unsettled: {found:?}");
    let [foot] = found.feet.as_slice() else {
        panic!("one foot: {found:?}")
    };
    assert!(
        (foot.u - 0.5).abs() < 1e-9
            && (foot.v - 0.5).abs() < 1e-9
            && (foot.distance / (0.5 * r) - 1.0).abs() < 1e-6,
        "the foot is the arc's middle, half a radius away: {foot:?}"
    );
}

/// A wall across `x ∈ [-1, 1]` and up `z ∈ [0, 1]`, its half-width and its
/// distance from the origin one quadratic of height through 1, `middle`
/// and 1: a barrel's.
fn barrel_wall(middle: f64) -> geom::NurbsSurface<f64> {
    use geom_core::spline::KnotVector;
    let rows = [(1.0, 0.0), (middle, 0.5), (1.0, 1.0)];
    geom::NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        [1.0, -1.0]
            .iter()
            .flat_map(|x| rows.map(|(w, z)| Point3::new(x * w, w, z)))
            .collect(),
        vec![1.0; 6],
    )
    .unwrap()
}

/// **A point on a wall's middle line is answered whichever way Newton
/// rounds it.** The line is `u = 1/2`, the first edge the chart is cut at.
/// On points a rounding or two off it the run ends an ulp across, where
/// only the cell on the point's own side holds the foot. Every point is
/// answered with one foot, its own, at heights inside a cell and at
/// `v = 1/2`, where four cells meet.
///
/// Red against: a floor cell proved to hold one foot held to its own edges
/// (each of these walls loses a point: its cell is reported, and no foot
/// answered).
#[test]
fn a_foot_newton_rounds_across_a_cells_edge_is_answered() {
    for (middle, v, m) in [(1.6, 0.12, 0), (1.55, 0.5, 1)] {
        let wall = barrel_wall(middle);
        for k in -2..=2 {
            let on = wall.eval(0.5, v);
            let ulp = (-55_f64).exp2();
            let p = Point3::new(
                on.x + f64::from(k) * ulp,
                on.y,
                on.z + f64::from(m) * 4.0 * ulp,
            );
            let read = wall.invert_within(p, 1e-8, foot).unwrap();
            let [one] = read.feet.as_slice() else {
                panic!("{middle}, {v}, {k}, {m}: one foot: {read:?}");
            };
            assert!(
                read.unsettled.is_empty()
                    && one.distance <= BAND
                    && (one.u - 0.5).abs() <= 1e-12
                    && (one.v - v).abs() <= 1e-12,
                "{middle}, {v}, {k}, {m}: the point's own foot: {read:?}"
            );
        }
    }
}

/// **How far outside its cell a run may end and still answer it.** The
/// point's foot is `5e-13` of the chart inside the cell past `u = 1/2`,
/// past `v = 1/2`, or past both, and the reading moves where each run
/// ended.
///
/// - Moved `1e-12` back, across the edge or across the corner, the
///   foot is the cell's, and is answered once.
/// - Where every run ends a millionth of the chart past its end, which is
///   more than the chart tells apart, the cell is reported.
/// - A run that ends just outside a cell that can still be cut answers
///   nothing of it, since the foot there may be the next cell's: with the
///   first run put just past the end of the chart, the foot is still the
///   point's own.
///
/// Red against: no slack at the floor, or slack along one direction only
/// (the first); a slack of half the chart (the second); the floor's slack
/// at every depth (the third).
#[test]
fn a_run_ends_in_its_cell_to_what_the_chart_tells_apart() {
    let wall = barrel_wall(1.6);
    let inside = 5e-13;
    let moved = |[du, dv]: [f64; 2]| {
        move |run| {
            foot(run).map(|f| SurfaceProjection {
                u: f.u + du,
                v: f.v + dv,
                ..f
            })
        }
    };
    for toward in [[1.0, 0.0], [0.0, 1.0], [-1.0, -1.0]] {
        let at = toward.map(|t| if t == 0.0 { 0.3 } else { 0.5 + t * inside });
        let p = wall.eval(at[0], at[1]);
        let near = wall
            .invert_within(p, 1e-8, moved(toward.map(|t| -1e-12 * t)))
            .unwrap();
        assert!(
            near.unsettled.is_empty()
                && near.feet.len() == 1
                && (near.feet[0].u - at[0]).abs() <= 2e-12
                && (near.feet[0].v - at[1]).abs() <= 2e-12,
            "{toward:?}: across the edge by less than the chart tells apart: {near:?}"
        );
    }
    let p = wall.eval(0.7, 0.3);
    let past = |run| foot(run).map(|f| SurfaceProjection { u: 1.0 + 1e-6, ..f });
    let far = wall.invert_within(p, 1e-8, past).unwrap();
    assert!(
        far.feet.is_empty() && !far.unsettled.is_empty(),
        "every run past the end of the chart: {far:?}"
    );
    // Flat, so the whole chart is one proved cell.
    let wall = barrel_wall(1.0);
    let p = wall.eval(0.3, 0.3);
    let first = std::cell::Cell::new(true);
    let read = wall
        .invert_within(p, 1e-8, |run| {
            let own = foot(run)?;
            let u = if first.replace(false) {
                1.0 + 1e-12
            } else {
                own.u
            };
            Some(SurfaceProjection { u, ..own })
        })
        .unwrap();
    assert!(
        read.unsettled.is_empty() && read.feet.len() == 1 && (read.feet[0].u - 0.3).abs() <= 1e-12,
        "past a cell that can still be cut: {read:?}"
    );
}
