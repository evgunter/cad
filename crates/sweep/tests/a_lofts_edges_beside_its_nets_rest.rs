//! **An edge between a loft's plane wall and its net stays where it rests**
//! (`crates/topo/src/describe.rs`, `keeps_its_place`): where the two meet
//! smoothly, or turn through flat, no crossing certificate settles the edge,
//! and its own two checks do. So a loft that builds is not lost to its
//! describing, at any size, and its halves join again.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::SketchPlane;
use profile::test_support::bulge_loop;
use sweep::test_support::{loft_body_on_nets, rigid_places, turn_about};
use sweep::{LoftMatch, Section, loft_body};
use topo::{AtRestBody, SplitPart};

fn tol() -> Tol {
    Tol::witness()
}

/// A corner in the sketch and the bulge of the side that leaves it.
type Corner = (f64, f64, f64);

fn section(corners: &[Corner], scale: f64) -> Section {
    let at = |&(x, y, bulge): &Corner| (Point2::new(x * scale, y * scale), bulge);
    vec![bulge_loop(corners.iter().map(at).collect())]
}

/// Sections at heights `zs`, `scale` times that far apart, carried by `pose`.
fn stacked(pose: &Affine3<f64>, zs: &[f64], scale: f64) -> Vec<SketchPlane<f64>> {
    let up = |&z: &f64| *pose * Affine3::translation(Vec3::new(0.0, 0.0, z * scale));
    rigid_places(&zs.iter().map(up).collect::<Vec<_>>(), tol())
}

fn far_and_tilted() -> Affine3<f64> {
    Affine3::translation(Vec3::new(30.0, -20.0, 40.0)) * tilted()
}

fn tilted() -> Affine3<f64> {
    turn_about([0.0; 3], [1.0, 2.0, 3.0], 0.7)
}

/// The body's volume and the pad it is known to.
fn volume(body: &AtRestBody<f64>) -> (f64, f64) {
    let m = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .expect("the body measures");
    (m.enclosure.volume, m.enclosure.volume_pad)
}

/// `[±w, ±d]` with a fourth of its front cut off by a corner, a bulged right
/// side, and a peak whose left side is bulged by `bulge`; raised to stand on
/// its front where `on_front`.
fn peaked(bulge: f64, on_front: bool) -> impl Fn((f64, f64)) -> Vec<Corner> {
    move |(w, d)| {
        let up = if on_front { d } else { 0.0 };
        vec![
            (-w, up - d, 0.0),
            (0.2 * w, up - d, 0.0),
            (w, up - d, 0.5 * bulge.abs() + 0.05),
            (w, up + d, 0.0),
            (0.0, up + 1.6 * d, 0.0),
            (-w, up + d, 0.4 * bulge),
        ]
    }
}

/// `[±w, ±d]`, its right side bulged; raised likewise.
fn one_arc(bulge: f64, on_front: bool) -> impl Fn((f64, f64)) -> Vec<Corner> {
    move |(w, d)| {
        let up = if on_front { d } else { 0.0 };
        vec![
            (-w, up - d, 0.0),
            (w, up - d, bulge),
            (w, up + d, 0.0),
            (-w, up + d, 0.0),
        ]
    }
}

/// **A hundred-metre loft of sides and arcs builds at every tolerance**, at
/// the volume its nets hold. Red at the least ε where an edge of a plane and
/// a net whose crossing is refused keeps no place.
#[test]
fn a_large_loft_of_sides_and_arcs_builds() {
    let turned = |x: f64, y: f64, by: f64| turn_about([0.0; 3], [x, y, 1.0], by);
    type Shape = Box<dyn Fn((f64, f64)) -> Vec<Corner>>;
    /// Heights and half sizes, section by section.
    type Stack = &'static [(f64, (f64, f64))];
    let rows: [(Shape, Stack, usize, Affine3<f64>); 6] = [
        (
            Box::new(peaked(0.306_991_109_088_367_13, true)),
            &[
                (0.0, (1.0, 1.0)),
                (
                    1.906_252_119_283_904_8,
                    (0.837_732_841_081_137_3, 0.837_732_841_081_137_3),
                ),
                (
                    3.858_157_178_056_959_2,
                    (0.671_579_536_823_859_4, 0.671_579_536_823_859_4),
                ),
            ],
            2,
            turned(
                -0.482_507_803_839_466_56,
                0.158_890_674_431_255_04,
                1.751_396_368_895_253,
            ),
        ),
        (
            Box::new(peaked(0.636_889_285_287_927_7, false)),
            &[
                (0.0, (1.0, 1.0)),
                (
                    1.892_288_451_291_779_7,
                    (1.347_196_270_916_940_3, 1.347_196_270_916_940_3),
                ),
            ],
            1,
            far_and_tilted(),
        ),
        (
            Box::new(peaked(0.726_775_877_321_390_9, false)),
            &[
                (0.0, (1.0, 1.0)),
                (
                    0.705_887_394_389_623_7,
                    (1.048_287_765_796_403_1, 0.964_793_985_327_931_5),
                ),
                (
                    1.130_399_042_301_162_3,
                    (1.077_327_410_356_032_2, 0.943_621_538_527_460_1),
                ),
                (
                    3.101_563_717_758_392_3,
                    (1.212_169_226_417_821_9, 0.845_310_032_985_960_2),
                ),
            ],
            1,
            Affine3::identity(),
        ),
        (
            Box::new(one_arc(-0.196_586_298_940_608_53, true)),
            &[
                (0.0, (1.0, 1.0)),
                (
                    1.763_586_054_937_300_6,
                    (0.962_035_054_254_647_6, 0.962_035_054_254_647_6),
                ),
                (
                    2.488_235_873_266_728,
                    (0.946_435_423_626_907, 0.946_435_423_626_907),
                ),
                (
                    3.822_564_533_004_668_7,
                    (0.917_711_157_503_573, 0.917_711_157_503_573),
                ),
            ],
            1,
            turned(
                0.473_295_627_137_958_7,
                0.678_042_391_245_319_7,
                1.701_717_733_649_839,
            ),
        ),
        (
            Box::new(peaked(0.381_601_280_078_134_43, true)),
            &[
                (0.0, (1.0, 1.0)),
                (
                    1.271_734_677_996_180_5,
                    (0.997_085_647_959_293, 0.958_368_062_478_622_8),
                ),
                (
                    2.642_987_922_705_408,
                    (0.994_282_811_664_352, 0.918_329_143_403_723_1),
                ),
                (
                    4.444_856_677_514_611,
                    (0.987_731_008_916_438_1, 0.824_735_700_043_541_9),
                ),
            ],
            1,
            turned(
                -0.473_742_110_737_419_1,
                -0.898_194_494_644_671_2,
                2.249_192_506_293_233_4,
            ),
        ),
        (
            Box::new(one_arc(-0.114_903_339_152_565_4, false)),
            &[
                (0.0, (1.0, 1.0)),
                (
                    1.235_135_322_517_059_8,
                    (0.953_040_126_840_092_9, 0.953_040_126_840_092_9),
                ),
                (
                    3.023_166_162_829_32,
                    (0.885_059_153_471_155_6, 0.885_059_153_471_155_6),
                ),
            ],
            1,
            turned(
                -0.674_885_788_377_435_1,
                0.521_175_472_368_942_6,
                0.455_351_622_509_255_3,
            ),
        ),
    ];
    for (row, (shape, stack, degree, pose)) in rows.iter().enumerate() {
        let scale = 100.0;
        let sections: Vec<Section> = stack
            .iter()
            .map(|&(_, size)| section(&shape(size), scale))
            .collect();
        let zs: Vec<f64> = stack.iter().map(|&(z, _)| z).collect();
        let places = stacked(pose, &zs, scale);
        let order = LoftMatch::InOrder;
        let lofted = loft_body::<f64>(&sections, &places, &order, *degree, tol())
            .unwrap_or_else(|e| panic!("row {row}: {e}"));
        let nets = loft_body_on_nets::<f64>(&sections, &places, &order, *degree, tol())
            .unwrap_or_else(|e| panic!("row {row}, on nets: {e}"));
        let ((v, pad), (want, slack)) = (volume(&lofted.body), volume(&nets.body));
        let over = 100.0 * tol().eps() * scale * scale;
        assert!(
            (v - want).abs() <= pad + slack + over,
            "row {row}: {v} beside its nets' {want}"
        );
    }
}

/// **A loft cut across is itself again when its halves join**, where a plane
/// wall and a net beside it meet smoothly (rounded rectangles that taper or
/// widen) and where they turn through flat along their edge (a corner that
/// stands out at one section and in at another).
///
/// Red where an edge on its pair keeps no place beside a net.
#[test]
fn a_lofts_halves_join_again_beside_its_nets() {
    let rounded = |w: f64, h: f64, r: f64| {
        let b = core::f64::consts::FRAC_PI_8.tan();
        let (x, y) = (w - r, h - r);
        vec![
            (-x, -h, 0.0),
            (x, -h, b),
            (w, -y, 0.0),
            (w, y, b),
            (x, h, 0.0),
            (-x, h, b),
            (-w, y, 0.0),
            (-w, -y, b),
        ]
    };
    let turning = |s: f64, r: f64| {
        [
            (-1.0, -1.0),
            (0.3, -1.0),
            (1.5, s - 1.0),
            (1.5, 2.0),
            (-2.5, 2.0),
            (-2.5, r - 1.0),
        ]
        .map(|(x, y)| (x, y, 0.0))
        .to_vec()
    };
    let tapered = [(1.0, 0.3), (0.9, 0.27), (0.8, 0.24)].map(|(w, r)| rounded(w, w, r));
    let rows = [
        (
            tapered.to_vec(),
            vec![0.0, 1.243_722_126_507_664_3, 2.168_365_375_775_051_6],
            1,
            tilted(),
            100.0,
        ),
        (
            tapered.to_vec(),
            vec![0.0, 1.396_823_849_313_527_4, 1.807_486_481_972_779],
            1,
            tilted(),
            0.01,
        ),
        (
            [1.323_548_875_737_712_5, 1.379_044_556_413_903]
                .map(|w| rounded(w, 1.0, 0.3))
                .to_vec(),
            vec![0.0, 1.232_218_992_614_245],
            1,
            tilted(),
            1.0,
        ),
        (
            [
                -0.459_105_706_761_523_35,
                0.450_229_861_108_467_97,
                0.584_885_076_144_887_2,
                0.0,
            ]
            .map(|s| turning(s, 0.4))
            .to_vec(),
            vec![
                0.0,
                1.885_872_617_643_507_9,
                3.846_371_699_353_078,
                5.138_846_084_757_799,
            ],
            3,
            turn_about(
                [0.0; 3],
                [0.499_739_239_736_984, -0.424_475_510_195_236_44, 1.0],
                0.758_403_122_166_048,
            ),
            1.0,
        ),
        (
            [(-0.2, 0.0), (0.0, 0.0), (0.0, 0.6)]
                .map(|(s, r)| turning(s, r))
                .to_vec(),
            vec![0.0, 1.720_943_408_325_279_5, 3.009_116_520_088_914_3],
            2,
            far_and_tilted(),
            100.0,
        ),
    ];
    let mut refused = Vec::new();
    for (row, (shapes, zs, degree, pose, scale)) in rows.iter().enumerate() {
        let sections: Vec<Section> = shapes.iter().map(|s| section(s, *scale)).collect();
        let places = stacked(pose, zs, *scale);
        let whole = loft_body::<f64>(&sections, &places, &LoftMatch::InOrder, *degree, tol())
            .unwrap_or_else(|e| panic!("row {row}: {e}"))
            .body;
        let mean = zs.iter().sum::<f64>() / f64::from(u32::try_from(zs.len()).unwrap());
        let origin = pose.transform_point(Point3::new(0.0, 0.0, (mean + 0.017) * scale));
        let up = pose.transform_vec(Vec3::new(0.0, 0.0, 1.0));
        let plane = topo::test_support::split_plane(origin, up, tol());
        let halves =
            topo::split(&whole, &plane, tol()).unwrap_or_else(|e| panic!("row {row}, cut: {e}"));
        let (SplitPart::Body(above), SplitPart::Body(below)) = (halves.above, halves.below) else {
            panic!("row {row}: two halves");
        };
        let joined = match topo::union(&above, &below, tol()) {
            Ok(joined) => joined,
            Err(e) => {
                refused.push(format!("row {row}: {e}"));
                continue;
            }
        };
        let joined = &joined.body().expect("a body").body;
        assert_eq!(
            topo::validate_geometric(joined, tol()),
            Ok(()),
            "row {row}: tier 3"
        );
        let ((v, pad), (want, slack)) = (volume(joined), volume(&whole));
        let over = 100.0 * tol().eps() * scale * scale;
        assert!(
            (v - want).abs() <= pad + slack + over,
            "row {row}: {v} of {want}"
        );
    }
    assert!(refused.is_empty(), "{refused:#?}");
}
