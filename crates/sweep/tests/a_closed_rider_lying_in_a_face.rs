//! **A circle lying in a face, closed or on a torus**
//! (`crates/topo/README.md`, tier 3): where both of an edge's faces
//! leave its line into the material of a face of the other operand, the
//! material about the line is two wedges, and the Boolean parts the
//! edge into two coincident arcs, recorded as an edge–edge pair. A
//! closed circle inside a face divides it: the disc inside the circle is
//! a face of its own, bounded by one of the two circles.
//!
//! - **A closed rim in a plane face divides it.** The block
//!   `[−2, 2] × [0, 1] × [−2, 2]` less the full revolve about `y` of the
//!   quadrilateral `(.5, .5), (1, .5), (1, 1), (.6, .6)`: its top vertex
//!   sweeps a closed circle of radius 1 in the block's top face `y = 1`,
//!   and the revolve's two faces at it both leave it into the block's
//!   material. Likewise the slab `[−3, 3] × [−1, 0] × [−3, 3]` less the
//!   full revolve of the triangle `(1, 0), (.5, −.5), (1.5, −.5)`, its
//!   apex sweeping a circle in the slab's top face.
//! - **A rim on a sphere divides its face.** The ball of radius `√2`
//!   about the origin, its seam meridians in the `xz` plane, less the
//!   full revolve about `y` of a triangle whose apex sweeps the circle of
//!   angular radius 0.4 about `y` on the sphere, both its cones going
//!   into the ball: the keel as built, turned 0.3 about `x` and 1 about
//!   `z`, the rim inside the `y > 0` lune, a closed circle there; turned
//!   1.2 about `x`, the rim across the face's seam meridian, two arcs
//!   between the keel's own vertex and the crossing, the face divided.
//!   The same keel turned 1.2 about `x` in the ball revolved about `y`,
//!   whose one sphere face wraps its seam meridian, holds the rim off the
//!   seam. Where a rim's arc ends on a seam meridian the face holds as
//!   its wrap edge (the poled ball's keel turned 1.2, the revolved ball's
//!   turned 0.3), the end joins at the pass of the face's loop on its
//!   side, and the first arc leaves a slit that the later arc's reading
//!   in the face reads through (`topo`'s `region::mark_slits`): two
//!   edge–edge records, the face divided. The revolved ball's keel turned
//!   −1 or −2 about `z` puts the rim's own vertex on that meridian too,
//!   where the rim crosses it a second time: one edge–edge record names
//!   both meetings, and the second divides the rim. So does the keel
//!   turned 0.3 about `y` after that, spun so that the vertex is on the
//!   meridian, where the rim is off-centre from the meridian's plane.
//! - **A rim whose vertex lies on a wrap edge divides its face.** The
//!   tube of radii 1 and 2 about `y` less the full revolve of the
//!   triangle `(1, .5), (1.2, .7), (1.2, .3)`, its apex sweeping a closed
//!   circle in the bore's cylinder; the solid torus of radii 3 and 1
//!   about `y` less the full revolve of a triangle whose apex `(3, 1)`
//!   sweeps the torus's top parallel; and the torus of radii 2 and 1 less
//!   the puck `ρ ≤ 2.5`, `y ∈ [0, √3/2]`, whose top rim is the parallel
//!   at tube angle `π/3`, the puck as built and turned 1 rad. The rim's
//!   vertex lies on the face's wrap edge, which the face's loop passes
//!   twice: the rim runs once round the face from one pass to the other,
//!   its start joined at the one and its end parted off at the other, and
//!   the face divides. The bore and the top parallel build at their
//!   Pappus volumes; the puck parts the torus into pieces touching along
//!   the rim, whose curved faces the census does not read (`PartsTouch`).
//!   A quarter turn of the top-parallel keel, an open arc from the wrap
//!   edge, leaves a slit in the torus face, which is not measured
//!   (`CurvedFace`).
//! - **A closed rim divides a face that has rings**, and each ring goes to
//!   the piece that holds it: a hole of the operand's, or the slit or the
//!   circle that an edge parted before it left.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, SQRT_2};

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{ball_poled_z, brick, extruded, finished, revolved_about_y, sketch_at};
use topo::{AtRestBody, BooleanError, BooleanResult, EdgeInFaceGap, subtract};

fn tol() -> Tol {
    Tol::witness()
}

fn revolved(what: &str, pts: &[(f64, f64)], rev: Revolution<f64>) -> AtRestBody<f64> {
    let verts = pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect();
    finished(what, revolved_about_y(verts, rev, tol()), tol())
}

/// `body` turned `angle` about `axis` through the origin.
fn turned(what: &str, body: &AtRestBody<f64>, axis: Vec3<f64>, angle: f64) -> AtRestBody<f64> {
    let m = Affine3::rotation_about_axis(Point3::origin(), axis, angle);
    let moved = topo::transform_rigid(body, &geom_core::test_support::rigid(&m, tol())).unwrap();
    finished(what, moved, tol())
}

/// `a ∖ b` refuses `EdgeInFace` with `gap`.
fn refuses(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>, gap: &EdgeInFaceGap) {
    match subtract(a, b, tol()) {
        Err(BooleanError::EdgeInFace { gap: got, .. }) if got == *gap => {}
        other => panic!(
            "{what}: {:?}, not the rider's `{gap:?}` refusal",
            other.map(drop)
        ),
    }
}

/// `a ∖ b` builds one body at `volume` that passes tiers 1, 3 and 3′ on
/// its records, among them `pairs` edge–edge records of the rim's
/// coincident arcs, the two of each pair bounding two faces of the
/// surface they lie on: the face the rim divides. *Breaks if* the
/// parting ships them unrecorded (3′ refuses an `EdgeEdgeOverlap`), or
/// as a zero-area ring of one face.
/// Its counts of faces, edges and vertices.
fn divides(
    what: &str,
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
    volume: f64,
    pairs: usize,
) -> [usize; 3] {
    holds(what, subtract(a, b, tol()), volume, pairs)
}

/// `r` is one body at `volume` that passes tiers 1, 3 and 3′ on its
/// records, among them `pairs` edge–edge records, the two edges of each
/// bounding two faces of their surface. Its counts of faces, edges and
/// vertices.
fn holds(
    what: &str,
    r: Result<BooleanResult<f64>, BooleanError>,
    volume: f64,
    pairs: usize,
) -> [usize; 3] {
    let r = match r {
        Ok(BooleanResult::Body(r)) => r,
        other => panic!("{what}: {:?}, not a body", other.map(drop)),
    };
    let body = &r.body;
    assert_eq!(topo::validate(body), Ok(()), "{what}: tier 1");
    assert_eq!(
        topo::validate_geometric(body, tol()),
        Ok(()),
        "{what}: tier 3"
    );
    assert_eq!(
        topo::validate_pseudomanifold(body, r.contacts(), tol()),
        Ok(()),
        "{what}: tier 3′ on {:?}",
        r.contacts()
    );
    assert_eq!(body.solids().count(), 1, "{what}: one solid");
    let faces = |e| {
        let d = body.get_edge(e).unwrap();
        [d.he_plus, d.he_minus].map(|he| body.face_of_half_edge(he).unwrap())
    };
    let surface = |f| body.get_face(f).unwrap().surface;
    let recorded: Vec<_> = r.contacts().edge_edge().collect();
    assert_eq!(
        recorded.len(),
        pairs,
        "{what}: the rim's arcs are {pairs} edge–edge records: {:?}",
        r.contacts()
    );
    for (x, y) in recorded {
        let floor = |e| {
            faces(e)
                .into_iter()
                .find(|&f| {
                    faces(if e == x { y } else { x })
                        .map(surface)
                        .contains(&surface(f))
                })
                .unwrap_or_else(|| panic!("{what}: {x:?} and {y:?} bound no faces of one surface"))
        };
        assert_ne!(
            floor(x),
            floor(y),
            "{what}: {x:?} and {y:?} bound two faces of their surface"
        );
    }
    let got =
        topo::test_support::pinned_volume(what, &finished(what, body.clone(), tol()), tol()).volume;
    assert!(
        (got - volume).abs() < 1e-9 * volume,
        "{what}: volume {got}, closed form {volume}"
    );
    [
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
    ]
}

/// **The closed rim in the block's top face divides it**, the block less
/// the ring's Pappus volume `2π · 5/48`, and the slab less the groove's
/// `2π · 1/4`.
#[test]
fn a_closed_rim_in_a_plane_face_divides_it() {
    let block = finished(
        "the block",
        brick::<f64>((-2.0, 2.0), (0.0, 1.0), (-2.0, 2.0), tol()),
        tol(),
    );
    let ring = revolved(
        "the ring",
        &[(0.5, 0.5), (1.0, 0.5), (1.0, 1.0), (0.6, 0.6)],
        Revolution::Full,
    );
    divides(
        "the block less the ring",
        &block,
        &ring,
        16.0 - 2.0 * PI * 5.0 / 48.0,
        1,
    );
    let slab = finished(
        "the slab",
        brick::<f64>((-3.0, 3.0), (-1.0, 0.0), (-3.0, 3.0), tol()),
        tol(),
    );
    let groove = revolved(
        "the groove",
        &[(1.0, 0.0), (0.5, -0.5), (1.5, -0.5)],
        Revolution::Full,
    );
    divides(
        "the slab less the groove",
        &slab,
        &groove,
        36.0 - PI / 2.0,
        1,
    );
}

/// The keel about `y` whose apex sweeps the circle of angular radius 0.4
/// on the sphere of radius `√2`, and the volume of the ball less it, by
/// Pappus.
fn keel_in_the_ball() -> (AtRestBody<f64>, f64) {
    let apex = (SQRT_2 * 0.4f64.sin(), SQRT_2 * 0.4f64.cos());
    let (b, c) = ((0.45, 1.15), (0.7, 1.05));
    let area = ((b.0 - apex.0) * (c.1 - apex.1) - (c.0 - apex.0) * (b.1 - apex.1)).abs() / 2.0;
    (
        revolved("the keel", &[apex, b, c], Revolution::Full),
        4.0 / 3.0 * PI * SQRT_2.powi(3) - area * 2.0 * PI * (apex.0 + b.0 + c.0) / 3.0,
    )
}

/// The ball of radius `√2` revolved about `y`: one sphere face, which
/// wraps its seam meridian in the plane `z = 0`.
fn spun_ball() -> AtRestBody<f64> {
    let ball = vec![
        (Point2::new(0.0, -SQRT_2), 1.0),
        (Point2::new(0.0, SQRT_2), 0.0),
    ];
    let ball = revolved_about_y(ball, Revolution::Full, tol());
    finished("the spun ball", ball, tol())
}

/// **A rim on the sphere divides the faces it lies in** (module docs),
/// the ball less the keel's Pappus volume.
#[test]
fn a_rim_on_a_sphere_divides_its_face() {
    let (keel, volume) = keel_in_the_ball();
    let poled = finished("the ball", ball_poled_z(SQRT_2, Vec3::zero(), tol()), tol());
    let spun = spun_ball();
    // Two records where the rim crosses the face's wrap edge: its own
    // vertex and the crossing cut it into two arcs.
    for (what, ball, axis, angle, pairs) in [
        ("the ball", &poled, Vec3::unit_x(), 0.0, 1),
        (
            "the ball, the keel turned 0.3 about x",
            &poled,
            Vec3::unit_x(),
            0.3,
            1,
        ),
        (
            "the ball, the keel turned 1 about z",
            &poled,
            Vec3::unit_z(),
            1.0,
            1,
        ),
        (
            "the ball, the keel turned 1.2 about x",
            &poled,
            Vec3::unit_x(),
            1.2,
            2,
        ),
        (
            "the spun ball, the keel turned 1.2 about x",
            &spun,
            Vec3::unit_x(),
            1.2,
            1,
        ),
        (
            "the spun ball, the keel turned 0.3 about x",
            &spun,
            Vec3::unit_x(),
            0.3,
            2,
        ),
    ] {
        let keel = turned("the keel", &keel, axis, angle);
        divides(what, ball, &keel, volume, pairs);
    }
}

/// **A rim whose own vertex rests on the seam it crosses again divides the
/// ball's face** (module docs) into the five faces that a rim whose vertex
/// is clear of the seam leaves; that rim is cut into three arcs, not two,
/// so it holds two more edges and vertices. The
/// volume alone reads the same where the rim stays one edge. The keel is
/// turned about `z`, its axis in the seam's plane; and then 0.3 about `y`,
/// its axis off that plane, spun about its own axis by each of the two
/// angles that put the vertex on the plane `z = 0`. *Breaks if*
/// the record's meeting at the rim's own vertex hides its other one.
#[test]
fn a_rim_whose_vertex_rests_on_the_seam_it_crosses_again_divides_its_face() {
    let (keel, volume) = keel_in_the_ball();
    let spun = spun_ball();
    let cells = |what: &str, keel: &AtRestBody<f64>, pairs: usize| {
        divides(what, &spun, keel, volume, pairs)
    };
    let posed = |spin: f64, about_z: f64, about_y: f64| {
        let keel = turned("the keel", &keel, Vec3::unit_y(), spin);
        let keel = turned("the keel", &keel, Vec3::unit_z(), about_z);
        turned("the keel", &keel, Vec3::unit_y(), about_y)
    };
    assert_eq!(
        cells("the vertex clear", &posed(0.6, -1.0, 0.0), 3),
        [5, 13, 10]
    );
    for about_z in [-1.0, -2.0] {
        let what = format!("the keel turned {about_z} about z");
        assert_eq!(
            cells(&what, &posed(0.0, about_z, 0.0), 2),
            [5, 11, 8],
            "{what}"
        );
    }
    // The vertex's height off the seam's plane as the keel spins by `s`:
    // `a cos s + b sin s + c`, negated.
    let (about_z, about_y) = (-1.0f64, 0.3f64);
    let (a, b, c) = (
        about_y.sin() * 0.4f64.sin() * about_z.cos(),
        about_y.cos() * 0.4f64.sin(),
        -about_y.sin() * 0.4f64.cos() * about_z.sin(),
    );
    let (mid, half) = (b.atan2(a), (-c / a.hypot(b)).acos());
    for spin in [mid + half, mid - half] {
        let what = format!("the keel spun {spin}, turned -1 about z and 0.3 about y");
        assert_eq!(
            cells(&what, &posed(spin, about_z, about_y), 2),
            [5, 11, 8],
            "{what}"
        );
    }
}

/// **A closed rim on a sphere divides a face that has a hole**: the ball bored
/// through its centre, inside the rim and beside it, less the keel. Each builds at the ball less
/// what the bore and the keel take of it, clear of each other.
///
/// *Breaks if* a face with a ring is left whole by the rim: `CurvedFace`.
#[test]
fn a_rim_on_a_sphere_divides_a_face_with_a_hole() {
    let (keel, less) = keel_in_the_ball();
    let whole = 4.0 / 3.0 * PI * SQRT_2.powi(3);
    let volume = less - whole + 4.0 / 3.0 * PI * (2.0_f64 - 0.01).powf(1.5);
    let ball = finished("the ball", ball_poled_z(SQRT_2, Vec3::zero(), tol()), tol());
    let bore = revolved(
        "the bore",
        &[(0.0, -2.0), (0.1, -2.0), (0.1, 2.0), (0.0, 2.0)],
        Revolution::Full,
    );
    for (what, tilt, about) in [("inside the rim", 0.05, 0.3), ("beside it", 1.1, 0.7)] {
        let bore = turned("the bore", &bore, Vec3::unit_z(), -tilt);
        let bore = turned("the bore", &bore, Vec3::unit_y(), about);
        let bored = match subtract(&ball, &bore, tol()) {
            Ok(BooleanResult::Body(cut)) => cut.body,
            other => panic!("bored {what}: {:?}", other.map(drop)),
        };
        divides(&format!("the ball bored {what}"), &bored, &keel, volume, 1);
    }
}

/// **A rim whose vertex lies on a wrap edge divides its face** (module
/// docs): the bore and the torus's top parallel build, each the solid
/// less the keel's Pappus volume with the rim's two arcs recorded; the
/// torus less the puck, as built and turned, parts into pieces
/// (`PartsTouch`); a quarter turn of the top-parallel keel leaves a slit
/// (`CurvedFace`).
#[test]
fn a_rim_whose_vertex_lies_on_a_wrap_edge_divides_its_face() {
    let tube = revolved(
        "the tube",
        &[(1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0)],
        Revolution::Full,
    );
    let keel = revolved(
        "the keel",
        &[(1.0, 0.5), (1.2, 0.7), (1.2, 0.3)],
        Revolution::Full,
    );
    // The keel's area and its centroid's distance from the axis.
    let pappus = |area: f64, x: f64| 2.0 * PI * x * area;
    divides(
        "the tube less the keel",
        &tube,
        &keel,
        3.0 * PI - pappus(0.04, 3.4 / 3.0),
        1,
    );
    let torus = finished(
        "the torus",
        revolved_about_y(
            vec![(Point2::new(2.0, 0.0), 1.0), (Point2::new(4.0, 0.0), 1.0)],
            Revolution::Full,
            tol(),
        ),
        tol(),
    );
    let keel = [(3.0, 1.0), (2.8, 0.6), (3.2, 0.6)];
    divides(
        "the torus less the full turn",
        &torus,
        &revolved("the full turn", &keel, Revolution::Full),
        6.0 * PI * PI - pappus(0.08, 3.0),
        1,
    );
    refuses(
        "the torus less the quarter turn",
        &torus,
        &revolved("the quarter turn", &keel, Revolution::Partial(FRAC_PI_2)),
        &EdgeInFaceGap::CurvedFace,
    );
    let small = finished(
        "the small torus",
        revolved_about_y(
            vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(3.0, 0.0), 1.0)],
            Revolution::Full,
            tol(),
        ),
        tol(),
    );
    let puck = puck(2.5, 3f64.sqrt() / 2.0);
    for turn in [0.0, 1.0] {
        let puck = turned("the puck", &puck, Vec3::unit_y(), turn);
        refuses(
            &format!("the torus less the puck, turned {turn}"),
            &small,
            &puck,
            &EdgeInFaceGap::PartsTouch,
        );
    }
}

/// **A small closed rim divides its plane face at every scale clear of
/// the tolerance**: the block's ring and the slab's groove scaled by `s`
/// about the revolve's axis, each profile in both windings. The side the
/// disc lies on is read as a length, the way to the rim's centre, so it
/// stays clear of the band down to rims a few hundred ε across.
#[test]
fn a_small_closed_rim_in_a_plane_face_divides_it() {
    let block = finished(
        "the block",
        brick::<f64>((-2.0, 2.0), (0.0, 1.0), (-2.0, 2.0), tol()),
        tol(),
    );
    let slab = finished(
        "the slab",
        brick::<f64>((-3.0, 3.0), (-1.0, 0.0), (-3.0, 3.0), tol()),
        tol(),
    );
    for s in [1e-1, 3e-3, 1e-3, 5e-4] {
        let ring = [
            (0.5 * s, 1.0 - 0.5 * s),
            (s, 1.0 - 0.5 * s),
            (s, 1.0),
            (0.6 * s, 1.0 - 0.4 * s),
        ];
        let groove = [(s, 0.0), (0.5 * s, -0.5 * s), (1.5 * s, -0.5 * s)];
        for reversed in [false, true] {
            let wound = |pts: &[(f64, f64)]| {
                let mut pts = pts.to_vec();
                if reversed {
                    pts.reverse();
                }
                revolved("the keel", &pts, Revolution::Full)
            };
            divides(
                &format!("the block less the ring at s = {s:e}, reversed {reversed}"),
                &block,
                &wound(&ring),
                16.0 - 2.0 * PI * 5.0 / 48.0 * s.powi(3),
                1,
            );
            divides(
                &format!("the slab less the groove at s = {s:e}, reversed {reversed}"),
                &slab,
                &wound(&groove),
                36.0 - PI / 2.0 * s.powi(3),
                1,
            );
        }
    }
}

/// **A small closed rim on the sphere divides its face at every scale
/// clear of the tolerance**, as one in a plane face does: the ball less
/// a keel whose rim has radius `ρ`, the keel scaled with it. The result
/// gate's sphere lane reads the disc's area as its mean width, about
/// `ρ`, so it stays clear of the band down to rims a few hundred ε
/// across. *Breaks if* a hole's area is read as its solid angle levered
/// by the radius, `π ρ² / R`: at an ε of `1e-6` the last two rims then
/// refuse `VolumeUncomputable`.
#[test]
fn a_small_closed_rim_on_a_sphere_divides_its_face() {
    let ball = finished("the ball", ball_poled_z(SQRT_2, Vec3::zero(), tol()), tol());
    for rho in [0.55, 1e-1, 3e-2, 1e-2, 3e-3, 1e-3, 5e-4] {
        let k = rho / 0.55;
        let polar = (rho / SQRT_2).asin();
        let apex = (SQRT_2 * polar.sin(), SQRT_2 * polar.cos());
        let b = (apex.0 - 0.1 * k, apex.1 - 0.15 * k);
        let c = (apex.0 + 0.15 * k, apex.1 - 0.25 * k);
        let keel = revolved("the keel", &[apex, b, c], Revolution::Full);
        let area = ((b.0 - apex.0) * (c.1 - apex.1) - (c.0 - apex.0) * (b.1 - apex.1)).abs() / 2.0;
        let volume = 4.0 / 3.0 * PI * SQRT_2.powi(3) - area * 2.0 * PI * (apex.0 + b.0 + c.0) / 3.0;
        let what = format!("the ball less the keel at ρ = {rho:e}");
        let r = subtract(&ball, &keel, tol());
        holds(&what, r, volume, 1);
    }
}

/// The block `[−2, 2] × [0, 1] × [−2, 2]`.
fn block() -> AtRestBody<f64> {
    let block = brick::<f64>((-2.0, 2.0), (0.0, 1.0), (-2.0, 2.0), tol());
    finished("the block", block, tol())
}

/// The pieces of the face of `body` on the block's top, `y = 1`: how many
/// rings each has, in order.
fn tops(body: &AtRestBody<f64>) -> Vec<usize> {
    let on_top = |v| {
        let point = body.get_vertex(v).unwrap().point;
        (body.get_point(point).unwrap().y - 1.0).abs() < 1e-9
    };
    let mut rings: Vec<_> = body
        .faces()
        .filter(|(_, f)| body.loop_vertices(f.outer).unwrap().into_iter().all(on_top))
        .map(|(_, f)| f.rings.len())
        .collect();
    rings.sort_unstable();
    rings
}

/// **A closed rim divides a face with holes, and each hole goes to its
/// piece**: the block bored through its top outside the rim's disc, inside
/// it, and both, less the ring. The top is two faces, the disc and what is
/// round it, whose own ring is the rim's other circle. The body is one solid
/// at the bored block's volume less the ring's, holds the circles' one
/// edge–edge record, and is cut again.
///
/// *Breaks if* the rim leaves the face whole, its two circles a zero-area ring
/// of it, or a hole stays on the piece that keeps the face's key.
#[test]
fn a_closed_rim_divides_a_face_with_holes_and_each_goes_to_its_piece() {
    let ring = revolved(
        "the ring",
        &[(0.5, 0.5), (1.0, 0.5), (1.0, 1.0), (0.6, 0.6)],
        Revolution::Full,
    );
    let pin = |x: f64| {
        let square = [
            (x - 0.2, -0.2),
            (x + 0.2, -0.2),
            (x + 0.2, 0.2),
            (x - 0.2, 0.2),
        ];
        along_y(&square, (-1.0, 2.0))
    };
    let less = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| match subtract(a, b, tol()) {
        Ok(BooleanResult::Body(b)) => b,
        other => panic!("{:?}", other.map(drop)),
    };
    for (what, holes, want) in [
        ("outside the disc", &[1.6][..], [0, 2]),
        ("inside the disc", &[0.0], [1, 1]),
        ("both", &[1.6, 0.0], [1, 2]),
    ] {
        let bored = holes.iter().fold(block(), |b, &x| less(&b, &pin(x)).body);
        let volume = 16.0 - 0.16 * holes.len() as f64 - 2.0 * PI * 5.0 / 48.0;
        let what = format!("the block bored {what}, less the ring");
        divides(&what, &bored, &ring, volume, 1);
        let cut = less(&bored, &ring);
        assert_eq!(
            tops(&cut.body),
            want,
            "{what}: the rings of the top's pieces"
        );
        let corner = brick::<f64>((1.0, 3.0), (-1.0, 2.0), (1.0, 3.0), tol());
        let again = less(&cut.body, &finished("a corner", corner, tol()));
        holds(&what, Ok(BooleanResult::Body(again)), volume - 1.0, 1);
    }
}

/// **A line from a hole to itself refuses `Pocket`**: the block bored through
/// its top by a U, less a groove whose tip lies in the top and crosses the U's
/// mouth from arm to arm. The line would part the mouth off the face and divide
/// the hole's ring, not the outline, and which of the hole's two loops then
/// stays on the face is not read (`topo`'s `slit::part`).
#[test]
fn a_line_from_a_hole_to_itself_refuses_pocket() {
    let u = [
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, 1.0),
        (0.6, 1.0),
        (0.6, -0.6),
        (-0.6, -0.6),
        (-0.6, 1.0),
        (-1.0, 1.0),
    ];
    let bored = match subtract(&block(), &along_y(&u, (-1.0, 2.0)), tol()) {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{:?}", other.map(drop)),
    };
    let groove = prism(
        Point3::new(-0.8, 0.0, 0.0),
        [Vec3::unit_y(), Vec3::unit_z()],
        [(1.0, 0.5), (0.5, 0.3), (0.5, 0.7)].into_iter(),
        1.6,
    );
    refuses(
        "the block bored by a U, less a groove across its mouth",
        &bored,
        &groove,
        &EdgeInFaceGap::Pocket,
    );
}

/// The prism along `y` over `outline` of `(x, z)`, from `y.0` to `y.1`.
fn along_y(outline: &[(f64, f64)], y: (f64, f64)) -> AtRestBody<f64> {
    let start = Point3::new(0.0, y.0, 0.0);
    prism(
        start,
        [Vec3::unit_z(), Vec3::unit_x()],
        outline.iter().map(|&(x, z)| (z, x)),
        y.1 - y.0,
    )
}

/// The prism over `outline` in the plane through `start` along `axes`, `height`
/// along their cross product.
fn prism(
    start: Point3<f64>,
    axes: [Vec3<f64>; 2],
    outline: impl Iterator<Item = (f64, f64)>,
    height: f64,
) -> AtRestBody<f64> {
    let plane = sweep::test_support::sketch_from_axes(start, axes[0], axes[1], tol());
    let mut outline: Vec<_> = outline.map(|(u, v)| (Point2::new(u, v), 0.0)).collect();
    let area: f64 = (0..outline.len())
        .map(|i| {
            let (a, b) = (outline[i].0, outline[(i + 1) % outline.len()].0);
            a.x * b.y - b.x * a.y
        })
        .sum();
    if area < 0.0 {
        outline.reverse();
    }
    let outline = profile::test_support::bulge_loop(outline);
    finished(
        "a prism",
        extruded(plane, vec![outline], height, tol()),
        tol(),
    )
}

/// Two bodies apart from each other as one.
fn both(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    let mut all = topo::Body::clone(a);
    topo::graft_disjoint_all_keyed(&mut all, b).unwrap();
    topo::finish_assembled(topo::Assembled::of_solids(all), tol())
        .unwrap()
        .body
}

/// **The block less two tools whose tops lie in its top face, one of them a
/// closed rim, is divided where the rim is parted second**: a V-ring from below,
/// whose apex sweeps a circle in the top, with a straight V-groove inside the
/// circle, with one from side to side beside it, and with a second such ring
/// about the same centre; and with the groove inside it in a block bored
/// outside the circle. The first edge
/// parted leaves a ring in the top face, a slit or a circle, and the closed rim
/// divides the face all the same: the pieces the rings cut the block into are
/// solids of their own, each with its own top, in every turn of the join's list.
///
/// *Breaks if* a closed rim leaves a face with rings whole: the block and the
/// disc inside the rim are then one solid that touches itself along the rim. Or
/// if a record of the second edge still names the half that kept the face's key:
/// `RingInsideRing` for the groove inside, `EdgeInFace` for the second ring.
#[test]
fn a_closed_rim_parted_second_divides_its_face() {
    let v_ring = |r: f64| {
        let triangle = [(r, 1.0), (r - 0.15, -0.5), (r + 0.15, -0.5)];
        revolved("a V-ring", &triangle, Revolution::Full)
    };
    let groove = |(x0, x1): (f64, f64), z: f64, half: f64| {
        prism(
            Point3::new(x0, 0.0, 0.0),
            [Vec3::unit_y(), Vec3::unit_z()],
            [(1.0, z), (-0.5, z + half), (-0.5, z - half)].into_iter(),
            x1 - x0,
        )
    };
    // Each V is 0.2 wide at the block's bottom, one below its apex, and the
    // grooves two thirds of what they are at the tool's.
    let less_ring = |r: f64| 2.0 * PI * r * 0.1;
    let square = [(-1.8, -1.8), (-1.4, -1.8), (-1.4, -1.4), (-1.8, -1.4)];
    let bored = match subtract(&block(), &along_y(&square, (-1.0, 2.0)), tol()) {
        Ok(BooleanResult::Body(cut)) => cut.body,
        other => panic!("the bored block: {:?}", other.map(drop)),
    };
    let cases = [
        (
            "a ring and a groove inside it",
            block(),
            both(&v_ring(1.2), &groove((-0.5, 0.5), 0.0, 0.1)),
            16.0 - less_ring(1.2) - 1.0 / 15.0,
            (2, 14),
        ),
        (
            "a ring and a groove inside it, a hole outside",
            bored,
            both(&v_ring(1.2), &groove((-0.2, 0.2), 0.6, 0.1)),
            16.0 - 0.16 - less_ring(1.2) - 2.0 / 75.0,
            (2, 18),
        ),
        (
            "a ring and a groove beside it",
            block(),
            both(&v_ring(0.5), &groove((-3.0, 3.0), -1.5, 0.2)),
            16.0 - less_ring(0.5) - 8.0 / 15.0,
            (3, 16),
        ),
        (
            "two rings",
            block(),
            both(&v_ring(0.5), &v_ring(1.2)),
            16.0 - less_ring(0.5) - less_ring(1.2),
            (3, 14),
        ),
    ];
    for (what, target, tool, volume, cells) in cases {
        let sites = topo::test_support::boolean_segment_sites(
            topo::BooleanOp::Subtract,
            &target,
            &tool,
            tol(),
        );
        let count = sites.unwrap().unwrap().1.len();
        assert!(count > 1, "{what}: nothing to turn");
        for by in 0..count {
            topo::join_segments_in_order(Some((0..count).map(|i| (i + by) % count).collect()));
            let cut = subtract(&target, &tool, tol());
            topo::join_segments_in_order(None);
            let cut = match cut {
                Ok(BooleanResult::Body(cut)) => cut,
                other => panic!("{what} turned by {by}: {:?}", other.map(drop)),
            };
            let body = &cut.body;
            assert_eq!(
                topo::validate_geometric(body, tol()),
                Ok(()),
                "{what} by {by}"
            );
            assert_eq!(
                (body.solids().count(), body.faces().count()),
                cells,
                "{what} turned by {by}: its solids and faces"
            );
            assert_eq!(
                cut.contacts().edge_edge().count(),
                2,
                "{what} turned by {by}"
            );
            let got = topo::test_support::pinned_volume(what, body, tol()).volume;
            assert!(
                (got - volume).abs() < 1e-9 * volume,
                "{what} by {by}: {got}"
            );
        }
    }
}

/// **A line divides a face with a hole, and the hole goes to its piece**: a
/// block with a V-groove from below, bored beside the groove on either side and
/// on both, trimmed to the height of the groove's apex. The new top is two
/// halves that touch along the apex, and each hole is a ring of its own half, in
/// every turn of the join's list.
///
/// *Breaks if* the hole stays on the half that keeps the face's key:
/// `RingOutsideOuter`.
#[test]
fn a_line_divides_a_face_with_holes_and_each_goes_to_its_piece() {
    let bar = |outline: &[(f64, f64)], (x0, x1): (f64, f64)| {
        prism(
            Point3::new(x0, 0.0, 0.0),
            [Vec3::unit_y(), Vec3::unit_z()],
            outline.iter().copied(),
            x1 - x0,
        )
    };
    let grooved = [
        (0.0, 0.0),
        (1.5, 0.0),
        (2.0, 1.0),
        (2.5, 0.0),
        (4.0, 0.0),
        (4.0, 1.5),
        (0.0, 1.5),
    ];
    let square = |y: f64| [(y, -1.0), (y + 0.5, -1.0), (y + 0.5, 3.0), (y, 3.0)];
    let above = bar(
        &[(-1.0, 1.0), (5.0, 1.0), (5.0, 3.0), (-1.0, 3.0)],
        (-1.0, 3.0),
    );
    for (what, holes, want) in [
        ("below the groove", &[0.5][..], [0, 1]),
        ("above it", &[3.0], [0, 1]),
        ("on each side", &[0.5, 3.0], [1, 1]),
    ] {
        let bored = holes.iter().fold(bar(&grooved, (0.0, 2.0)), |b, &y| {
            match subtract(&b, &bar(&square(y), (0.5, 1.0)), tol()) {
                Ok(BooleanResult::Body(cut)) => cut.body,
                other => panic!("{what}: {:?}", other.map(drop)),
            }
        });
        let sites = topo::test_support::boolean_segment_sites(
            topo::BooleanOp::Subtract,
            &bored,
            &above,
            tol(),
        );
        let count = sites.unwrap().unwrap().1.len();
        assert!(count > 1, "{what}: nothing to turn");
        for by in 0..count {
            topo::join_segments_in_order(Some((0..count).map(|i| (i + by) % count).collect()));
            let cut = subtract(&bored, &above, tol());
            topo::join_segments_in_order(None);
            let Ok(BooleanResult::Body(cut)) = cut else {
                panic!("{what} turned by {by}: {:?}", cut.map(drop));
            };
            let body = &cut.body;
            assert_eq!(
                topo::validate_geometric(body, tol()),
                Ok(()),
                "{what} by {by}"
            );
            assert_eq!(
                topo::validate_pseudomanifold(body, cut.contacts(), tol()),
                Ok(()),
                "{what} by {by}"
            );
            assert_eq!(body.solids().count(), 2, "{what} by {by}: its solids");
            let on_top = |v| {
                let point = body.get_vertex(v).unwrap().point;
                (body.get_point(point).unwrap().z - 1.0).abs() < 1e-9
            };
            let mut rings: Vec<_> = body
                .faces()
                .filter(|(_, f)| body.loop_vertices(f.outer).unwrap().into_iter().all(on_top))
                .map(|(_, f)| f.rings.len())
                .collect();
            rings.sort_unstable();
            assert_eq!(rings, want, "{what} by {by}: the rings of the top's halves");
            let volume = 7.0 - 0.25 * holes.len() as f64;
            let got = topo::test_support::pinned_volume(what, body, tol()).volume;
            assert!(
                (got - volume).abs() < 1e-9 * volume,
                "{what} by {by}: {got}"
            );
        }
    }
}

fn puck(r: f64, h: f64) -> AtRestBody<f64> {
    let circle = profile::circle(Point2::new(0.0, 0.0), r, tol()).unwrap();
    let flat = finished(
        "the puck",
        extruded(sketch_at(0.0), vec![circle.into()], h, tol()),
        tol(),
    );
    turned("the puck", &flat, Vec3::unit_x(), -FRAC_PI_2)
}
