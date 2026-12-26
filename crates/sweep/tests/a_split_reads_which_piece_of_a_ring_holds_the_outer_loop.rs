//! **A split reads which piece of a divided ring holds the face's outer
//! loop.** Holes with several lobes across the cut, so that a face has
//! pairs of crossings with both ends on one ring, and a chord between them
//! divides that ring.
//!
//! With the side read, the rows are green in whatever order the pairs are
//! joined. The four-lobed plate goes red where nothing reads it
//! (`ChordJoiner::new` for `ChordJoiner::reading_sides`) and the pairs are
//! not joined along the section (in the null edges' record order, or every
//! other pair first). The other plates and the drum stay green there: they
//! hold their volumes, and the chevron the order by coordinates its own
//! docs name. The spline wall was not tried there.
//! The side read alone is held by topo's `a_band_cut_at_its_hole_alone`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Interval, Point2, Point3, Real, Tol, Vec3};
use profile::SketchPlane;
use sweep::test_support::{extruded, finished};
use topo::{AtRestBody, SplitPart};

fn tol() -> Tol {
    Tol::witness()
}

/// The plate of thickness 1 with outline `loops[0]` and the rest its
/// holes, each loop started `turn` corners on.
fn plate<T: geom_core::Decide + topo::AtRestPolicy>(
    loops: &[Vec<(f64, f64)>],
    turn: usize,
) -> T::Finished {
    let loops = loops
        .iter()
        .map(|l| {
            let mut l = l.clone();
            let by = turn % l.len();
            l.rotate_left(by);
            profile::test_support::bulge_loop(
                l.into_iter()
                    .map(|(x, y)| (Point2::new(x, y).map(T::from_f64), T::zero()))
                    .collect(),
            )
        })
        .collect();
    let body = extruded(SketchPlane::<T>::xy(), loops, T::one(), tol());
    finished("the plate", body, tol())
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    let at = topo::test_support::pinned_resolution(tol());
    topo::mass_properties(body, tol(), at)
        .unwrap()
        .enclosure
        .volume
}

/// The halves of `body` cut at `origin` across `normal`, each valid at
/// rest: `[above, below]`.
fn halves(
    label: &str,
    body: &AtRestBody<f64>,
    origin: Point3<f64>,
    normal: Vec3<f64>,
) -> [AtRestBody<f64>; 2] {
    let plane = topo::test_support::split_plane(origin, normal.normalize(), tol());
    let r = topo::split(body, &plane, tol())
        .unwrap_or_else(|e| panic!("{label}: {}", e.render(geom_brep::recourse::Reading::Build)));
    [&r.above, &r.below].map(|part: &SplitPart<f64>| {
        let half = part.body().expect("both sides hold material");
        assert_eq!(
            topo::validate_geometric(half, tol()),
            Ok(()),
            "{label}: a half at rest"
        );
        half.clone()
    })
}

/// A 12 × 8 plate with two interlocked holes, a U and an upturned U: the
/// line `y = 0` meets the plate's edge, then an arm of each hole in turn,
/// twice over.
fn interlocked() -> [Vec<(f64, f64)>; 3] {
    [
        vec![(-6.0, -4.0), (6.0, -4.0), (6.0, 4.0), (-6.0, 4.0)],
        vec![
            (-4.0, -2.0),
            (0.0, -2.0),
            (0.0, 1.0),
            (-1.0, 1.0),
            (-1.0, -1.0),
            (-3.0, -1.0),
            (-3.0, 1.0),
            (-4.0, 1.0),
        ],
        vec![
            (-2.5, 2.5),
            (-2.5, -0.5),
            (-1.5, -0.5),
            (-1.5, 1.5),
            (1.0, 1.5),
            (1.0, -0.5),
            (2.0, -0.5),
            (2.0, 2.5),
        ],
    ]
}

/// **Two interlocked holes, each crossed four times**, whichever corner
/// each loop starts at and whichever way up the plane is: the halves hold
/// their closed forms, and at `Interval` the split answers with the same
/// census.
#[test]
fn interlocked_holes_split_whatever_corner_their_loops_start_at() {
    let origin = Point3::new(0.0, 0.0, 0.5);
    // Over y = 0: the plate's 48, less the U's two arms (2) and the other
    // hole's two arms (3) and bar (4.5). Under it: 48, less the U's arms
    // (2) and bar (4) and the other's arms (1).
    let want = [38.5, 41.0];
    for turn in 0..8 {
        for up in [1.0, -1.0] {
            let label = format!("turned {turn}, normal {up:+}");
            let normal = Vec3::new(0.0, up, 0.0);
            let got = halves(&label, &plate::<f64>(&interlocked(), turn), origin, normal);
            let want = if up > 0.0 { want } else { [want[1], want[0]] };
            for (half, want) in got.iter().zip(want) {
                let v = volume(half);
                assert!((v - want).abs() < 1e-9, "{label}: {v}, want {want}");
            }
            if turn > 1 {
                continue;
            }
            let boxed = plate::<Interval>(&interlocked(), turn);
            let plane = topo::test_support::split_plane(
                origin.map(Interval::from_f64),
                normal.map(Interval::from_f64),
                tol(),
            );
            let r = topo::split(&boxed, &plane, tol())
                .unwrap_or_else(|e| panic!("{label}, at Interval: {e:?}"));
            for (part, half) in [&r.above, &r.below].into_iter().zip(&got) {
                let part = part.body().expect("both sides hold material");
                assert_eq!(
                    (part.faces().count(), part.edges().count()),
                    (half.faces().count(), half.edges().count()),
                    "{label}: the census at Interval"
                );
            }
        }
    }
}

/// **A hole of four lobes under a tilted plane**: the plate's floor and
/// top each cross it on a line of their own.
#[test]
fn a_four_lobed_hole_splits_under_a_tilted_plane() {
    let lobes = |turn: f64| -> Vec<(f64, f64)> {
        (0..8)
            .map(|i| {
                let at = turn - f64::from(i) * core::f64::consts::FRAC_PI_4;
                let r = if i % 2 == 0 { 1.6 } else { 0.3 };
                (r * at.cos(), r * at.sin())
            })
            .collect()
    };
    for step in 0..12 {
        let label = format!("turned {step}/12 of a right angle");
        let turn = f64::from(step) * core::f64::consts::FRAC_PI_2 / 12.0;
        let body = plate::<f64>(
            &[
                vec![(-4.0, -3.0), (4.0, -3.0), (4.0, 3.0), (-4.0, 3.0)],
                lobes(turn + 0.05),
            ],
            usize::try_from(step).unwrap(),
        );
        let [above, below] = halves(
            &label,
            &body,
            Point3::new(0.0, 0.0, 0.5),
            Vec3::new(-0.16, 0.99, 0.9),
        );
        let (sum, whole) = (volume(&above) + volume(&below), volume(&body));
        assert!((sum - whole).abs() < 1e-9, "{label}: {sum} against {whole}");
    }
}

/// **A plate with one chevron hole, cut across both its arms** along
/// `(1, −2)`, at several places. Red where the split orders its
/// crossings by their coordinates in the plane: under a normal
/// `(2, 1, ·)` a face's four crossings share the first in truth, and
/// rounding orders them, so the hole is divided before it is linked.
#[test]
fn a_chevron_hole_splits_wherever_its_crossings_tie() {
    let origin = |x: f64, y: f64| Point3::new(x, y, 0.5);
    for at in 0..12 {
        let (x, y) = (0.1 * f64::from(at % 4), 0.1 * f64::from(at / 4));
        // The cut runs along `a` on the floor and the top.
        let corner = |a: f64, b: f64| (x + 0.4 * (a + 2.0 * b), y + 0.4 * (b - 2.0 * a));
        let hole = vec![
            corner(0.0, 0.3),
            corner(1.5, -1.0),
            corner(0.0, 1.0),
            corner(-1.5, -1.0),
        ];
        let outline = vec![(-4.0, -4.0), (4.0, -4.0), (4.0, 4.0), (-4.0, 4.0)];
        let body = plate::<f64>(&[outline, hole], 0);
        let label = format!("the chevron at ({x}, {y})");
        let [above, below] = halves(&label, &body, origin(x, y), Vec3::new(2.0, 1.0, 0.1));
        // The chevron is 1.05 in `(a, b)`, scaled by `0.4² · 5`.
        let (sum, whole) = (volume(&above) + volume(&below), 64.0 - 0.84);
        assert!((sum - whole).abs() < 1e-9, "{label}: {sum} against {whole}");
    }
}

/// **A cylinder's wall crossed four times on one ring**: a drum with a
/// U-shaped pocket through its wall, its arms across the cut, at eight
/// places round the axis. The section on the wall is one conic, so where
/// its walk starts is where the wall's angle does.
#[test]
fn a_walls_ring_crossed_four_times_splits_wherever_it_lies() {
    let p = |x: f64, y: f64| (Point2::new(x, y), 0.0);
    let drum = finished(
        "the drum",
        sweep::test_support::revolved_about_y(
            vec![p(0.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(0.0, 1.0)],
            sweep::Revolution::Full,
            tol(),
        ),
        tol(),
    );
    let u = vec![
        p(-0.4, -0.5),
        p(0.4, -0.5),
        p(0.4, 0.4),
        p(0.2, 0.4),
        p(0.2, -0.3),
        p(-0.2, -0.3),
        p(-0.2, 0.4),
        p(-0.4, 0.4),
    ];
    let along = SketchPlane::<f64>::xy();
    let tool = extruded(
        along,
        vec![profile::test_support::bulge_loop(u)],
        2.0,
        tol(),
    );
    let o = Point3::new(0.0, 0.0, 0.0);
    for k in 0..16 {
        let label = format!("at {k}/16 of a turn");
        // Clear of the drum's seam, wherever it is.
        let turn = Affine3::rotation_about_axis(
            o,
            Vec3::unit_y(),
            0.3 + f64::from(k) * core::f64::consts::FRAC_PI_8,
        );
        let out = topo::transform_rigid(
            &tool,
            &geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, 0.5)).unwrap(),
        )
        .unwrap();
        let tool =
            topo::transform_rigid(&out, &geom_core::test_support::rigid(&turn, tol())).unwrap();
        let tool = finished("the U", tool, tol());
        let body = topo::subtract(&drum, &tool, tol())
            .unwrap()
            .body()
            .expect("the pocketed drum holds material")
            .body
            .clone();
        for normal in [Vec3::unit_y(), Vec3::new(0.1, 1.0, 0.05)] {
            let label = format!("{label}, across {normal:?}");
            let [above, below] = halves(&label, &body, o, normal);
            let (sum, whole) = (volume(&above) + volume(&below), volume(&body));
            assert!((sum - whole).abs() < 1e-7, "{label}: {sum} against {whole}");
        }
    }
}

/// **A spline wall crossed four times on one ring**: a loft of three squares
/// with a U-shaped pocket through one wall, its arms across the cut. A
/// spline wall's pairs come from the reduction's reading of its section,
/// in the order its null edges are recorded and not along the section.
///
/// The volumes are read coarsely, at one width whatever ε is: a half on the
/// wrong side of the pocket is off by far more.
#[test]
fn a_spline_walls_ring_crossed_four_times_splits() {
    let square = |r: f64| {
        let corners = [(-r, -r), (r, -r), (r, r), (-r, r)];
        vec![profile::test_support::bulge_loop(
            corners.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec(),
        )]
    };
    let read = |body: &AtRestBody<f64>| {
        let coarse = topo::test_support::resolution(1e-4);
        let m = topo::mass_properties(body, tol(), coarse)
            .unwrap()
            .enclosure;
        assert!(m.volume_pad < 5e-3, "the volume's pad: {:e}", m.volume_pad);
        (m.volume, m.volume_pad)
    };
    let planes = sweep::test_support::stacked_at(&[-1.0, 0.0, 1.0]);
    let sections = [1.0, 1.4, 1.0].map(square);
    let loft =
        sweep::loft_body::<f64>(&sections, &planes, &sweep::LoftMatch::InOrder, 2, tol()).unwrap();
    let mut body = finished("the loft", loft.body.into_body(), tol());
    for (y, z) in [
        ((-0.4, -0.2), (-0.3, 0.3)),
        ((0.2, 0.4), (-0.3, 0.3)),
        ((-0.3, 0.3), (-0.3, -0.15)),
    ] {
        let bar = sweep::test_support::brick::<f64>((0.5, 3.0), y, z, tol());
        body = topo::subtract(&body, &finished("a bar", bar, tol()), tol())
            .unwrap()
            .body()
            .expect("the pocketed loft holds material")
            .body
            .clone();
    }
    let whole = read(&body);
    for normal in [Vec3::unit_z(), Vec3::new(0.1, 0.05, 1.0)] {
        let label = format!("across {normal:?}");
        let [above, below] = halves(&label, &body, Point3::new(0.0, 0.0, 0.07), normal);
        let (a, b) = (read(&above), read(&below));
        assert!(
            (a.0 + b.0 - whole.0).abs() <= a.1 + b.1 + whole.1,
            "{label}: {a:?} and {b:?} against {whole:?}"
        );
    }
}
