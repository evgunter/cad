//! **An arc within the band of a cone, on a conic whose turn is not**
//! ([`super::pose`], a cone's arm): the turn's extremes, or its constant, are in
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

/// **Twelve drawn arcs that stay within the band of a cone** whose conics do
/// not, the farthest 0.99 of the band off. Each was refused on its conic's turn.
#[test]
fn twelve_drawn_arcs_in_the_band_of_a_cone_lie_on_it() {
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

const TURN_OFF: [TurnOff; 12] = [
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
        tip: [-0.3877155198439213, 0.61308013441323, -0.9813537122565663],
        axis: [
            -0.8422962165481873,
            -0.09471717922140684,
            -0.5306276844916301,
        ],
        half_angle: 0.028008737604341128,
        centre: [-0.3886428915171001, 0.6130076034665292, -0.9819294214212483],
        normal: [
            -0.7015254761494516,
            -0.005768223814327959,
            -0.7126210310588041,
        ],
        u: [
            -0.24648989214426656,
            -0.9362837967736618,
            0.25023066352828166,
        ],
        semi: (1.6657464896506555e-06, 2.9213302593822983e-07),
        arc: (-1.0601504527632282, 0.6643997402048356),
    },
    TurnOff {
        tip: [0.0562565190600266, -0.03425941205254546, -0.636523526774575],
        axis: [-0.26633834798617373, -0.825725144741368, 0.4972342201959179],
        half_angle: 0.09657216242817815,
        centre: [
            0.05548833035459228,
            -0.035972538548003086,
            -0.6354034377457364,
        ],
        normal: [0.9267626091113139, -0.368059705302926, 0.07512070077890114],
        u: [0.37525192191290724, 0.8979110143021842, -0.2300908635637065],
        semi: (1.2955430382748563e-05, 6.580218774623137e-06),
        arc: (-0.525002114178056, 0.6082170615103508),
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
    TurnOff {
        tip: [
            -0.20287782652313924,
            -0.16858359952653035,
            -0.8363595825240588,
        ],
        axis: [0.4459012088874411, -0.8826807310408875, -0.1484817798985544],
        half_angle: 1.5622502288619964,
        centre: [
            -0.20384570076002634,
            -0.16908573336955826,
            -0.8363380688359658,
        ],
        normal: [
            -0.7278708441545485,
            -0.5712306663369984,
            -0.3793409549019638,
        ],
        u: [0.24092430753960115, -0.7309754236654343, 0.6384594020246726],
        semi: (1.320225067384676e-06, 3.224327514185774e-07),
        arc: (-1.6467731757398272, 1.2180855116846807),
    },
    TurnOff {
        tip: [0.647092556195936, 0.8369239765600145, -0.12145980874335383],
        axis: [0.4940022153124005, -0.8454882424026193, -0.2027595699970047],
        half_angle: 1.4794428392796042,
        centre: [0.6477585226038894, 0.836999102135516, -0.12063241606575369],
        normal: [
            -0.9028569061068621,
            0.4298123938773274,
            -0.010522032341030522,
        ],
        u: [0.14497228436674564, 0.3273839741017362, 0.9337037915028733],
        semi: (1.218789341390003e-06, 4.0261965194840177e-07),
        arc: (-1.8047453269010845, 1.4171124223266047),
    },
    TurnOff {
        tip: [
            -0.41518203991139524,
            -0.3281386987174941,
            0.3690300268393454,
        ],
        axis: [0.9058475120520695, 0.1746093110417116, -0.38594283696761955],
        half_angle: 1.4560545053229896,
        centre: [-0.4148682663064537, -0.3292251301308616, 0.368937028766224],
        normal: [0.4967939846604433, 0.4896038422985273, 0.7165778495123318],
        u: [
            -0.6144133513839971,
            0.7815529299176385,
            -0.10803356597946609,
        ],
        semi: (1.8788046426156854e-06, 4.83710540693951e-07),
        arc: (-0.5412325083483331, 2.7393123075751054),
    },
    TurnOff {
        tip: [-0.522724732799662, 0.161425207568054, -0.8102116189457631],
        axis: [
            -0.9439328051313708,
            0.21258515994023078,
            -0.25258346970854595,
        ],
        half_angle: 0.06723324860122684,
        centre: [
            -0.5262200754787825,
            0.16236651906407354,
            -0.8113687659314194,
        ],
        normal: [0.6732520150097282, 0.696708231469922, -0.24764766198652943],
        u: [-0.7075852877262789, 0.7042690590934371, 0.05769014644602555],
        semi: (4.617278074613052e-06, 1.8140689323992546e-06),
        arc: (-2.559173677235526, 1.0110349844429338),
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
        tip: [0.9794347620625787, 0.6210118841698367, 0.6495045799560806],
        axis: [0.11107692914724981, -0.582763176007549, 0.805014904520911],
        half_angle: 1.5078364758025267,
        centre: [0.9804645251584416, 0.6224322325494115, 0.6505489328416345],
        normal: [
            0.19494932085408118,
            -0.28567958722533926,
            0.9382867023150718,
        ],
        u: [-0.855242324977771, -0.5178411276444805, 0.02002828216571271],
        semi: (3.982471472726005e-06, 7.094465508623935e-07),
        arc: (-0.8979264475585542, 0.7800614779895774),
    },
    TurnOff {
        tip: [-0.7141963128328821, 0.4931423131738373, 0.9745002456894678],
        axis: [
            0.9978600891673496,
            -0.04389423245321741,
            0.04846172514750332,
        ],
        half_angle: 1.5443532353123581,
        centre: [-0.7141564619515638, 0.49241723301933416, 0.973624044208625],
        normal: [
            -0.9625927239941566,
            0.2664126829377165,
            0.049391599320502654,
        ],
        u: [0.2709176584055453, 0.9492653667846026, 0.15968370545346824],
        semi: (3.753992267294899e-06, 8.659391188659037e-07),
        arc: (-0.7119439095925812, 0.8656566699938041),
    },
    TurnOff {
        tip: [
            0.23354670151693946,
            -0.014636512637722143,
            -0.6589016251551831,
        ],
        axis: [
            -0.7468715135864293,
            -0.0011474458138114574,
            0.6649673868403025,
        ],
        half_angle: 1.5361219978154836,
        centre: [
            0.23339173934339943,
            -0.010762372233931856,
            -0.658865421078799,
        ],
        normal: [
            -0.29284331596398977,
            -0.043160435709958415,
            0.9551858296083237,
        ],
        u: [0.14995435247038644, 0.9845458829017997, 0.09046047002035139],
        semi: (1.089117257896135e-05, 2.3749816418243053e-06),
        arc: (-2.2265265699525876, 0.5454075211830327),
    },
];
