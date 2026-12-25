//! [`rises`] on splines written down by their control heights.

use super::*;
use geom::NurbsCurve3;
use geom_core::Tol;
use geom_core::spline::KnotVector;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn floor() -> Over<f64> {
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

fn clears(c: &NurbsCurve3<f64>, span: (f64, f64)) -> bool {
    rises(curve_cells(c, span).unwrap(), floor(), band())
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

/// The rise is read times the squared weight, over the cell's first weight: a
/// descent of many zeros is no clear however small the weights that carry it.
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
    assert!(!rises(cells, floor(), band()), "{least:e}");
}
