//! **Every reading of an ellipse held on its arc at a general phase,
//! against its own oracle.** The ellipse of semi-axes `10` and `3`, its
//! anchor `1e3` from the origin, held at the anomalies `0.45`, `2.3` and
//! `−1.2` from its major direction; each reading is checked at
//! parameters across the whole turn against a statement formed in the
//! principal anomaly `θ = θ₀ + t` about the derived centre, at the few
//! `u` of the part's size that statement carries. A sign, a missing turn
//! or a turn by the wrong angle moves a reading by a part of the
//! semi-axis, so each row's tolerance is far below what it catches.

use geom_core::{Point3, Vec3};

use super::{Conic, Ellipse, Frame};

const A: f64 = 10.0;
const B: f64 = 3.0;
const PHASES: [f64; 3] = [0.45, 2.3, -1.2];
const TS: [f64; 9] = [-3.0, -1.7, -0.6, -1e-3, 0.0, 2e-4, 0.4, 1.3, 2.9];

/// The ellipse held at the anomaly `theta0`, and its principal frame:
/// derived centre, `û`, `v̂`.
fn held(theta0: f64) -> (Ellipse<f64>, Point3<f64>, Vec3<f64>, Vec3<f64>) {
    let frame = Frame::new(
        Point3::new(600.0, -800.0, 3.0),
        Vec3::new(0.3, -0.2, 0.93),
        Vec3::new(1.0, 0.5, -0.1),
    );
    let (s0, c0) = theta0.sin_cos();
    let e = Ellipse::anchored_at(
        frame,
        (geom_core::Size::fixture(A), geom_core::Size::fixture(B)),
        (c0, s0),
    );
    let (u, v) = e.plane_basis();
    let centre = frame.origin() - u * (A * c0) - v * (B * s0);
    (e, centre, u, v)
}

/// The principal statement's point at the anomaly `theta`.
fn principal(centre: Point3<f64>, (u, v): (Vec3<f64>, Vec3<f64>), theta: f64) -> Point3<f64> {
    centre + u * (A * theta.cos()) + v * (B * theta.sin())
}

/// The tolerance of a point summed about the derived centre: a few `u`
/// of the part's distance from the origin.
const TOL: f64 = 1e-12;

/// **The point, its derivatives, the speed and the principal anomaly
/// read the anomaly `θ₀ + t`.** Red where the anomaly's angle sum takes
/// a wrong sign, where `principal_anomaly` or its running form is the
/// parameter's own, and where the speed reads the parameter's.
#[test]
fn the_point_and_its_derivatives_read_the_anomaly_on_from_the_anchor() {
    for theta0 in PHASES {
        let (e, centre, u, v) = held(theta0);
        for t in TS {
            let theta = theta0 + t;
            let want = principal(centre, (u, v), theta);
            assert!(
                e.point_at(t).distance(want) <= TOL,
                "θ₀ {theta0} t {t}: the point"
            );
            let d1 = u * (-A * theta.sin()) + v * (B * theta.cos());
            assert!(
                (e.derivative_at(t) - d1).norm() <= 1e-13,
                "θ₀ {theta0} t {t}: the derivative"
            );
            let d2 = u * (-A * theta.cos()) + v * (-B * theta.sin());
            assert!(
                (e.second_derivative_at(t) - d2).norm() <= 1e-13,
                "θ₀ {theta0} t {t}: the second derivative"
            );
            assert!(
                (e.speed_at(t) - d1.norm()).abs() <= 1e-13,
                "θ₀ {theta0} t {t}: the speed"
            );
            let (s, c) = Conic::principal_anomaly(&e, t);
            assert!(
                (s - theta.sin()).abs() <= 1e-15 && (c - theta.cos()).abs() <= 1e-15,
                "θ₀ {theta0} t {t}: the principal anomaly"
            );
            let (rs, rc) = Conic::running_principal_anomaly(&e, t);
            assert!(
                rs.value == s && rc.value == c,
                "θ₀ {theta0} t {t}: the running anomaly's values are the plain ones"
            );
            assert!(
                rs.error >= 2e-16 * s.abs().max(1e-300) * 0.9
                    && rc.error >= 2e-16 * c.abs().max(1e-300) * 0.9,
                "θ₀ {theta0} t {t}: off a vertex the running anomaly charges its angle sum"
            );
        }
        // Over a window, the speed's bound holds the speed it samples.
        for (t0, t1) in [(-0.3, 0.2), (1.0, 2.5), (-3.0, -2.0)] {
            let over = e.speed_over((t0, t1));
            let sampled = (0..=20)
                .map(|k| e.speed_at(t0 + (t1 - t0) * f64::from(k) / 20.0))
                .fold(0.0, f64::max);
            assert!(
                over >= sampled * (1.0 - 1e-12) && over <= A * (1.0 + 1e-12),
                "θ₀ {theta0} ({t0}, {t1}): speed_over {over} against {sampled}"
            );
        }
    }
}

/// **The semi-diameters, a harmonic restated in the parameter and the
/// major vertex's parameter read the one turn by `θ₀`.** Red where
/// `semi_diameters` is the semi-axis vectors, where
/// `harmonic_in_parameter` turns by `θ₀` for every `k` or the wrong way,
/// and where `MajorFrame::phase` reads `+θ₀`.
#[test]
fn the_semi_diameters_harmonics_and_major_phase_read_the_one_turn() {
    for theta0 in PHASES {
        let (e, centre, u, v) = held(theta0);
        let (s1, s2) = Conic::semi_diameters(&e);
        for t in TS {
            let got = centre + s1 * t.cos() + s2 * t.sin();
            assert!(
                got.distance(e.point_at(t)) <= TOL,
                "θ₀ {theta0} t {t}: centre + semi-diameters"
            );
            for k in 1..=3_u32 {
                let kf = f64::from(k);
                let (c, s) = (0.7, -0.4);
                let (cp, sp) = Conic::harmonic_in_parameter(&e, k, (c, s));
                let want = c * (kf * (theta0 + t)).cos() + s * (kf * (theta0 + t)).sin();
                let got = cp * (kf * t).cos() + sp * (kf * t).sin();
                assert!(
                    (got - want).abs() <= 1e-14,
                    "θ₀ {theta0} t {t} k {k}: the harmonic {got} against {want}"
                );
            }
        }
        let major = e.major_frame();
        let vertex = centre + u * A;
        assert!(
            e.point_at(major.phase).distance(vertex) <= TOL,
            "θ₀ {theta0}: the major vertex's parameter {} (want {})",
            major.phase,
            -theta0
        );
        let _ = v;
    }
}

/// **A point of the conic reads back its parameter, its direction
/// turned back by `θ₀` and formed from its offsets from the anchor**, and
/// a point beside it the foot of its perpendicular. Red where the
/// turned direction takes a wrong sign, and where it is formed from the
/// full coordinates: an ellipse of semi-axes `1e6` and `3e5` held beside
/// the origin then reads a point `1e-9` and `3e-7` from its anchor at
/// `u·a`, `1e-10` m along the arc, where the offsets alone read it to
/// `1e-13`.
#[test]
fn a_point_reads_back_its_parameter_at_a_general_phase() {
    for theta0 in PHASES {
        let (s0, c0) = theta0.sin_cos();
        let far = Ellipse::anchored_at(
            Frame::new(
                Point3::new(0.6, -0.3, 0.2),
                Vec3::new(0.3, -0.2, 0.93),
                Vec3::new(1.0, 0.5, -0.1),
            ),
            (geom_core::Size::fixture(1e6), geom_core::Size::fixture(3e5)),
            (c0, s0),
        );
        for t in [1e-9, -3e-7] {
            let p = far.point_at(t);
            let back = far.azimuth(p).near(0.0);
            assert!(
                far.point_at(back).distance(p) <= 1e-13,
                "θ₀ {theta0} t {t}: beside the anchor the read {back} is at the arc's scale"
            );
        }
    }
    for theta0 in PHASES {
        let (e, _, _, _) = held(theta0);
        for t in TS {
            let p = e.point_at(t);
            let back = e.azimuth(p).near(t);
            assert!(
                e.point_at(back).distance(p) <= TOL,
                "θ₀ {theta0} t {t}: the radial read {back}"
            );
            // Off the conic across its arc, the foot.
            let normal = e.axis().cross(e.derivative_at(t)).normalize();
            let q = p + normal * 1e-6;
            let foot = e.param_in(q, (t, t));
            let gap = q - e.point_at(foot);
            assert!(
                gap.dot(e.derivative_at(foot).normalize()).abs() <= 1e-11,
                "θ₀ {theta0} t {t}: the read back is the foot ({foot} for {t})"
            );
        }
    }
}

/// **The polynomials of a general-phase position hold the conic's own
/// values**: a height and a squared distance, and their slopes, at every
/// parameter, against the point itself; and each value lies within the
/// polynomial's sum of terms. Red where the position's pair is not
/// turned, is turned the wrong way, where the squared distance's turn is
/// the identity, where the form keeps the stored phase, and where the
/// turned magnitudes fall short of the coefficients they meter.
#[test]
fn a_general_phase_positions_polynomials_hold_the_conic() {
    for theta0 in PHASES {
        let (e, _, _, _) = held(theta0);
        let pos = e.position();
        let o = Point3::new(590.0, -790.0, 7.0);
        let n = Vec3::new(0.2, 0.7, -0.4);
        let h = pos.height(o, n);
        let q = pos.squared_distance(o, None);
        for t in TS {
            let p = e.point_at(t);
            let d1 = e.derivative_at(t);
            let hj = h.jet_at(t);
            let qj = q.jet_at(t);
            assert!(
                (hj[0].value - (p - o).dot(n)).abs() <= 1e-12 + hj[0].error,
                "θ₀ {theta0} t {t}: the height {:?}",
                hj[0]
            );
            assert!(
                (hj[1].value - d1.dot(n)).abs() <= 1e-12 + hj[1].error,
                "θ₀ {theta0} t {t}: the height's slope"
            );
            let r2 = (p - o).norm_squared();
            assert!(
                (qj[0].value - r2).abs() <= 1e-10 * r2 + qj[0].error,
                "θ₀ {theta0} t {t}: the squared distance {:?} against {r2}",
                qj[0]
            );
            assert!(
                (qj[1].value - 2.0 * (p - o).dot(d1)).abs() <= 1e-10 * r2 + qj[1].error,
                "θ₀ {theta0} t {t}: the squared distance's slope"
            );
            assert!(
                hj[0].value.abs() <= h.terms() && qj[0].value.abs() <= q.terms(),
                "θ₀ {theta0} t {t}: a value past its polynomial's terms"
            );
        }
    }
}

/// **The gauge read at a general phase bounds the distance from below.**
/// Points off the ellipse in its plane and off it: the gauge read from
/// any parameter never passes the distance to the nearest sampled point
/// of the whole turn. Red where the gauge reads the parameter as the
/// anomaly.
#[test]
fn the_gauge_at_a_general_phase_bounds_the_distance_from_below() {
    for theta0 in PHASES {
        let (e, centre, u, v) = held(theta0);
        let samples: Vec<Point3<f64>> = (0..4000)
            .map(|k| e.point_at(-3.2 + 6.4 * f64::from(k) / 4000.0))
            .collect();
        for (x, y, z) in [(4.0, 1.0, 0.0), (-12.0, 0.5, 2.0), (0.3, -3.5, -1.0)] {
            let q = centre + u * x + v * y + e.axis() * z;
            let near = samples
                .iter()
                .map(|s| s.distance(q))
                .fold(f64::INFINITY, f64::min);
            for t in [-2.0, 0.0, 1.1, 2.7] {
                let below = e.gauge_at(t).distance_below(q);
                assert!(
                    below <= near + 1e-9,
                    "θ₀ {theta0} from t {t}: the gauge {below} past the distance {near}"
                );
            }
        }
    }
}
