//! **Review probes of the loft to a point** (`crates/sweep/README.md`, "How
//! a loft ends"), beside `a_loft_ends_at_a_point.rs`. Rows whose names end
//! in `_red` fail on the reviewed head `e5e16ecf8a2`, the random one at some
//! seeds, and say what they find.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::ProfileLoop;
use profile::test_support::bulge_loop;
use sweep::test_support::{rigid_places, turn_about};
use sweep::{
    CapEnd, LoftEnd, LoftEnds, LoftError, LoftMatch, LoftPlaces, LoftSlab, Lofted, loft_body,
};
use test_utils::fuzz;

type Outline = Vec<(f64, f64, f64)>;

fn tol() -> Tol {
    Tol::witness()
}

fn section(outline: &Outline) -> Vec<ProfileLoop<f64>> {
    let corners = outline.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
    vec![bulge_loop(corners.collect())]
}

fn loft(
    outlines: &[Outline],
    places: &[Affine3<f64>],
    ends: [Option<Point3<f64>>; 2],
    v_degree: usize,
) -> Result<Lofted<f64>, LoftError> {
    let [start, end] = ends.map(|at| at.map_or(LoftEnd::Outline, LoftEnd::Point));
    let sections: Vec<_> = outlines.iter().map(section).collect();
    let planes = rigid_places(places, tol());
    let places = LoftPlaces {
        planes: &planes,
        ends: LoftEnds { start, end },
    };
    loft_body::<f64>(&sections, places, &LoftMatch::InOrder, v_degree, tol())
}

fn volume(lofted: &Lofted<f64>) -> f64 {
    let at = topo::test_support::pinned_resolution(tol());
    topo::mass_properties(&lofted.body, tol(), at)
        .expect("a loft's volume is read")
        .enclosure
        .volume
}

fn polygon(points: &[(f64, f64)]) -> Outline {
    points.iter().map(|&(x, y)| (x, y, 0.0)).collect()
}

fn area(points: &Outline) -> f64 {
    let next = points.iter().cycle().skip(1);
    let twice = points.iter().zip(next).map(|(a, b)| a.0 * b.1 - b.0 * a.1);
    twice.sum::<f64>() / 2.0
}

/// A pyramid's walls are planar and never turn, so none has a turn to be
/// undecided about. On the reviewed head each of these is
/// `TurnUndecided { slab: Point { end: End, .. } }` with no margin.
#[test]
fn these_pyramids_build_red() {
    let cases = [
        (
            polygon(&[(0.85, 0.61), (-0.41, 0.53), (-0.78, -0.13), (0.47, -0.64)]),
            Point3::new(0.35, -0.9, 0.88),
        ),
        (
            polygon(&[
                (-0.61, 1.0),
                (-1.0, -0.34),
                (-0.07, -0.83),
                (0.96, -0.32),
                (0.28, 0.43),
            ]),
            Point3::new(-0.55, 0.86, 2.2),
        ),
    ];
    for (base, tip) in cases {
        let built = loft(
            &[base.clone()],
            &[Affine3::identity()],
            [None, Some(tip)],
            1,
        )
        .unwrap_or_else(|e| panic!("a pyramid over {base:?} builds, got {e:?}: {e}"));
        let cone = area(&base) * tip.z / 3.0;
        assert!((volume(&built) - cone).abs() < 1e-11, "{base:?}");
    }
}

/// Every cone over a star-shaped polygon builds, its point at either end,
/// and holds a third of base times height.
#[test]
fn a_random_pyramid_builds_red() {
    let mut rng = fuzz::start("a pyramid to a random point");
    for _ in 0..fuzz::scaled(60) {
        let corners = 3 + (rng.unit() * 6.0) as usize;
        let base: Outline = (0..corners)
            .map(|k| {
                let turn = TAU * (k as f64 + 0.5 * rng.unit() - 0.25) / corners as f64;
                let r = 0.5 + 0.7 * rng.unit();
                (r * turn.cos(), r * turn.sin(), 0.0)
            })
            .collect();
        let height = 0.5 + 2.0 * rng.unit();
        let (x, y) = (2.0 * rng.unit() - 1.0, 2.0 * rng.unit() - 1.0);
        let below = [Some(Point3::new(x, y, -height)), None];
        let above = [None, Some(Point3::new(x, y, height))];
        for ends in [below, above] {
            let built = loft(&[base.clone()], &[Affine3::identity()], ends, 1);
            let built =
                built.unwrap_or_else(|e| panic!("{base:?} {ends:?}: {e}; {}", fuzz::replay()));
            let cone = area(&base) * height / 3.0;
            assert!((volume(&built) - cone).abs() < 1e-9, "{}", fuzz::replay());
        }
    }
}

/// Two round outlines and a point at v-degree 2, a finished body. On the
/// reviewed head `mesh::tessellate` panics on it: "identified-vertex fan
/// edge … used 4 times in one trimmed patch".
#[test]
fn a_round_loft_to_a_point_at_v_degree_two_meshes_red() {
    let b = (TAU / 16.0).tan();
    let circle = |r: f64| vec![(r, 0.0, b), (0.0, r, b), (-r, 0.0, b), (0.0, -r, b)];
    let places = [0.0, 1.0].map(|z| Affine3::translation(Vec3::new(0.0, 0.0, z)));
    let tip = [None, Some(Point3::new(0.0, 0.0, 3.0))];
    let built = loft(&[circle(3.0), circle(1.0)], &places, tip, 2).expect("it builds");
    mesh::tessellate(&built.body, 5e-2, tol()).expect("a finished body meshes");
}

/// Outlines that share an edge or a corner, with a point before them: the
/// slabs that pin it are counted from the point, and a refusal names them
/// by the sections.
#[test]
fn outlines_that_share_a_corner_go_on_from_a_start_point() {
    let square = polygon(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]);
    for axis in [[1.0, 0.0, 0.0], [1.0, -1.0, 0.0]] {
        let places = [0.0, 0.4].map(|turn| turn_about([0.0; 3], axis, turn));
        let outlines = [square.clone(), square.clone()];
        let start = [Some(Point3::new(1.0, 1.0, -1.5)), None];
        let wedge = volume(&loft(&outlines, &places, [None; 2], 1).expect("the wedge builds"));
        let both = volume(&loft(&outlines, &places, start, 1).expect("and with a point"));
        assert!((both - wedge - 2.0).abs() < 1e-11, "{wedge} {both}");
        let Err(LoftError::PinnedCorner { slab, moving, .. }) = loft(&outlines, &places, start, 2)
        else {
            panic!("one wall through the point retraces the shared corner");
        };
        assert_eq!(slab, 0);
        let point = LoftSlab::Point {
            end: CapEnd::Start,
            section: 0,
        };
        assert_eq!(moving, point);
    }
}
