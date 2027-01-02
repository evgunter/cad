//! **What a ray against a torus answers, pose by pose**: each count, and a
//! touch; roots that are on the tube; and a ring of a thousand kilometres.

#![allow(clippy::unwrap_used, clippy::panic, clippy::float_cmp)]

use super::*;
use geom_brep::curve_face::line_quadric::line_torus_roots;
use geom_brep::quartic::QuarticRoots;
use geom_core::{Band, Point3, Tol, Vec3};

const R_MAJOR: f64 = 1.0;
const R_MINOR: f64 = 0.3;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn centre() -> Point3<f64> {
    Point3::new(0.0, 0.0, 0.0)
}

fn axis() -> Vec3<f64> {
    Vec3::new(0.0, 1.0, 0.0)
}

fn roots(q: Point3<f64>, d: Vec3<f64>) -> Result<QuarticRoots<f64>, RootRefusal> {
    line_torus_roots(
        geom::Line {
            origin: q,
            dir: geom_core::UnitVec3::along(d),
        },
        geom::Line {
            origin: centre(),
            dir: geom::stated_direction(axis()),
        },
        R_MAJOR,
        R_MINOR,
        band(),
    )
}

/// **The census.** Every outcome the arm can answer, reached by a real
/// pose on a real torus.
#[test]
fn every_outcome_is_reached_by_a_real_pose() {
    let mut miss = 0;
    let mut two = 0;
    let mut four = 0;
    let mut uncertain = 0;
    // A lattice of origins and directions, plus the named poses: through
    // the hole (four roots), along the axis (a miss), tangent to the top
    // circle (uncertain), and a generic pierce (two).
    let mut poses = vec![
        (centre(), Vec3::new(1.0, 0.0, 0.0)),
        (centre(), Vec3::new(0.0, 1.0, 0.0)),
        (Point3::new(0.0, R_MINOR, R_MAJOR), Vec3::new(1.0, 0.0, 0.0)),
        (Point3::new(3.0, 0.2, 0.1), Vec3::new(-1.0, -0.05, 0.0)),
    ];
    for i in 0..7 {
        for j in 0..5 {
            let x = -1.8 + 0.6 * f64::from(i);
            let y = -0.6 + 0.3 * f64::from(j);
            poses.push((Point3::new(x, y, 0.35), Vec3::new(0.31, 0.17, 0.93)));
            poses.push((Point3::new(x, y, -0.7), Vec3::new(1.0, 0.02, 0.05)));
        }
    }
    for (q, d) in poses {
        match roots(q, d) {
            Ok(QuarticRoots::Miss) => miss += 1,
            Ok(QuarticRoots::Certified(found)) if found.count() == 2 => two += 1,
            Ok(QuarticRoots::Certified(found)) if found.count() == 4 => four += 1,
            Ok(QuarticRoots::Certified(found)) => {
                let count = found.count();
                panic!("a certified count is 2 or 4, never {count}")
            }
            Err(_) => uncertain += 1,
        }
    }
    assert!(miss > 0, "no pose missed the tube");
    assert!(two > 0, "no pose pierced it twice");
    assert!(four > 0, "no pose crossed all four walls");
    assert!(
        uncertain > 0,
        "no pose left the count uncertain — the tangency arm is then unreached and \
         nothing would notice it being deleted"
    );
}

/// **A level ray through the hole crosses at the radii, and a tilted one on the
/// tube.**
#[test]
fn a_level_ray_and_a_tilted_one_cross_on_the_tube() {
    // Through the hole in the midplane: at `±(R ± r)`.
    let (q, d) = (centre(), Vec3::new(1.0, 0.0, 0.0));
    let Ok(QuarticRoots::Certified(found)) = roots(q, d) else {
        panic!("the four-root midplane ray must certify")
    };
    let (count, ts) = (found.count(), found.roots());
    assert_eq!(count, 4);
    let mut got: Vec<f64> = ts.to_vec();
    got.sort_by(f64::total_cmp);
    for (g, w) in got.iter().zip([
        -(R_MAJOR + R_MINOR),
        -(R_MAJOR - R_MINOR),
        R_MAJOR - R_MINOR,
        R_MAJOR + R_MINOR,
    ]) {
        assert!((g - w).abs() < 1e-9, "{got:?}");
    }

    let (q, d) = (Point3::new(-2.0, -0.4, 0.2), Vec3::new(1.0, 0.35, 0.05));
    let Ok(QuarticRoots::Certified(found)) = roots(q, d) else {
        panic!("a definite pierce must certify")
    };
    let (count, ts) = (found.count(), found.roots());
    assert_eq!(count, 2, "a tilted pierce crosses the tube twice");
    for &t in &ts[..count] {
        let p = q + d.normalize() * t;
        let h = p.y;
        let rho = p.x.hypot(p.z);
        let resid = ((rho - R_MAJOR).powi(2) + h * h).sqrt() - R_MINOR;
        assert!(resid.abs() < 1e-9, "a root is {resid:e} off the tube");
    }
}

/// **Every root on a lattice of rays is on the tube.**
#[test]
fn every_root_on_a_lattice_is_on_the_tube() {
    let mut certified = 0;
    for i in 0..12 {
        for j in 0..7 {
            let q = Point3::new(-2.2 + 0.4 * f64::from(i), -0.45 + 0.15 * f64::from(j), 0.13);
            let d = Vec3::new(0.87, 0.21, 0.44);
            if let Ok(QuarticRoots::Certified(found)) = roots(q, d) {
                let (count, ts) = (found.count(), found.roots());
                certified += 1;
                for &t in &ts[..count] {
                    let p = q + d.normalize() * t;
                    let resid = ((p.x.hypot(p.z) - R_MAJOR).powi(2) + p.y * p.y).sqrt() - R_MINOR;
                    assert!(
                        resid.abs() < 1e-8,
                        "a root the arm certified is {resid:e} off the tube"
                    );
                }
            }
        }
    }
    assert!(certified > 20, "the lattice must actually certify counts");
}

/// **A ray through the hole crosses four times or not at all**, as it leaves it.
#[test]
fn a_ray_through_the_hole_crosses_four_times_or_none() {
    assert!(matches!(
        roots(centre(), Vec3::new(1.0, 0.0, 0.0)),
        Ok(QuarticRoots::Certified(found)) if found.count() == 4
    ));
    // Tilted steeply enough to leave through the middle without meeting the
    // tube.
    assert!(
        matches!(
            roots(centre(), Vec3::new(0.02, 1.0, 0.0)),
            Ok(QuarticRoots::Miss)
        ),
        "a steep ray up the hole meets nothing"
    );
    // And along the axis.
    assert!(matches!(
        roots(centre(), Vec3::new(0.0, 1.0, 0.0)),
        Ok(QuarticRoots::Miss)
    ));
}

/// **A ray that crosses a ring of a thousand kilometres four times does so
/// here**: one of 400k near-tangent rays at `R = 1e6`, `r = 1e4`. Its quartic's
/// discriminant is in the band, and its turns are not.
#[test]
fn a_far_ray_is_counted_by_its_turns() {
    let q = Point3::new(
        -191_510.386_776_324_04,
        7_625.099_170_928_492,
        -454_591.902_880_141_8,
    );
    let d = Vec3::new(
        0.634_206_811_213_916_8,
        0.003_546_043_054_673_617_2,
        -0.773_155_318_282_510_4,
    );
    let answer = far_ray(q, d);
    assert!(
        matches!(&answer, Ok(QuarticRoots::Certified(found)) if found.count() == 4),
        "{answer:?}"
    );
}

/// [`line_torus_roots`] at the `R = 1e6`, `r = 1e4` torus about the
/// origin, at the band `(1e-9, 1e-8)`.
fn far_ray(q: Point3<f64>, d: Vec3<f64>) -> Result<QuarticRoots<f64>, RootRefusal> {
    line_torus_roots(
        geom::Line {
            origin: q,
            dir: geom::stated_direction(d),
        },
        geom::Line {
            origin: centre(),
            dir: geom::stated_direction(axis()),
        },
        1e6,
        1e4,
        Band::new(1e-9, 1e-8).unwrap(),
    )
}

/// **A ray that crosses the tube past the band is never a miss.** Seven
/// near-tangent rays at the `R = 1e6`, `r = 1e4` torus, each aimed `depth`
/// inside the tube at its tangent point (`depth` 3.4e-8 to 6.4e-7 m, past the
/// rounding of placing it).
///
/// Red where the count is read off the sign of a quartic's discriminant, whose
/// plain formula misses every one.
#[test]
fn a_ray_that_crosses_past_the_band_is_no_miss() {
    for (depth, q, d) in [
        (
            6.45e-7,
            [
                -186_689.342_377_749_5,
                -10_107.797_434_978_947,
                418_944.816_205_863_43,
            ],
            [
                -0.720_065_348_789_403_2,
                0.000_192_516_199_071_661_74,
                0.693_906_230_272_007_5,
            ],
        ),
        (
            6.03e-7,
            [
                1_389_985.555_750_069_7,
                15_264.031_639_281_602,
                -209_933.784_523_896_12,
            ],
            [
                -0.989_293_749_475_981_8,
                -0.012_167_500_736_121_458,
                -0.145_429_808_408_007_45,
            ],
        ),
        (
            1.71e-7,
            [
                1_163_334.885_147_786_7,
                5_430.152_229_364_13,
                580_145.420_003_653_2,
            ],
            [
                -0.951_941_165_740_203_3,
                0.015_008_748_074_768_985,
                -0.305_912_985_096_106_76,
            ],
        ),
        (
            6.50e-8,
            [
                1_340_085.469_964_106_6,
                253.951_759_561_665_3,
                228_666.567_362_518_46,
            ],
            [
                -0.907_359_933_636_184,
                0.025_825_269_227_473_76,
                -0.419_560_491_825_753_7,
            ],
        ),
        (
            5.16e-8,
            [
                657_568.738_112_575_1,
                513.964_547_544_679_6,
                -225_037.893_066_800_78,
            ],
            [
                0.938_552_644_018_461_6,
                0.031_098_660_949_110_356,
                -0.343_732_174_364_179_85,
            ],
        ),
        (
            4.01e-8,
            [
                1_451_336.129_213_225_8,
                1_432.756_761_093_380_2,
                6_266.228_990_917_694,
            ],
            [
                -0.999_654_077_342_287_2,
                -0.025_326_745_373_918_966,
                0.007_090_953_511_699_898,
            ],
        ),
        (
            3.36e-8,
            [
                -2_048_976.774_870_816_2,
                50_964.908_536_634_33,
                131_372.375_433_093_02,
            ],
            [
                0.997_882_511_179_054_8,
                -0.057_736_900_261_684_41,
                -0.029_949_027_215_520_133,
            ],
        ),
    ] {
        let (q, d) = (Point3::new(q[0], q[1], q[2]), Vec3::new(d[0], d[1], d[2]));
        let answer = far_ray(q, d);
        assert!(
            matches!(&answer, Ok(QuarticRoots::Certified(found)) if found.count() == 2),
            "the ray {depth:e} inside the tube: {answer:?}"
        );
    }
}
