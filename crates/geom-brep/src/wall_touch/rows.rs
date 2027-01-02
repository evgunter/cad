//! Rows for the certificate of a wall standing on a plane at one point.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use geom_core::Tol;
use geom_core::scalar_map::Included as _;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The chart over `[−1, 1]²` whose control point at Greville `(x, y)` is
/// `(x, y, f)`, `f` the height net's, with weights `w`: at even weights
/// the graph of the biquadratic whose Bernstein coefficients are `f`.
fn graph(f: [[f64; 3]; 3], w: [[f64; 3]; 3]) -> NurbsSurface<f64> {
    let k = || KnotVector::bezier(2, (-1.0, 1.0)).unwrap();
    let at = |i: usize| [-1.0, 0.0, 1.0][i];
    let control = (0..9).map(|n| Point3::new(at(n / 3), at(n % 3), f[n / 3][n % 3]));
    NurbsSurface::new(k(), k(), control.collect(), w.concat()).unwrap()
}

const EVEN: [[f64; 3]; 3] = [[1.0; 3]; 3];

/// `a·x² + b·y² + c·x·y`, as [`graph`]'s net: `x²`'s Bernstein row on
/// `[−1, 1]` is `1, −1, 1`, and `x·y`'s net is the product of the
/// Grevilles.
fn quadric(a: f64, b: f64, c: f64) -> [[f64; 3]; 3] {
    let (sq, at) = ([1.0, -1.0, 1.0], [-1.0, 0.0, 1.0]);
    core::array::from_fn(|i| core::array::from_fn(|j| a * sq[i] + b * sq[j] + c * at[i] * at[j]))
}

/// The wall read on the plane `z = level`, whose outward side is up. The
/// graph's chart normal is up, so its material is above it, and it stands
/// on the plane, where its sense is reversed.
fn read(wall: &NurbsSurface<f64>, level: f64) -> Option<WallTouch> {
    read_as(wall, false, level, 1.0)
}

fn read_as(wall: &NurbsSurface<f64>, same_sense: bool, level: f64, up: f64) -> Option<WallTouch> {
    wall_touch(
        (&wall.included(), same_sense),
        Point3::new(0.3, -0.7, level).included(),
        Vec3::new(0.0, 0.0, up).included(),
        band(),
    )
}

/// The arc holds every point of the wall within `m` of the plane, and
/// the point is the wall's lowest, both on a lattice about the point that
/// covers `spread` times the arc.
fn holds(wall: &NurbsSurface<f64>, level: f64, touch: WallTouch, spread: f64) {
    let m = near_height(band());
    let foot = wall.eval(touch.at.0, touch.at.1);
    let mut outside = 0;
    for i in -40..=40 {
        for j in -40..=40 {
            let along =
                |c: f64, k: i32| (c + spread * touch.arc * f64::from(k) / 40.0).clamp(-1.0, 1.0);
            let p = wall.eval(along(touch.at.0, i), along(touch.at.1, j));
            assert!(
                p.z >= foot.z - 1e-15,
                "{p:?} is under the lowest point {foot:?}"
            );
            if (p - foot).norm() > touch.arc {
                outside += 1;
                assert!(p.z - level > m, "{p:?} is near the plane past {touch:?}");
            }
        }
    }
    assert!(outside > 0, "no point past the arc was read");
}

/// **A bulged wall stands on the plane at its lowest point**, however
/// slight the bulge and however uneven its two bends, and the arc is no
/// more than a few times the wall's own, `√(m/a)` along the gentler
/// bend `a`.
#[test]
fn a_bulged_wall_stands_on_a_plane_at_its_lowest_point() {
    let m = near_height(band());
    for (a, b, c) in [
        (1.0, 1.0, 0.0),
        (1.0, 1e-2, 0.0),
        (1e-2, 1.0, 0.1),
        (0.4, 0.3, -0.5),
        (1e-2, 1e-2, 1e-2),
    ] {
        let wall = graph(quadric(a, b, c), EVEN);
        let touch = read(&wall, 0.0).unwrap_or_else(|| panic!("{a} {b} {c}: none"));
        assert!(
            touch.at.0.abs() < 1e-12 && touch.at.1.abs() < 1e-12,
            "{touch:?}"
        );
        let gentler = 0.5 * (a + b) - (0.25 * (a - b).powi(2) + 0.25 * c * c).sqrt();
        let own = (m / gentler).sqrt();
        assert!(touch.arc > own, "{a} {b} {c}: {touch:?} against {own}");
        assert!(
            touch.arc < 2.5 * own + 2.0 * m,
            "{a} {b} {c}: {touch:?} against {own}"
        );
        holds(&wall, 0.0, touch, 3.0);
    }
}

/// **A bulge a millionth of a metre high is read as a bulge**: the second
/// order is a sign, with no size asked of it. What its near arc is too
/// wide for is the reader's, which places the arc.
#[test]
fn a_slight_bulge_is_read_with_a_wide_arc() {
    let m = near_height(band());
    let wall = graph(quadric(1e-6, 1e-6, 0.0), EVEN);
    let touch = read(&wall, 0.0).expect("bulged");
    assert!(touch.arc >= (m / 1e-6).sqrt().min(1.0), "{touch:?}");
}

/// **Uneven weights move the lowest point, and it is found**: the height
/// is the rational form's own, whose lowest point is no control point's.
#[test]
fn uneven_weights_are_read_as_the_wall_is() {
    let wall = graph(
        quadric(1.0, 0.5, 0.3),
        [[1.0, 0.6, 1.4], [0.8, 1.1, 0.9], [2.0, 0.7, 1.0]],
    );
    // The lowest height, on the plane there.
    let level = {
        let touch = (0..60).fold((0.0_f64, 0.0_f64), |at, _| {
            let d = wall.ders(at.0, at.1);
            let det = d.duu.z * d.dvv.z - d.duv.z.powi(2);
            (
                at.0 - (d.dvv.z * d.du.z - d.duv.z * d.dv.z) / det,
                at.1 - (d.duu.z * d.dv.z - d.duv.z * d.du.z) / det,
            )
        });
        assert!(touch.0.abs() > 1e-3, "the weights moved nothing: {touch:?}");
        wall.eval(touch.0, touch.1).z
    };
    let touch = read(&wall, level).expect("bulged");
    holds(&wall, level, touch, 3.0);
}

/// **What bends no one way is none**: a saddle, a wall bent across a line
/// it lies on the plane along, and a flat one.
#[test]
fn a_saddle_a_line_and_a_flat_wall_are_none() {
    for (what, a, b, c) in [
        ("saddle", 1.0, -1.0, 0.0),
        ("a saddle across the chart", 1.0, 1.0, 3.0),
        ("line", 1.0, 0.0, 0.0),
        ("a line across the chart", 1.0, 1.0, 2.0),
        ("flat", 0.0, 0.0, 0.0),
        // Bent across a line and, along it, under the plane by less than
        // the band: no corner of a cell is seen under it.
        ("nearly a line", 1.0, 1.0, 2.0 + 0.5 * band().zero()),
    ] {
        assert_eq!(read(&graph(quadric(a, b, c), EVEN), 0.0), None, "{what}");
    }
}

/// **The wall's place and side are read**: clear of the plane and through
/// it are none, and so is a wall whose material is on the plane's own
/// side, or that stands on the plane's inward side.
#[test]
fn a_wall_clear_of_the_plane_or_through_it_or_facing_it_is_none() {
    let wall = graph(quadric(1.0, 1.0, 0.0), EVEN);
    let deep = 1e3 * band().escalate();
    assert!(read(&wall, 0.0).is_some());
    assert_eq!(read(&wall, -deep), None, "clear");
    assert_eq!(read(&wall, deep), None, "through");
    assert_eq!(read_as(&wall, true, 0.0, 1.0), None, "facing the plane");
    assert_eq!(read_as(&wall, false, 0.0, -1.0), None, "on the inward side");
}

/// **A wall that stands past the band off a plane all over is clear of it**,
/// from either side and however the plane's normal points, near a bulge as
/// near a wall that does not bend; and one that is within the band
/// somewhere, touches or crosses is not. A gap far under the wall's size is
/// clear in a few dozen cells.
#[test]
fn a_wall_is_clear_of_a_plane_only_where_it_is_past_the_band_all_over() {
    let (m, far) = (near_height(band()), band().escalate());
    let clear = |wall: &NurbsSurface<f64>, level: f64| {
        let [up, down] = [1.0, -1.0].map(|up| {
            stands_clear(
                &wall.included(),
                Point3::new(0.3, -0.7, level).included(),
                Vec3::new(0.0, 0.0, up).included(),
                band(),
            )
        });
        assert_eq!(up, down, "{level:e}: the plane's normal turned");
        up
    };
    let [bowl, dome, flat] = [1.0, -1.0, 0.0].map(|a| graph(quadric(a, a, 0.0), EVEN));
    for d in [3.0 * far, 1e3 * far, 1e-3, 1.0] {
        assert!(clear(&bowl, -d), "under a bowl by {d:e}");
        assert!(clear(&dome, d), "over a dome by {d:e}");
        assert!(clear(&flat, d) && clear(&flat, -d), "off a flat by {d:e}");
        assert!(!clear(&bowl, d), "through a bowl by {d:e}");
        assert!(!clear(&dome, -d), "through a dome by {d:e}");
    }
    for d in [0.0, 0.5 * m, 0.9 * m] {
        assert!(!clear(&bowl, -d), "under a bowl within the band, {d:e}");
        assert!(!clear(&dome, d), "over a dome within the band, {d:e}");
        assert!(!clear(&flat, d), "off a flat within the band, {d:e}");
    }
    let saddle = graph(quadric(1.0, -1.0, 0.0), EVEN);
    assert!(!clear(&saddle, 0.0) && !clear(&saddle, 0.5), "a saddle");
    assert!(clear(&saddle, 1.5), "over a saddle");
}

/// **A crease is no place to stand, and no matter elsewhere**: the bulge
/// with a doubled knot at its lowest point, along either way, is none,
/// and with one beside it is read as without.
#[test]
fn a_touch_on_a_crease_is_none_and_beside_one_is_read() {
    let wall = graph(quadric(1.0, 1.0, 0.0), EVEN);
    let on_u = wall.refine_knots_u(&[0.0, 0.0]).unwrap();
    let on_v = wall.refine_knots_v(&[0.0, 0.0]).unwrap();
    assert_eq!(read(&on_u, 0.0), None);
    assert_eq!(read(&on_v, 0.0), None);
    let beside = wall.refine_knots_u(&[0.4, 0.4]).unwrap();
    let touch = read(&beside, 0.0).expect("the crease is clear of the touch");
    holds(&beside, 0.0, touch, 3.0);
    let knot = wall.refine_knots_u(&[0.0]).unwrap();
    let touch = read(&knot, 0.0).expect("a knot keeps the gradient");
    holds(&knot, 0.0, touch, 3.0);
}

/// **A chart of many knots is read as the same chart of few**: the cap is
/// on the cells the walk cuts, and not on the knot cells it opens on.
#[test]
fn a_chart_of_many_knots_is_read_as_one_of_few() {
    const {
        assert!(
            31 * 31 > CELLS,
            "the chart opens on fewer cells than the cap"
        )
    };
    let wall = graph(quadric(1.0, 1.0, 0.0), EVEN);
    let ks: Vec<f64> = (1..31).map(|i| -1.0 + 2.0 * f64::from(i) / 31.0).collect();
    let many = wall.refine_knots_u(&ks).unwrap();
    let many = many.refine_knots_v(&ks).unwrap();
    let touch = read(&many, 0.0).expect("bulged");
    holds(&many, 0.0, touch, 3.0);
}

/// `Σ c_k·x^k` as its Bernstein row on `[−1, 1]`: the coefficient `j` is
/// the polar form at `j` ones and the rest `−1`.
fn row(c: &[f64]) -> Vec<f64> {
    let n = c.len() - 1;
    (0..=n)
        .map(|j| {
            // The elementary symmetric functions of the arguments.
            let mut e = vec![0.0; n + 1];
            e[0] = 1.0;
            for i in 0..n {
                let x = if i < j { 1.0 } else { -1.0 };
                for k in (1..=n).rev() {
                    e[k] += x * e[k - 1];
                }
            }
            let mut choose = 1.0;
            let mut sum = 0.0;
            for k in 0..=n {
                sum += c[k] * e[k] / choose;
                choose *= (n - k) as f64 / (k + 1) as f64;
            }
            sum
        })
        .collect()
}

/// The graph of `p(x) + q(y)` over `[−1, 1]²`, each by its powers.
fn sum_graph(p: &[f64], q: &[f64]) -> NurbsSurface<f64> {
    let (rp, rq) = (row(p), row(q));
    let knots = |r: &[f64]| KnotVector::bezier(r.len() - 1, (-1.0, 1.0)).unwrap();
    let at = |i: usize, r: &[f64]| -1.0 + 2.0 * i as f64 / (r.len() - 1) as f64;
    let mut control = Vec::new();
    for (i, a) in rp.iter().enumerate() {
        for (j, b) in rq.iter().enumerate() {
            control.push(Point3::new(at(i, &rp), at(j, &rq), a + b));
        }
    }
    let weights = vec![1.0; control.len()];
    NurbsSurface::new(knots(&rp), knots(&rq), control, weights).unwrap()
}

/// **A wall that comes near twice is none**, though its second low point
/// stands off the plane, by less than `m`; where that one is clear, the
/// first is read. `(2x² − ½)²` is low at `x = ±½`, and tilted by `t`
/// stands `t` higher at `½`.
#[test]
fn a_wall_that_comes_near_twice_is_none() {
    let m = near_height(band());
    let wells = |t: f64| sum_graph(&[0.25 + 0.5 * t, t, -2.0, 0.0, 4.0], &[0.0, 0.0, 1.0]);
    for t in [0.0, 0.3 * m, 0.7 * m] {
        assert_eq!(read(&wells(t), 0.0), None, "{t:e}");
    }
    // The tilt draws the low point down by about `t²/16`, far less than `m`.
    let t = 1e2 * m;
    let touch = read(&wells(t), 0.0).expect("the second low point is clear");
    assert!((touch.at.0 + 0.5).abs() < 1e-2, "{touch:?}");
    holds(&wells(t), 0.0, touch, 3.0);
}

/// **The arc is read in the wall's own lengths, on a chart whose ways are
/// nearly one**: along the way both parameters grow the wall runs farther
/// than either alone, and there it bends least. The arc is close to the
/// near part here, so one read short of it is seen.
#[test]
fn the_arc_of_a_skewed_chart_holds_its_near_part() {
    // The chart's ways at 26° to one another, as long as each other.
    let (c, s) = (0.9_f64, 0.19_f64.sqrt());
    // `(x − y)² + (x + y)²/100`.
    let flat = graph(quadric(1.01, 1.01, -1.98), EVEN);
    let skewed = flat.control().iter();
    let skewed = skewed.map(|p| Point3::new(p.x + c * p.y, s * p.y, p.z));
    let wall = NurbsSurface::new(
        KnotVector::bezier(2, (-1.0, 1.0)).unwrap(),
        KnotVector::bezier(2, (-1.0, 1.0)).unwrap(),
        skewed.collect(),
        vec![1.0; 9],
    )
    .unwrap();
    let touch = read(&wall, 0.0).expect("bulged");
    // Its near part ends at `x = y`, `(2x)²/100 = m`.
    let own = 5.0 * near_height(band()).sqrt() * (2.0 + 2.0 * c).sqrt();
    assert!(touch.arc > own && touch.arc < 1.1 * own, "{touch:?} {own}");
    holds(&wall, 0.0, touch, 3.0);
}

/// **A wall whose chart ends short of its lowest point is none**, though
/// it ends near the plane: there it is still coming down.
#[test]
fn a_chart_that_ends_short_of_the_lowest_point_is_none() {
    let short = (0.3 * near_height(band())).sqrt();
    let low = 1.0 + short;
    let wall = sum_graph(&[low * low, -2.0 * low, 1.0], &[0.0, 0.0, 1.0]);
    assert_eq!(read(&wall, 0.0), None);
}

/// **The arc is the wall's own near part and `m` past it**, where the bend
/// is even and the chart is flat at the touch: `x² + y²` is within `m` of
/// the plane to `√m` from the point, and a point of the plane within `m`
/// of the wall there is up to `m` further off.
#[test]
fn the_arc_of_a_round_bowl_is_its_own_and_a_band_past_it() {
    let m = near_height(band());
    let touch = read(&graph(quadric(1.0, 1.0, 0.0), EVEN), 0.0).expect("bulged");
    let own = m.sqrt() + m;
    assert!(
        touch.arc >= own && touch.arc < own * (1.0 + 1e-4),
        "{touch:?} against {own}"
    );
}

/// **A wall and its plane turned together give the same touch**: the point
/// and the arc are read along the wall's and the plane's own ways, and not
/// the world's. Red where the chart's stretch is read along the world's
/// axes, by up to a thousandth of the arc at `ε = 1e-6`.
#[test]
fn a_touch_is_the_same_however_the_pair_is_turned() {
    let m = near_height(band());
    // A height's rounding, as a part of the height the arc is read to.
    let slack = 1e-5 + 1e-14 / m;
    for (a, b, c) in [(1.0, 0.7, 0.3), (0.2, 1.0, 0.0), (0.4, 0.3, -0.5)] {
        let wall = graph(quadric(a, b, c), EVEN);
        let flat = read(&wall, 0.0).expect("bulged");
        for (yaw, pitch) in [(0.0, 0.5), (0.8, 0.7), (2.0, -1.1), (-0.4, 1.6)] {
            let ((s, c), (t, d)) = (f64::sin_cos(yaw), f64::sin_cos(pitch));
            let turn = |v: Vec3<f64>| {
                let v = Vec3::new(c * v.x - s * v.y, s * v.x + c * v.y, v.z);
                Vec3::new(d * v.x + t * v.z, v.y, d * v.z - t * v.x)
            };
            let turned = wall.map_points(|p| Point3::origin() + turn(p - Point3::origin()));
            let touch = wall_touch(
                (&turned.included(), false),
                Point3::<f64>::origin().included(),
                turn(Vec3::new(0.0, 0.0, 1.0)).included(),
                band(),
            )
            .unwrap_or_else(|| panic!("{a} {b} {c} turned {yaw} {pitch}: none"));
            assert!(
                (touch.arc - flat.arc).abs() <= slack * flat.arc,
                "{a} {b} {c} turned {yaw} {pitch}: {touch:?} against {flat:?}"
            );
        }
    }
}

/// The wall's near part on the plane `z = level`, read whole.
fn near(wall: &NurbsSurface<f64>, level: f64) -> Option<NearBall> {
    wall_near(
        &wall.included(),
        Point3::new(0.3, -0.7, level).included(),
        Vec3::new(0.0, 0.0, 1.0).included(),
        band(),
    )
}

/// The points of the wall within `m` of the plane, on a lattice of the
/// chart and on one `about` wide round `at`, are in the ball; and how far
/// the farthest of them is from its center.
fn near_is_held(wall: &NurbsSurface<f64>, ball: NearBall, at: (f64, f64), about: f64) -> f64 {
    let m = near_height(band());
    let center = wall.eval(ball.at.0, ball.at.1);
    let mut far = 0.0f64;
    for (from, wide) in [((0.0, 0.0), 1.0), (at, about)] {
        for i in -60..=60 {
            for j in -60..=60 {
                let along = |c: f64, k: i32| (c + wide * f64::from(k) / 60.0).clamp(-1.0, 1.0);
                let p = wall.eval(along(from.0, i), along(from.1, j));
                if p.z <= m {
                    far = far.max((p - center).norm());
                }
            }
        }
    }
    assert!(far <= ball.radius, "{far} is out of {ball:?}");
    far
}

/// **The ball holds a near part that the certificate of a touch does not
/// read**: a wall that leaves the plane at a slope from its border, whose
/// near part is a sliver along it, and a trough of any length. It is no more
/// than a few times as wide.
#[test]
fn the_ball_holds_the_near_part_of_a_wall_at_a_slope_or_with_a_trough() {
    // `x + y²` over x ≥ 0: the wall beside an edge that touches at y = 0.
    let m = near_height(band());
    let k = || KnotVector::bezier(2, (-1.0, 1.0)).unwrap();
    let at = |i: usize| [-1.0, 0.0, 1.0][i];
    let control = (0..9).map(|n| {
        let (x, y) = (0.5 * (1.0 + at(n / 3)), at(n % 3));
        Point3::new(x, y, x + [1.0, -1.0, 1.0][n % 3])
    });
    let slope = NurbsSurface::new(k(), k(), control.collect(), vec![1.0; 9]).unwrap();
    let ball = near(&slope, 0.0).expect("the slope comes near");
    let far = near_is_held(&slope, ball, (-1.0, 0.0), 2.0 * m.sqrt());
    assert!(far > 0.9 * m.sqrt(), "{far}");
    assert!(
        ball.radius < 1.5 * m.sqrt(),
        "{ball:?} against {}",
        m.sqrt()
    );

    let trough = graph(quadric(1.0, 0.0, 0.0), EVEN);
    assert_eq!(read(&trough, 0.0), None, "a trough is no touch");
    let ball = near(&trough, 0.0).expect("the trough comes near");
    assert!(ball.radius > 1.0 && ball.radius < 1.2, "{ball:?}");
    near_is_held(&trough, ball, (0.0, 0.0), 2.0 * m.sqrt());
}

/// **The ball is the touch's own, near enough**, where the certificate of a
/// touch reads one, and holds both of two near parts.
#[test]
fn the_ball_of_a_bulge_is_its_arc_and_of_two_wells_holds_both() {
    for (a, b, c) in [(1.0, 1.0, 0.0), (1.0, 1e-2, 0.0), (0.4, 0.3, -0.5)] {
        let wall = graph(quadric(a, b, c), EVEN);
        let (touch, ball) = (read(&wall, 0.0).unwrap(), near(&wall, 0.0).unwrap());
        near_is_held(&wall, ball, touch.at, 2.0 * touch.arc);
        assert!(ball.radius < 1.5 * touch.arc, "{ball:?} against {touch:?}");
    }
    // Off the places that halving cuts the chart at.
    for (x, y) in [(0.37, 0.0), (0.37, -0.21), (-0.7, 0.55)] {
        let wall = sum_graph(&[x * x, -2.0 * x, 1.0], &[y * y, -2.0 * y, 1.0]);
        let (touch, ball) = (read(&wall, 0.0).unwrap(), near(&wall, 0.0).unwrap());
        near_is_held(&wall, ball, touch.at, 2.0 * touch.arc);
        // The near part is the disc of radius `√m` about the touch.
        let own = near_height(band()).sqrt();
        assert!(
            own < ball.radius && ball.radius < 1.08 * own,
            "{ball:?} against {own}"
        );
    }
    let wells = sum_graph(&[0.25, 0.0, -2.0, 0.0, 4.0], &[0.0, 0.0, 1.0]);
    let ball = near(&wells, 0.0).expect("two wells");
    assert!(near_is_held(&wells, ball, (0.5, 0.0), 1e-3) > 0.49);
    near_is_held(&wells, ball, (-0.5, 0.0), 1e-3);
}

/// **No ball where the wall is through the plane, or comes near it nowhere.**
#[test]
fn a_wall_through_the_plane_or_clear_of_it_has_no_ball() {
    let wall = graph(quadric(1.0, 1.0, 0.0), EVEN);
    let m = near_height(band());
    assert_eq!(near(&wall, -1.5 * m), None, "clear");
    assert_eq!(near(&wall, 1.0), None, "through");
    assert!(near(&wall, 0.0).is_some());
}
