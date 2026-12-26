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
//! - **A closed rim in a face with a hole keeps its ring, recorded.**
//!   The parting leaves the rim's two circles bounding one face, a
//!   zero-area ring of two coincident circles leaving their vertex along
//!   one circle: a coincidence, which tier 3 hands to the gate, and the
//!   parting's edge–edge record of the two circles backs it there.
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
/// volume alone reads the same where the rim stays one edge. The keel is turned about `z`, its axis in the seam's plane; and
/// then 0.3 about `y`, its axis off that plane, its spin about its own axis
/// the one of the two that put the vertex on the plane `z = 0`. *Breaks if*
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

/// **A closed rim in a face with a hole keeps its zero-area ring,
/// recorded**: the block bored by a pin of radius 0.2 through its top
/// face, outside the rim's disc or at its centre, less the ring. The
/// parting does not divide a face with rings
/// (`work/heldrecords/a-closed-rider-in-a-face-with-rings-keeps-its-zero-area-ring.md`),
/// so the rim's two circles bound the one face, a zero-area ring of it,
/// a coincidence at their vertex. The difference builds, passes tier 3
/// and holds one edge–edge record, the circles'; it holds the bored
/// block's volume less the ring's, which the pin does not meet. *Breaks
/// if* tier 3 refuses the coincidence, or the gate passes it unrecorded.
#[test]
fn a_closed_rim_in_a_holed_plane_face_keeps_its_ring_recorded() {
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
    for (what, x) in [("outside the disc", 1.6), ("inside the disc", 0.0)] {
        let pin = revolved(
            "the pin",
            &[(0.0, -1.0), (0.2, -1.0), (0.2, 2.0), (0.0, 2.0)],
            Revolution::Full,
        );
        let pin = topo::transform_rigid(
            &pin,
            &geom_core::test_support::rigid(&Affine3::translation(Vec3::new(x, 0.0, 0.0)), tol()),
        )
        .unwrap();
        let holed = match subtract(&block, &finished("the pin", pin, tol()), tol()) {
            Ok(BooleanResult::Body(b)) => finished("the bored block", b.body, tol()),
            other => panic!("the block bored {what}: {:?}", other.map(drop)),
        };
        let what = format!("the block bored {what}, less the ring");
        let Ok(BooleanResult::Body(cut)) = subtract(&holed, &ring, tol()) else {
            panic!("{what}: builds");
        };
        assert_eq!(
            topo::validate_geometric(&cut.body, tol()),
            Ok(()),
            "{what}: tier 3"
        );
        let pairs = cut
            .contacts()
            .kinds()
            .filter(|k| matches!(k, topo::ContactKind::EdgeEdge(..)))
            .count();
        assert_eq!(
            pairs,
            1,
            "{what}: the circles' one record, {:?}",
            cut.contacts()
        );
        let vol = |b: &AtRestBody<f64>| {
            topo::test_support::pinned_volume("the measured body", b, tol()).volume
        };
        let want = vol(&holed) - vol(&ring);
        let got = vol(&cut.body);
        assert!(
            (got - want).abs() < 1e-9 * want,
            "{what}: volume {got}, the bored block less the ring {want}"
        );
    }
}

/// The puck `ρ ≤ r`, `y ∈ [0, h]` about `y`, extruded from a
/// one-segment circle whose vertex lies on `+x`.
fn puck(r: f64, h: f64) -> AtRestBody<f64> {
    let circle = profile::circle(Point2::new(0.0, 0.0), r, tol()).unwrap();
    let flat = finished(
        "the puck",
        extruded(sketch_at(0.0), vec![circle.into()], h, tol()),
        tol(),
    );
    turned("the puck", &flat, Vec3::unit_x(), -FRAC_PI_2)
}
