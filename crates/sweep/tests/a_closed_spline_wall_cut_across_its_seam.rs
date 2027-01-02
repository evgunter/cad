//! **A closed spline wall cut across its seam, by the booleans.** The wall
//! (`topo::test_support::straight_barrel`) is one spline net closed in `u`,
//! cut into two faces by generators, its seam inside one of them. A partner
//! whose section with the wall runs through the seam has an edge whose image
//! breaks there, and leaves a face that lies across it: the image, the
//! certificate, the volume and the mesh all read the wall past its seam.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, RigidMotion, Tol, Vec3};
use mesh::validate::{check_mesh, check_volume};
use topo::test_support::{
    barrel, barrel_section, barrel_solid, finished, straight_barrel, volume_at,
};
use topo::{AtRestBody, Body, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// The volume of the wall's solid, cut into two faces at `cuts`, less
/// `partner`, and its half-width, meshed too: the mesh is closed and its
/// volume the body's to δ times its area.
fn left_by(cuts: (f64, f64), partner: Body<f64>) -> (f64, f64) {
    left_of(barrel_solid(&straight_barrel(), cuts, tol()), partner)
}

/// [`left_by`]'s volume, of the solid `wall`.
fn left_of(wall: Body<f64>, partner: Body<f64>) -> (f64, f64) {
    let wall = finished("the wall", wall, tol());
    let partner = finished("the partner", partner, tol());
    let result = topo::subtract(&wall, &partner, tol());
    let Ok(BooleanResult::Body(built)) = result else {
        panic!("the cut builds a body: {result:?}");
    };
    let read = volume_at("the cut", &built.body, tol(), 1e-5);
    let delta = 2e-2;
    let mesh = mesh::tessellate(&built.body, delta, tol())
        .unwrap_or_else(|e| panic!("the cut meshes: {e:?}"));
    check_mesh(&mesh).unwrap_or_else(|e| panic!("the mesh is closed: {e:?}"));
    check_volume(&mesh, read.volume, read.surface_area, delta)
        .unwrap_or_else(|e| panic!("the mesh holds the body: {e:?}"));
    (read.volume, read.volume_pad)
}

/// The wall's cuts on either side of a quarter of its turn: far enough apart
/// that its rims certify at ε 1e-12
/// (`work/pcert/a-correct-stated-image-far-from-the-origin-reads-in-band-at-a-fine-band.md`).
const APART: (f64, f64) = (0.2, 0.7);

/// The half space above `y = d`, as a brick past the wall.
fn above(d: f64) -> Body<f64> {
    sweep::test_support::brick((-3.0, 3.0), (d, 3.0), (-1.0, 2.0), tol())
}

/// The area of the wall's section between `y = 0` and `y = d`, for `d` from 0
/// to 1: twice `∫ x dy` along its parabolas up to `y = d`. Each has its ends
/// on the unit circle an eighth of `π` apart and its middle control point at
/// the 16-gon's corner between them, so `x dy/dt` is a cubic in `t`, which
/// Simpson's rule integrates exactly.
fn strip(d: f64) -> f64 {
    let half = std::f64::consts::PI / 16.0;
    let mut area = 0.0;
    for k in 0..4 {
        let on = |j: i32, r: f64| {
            let (y, x) = (f64::from(2 * k + j) * half).sin_cos();
            (r * x, r * y)
        };
        let (p, q, r) = (on(0, 1.0), on(1, 1.0 / half.cos()), on(2, 1.0));
        if p.1 >= d {
            break;
        }
        let (rise, bend) = (2.0 * (q.1 - p.1), p.1 - 2.0 * q.1 + r.1);
        let up = d - p.1;
        let end = (2.0 * up / (rise + (rise * rise + 4.0 * bend * up).max(0.0).sqrt())).min(1.0);
        let run = |t: f64| {
            let x = p.0 * (1.0 - t).powi(2) + 2.0 * q.0 * t * (1.0 - t) + r.0 * t * t;
            x * (rise + 2.0 * bend * t)
        };
        area += end / 6.0 * (run(0.0) + 4.0 * run(0.5 * end) + run(end));
    }
    2.0 * area
}

/// **A half space whose plane runs up the wall five millimetres off its
/// seam, on either side of it, leaves the solid's closed form**: the half on
/// the far side of `y = 0`, about which the wall is symmetric, and the strip
/// between ([`strip`]) more or less. The rims it cuts run past the seam by
/// those five millimetres.
///
/// *Breaks if* the section's image stops at the seam, or the foot of a point
/// on the seam's low side does (the operation refuses), or the face left
/// across it is measured on the net's extension.
#[test]
fn a_half_space_beside_the_seam_leaves_its_closed_form() {
    for side in [1.0, -1.0] {
        let d = side * 5e-3;
        let (left, pad) = left_by(APART, above(d));
        let want = 0.5 * barrel_section() + side * strip(5e-3);
        let off = (left - want).abs();
        assert!(
            off <= pad + 1e-14 && pad < 1e-4,
            "{d}: {left} is left to {pad:e}, not {want}"
        );
    }
}

/// **A half space whose plane holds the seam leaves half the solid**, the
/// half on either side, of a straight wall and of a bulging one, both
/// symmetric about it.
///
/// *Breaks if* a section along the seam is listed as two arcs, one on each
/// side of the chart (the operation refuses `PadsMeet`), or as a line that
/// ends on neither rim (it refuses `CurvedPairUnsupported`).
#[test]
fn a_half_space_through_the_seam_leaves_half() {
    for (wall, name) in [
        (straight_barrel(), "straight"),
        (barrel(1.0, 0.0), "bulging"),
    ] {
        let solid = || barrel_solid(&wall, APART, tol());
        let whole = volume_at(name, &finished(name, solid(), tol()), tol(), 1e-5);
        for y in [(0.0, 3.0), (-3.0, 0.0)] {
            let half = sweep::test_support::brick((-3.0, 3.0), y, (-1.0, 2.0), tol());
            let (left, pad) = left_of(solid(), half);
            let pad = pad + 0.5 * whole.volume_pad;
            assert!(
                (left - 0.5 * whole.volume).abs() <= pad + 1e-14 && pad < 1e-4,
                "{name}, less y in {y:?}: {left} is left to {pad:e} of {}",
                whole.volume
            );
        }
    }
}

/// **A brick with a face through the seam and two edges ending on it takes
/// its closed form from the wall**, in either operand order: the wall's
/// section between `y = 0` and `y = 0.13` ([`strip`]'s half), less what lies
/// inside `x = 0.5`, 0.3 high.
///
/// *Breaks if* a section along the seam is listed as two arcs (the operation
/// refuses `PadsMeet`), or the seam's normal is not read where the brick's
/// edges end (it refuses `NormalAtSplineCrease`).
#[test]
fn a_brick_cornered_on_the_seam_meets_the_wall_in_its_closed_form() {
    let wall = finished(
        "the wall",
        barrel_solid(&straight_barrel(), APART, tol()),
        tol(),
    );
    let brick = finished(
        "the brick",
        sweep::test_support::brick::<f64>((0.5, 1.5), (0.0, 0.13), (0.3, 0.6), tol()),
        tol(),
    );
    let want = 0.3 * (0.5 * strip(0.13) - 0.5 * 0.13);
    for (order, a, b) in [
        ("wall first", &wall, &brick),
        ("brick first", &brick, &wall),
    ] {
        let result = topo::intersect(a, b, tol());
        let Ok(BooleanResult::Body(built)) = result else {
            panic!("{order}: the two meet in a body: {result:?}");
        };
        let read = volume_at(order, &built.body, tol(), 1e-5);
        assert!(
            (read.volume - want).abs() <= read.volume_pad + 1e-14 && read.volume_pad < 1e-6,
            "{order}: {} to {:e}, not {want}",
            read.volume,
            read.volume_pad
        );
    }
}

/// The faces, edges and vertices of a body.
fn counts(body: &AtRestBody<f64>) -> [usize; 3] {
    [
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
    ]
}

/// The straight wall's solid, cut into two faces at `cuts`.
fn straight(cuts: (f64, f64)) -> Body<f64> {
    barrel_solid(&straight_barrel(), cuts, tol())
}

/// The brick over `x`, `y` and `z`, and its volume.
fn over(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> (Body<f64>, f64) {
    (
        sweep::test_support::brick(x, y, z, tol()),
        (x.1 - x.0) * (y.1 - y.0) * (z.1 - z.0),
    )
}

/// Holds `wall`, the straight wall's solid, with a brick of volume
/// `of_brick` to the volume `shared` that the two share and to the faces,
/// edges and vertices of the intersection, the difference and the union: the
/// first and the last in either operand order, each result meshed closed.
fn holds(
    what: &str,
    wall: Body<f64>,
    (brick, of_brick): (Body<f64>, f64),
    shared: f64,
    want: [[usize; 3]; 3],
) {
    held(true, what, wall, (brick, of_brick), shared, want);
}

/// [`holds`], the meshes read where `meshed`.
fn held(
    meshed: bool,
    what: &str,
    wall: Body<f64>,
    (brick, of_brick): (Body<f64>, f64),
    shared: f64,
    want: [[usize; 3]; 3],
) {
    let wall = finished("the wall", wall, tol());
    let brick = finished("the brick", brick, tol());
    let whole = barrel_section();
    let both = whole + of_brick - shared;
    for (op, result, volume, want) in [
        (
            "meets",
            topo::intersect(&wall, &brick, tol()),
            shared,
            want[0],
        ),
        (
            "is met by",
            topo::intersect(&brick, &wall, tol()),
            shared,
            want[0],
        ),
        (
            "less",
            topo::subtract(&wall, &brick, tol()),
            whole - shared,
            want[1],
        ),
        ("and", topo::union(&wall, &brick, tol()), both, want[2]),
        (
            "is joined by",
            topo::union(&brick, &wall, tol()),
            both,
            want[2],
        ),
    ] {
        let what = format!("{what}: the wall {op} the brick");
        let Ok(BooleanResult::Body(built)) = result else {
            panic!("{what} in a body: {result:?}");
        };
        let read = volume_at(&what, &built.body, tol(), 1e-5);
        assert!(
            (read.volume - volume).abs() <= read.volume_pad + 1e-13 && read.volume_pad < 2e-4,
            "{what} in {} to {:e}, not {volume}",
            read.volume,
            read.volume_pad
        );
        assert_eq!(counts(&built.body), want, "{what}: faces, edges, vertices");
        if !meshed {
            println!(
                "RUNMESH {what}: {:?}",
                mesh::tessellate(&built.body, 2e-2, tol()).map(|_| ())
            );
            continue;
        }
        let delta = 2e-2;
        let mesh = mesh::tessellate(&built.body, delta, tol())
            .unwrap_or_else(|e| panic!("{what} meshes: {e:?}"));
        check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: the mesh is closed: {e:?}"));
        check_volume(&mesh, read.volume, read.surface_area, delta)
            .unwrap_or_else(|e| panic!("{what}: the mesh holds the body: {e:?}"));
    }
}

/// The volume the pocket's brick shares with the wall, from `y = -low` to
/// `y = 0.17`, `x` from 0.5, 0.3 high.
fn in_the_pocket(low: f64) -> f64 {
    0.3 * 0.5 * (strip(low) + strip(0.17) - (low + 0.17))
}

/// **A pocket in the wall's side across its seam** has its closed form
/// under every operation: a brick from `y = -0.13` to `0.17`, whose level
/// faces each cut the wall in an edge that runs over the seam inside one of
/// its faces, on either cut of the wall.
///
/// Each level face's section goes once round the wall and is a loop, so
/// either edge is whole, with no vertex on the seam.
///
/// *Breaks if* a section that goes once round is listed as an arc with its
/// ends at the seam: each edge is then in two, with a vertex there.
#[test]
fn a_pocket_across_the_seam_has_its_closed_form() {
    for cuts in [(0.05, 0.55), (0.25, 0.75)] {
        holds(
            "a pocket",
            straight(cuts),
            over((0.5, 1.5), (-0.13, 0.17), (0.3, 0.6)),
            in_the_pocket(0.13),
            [[6, 12, 8], [9, 18, 12], [9, 18, 12]],
        );
    }
}

/// **A pocket away from the origin and turned** is the same pocket.
#[test]
fn a_moved_pocket_across_the_seam_has_its_closed_form() {
    let axis = geom_core::UnitVec3::stated(Vec3::new(1.0, 2.0, -0.5).normalize()).unwrap();
    let motion = RigidMotion::rotation_then_translation(axis, 0.7, Vec3::new(3.0, -5.0, 2.0));
    let motion = motion.unwrap();
    let moved = |body: &Body<f64>| topo::transform_rigid(body, &motion).unwrap();
    let (brick, of_brick) = over((0.5, 1.5), (-0.13, 0.17), (0.3, 0.6));
    holds(
        "a moved pocket",
        moved(&straight(APART)),
        (moved(&brick), of_brick),
        in_the_pocket(0.13),
        [[6, 12, 8], [9, 18, 12], [9, 18, 12]],
    );
}

/// The area under a square of half-width `half`, turned by `lean` about its
/// middle, that the straight wall and the plane `x = 0.5` hold between them,
/// summed over thin strips of the wall's section: to `1e-9`.
fn under_a_leaning_square(half: f64, lean: f64) -> f64 {
    let (near, far) = (
        half * (lean.cos() - lean.sin()).abs(),
        half * (lean.cos() + lean.sin()),
    );
    // The square's height over `y`: whole up to `near`, then falling to
    // nothing at `far`.
    let whole = 2.0 * half / lean.cos().max(lean.sin());
    let height = |y: f64| whole * ((far - y) / (far - near)).min(1.0);
    let half_way = |d: f64| 0.5 * strip(d) - 0.5 * d;
    [(0.0, near), (near, far)]
        .iter()
        .map(|(from, to)| {
            let count = 2000;
            let at = |i: i32| from + (to - from) * f64::from(i) / f64::from(count);
            (0..count)
                .map(|i| {
                    let (low, high) = (at(i), at(i + 1));
                    2.0 * height(0.5 * (low + high)) * (half_way(high) - half_way(low))
                })
                .sum::<f64>()
        })
        .sum()
}

/// **A pocket whose floor and roof lean across the seam** has its volume:
/// the wall bends across the seam, so a leaning face cuts it in two arcs
/// that meet there, and either half of the edge ends at the vertex the
/// joint mints.
///
/// *Breaks if* two arcs of one section that meet at a joint read as arcs
/// too close to part (`PadsMeet`).
#[test]
fn a_leaning_pocket_across_the_seam_has_its_volume() {
    let lean = 0.5;
    let (brick, of_brick) = over((0.5, 1.5), (-0.1, 0.1), (-0.1, 0.1));
    let turn = RigidMotion::rotation(geom_core::UnitVec3::exact_x(), lean).unwrap();
    let up = RigidMotion::translation(Vec3::new(0.0, 0.0, 0.45)).unwrap();
    let brick = topo::transform_rigid(&brick, &turn).unwrap();
    let brick = topo::transform_rigid(&brick, &up).unwrap();
    holds(
        "a leaning pocket",
        straight(APART),
        (brick, of_brick),
        under_a_leaning_square(0.1, lean),
        [[6, 14, 10], [9, 20, 14], [9, 20, 14]],
    );
}

/// **A pocket with a corner on the seam** has no vertex there but its own:
/// the brick's edges stand on the seam, and half the band's zero to either
/// side of it.
///
/// *Breaks if* a joint is minted where an edge already meets the wall.
#[test]
fn a_pocket_cornered_on_the_seam_mints_no_joint() {
    for off in [0.0, 0.5, -0.5] {
        let y = off * tol().eps();
        holds(
            &format!("a corner {off} ε off the seam"),
            straight(APART),
            over((0.5, 1.5), (y, 0.17), (0.3, 0.6)),
            // The wall stands `1` from the axis there, to a square of ε.
            in_the_pocket(0.0) - 0.3 * 0.5 * y,
            [[6, 12, 8], [9, 18, 12], [9, 18, 12]],
        );
    }
}

/// **A pocket cornered in the band of the seam that leaves away from it is
/// built from its own corner**, 1.5, 5 and 9 ε off. Whether
/// the corner is the seam's point or one beside it, the section leaves it
/// along one arc, and the pocket is one body.
///
/// *Breaks if* a corner that is not decided at the joint or off it refuses
/// for that alone, or the arc is the one on the seam's other side; or if the
/// joint, which the brick's face places neither in nor out, refuses with no
/// chord running to it.
#[test]
fn a_pocket_cornered_in_the_band_of_the_seam_builds_from_its_corner() {
    for off in [1.5, 5.0, 9.0] {
        let d = off * tol().eps();
        off_the_seam(d, (d, 0.17));
    }
}

/// **So does one on the seam's low side**, which is the chart's other end.
#[test]
fn a_pocket_cornered_in_the_band_of_the_seams_low_side_builds_from_its_corner() {
    let d = 5.0 * tol().eps();
    off_the_seam(d, (-0.17, -d));
}

/// Holds the pocket over `y`, whose nearer corner stands `d` off the seam, and
/// past it for `d < 0`. That one's mesh is not read: a boundary point on the
/// seam stands `d` from the corner, and the wall's face does not triangulate
/// (`work/tesslane/a-trim-edge-that-ends-a-few-eps-past-a-walls-crease-does-not-triangulate.md`).
fn off_the_seam(d: f64, y: (f64, f64)) {
    held(
        d > 0.0,
        &format!("a pocket over {y:?}"),
        straight(APART),
        over((0.5, 1.5), y, (0.3, 0.6)),
        // The wall stands `1` from the axis there, to a square of ε.
        in_the_pocket(0.0) - 0.3 * 0.5 * d,
        [[6, 12, 8], [9, 18, 12], [9, 18, 12]],
    );
}

/// **A pocket that runs over the seam to a corner in the band of it builds
/// from its own corner**, 1.5, 5 and 9 ε past it, on either side: its level
/// faces' sections are loops, and the seam is no place on them.
///
/// *Breaks if* the section has ends at the seam, which the corner is then
/// neither at nor off.
#[test]
fn a_pocket_run_over_the_seam_into_the_band_of_it_builds_from_its_corner() {
    for off in [1.5, 5.0, 9.0] {
        let d = off * tol().eps();
        off_the_seam(-d, (-d, 0.17));
        off_the_seam(-d, (-0.17, d));
    }
    panic!("probe");
}

/// The volume the straight wall holds past `x = 0.5`, over `y` from `d` to
/// 0.17 and `z` from a floor that rises by `0.5 y` from 0.3 to a roof at 0.6,
/// summed over thin strips of the wall's section: to `1e-9`.
fn over_a_leaning_floor(d: f64) -> f64 {
    let half_way = |y: f64| 0.5 * strip(y) - 0.5 * y;
    let count = 2000;
    let at = |i: i32| 0.17 * f64::from(i) / f64::from(count);
    let whole: f64 = (0..count)
        .map(|i| {
            let (low, high) = (at(i), at(i + 1));
            (0.3 - 0.25 * (low + high)) * (half_way(high) - half_way(low))
        })
        .sum();
    whole - 0.3 * 0.5 * d
}

/// The brick of [`over_a_leaning_floor`], from `x = 0.5` out past the wall,
/// and its volume.
fn on_a_leaning_floor(d: f64) -> (Body<f64>, f64) {
    let floor = |y: f64| 0.3 + 0.5 * y;
    // Drawn over `y` and `z`, and extruded along `x`.
    let frame = RigidMotion::rotation_then_translation(
        geom_core::UnitVec3::stated(Vec3::new(1.0, 1.0, 1.0).normalize()).unwrap(),
        2.0 * std::f64::consts::FRAC_PI_3,
        Vec3::new(0.5, 0.0, 0.0),
    )
    .unwrap();
    let corners = [(d, floor(d)), (0.17, floor(0.17)), (0.17, 0.6), (d, 0.6)];
    let drawn = corners.map(|(y, z)| (Point2::new(y, z), 0.0)).to_vec();
    let brick = topo::transform_rigid(&sweep::test_support::prism(drawn, 1.0, tol()), &frame);
    let of_brick = 0.3 * (0.17 - d) - 0.25 * (0.17 * 0.17 - d * d);
    (brick.unwrap(), of_brick)
}

/// **A leaning floor cornered in the band of the seam** cuts the wall in two
/// arcs that run on smoothly from one to the other there, and its pocket is
/// built on the one that leaves away.
///
/// *Breaks if* the other arc's germs, which are none here, are asked for the
/// first's.
#[test]
fn a_leaning_pocket_cornered_in_the_band_of_the_seam_builds() {
    let d = 5.0 * tol().eps();
    holds(
        "a leaning pocket",
        straight(APART),
        on_a_leaning_floor(d),
        over_a_leaning_floor(d),
        [[6, 12, 8], [9, 18, 12], [9, 18, 12]],
    );
}

/// **A leaning pocket that runs over the seam to a corner in the band of it
/// refuses**, by the reading of where the corner stands to the joint. The
/// floor's section is two arcs that meet at the seam. Their joint would be a
/// vertex a few ε from the corner's own, on an edge that long, and is no vertex
/// where the two are one point: two bodies, and the band does not say which.
///
/// An edge that passes the seam within the band of it, and does not cross the
/// wall there, never comes to this reading: whether a brick's edge a few ε
/// outside the wall lies on it is asked first, and refuses
/// (`SplineRegionRead::Carrier`, or `SplineCrossingUnsettled` where the edge
/// bounds a face parallel to the wall).
///
/// *Breaks if* the corner is taken for the joint, or its edge for one that
/// ends on the arc past the seam.
#[test]
fn a_leaning_pocket_run_over_the_seam_into_the_band_of_it_refuses() {
    let wall = finished("the wall", straight(APART), tol());
    for off in [1.5, 5.0, 8.0] {
        let (brick, _) = on_a_leaning_floor(-off * tol().eps());
        let brick = finished("the brick", brick, tol());
        for (op, result) in [
            ("meets", topo::intersect(&wall, &brick, tol())),
            ("less", topo::subtract(&wall, &brick, tol())),
            ("and", topo::union(&wall, &brick, tol())),
        ] {
            let refused = format!("{:?}", result.err());
            assert!(
                refused.contains("SiteAtJoint"),
                "the wall {op} the brick {off} ε over: {refused}"
            );
        }
    }
}

/// **The band is one round the joint, and not round the seam.** A leaning
/// floor meets the seam at a height of its own, so its joint stands further
/// off the corner than the seam does, by 1.118 at this slope. Cornered 8.5 ε
/// off the seam the pocket is 9.5 ε from the joint, and builds. Cornered 9 ε
/// off it is 10.06 ε from the joint, decided off it, where the boxes of both
/// arcs still hold it: it refuses, though the section leaves away
/// (`work/sectarms/a-slanted-section-refuses-between-its-joints-band-and-its-arcs-boxes.md`).
///
/// *Breaks if* either pose reads otherwise: the second is what the kernel
/// does today, and one that builds is a gain, to be held in the first's form.
#[test]
fn a_leaning_pocket_is_told_from_the_seam_by_its_distance_from_the_joint() {
    let wall = finished("the wall", straight(APART), tol());
    let cornered = |off: f64| {
        let d = off * tol().eps();
        (d, finished("the brick", on_a_leaning_floor(d).0, tol()))
    };
    let (d, brick) = cornered(8.5);
    let result = topo::intersect(&wall, &brick, tol());
    let Ok(BooleanResult::Body(built)) = result else {
        panic!("the two meet in a body: {result:?}");
    };
    let read = volume_at("8.5 ε off", &built.body, tol(), 1e-5);
    let want = over_a_leaning_floor(d);
    assert!(
        (read.volume - want).abs() <= read.volume_pad + 1e-13 && read.volume_pad < 1e-4,
        "{} to {:e}, not {want}",
        read.volume,
        read.volume_pad
    );
    let (_, brick) = cornered(9.0);
    for (op, result) in [
        ("meets", topo::intersect(&wall, &brick, tol())),
        ("less", topo::subtract(&wall, &brick, tol())),
        ("and", topo::union(&wall, &brick, tol())),
    ] {
        let refused = format!("{:?}", result.err());
        assert!(
            refused.contains("SiteAtJoint"),
            "the wall {op} the brick: {refused}"
        );
    }
}

/// **A notch from the pocket's floor up out of the wall's top** crosses the
/// seam once.
#[test]
fn a_notch_down_from_the_top_across_the_seam_has_its_closed_form() {
    holds(
        "a notch",
        straight(APART),
        over((0.5, 1.5), (-0.13, 0.17), (0.4, 2.0)),
        2.0 * in_the_pocket(0.13),
        [[6, 12, 8], [8, 18, 12], [10, 24, 16]],
    );
}

/// **A level cut goes once round the wall** and leaves its two parts'
/// volumes, with two vertices, where the wall's own edges are cut, and none on
/// the seam.
#[test]
fn a_level_cut_goes_once_round_the_wall() {
    holds(
        "a level cut",
        straight(APART),
        over((-3.0, 3.0), (-3.0, 3.0), (0.4, 2.0)),
        0.6 * barrel_section(),
        [[4, 6, 4], [4, 6, 4], [9, 18, 12]],
    );
}

/// **A tilted cut goes once round the wall** and leaves half of it: a half
/// space through the solid's middle, its face tilted about `x`, where it
/// crosses the seam at a bend, and about `y`, where it crosses it square.
#[test]
fn a_tilted_cut_goes_once_round_the_wall() {
    for (what, axis) in [
        ("about x", geom_core::UnitVec3::exact_x()),
        ("about y", geom_core::UnitVec3::exact_y()),
    ] {
        let motion =
            RigidMotion::rotation_then_translation(axis, 0.3, Vec3::new(0.0, 0.0, 0.5)).unwrap();
        let (half_space, of_it) = over((-1.5, 1.5), (-1.5, 1.5), (0.0, 1.5));
        holds(
            what,
            straight(APART),
            (topo::transform_rigid(&half_space, &motion).unwrap(), of_it),
            0.5 * barrel_section(),
            [[4, 6, 4], [4, 6, 4], [9, 18, 12]],
        );
    }
}

/// **A wall parted on its own seam meets a pocket's brick there**, and the
/// edge between its two faces, which the brick's level faces cross, leaves
/// nothing behind: the pocket's side is one face of the result.
///
/// *Breaks if* a loop's own start, which is the edge's site, is no place on it.
#[test]
fn a_brick_meets_a_wall_parted_on_its_seam() {
    let wall = finished("the wall", straight((0.0, 0.5)), tol());
    let brick = sweep::test_support::brick::<f64>((0.5, 1.5), (-0.13, 0.17), (0.3, 0.6), tol());
    let brick = finished("the brick", brick, tol());
    for (order, a, b) in [
        ("wall first", &wall, &brick),
        ("brick first", &brick, &wall),
    ] {
        let result = topo::intersect(a, b, tol());
        let Ok(BooleanResult::Body(built)) = result else {
            panic!("{order}: the two meet in a body: {result:?}");
        };
        let read = volume_at(order, &built.body, tol(), 1e-5);
        assert!(
            (read.volume - in_the_pocket(0.13)).abs() <= read.volume_pad + 1e-14
                && read.volume_pad < 1e-5,
            "{order}: {} to {:e}",
            read.volume,
            read.volume_pad
        );
        assert_eq!(counts(&built.body), [6, 12, 8], "{order}");
    }
}

/// **A round notch down the wall across its seam**: a rod of radius 0.3
/// parallel to the axis, centred off the seam, whose two section lines run
/// up the wall on either side of it, so the seam is cut from both rims. What
/// it takes is the disc's part inside the wall's section, integrated apart
/// from the kernel: Green's theorem round its boundary, by Gauss's rule along
/// the section's parabolas and in closed form along the rod's arc.
#[test]
fn a_notch_across_the_seam_leaves_its_volume() {
    let taken = 0.027_614_388_455_888;
    let rod =
        sweep::test_support::cylinder_of_arcs_at(3, 0.3, Point2::new(1.2, 0.03), -1.0, 3.0, tol());
    let (left, pad) = left_by(APART, rod);
    let want = barrel_section() - taken;
    let off = (left - want).abs();
    assert!(
        off <= pad + 1e-14 && pad < 1e-4,
        "{left} is left to {pad:e}, not {want}"
    );
}

/// The half space above `y = d` cut from a wall split at `cut` of a turn on
/// either side of its seam leaves the section's closed form below it.
fn cut_clear_of_the_seam(cut: f64, d: f64) {
    let (left, pad) = left_by((cut, 1.0 - cut), above(d));
    let want = 0.5 * barrel_section() + strip(d);
    let off = (left - want).abs();
    assert!(
        off <= pad + 1e-14 && pad < 1e-4,
        "{cut}: {left} is left to {pad:e}, not {want}"
    );
}

/// **A wall split evenly about its seam is described there**: its face
/// across the seam has rims whose middles are on the seam to the last bit,
/// which is where each is read against the plane it ends on, and the half
/// space above `y = 0.85` leaves those rims whole.
///
/// *Breaks if* a tangent-continuous seam reads no normal
/// (`EdgeUndescribed { failure: Crease }`).
#[test]
fn a_wall_split_evenly_about_its_seam_is_cut_clear_of_it() {
    cut_clear_of_the_seam(0.15, 0.85);
}

/// The same with a narrow face across the seam, a tenth of a turn wide. The
/// other face's rims are nine tenths of a turn, whose images do not certify
/// at ε 1.37e-12, so the wall itself is not built there
/// (`work/pcert/a-correct-stated-image-far-from-the-origin-reads-in-band-at-a-fine-band.md`).
#[test]
fn a_narrow_face_about_the_seam_is_cut_clear_of_it() {
    if tol().eps() < 5e-12 {
        test_utils::vacuity::stood_down(
            "a_narrow_face_about_the_seam_is_cut_clear_of_it",
            "a cut of a wall whose rims do not certify at this ε",
        );
        return;
    }
    cut_clear_of_the_seam(0.05, 0.59);
}
