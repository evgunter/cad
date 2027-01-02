//! [`rises`] on splines written down by their control heights, and the slope of
//! [`climbs`].
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use geom::NurbsCurve3;
use geom_core::Tol;
use geom_core::spline::KnotVector;

pub(in crate::census) fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

pub(super) fn floor() -> Over<f64> {
    Over {
        origin: Point3::new(0.0, 0.0, 0.0),
        up: Vec3::new(0.0, 0.0, 1.0),
    }
}

/// A cubic over `breaks`, each inner one of multiplicity `inner`, its
/// control points a unit apart along x at `heights`, weighted.
fn curve(breaks: &[f64], inner: usize, heights: &[f64], weights: &[f64]) -> NurbsCurve3<f64> {
    let last = breaks.len() - 1;
    let knots = (breaks.iter().enumerate())
        .flat_map(|(i, &k)| std::iter::repeat_n(k, if i == 0 || i == last { 4 } else { inner }))
        .collect();
    let control = (heights.iter().enumerate())
        .map(|(i, &h)| Point3::new(i as f64, 0.0, h))
        .collect();
    NurbsCurve3::new(
        KnotVector::clamped(knots, 3).unwrap(),
        control,
        weights.to_vec(),
    )
    .unwrap()
}

pub(in crate::census) fn clears(c: &NurbsCurve3<f64>, span: (f64, f64)) -> bool {
    clears_from(
        curve_cells(c, span).unwrap(),
        c.eval(span.0).z.min(c.eval(span.1).z),
    )
}

/// Whether the cells clear, their ends nowhere below `ends`, and what they
/// say no point is below is within the band's zero.
fn clears_from(cells: Vec<Cell<f64>>, ends: f64) -> bool {
    let least = rises(cells, (floor(), ends), band());
    assert!(least.is_none_or(|h| h >= -band().zero()), "{least:?}");
    least.is_some()
}

/// The least height a curve can have off its ends is above the plane, or it
/// does not clear.
#[test]
fn a_spline_edge_clears_only_with_its_inside_above_the_plane() {
    let one = [1.0; 7];
    let bezier = |h: [f64; 4]| curve(&[0.0, 1.0], 1, &h, &one[..4]);
    let whole = (0.0, 1.0);
    assert!(clears(&bezier([0.0, 1.0, 1.0, 0.0]), whole), "an arch");
    assert!(
        clears(&bezier([0.0, 0.0, 1.0, 2.0]), whole),
        "level at its foot"
    );
    assert!(
        clears(&bezier([1.0, -0.2, 0.5, 1.0]), whole),
        "a dip that stays above, its control point below"
    );
    assert!(
        !clears(&bezier([0.0, -0.1, 1.0, 1.0]), whole),
        "down from its foot"
    );
    // (2t − 1)²: a touch in the middle.
    assert!(
        !clears(&bezier([1.0, -1.0 / 3.0, -1.0 / 3.0, 1.0]), whole),
        "a touch inside"
    );
    // The same curve, cut at its touch: the touch is an end of either half.
    let touch = bezier([1.0, -1.0 / 3.0, -1.0 / 3.0, 1.0]);
    assert!(
        clears(&touch, (0.0, 0.5)) && clears(&touch, (0.5, 1.0)),
        "to the touch"
    );
    assert!(!clears(&touch, (0.1, 0.75)), "past the touch");
}

/// A dip of any depth is no clear, and neither is a touch that the band
/// takes for one; a gap past the band is.
#[test]
fn a_dip_at_the_scale_of_the_band_is_no_clear() {
    let eps = Tol::witness().get().eps;
    // (2t − 1)² + `up`.
    let over = |up: f64| {
        let [end, mid] = [1.0 + up, up - 1.0 / 3.0];
        curve(&[0.0, 1.0], 1, &[end, mid, mid, end], &[1.0; 4])
    };
    for up in [-1e-6, -3.0 * eps, -0.5 * eps, 0.0, 0.5 * eps] {
        assert!(!clears(&over(up), (0.0, 1.0)), "{up:e} over the plane");
    }
    assert!(clears(&over(30.0 * eps), (0.0, 1.0)), "clear of it");
}

/// A crease is a least point that no derivative tells: of one whose two
/// sides both rise from the plane, neither side's rise answers for it.
#[test]
fn a_touch_at_a_crease_or_a_joint_is_no_clear() {
    let weights = [1.0; 7];
    let vee = curve(
        &[0.0, 0.5, 1.0],
        3,
        &[3.0, 2.0, 1.0, 0.0, 1.0, 2.0, 3.0],
        &weights,
    );
    assert!(!clears(&vee, (0.0, 1.0)), "a crease on the plane");
    assert!(clears(&vee, (0.0, 0.5)), "the crease its end");
    let above = curve(
        &[0.0, 0.5, 1.0],
        3,
        &[3.0, 2.0, 1.0, 0.1, 1.0, 2.0, 3.0],
        &weights,
    );
    assert!(clears(&above, (0.0, 1.0)), "a crease above it");
    let smooth = curve(
        &[0.0, 0.5, 1.0],
        3,
        &[3.0, 2.0, 0.0, 0.0, 0.0, 2.0, 3.0],
        &weights,
    );
    assert!(
        !clears(&smooth, (0.0, 1.0)),
        "level at a joint on the plane"
    );
}

/// The rise of a rational cell is its height's derivative times the squared
/// weight.
#[test]
fn a_rational_rise_is_the_heights_derivative() {
    let weights = [1.0, 0.4, 2.0, 0.7];
    let c = curve(&[0.0, 1.0], 1, &[0.2, 1.3, -0.4, 0.9], &weights);
    let cell = curve_cells(&c, (0.0, 1.0)).unwrap().remove(0);
    let (form, (n, m)) = Heights::of(&cell.patch, floor()).rise(true);
    assert_eq!((n, m), (6, 1));
    let bernstein = |c: &[f64], t: f64| {
        let p = c.len() - 1;
        let choose = |k: usize| (0..k).fold(1.0, |x, i| x * (p - i) as f64 / (i + 1) as f64);
        (c.iter().enumerate())
            .map(|(i, x)| x * choose(i) * t.powi(i as i32) * (1.0 - t).powi((p - i) as i32))
            .sum::<f64>()
    };
    let height = |t: f64| c.eval(t).z;
    for k in 1..10 {
        let t = f64::from(k) / 10.0;
        let step = 1e-5;
        let slope = (height(t + step) - height(t - step)) / (2.0 * step);
        let told = bernstein(&form, t) / bernstein(&weights, t).powi(2);
        assert!((told - slope).abs() < 1e-8, "at {t}: {told} for {slope}");
    }
}

/// The least of `c`'s height over a fine sample of `[0, 1]`.
fn sampled(c: &NurbsCurve3<f64>) -> f64 {
    (0..=100_000)
        .map(|k| c.eval(f64::from(k) / 1e5).z)
        .fold(f64::INFINITY, f64::min)
}

/// A curve of `cells` cubic cells that goes down by `fall` over each but the
/// last, and up to 0.3 over that.
fn stair(cells: usize, fall: f64, weight: f64) -> NurbsCurve3<f64> {
    let breaks: Vec<f64> = (0..=cells).map(|k| k as f64 / cells as f64).collect();
    let n = cells + 3;
    // Greville points: the control heights of a line are its heights there.
    let at = |i: usize| {
        let knot = |k: usize| breaks[k.saturating_sub(3).min(cells)];
        (knot(i + 1) + knot(i + 2) + knot(i + 3)) / 3.0
    };
    let heights: Vec<f64> = (0..n)
        .map(|i| {
            if i + 1 == n {
                0.3
            } else {
                -fall * cells as f64 * at(i)
            }
        })
        .collect();
    let weights: Vec<f64> = (0..n).map(|i| if i == 0 { 1.0 } else { weight }).collect();
    curve(&breaks, 1, &heights, &weights)
}

/// **A rise is read as a height, whatever the weights**: small weights scale
/// the rise's form down by their square, and a fall of many bands does not
/// pass for none.
#[test]
fn small_weights_hide_no_dip() {
    let z = band().zero();
    for weight in [0.3, 0.1, 0.05, 0.01] {
        for dip in [2.0, 10.0, 200.0] {
            let down = stair(2, dip * z, weight);
            let low = sampled(&down);
            assert!(low < -1.5 * z, "the premise: {:e}", low / z);
            assert!(
                !clears(&down, (0.0, 1.0)),
                "weight {weight}: {:e} zeros down",
                low / z
            );
        }
        assert!(
            clears(&stair(2, -1e-4, weight), (0.0, 1.0)),
            "weight {weight}: rising"
        );
    }
}

/// **The whole curve has one allowance**: a fall that each cell by itself
/// keeps within the band adds up over the cells, and is no clear.
#[test]
fn falls_within_the_band_do_not_add_up() {
    let z = band().zero();
    for cells in [4, 10, 50, 200] {
        for weight in [1.0, 0.05] {
            let down = stair(cells, 0.9 * z, weight);
            let low = sampled(&down);
            assert!(low < -1.5 * z, "the premise: {:e}", low / z);
            assert!(
                !clears(&down, (0.0, 1.0)),
                "{cells} cells of weight {weight}: {:e} zeros down",
                low / z
            );
            assert!(
                clears(&stair(cells, -1e-4, weight), (0.0, 1.0)),
                "{cells} cells of weight {weight} that rise"
            );
        }
    }
}

/// A fall beside an end is read from the height of that end.
#[test]
fn a_fall_is_read_from_where_its_end_is() {
    let z = band().zero();
    let falls = curve(&[0.0, 1.0], 1, &[0.0, -0.1 * z, 0.1, 0.3], &[1.0; 4]);
    let cells = || curve_cells(&falls, (0.0, 1.0)).unwrap();
    assert!(clears_from(cells(), 0.0), "a part of the band");
    assert!(
        !clears_from(cells(), -2.0 * z),
        "from an end below the band"
    );
}

/// A cubic chart of `cells` by `cells` cells with an open edge all round,
/// `height` at its control points' places.
fn net(cells: usize, height: impl Fn(f64, f64) -> f64) -> Vec<Cell<f64>> {
    let breaks: Vec<f64> = (0..=cells).map(|k| k as f64 / cells as f64).collect();
    let knots = || {
        let last = breaks.len() - 1;
        let knots = (breaks.iter().enumerate())
            .flat_map(|(i, &k)| std::iter::repeat_n(k, if i == 0 || i == last { 4 } else { 1 }))
            .collect();
        KnotVector::clamped(knots, 3).unwrap()
    };
    let n = cells + 3;
    let at = |i: usize| {
        let knot = |k: usize| breaks[k.saturating_sub(3).min(cells)];
        (knot(i + 1) + knot(i + 2) + knot(i + 3)) / 3.0
    };
    let control = (0..n * n)
        .map(|k| {
            let (u, v) = (at(k / n), at(k % n));
            Point3::new(u, v, height(u, v))
        })
        .collect();
    let chart = geom::NurbsSurface::new(knots(), knots(), control, vec![1.0; n * n]).unwrap();
    let patches = bezier_cells(&chart).unwrap();
    let along = |k: usize| {
        let side = |end: bool| if end { Side::End } else { Side::Smooth };
        [side(k == 0), side(k + 1 == cells)]
    };
    (patches.into_iter().enumerate())
        .map(|(k, patch)| {
            let ([ulo, uhi], [vlo, vhi]) = (along(k / cells), along(k % cells));
            Cell {
                patch,
                sides: [ulo, uhi, vlo, vhi],
            }
        })
        .collect()
}

/// **A fine net costs a wall nothing**: one that leaves the plane level at
/// its foot and rises throughout clears, though each cell beside the foot
/// rises by little; and one that falls by a part of the band over each cell
/// does not.
#[test]
fn a_fine_net_that_rises_from_a_level_foot_clears() {
    let z = band().zero();
    for cells in [2, 10, 50, 60] {
        let rise = net(cells, |u, _| 0.3 * u * u);
        assert!(clears_from(rise, 0.0), "{cells} cells along each side");
        let rise = net(cells, |u, v| 0.3 * v * v * (1.0 + u));
        assert!(clears_from(rise, 0.0), "{cells} cells, along the other");
        let falls = net(cells, |u, _| if u > 0.99 { 0.3 } else { -4.0 * z * u });
        assert!(!clears_from(falls, 0.0), "{cells} cells that fall");
    }
}

/// A descent of many zeros is no clear however small the weights that carry
/// it, inside one cell with no lower end.
#[test]
fn a_dip_on_uneven_weights_is_no_clear() {
    let eps = Tol::witness().get().eps;
    for (rest, heights) in [
        (0.01, [0.0, 240.0, -100.5, 122.756_216, -547.759_635, 20.0]),
        (
            1e-4,
            [0.0, 124_044.349, -35_061.087, 12_600.576, -56_605.365, 20.0],
        ),
    ] {
        let knots = [[0.0; 6], [1.0; 6]].concat();
        let control = (heights.iter().enumerate())
            .map(|(i, &h)| Point3::new(i as f64, 0.0, h * eps))
            .collect();
        let weights = [1.0, rest, rest, rest, rest, rest].to_vec();
        let c = NurbsCurve3::new(KnotVector::clamped(knots, 5).unwrap(), control, weights).unwrap();
        let least = (0..=4000).fold(f64::MAX, |z, k| z.min(c.eval(f64::from(k) / 4000.0).z));
        assert!(least < -100.0 * eps, "the premise: {least:e}");
        assert!(!clears(&c, (0.0, 1.0)), "{least:e} at weights 1 to {rest}");
    }
}

/// Each cell may fall by less than a zero, and many cells by more than the
/// band between them.
#[test]
fn a_descent_shared_among_cells_is_no_clear() {
    let eps = Tol::witness().get().eps;
    let (cells, q) = (50_usize, 9);
    let mut knots = vec![0.0; 3];
    knots.extend((1..cells).map(|i| i as f64));
    knots.extend([cells as f64; 3]);
    let last = cells as f64 - 1.0;
    let mut control = vec![];
    for i in 0..cells + 2 {
        let at = f64::midpoint(knots[i + 1], knots[i + 2]);
        for j in 0..=q {
            let height = match j {
                0 => 11.0 * at,
                9 => 30.0 * at.min(1.0),
                _ => -0.9 * at.min(last) + 2.0 * (at - last).max(0.0) * (last + 21.0),
            };
            control.push(Point3::new(at, j as f64, height * eps));
        }
    }
    let count = control.len();
    let across = [vec![0.0; q + 1], vec![1.0; q + 1]].concat();
    let chart = geom::NurbsSurface::new(
        KnotVector::clamped(knots, 2).unwrap(),
        KnotVector::clamped(across, q).unwrap(),
        control,
        vec![1.0; count],
    )
    .unwrap();
    let least = (0..=4 * cells)
        .flat_map(|a| (0..=20).map(move |b| (a as f64 / 4.0, f64::from(b) / 20.0)))
        .fold(f64::MAX, |z, (u, v)| z.min(chart.eval(u, v).z));
    assert!(least < -20.0 * eps, "the premise: {least:e}");
    let sides = sides_along(chart.knot_values_u(), [Side::End; 2]);
    let patches = bezier_cells(&chart).unwrap();
    assert_eq!(patches.len(), sides.len());
    let cells = (patches.into_iter().zip(sides))
        .map(|(patch, [ulo, uhi])| Cell {
            patch,
            sides: [ulo, uhi, Side::End, Side::End],
        })
        .collect();
    assert!(!clears_from(cells, 0.0), "{least:e}");
}

/// One Bézier cell of any degree with an end at either side, its heights in
/// zeros of the band.
pub(in crate::census) fn bezier(zeros: &[f64]) -> NurbsCurve3<f64> {
    let p = zeros.len() - 1;
    let knots = [vec![0.0; p + 1], vec![1.0; p + 1]].concat();
    let control = (zeros.iter().enumerate())
        .map(|(i, &h)| Point3::new(i as f64, 0.0, h * band().zero()))
        .collect();
    let weights = vec![1.0; p + 1];
    NurbsCurve3::new(KnotVector::clamped(knots, p).unwrap(), control, weights).unwrap()
}

/// **A control height read Zero is not nought**: a cell with several of them
/// between two that are far above can touch the plane there, in its middle or
/// after it has left its end.
#[test]
fn zeros_between_two_that_rise_are_no_clear() {
    let whole = (0.0, 1.0);
    let middle = [11.5, -0.95, -0.95, -0.95, -0.95, 11.5];
    let low = bezier(&middle).eval(0.5).z / band().zero();
    assert!(low.abs() < 1.0, "the premise: {low}");
    assert!(!clears(&bezier(&middle), whole), "a touch in the middle");
    // The same between two smooth sides, with no end near.
    let mut cells = curve_cells(&bezier(&middle), whole).unwrap();
    for cell in &mut cells {
        cell.sides = [Side::Smooth, Side::Smooth, Side::End, Side::End];
    }
    assert!(!clears_from(cells, 0.0), "with no end near");
    // Up from an end past the band, and back into it.
    let back = bezier(&[0.0, 60.0, -30.0, -4.0, 4.0, 4.0, 60.0]);
    let height = |k: i32| back.eval(f64::from(k) / 1e3).z / band().zero();
    let up = (0..300).map(height).fold(f64::NEG_INFINITY, f64::max);
    let down = (300..900).map(height).fold(f64::INFINITY, f64::min);
    assert!(up > 10.0 && down < 1.0, "the premise: {up}, then {down}");
    assert!(!clears(&back, whole), "up, and back");
}

/// **A curve that rises from its end comes back into the band only down to
/// another**: the far side an end, it is one that has to be on record.
#[test]
fn a_curve_that_comes_back_is_no_clear_short_of_an_end() {
    let c = bezier(&[0.0, 86.0, -0.95, -0.95, -0.89]);
    let height = |k: i32| c.eval(f64::from(k) / 1e3).z / band().zero();
    let up = (0..500).map(height).fold(f64::NEG_INFINITY, f64::max);
    assert!(up > 30.0, "the premise: {up}");
    assert!(clears(&c, (0.0, 1.0)), "from one end to the other");
    let mut cells = curve_cells(&c, (0.0, 1.0)).unwrap();
    cells[0].sides[1] = Side::Smooth;
    assert!(!clears_from(cells, 0.0), "to where the curve runs on");
}

/// **A fall is taken off the end's height, and what is left is read against
/// the band**: the cell falls by three quarters of a zero past its foot, which
/// is in the band from an end on the plane and not from one half a zero down.
#[test]
fn what_a_cell_may_fall_is_told_and_read() {
    let z = band().zero();
    let foot = bezier(&[0.0, 5.0, 4.75, 40.0]);
    let from = |ends: f64| {
        let cell = curve_cells(&foot, (0.0, 1.0)).unwrap().remove(0);
        cell.least((floor(), ends * z), band(), &mut Wanting::default())
    };
    let told = from(0.0).unwrap() / z;
    assert!((told + 0.75).abs() < 1e-6, "{told}");
    assert!(from(-0.5).is_none(), "one zero and a quarter down");
    let whole = curve_cells(&foot, (0.0, 1.0)).unwrap();
    let told = rises(whole, (floor(), 0.0), band()).unwrap() / z;
    assert!((told + 0.75).abs() < 1e-6, "{told}");
}

/// **Each way of clearing answers for a cell that no other does**, its sides
/// smooth but for an end where the way needs one.
#[test]
fn each_way_clears_a_cell_of_its_own() {
    let cell = |zeros: &[f64], low: Side| {
        let mut cell = curve_cells(&bezier(zeros), (0.0, 1.0)).unwrap().remove(0);
        cell.sides[..2].copy_from_slice(&[low, Side::Smooth]);
        cell
    };
    let clear = |cell: &Cell<f64>| {
        let least = cell.least((floor(), 0.0), band(), &mut Wanting::default());
        least.is_some()
    };
    for (way, zeros, from_end) in [
        ("High alone", &[30.0, 12.0, 11.0, 30.0][..], false),
        ("High from an end", &[0.0, -0.5, 6.0, 11.0], true),
        ("passed through", &[2.0, 6.0, 10.0, 14.0], false),
        ("down to an end", &[0.0, 5.0, 4.75, 40.0], true),
    ] {
        assert!(clear(&cell(zeros, Side::End)), "{way}, from an end");
        let without = clear(&cell(zeros, Side::Smooth));
        assert_eq!(without, !from_end, "{way}, with no end");
    }
}

/// **A fall that the band does not take for nought is no way down to an end**,
/// however high the end is: its heights are in band, though the end's less
/// the whole fall is on the plane.
#[test]
fn a_fall_of_a_few_zeros_from_a_high_end_is_no_clear() {
    let curve = bezier(&[12.0, 8.2, 40.0, 60.0]);
    let mut cell = curve_cells(&curve, (0.0, 1.0)).unwrap().remove(0);
    cell.sides[..2].copy_from_slice(&[Side::End, Side::Smooth]);
    let ends = (floor(), 12.0 * band().zero());
    let least = cell.least(ends, band(), &mut Wanting::default());
    assert!(least.is_none(), "{least:?}");
}

/// **A line within the band that crosses the wall from one end to another is
/// no clear**, though a touch at either end is on record: nor is a wall that
/// lies in the plane.
#[test]
fn a_line_or_an_area_on_the_plane_is_no_clear() {
    // `(2v − 1)²` at every `u`: on the plane along `v = 0.5`.
    let valley = net(1, |_, v| {
        if (v - 0.5).abs() > 0.4 {
            1.0
        } else {
            -1.0 / 3.0
        }
    });
    assert!(!clears_from(valley, 0.0), "a line");
    for cells in [1, 2, 3] {
        assert!(!clears_from(net(cells, |_, _| 0.0), 0.0), "{cells}, level");
    }
}

/// A coefficient that the band takes for nought is not nought: a cell whose
/// two sides are high and whose middle is on the plane touches it there.
#[test]
fn a_flat_foot_between_two_high_ends_is_no_clear() {
    let z = band().zero();
    for (p, high) in [(5_usize, 11.5), (7, 30.0), (9, 100.0)] {
        let heights: Vec<f64> = (0..=p)
            .map(|i| if i == 0 || i == p { high } else { -0.95 })
            .collect();
        let control = (heights.iter().enumerate())
            .map(|(i, &h)| Point3::new(i as f64, 0.0, h * z))
            .collect();
        let knots = [vec![0.0; p + 1], vec![1.0; p + 1]].concat();
        let c = NurbsCurve3::new(
            KnotVector::clamped(knots, p).unwrap(),
            control,
            vec![1.0; p + 1],
        )
        .unwrap();
        let low = sampled(&c);
        assert!(low < 0.0 && low > -z, "the premise: {:e}", low / z);
        assert!(!clears(&c, (0.0, 1.0)), "degree {p}: {:e} zeros", low / z);
    }
}

/// [`slope_near`] over the horizontal plane at `level`, `range` the part of the
/// carrier's axis that a face has.
pub(in crate::census) fn slope_over(
    surface: &Surface<f64>,
    level: f64,
    near: f64,
    range: impl Fn(Point3<f64>, Vec3<f64>) -> (f64, f64),
) -> f64 {
    let over = Over {
        origin: Point3::new(0.0, 0.0, level),
        up: Vec3::unit_z(),
    };
    slope_near(surface, over, near, range).unwrap()
}

/// Whether the chart over the net of `heights`, a unit apart along `x` and `y`
/// both, climbs.
fn chart_climbs(width: f64, height: impl Fn(f64) -> f64) -> bool {
    let control = (0..4)
        .flat_map(|i| (0..4).map(move |j| (f64::from(i) * width, f64::from(j) * width)))
        .map(|(x, y)| Point3::new(x, y, height(x)))
        .collect();
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let chart = geom::NurbsSurface::new(knots(), knots(), control, vec![1.0; 16]).unwrap();
    let cells = bezier_cells(&chart.value_view()).unwrap();
    let cells = cells.into_iter().map(|patch| Cell {
        patch,
        sides: [Side::End; 4],
    });
    all_climb(cells.collect(), floor(), band())
}

/// **A spline climbs where its slope at the plane is no less than the least**,
/// and one that leaves the plane level does not, though it rises throughout. A
/// level part that is above the band is not asked.
#[test]
fn a_spline_climbs_by_its_slope_at_the_plane() {
    assert!(chart_climbs(1.0, |x| x), "at 45 degrees");
    assert!(chart_climbs(1.0, |x| 0.6 * x), "past the least");
    assert!(!chart_climbs(1.0, |x| 0.3 * x), "less than the least");
    assert!(
        !chart_climbs(1.0, |x| x * (x - 1.0).max(0.0)),
        "level at its foot"
    );
    assert!(
        chart_climbs(1.0, |x| 1.0 + 0.1 * x),
        "level above the plane"
    );
    assert!(
        chart_climbs(1.0, |x| x * (2.0 - 0.2 * x)),
        "steep at the plane and less so above it"
    );
}

/// **What a wall that stands upright is told is its own slope**, for each kind,
/// so that the bound of [`slope_near`] is no lower than need be there.
#[test]
fn an_upright_wall_is_told_its_own_slope() {
    let tol = Tol::witness();
    let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let radius = |r| geom::Radius::fixture(r, tol);
    let root = |x: f64| x.sqrt();
    let walls = [
        (
            "a cylinder",
            Surface::Cylinder {
                frame,
                radius: radius(2.0),
            },
            1.0,
        ),
        (
            "a sphere at its equator",
            Surface::Sphere {
                frame,
                radius: radius(2.0),
            },
            1.0,
        ),
        (
            "a cone at 45 degrees",
            Surface::Cone(geom::Cone::at_circle(
                frame,
                radius(2.0),
                geom::ConeSlope::fixture(1.0),
            )),
            root(0.5),
        ),
        (
            "a torus at its waist",
            Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(3.0, 1.0, tol),
            },
            1.0,
        ),
    ];
    for (what, wall, want) in walls {
        let told = slope_over(&wall, 0.0, 1e-9, |_, _| (-1.0, 1.0));
        assert!((told - want).abs() < 1e-6, "{what}: {told} for {want}");
    }
}
