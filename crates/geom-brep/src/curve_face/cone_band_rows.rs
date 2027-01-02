//! **An arc within the band of a cone or a spheroid, on a conic whose turn is
//! not** ([`super::pose`], their arm): the turn's extremes, or its constant, are in
//! the band's gap, and the within-band reader is asked about the arc.

use core::f64::consts::{FRAC_PI_2, PI};

use geom::{Curve3, Surface};
use geom_core::{Point3, Vec3};
use test_utils::fuzz;

use super::Pose;
use super::cone_end_rows::{band, cone};
use super::conic_oracle::ellipse;
use super::pose::{PoseRefusal, PoseRung, pose};
use crate::curve_pair::Span;

/// What the pose reads of `arc`: on the cone, refused on the whole turn's
/// constant or extreme, or anything else.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Read {
    Lies,
    TurnInGap,
    Otherwise,
}

fn read(conic: &Curve3<f64>, arc: (f64, f64), surface: &Surface<f64>, eps: f64) -> Read {
    match pose(&Span::new(conic, arc), surface, band(eps)) {
        Ok(Pose::Lies(_)) => Read::Lies,
        Err(super::Undecided {
            why:
                PoseRefusal::InBand {
                    rung: PoseRung::Coaxial | PoseRung::Extreme,
                    ..
                },
            ..
        }) => Read::TurnInGap,
        Ok(_) | Err(_) => Read::Otherwise,
    }
}

/// The unit circle of the cone of half-angle `alpha` about `z`, moved and
/// resized within its own plane so that the distance from the cone is
/// `(mean + swing·cos θ)·eps` to first order.
fn off_the_section(alpha: f64, mean: f64, swing: f64, eps: f64) -> (Curve3<f64>, Surface<f64>) {
    let per = eps / alpha.cos();
    let radius = 1.0 + mean * per;
    let centre = [swing * per, 0.0, 1.0 / alpha.tan()];
    (
        ellipse(centre, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], radius, radius),
        cone(Point3::origin(), Vec3::unit_z(), alpha),
    )
}

/// **An arc is read on the cone by its own distance, and by its conic's turn
/// only where the arc holds what the turn reads**: each place where one gives
/// way to the other, at slopes 1 and 6 and two tolerances.
///
/// Mutant: the reader unasked where the turn is in the gap, red; and asked
/// where the turn is definite too, red.
#[test]
fn an_arc_in_the_band_lies_on_a_cone_where_its_conics_turn_does_not() {
    let to = |cos: f64| cos.acos();
    for eps in [1e-6, 1e-9] {
        for alpha in [1.0_f64.atan(), 6.0_f64.atan()] {
            for (name, (mean, swing), arc, want) in [
                // The distance is three bands at each extreme.
                (
                    "ends just inside",
                    (0.0, 3.0),
                    (to(0.98 / 3.0), to(-0.98 / 3.0)),
                    Read::Lies,
                ),
                (
                    "ends just past",
                    (0.0, 3.0),
                    (to(1.02 / 3.0), to(-0.98 / 3.0)),
                    Read::TurnInGap,
                ),
                // 0.8 of the band at one extreme, and four bands at the other.
                (
                    "over the near extreme",
                    (-1.6, 2.4),
                    (-1.2, 1.2),
                    Read::Lies,
                ),
                (
                    "over the far extreme",
                    (-1.6, 2.4),
                    (PI - 1.2, PI + 1.2),
                    Read::TurnInGap,
                ),
                ("a whole turn past", (0.0, 3.0), (-PI, PI), Read::TurnInGap),
                // The extremes are definite: the crossing is the answer that
                // it was, though the arc never leaves the band.
                (
                    "a definite turn",
                    (0.0, 30.0),
                    (FRAC_PI_2 - 0.03, FRAC_PI_2 + 0.03),
                    Read::Otherwise,
                ),
                ("a whole turn within", (0.0, 0.5), (-PI, PI), Read::Lies),
            ] {
                let (conic, surface) = off_the_section(alpha, mean, swing, eps);
                let got = read(&conic, arc, &surface, eps);
                assert_eq!(got, want, "{name}, half-angle {alpha}, ε {eps:e}");
            }
        }
    }
}

/// **A spheroid's arm asks the same**: a circle set off a spheroid's equator,
/// of polar radius 0.6 to its 1, three bands off at each extreme. The arc that
/// ends just inside the band lies on it, and the whole turn does not.
///
/// Mutant: the reader asked on a cone alone, red.
#[test]
fn an_arc_in_the_band_lies_on_a_spheroid_where_its_conics_turn_does_not() {
    let surface = Surface::Spheroid {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radii: geom::SpheroidRadii::fixture(1.0, 0.6, geom_core::Tol::witness()),
    };
    for eps in [1e-6, 1e-9] {
        let conic = ellipse(
            [3.0 * eps, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            1.0,
            1.0,
        );
        let arc = ((0.98_f64 / 3.0).acos(), (-0.98_f64 / 3.0).acos());
        assert_eq!(read(&conic, arc, &surface, eps), Read::Lies, "ε {eps:e}");
        let turn = read(&conic, (-PI, PI), &surface, eps);
        assert_eq!(turn, Read::TurnInGap, "ε {eps:e}");
    }
}

/// **An arc that runs by the apex from one nappe to the other**, on a small
/// circle in a flat cone's tangent plane. It passes the apex twelve bands off
/// and stays within 0.7 of the band of the cone, and its turn goes 5.7 bands
/// off.
#[test]
fn an_arc_past_the_apex_lies_on_both_nappes() {
    let alpha = 1.52_f64;
    for eps in [1e-6, 1e-9] {
        let surface = cone(Point3::origin(), Vec3::unit_z(), alpha);
        let along = [alpha.sin(), 0.0, alpha.cos()];
        let conic = ellipse(
            [0.0, 62.0 * eps, 0.0],
            [-alpha.cos(), 0.0, alpha.sin()],
            along,
            50.0 * eps,
            50.0 * eps,
        );
        let arc = (-FRAC_PI_2 - 1.0, -FRAC_PI_2 + 1.0);
        let heights = [arc.0, arc.1].map(|t| conic.eval(t).z);
        assert!(heights[0] * heights[1] < 0.0, "{heights:?}");
        assert_eq!(read(&conic, arc, &surface, eps), Read::Lies, "ε {eps:e}");
        assert_eq!(
            read(&conic, (-PI, PI), &surface, eps),
            Read::TurnInGap,
            "ε {eps:e}"
        );
    }
}

/// **Drawn, no arc is read on the cone that leaves the band, and none within
/// it is refused on its turn**, by the distance at 65 of its points.
#[test]
fn drawn_arcs_lie_on_a_cone_where_they_stay_in_its_band() {
    let mut rng = fuzz::start("drawn_arcs_lie_on_a_cone_where_they_stay_in_its_band");
    let (mut lies, mut kept) = (0, 0);
    for _ in 0..fuzz::scaled(400) {
        let eps = [1e-6, 1e-9][usize::from(rng.range(0.0, 1.0) < 0.5)];
        let alpha = rng.range(0.2, 1.45);
        let (mean, swing) = (rng.range(-3.0, 3.0), rng.range(0.2, 6.0));
        let (conic, surface) = off_the_section(alpha, mean, swing, eps);
        let start = rng.range(-PI, PI);
        let arc = (start, start + rng.range(0.1, 3.0));
        let far = (0..=64)
            .map(|i| arc.0 + (arc.1 - arc.0) * f64::from(i) / 64.0)
            .map(|at| {
                let p = conic.eval(at);
                (p.x.hypot(p.y) * alpha.cos() - p.z.abs() * alpha.sin()).abs() / eps
            })
            .fold(0.0, f64::max);
        match read(&conic, arc, &surface, eps) {
            Read::Lies => {
                lies += 1;
                assert!(far <= 1.001, "read on the cone, {far} bands off: {arc:?}");
            }
            Read::TurnInGap => {
                kept += 1;
                assert!(far >= 0.99, "refused on its turn, {far} bands off: {arc:?}");
            }
            Read::Otherwise => {}
        }
    }
    assert!(lies > 20 && kept > 20, "{lies} on the cone, {kept} refused");
}

/// A conic whose arc stays within 1e-6 of a cone and whose turn does not.
struct TurnOff {
    tip: [f64; 3],
    axis: [f64; 3],
    half_angle: f64,
    centre: [f64; 3],
    normal: [f64; 3],
    u: [f64; 3],
    semi: (f64, f64),
    arc: (f64, f64),
}

/// **Three drawn arcs that stay within the band of a cone** whose conics do
/// not: on a needle, on a cone of half-angle 0.12, and on a flat one, whose
/// turn is a constant in the gap. Each was refused on its conic's turn.
#[test]
fn three_drawn_arcs_in_the_band_of_a_cone_lie_on_it() {
    for (i, p) in TURN_OFF.iter().enumerate() {
        let surface = cone(
            Point3::from_array(p.tip),
            Vec3::from_array(p.axis),
            p.half_angle,
        );
        let conic = ellipse(p.centre, p.normal, p.u, p.semi.0, p.semi.1);
        assert_eq!(read(&conic, p.arc, &surface, 1e-6), Read::Lies, "pose {i}");
    }
}

const TURN_OFF: [TurnOff; 3] = [
    TurnOff {
        tip: [0.8072736595592132, 0.78175794220565, 0.7826058006838947],
        axis: [0.6757699406738132, -0.615529653431725, 0.40553450288222237],
        half_angle: 0.0008618943618078869,
        centre: [0.8081016125590104, 0.7810007438506238, 0.7831023609494275],
        normal: [
            -0.9705857959654042,
            -0.03362956407122496,
            0.2383951868024652,
        ],
        u: [
            -0.09395328946909459,
            0.9645923789826776,
            -0.2464433440092771,
        ],
        semi: (2.6997856855930955e-06, 9.911876166041716e-07),
        arc: (-1.0954000024365413, 0.5724832636927499),
    },
    TurnOff {
        tip: [0.5270484064476075, -0.9141784552402348, 0.7539718509747206],
        axis: [
            -0.44686329103717976,
            -0.6212491185541515,
            -0.643710130275352,
        ],
        half_angle: 0.11666423629650631,
        centre: [0.5259225055551434, -0.9162138844081996, 0.7522774191621953],
        normal: [0.26999904566325256, -0.8342273163879352, 0.4807965265401953],
        u: [
            0.4748060611912196,
            -0.31905305178402005,
            -0.8202221372307524,
        ],
        semi: (1.627765860595143e-05, 2.9300097148662214e-06),
        arc: (-0.7452602183610636, 2.3140034515399854),
    },
    TurnOff {
        tip: [0.3350840260792791, 0.9640174946984674, -0.5828876598525408],
        axis: [0.05086931255401649, -0.304696590862719, -0.9510900591200177],
        half_angle: 1.4387798413948625,
        centre: [0.3363681546937929, 0.9656279428862905, -0.5836378715662998],
        normal: [
            0.9630995743753693,
            -0.03934351929356426,
            0.26625419682622725,
        ],
        u: [
            -0.12017126447402349,
            -0.9480354042678711,
            0.29459758900807104,
        ],
        semi: (3.5222942052043096e-06, 8.021565188379002e-07),
        arc: (-0.963819283643857, 1.9483930056564631),
    },
];
