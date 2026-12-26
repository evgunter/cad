//! **An edge's fitted end slope is no direction** (tier 3′'s reading of a
//! solid touching itself, [`super::sweep_self_touch_points`]). Tier 3
//! certifies a spline edge within ε of its two faces and says nothing of
//! its slope, so a spline may leave its vertex at an angle the faces do
//! not.
//!
//! The body is one solid of one shell: a block with a blind pocket whose
//! V-shaped floor has one keel edge, both ends of it tied to the block's
//! bottom face. Where the keel sags the pocket breaks out through the
//! bottom, and where it arches the two only touch. No edge pierces the
//! bottom and no shell stands inside another, so the reading at the two
//! tied ends is all that tells the bodies apart.
//!
//! A spline that leaves at an extra slope `s` and is back on its curve a
//! length `h` on strays `4/27·s·h` at most, so any slope fits within ε
//! over a short enough first stretch, and the certificate, which bounds
//! the spline's place along its whole length, says nothing of it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::euler::FaceSurface;
use crate::test_support_fixtures::{FaceGeometry, brick, describe_as_intersections, prism_ops};
use crate::validate_pseudomanifold;
use geom::{Curve3, NurbsCurve3};
use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, SurfacePair};
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Affine3, Ends, Interval, Tol, Vec3};

type P = Point3<f64>;

/// The row's own number at `T`.
// bounds: at-rest — the validator the rows read, at its own bound
fn n<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(x: f64) -> T {
    T::from_f64(x)
}

// bounds: at-rest — the validator the rows read, at its own bound
fn pt<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(p: P) -> Point3<T> {
    Point3::new(n(p.x), n(p.y), n(p.z))
}

// bounds: at-rest — the validator the rows read, at its own bound
fn vc<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(v: Vec3<f64>) -> Vec3<T> {
    Vec3::new(n(v.x), n(v.y), n(v.z))
}

/// A number of the body, to pick its cells by.
// bounds: at-rest — the validator the rows read, at its own bound
fn number<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(x: T) -> f64 {
    let ends: Ends = x.ends().expect("a number");
    0.5 * (ends.lo() + ends.hi())
}

/// Half the keel's length, and half the pocket's width.
const HALF: f64 = 0.25;
const WIDE: f64 = 0.3;

fn tol() -> Tol {
    Tol::witness()
}

/// The keel of a row: the angle it leaves its ends at, and the slope its
/// spline adds there, over the length `HALF·2·fit`.
#[derive(Clone, Copy, Debug)]
struct Keel {
    angle: f64,
    slope: f64,
    fit: f64,
}

/// The angle, the slope error and the stretch it is fitted over, at the
/// run's ε: the slope about twice the angle, and no point of the spline ε
/// off its curve. The keel then sags 250 ε at 1e-9. At 1e-12 the angle is
/// larger in ε, since the floors' radius grows as it falls, and past some
/// hundreds of metres its rounding is no longer within ε.
fn keel() -> Keel {
    let eps = tol().eps();
    let angle = if eps < 1e-10 { 2e-3 } else { 2e3 * eps };
    let slope = 2.2 * angle;
    Keel {
        angle,
        slope,
        // The spline strays `4/27·slope` of the fitted length at most.
        fit: 0.4 * eps / (4.0 / 27.0 * slope * 2.0 * HALF),
    }
}

// bounds: at-rest — the validator the rows read, at its own bound
fn at<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    body: &Body<T>,
    v: VertexKey,
) -> P {
    let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    P::new(number(p.x), number(p.y), number(p.z))
}

fn near(a: P, b: P) -> bool {
    (a - b).norm() < 1e-9
}

/// Whether `f` is a plane whose outward normal lies along `way`.
// bounds: at-rest — the validator the rows read, at its own bound
fn faces<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    body: &Body<T>,
    f: FaceKey,
    way: Vec3<f64>,
) -> bool {
    crate::face_normal::face_outward_normal(body, f)
        .is_some_and(|m| number(m.vec().dot(vc(way))) > 0.99)
}

/// The edge between `p` and `q`, and whether it runs from `p`.
// bounds: at-rest — the validator the rows read, at its own bound
fn edge<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    body: &Body<T>,
    p: P,
    q: P,
) -> (EdgeKey, bool) {
    body.edges()
        .find_map(|(e, _)| {
            let (a, b) = body.edge_vertices(e)?;
            let (a, b) = (at(body, a), at(body, b));
            if near(a, p) && near(b, q) {
                Some((e, true))
            } else if near(a, q) && near(b, p) {
                Some((e, false))
            } else {
                None
            }
        })
        .expect("the edge")
}

/// Edge `e` on `carrier`, as its two faces' intersection.
// bounds: at-rest — the validator the rows read, at its own bound
fn carry<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    body: &mut Body<T>,
    e: EdgeKey,
    carrier: Curve3<T>,
    (t0, t1): (T, T),
) {
    let (f, g) = crate::readback::edge_sides(body, e).unwrap().faces();
    let surface = |f| body.get_face(f).unwrap().surface;
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(surface(f), surface(g)),
            selector: CurveSelector::Witness(carrier.eval((t0 + t1) * n(0.5))),
        },
        carrier: geom_brep::StatedCurve::new(carrier),
        param_start: t0,
        param_end: t1,
    };
    body.set_edge_curve(e, spec, tol())
        .expect("the spline lies within ε of its two faces");
}

/// The pocket as a solid of its own: keel along x through the origin, its
/// two floors rising at 45° on cylinders that let it sag (`down`) or arch.
// bounds: at-rest — the validator the rows read, at its own bound
fn pocket<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    k: Keel,
    down: bool,
    slope: f64,
) -> Body<T> {
    keeled(k, down, slope, true)
}

/// The solid over the two floors, the pocket (`over`), or the one under
/// them.
// bounds: at-rest — the validator the rows read, at its own bound
fn keeled<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    k: Keel,
    down: bool,
    slope: f64,
    over: bool,
) -> Body<T> {
    let r2 = core::f64::consts::FRAC_1_SQRT_2;
    let sign = if down { 1.0 } else { -1.0 };
    let radius = HALF / (k.angle * r2);
    let chord = |x: f64| (radius * radius - x * x).sqrt();
    let mut body = Body::<T>::new();
    let profile = if over {
        [
            (0.0, 0.0),
            (WIDE, WIDE),
            (WIDE, 1.0),
            (-WIDE, 1.0),
            (-WIDE, WIDE),
        ]
    } else {
        [
            (0.0, 0.0),
            (-WIDE, WIDE),
            (-WIDE, -1.0),
            (WIDE, -1.0),
            (WIDE, WIDE),
        ]
    };
    let out = if over { -1.0 } else { 1.0 };
    prism_ops(
        &mut body,
        &profile,
        (-HALF, HALF),
        |y, z, x| pt(P::new(x, y, z)),
        FaceGeometry::Certified,
        tol(),
    );
    describe_as_intersections(&mut body, tol());
    let floors: Vec<_> = [1.0, -1.0]
        .into_iter()
        .map(|side| {
            let up = Vec3::new(0.0, -side * r2, r2);
            let face = body
                .faces()
                .map(|(f, _)| f)
                .find(|&f| faces(&body, f, up * out))
                .unwrap();
            let surface = geom::Surface::Cylinder {
                frame: geom::Frame::new(
                    pt(P::origin() + up * (sign * chord(HALF))),
                    vc(Vec3::new(0.0, side * r2, r2)),
                    vc(up * -sign),
                ),
                radius: geom::Radius::fixture_at(radius, tol()),
            };
            let sense = if down == over {
                FaceSense::ALONG
            } else {
                FaceSense::ALONG.reversed()
            };
            (face, FaceSurface::New { surface, sense })
        })
        .collect();
    for (face, surface) in floors {
        // Lifts RechartUnvouched and RechartStrandsDescriptions: every edge
        // of each floor is described on it again below.
        body.set_face_surface_unvouched_for_tests(face, surface)
            .unwrap();
    }
    for (y, z, slope) in [(0.0, 0.0, slope), (WIDE, WIDE, 0.0), (-WIDE, WIDE, 0.0)] {
        let (e, forward) = edge(&body, P::new(-HALF, y, z), P::new(HALF, y, z));
        let dir = if forward { 1.0 } else { -1.0 };
        let x = |u: f64| dir * HALF * (2.0 * u - 1.0);
        // The floors' own intersection, a sagitta below its ends.
        let place = |u: f64| {
            let sagitta = (HALF * HALF - x(u) * x(u)) / (chord(x(u)) + chord(HALF));
            P::new(x(u), y, z - sign * sagitta / r2)
        };
        // The derivative over the edge's 0..1, `up` added to its slope.
        let along = |u: f64, up: f64| {
            let rise = sign * x(u) / (chord(x(u)) * r2) * dir;
            Vec3::new(dir, 0.0, rise + up) * (2.0 * HALF)
        };
        let (v0, v1) = body.edge_vertices(e).unwrap();
        // Cubic stretches joined with one tangent, the first and last
        // taking the slope back within the fit.
        let inner = (0..=8).map(|i| k.fit + (1.0 - 2.0 * k.fit) * f64::from(i) / 8.0);
        let stations: Vec<f64> = [0.0].into_iter().chain(inner).chain([1.0]).collect();
        let last = stations.len() - 1;
        let mut points = vec![at(&body, v0)];
        let mut knots = vec![0.0; 4];
        for (i, &u) in stations.iter().enumerate() {
            let (here, tangent) = match i {
                0 => (points[0], along(u, slope)),
                i if i == last => (at(&body, v1), along(u, -slope)),
                _ => (place(u), along(u, 0.0)),
            };
            if i > 0 {
                points.push(here - tangent * ((u - stations[i - 1]) / 3.0));
            }
            if i < last {
                points.push(here + tangent * ((stations[i + 1] - u) / 3.0));
            }
            if i > 0 && i < last {
                knots.extend([u, u]);
            }
        }
        points.push(at(&body, v1));
        knots.extend([1.0; 4]);
        let knots = Knots::from(KnotVector::clamped(knots, 3).unwrap()).fixture_at(n::<T>);
        let weights = vec![T::one(); points.len()];
        let points = points.into_iter().map(pt).collect();
        let curve = NurbsCurve3::new(knots, points, weights).unwrap();
        carry(
            &mut body,
            e,
            Curve3::Nurbs(std::sync::Arc::new(curve)),
            (T::zero(), T::one()),
        );
    }
    // The floors' rulings at the two ends, described on the new surfaces.
    for (x, side) in [(-HALF, 1.0), (-HALF, -1.0), (HALF, 1.0), (HALF, -1.0)] {
        let (e, _) = edge(&body, P::new(x, 0.0, 0.0), P::new(x, side * WIDE, WIDE));
        let curve = body.edge(e).unwrap().certified().unwrap();
        let (carrier, params) = (curve.carrier().clone(), curve.params());
        carry(&mut body, e, carrier, params);
    }
    body
}

/// The block with the pocket cut from its top, the keel's two ends tied to
/// the block's bottom, moved by `motion`.
// bounds: at-rest — the validator the rows read, at its own bound
fn block<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    k: Keel,
    down: bool,
    slope: f64,
    motion: &Affine3<T>,
) -> (Body<T>, Vec<(crate::Cell, crate::Cell)>) {
    cut_from_block(pocket(k, down, slope), motion)
}

/// [`block`] with `tool` for its pocket.
// bounds: at-rest — the validator the rows read, at its own bound
fn cut_from_block<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    tool: Body<T>,
    motion: &Affine3<T>,
) -> (Body<T>, Vec<(crate::Cell, crate::Cell)>) {
    let mut body = brick::<T>((-1.0, 1.0), (-1.0, 1.0), (0.0, 1.0), tol());
    let own: Vec<VertexKey> = body.vertices.keys().collect();
    let facing = |body: &Body<T>, z: f64| {
        body.faces()
            .map(|(f, _)| f)
            .find(|&f| faces(body, f, Vec3::new(0.0, 0.0, z)))
            .unwrap()
    };
    let (top, bottom) = (facing(&body, 1.0), facing(&body, -1.0));
    let own_faces: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
    super::self_touch_curved::graft_in(&mut body, &tool.reverted());
    // The pocket's lid, on the block's top, becomes the pocket's mouth.
    let lid = body
        .faces()
        .map(|(f, _)| f)
        .find(|&f| !own_faces.contains(&f) && faces(&body, f, -Vec3::new(0.0, 0.0, 1.0)))
        .unwrap();
    let carried = body.kfmrh_carried_redescriptions(top, lid).unwrap();
    body.kfmrh_describing(top, lid, &carried, tol()).unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
    let ends: Vec<VertexKey> = body
        .vertices()
        .map(|(v, _)| v)
        .filter(|&v| !own.contains(&v) && at(&body, v).z.abs() < 1e-9)
        .collect();
    assert_eq!((ends.len(), body.shells().count()), (2, 1));
    let ties = ends
        .into_iter()
        .map(|v| (crate::Cell::Vertex(v), crate::Cell::Face(bottom)))
        .collect();
    let motion = geom_core::test_support::rigid(motion, tol());
    (crate::transform_rigid(&body, &motion).unwrap(), ties)
}

/// The first `poses` of: at rest, and turned off every axis and moved. On
/// `Interval` the turned body's own edges do not certify (their limbs read in
/// band), before any reading at a touch, so the rows there take the first.
// bounds: at-rest — the validator the rows read, at its own bound
fn moved<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    poses: usize,
) -> impl Iterator<Item = (&'static str, Affine3<T>)> {
    let axis = Vec3::new(1.0, 0.4, -0.7);
    [
        ("at rest", Affine3::identity()),
        (
            "turned and moved",
            Affine3::translation(vc(Vec3::new(0.3, -0.2, 0.5)))
                * Affine3::rotation_about_axis(Point3::origin(), vc(axis), n(0.9)),
        ),
    ]
    .into_iter()
    .take(poses)
}

/// **A pocket that breaks out through its block is a crossing**, whatever
/// its keel's spline says of its end slope: true, or fitted off the true
/// one by more than the keel's own angle, either way.
///
/// Red where the reading at the tied ends takes the spline's slope for the
/// keel's direction: the slope lifts the keel off the bottom, the two read
/// as a touch, and the body passes.
// bounds: at-rest — the validator the rows read, at its own bound
fn a_pocket_that_sags_through_its_block_crosses_itself<
    T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds,
>(
    poses: usize,
) {
    let k = keel();
    let mut wrong = Vec::new();
    for (pose, motion) in moved::<T>(poses) {
        for slope in [0.0, k.slope, -k.slope] {
            let (body, ties) = block(k, true, slope, &motion);
            let records = crate::test_support::records(&body, ties);
            let read = validate_pseudomanifold(&body, &records, tol());
            let crosses = |found: &Vec<ValidationError>| {
                found
                    .iter()
                    .any(|e| matches!(e, ValidationError::BoundaryCrossesItself { .. }))
            };
            if !read.as_ref().is_err_and(crosses) {
                wrong.push((pose, slope, read.map(|_| "passes")));
            }
        }
    }
    let deep = HALF * k.angle / 2.0;
    assert!(
        wrong.is_empty(),
        "{k:?}: a body that breaks out {deep:e} deep is no crossing: {wrong:?}"
    );
}

#[test]
fn a_pocket_that_sags_through_its_block_crosses_itself_f64() {
    a_pocket_that_sags_through_its_block_crosses_itself::<f64>(2);
}

#[test]
fn a_pocket_that_sags_through_its_block_crosses_itself_interval() {
    a_pocket_that_sags_through_its_block_crosses_itself::<Interval>(1);
}

/// **A pocket whose keel arches inside its block passes**, whatever its
/// spline says of its end slope: it touches the bottom at the keel's two
/// ends alone.
// bounds: at-rest — the validator the rows read, at its own bound
fn a_pocket_that_arches_inside_its_block_passes<
    T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds,
>(
    poses: usize,
) {
    let k = keel();
    let mut wrong = Vec::new();
    for (pose, motion) in moved::<T>(poses) {
        for slope in [0.0, k.slope, -k.slope] {
            let (body, ties) = block(k, false, slope, &motion);
            let records = crate::test_support::records(&body, ties);
            if let Err(found) = validate_pseudomanifold(&body, &records, tol()) {
                wrong.push((pose, slope, found));
            }
        }
    }
    assert!(wrong.is_empty(), "{k:?}: {wrong:?}");
}

#[test]
fn a_pocket_that_arches_inside_its_block_passes_f64() {
    a_pocket_that_arches_inside_its_block_passes::<f64>(2);
}

#[test]
fn a_pocket_that_arches_inside_its_block_passes_interval() {
    a_pocket_that_arches_inside_its_block_passes::<Interval>(1);
}

/// `tool`'s floor toward `+y` with a net on its own cylinder for its surface: a
/// rational arc across `x`, straight along the axis. Its edges are described
/// on the faces beside it.
fn net_floor(tool: &mut Body<f64>) {
    let up = Vec3::new(0.0, -1.0, 1.0).normalize();
    let axis = Vec3::new(0.0, 1.0, 1.0).normalize();
    let (floor, centre, radius) = tool
        .faces()
        .find_map(|(f, _)| match tool.face(f)?.surface() {
            Ok(geom::Surface::Cylinder { frame, radius }) => {
                (frame.axis().dot(axis) > 0.99).then(|| (f, frame.origin(), radius.get()))
            }
            _ => None,
        })
        .expect("a cylinder for a floor");
    let toward = (P::origin() - centre).normalize();
    // The arc past the keel's two ends, by its end points and the meet of
    // its tangents there.
    let half = HALF * 1.02;
    let high = (radius * radius - half * half).sqrt();
    let cos = high / radius;
    let arc = [
        (-half, high, 1.0),
        (0.0, radius / cos, cos),
        (half, high, 1.0),
    ];
    let row = |(x, high, w): (f64, f64, f64)| {
        [-0.02, 0.22, 0.46].map(|along| {
            (
                centre + axis * along + Vec3::unit_x() * x + toward * high,
                w,
            )
        })
    };
    let (points, weights) = arc.into_iter().flat_map(row).unzip();
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let net = geom::NurbsSurface::new(knots(), knots(), points, weights).unwrap();
    let surface = geom::Surface::Nurbs(std::sync::Arc::new(net));
    let at = |u, v| surface.eval(u, v);
    let chart = (at(1.0, 0.5) - at(0.0, 0.5)).cross(at(0.5, 1.0) - at(0.5, 0.0));
    let sense = if chart.dot(up) < 0.0 {
        FaceSense::ALONG
    } else {
        FaceSense::ALONG.reversed()
    };
    let edges: Vec<EdgeKey> = tool
        .proven_face(floor)
        .half_edges()
        .iter()
        .map(|&h| tool.half_edges[h].edge)
        .collect();
    // Lifts RechartUnvouched and RechartStrandsDescriptions: every edge of the
    // floor is described on its other face below.
    tool.set_face_surface_unvouched_for_tests(floor, FaceSurface::New { surface, sense })
        .unwrap();
    for e in edges {
        let (f, g) = crate::readback::edge_sides(tool, e).unwrap().faces();
        let beside = tool.get_face(if f == floor { g } else { f }).unwrap();
        let description = EdgeDescriptionSpec::chart(beside.surface);
        let curve = tool.edge(e).unwrap().certified().unwrap();
        let (param_start, param_end) = curve.params();
        let spec = EdgeCurveSpec {
            description,
            carrier: geom_brep::StatedCurve::new(curve.carrier().clone()),
            param_start,
            param_end,
        };
        tool.set_edge_curve(e, spec, tol()).unwrap();
    }
}

/// **Beside a spline floor the keel is read by its fitted slope, and two of
/// the six answers are wrong**: the same pockets, one floor a net on the very
/// cylinder. With the slope fitted up the pocket that breaks out through its
/// block passes, and with it fitted down the one that arches inside is a
/// crossing. The row holds what is read, wrong answers and all; they are
/// `work/censusread/a-wedge-beside-a-spline-face-is-read-by-its-edges-fitted-slope.md`'s.
#[test]
fn a_keel_beside_a_spline_floor_is_read_by_its_fitted_slope() {
    let k = keel();
    for (down, slope, passes) in [
        (true, 0.0, false),
        (true, k.slope, true), // wrong: it crosses itself
        (true, -k.slope, false),
        (false, 0.0, true),
        (false, k.slope, true),
        (false, -k.slope, false), // wrong: it only touches
    ] {
        let mut tool = pocket::<f64>(k, down, slope);
        net_floor(&mut tool);
        let (body, ties) = cut_from_block(tool, &Affine3::identity());
        let records = crate::test_support::records(&body, ties);
        let read = validate_pseudomanifold(&body, &records, tol());
        let as_read = match &read {
            Ok(()) => passes,
            Err(found) => {
                !passes
                    && found
                        .iter()
                        .all(|e| matches!(e, ValidationError::BoundaryCrossesItself { .. }))
            }
        };
        assert!(as_read, "sagging {down}, slope {slope:e}: {read:?}");
    }
}

/// **Two solids that meet along a spline edge are read there by their faces**
/// (`curved_edge_at`): the solid over the two floors and the one under them
/// share the keel and rest along it, and the solid over them with a copy of
/// itself overlaps, whatever slope either keel's spline has at its ends. The
/// steep slopes, 45° off, are held by a first stretch of a few ε.
///
/// Red where the edge is left undecided for being a spline, and where a
/// sheet is turned by the spline's slope.
#[test]
fn two_solids_that_meet_along_a_spline_edge_are_read_there() {
    use crate::census::confirm_only;
    use crate::props::AtRestPolicy as _;
    let k = keel();
    let fitted = |slope: f64| Keel {
        slope,
        // A fifth of the pocket rows', so the two keels are one curve
        // to the band wherever they are read.
        fit: 0.2 * k.fit * k.slope / slope.abs(),
        ..k
    };
    let band = Band::linear(tol()).unwrap();
    let ends = [P::new(-HALF, 0.0, 0.0), P::new(HALF, 0.0, 0.0)];
    let mut wrong = Vec::new();
    for (a, b) in [(0.0, 0.0), (k.slope, -k.slope), (1.0, -1.0)] {
        let solid = |slope: f64, over: bool| {
            let keel = if slope == 0.0 { k } else { fitted(slope) };
            keeled::<f64>(keel, true, slope, over)
        };
        for rests in [true, false] {
            let mut body = solid(a, true);
            let first = edge(&body, ends[0], ends[1]).0;
            let other = solid(b, !rests);
            let before: Vec<EdgeKey> = body.edges().map(|(e, _)| e).collect();
            crate::instance::graft_disjoint(&mut body, &other).unwrap();
            let second = body
                .edges()
                .map(|(e, _)| e)
                .filter(|e| !before.contains(e))
                .find(|&e| {
                    let (u, v) = body.edge_vertices(e).unwrap();
                    let (u, v) = (at(&body, u), at(&body, v));
                    (near(u, ends[0]) && near(v, ends[1])) || (near(u, ends[1]) && near(v, ends[0]))
                })
                .unwrap();
            let meet = crate::census::RecordConfirm::of(&body, band, f64::region_lane())
                .edges_meet(first, second)
                .map(|read| read.meeting);
            assert!(
                matches!(meet, Ok(crate::census::EdgesMeeting::Along { .. })),
                "slopes {a:e}, {b:e}: the two keels run together"
            );
            let pair = (crate::Cell::Edge(first), crate::Cell::Edge(second));
            let record = crate::test_support::records(&body, [pair]);
            let said = confirm_only(&body, &record, band, f64::region_lane()).refused;
            let right = match said[..] {
                [] => rests,
                [ValidationError::CoincidentWedgesOverlap { .. }] => !rests,
                _ => false,
            };
            if !right {
                wrong.push((a, b, rests, said));
            }
        }
    }
    assert!(wrong.is_empty(), "{k:?}: {wrong:?}");
}

/// **An error in two edges' directions turns no sheet into a wedge it only
/// touches**: two edges on one line, a face plane of each along one plane, and
/// each edge's direction read up to `e` off, any way. The shared sheet is
/// inside neither wedge, and it is read inside where the band stands for the
/// error alone.
#[test]
fn an_edges_error_reads_no_sheet_inside_a_wedge_it_touches() {
    use crate::link::{DirError, Heading};
    let band = Band::linear(tol()).unwrap();
    let body = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol());
    let key = edge(&body, P::origin(), P::new(0.0, 0.0, 1.0)).0;
    let e = EdgeAt::line(&edge_geo(&body, key).unwrap());
    let read = wedge(&body, &e, P::new(0.0, 0.0, 0.5), band).unwrap();
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let mut decided = 0;
    for k in 0..12 {
        let error = 10.0_f64.powf(0.5 * f64::from(k)) * 0.01 * tol().eps().sqrt();
        for turn in 0..64 {
            let across = |t: i32| {
                let t = f64::from(t) * core::f64::consts::FRAC_PI_4;
                (z + (x * t.cos() + y * t.sin()) * error).normalize()
            };
            // The wedge from `x` round to `y`, its sheets on the planes of
            // normals `y` and `x`, and the other edge's sheet on `y`'s.
            let (own_way, other_way) = (across(turn % 8), across(turn / 8));
            let w = Wedge {
                axis: Heading {
                    dir: UnitVec3::squared(own_way),
                    error: Some(DirError::Across {
                        turn: error,
                        lean: error,
                    }),
                },
                own: -x.cross(own_way).normalize(),
                next: y.cross(own_way).normalize(),
                inside: (x + y).normalize(),
                ..read
            };
            let sheet = y.cross(other_way).normalize();
            let Some(band) = turned_band(band, |l| w.axis.error_over(l), w.length) else {
                continue;
            };
            decided += 1;
            assert!(
                !matches!(strictly_inside(&w, sheet, band), Ok(true)),
                "{error:e}: the sheet of {other_way:?} read inside the wedge about {own_way:?}"
            );
        }
    }
    assert!(decided > 0, "no error leaves a band");
}

/// **Two voids that meet at a corner under a spline face touch there**: the
/// upper corner of one, its top a net and its two rims there splines, and the
/// lower corner of the other, a brick. The rims' slopes stand for their
/// directions, since a net's normal says none.
#[test]
fn two_voids_that_meet_under_a_spline_top_only_touch() {
    use super::self_touch_curved::graft_in;
    let meet = P::new(1.0, 1.0, 1.0);
    let mut wrong = Vec::new();
    for rise in [0.0, 0.3] {
        let (mut cube, _) = crate::test_support_fixtures::cube_topped_by(
            crate::test_support_fixtures::raised_top(rise),
        );
        for from in [P::new(0.0, 1.0, 1.0), P::new(1.0, 0.0, 1.0)] {
            let (e, _) = edge(&cube, meet, from);
            let (v0, v1) = cube.edge_vertices(e).unwrap();
            let (a, b) = (at(&cube, v0), at(&cube, v1));
            let (f, g) = crate::readback::edge_sides(&cube, e).unwrap().faces();
            let flat = |f: &FaceKey| {
                let face = cube.face(*f).unwrap();
                matches!(face.surface(), Ok(geom::Surface::Plane { .. }))
            };
            let side = [f, g].into_iter().find(flat).unwrap();
            let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
            let points = vec![a, a.mid(b), b];
            let rim = NurbsCurve3::new(knots, points, vec![1.0; 3]).unwrap();
            let spec = EdgeCurveSpec {
                description: EdgeDescriptionSpec::chart(cube.get_face(side).unwrap().surface),
                carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(std::sync::Arc::new(rim))),
                param_start: 0.0,
                param_end: 1.0,
            };
            cube.set_edge_curve(e, spec, tol()).unwrap();
        }
        crate::pcurves::mint_pcurves(&mut cube, tol()).unwrap();
        let mut body = brick::<f64>((-1.0, 3.0), (-1.0, 3.0), (-1.0, 3.0), tol());
        graft_in(&mut body, &cube.reverted());
        let other = brick::<f64>((1.0, 2.0), (1.0, 2.0), (1.0, 2.0), tol());
        graft_in(&mut body, &other.reverted());
        let here: Vec<VertexKey> = body
            .vertices()
            .map(|(v, _)| v)
            .filter(|&v| near(at(&body, v), meet))
            .collect();
        let [a, b] = here[..] else {
            panic!("a corner of each: {here:?}");
        };
        let tie = [(crate::Cell::Vertex(a), crate::Cell::Vertex(b))];
        let records = crate::test_support::records(&body, tie);
        if let Err(found) = validate_pseudomanifold(&body, &records, tol()) {
            wrong.push((rise, found));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

fn mid_touch() {
    use super::self_touch_curved::graft_in;
    for angle in [0.02, 0.1, 0.4] {
        for net in [false, true] {
            let k = Keel {
                angle,
                slope: 0.0,
                fit: 0.01,
            };
            let mut tool = pocket::<f64>(k, true, 0.0);
            if net {
                net_floor(&mut tool);
            }
            let (e, _) = edge(&tool, P::new(-HALF, 0.0, 0.0), P::new(HALF, 0.0, 0.0));
            let c = tool.edge(e).unwrap().certified().unwrap();
            let low = c.carrier().eval(0.5);
            let lift = Affine3::translation(Vec3::new(0.0, 0.0, -low.z));
            let lift = geom_core::test_support::rigid(&lift, tol());
            let tool = crate::transform_rigid(&tool, &lift).unwrap();
            let mut body = brick::<f64>((-1.0, 1.0), (-1.0, 1.0), (0.0, 2.0), tol());
            let own: Vec<EdgeKey> = body.edges().map(|(e, _)| e).collect();
            let bottom = body
                .faces()
                .map(|(f, _)| f)
                .find(|&f| faces(&body, f, -Vec3::new(0.0, 0.0, 1.0)))
                .unwrap();
            graft_in(&mut body, &tool.reverted());
            let minted = crate::pcurves::mint_pcurves(&mut body, tol()).is_ok();
            let keel = body
                .edges()
                .map(|(e, _)| e)
                .filter(|e| !own.contains(e))
                .find(|&e| {
                    let (a, b) = body.edge_vertices(e).unwrap();
                    at(&body, a).y.abs() + at(&body, b).y.abs() < 1e-9
                        && (at(&body, a).z - at(&body, b).z).abs() < 1e-9
                        && at(&body, a).z < 0.5
                })
                .unwrap();
            let records = crate::test_support::records(
                &body,
                [(crate::Cell::Edge(keel), crate::Cell::Face(bottom))],
            );
            let got = validate_pseudomanifold(&body, &records, tol());
            println!(
                "[mid] angle {angle} net {net} low {:e} minted {minted}: {got:?}",
                low.z
            );
        }
    }
    panic!("DONE");
}
#[test]
#[allow(non_snake_case)]
fn mid_mt_none() {
    mid_touch();
}
#[test]
#[allow(non_snake_case)]
fn mid_mt_R2T() {
    mid_touch();
}
#[test]
#[allow(non_snake_case)]
fn mid_mt_R2D() {
    mid_touch();
}
#[test]
#[allow(non_snake_case)]
fn mid_mt_R3P() {
    mid_touch();
}
