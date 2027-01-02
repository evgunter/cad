//! **Limb 2's bound over the true distance**, by sampling: random poses
//! of a carrier beside each analytic operand whose metre conversion
//! divides by a lever, the lever taken from far past the band down to
//! rounding, through zero inside a part, and across an apex.
//!
//! The oracle is the meridian half-plane's own geometry, spelled here
//! apart from [`projected::Meters`].

use super::*;
use crate::pcurve_cache::Limb2Locus;
use geom_core::Interval;
use geom_core::test_support::RawEnds as _;

/// A pose: what it is, the operand, the carrier, its window, and the
/// distance of a point `(ρ, z)` of the operand's frame from the locus.
struct Pose {
    what: String,
    surface: Surface<f64>,
    carrier: Curve3<f64>,
    window: (f64, f64),
    distance: Box<dyn Fn(f64, f64) -> f64>,
}

fn frame() -> geom::Frame<f64> {
    geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
}

/// The distance of `(ρ, z)` from the arc in `ρ ≥ 0` of the circle of
/// radius `r` about `(major, 0)`: `major < r` a spindle's sheet, whose
/// apexes close it.
fn arc_distance(major: f64, r: f64, rho: f64, z: f64) -> f64 {
    let m = (rho - major).hypot(z);
    if major >= r || (m > 0.0 && major + r * (rho - major) / m >= 0.0) {
        return (m - r).abs();
    }
    let h = ((r - major) * (r + major)).sqrt();
    rho.hypot(z.abs() - h)
}

/// The distance of `(ρ, z)` from a cone's opening nappe, or from both.
fn cone_distance(alpha: f64, both: bool, rho: f64, z: f64) -> f64 {
    let one = |z: f64| {
        let along = rho * alpha.sin() + z * alpha.cos();
        if along >= 0.0 {
            (rho * alpha.cos() - z * alpha.sin()).abs()
        } else {
            rho.hypot(z)
        }
    };
    if both { one(z).min(one(-z)) } else { one(z) }
}

/// A line through the point at `mid` along the unit `dir`.
fn line(mid: Point3<f64>, dir: Vec3<f64>) -> Curve3<f64> {
    Curve3::line(mid, geom::stated_direction(dir))
}

fn poses(g: &mut test_utils::fuzz::Rng) -> Vec<Pose> {
    let mut out = Vec::new();
    let delta = |g: &mut test_utils::fuzz::Rng| {
        let d = g.log_uniform(1e-13, 1e-5);
        if g.below(2) == 0 { d } else { -d }
    };
    // A ring torus by its hole, `major - minor` from wide to rounding,
    // and sheets either side of a horn.
    let kind = g.below(3);
    let minor = g.range(0.3, 3.0);
    // The fixtures refuse a hole that the run's band does not decide.
    let tol = geom_core::Tol::witness();
    let least = 1.01 * Band::linear(tol).unwrap().escalate();
    let hole = g.log_uniform((least / minor).max(5e-8), 0.5) * minor;
    let (major, name) = match kind {
        0 => (minor + hole, "ring"),
        1 => (minor - hole, "apple"),
        _ => (-(minor - hole), "lemon"),
    };
    let torus = if kind == 0 {
        Surface::Torus {
            frame: frame(),
            ring: geom::RingTorus::fixture(major, minor, tol),
        }
    } else {
        Surface::Spindle {
            frame: frame(),
            sheet: geom::SpindleSheet::fixture(major, minor, tol),
        }
    };
    let distance = move |rho: f64, z: f64| arc_distance(major, minor, rho, z);
    let turn = g.range(0.0, core::f64::consts::TAU);
    let radial = Vec3::new(turn.cos(), turn.sin(), 0.0);
    let normal = Vec3::new(-turn.sin(), turn.cos(), 0.0);
    // A meridian circle `δ` off the tube, its zero on the hole's side.
    let d = delta(g);
    let half = g.log_uniform(1e-6, 1.0);
    let off = g.log_uniform(1e-6, 0.5) * if g.below(2) == 0 { 1.0 } else { -1.0 };
    let meridian = Curve3::circle(
        Point3::origin() + radial * major,
        normal,
        geom_core::Size::fixture(minor + d),
        radial * -1.0,
    );
    out.push(Pose {
        what: format!("{name} {major} {minor}: meridian off by {d:e}"),
        surface: torus.clone(),
        carrier: meridian,
        window: (off - half, off + half),
        distance: Box::new(distance),
    });
    // A short line tangent at a point of the tube by the hole, along the
    // meridian or round the axis.
    let v = core::f64::consts::PI + g.log_uniform(1e-6, 0.5) * g.range(-1.0, 1.0).signum();
    let (rho, z) = (major + (minor + d) * v.cos(), (minor + d) * v.sin());
    let at = Point3::origin() + radial * rho + Vec3::unit_z() * z;
    let along = if g.below(2) == 0 {
        (radial * -v.sin()) + Vec3::unit_z() * v.cos()
    } else {
        normal
    };
    let reach = g.log_uniform(1e-8, 1e-3);
    out.push(Pose {
        what: format!("{name} {major} {minor}: tangent line at v={v}, off by {d:e}"),
        surface: torus,
        carrier: line(at, along),
        window: (-reach, reach),
        distance: Box::new(distance),
    });
    // A cone: a ruling moved `δ` out, over a window that may cross the
    // apex or stop short of it, on the nappe and on the double cone.
    let alpha = g.log_uniform(1e-3, 1.4);
    let cone = Surface::Cone(geom::Cone::at_apex(
        frame(),
        geom::ConeSlope::fixture_half_angle(alpha),
    ));
    let ruling = radial * alpha.sin() + Vec3::unit_z() * alpha.cos();
    let out_of = radial * alpha.cos() - Vec3::unit_z() * alpha.sin();
    let far = g.log_uniform(1e-7, 1.0);
    let near = match g.below(3) {
        0 => 0.0,
        1 => g.log_uniform(1e-9, 1.0) * far,
        _ => -g.log_uniform(1e-9, 0.9) * far,
    };
    out.push(Pose {
        what: format!("cone {alpha}: ruling off by {d:e} over [{near:e}, {far:e}]"),
        surface: cone,
        carrier: line(Point3::origin() + out_of * d, ruling),
        window: (near, far),
        distance: Box::new(move |rho, z| cone_distance(alpha, false, rho, z)),
    });
    out
}

/// **No bound that limb 2 reads is under the carrier's true distance**,
/// at 601 samples of its window. A cone read at the face's locus is read
/// on the nappe of its window's middle, and the distance is from that
/// one, a window that crosses the apex onto the other nappe included.
#[test]
fn limb_twos_bound_is_over_the_true_distance() {
    let mut g = test_utils::fuzz::start("limb_twos_bound_is_over_the_true_distance");
    let (mut read, mut cleared) = (0, 0);
    for _ in 0..test_utils::fuzz::scaled(20) {
        let zero = g.log_uniform(1e-12, 1e-5);
        let band = Band::new(zero, 10.0 * zero).unwrap();
        for p in poses(&mut g) {
            for locus in [Limb2Locus::Face, Limb2Locus::Carrier] {
                let half_angle = match p.surface {
                    Surface::Cone(cone) => Some(cone.slope().half_angle()),
                    _ => None,
                };
                let middle = p.carrier.eval(0.5 * (p.window.0 + p.window.1)).z;
                let Ok(got) = limb2_offset_sup(&p.carrier, p.window, &p.surface, locus, band)
                else {
                    continue;
                };
                let upper = got.upper();
                if !upper.is_finite() {
                    continue;
                }
                read += 1;
                cleared += u32::from(upper <= zero);
                for k in 0..=600 {
                    let t = p.window.0 + (p.window.1 - p.window.0) * f64::from(k) / 600.0;
                    let q = p.carrier.eval(t);
                    let (rho, z) = (q.x.hypot(q.y), q.z);
                    let far = match (half_angle, locus) {
                        (Some(alpha), Limb2Locus::Carrier) => cone_distance(alpha, true, rho, z),
                        (Some(alpha), Limb2Locus::Face) if middle <= 0.0 => {
                            cone_distance(alpha, false, rho, -z)
                        }
                        _ => (p.distance)(rho, z),
                    };
                    assert!(
                        far <= upper + 4e-15 * (1.0 + far),
                        "{} {locus:?} at zero {zero:e}: {far:e} at {t:e} over the bound {upper:e}",
                        p.what
                    );
                }
            }
        }
    }
    assert!(read > 20 && cleared > 0, "{read} read, {cleared} cleared");
}

/// **A nappe's part is not read at the double cone's distance.** Points
/// beside the mirror nappe where the opening nappe's lever is still
/// positive: `√|f|` is the distance from the nearer generator line, the
/// mirror's, and is far under the point's distance from the opening
/// nappe, which is the apex's and which the bound holds. On the double
/// cone the same part is read at `√|f|`, which is its distance's bound
/// there.
///
/// Red where `√|f|` alone is taken on a nappe, and, at the narrow cone,
/// where the distance from the nappe's line is taken with the foot behind
/// the apex.
#[test]
fn a_nappes_reading_is_not_undercut_by_the_double_cones() {
    let pt = |x: f64| Interval::from_bounds(x, x);
    for alpha in [0.05, 0.5, 1.2_f64] {
        let (sin, cos) = alpha.sin_cos();
        for by in [1e-3, 1e-6, 1e-9] {
            // One metre down the mirror's ruling, `by` outside it.
            let (rho, z) = (sin + by * cos, -cos + by * sin);
            let (a, b) = (rho * cos - z * sin, rho * cos + z * sin);
            let read = |locus| {
                projected::Meters::Cone {
                    radius: pt(0.0),
                    sin: pt(sin),
                    cos: pt(cos),
                    locus,
                }
                .certified(pt((a * b).abs()), (pt(rho), pt(rho)), (z, z), |lever| {
                    lever.is_certified() && lever.lo() > 0.0
                })
                .unwrap()
                .hi()
            };
            let nappe = read(projected::Locus::Nappe(crate::Nappe::Opening));
            let both = read(projected::Locus::Carrier);
            let (far, near) = (
                cone_distance(alpha, false, rho, z),
                cone_distance(alpha, true, rho, z),
            );
            assert!(
                far <= nappe * (1.0 + 1e-14),
                "{alpha} {by:e}: {nappe:e} under {far:e}"
            );
            assert!(near <= both * (1.0 + 1e-6), "{alpha} {by:e}: {both:e}");
            assert!(both < 0.9 * far, "{alpha} {by:e}: the two part");
        }
    }
}

/// **A part with no certified bound refuses, and never reads as zero.** A
/// degree-1 net on a plane at `Interval`, its last control's height no
/// certified enclosure (`√[−1, 1]`): the limb refuses; and where a break
/// before that part lies a metre off the plane, the rounds stop on the
/// break with the miss, and the bound over the window is none, which
/// [`projected::OffsetRead::upper`] reads as NaN.
///
/// Red where a NaN bound is read as `0`, in the round or in the miss.
#[test]
fn a_part_with_no_certified_bound_reads_no_bound() {
    let at = Interval::from_f64;
    let uncertified = Interval::from_bounds(-1.0, 1.0).sqrt();
    let band = Band::new(1e-9, 1e-8).unwrap();
    let plane =
        Surface::Plane { frame: frame() }.fixture_at(geom_core::lift::Stated(Interval::from_f64));
    let read = |mid: f64| {
        let knots =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
        let control = [0.0, 0.5, 1.0].map(|x| Point3::new(x, 0.0, 0.0)).to_vec();
        let net = geom::NurbsCurve3::new(knots, control, vec![1.0; 3]).unwrap();
        let Curve3::Nurbs(net) = Curve3::Nurbs(std::sync::Arc::new(net))
            .fixture_at(geom_core::lift::Stated(Interval::from_f64))
        else {
            unreachable!("a lifted net is a net")
        };
        // Controls are told apart by their `x`, which nothing moves.
        let net = net.map_points(|p| {
            let z = if p.x.lo() == 1.0 {
                uncertified
            } else if p.x.lo() == 0.5 {
                at(mid)
            } else {
                at(0.0)
            };
            Point3::new(p.x, p.y, z)
        });
        limb2_offset_sup(
            &Curve3::Nurbs(std::sync::Arc::new(net)),
            (at(0.0), at(1.0)),
            &plane,
            Limb2Locus::Face,
            band,
        )
    };
    let on = read(0.0);
    assert!(
        matches!(on, Err(PcurveCertifyError::ImageMismatch { .. })),
        "{on:?}"
    );
    let off = read(1.0).unwrap();
    assert!(
        matches!(
            off.offset,
            projected::Offset::Miss {
                bound: Err(PcurveCertifyError::ImageMismatch { .. }),
                ..
            }
        ),
        "{off:?}"
    );
    assert!(off.upper().is_nan() && off.floor() > 0.1, "{off:?}");
}

/// A ruling of the cone of half-angle `alpha` moved `by` off it on the
/// outside, over `window`: what limb 2 reads of it as a face's edge.
fn ruling_off(alpha: f64, by: f64, window: (f64, f64)) -> f64 {
    let cone = Surface::Cone(geom::Cone::at_apex(
        frame(),
        geom::ConeSlope::fixture_half_angle(alpha),
    ));
    let (sin, cos) = alpha.sin_cos();
    let carrier = line(
        Point3::new(by * cos, 0.0, -by * sin),
        Vec3::new(sin, 0.0, cos),
    );
    let band = Band::new(4.5e-9, 4.5e-8).unwrap();
    limb2_offset_sup(&carrier, window, &cone, Limb2Locus::Face, band)
        .unwrap()
        .upper()
}

/// **A ruling that ends on its cone's apex certifies whatever the last
/// place of its direction**: the slant of a dimple 5 m across, revolved a
/// quarter turn, its direction as one rotation rounds it and as another
/// does, a unit in the last place shorter. Both lie on the cone to about
/// `1e-16` m. The shorter one's last part is `1.8e-15` m long beside the
/// apex, where the lever's floor is nothing against its greatest.
///
/// Red where a nappe's part is read by its lever alone: the shorter one
/// is then told as 23 m off.
#[test]
fn a_ruling_into_its_apex_certifies_a_last_place_short() {
    let cone = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(
            Point3::new(0.0, -0.100_000_000_000_000_09, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        geom::ConeSlope::fixture_half_angle(1.373_400_766_945_016),
    ));
    let zero = Band::linear(geom_core::Tol::witness()).unwrap().zero();
    // Each a length at which the quotient has the row's bits.
    for (x, y, z, long) in [
        (
            -6.004_324_928_953_171e-17,
            0.196_116_135_138_184_04,
            0.980_580_675_690_920_2,
            1.0,
        ),
        (
            -6.004_324_928_953_17e-17,
            0.196_116_135_138_184_02,
            0.980_580_675_690_920_1,
            7.0,
        ),
    ] {
        let dir = geom_core::UnitVec3::along(Vec3::new(x, y, z) * long);
        assert_eq!(dir.get().to_array(), [x, y, z], "the row's own bits");
        let carrier = Curve3::Line(geom::Line {
            origin: Point3::new(3.061_616_997_868_383e-16, -1.1, -5.0),
            dir,
        });
        let read = limb2_offset_sup(
            &carrier,
            (0.0, 5.099_019_513_592_784_5),
            &cone,
            Limb2Locus::Face,
            Band::linear(geom_core::Tol::witness()).unwrap(),
        )
        .unwrap();
        assert!(read.upper() <= zero, "{x} {y} {z}: {read:?}");
    }
}

/// **A ruling refused beside its apex is told by a distance of its own
/// size**: on a cone of half-angle `1.5e-3`, one `1e-7` m off and one
/// `5.9e-9` m off over `[0, 0.0675]`, each past the band.
///
/// Red where a nappe's part is read by its lever alone (43.8 m and
/// 29.3 m).
#[test]
fn a_ruling_refused_beside_its_apex_is_told_near_its_distance() {
    for (by, most) in [(1e-7, 1e-5), (5.9e-9, 1e-6)] {
        let told = ruling_off(1.5e-3, by, (0.0, 0.0675));
        println!("[limb 2] a ruling {by:e} m off is told as {told:e} m");
        assert!(
            by * (1.0 - 1e-6) <= told && told <= most,
            "{by:e}: {told:e}"
        );
    }
}

/// **A face's reading never clears a carrier on the other nappe**: a
/// ruling run past its apex, on the double cone at every parameter, its
/// window's middle on the face's nappe and its far end `past` behind the
/// apex, `past` metres from that nappe on a cone narrower than a right
/// angle and `past·sin 2α` on a wider one.
///
/// Red where `√|f|` alone reads the part behind the apex: it is zero
/// there, and the edge clears.
#[test]
fn a_ruling_run_past_its_apex_is_read_from_its_own_nappe() {
    for alpha in [1.5e-3, 0.05, 0.5, 1.2] {
        for past in [1e-6, 1e-3, 0.4] {
            let told = ruling_off(alpha, 0.0, (-past, 1.0));
            let far = cone_distance(alpha, false, past * alpha.sin(), -past * alpha.cos());
            assert!(
                far * (1.0 - 1e-9) <= told && told <= 4.0 * far,
                "{alpha}, {past:e} past: {told:e} for {far:e}"
            );
        }
    }
}

/// **No reading of a nappe's part is under the distance of a point of
/// it**: random boxes of the meridian half-plane beside the apex, ahead
/// of its plane, behind it and across it, over cones from narrow to
/// nearly flat, each box's points sampled and `|f|`'s greatest taken over
/// them. Both nappes, the mirror read on the box turned over.
#[test]
fn a_nappes_reading_is_over_its_parts_distance() {
    let mut g = test_utils::fuzz::start("a_nappes_reading_is_over_its_parts_distance");
    let pt = |x: f64| Interval::from_bounds(x, x);
    for i in 0..test_utils::fuzz::scaled(4000) {
        let alpha = match g.below(3) {
            0 => g.log_uniform(1e-3, 0.1),
            1 => g.range(0.1, 1.4),
            _ => core::f64::consts::FRAC_PI_2 - g.log_uniform(1e-3, 0.1),
        };
        let (sin, cos) = alpha.sin_cos();
        // The box's middle: on this nappe, on the other, or anywhere.
        let slant = g.log_uniform(1e-9, 1.0);
        let (rho, z) = match g.below(3) {
            0 => (slant * sin, slant * cos),
            1 => (slant * sin, -slant * cos),
            _ => {
                let turn = g.range(0.0, core::f64::consts::PI);
                (slant * turn.sin(), slant * turn.cos())
            }
        };
        let (dr, dz) = (
            slant * g.log_uniform(1e-9, 2.0),
            slant * g.log_uniform(1e-9, 2.0),
        );
        let (rho, z) = (((rho - dr).max(0.0), rho + dr), (z - dz, z + dz));
        let (mut f, mut far) = (0.0_f64, 0.0_f64);
        for a in 0..=8 {
            for b in 0..=8 {
                let q = rho.0 + (rho.1 - rho.0) * f64::from(a) / 8.0;
                let h = z.0 + (z.1 - z.0) * f64::from(b) / 8.0;
                f = f.max(((q * cos - h * sin) * (q * cos + h * sin)).abs());
                far = far.max(cone_distance(alpha, false, q, h));
            }
        }
        // `|f|` peaks at a corner of the box or where it meets an axis,
        // so the samples miss none of it by more than rounding but there.
        if z.0 < 0.0 && z.1 > 0.0 {
            f = f.max((rho.1 * cos).powi(2));
        }
        let f = f * (1.0 + 1e-12);
        for (nappe, z) in [
            (crate::Nappe::Opening, z),
            (crate::Nappe::Mirror, (-z.1, -z.0)),
        ] {
            let read = projected::Meters::Cone {
                radius: pt(0.0),
                sin: pt(sin),
                cos: pt(cos),
                locus: projected::Locus::Nappe(nappe),
            }
            .certified(pt(f), (pt(rho.0), pt(rho.1)), z, |lever| {
                lever.is_certified() && lever.lo() > 0.0
            })
            .unwrap()
            .hi();
            assert!(
                far <= read * (1.0 + 1e-9),
                "draw {i}, {nappe:?}, {alpha}, rho {rho:?} z {z:?}: {read:e} under {far:e}; {}",
                test_utils::fuzz::replay()
            );
        }
    }
}

/// A nappe's reading of a part in the meridian half-plane of the opening
/// nappe: `|f|` at most `f`, `ρ` and `z` in their ranges.
fn nappe_read(alpha: f64, f: f64, rho: (f64, f64), z: (f64, f64)) -> f64 {
    let pt = |x: f64| Interval::from_bounds(x, x);
    let (sin, cos) = alpha.sin_cos();
    projected::Meters::Cone {
        radius: pt(0.0),
        sin: pt(sin),
        cos: pt(cos),
        locus: projected::Locus::Nappe(crate::Nappe::Opening),
    }
    .certified(pt(f), (pt(rho.0), pt(rho.1)), z, |lever| {
        lever.is_certified() && lever.lo() > 0.0
    })
    .unwrap()
    .hi()
}

/// **The foot is read at the part's near corner**: a bent part that goes
/// from beside the mirror nappe up at one radius to the nappe, and out
/// along it, so its far radius is ahead of the apex and its start, a metre
/// away, is behind.
///
/// Red where the foot is read at the far radius.
#[test]
fn the_foot_is_read_at_the_parts_near_corner() {
    let alpha = 0.05_f64;
    let (sin, cos) = alpha.sin_cos();
    let (rho0, z0) = ((1.5 * alpha).sin(), -(1.5 * alpha).cos());
    let rho1 = 1.02 * z0.abs() * cos / sin;
    let form = |r: f64, z: f64| ((r * cos - z * sin) * (r * cos + z * sin)).abs();
    let f = form(rho0, 0.0).max(form(rho0, z0)) * (1.0 + 1e-12);
    let read = nappe_read(alpha, f, (rho0, rho1), (z0, rho1 * cos / sin));
    assert!(
        read >= 1.0 - 1e-12,
        "the corner is 1 m from the nappe: {read:e}"
    );
}

/// **A part behind the apex's plane with its foot ahead reads no more than
/// its box's farthest corner**, which is nearer than its form or its lever
/// tells there.
///
/// Red where the box's corners are not read.
#[test]
fn a_part_behind_the_plane_reads_at_most_its_farthest_corner() {
    let alpha = 1.0_f64;
    let (sin, cos) = alpha.sin_cos();
    let (rho, z) = ((1.0, 1.1), (-0.1, -0.01));
    let form = |r: f64, z: f64| (r * cos - z * sin) * (r * cos + z * sin);
    let f = form(rho.0, z.0).max(form(rho.1, z.1));
    let corner = rho.1 * cos - z.0 * sin;
    let read = nappe_read(alpha, f, rho, z);
    assert!(read <= corner * (1.0 + 1e-12), "{read:e} for {corner:e}");
}

/// **An edge within ε of a wide cone certifies beside its apex**: a ruling
/// `0.8` ε outside its nappe all along, on either nappe. Its points run
/// behind the apex's plane there, by nearly as much as they are off.
///
/// Red where the box's corners are not read, and where the depth behind
/// the plane is added to `√|f|` as a distance.
#[test]
fn an_edge_within_eps_of_a_wide_cone_certifies_beside_its_apex() {
    let zero = 1e-9;
    let band = Band::new(zero, 10.0 * zero).unwrap();
    for alpha in [1.5, 1.55, 1.57_f64] {
        let (sin, cos) = alpha.sin_cos();
        let cone = Surface::Cone(geom::Cone::at_apex(
            frame(),
            geom::ConeSlope::fixture_half_angle(alpha),
        ));
        let by = 0.8 * zero;
        for up in [1.0, -1.0] {
            let ruling = line(
                Point3::new(by * cos, 0.0, -by * sin * up),
                Vec3::new(sin, 0.0, cos * up),
            );
            let read =
                limb2_offset_sup(&ruling, (0.0, 1.0), &cone, Limb2Locus::Face, band).unwrap();
            assert!(read.upper() <= zero, "{alpha} {up}: {:e}", read.upper());
        }
    }
}
