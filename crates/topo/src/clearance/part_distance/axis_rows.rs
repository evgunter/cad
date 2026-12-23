//! **A stretch beside the axis of a surface of revolution**
//! ([`super::off_round_along`]), where a point has a circle of nearest
//! points on the surface and its distance no gradient: each read whole, by
//! the floor the asks read first ([`super::piece_of`]), beside its least
//! distance in closed form.

use geom::{Curve3, Surface};
use geom_core::{Band, Point3, RigidMotion, Tol, UnitVec3, Vec3};

use super::{Stretch, off_round_along, past_the_band, piece_of};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// The poses each row is read in: at rest, and turned and `1e11 ε` out.
fn poses() -> [(&'static str, RigidMotion<f64>); 2] {
    let out = 1e11 * band().zero();
    let turned = RigidMotion::rotation_about_normalized_axis(
        Point3::origin(),
        Vec3::new(2.0, 3.0, 6.0).normalize(),
        0.9,
    )
    .and_then(|m| m.translated(Vec3::new(out, -out, out)))
    .unwrap();
    [("at rest", RigidMotion::identity()), ("turned", turned)]
}

/// `surface`, moved by `pose`, at `Interval`; and the floor over `span` of
/// a carrier of the surface's own frame, moved with it.
fn floor(surface: &Surface<f64>, pose: &RigidMotion<f64>, from: [f64; 3], to: [f64; 3]) -> f64 {
    let p = |q: [f64; 3]| pose.transform_point(Point3::new(q[0], q[1], q[2]));
    let chord = p(to) - p(from);
    let line = Curve3::line(p(from), UnitVec3::squared(chord.normalize()));
    let surface = on_frame(surface, pose).fixture_at(geom_core::lift::Certified);
    let line = line.fixture_at(geom_core::lift::Certified);
    piece_of(&line, (0.0, chord.norm()), &surface).floor
}

/// The surface, stated about `z` at the origin, on the frame `pose` moves
/// that one to.
fn on_frame(surface: &Surface<f64>, pose: &RigidMotion<f64>) -> Surface<f64> {
    let frame = geom::Frame::new(
        pose.transform_point(Point3::origin()),
        pose.transform_vec(Vec3::unit_z()),
        pose.transform_vec(Vec3::unit_x()),
    );
    match *surface {
        Surface::Sphere { radius, .. } => Surface::Sphere { frame, radius },
        Surface::Cylinder { radius, .. } => Surface::Cylinder { frame, radius },
        Surface::Cone { half_angle, .. } => Surface::Cone { frame, half_angle },
        Surface::Torus { ring, .. } => Surface::Torus { frame, ring },
        Surface::Spindle { sheet, .. } => Surface::Spindle { frame, sheet },
        _ => unreachable!("a surface of revolution"),
    }
}

fn about_z() -> geom::Frame<f64> {
    geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
}

/// What is wrong with the segment from `from` to `to` read against
/// `surface`, its least distance to it `truth`: in each pose and from
/// either end its floor is `truth` to a hundredth of ε, and past the band
/// where `truth` is.
fn wrong_with(
    what: &str,
    surface: &Surface<f64>,
    (from, to): ([f64; 3], [f64; 3]),
    truth: f64,
) -> Vec<String> {
    let mut wrong = Vec::new();
    for (pose, motion) in &poses() {
        for (end, a, b) in [("start", from, to), ("end", to, from)] {
            let got = floor(surface, motion, a, b);
            if (got - truth).abs() > 1e-2 * band().zero()
                || past_the_band(got, band()) != (truth > band().escalate())
            {
                wrong.push(format!(
                    "{what}, {pose}, near its {end}: floor {got:e}, {truth:e} away"
                ));
            }
        }
    }
    wrong
}

/// **A segment along a cone's axis or beside it reads its distance whole,
/// in no cut**: half-angles from thin to flat, on the axis and half an ε,
/// an ε and a thousandth off it, on either nappe's side of the apex, its
/// near end where it stands 9, 11 and 1000 ε from the cone. At offset
/// `x` and height `h` that is `h sin α − x cos α`, least at the near end.
/// Red while such a stretch is read by its box or its distance's gradient
/// alone; where the reading takes one of the cone's two lines (the far
/// nappe's segments off the axis then read too far); and where the
/// offset or the height is not read.
#[test]
fn a_segment_beside_a_cones_axis_reads_its_distance_whole() {
    let eps = band().zero();
    let mut wrong = Vec::new();
    for alpha in [0.01, 0.4, core::f64::consts::FRAC_PI_4, 1.2, 1.55_f64] {
        let cone = Surface::Cone {
            frame: about_z(),
            half_angle: geom::HalfAngle::fixture(alpha),
        };
        let (sin, cos) = alpha.sin_cos();
        for x in [0.0, 0.5 * eps, eps, 1e-3] {
            for bands in [9.0, 11.0, 1000.0] {
                let truth = bands * eps;
                let h = (truth + x * cos) / sin;
                for nappe in [1.0, -1.0] {
                    wrong.extend(wrong_with(
                        &format!("half-angle {alpha}, {x:e} off, {bands} ε, nappe {nappe}"),
                        &cone,
                        ([x, 0.0, nappe * h], [x, 0.0, nappe * (h + 1.0)]),
                        truth,
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A segment along the axis of a round surface that meets it, or that
/// does not, reads its distance to it whole**: from a pole, in and out,
/// 9, 11 and 1000 ε along what separates them, a sphere, an apple and a
/// lemon (`R = ±0.4`, `r = 1`, whose poles stand at `√(r² − R²)`); and
/// beside the axis of a cylinder and of a ring torus, on it (the radius;
/// the hole's) and out where 9 and 11 ε part them. Red where a sheet's
/// `R` is read unsigned off its axis, or a surface is left unread.
#[test]
fn a_segment_beside_a_round_surfaces_axis_reads_its_distance_whole() {
    let eps = band().zero();
    let mut wrong = Vec::new();
    let sheet = |major| Surface::Spindle {
        frame: about_z(),
        sheet: geom::SpindleSheet::fixture(major, 1.0, tol()),
    };
    let sphere = Surface::Sphere {
        frame: about_z(),
        radius: geom::Radius::fixture(1.0, tol()),
    };
    for (what, surface, major) in [
        ("sphere", sphere, 0.0_f64),
        ("apple", sheet(0.4), 0.4),
        ("lemon", sheet(-0.4), -0.4),
    ] {
        for (side, out) in [("in", -1.0), ("out", 1.0)] {
            for bands in [9.0, 11.0, 1000.0] {
                let truth = bands * eps;
                // The height at which the axis stands `truth` off the circle.
                let h = ((1.0 + out * truth).powi(2) - major * major).sqrt();
                wrong.extend(wrong_with(
                    &format!("{what}, {side}, {bands} ε"),
                    &surface,
                    ([0.0, 0.0, h], [0.0, 0.0, h + 0.5 * out]),
                    truth,
                ));
            }
        }
        // Off the axis, across the whole of the height in it.
        let x = 0.1_f64;
        let truth = 1.0 - ((x - major).powi(2) + 0.25).sqrt();
        wrong.extend(wrong_with(
            &format!("{what}, off its axis"),
            &surface,
            ([x, 0.0, -0.5], [x, 0.0, 0.5]),
            truth,
        ));
    }
    let cylinder = Surface::Cylinder {
        frame: about_z(),
        radius: geom::Radius::fixture(0.7, tol()),
    };
    let ring = Surface::Torus {
        frame: about_z(),
        ring: geom::RingTorus::fixture(1.0, 0.3, tol()),
    };
    for (what, surface) in [("cylinder", cylinder), ("ring torus", ring)] {
        for truth in [0.7, 0.699, 11.0 * eps, 9.0 * eps] {
            let x = 0.7 - truth;
            wrong.extend(wrong_with(
                &format!("{what}, {truth:e} from it"),
                &surface,
                ([x, 0.0, -0.8], [x, 0.0, 0.8]),
                truth,
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A stretch that starts at an apex, or crosses it, stands at no
/// distance**: a cone's axis from the apex exactly and through it. Red
/// where the height is read at the stretch's middle alone.
#[test]
fn a_segment_on_a_cones_apex_stands_at_no_floor() {
    let cone = Surface::Cone {
        frame: about_z(),
        half_angle: geom::HalfAngle::fixture(0.4),
    };
    for (what, from) in [("from the apex", 0.0), ("through the apex", -0.3)] {
        for (pose, motion) in &poses() {
            let got = floor(&cone, motion, [0.0, 0.0, from], [0.0, 0.0, 1.0]);
            assert!(got <= 1e-2 * band().zero(), "{what}, {pose}: floor {got:e}");
        }
    }
}

/// **A curve that leaves a cone's apex along its axis is read by its
/// pieces**: an arc of unit radius tangent to the axis at the apex of a
/// right-angled cone, and a cubic of the same shape. At `t` along it the
/// arc stands `(sin t + cos t − 1)/√2` from the cone. Over each doubling
/// of `t` from a thousand ε to a quarter the pieces' floors are past a
/// quarter of `t` and no more than the truth at the piece's near end. Red
/// while such a piece is read by its distance's gradient alone.
#[test]
fn a_curve_tangent_to_a_cones_axis_at_its_apex_is_read_by_its_pieces() {
    let half = core::f64::consts::FRAC_1_SQRT_2;
    let cone = Surface::Cone {
        frame: about_z(),
        half_angle: geom::HalfAngle::fixture(core::f64::consts::FRAC_PI_4),
    };
    let arc = Curve3::circle(
        Point3::new(1.0, 0.0, 0.0),
        Vec3::unit_y(),
        geom_core::Size::fixture(1.0),
        -Vec3::unit_x(),
    );
    let knots =
        geom_core::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let net = [
        [0.0, 0.0],
        [0.0, 1.0 / 3.0],
        [1.0 / 6.0, 2.0 / 3.0],
        [0.5, 1.0],
    ]
    .map(|[x, z]| Point3::new(x, 0.0, z));
    let cubic = Curve3::Nurbs(std::sync::Arc::new(
        geom::NurbsCurve3::new(knots, net.to_vec(), vec![1.0; 4]).unwrap(),
    ));
    let cone = cone.fixture_at(geom_core::lift::Certified);
    let mut wrong = Vec::new();
    for (what, curve) in [("arc", arc), ("cubic", cubic)] {
        let lifted = geom_core::scalar_map::Reads::read_brackets(&curve);
        let mut t = 1e3 * band().zero();
        while t < 0.25 {
            let p = curve.eval(t);
            let truth = half * (p.z.abs() - p.x.abs());
            let got = off_round_along(&cone, &Stretch::of(&lifted, (t, 2.0 * t)).unwrap());
            if !(0.25 * t < got && got <= truth * (1.0 + 1e-9)) {
                wrong.push(format!("{what} at {t:e}: {got:e}, {truth:e} away"));
            }
            t *= 2.0;
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The least distance from `p` to `surface` over its own points, on the
/// meridian at `p`'s azimuth `u`, where the nearest one lies: `v` over the
/// chart's range, the best of a coarse pass closed in on. Never less than
/// the least distance.
fn to_its_points(surface: &Surface<f64>, u: f64, p: Point3<f64>) -> f64 {
    use core::f64::consts::{FRAC_PI_2, PI};
    let (mut lo, mut hi) = match surface {
        Surface::Sphere { .. } => (-FRAC_PI_2, FRAC_PI_2),
        Surface::Torus { .. } => (-PI, PI),
        Surface::Spindle { sheet, .. } => {
            let (major, minor) = sheet.radii();
            let end = (-major / minor).acos();
            (-end, end)
        }
        // One nappe, as a face has.
        Surface::Cone { .. } => (0.0, 8.0),
        Surface::Cylinder { .. } => (-8.0, 8.0),
        _ => unreachable!("a surface of revolution"),
    };
    let (first, last) = (lo, hi);
    let mut best = f64::INFINITY;
    for _ in 0..4 {
        let step = (hi - lo) / 32.0;
        let mut at = lo;
        for i in 0..=32 {
            let v = (lo + step * f64::from(i)).clamp(first, last);
            let d = (surface.eval(u, v) - p).norm();
            if d < best {
                (best, at) = (d, v);
            }
        }
        (lo, hi) = ((at - step).max(first), (at + step).min(last));
    }
    best
}

/// **The half-plane reading is never past the true distance, at each
/// formula's boundary**: against the surface's own points and not the
/// formula, a sheet beside `R = 0` on either side, at the horn and a
/// thousandth short of it, and a lemon about to close, with a sphere, a
/// ring torus, a cylinder and a cone's one nappe. The stretches cross the
/// axis (an enclosure of `ρ` that straddles it), run along it through each
/// pole and past an apex, start nearer the other sheet of the pair than
/// their own, and are spread about the surface; each is read whole and in
/// quarters, as a segment and as an arc through its ends. The reading may be
/// loose, and on each surface some stretch reads more than half its
/// distance. Red where a surface is read off another's formula.
#[test]
fn the_half_plane_reading_is_never_past_the_distance_to_the_surfaces_points() {
    let near_zero = 20.0 * band().escalate();
    let sheet = |major| Surface::Spindle {
        frame: about_z(),
        sheet: geom::SpindleSheet::fixture(major, 1.0, tol()),
    };
    let surfaces = [
        ("apple beside the sphere", sheet(near_zero)),
        ("lemon beside the sphere", sheet(-near_zero)),
        ("apple", sheet(0.4)),
        ("lemon", sheet(-0.4)),
        ("horn", sheet(1.0)),
        ("apple beside the horn", sheet(0.999)),
        ("lemon about to close", sheet(-0.999)),
        (
            "sphere",
            Surface::Sphere {
                frame: about_z(),
                radius: geom::Radius::fixture(1.0, tol()),
            },
        ),
        (
            "ring torus",
            Surface::Torus {
                frame: about_z(),
                ring: geom::RingTorus::fixture(1.0, 0.3, tol()),
            },
        ),
        (
            "cylinder",
            Surface::Cylinder {
                frame: about_z(),
                radius: geom::Radius::fixture(0.7, tol()),
            },
        ),
        (
            "cone",
            Surface::Cone {
                frame: about_z(),
                half_angle: geom::HalfAngle::fixture(0.4),
            },
        ),
    ];
    let mut chords: Vec<([f64; 3], [f64; 3])> = vec![
        // Across the axis: through it, and past it.
        ([-0.2, 0.0, 0.3], [0.2, 0.0, 0.5]),
        ([-0.3, 1e-3, -0.1], [0.3, 1e-3, 0.1]),
        // Along it: through every pole, and past an apex either way.
        ([0.0, 0.0, -1.5], [0.0, 0.0, 1.5]),
        ([0.0, 0.0, -1.0], [0.0, 0.0, -0.05]),
        ([1e-3, 0.0, 0.93], [0.0, 1e-3, 1.4]),
        // Inside the lemon of `R = ±0.4`, beside its wall, and between it
        // and the apple.
        ([0.55, 0.0, -0.1], [0.55, 0.0, 0.1]),
        ([0.65, 0.0, -0.2], [0.7, 0.1, 0.2]),
    ];
    let mut x = 0.321_f64;
    let mut next = || {
        x = (x * 3.917 + 0.31).fract();
        2.0 * x - 1.0
    };
    for _ in 0..5 {
        let p = [1.5 * next(), 1.5 * next(), 1.5 * next()];
        chords.push((
            p,
            [
                p[0] + 0.5 * next(),
                p[1] + 0.5 * next(),
                p[2] + 0.5 * next(),
            ],
        ));
    }
    let mut wrong = Vec::new();
    for (what, surface) in &surfaces {
        let lifted = surface.fixture_at(geom_core::lift::Certified);
        let mut near_the_truth = false;
        for (k, (a, b)) in chords.iter().enumerate() {
            let [a, b] = [a, b].map(|q| Point3::new(q[0], q[1], q[2]));
            let chord = b - a;
            let side = chord.cross(Vec3::new(0.3, 0.5, 0.7));
            // The segment, and the half circle on it.
            let curves = [
                (
                    Curve3::line(a, UnitVec3::squared(chord.normalize())),
                    chord.norm(),
                ),
                (
                    Curve3::circle(
                        a + chord * 0.5,
                        side,
                        geom_core::Size::fixture(0.5 * chord.norm()),
                        -chord,
                    ),
                    core::f64::consts::PI,
                ),
            ];
            for (curve, end) in curves {
                let at = curve.fixture_at(geom_core::lift::Certified);
                let quarter = end / 4.0;
                let pieces = (0..4).map(|i| (quarter * f64::from(i), quarter * f64::from(i + 1)));
                for (t0, t1) in pieces.chain([(0.0, end)]) {
                    let truth = (0..=8)
                        .map(|i| {
                            let p = curve.eval(t0 + (t1 - t0) * f64::from(i) / 8.0);
                            to_its_points(surface, p.y.atan2(p.x), p)
                        })
                        .fold(f64::INFINITY, f64::min);
                    let along = off_round_along(&lifted, &Stretch::of(&at, (t0, t1)).unwrap());
                    let arc = geom::cover::arc_off_round(&lifted, &at, (t0, t1));
                    for (reading, got) in [("along", along), ("arc", arc)] {
                        if got.is_nan() || got > truth + 1e-12 {
                            wrong.push(format!(
                                "{what}, chord {k} over ({t0}, {t1}), {reading}: {got:e} past {truth:e}"
                            ));
                        }
                    }
                    near_the_truth |= truth > 1e-3 && along > 0.5 * truth;
                }
            }
        }
        if !near_the_truth {
            wrong.push(format!("{what}: no stretch reads half its distance"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
