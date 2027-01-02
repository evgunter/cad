//! **A rod less a thin leaned post is two solids that pass each other like
//! wedges**: the post ends inside the rod's length, on caps that lean almost
//! along it, so one plane parts the two and no face of either looks its way.
//! The body holds its census, its solids certify apart, and a second Boolean
//! takes it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_box_and_a_leaned_wall_combine_as_their_twins::same;
use crate::a_plane_splits_a_leaned_wall::{tol, volume};
use core::f64::consts::{PI, TAU};
use geom_core::test_support::rigid;
use geom_core::{Affine3, Arc2, Mat3, Point2, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::test_support::finished;
use sweep::{Extrusion, extrude};
use topo::{AtRestBody, ContactRecords, Isometry, SolidSeparation};

/// An outline in the plane of `x` and `y` at `o`, swept along `v`.
struct Swept {
    o: [f64; 3],
    x: [f64; 3],
    y: [f64; 3],
    v: [f64; 3],
}

fn vec([x, y, z]: [f64; 3]) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

impl Swept {
    /// How far it is swept square to its outline's plane.
    fn height(&self) -> f64 {
        vec(self.x).cross(vec(self.y)).dot(vec(self.v)).abs()
    }

    /// `outline` swept over the shares `from` to `to` of `v`.
    fn solid(&self, outline: ProfileLoop<f64>, [from, to]: [f64; 2]) -> AtRestBody<f64> {
        let (x, y) = (vec(self.x), vec(self.y));
        let z = x.cross(y);
        let v = vec(self.v) * (to - from);
        let profile = Profile::new(SketchPlane::xy(), vec![outline]);
        let along = Extrusion::Vector(Vec3::new(v.dot(x), v.dot(y), v.dot(z)));
        let built = extrude(&profile.validate(tol()).unwrap(), along, tol()).unwrap();
        let built = finished("swept", built.body.into_body(), tol());
        let at = vec(self.o) + vec(self.v) * from;
        let place = rigid(&Affine3::from_parts(Mat3::from_cols(x, y, z), at), tol());
        built.moved_by(&Isometry::Proper(place), tol()).unwrap()
    }

    /// The disc of radius `r` swept over the whole of `v`.
    fn rod(&self, r: f64) -> AtRestBody<f64> {
        let circle = Segment::Arc(Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: r,
            sweep: TAU,
        });
        let disc = RawLoop::new([(Point2::new(r, 0.0), circle)]);
        self.solid(disc, [0.0, 1.0])
    }

    /// The rectangle of half sides `w` and `h` swept over the shares `over` of `v`.
    fn slab(&self, [w, h]: [f64; 2], over: [f64; 2]) -> AtRestBody<f64> {
        let corners = [(-w, -h), (w, -h), (w, h), (-w, h)];
        let square = corners.map(|(x, y)| (Point2::new(x, y), Segment::Line));
        self.solid(RawLoop::new(square), over)
    }
}

/// The rod's radius, the rod, and the post, a disc of radius one: two poses
/// whose post is six times as wide as it is thick. In the first a round wall
/// passes a flat end 5.6 mm away, and in the second the rod's own wall is
/// elliptic, and the two solids stand 69 mm apart.
const POSES: [(&str, f64, Swept, Swept); 2] = [
    (
        "a round rod",
        0.201_216_683_618_474_95,
        Swept {
            o: [
                0.228_035_189_400_297_93,
                -0.404_340_729_229_965_06,
                2.022_854_405_566_148,
            ],
            x: [
                0.636_414_238_579_914_3,
                0.767_021_849_888_681_6,
                0.081_574_498_013_121_14,
            ],
            y: [
                0.763_481_988_116_311_8,
                -0.611_327_912_398_060_2,
                -0.208_262_904_390_084_1,
            ],
            v: [
                -0.347_347_718_015_906_8,
                0.615_899_809_008_743,
                -3.081_251_904_583_929_5,
            ],
        },
        Swept {
            o: [
                0.124_052_756_434_252_44,
                -0.219_964_217_503_122_48,
                1.100_447_108_779_975,
            ],
            x: [
                -0.025_635_755_074_543_163,
                -0.716_101_353_406_215_5,
                0.697_525_382_843_911,
            ],
            y: [
                -0.064_162_348_074_583_96,
                0.697_494_665_585_115_9,
                0.713_711_695_693_620_5,
            ],
            v: [
                -0.248_105_512_868_504_88,
                0.439_928_435_006_244_96,
                -2.200_894_217_559_95,
            ],
        },
    ),
    (
        "a leaned rod",
        0.517_194_534_700_921_5,
        Swept {
            o: [
                -0.311_288_185_289_282_65,
                0.508_828_229_729_941_5,
                -0.081_774_310_301_485_78,
            ],
            x: [
                0.428_877_622_908_033_9,
                0.845_934_718_164_016_3,
                0.316_951_789_983_146_4,
            ],
            y: [
                0.518_941_930_352_540_7,
                -0.517_898_700_102_186_5,
                0.680_058_974_909_120_9,
            ],
            v: [
                0.814_077_710_543_582_1,
                -1.330_682_434_778_407_2,
                0.213_855_348_379_667_44,
            ],
        },
        Swept {
            o: [
                -0.407_038_855_271_791_07,
                0.665_341_217_389_203_6,
                -0.106_927_674_189_833_72,
            ],
            x: [
                -0.664_907_276_818_254_9,
                0.334_838_011_211_199_77,
                -0.667_668_944_524_350_9,
            ],
            y: [
                0.122_425_643_864_637_7,
                0.930_655_598_948_765_8,
                0.344_807_363_421_436_7,
            ],
            v: [
                0.814_077_710_543_582_1,
                -1.330_682_434_778_407_2,
                0.213_855_348_379_667_44,
            ],
        },
    ),
];

/// `body` has two solids that validation passes and the separation door
/// certifies.
fn is_two_solids(what: &str, body: &AtRestBody<f64>) {
    let checked = topo::validate_pseudomanifold(body, &ContactRecords::default(), tol());
    assert_eq!(checked, Ok(()), "{what}");
    let solids: Vec<_> = body.solids().map(|(k, _)| k).collect();
    let [one, other] = solids[..] else {
        panic!("{what}: {} solids", solids.len());
    };
    let apart = SolidSeparation::of(body, tol()).unwrap();
    assert_eq!(apart.certify(one, other), Ok(()), "{what}");
}

/// **Each pose's cut is two solids, where it stands and turned a hundred
/// metres off, and a slab across both takes its part of each.** The cut and
/// what the slab leaves and takes add up. Red where no direction is read off
/// the two faces' own supports; the first pose alone, where the step before's
/// point is dropped from the iteration.
#[test]
fn a_rod_less_a_thin_leaned_post_is_two_solids_that_a_boolean_takes() {
    for (what, r, rod, post) in &POSES {
        let cut = topo::subtract(&rod.rod(*r), &post.rod(1.0), tol());
        let cut = cut.unwrap_or_else(|e| panic!("{what}: {e}"));
        let cut = &cut.body().unwrap().body;
        is_two_solids(what, cut);

        let (sin, cos) = 0.9f64.sin_cos();
        let turned = [[cos, sin, 0.0], [-sin, cos, 0.0], [0.0, 0.0, 1.0]].map(vec);
        let [x, y, z] = turned;
        let away = Affine3::from_parts(Mat3::from_cols(x, y, z), vec([60.0, -70.0, 40.0]));
        let away = Isometry::Proper(rigid(&away, tol()));
        let moved = cut.moved_by(&away, tol()).unwrap();
        is_two_solids(&format!("{what}, turned and moved off"), &moved);

        let slab = rod.slab([2.0 * r; 2], [0.45, 0.55]);
        let [left, taken] = [topo::subtract, topo::intersect].map(|op| {
            let got = op(cut, &slab, tol()).unwrap_or_else(|e| panic!("{what}: {e}"));
            volume(what, &got.body().unwrap().body)
        });
        let whole = volume(what, cut);
        same(what, (left.0 + taken.0, left.1 + taken.1), whole);
        assert!(taken.0 > 0.0 && taken.0 < PI * r * r * rod.height() * 0.1);
    }
}

/// **A slab cut through by such a post is two solids as well**: flat faces pass
/// the post's wall on either side. The post is a unit disc seen nearly edge on,
/// a sixth as thick as it is wide, and ends inside the slab's length.
#[test]
fn a_slab_cut_through_by_a_thin_leaned_post_is_two_solids() {
    let sin = 1.0 / 6.0;
    let cos = f64::sqrt(1.0 - sin * sin);
    let (x, y) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let up = |h| [0.0, 0.0, h];
    let slab = Swept {
        o: up(0.0),
        x,
        y,
        v: up(3.0),
    };
    let slab = slab.slab([0.3, 1.3 * sin], [0.0, 1.0]);
    let post = Swept {
        o: up(0.4),
        x,
        y: [0.0, sin, cos],
        v: up(2.0),
    };
    let cut = topo::subtract(&slab, &post.rod(1.0), tol()).unwrap();
    is_two_solids("a slab", &cut.body().unwrap().body);
}
