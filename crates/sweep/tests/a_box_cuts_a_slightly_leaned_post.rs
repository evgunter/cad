//! **A box cuts a post leaned by some thousandths of its depth at every
//! tolerance.** The box's sides run nearly along the post's walls, so what
//! they cut from an elliptic one is an ellipse hundreds of metres long, held
//! beside the body.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use crate::a_box_and_a_leaned_wall_combine_as_their_twins::{OPS, combine};
use crate::a_plane_splits_a_leaned_wall::{elliptic_walls, tol, volume};
use crate::an_arc_extrudes_along_any_lean::{Bulges, OBROUND, profile};
use geom_core::{RigidMotion, UnitVec3, Vec2, Vec3};
use profile::SketchPlane;
use sweep::test_support::brick;
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::test_support::finished;
use topo::{BooleanDecision, BooleanError, BooleanResult};

const DISC: Bulges = &[(1.0, 0.0, 1.0), (-1.0, 0.0, 1.0)];
const HOLE: Bulges = &[(0.6, 0.0, 1.0), (-0.6, 0.0, 1.0)];
const MOON: Bulges = &[(0.0, -1.0, 1.0), (0.0, 1.0, -0.5)];
const SLAB: Bulges = &[
    (-3.0, -3.0, 0.0),
    (3.0, -3.0, 0.0),
    (3.0, 3.0, 0.0),
    (-3.0, 3.0, 0.0),
];

/// A post, the box across it, and where both stand.
struct Pose {
    name: &'static str,
    loops: &'static [Bulges],
    /// The profile's area, by its closed form.
    area: f64,
    depth: f64,
    slide: (f64, f64),
    side: ExtrudeSide,
    /// The box, in the profile's own axes.
    tool: [(f64, f64); 3],
    /// The turn's axis and angle, and the step after it.
    stands: ([f64; 3], f64, [f64; 3]),
    /// What the post and the box share.
    shared: f64,
}

/// The moon's area: the half disc less the shallow arc's segment.
fn moon() -> f64 {
    let turn = 4.0 * 0.5_f64.atan();
    let r = 1.0 / (0.5 * turn).sin();
    PI / 2.0 - 0.5 * r * r * (turn - turn.sin())
}

fn poses() -> [Pose; 4] {
    [
        Pose {
            name: "a moon",
            loops: &[MOON],
            area: moon(),
            depth: 4.515_228_978_876_967_5,
            slide: (5.932_209_357_555_419e-19, 0.009_688_033_091_150_287),
            side: ExtrudeSide::Against,
            tool: [
                (0.549_546_854_749_979_1, 1.849_546_854_749_979_2),
                (-0.144_258_928_017_230_78, 0.955_741_071_982_769_3),
                (-3.085_887_615_314_041, -1.429_341_363_562_926_6),
            ],
            stands: (
                [
                    -0.175_075_333_546_363_45,
                    -0.984_553_688_039_019_3,
                    -0.001_631_855_506_794_864_7,
                ],
                2.162_393_424_603_191_5,
                [
                    0.775_284_370_078_869_4,
                    -1.120_830_008_208_646,
                    1.463_787_634_259_292_4,
                ],
            ),
            shared: 0.549_201_021_467_208,
        },
        Pose {
            name: "a ring",
            loops: &[DISC, HOLE],
            area: 0.64 * PI,
            depth: 1.0,
            slide: (1.686_081_475_489_351_2e-19, 0.002_753_580_014_520_540_4),
            side: ExtrudeSide::Along,
            tool: [
                (-0.073_257_056_527_189_72, 1.226_742_943_472_810_3),
                (-0.424_577_003_474_478_5, 0.675_422_996_525_521_6),
                (0.222_105_521_005_902_08, 0.777_894_478_994_097_9),
            ],
            stands: (
                [
                    -0.774_632_949_452_716_2,
                    -0.071_506_214_852_746_72,
                    0.628_355_516_296_004_5,
                ],
                -2.448_602_585_265_681,
                [
                    1.612_348_113_972_365_7,
                    1.049_932_231_461_346_2,
                    0.545_871_659_557_769_8,
                ],
            ),
            shared: 0.290_228_954_214_184_6,
        },
        Pose {
            name: "a bored plate",
            loops: &[SLAB, DISC],
            area: 36.0 - PI,
            depth: 3.819_475_095_581_239,
            slide: (0.012_029_661_638_118_819, 0.009_141_406_663_171_599),
            side: ExtrudeSide::Against,
            tool: [
                (0.080_692_773_912_458, 1.380_692_773_912_458),
                (0.283_327_285_969_490_4, 1.383_327_285_969_490_5),
                (-2.959_292_829_991_955, -0.860_182_265_589_284),
            ],
            stands: (
                [
                    0.733_625_260_550_492_4,
                    -0.026_849_270_423_890_42,
                    -0.679_023_632_696_187_5,
                ],
                2.310_093_777_376_339_5,
                [
                    0.546_360_237_488_947_5,
                    -1.699_934_456_055_821,
                    -0.900_951_350_520_782_3,
                ],
            ),
            shared: 2.043_470_032_617_98,
        },
        Pose {
            name: "an obround",
            loops: &[OBROUND],
            area: 2.0 + PI / 4.0,
            depth: 0.788_986_209_083_470_6,
            slide: (0.003_175_448_909_765_857, -0.001_521_352_013_391_423_5),
            side: ExtrudeSide::Along,
            tool: [
                (0.678_078_475_417_901_4, 1.978_078_475_417_901_5),
                (0.067_548_096_181_400_45, 1.167_548_096_181_400_7),
                (0.162_676_095_526_895_74, 0.626_310_113_556_574_8),
            ],
            stands: (
                [
                    0.812_186_350_286_888_8,
                    -0.477_692_152_289_588_3,
                    -0.334_908_256_166_676_1,
                ],
                -2.087_924_816_548_781,
                [
                    -0.461_520_830_315_513_9,
                    0.955_401_237_970_264_4,
                    -1.695_348_636_024_391_5,
                ],
            ),
            shared: 0.139_997_847_645_002_3,
        },
    ]
}

/// **The union, the meet and the difference build, whether the post is
/// stated by its slide or by its direction**, and hold the volumes that the
/// two bodies and what they share leave.
///
/// It is the least tolerance that asks: at the default one the poses build
/// with the section stored less well and the volume read over the whole of
/// it. What each mends is held at every tolerance by
/// `a_section_stands_on_its_surfaces_to_rounding_at_any_lean` and
/// `a_short_edge_of_a_long_section_measures` (`geom-brep`).
///
/// *Not yet*: at a tolerance of a micron the side of the box and the wall
/// are undecided over the edge that crosses it
/// (`work/lathe/a-plane-nearly-along-a-leaned-wall-refuses-where-a-round-one-builds.md`).
#[test]
fn a_box_cuts_a_slightly_leaned_post() {
    let coarse = tol().eps() > 1e-8;
    for pose in poses() {
        let (axis, angle, step) = pose.stands;
        let axis = UnitVec3::along(Vec3::new(axis[0], axis[1], axis[2]));
        let stands = RigidMotion::rotation_then_translation(
            axis,
            angle,
            Vec3::new(step[0], step[1], step[2]),
        )
        .unwrap();
        let sketch = profile(SketchPlane::from_frame(stands), pose.loops);
        let (x, y) = pose.slide;
        let up = match pose.side {
            ExtrudeSide::Along => pose.depth,
            ExtrudeSide::Against => -pose.depth,
        };
        let [dx, dy, dz] = pose.tool;
        let upright = finished("the box", brick::<f64>(dx, dy, dz, tol()), tol());
        let turned = topo::transform_rigid(&upright, &stands).unwrap();
        let tool = finished("the turned box", turned, tol());
        let whole = pose.area * pose.depth;
        let block: f64 = pose.tool.iter().map(|(lo, hi)| hi - lo).product();
        for (spelled, extrusion) in [
            (
                "slid",
                Extrusion::Distance {
                    depth: pose.depth,
                    side: pose.side,
                    slide: Some(Vec2::new(x, y)),
                },
            ),
            (
                "leaned",
                Extrusion::Vector(stands.transform_vec(Vec3::new(x, y, up))),
            ),
        ] {
            let post = extrude(&sketch, extrusion, tol()).unwrap().body;
            let post = finished("the post", post, tol());
            assert!(elliptic_walls(&post) > 0, "{}: no elliptic wall", pose.name);
            for (op, want) in [
                whole + block - pose.shared,
                pose.shared,
                whole - pose.shared,
            ]
            .into_iter()
            .enumerate()
            {
                let what = format!("{} {spelled}, {}", pose.name, OPS[op]);
                let body = match combine(op, &post, &tool) {
                    Ok(BooleanResult::Body(b)) => b.body,
                    Err(BooleanError::Escalated(asked))
                        if coarse
                            && matches!(asked.decision(), BooleanDecision::PierceCurvature) =>
                    {
                        continue;
                    }
                    Ok(BooleanResult::Empty) => panic!("{what}: empty"),
                    Err(e) => panic!("{what}: {e}"),
                };
                let (got, pad) = volume(&what, &body);
                assert!(
                    (got - want).abs() <= pad + 1e-13 * (1.0 + want),
                    "{what}: {got} ± {pad:e} for {want}"
                );
            }
        }
    }
}
