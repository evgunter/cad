//! Rows of a section ellipse's image on its cone ([`FocalTrig`]) and of
//! [`Trig::psi`]'s two enclosures: against the cone's own points and rates,
//! at random cones and planes; how far a row that misses its section is let
//! off; and what the carrier arm must not part by it.

use super::*;
use test_utils::fuzz::{Rng, replay, scaled, start};

/// A cone and a plane that cuts it in an ellipse, in f64: the section's row,
/// the cone it is on, and the plane's unit normal and a point of it.
struct Cut {
    cone: Surface<Interval>,
    /// The cone's own separator, its upper nappe's.
    own: Psi,
    image: FocalImage<f64>,
    n: Vec3<f64>,
    q: Point3<f64>,
    size: f64,
    /// The row's constant slant, from the apex wherever the cone is held.
    slant: f64,
}

fn lift(v: Vec3<f64>) -> Vec3<Interval> {
    v.map(iv0)
}

fn lift_point(p: Point3<f64>) -> Point3<Interval> {
    Point3::new(iv0(p.x), iv0(p.y), iv0(p.z))
}

/// The section of the cone of half-angle `alpha` about `axis` by the plane
/// whose normal is `axis` tilted `tilt` toward the azimuth `u0`, `size` along
/// the axis from the apex, the row's parameter begun at `t0`. An ellipse
/// where `tan alpha · tan tilt < 1`. The cone is held at its apex.
fn cut(
    world: (Point3<f64>, Vec3<f64>, Vec3<f64>),
    plane: (f64, f64, f64),
    start: (f64, f64, f64),
) -> Cut {
    cut_held(world, plane, start, 0.75 * plane.0.tan())
}

/// [`cut`] of the cone held at its circle of radius `held`, its row's slants
/// from there, or at its apex where that is zero.
fn cut_held(
    (apex, axis, u_ref): (Point3<f64>, Vec3<f64>, Vec3<f64>),
    (alpha, tilt, size): (f64, f64, f64),
    (u0, t0, sense): (f64, f64, f64),
    held: f64,
) -> Cut {
    let e = alpha.tan() * tilt.tan();
    // `n·p = size·cos tilt` on the ruling at `u`: `v·(cos α·cos tilt + sin
    // α·sin tilt·cos(u − u0)) = size·cos tilt`.
    let c = size / (alpha.cos() * (1.0 - e.powi(2)));
    let (s0, c0) = t0.sin_cos();
    let v_ref = axis.cross(u_ref);
    let toward = u_ref * u0.cos() + v_ref * u0.sin();
    let about = |o: Point3<f64>| geom::Frame::new(lift_point(o), lift(axis), lift(u_ref));
    let frame = about(apex);
    let slope = geom::ConeSlope::fixture_half_angle(iv0(alpha));
    let (sin, cos) = slope.sin_cos();
    let cone = if held == 0.0 {
        geom::Cone::at_apex(frame, slope)
    } else {
        geom::Cone::at_circle(
            about(apex + axis * (held / alpha.tan())),
            geom::Radius::fixture(iv0(held), tol()),
            slope,
        )
    };
    Cut {
        own: Psi::Carrier(Implicit::Cone {
            apex: frame.origin(),
            axis: frame.axis_unit(),
            cos,
            sin,
            nappe: iv0(1.0),
        }),
        cone: Surface::Cone(cone),
        image: FocalImage {
            u0,
            t0,
            second: geom_brep::Channel::Free {
                c: c - held / alpha.sin(),
                a: -e * c * c0,
                b: -e * c * s0,
                l: 0.0,
            },
            beta: e / (1.0 + (1.0 - e.powi(2)).sqrt()),
            sense,
        },
        n: axis * tilt.cos() + toward * tilt.sin(),
        q: apex + axis * size,
        size,
        slant: c,
    }
}

/// The least circle a drawn cone is held at: a radius is no radius to a fixture
/// within ten ε, and this is a hundred at 1e-6, the coarsest ε the rows run at.
const LEAST_HELD: f64 = 1e-4;

/// [`cut`] in a random frame, of eccentricity to `0.98`, from a thousandth to
/// a thousand in size, half of them held at a circle a tenth to ten times as
/// far from the apex as the plane, and of [`LEAST_HELD`] in radius at the least.
/// Every draw builds: none is thrown away.
fn random_cut(rng: &mut Rng) -> Cut {
    let mut unit = || {
        Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(0.1, 1.0),
        )
    };
    let axis = unit().normalize();
    let across = unit();
    let u_ref = (across - axis * across.dot(axis)).normalize();
    let alpha = rng.range(0.05, 1.5);
    let e = rng.range(0.0, 0.98);
    let size = rng.log_uniform(1e-3, 1e3);
    let apex = Point3::new(
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
    );
    let sense = if rng.unit() < 0.5 { 1.0 } else { -1.0 };
    let held = if rng.unit() < 0.5 {
        // The plane's own circle, whose least is half of `LEAST_HELD`.
        let level = size * alpha.tan();
        rng.log_uniform((0.1 * level).max(LEAST_HELD), 10.0 * level)
    } else {
        (0.75 * size * alpha.tan()).max(LEAST_HELD)
    };
    cut_held(
        (apex, axis, u_ref),
        (alpha, (e / alpha.tan()).atan(), size),
        (rng.range(-7.0, 7.0), rng.range(-7.0, 7.0), sense),
        held,
    )
}

/// The cut's slant, its constant and its cosine and sine terms about the
/// vertex, moved by `by`.
fn missing(image: &FocalImage<f64>, by: [f64; 3]) -> FocalImage<f64> {
    let [c, a, b, l] = image.second.coefficients();
    let (s0, c0) = image.t0.sin_cos();
    FocalImage {
        second: geom_brep::Channel::Free {
            c: c + by[0],
            a: a + by[1] * c0 - by[2] * s0,
            b: b + by[1] * s0 + by[2] * c0,
            l,
        },
        ..*image
    }
}

fn image_of(cut: &Cut, image: &FocalImage<f64>) -> FocalTrig {
    FocalTrig::of(&cut.cone, &focal(image)).expect("a section's row on its cone")
}

/// The face's own point on `image` at `t`: the cone at the stored row's chart
/// point.
fn on_face(cut: &Cut, image: &FocalImage<f64>, t: f64) -> Point3<Interval> {
    let q = Pcurve::FocalSection(point(image)).eval(iv0(t));
    cut.cone.eval(q.x, q.y)
}

fn overlap(a: Interval, b: Interval) -> bool {
    a.lo() <= b.hi() && b.lo() <= a.hi()
}

/// **The ellipse is the face's own image of its row, points and rates**, at
/// random cones, planes and places on the section: the cone's point at the
/// stored row's chart point is on the ellipse at the same parameter to within
/// `off` and the two readings' widths, `off` is rounding, and the chart rate
/// mapped by the cone's own derivatives is the ellipse's velocity. The cone's
/// points and derivatives are its evaluator's, and none of the closed form's.
/// Red if the eccentricity, the foci's side, the sense, the row's own start
/// or either axis is wrong.
#[test]
fn a_section_rows_ellipse_is_the_faces_image_points_and_rates() {
    let mut rng = start("section_ellipse_points");
    let (mut far, mut cases) = (Vec::new(), 0);
    for case in 0..scaled(150) {
        let cut = random_cut(&mut rng);
        let image = image_of(&cut, &cut.image);
        let scale = cut.slant + 1.0;
        let chart = focal(&cut.image);
        for _ in 0..8 {
            cases += 1;
            let t = rng.range(-10.0, 10.0);
            let gap = (on_face(&cut, &cut.image, t) - image.trig.point(iv0(t))).norm();
            let [u, v] = chart.at(iv0(t));
            let (along_u, along_v) = (cut.cone.deriv_u(u, v), cut.cone.deriv_v(u, v));
            let mapped =
                along_u * chart.rate(Axis::U, iv0(t)) + along_v * chart.rate(Axis::V, iv0(t));
            let drift = (mapped - image.trig.jets(iv0(t)).0).norm();
            if gap.lo() > image.off.hi()
                || gap.hi() > 1e-12 * scale
                || image.off.hi() > 1e-14 * scale
                || drift.hi() > 1e-10 * scale
            {
                far.push((case, t, scale, gap, image.off, drift));
            }
        }
    }
    assert!(
        far.is_empty() && cases > 0,
        "{} of {cases}, first {:?} ({})",
        far.len(),
        far.first(),
        replay()
    );
}

/// **A slender cone's section is read to a rounding of its figure**, its apex a
/// thousand kilometres off: a millionth of a radian, held at a circle of radius 1,
/// cut 0.3 off square. The ellipse, its bound and the face's own points agree
/// to a few roundings of the figure. Red if the radius at the circle is left out,
/// or the row's own start.
#[test]
fn a_slender_cones_section_is_read_off_its_circle() {
    let world = (
        Point3::new(0.0, 0.0, -1e6),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let cut = cut_held(world, (1e-6, 0.3, 1e6), (0.4, 0.2, 1.0), 1.0);
    let image = image_of(&cut, &cut.image);
    assert!(image.off.hi() < 1e-14, "off by {:?}", image.off);
    for k in 0..16 {
        let t = TURN * f64::from(k) / 16.0;
        let gap = (on_face(&cut, &cut.image, t) - image.trig.point(iv0(t))).norm();
        assert!(gap.hi() < 1e-13, "at {t}: {gap:?}");
    }
}

/// **A row that misses its section is off the ellipse by no more than `off`,
/// whichever ways its two relations miss**: its cosine and sine terms moved
/// each way, together and apart, the face's point is within `off` of the
/// ellipse all round it, and somewhere comes within a part in fifty of the
/// longer of the two misses, so `off` is no slack bound. Red if either
/// relation's miss is left out, or the two are let cancel.
#[test]
fn a_row_that_misses_its_section_is_off_the_ellipse_by_no_more_than_its_bound() {
    let mut rng = start("section_ellipse_misses");
    for case in 0..scaled(20) {
        let cut = random_cut(&mut rng);
        let Surface::Cone(cone) = &cut.cone else {
            unreachable!()
        };
        let sin = cone.slope().sin().hi();
        let by = cut.size * rng.log_uniform(1e-9, 1e-2);
        for (a, b) in [(1, 0), (0, 1), (1, 1), (1, -1), (-1, 1), (-1, -1), (2, -1)] {
            let (a, b) = (f64::from(a) * by, f64::from(b) * by);
            let row = missing(&cut.image, [0.0, a, b]);
            let image = image_of(&cut, &row);
            let off = image.off.hi();
            let mut most = 0.0_f64;
            for k in 0..64 {
                let t = row.t0 + TURN * f64::from(k) / 64.0;
                let gap = (on_face(&cut, &row, t) - image.trig.point(iv0(t))).norm();
                assert!(
                    gap.lo() <= off,
                    "case {case}, moved {a:e} {b:e}, at {t}: {gap:?} past {off:e} ({})",
                    replay()
                );
                most = most.max(gap.hi());
            }
            assert!(
                most >= 0.98 * sin * a.abs().max(b.abs())
                    && off <= 1.001 * sin * (a.abs() + b.abs()) + 1e-12 * (1.0 + cut.size),
                "case {case}, moved {a:e} {b:e}: at most {most:e} of {off:e} ({})",
                replay()
            );
        }
    }
}

/// **`ψ` along the ellipse holds `ψ` of the cone's own points**, over spans
/// from a rounding to a whole turn, for a row on its section and one a
/// thousandth off it, under every separator it is read by: the cutting plane,
/// the row's own cone, and a plane, a cylinder, a sphere, a cone and a ring
/// torus standing anywhere. Under its own cone and plane a row on its section
/// reads rounding over a cell. Red if the slack for the row's miss is
/// left off, if it is not scaled by a linear separator's gradient, or if
/// either of [`Trig::psi`]'s two enclosures misses the value.
#[test]
fn a_separators_value_along_the_ellipse_holds_its_value_on_the_face() {
    let mut rng = start("section_ellipse_psi");
    let (mut missed, mut read) = (Vec::new(), [0_u32; 7]);
    for case in 0..scaled(300) {
        let cut = random_cut(&mut rng);
        let off = [0.0, 1e-3 * cut.size][case % 2];
        let row = missing(&cut.image, [0.0, off, -off]);
        let form = Form::of(&cut.cone, focal(&row)).expect("a form");
        assert!(matches!(form, Form::Focal { .. }), "read by the ellipse");
        let r = |rng: &mut Rng| rng.range(-1.0, 1.0);
        let axis = lift(Vec3::new(r(&mut rng), r(&mut rng), 1.2).normalize());
        let near = on_face(&cut, &cut.image, r(&mut rng) * 3.0);
        let place = near + lift(Vec3::new(r(&mut rng), r(&mut rng), r(&mut rng)) * cut.size);
        let along = geom_core::UnitVec3::along(axis);
        let radius = iv0(cut.size * rng.range(0.1, 1.0));
        let carriers = [
            Psi::Linear {
                n: lift(cut.n * 3.0),
                q: lift_point(cut.q),
            },
            cut.own,
            Psi::Linear {
                n: axis * iv0(2.5),
                q: place,
            },
            Psi::Carrier(Implicit::Cylinder {
                o: place,
                axis: along,
                r: radius,
            }),
            Psi::Carrier(Implicit::Sphere {
                c: place,
                r: radius,
            }),
            Psi::Carrier(Implicit::Cone {
                apex: place,
                axis: along,
                cos: iv0(0.8),
                sin: iv0(0.6),
                nappe: iv0(1.0),
            }),
            Psi::Carrier(Implicit::Torus {
                c: place,
                axis: along,
                major: radius * iv0(3.0),
                minor: radius,
            }),
        ];
        let start = rng.range(-7.0, 7.0);
        for width in [0.0, 1e-9, 1e-3, 0.3, TURN] {
            let t = Interval::from_bounds(start, start + width);
            for (k, psi) in carriers.iter().enumerate() {
                let Some(value) = form.psi(psi, t).filter(|v| v.is_certified()) else {
                    continue;
                };
                read[k] += 1;
                if k < 2 && off == 0.0 && width < 0.01 {
                    let most = value.lo().abs().max(value.hi().abs());
                    let scale = cut.slant + 1.0;
                    assert!(most <= 1e-10 * scale, "rounding: {value:?} at {scale}");
                }
                for i in 0..=8 {
                    let s = (start + width * f64::from(i) / 8.0).min(start + width);
                    let own = psi.value(on_face(&cut, &row, s)).expect("a closed form");
                    if !overlap(own, value) {
                        missed.push((case, k, width, s, own, value));
                    }
                }
            }
        }
    }
    assert!(
        missed.is_empty() && read.iter().all(|&n| n > 0),
        "read {read:?}, {} missed, first {:?} ({})",
        missed.len(),
        missed.first(),
        replay()
    );
}

/// **A row's miss is spent out of the one ε its value is compared with**: the
/// cutting plane moved off its section and the row moved off it, each small
/// enough to pass alone, pass where the three terms they come to (the plane's
/// move, the ellipse's, and the bound on the row's miss of its ellipse) are
/// within ε together, and not where they are past it. No row that passes has
/// its face past ε, sampled on the cone. Red if the bound is held to ε beside
/// the value and not in it.
#[test]
fn a_rows_miss_and_a_planes_share_one_epsilon() {
    let eps = band().zero();
    let world = (
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
    );
    // The arc near the section's far vertex, where a miss of the cosine term
    // moves the face most squarely off the plane.
    let cut = cut(world, (0.6, 0.4, 1.0), (0.3, 0.0, 1.0));
    let t = Interval::from_bounds(-0.01, 0.01);
    let unit = missing(&cut.image, [0.0, 1.0, 0.0]);
    let (whole, moved) = (image_of(&cut, &cut.image), image_of(&cut, &unit));
    let off_plane = |v: Vec3<Interval>| v.dot(lift(cut.n)).hi();
    // A miss of one moves the ellipse this far off the plane, and the face.
    let ellipse = off_plane(moved.trig.point(iv0(0.0)) - whole.trig.point(iv0(0.0)));
    let face = off_plane(on_face(&cut, &unit, 0.0) - on_face(&cut, &cut.image, 0.0));
    let bound = moved.off.hi();
    for (row_off, plane_off) in [
        (0.0, 0.0),
        (0.0, 0.9),
        (0.4, 0.0),
        (0.4, 0.4),
        (0.3, 0.2),
        (-0.4, 0.4),
        (0.7, 0.7),
        (3.0, 0.0),
        (3.0, -3.0 * ellipse / bound),
    ] {
        let miss = row_off * eps / bound;
        let row = missing(&cut.image, [0.0, miss, 0.0]);
        let form = Form::of(&cut.cone, focal(&row)).expect("a form");
        let psi = Psi::Linear {
            n: lift(cut.n),
            q: lift_point(cut.q - cut.n * (plane_off * eps)),
        };
        let value = form.psi(&psi, t).expect("read");
        let sum = (plane_off + row_off * ellipse / bound).abs() + row_off.abs();
        assert!((sum - 1.0).abs() > 0.05, "clear of the band's edge: {sum}");
        assert_eq!(
            is_zero(value, band()),
            sum < 1.0,
            "row {row_off} ε, plane {plane_off} ε, {sum} ε in all: {value:?}"
        );
        let own = psi.value(on_face(&cut, &row, 0.0)).expect("read");
        let stands = plane_off * eps + miss * face;
        assert!(
            (own.lo() - stands).abs() < 1e-14 && (sum > 1.0 || stands.abs() < eps),
            "the face stands {stands:e} off the plane: {own:?}"
        );
    }
}

/// **Nothing is read under a cone whose apex the ellipse runs level with or
/// past, or along a section through its own apex**: the factor `ψ` is divided
/// out by is then not positive, so no value is read and the carrier arm signs
/// nothing. A parabola's `β` builds no image at all
/// (`a_focal_image_builds_only_with_its_kepler_parameter_strictly_inside_one`).
#[test]
fn nothing_is_read_past_a_cones_apex() {
    let world = (
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let cut = cut(world, (0.5, 0.6, 1.0), (0.0, 0.0, 1.0));
    let form = Form::of(&cut.cone, focal(&cut.image)).expect("a form");
    let height = |t: f64| on_face(&cut, &cut.image, t).z.lo();
    let (low, high) = (height(0.0), height(core::f64::consts::PI));
    let cone_at = |z: f64, nappe: f64| {
        let (sin, cos) = 0.5f64.sin_cos();
        Psi::Carrier(Implicit::Cone {
            apex: Point3::new(iv0(0.0), iv0(0.0), iv0(z)),
            axis: geom_core::UnitVec3::exact_z(),
            cos: iv0(cos),
            sin: iv0(sin),
            nappe: iv0(nappe),
        })
    };
    let turn = Interval::from_bounds(0.0, TURN);
    assert!(low < high && low > 0.0, "a tilted section above the apex");
    assert!(form.psi(&cone_at(0.0, 1.0), turn).is_some(), "the control");
    for (z, nappe) in [
        (low, 1.0),
        (0.5 * (low + high), 1.0),
        (high + 0.1, 1.0),
        (0.0, -1.0),
    ] {
        assert!(
            form.psi(&cone_at(z, nappe), turn).is_none(),
            "an apex at {z}, nappe {nappe}"
        );
    }
    let through = missing(&cut.image, {
        let [_, a, _, _] = cut.image.second.coefficients();
        [-cut.slant, -a, 0.0]
    });
    let form = Form::of(&cut.cone, focal(&through)).expect("a form");
    assert!(
        form.psi(&cone_at(0.0, 1.0), turn).is_none(),
        "every ruling at the apex"
    );
}

/// **`ψ` along a curve, asked of [`Trig::psi`] itself, holds `ψ` at every
/// parameter, under each separator**: random curves of the form at random stand
/// from a plane (as a linear separator, a plane carrier and an anchored one), a
/// cylinder, a sphere, a cone and a ring torus, over spans from a point to a whole
/// turn. `ψ` is formed apart, in `f64`, from the point's place about the carrier's
/// axis. Nearly every curve stands far off the carrier's zero set, where the
/// first enclosure holds `ψ` by its symmetry alone. Red if that enclosure is of
/// a multiple of `ψ`, or of its size without its sign.
#[test]
fn a_curves_own_reading_holds_the_value_under_every_separator() {
    let mut rng = start("trig_psi_arms");
    let (mut read, mut negative) = ([0_u32; 7], [0_u32; 7]);
    for case in 0..scaled(60) {
        let mut v = |k: f64| Vec3::new(rng.range(-k, k), rng.range(-k, k), rng.range(-k, k));
        let (c, a, b) = (Point3::origin() + v(1.0), v(0.6), v(0.6));
        let axis = (v(1.0) + Vec3::new(0.0, 0.0, 1.5)).normalize();
        let o = Point3::origin() + v(1.0);
        // Under the curve, for a nappe to hold it.
        let apex = o - axis * 4.0;
        let (r, big) = (rng.range(0.1, 0.8), rng.range(1.0, 2.0));
        let (sin, cos) = rng.range(0.2, 1.2).sin_cos();
        let curve = Trig {
            c: lift_point(c),
            a: lift(a),
            b: lift(b),
        };
        let (at, along) = (lift_point(o), geom_core::UnitVec3::along(lift(axis)));
        let separators = [
            Psi::Linear {
                n: lift(axis),
                q: at,
            },
            Psi::Carrier(Implicit::Plane {
                o: at,
                n: lift(axis),
            }),
            Psi::Anchored(anchored::Anchored::at(vertex(1), at, lift(axis))),
            Psi::Carrier(Implicit::Cylinder {
                o: at,
                axis: along,
                r: iv0(r),
            }),
            Psi::Carrier(Implicit::Sphere { c: at, r: iv0(r) }),
            Psi::Carrier(Implicit::Cone {
                apex: lift_point(apex),
                axis: along,
                cos: iv0(cos),
                sin: iv0(sin),
                nappe: iv0(1.0),
            }),
            Psi::Carrier(Implicit::Torus {
                c: at,
                axis: along,
                major: iv0(big),
                minor: iv0(r),
            }),
        ];
        let truth = |k: usize, t: f64| {
            let p = c + a * t.cos() + b * t.sin();
            let from = |q: Point3<f64>| {
                let h = (p - q).dot(axis);
                (h, (p - q - axis * h).norm())
            };
            let (h, rho) = from(o);
            match k {
                0..=2 => h,
                3 => rho - r,
                4 => rho.hypot(h) - r,
                5 => {
                    let (h, rho) = from(apex);
                    rho * cos - h * sin
                }
                _ => (rho - big).hypot(h) - r,
            }
        };
        let from = rng.range(-7.0, 7.0);
        for width in [0.0, 1e-6, 0.1, TURN] {
            let t = Interval::from_bounds(from, from + width);
            for (k, psi) in separators.iter().enumerate() {
                let Some(value) = curve.psi(psi, t) else {
                    continue;
                };
                assert!(value.is_certified(), "separator {k}: {value:?}");
                read[k] += 1;
                for i in 0..=8 {
                    let s = from + width * f64::from(i) / 8.0;
                    let own = truth(k, s);
                    negative[k] += u32::from(own < -0.05);
                    assert!(
                        value.lo() - 1e-13 <= own && own <= value.hi() + 1e-13,
                        "case {case}, separator {k} at {s} of {t:?}: ψ {own}, read {value:?} ({})",
                        replay()
                    );
                }
            }
        }
    }
    assert!(read.iter().all(|&n| n > 0), "read under each: {read:?}");
    assert!(
        negative.iter().all(|&n| n > 0),
        "either side of each: {negative:?}"
    );
}

/// **A value whose rounding passes ε at the size of the figure is read to a
/// point's rounding in a small cell** ([`Trig::psi`]): the cutting plane's
/// ellipse a hundred in size, under the cone, the polynomial
/// reads wider than the least ε at every width of `t`, and the two met read
/// within it once `t` is a hundred-millionth wide. Red if the mean value form is
/// not read, or is read at a rate over less than the cell.
#[test]
fn a_small_cells_value_is_read_to_a_points_rounding_at_any_size() {
    let world = (
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let cut = cut(world, (0.5, 0.8, 100.0), (0.0, 0.0, 1.0));
    let image = image_of(&cut, &cut.image);
    let (sin, cos) = 0.5f64.sin_cos();
    let own = Psi::Carrier(Implicit::Cone {
        apex: Point3::origin().map(iv0),
        axis: geom_core::UnitVec3::exact_z(),
        cos: iv0(cos),
        sin: iv0(sin),
        nappe: iv0(1.0),
    });
    let most = |v: Interval| v.lo().abs().max(v.hi().abs());
    for width in [1e-8, 1e-10, 1e-12] {
        let t = Interval::from_bounds(0.0, width);
        let formed = most(image.trig.psi_formed(&own, t).expect("read"));
        let met = most(image.trig.psi(&own, t).expect("read"));
        assert!(formed > 1e-12, "the polynomial at {width:e}: {formed:e}");
        assert!(met < 7e-13, "the two met at {width:e}: {met:e}");
    }
}

/// **A plane that cuts the cone's face just past the edge they are said to
/// share is signed by neither carrier, and so not parted, where one through the
/// edge is.** The plane's face is inside the ellipse; the cone's is on either
/// side of the arc, far from the apex and near it. The plane stands off its
/// section, either way along its normal, so that at the cell's arc it is 1.5, 5
/// and 100 ε from the cone. Asked of the arm itself: the cone signing the
/// plane's face, and the plane signing the cone's in a cell along the arc. And
/// of the pair, in either order, where the cone's face is a corner of the arc
/// and an edge with no image in its chart, which no reading presents, so that
/// one arm is all there is.
///
/// What makes each a crossing is read off the two surfaces and no row: on the
/// face's side of the arc the cone's own points stand on both sides of the
/// moved plane where it is moved into the face, and on one side where it is
/// moved off. Red if a miss past ε is conceded to either image.
#[test]
fn a_plane_past_the_shared_ellipse_is_not_parted_along_it() {
    let eps = band().zero();
    let world = (
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let s = cone();
    let none = FacePoses::default();
    let poses = Poses::none(&none);
    let (mut crossed, mut clear) = (0, 0);
    // Small enough that a cell's rounding is within ε, and large enough that
    // the cell holds the farthest move.
    let size = (eps * 1e10).clamp(0.02, 1.0);
    // (tilt, the arc's azimuths off its vertex): the second stands the arc a
    // twentieth of its semi-axis from the apex.
    for (tilt, nus) in [(0.3, (0.4, 1.0)), (1.05, (0.1, 0.5))] {
        let image = cut(world, (ALPHA, tilt, size), (0.4, 0.0, 1.0)).image;
        let (from, to) = (anomaly_of(&image, nus.0), anomaly_of(&image, nus.1));
        let (corner, far) = (stored(&image, to), stored(&image, from));
        let middle = 0.5 * (from + to);
        let along = stored(&image, middle);
        // The ellipse, moved along the plane's normal, leaves the cone at that
        // normal's part along the cone's own.
        let (_, _, _, out) = ellipse_of(&image);
        let normal = s.point_normal(along.0, along.1);
        let share = lift(out).dot(normal).abs().lo() / normal.norm().hi();
        let h = 0.02 * corner.1;
        for below in [true, false] {
            let top = (corner.0, corner.1 * if below { 1.5 } else { 0.5 });
            let mut arc = section_rim(11, [3, 1], &image, (from, to));
            arc.uses[0].plus = !below;
            let mut other = if below {
                line_rim(10, [2, 1], Axis::U, top, corner)
            } else {
                line_rim(10, [1, 2], Axis::U, corner, top)
            };
            (other.uses[0].iso, other.uses[0].image) = (None, None);
            let wall = Boundary {
                sense: geom_brep::FaceSense::ALONG,
                edges: vec![other, arc],
                vertices: BTreeMap::from([
                    (vertex(1), on_cone(corner.0, corner.1)),
                    (vertex(2), on_cone(top.0, top.1)),
                    (vertex(3), on_cone(far.0, far.1)),
                ]),
                extent: Some([
                    (corner.0 - 1.5, corner.0 + 1.5),
                    (0.4 * corner.1, 1.6 * corner.1),
                ]),
                facts: Some(Facts::default()),
                ..Boundary::default()
            };
            for off in [0.0, 1.5, -1.5, 5.0, -5.0, 100.0, -100.0] {
                let ((plane, stands), cutting) = plane_side(&image, (from, to), off * eps / share);
                // The oracle: the cone's points from the arc to the cell's
                // far side, on the face's side of it, off the moved plane.
                let mut sides = [0_u32; 2];
                for j in 0..=64 {
                    let past = h * 2.0_f64.powi(j - 64);
                    let v = along.1 + if below { -past } else { past };
                    let z = (on_cone(along.0, v) - stands).dot(lift(out));
                    sides[0] += u32::from(z.lo() > 0.0);
                    sides[1] += u32::from(z.hi() < 0.0);
                }
                let crosses = sides[0] > 0 && sides[1] > 0;
                if off != 0.0 {
                    crossed += u32::from(crosses);
                    clear += u32::from(!crosses);
                }
                let local = |edges: Vec<usize>, vertices| Local { edges, vertices };
                let arc_near = local(vec![1], Vec::new());
                let corner_near = local(vec![0, 1], vec![vertex(1)]);
                let rim_near = local(vec![0], Vec::new());
                let beside = Piece {
                    toward: None,
                    face: slotmap::KeyData::from_ffi((1u64 << 32) | 1).into(),
                    surface: &s,
                    whole: false,
                    boundary: &wall,
                    u: (along.0 - 0.005, along.0 + 0.005),
                    v: (along.1 - 0.25 * h, along.1 + 0.25 * h),
                    local: &arc_near,
                    ball: Ball::holding(origin(), origin()),
                };
                let at_corner = Piece {
                    u: (corner.0 - 0.02, corner.0 + 0.02),
                    v: (corner.1 - h, corner.1 + h),
                    local: &corner_near,
                    ..beside
                };
                let at_mid = plane_chart(&image, middle);
                let inside = Piece {
                    face: slotmap::KeyData::from_ffi((1u64 << 32) | 2).into(),
                    surface: &plane,
                    boundary: &cutting,
                    u: (at_mid.0 - 0.25 * h, at_mid.0 + 0.25 * h),
                    v: (at_mid.1 - 0.25 * h, at_mid.1 + 0.25 * h),
                    local: &rim_near,
                    ..beside
                };
                let what = format!("tilt {tilt}, below {below}, {off} ε off, crosses {crosses}");
                for (sep, of, arc) in [(&beside, &inside, 0), (&inside, &beside, 1)] {
                    let read = present(of, &[arc], &[], band(), &poses);
                    let Ok(Presentation::Of(p)) = &read else {
                        panic!("{what}: presented: {:?}", read.err());
                    };
                    let Zero::Curve(_, c) = &p.zero else {
                        panic!("{what}: by its arc");
                    };
                    assert!(
                        matches!(c.form, Form::Focal { .. } | Form::Harmonic { .. }),
                        "{what}: by a form"
                    );
                    let psi = signing_carrier(true, sep, band()).expect("a carrier");
                    assert_eq!(
                        sign_on(&psi, None, p, None, band()).is_some(),
                        off == 0.0,
                        "{what}: {:?}",
                        c.psi(&psi)
                    );
                }
                assert!(
                    present(&at_corner, &[1], &[], band(), &poses).is_err(),
                    "{what}: the corner is unread"
                );
                for (p, q, shared) in [(&at_corner, &inside, (1, 0)), (&inside, &at_corner, (0, 1))]
                {
                    let near = Near {
                        edges: vec![shared],
                        vertices: Vec::new(),
                    };
                    let got = departure(p, q, &near, band(), true, (&none, &none));
                    assert_eq!(
                        matches!(got, Outcome::Certified { .. }),
                        off == 0.0,
                        "{what}: {got:?}"
                    );
                }
            }
        }
    }
    assert_eq!(
        (crossed, clear),
        (12, 12),
        "moved into the face, and off it"
    );
}

/// The section ellipse of `image` on [`cone`]: its centre, its semi-axes, and
/// the plane's normal.
fn ellipse_of(image: &FocalImage<f64>) -> (Vec3<f64>, Vec3<f64>, Vec3<f64>, Vec3<f64>) {
    let on = |t: f64| {
        let p = on_cone_at(image, t);
        Vec3::new(p.x, p.y, p.z)
    };
    let (near, far) = (on(0.0), on(core::f64::consts::PI));
    let centre = (near + far) * 0.5;
    let (major, minor) = (near - centre, on(core::f64::consts::FRAC_PI_2) - centre);
    let out = major.cross(minor) * (1.0 / (major.norm() * minor.norm()));
    (centre, major, minor, out)
}

fn on_cone_at(image: &FocalImage<f64>, t: f64) -> Point3<f64> {
    let ((u, v), (s, c)) = (stored(image, t), ALPHA.sin_cos());
    Point3::new(v * s * u.cos(), v * s * u.sin(), v * c)
}

/// The ellipse's point at `t` in the chart [`plane_side`] gives its plane.
fn plane_chart(image: &FocalImage<f64>, t: f64) -> (f64, f64) {
    let (_, major, minor, _) = ellipse_of(image);
    (major.norm() * t.cos(), minor.norm() * t.sin())
}

/// **The plane of `image`'s section stood `by` off it along its normal, and
/// its face inside the ellipse there**, bounded by the arc over `span` (key
/// 11), its image the ellipse in the plane's own chart. With the plane, a point
/// of it.
fn plane_side(
    image: &FocalImage<f64>,
    span: (f64, f64),
    by: f64,
) -> ((Surface<Interval>, Point3<Interval>), Boundary) {
    let (centre, major, minor, out) = ellipse_of(image);
    let origin = Point3::origin() + centre + out * by;
    let (p, q) = (major.norm(), minor.norm());
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            lift_point(origin),
            lift(out).normalize(),
            lift(major).normalize(),
        ),
    };
    let carrier = Curve3::ellipse(
        lift_point(origin),
        lift(out),
        geom_core::Size::fixture(iv0(p)),
        geom_core::Size::fixture(iv0(q)),
        lift(major),
    )
    .expect("the section's ellipse");
    let mut rim = section_rim(11, [3, 1], image, span);
    rim.uses[0].curve = Some(ChartCurve::harmonic_for_tests(Harmonic {
        p0: [iv0(0.0); 2],
        pa: [iv0(p), iv0(0.0)],
        pb: [iv0(0.0), iv0(q)],
        pl: [iv0(0.0); 2],
    }));
    rim.arc = Some(RunEdge::new(carrier, (iv0(span.0), iv0(span.1))));
    let ends = [(3, span.0), (1, span.1)].map(|(n, t)| {
        let at = on_cone_at(image, t) + out * by;
        (vertex(n), lift_point(at))
    });
    let boundary = Boundary {
        sense: geom_brep::FaceSense::ALONG,
        edges: vec![rim],
        vertices: ends.into_iter().collect(),
        facts: Some(Facts::default()),
        ..Boundary::default()
    };
    ((plane, lift_point(origin)), boundary)
}

/// **A run past the shared arc's end is on the separator only where the next
/// edge is too** ([`Curved::run_zero`]): the cone's face about the vertex where
/// two shared arcs of one section meet is presented by the first run on along
/// the second, and the section's plane is zero along both. Under a plane
/// through the first arc's own ellipse that a second arc leaves, the curve is
/// zero and the run is not. Red if the run is read zero by its first arc alone.
#[test]
fn a_run_past_the_arcs_end_is_zero_only_where_the_next_arc_is() {
    let s = cone();
    let local = at_the_corner();
    let whole = seam_section(true, None);
    let mut left = seam_section(true, None);
    // The second arc from the same vertex along the same tangent, on a section
    // a hundredth longer: off the first's plane everywhere else.
    let Some(curve) = left.edges[1].uses[0].curve.clone() else {
        unreachable!()
    };
    let Pcurve::FocalSection(second) = curve.row().clone() else {
        unreachable!()
    };
    let [c, a, b, l] = second.second.coefficients();
    left.edges[1].uses[0].curve = ChartCurve::focal_for_tests(FocalImage {
        second: geom_brep::Channel::Free {
            c: c + iv0(0.01),
            a,
            b: b + iv0(0.01),
            l,
        },
        ..second
    });
    let (centre, _, _, out) = ellipse_of(&section(0.0, true));
    let psi = Psi::Linear {
        n: lift(out),
        q: lift_point(Point3::origin() + centre),
    };
    for (what, b, zero) in [
        ("one section", &whole, true),
        ("the second leaves", &left, false),
    ] {
        let (u, v) = near(ABOUT);
        let piece = about_the_seam(&s, b, &local, 1, (u, v));
        let read = present_chart(&piece, &[0, 1], &[vertex(1)], band());
        let Ok(Presentation::Of(p)) = &read else {
            panic!("{what}: presented: {:?}", read.err());
        };
        let Zero::Curve(_, c) = &p.zero else {
            panic!("{what}: by a curve");
        };
        assert!(c.run.is_some() && c.next.is_some(), "{what}: run on: {c:?}");
        assert!(
            c.psi(&psi).is_some_and(|v| is_zero(v, band())),
            "{what}: the first arc is on the plane"
        );
        assert_eq!(c.run_zero(&psi, band()), zero, "{what}");
    }
}

/// **The wall of another cone through [`cone`]'s ruling at `u`**: its axis
/// leans off the ruling square to [`cone`]'s wall, so the two walls cross there
/// at a right angle, at every point of the ruling, and stands `by` off it
/// square to [`cone`]'s wall. The ruling is its `u = 0`, edge 10 (index 0) from
/// `v` to `v + length`, and its face lies on `side` of it. The face's boundary
/// runs on past the end (vertex 2) as long again, on the same line, along an
/// edge of its own (edge 12, index 1).
fn wall_across(
    (u, v): (f64, f64),
    length: f64,
    (side, by): (f64, f64),
) -> (Surface<Interval>, Boundary) {
    let half = 0.7;
    let (s, c) = ALPHA.sin_cos();
    let ruling = Vec3::new(s * u.cos(), s * u.sin(), c);
    let across = Vec3::new(-u.sin(), u.cos(), 0.0);
    let out = Vec3::new(c * u.cos(), c * u.sin(), -s);
    let (sin, cos) = half.sin_cos();
    let surface = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(
            lift_point(Point3::origin() + out * by),
            lift(ruling * cos - across * sin),
            lift(ruling * sin + across * cos),
        ),
        geom::ConeSlope::fixture_half_angle(iv0(half)),
    ));
    // The face lies left of its loop: to the low side of a ruling run up.
    let along = |n: u64, ends: [u64; 2], (lo, hi): (f64, f64)| {
        let mut rim = line_rim(n, ends, Axis::U, (u, lo), (u, hi));
        rim.uses[0].plus = side < 0.0;
        rim.uses[0].image = Some([(0.0, lo), (0.0, hi)].map(p2));
        rim.uses[0].iso = Some(Iso {
            held: Axis::U,
            at: iv0(0.0),
            full: false,
        });
        rim
    };
    let (end, far) = (v + length, v + 2.0 * length);
    let boundary = Boundary {
        sense: geom_brep::FaceSense::ALONG,
        edges: vec![along(10, [1, 2], (v, end)), along(12, [2, 5], (end, far))],
        vertices: BTreeMap::from([
            (vertex(1), on_cone(u, v)),
            (vertex(2), on_cone(u, end)),
            (vertex(5), on_cone(u, far)),
        ]),
        extent: Some([if side > 0.0 { (0.0, 1.0) } else { (-1.0, 0.0) }, (v, far)]),
        facts: Some(Facts::default()),
        ..Boundary::default()
    };
    (surface, boundary)
}

/// **A wall whose ruling stands past ε off the cone they are said to share it
/// with is not parted along it, nor is a cell that runs on past the shared
/// ruling's end.** The cone's face is a corner of the ruling and an edge with no
/// image in its chart, which no reading presents, so the one arm is the cone's
/// carrier signing the other wall. The control, the ruling on both walls, is
/// parted, in a cell short enough that the value along it is read within ε.
/// Either side of the ruling, in either order. Red if a side's value is
/// conceded past ε, or the shared edge is read on past its end.
#[test]
fn a_wall_past_the_shared_ruling_is_not_parted_along_it() {
    let eps = band().zero();
    let (s, (mut unread, (cu, cv))) = (cone(), ruling_corner(0.4, 0.4));
    unread.edges[1].uses[0].curve = None;
    unread.extent = Some([(cu - 1.5, cu), (cv - 0.3, cv + 1.0)]);
    unread.facts = Some(Facts::default());
    let local = |edges, vertices| Local { edges, vertices };
    let corner = local(vec![0, 1], vec![vertex(1)]);
    let (ruling, past_its_end) = (
        local(vec![0], Vec::new()),
        local(vec![0, 1], vec![vertex(2)]),
    );
    let near = Near {
        edges: vec![(0, 0)],
        vertices: Vec::new(),
    };
    let none = FacePoses::default();
    let poses = Poses::none(&none);
    let short = 1e-2 * eps.sqrt();
    let cases = [0.0, 1.5, -1.5, 5.0, -5.0, 100.0, -100.0].map(|off| (off, false));
    for (off, over) in cases.into_iter().chain([(0.0, true)]) {
        for length in [short, 1e-2] {
            for side in [1.0, -1.0] {
                let (other, wall) = wall_across((cu, cv), 0.9, (side, off * eps));
                let x = Piece {
                    toward: None,
                    face: slotmap::KeyData::from_ffi((1u64 << 32) | 1).into(),
                    surface: &s,
                    whole: false,
                    boundary: &unread,
                    u: (cu - 0.01, cu + 0.01),
                    v: (cv - 0.01, cv + 0.01),
                    local: &corner,
                    ball: Ball::holding(origin(), origin()),
                };
                let start = cv + if over { 0.9 - 0.5 * length } else { 0.1 };
                let y = Piece {
                    face: slotmap::KeyData::from_ffi((1u64 << 32) | 2).into(),
                    surface: &other,
                    boundary: &wall,
                    u: if side > 0.0 {
                        (0.0, 0.1 * length)
                    } else {
                        (-0.1 * length, 0.0)
                    },
                    v: (start, start + length),
                    local: if over { &past_its_end } else { &ruling },
                    ..x
                };
                assert!(
                    present(&x, &[0], &[], band(), &poses).is_err(),
                    "the corner is unread"
                );
                // The control's longer cell may be read or split.
                if off == 0.0 && !over && length != short {
                    continue;
                }
                for (p, q) in [(&x, &y), (&y, &x)] {
                    let got = departure(p, q, &near, band(), true, (&none, &none));
                    assert_eq!(
                        matches!(got, Outcome::Certified { .. }),
                        off == 0.0 && !over,
                        "{off} ε off, {length:e} long, past the end {over}, side {side}: {got:?}"
                    );
                }
            }
        }
    }
}
