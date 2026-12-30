//! **A stretch beside the axis of a surface of revolution**
//! ([`super::off_round_along`]), where a point has a circle of nearest
//! points on the surface and its distance no gradient: each read whole, by
//! the floor the asks read first ([`super::piece_of`]), beside its least
//! distance in closed form; and the half-plane readings against the
//! surface's own points, and beside the older floors.

use geom::{Curve3, Surface};
use geom_core::{Band, Point3, RigidMotion, Tol, UnitVec3, Vec3};

use super::rows::{floors, to_its_points};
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
    let line = Curve3::line(p(from), UnitVec3::along(chord.normalize()));
    let surface = on_frame(surface, pose).fixture_at(geom_core::lift::Certified);
    let line = line.fixture_at(geom_core::lift::Certified);
    piece_of(&line, (0.0, chord.norm()), &surface).floor
}

/// The surface, stated about `z` at the origin, on the frame `pose` moves
/// that one to.
fn on_frame(surface: &Surface<f64>, pose: &RigidMotion<f64>) -> Surface<f64> {
    let mut moved = surface.clone();
    let frame = moved.frame_mut().unwrap();
    *frame = frame.moved(pose);
    moved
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
/// an ε and a thousandth off it, its
/// near end where it stands 9, 11 and 1000 ε from the cone. At offset
/// `x` and height `h` over the apex that is `h sin α − x cos α`, and as far
/// under the apex it is `h sin α + x cos α` where the foot on the ruling is
/// past the apex, and else the way to the apex, `√(x² + h²)`, each least at
/// the near end. Red while such a stretch is read by its box or its distance's
/// gradient alone; where one under the apex is read off the ruling's line;
/// and where the offset or the height is not read.
#[test]
fn a_segment_beside_a_cones_axis_reads_its_distance_whole() {
    let eps = band().zero();
    let mut wrong = Vec::new();
    for alpha in [0.01, 0.4, core::f64::consts::FRAC_PI_4, 1.2, 1.55_f64] {
        let cone = Surface::Cone(geom::Cone::at_apex(
            about_z(),
            geom::ConeSlope::fixture_half_angle(alpha),
        ));
        let (sin, cos) = alpha.sin_cos();
        for x in [0.0, 0.5 * eps, eps, 1e-3] {
            for bands in [9.0, 11.0, 1000.0] {
                let truth = bands * eps;
                let h = (truth + x * cos) / sin;
                // Under the apex the ruling runs `s` of its way before the
                // point's foot: the foot is on the cone where `s ≥ 0`.
                let (e, s) = (x * cos + h * sin, x * sin - h * cos);
                let behind = e.hypot(s.min(0.0));
                for (side, up, truth) in [("over", 1.0, truth), ("under", -1.0, behind)] {
                    wrong.extend(wrong_with(
                        &format!("half-angle {alpha}, {x:e} off, {bands} ε, {side} the apex"),
                        &cone,
                        ([x, 0.0, up * h], [x, 0.0, up * (h + 1.0)]),
                        truth,
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A segment along the axis of a round surface that meets it, or that
/// does not, reads the distance to its circle or its wall whole**: from a
/// pole, in and out, 9, 11 and 1000 ε along what separates them, a sphere,
/// an apple and a lemon (`R = ±0.4`, `r = 1`, whose poles stand at
/// `√(r² − R²)`); and beside the axis of a cylinder and of a ring torus, on
/// it (the radius; the hole's) and out where 9 and 11 ε part them. A
/// sheet's circle is a bound from below: inside the apple's pole and
/// outside the lemon's tip the sheet's nearest point is the pole itself,
/// which is farther. Red where a sheet is left unread or its `R` is read
/// unsigned. A sphere, a cylinder and a ring torus are read here by the
/// level they stand at ([`super::off_level`]).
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
    let cone = Surface::Cone(geom::Cone::at_apex(
        about_z(),
        geom::ConeSlope::fixture_half_angle(0.4),
    ));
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
    let cone = Surface::Cone(geom::Cone::at_apex(
        about_z(),
        geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
    ));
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

/// **Each half-plane reading clears, off each surface it is read on, a
/// stretch that no other floor does**: along the stretch
/// ([`off_round_along`]), a segment on the axis of a cone, an apple and a
/// lemon, and an arc in a plane along the axis of a cylinder and a ring
/// torus; jointly along an arc ([`geom::cover::arc_form`], in the signed
/// forms' floor), one about
/// the axis of the cone and the lemon and one in a tilted plane off the
/// others. In both poses the named reading is past the band and every other
/// floor reads no distance.
///
/// Off a cylinder and a ring torus the reading along the stretch is asked turned
/// alone. At rest the axis is a coordinate axis, so `ρ` and `h` are read off two
/// coordinates of the piece, and the reading along it is the arithmetic of the
/// piece's own box over again ([`super::about_its_middle`]): no stretch is its
/// alone there. Red where the reading leaves the surface unread.
#[test]
fn each_half_plane_reading_clears_what_no_other_floor_does() {
    use Vec3 as V;
    let sheet = |major| Surface::Spindle {
        frame: about_z(),
        sheet: geom::SpindleSheet::fixture(major, 1.0, tol()),
    };
    let cone = Surface::Cone(geom::Cone::at_apex(
        about_z(),
        geom::ConeSlope::fixture_half_angle(0.4),
    ));
    let cylinder = Surface::Cylinder {
        frame: about_z(),
        radius: geom::Radius::fixture(0.7, tol()),
    };
    let ring = Surface::Torus {
        frame: about_z(),
        ring: geom::RingTorus::fixture(1.0, 0.3, tol()),
    };
    let tilted = V::new(1.0, 0.0, 1.0);
    let mut wrong = Vec::new();
    for (pose, motion) in &poses() {
        let at = |p: [f64; 3]| motion.transform_point(Point3::new(p[0], p[1], p[2]));
        let on_axis = |from: f64, to: f64| {
            let up = UnitVec3::along(motion.transform_vec(V::unit_z()));
            (Curve3::line(at([0.0, 0.0, from]), up), (0.0, to - from))
        };
        let arc = |c: [f64; 3], n: V<f64>, u: V<f64>, r: f64, t: (f64, f64)| {
            let [n, u] = [n, u].map(|v| motion.transform_vec(v));
            (Curve3::circle(at(c), n, geom_core::Size::fixture(r), u), t)
        };
        let coaxial = |h: f64, r: f64| arc([0.0, 0.0, h], V::unit_z(), V::unit_x(), r, (0.0, 3.0));
        let beside = |c: [f64; 3], n: V<f64>, r: f64, t: (f64, f64)| {
            arc(c, n, n.cross(V::new(0.0, 1.0, 2.0)), r, t)
        };
        let rows = [
            ("along", "cone", &cone, on_axis(0.5, 1.0)),
            ("along", "apple", &sheet(0.4), on_axis(-0.3, 0.3)),
            ("along", "lemon", &sheet(-0.4), on_axis(-0.3, 0.3)),
            (
                "along",
                "cylinder",
                &cylinder,
                beside([-0.6, 0.0, 0.6], V::unit_x(), 0.6, (0.15, 1.05)),
            ),
            (
                "along",
                "ring torus",
                &ring,
                beside([-1.1, 0.0, -0.7], V::new(1.0, 1.0, 0.0), 0.8, (3.0, 4.2)),
            ),
            ("forms", "cone", &cone, coaxial(0.5, 2.0)),
            (
                "forms",
                "apple",
                &sheet(0.4),
                beside([-0.3, 0.0, -0.2], tilted, 0.6, (-2.3, -0.9)),
            ),
            ("forms", "lemon", &sheet(-0.4), coaxial(0.0, 0.3)),
            (
                "forms",
                "cylinder",
                &cylinder,
                beside([1.0, 0.0, 0.7], tilted, 0.8, (-0.05, 2.0)),
            ),
            (
                "forms",
                "ring torus",
                &ring,
                beside([1.5, 0.0, 0.4], tilted, 0.7, (0.1, 1.6)),
            ),
        ];
        for (reading, what, surface, (curve, t)) in rows {
            let round = matches!(what, "cylinder" | "ring torus");
            if reading == "along" && round && *pose == "at rest" {
                continue;
            }
            let curve = curve.fixture_at(geom_core::lift::Certified);
            let surface = on_frame(surface, motion).fixture_at(geom_core::lift::Certified);
            let floors = floors(&curve, t, &surface);
            let right = floors.iter().all(|&(name, floor)| {
                if name == reading {
                    past_the_band(floor, band())
                } else {
                    floor <= 0.0
                }
            });
            if !right {
                wrong.push(format!("{what}, {pose}, by {reading}: {floors:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **No floor is past the true distance, the half-plane readings'
/// included, at each formula's boundary**: against the surface's own points and not the
/// formula, a sheet beside `R = 0` on either side, at the horn and a
/// thousandth short of it, and a lemon about to close, with a ring torus,
/// a cylinder and a cone. The stretches cross the
/// axis (an enclosure of `ρ` that straddles it), run along it through each
/// pole and past an apex, start nearer the other sheet of the pair than
/// their own, and are spread about the surface; each is read whole and in
/// quarters, as a segment and as an arc through its ends. The half-plane
/// reading may be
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
            Surface::Cone(geom::Cone::at_apex(
                about_z(),
                geom::ConeSlope::fixture_half_angle(0.4),
            )),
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
                    Curve3::line(a, UnitVec3::along(chord.normalize())),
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
                // Its distance at each sixteenth, and the least over a range.
                let step = end / 16.0;
                let off: [f64; 17] = core::array::from_fn(|i| {
                    to_its_points(surface, curve.eval(step * i as f64), 3)
                });
                for (i, j) in [(0_u8, 4_u8), (4, 8), (8, 12), (12, 16), (0, 16)] {
                    let (t0, t1) = (step * f64::from(i), step * f64::from(j));
                    let truth = off[usize::from(i)..=usize::from(j)]
                        .iter()
                        .copied()
                        .fold(f64::INFINITY, f64::min);
                    let along = off_round_along(&lifted, &Stretch::of(&at, (t0, t1)).unwrap());
                    for (reading, got) in floors(&at, (t0, t1), &lifted) {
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
