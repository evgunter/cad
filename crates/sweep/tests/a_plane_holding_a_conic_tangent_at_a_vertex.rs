//! Planes through a cylinder's cap vertex that hold a cap edge's
//! tangent there, so the edge departs in the plane and its side is read
//! by how it bends (`geom_brep::conic_bend_side`). Each side the split
//! gives is held to `point_in_solid` over a grid of the operand, for
//! both orientations of the plane's normal.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Bracket, Verdict};
use geom_core::{Affine3, Band, Mat3, Point2, Point3, Sign, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::splitting::{SplitPart, split, vertex_sides};
use topo::{AtRestBody, SolidContainment, point_in_solid};

const R: f64 = 0.5;
const DEPTH: f64 = 6.0;
/// The oblique cut's tilt off the axis: `cos θ = 1/5`, so the cap
/// ellipse's major semi-axis is five times its minor.
const COS_TILT: f64 = 0.2;

/// A cylinder of radius `R` along `+z`, its cap circle cut into arcs
/// at `points` with bulge `bulge` each.
fn cylinder(points: &[Point2<f64>], bulge: f64, tol: Tol) -> AtRestBody<f64> {
    let lp = bulge_loop(points.iter().map(|&p| (p, bulge)).collect());
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol)
        .unwrap();
    let body = extrude(
        &profile,
        Extrusion::straight(DEPTH, ExtrudeSide::Along),
        tol,
    )
    .unwrap()
    .body;
    topo::test_support::finished("the cylinder", body, tol)
}

/// A cylinder whose caps are two half circles.
fn half_arc_cylinder(tol: Tol) -> AtRestBody<f64> {
    cylinder(&[Point2::new(-R, 0.0), Point2::new(R, 0.0)], 1.0, tol)
}

/// The piece below an oblique cut through the cylinder's middle, and
/// its cap ellipse's major end on the `+x` ruling.
fn elliptic_piece(tol: Tol) -> (AtRestBody<f64>, Point3<f64>) {
    let theta = COS_TILT.acos();
    let cut = topo::test_support::split_plane(
        Point3::new(0.0, 0.0, DEPTH / 2.0),
        Vec3::new(-theta.sin(), 0.0, theta.cos()),
        tol,
    );
    let lower = split(&half_arc_cylinder(tol), &cut, tol)
        .unwrap()
        .below
        .body()
        .unwrap()
        .clone();
    let apex = Point3::new(R, 0.0, DEPTH / 2.0 + R * theta.tan());
    (lower, apex)
}

/// Inside the cylinder, clear of its boundary.
fn inside_cylinder(p: Point3<f64>) -> bool {
    p.x * p.x + p.y * p.y < (R * 0.98).powi(2) && p.z > 0.02 && p.z < DEPTH - 0.02
}

/// Every grid point `inside` the operand and clear of the plane through
/// `origin` with normal `n` lies in the piece on its side and not in the
/// other; returns how many points were held.
fn hold_membership(
    label: &str,
    inside: &dyn Fn(Point3<f64>) -> bool,
    above: &SplitPart<f64>,
    below: &SplitPart<f64>,
    origin: Point3<f64>,
    n: Vec3<f64>,
    tol: Tol,
) -> usize {
    let band = Band::linear(tol).unwrap();
    let contains = |part: &SplitPart<f64>, p| match part.body() {
        Some(b) => point_in_solid(b, p, band, tol).unwrap(),
        None => SolidContainment::Out,
    };
    let mut held = 0;
    let (nx, ny, nz) = (5, 5, 10);
    for i in 0..nx {
        for j in 0..ny {
            for k in 0..nz {
                let p = Point3::new(
                    -R + (f64::from(i) + 0.5) * 2.0 * R / f64::from(nx),
                    -R + (f64::from(j) + 0.5) * 2.0 * R / f64::from(ny),
                    (f64::from(k) + 0.5) * DEPTH / f64::from(nz),
                );
                let d = (p - origin).dot(n);
                if !inside(p) || d.abs() < 1e-3 {
                    continue;
                }
                let (own, other) = if d > 0.0 {
                    (above, below)
                } else {
                    (below, above)
                };
                assert_eq!(
                    contains(own, p),
                    SolidContainment::In,
                    "{label}: {p:?} ({d:e} off the plane) is in the piece on its side"
                );
                assert_eq!(
                    contains(other, p),
                    SolidContainment::Out,
                    "{label}: {p:?} ({d:e} off the plane) is not in the other piece"
                );
                held += 1;
            }
        }
    }
    held
}

/// Splits `body` by the plane through `origin` with normal `n`, and the
/// verdicts its vertices' sides were decided by, which a split reads only of a
/// body that is on both.
fn split_reading(
    body: &AtRestBody<f64>,
    origin: Point3<f64>,
    n: Vec3<f64>,
    tol: Tol,
) -> (topo::splitting::SplitResult<f64>, Vec<Verdict>) {
    let plane = topo::test_support::split_plane(origin, n, tol);
    let parts = split(body, &plane, tol).unwrap_or_else(|e| panic!("{n:?}: {e:?}"));
    let bracket = Bracket::open();
    let sides = vertex_sides(body, &plane, tol);
    let verdicts = bracket.finish().verdicts;
    assert!(sides.is_ok(), "{n:?}: {sides:?}");
    (parts, verdicts)
}

/// **The plane along the elliptic piece's ruling, either way up.** The
/// plane `x = R` touches the piece along its `+x` ruling and holds the
/// cap ellipse's tangent at the major end, where both elliptic edges
/// bend off it toward `−x`. With the normal along `+x` the piece lands
/// whole Below; flipped, whole Above.
#[test]
fn the_elliptic_piece_lands_on_the_side_of_its_bend_for_either_normal() {
    let tol = Tol::witness();
    let (piece, apex) = elliptic_piece(tol);
    let theta = COS_TILT.acos();
    let inside = |p: Point3<f64>| {
        inside_cylinder(p) && -theta.sin() * p.x + theta.cos() * (p.z - DEPTH / 2.0) < -0.02
    };
    for (n, lands_above) in [
        (Vec3::new(1.0, 0.0, 0.0), false),
        (Vec3::new(-1.0, 0.0, 0.0), true),
    ] {
        let (parts, verdicts) = split_reading(&piece, apex, n, tol);
        let (whole, empty, sign) = if lands_above {
            (&parts.above, &parts.below, Sign::Positive)
        } else {
            (&parts.below, &parts.above, Sign::Negative)
        };
        assert!(
            matches!(empty, SplitPart::Empty),
            "{n:?}: one side is empty"
        );
        assert!(whole.body().is_some(), "{n:?}: the piece lands whole");
        let bent = verdicts
            .iter()
            .filter(|v| v.predicate == geom_brep::ConicBendRead::Side.erased() && v.sign == sign)
            .count();
        assert!(
            bent >= 2,
            "{n:?}: both elliptic edges bend {sign:?} ({bent} did)"
        );
        let held = hold_membership(
            "elliptic",
            &inside,
            &parts.above,
            &parts.below,
            apex,
            n,
            tol,
        );
        assert!(held > 30, "{n:?}: the grid held {held} points");
    }
}

/// **The plane along the circular cylinder's ruling, either way up.**
/// `x = R` touches the cylinder along a ruling and holds both cap
/// circles' tangents at its ends: the cylinder, nowhere past the plane, is
/// whole on its side of it, and no bend is read.
#[test]
fn a_cylinder_touched_along_a_ruling_is_whole_on_its_side() {
    let tol = Tol::witness();
    let body = half_arc_cylinder(tol);
    let o = Point3::new(R, 0.0, 0.0);
    for (n, lands_above) in [
        (Vec3::new(1.0, 0.0, 0.0), false),
        (Vec3::new(-1.0, 0.0, 0.0), true),
    ] {
        let (parts, _) = split_reading(&body, o, n, tol);
        let (whole, empty) = if lands_above {
            (&parts.above, &parts.below)
        } else {
            (&parts.below, &parts.above)
        };
        assert!(
            matches!(empty, SplitPart::Empty),
            "{n:?}: one side is empty"
        );
        assert!(whole.body().is_some(), "{n:?}: the cylinder lands whole");
        let held = hold_membership(
            "ruling",
            &inside_cylinder,
            &parts.above,
            &parts.below,
            o,
            n,
            tol,
        );
        assert!(held > 30, "{n:?}: the grid held {held} points");
    }
}

/// **A plane through a cap vertex, tilted about the cap's tangent, cuts
/// the cylinder** with the cap arcs departing in it: each piece holds
/// exactly the operand's points on its side, for either normal.
#[test]
fn a_tilted_plane_through_a_cap_vertex_cuts_by_the_arcs_bend() {
    let tol = Tol::witness();
    let body = half_arc_cylinder(tol);
    let o = Point3::new(R, 0.0, 0.0);
    for alpha in [0.3_f64, 1.2] {
        for s in [1.0, -1.0] {
            let n = Vec3::new(alpha.cos(), 0.0, alpha.sin()) * s;
            let (parts, verdicts) = split_reading(&body, o, n, tol);
            assert!(
                verdicts
                    .iter()
                    .any(|v| v.predicate == geom_brep::ConicBendRead::Side.erased()),
                "{alpha} {s}: the in-plane arc departure is read by its bend"
            );
            let held = hold_membership(
                "tilted",
                &inside_cylinder,
                &parts.above,
                &parts.below,
                o,
                n,
                tol,
            );
            assert!(held > 30, "{alpha} {s}: the grid held {held} points");
        }
    }
}

/// **A plane tilted just off a quarter-arc cap.** The cylinder's caps
/// are four quarter arcs; the plane passes through the bottom cap's
/// `+x` vertex, holds the cap's tangent there, and tilts by `β` about
/// it so the cap's far points stand `R·sin β = m·ε` above. The whole
/// cylinder lands Above, touching the plane at that one vertex.
///
/// The arcs' lift is read at their arc length, where their rise is
/// exactly `R·sin β`; levered at their chord it falls to 0.82 of that,
/// inside the band for `m` just past it. And no arc whose far end
/// stands clear of the band reads as lying in the plane.
#[test]
fn a_plane_just_off_a_quarter_arc_cap_leaves_the_cylinder_above() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let q = (core::f64::consts::PI / 8.0).tan();
    let body = cylinder(
        &[
            Point2::new(R, 0.0),
            Point2::new(0.0, R),
            Point2::new(-R, 0.0),
            Point2::new(0.0, -R),
        ],
        q,
        tol,
    );
    let o = Point3::new(R, 0.0, 0.0);
    for m in [10.5, 11.0, 11.5, 12.0, 15.0] {
        let beta = (m * eps / R).asin();
        let (parts, verdicts) =
            split_reading(&body, o, Vec3::new(-beta.sin(), 0.0, beta.cos()), tol);
        assert!(
            matches!(parts.below, SplitPart::Empty) && parts.above.body().is_some(),
            "m = {m}: the cylinder lands whole Above"
        );
        assert!(
            verdicts
                .iter()
                .any(|v| v.predicate == geom_brep::ConicBendRead::Side.erased()
                    && v.sign == Sign::Positive),
            "m = {m}: the cap arcs bend Above"
        );
        assert!(
            !verdicts
                .iter()
                .any(|v| v.predicate == geom_brep::ConicBendRead::Flat.erased()
                    && v.sign == Sign::Zero),
            "m = {m}: a cap arc standing {m}·ε off the plane does not lie in it"
        );
    }
}

/// **A long rim is read off its tangent at its tip and on its flat side.**
/// A rod of radius 0.05 is cut aslant, its rim 25 and 40 times as long as
/// it is wide. A half space's face holds the rim's tangent at a vertex, at
/// the rim's far tip or halfway along it, and leans five ways about that
/// tangent. What the half space leaves of the rod and what it takes measure
/// the whole rod together, and the union adds what it leaves.
///
/// Mutant: the rim's rise off its tangent bounded by its least curvature.
#[test]
fn a_long_rim_is_read_at_its_tip_and_on_its_flat_side() {
    const THIN: f64 = 0.05;
    const SIDE: f64 = 9.0;
    let tol = Tol::witness();
    let rod = cylinder(&[Point2::new(-THIN, 0.0), Point2::new(THIN, 0.0)], 1.0, tol);
    let volume = |body: &AtRestBody<f64>| {
        let resolution = topo::test_support::pinned_resolution(tol);
        topo::mass_properties(body, tol, resolution)
            .unwrap()
            .enclosure
            .volume
    };
    for (cos, at_tip) in [
        (0.04_f64, true),
        (0.04, false),
        (0.025, true),
        (0.025, false),
    ] {
        let sin = cos.acos().sin();
        let (cut, along, height) = if at_tip {
            (Vec3::new(-sin, 0.0, cos), Vec3::unit_y(), THIN * sin / cos)
        } else {
            (Vec3::new(0.0, -sin, cos), Vec3::new(0.0, cos, sin), 0.0)
        };
        let middle = Point3::new(0.0, 0.0, DEPTH / 2.0);
        let piece = split(
            &rod,
            &topo::test_support::split_plane(middle, cut, tol),
            tol,
        )
        .unwrap()
        .below
        .body()
        .unwrap()
        .clone();
        let vertex = Vec3::new(THIN, 0.0, DEPTH / 2.0 + height);
        for lean in [0.01_f64, 0.27, 1.32, 3.15, 5.25] {
            let what = format!("cos {cos}, at the tip {at_tip}, lean {lean}");
            let up = cut * lean.cos() + along.cross(cut) * lean.sin();
            let frame = Affine3::from_parts(Mat3::from_cols(along, up.cross(along), up), vertex);
            let block =
                sweep::test_support::brick::<f64>((-SIDE, SIDE), (-SIDE, SIDE), (0.0, SIDE), tol);
            let block = topo::test_support::finished("the block", block, tol);
            let laid = topo::transform_rigid(&block, &geom_core::test_support::rigid(&frame, tol));
            let block = topo::test_support::finished("the block, laid", laid.unwrap(), tol);
            let measure = |got: Result<topo::BooleanResult<f64>, topo::BooleanError>| {
                got.unwrap_or_else(|e| panic!("{what}: {e:?}"))
                    .body()
                    .map_or(0.0, |built| volume(&built.body))
            };
            let left = measure(topo::subtract(&piece, &block, tol));
            let taken = measure(topo::intersect(&piece, &block, tol));
            let both = measure(topo::union(&piece, &block, tol));
            let slack = 1e-5 * volume(&piece);
            assert!(
                (left + taken - volume(&piece)).abs() < slack,
                "{what}: {left} left and {taken} taken"
            );
            assert!(
                (both - volume(&block) - left).abs() < slack,
                "{what}: {both} together, with {left} left"
            );
        }
    }
}
