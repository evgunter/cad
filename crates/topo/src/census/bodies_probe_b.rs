//! Review probe b: bodies, compared between heads.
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
    phi: f64,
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
        carrier,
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
    let (sp, r2) = k.phi.sin_cos();
    let high = WIDE * k.phi.tan();
    let sign = if down { 1.0 } else { -1.0 };
    let radius = HALF / (k.angle * r2);
    let chord = |x: f64| (radius * radius - x * x).sqrt();
    let mut body = Body::<T>::new();
    let profile = if over {
        [
            (0.0, 0.0),
            (WIDE, high),
            (WIDE, 1.0),
            (-WIDE, 1.0),
            (-WIDE, high),
        ]
    } else {
        [
            (0.0, 0.0),
            (-WIDE, high),
            (-WIDE, -1.0),
            (WIDE, -1.0),
            (WIDE, high),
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
            let up = Vec3::new(0.0, -side * sp, r2);
            let face = body
                .faces()
                .map(|(f, _)| f)
                .find(|&f| faces(&body, f, up * out))
                .unwrap();
            let surface = geom::Surface::Cylinder {
                frame: geom::Frame::new(
                    pt(P::origin() + up * (sign * chord(HALF))),
                    vc(Vec3::new(0.0, side * r2, sp)),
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
    for (y, z, slope) in [(0.0, 0.0, slope), (WIDE, high, 0.0), (-WIDE, high, 0.0)] {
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
        let (e, _) = edge(&body, P::new(x, 0.0, 0.0), P::new(x, side * WIDE, high));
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
    graft_in_b(&mut body, &pocket(k, down, slope).reverted());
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

fn graft_in_b<T: geom_brep::ScalarLanes>(body: &mut Body<T>, part: &Body<T>) {
    let first = body.vertices.keys().next().unwrap();
    let keep = census_entity_solid(body, EntityId::Vertex(first)).unwrap();
    let gone = crate::instance::graft_disjoint(body, part).unwrap();
    for sh in body.solids.remove(gone).unwrap().shells {
        body.shells[sh].solid = keep;
        body.solids[keep].shells.push(sh);
    }
    body.solid_provenance.remove(gone);
}

fn say(r: &Result<(), Vec<ValidationError>>) -> &'static str {
    match r {
        Ok(()) => "PASS",
        Err(e)
            if e.iter()
                .any(|e| matches!(e, ValidationError::BoundaryCrossesItself { .. })) =>
        {
            "CROSS"
        }
        Err(e)
            if e.iter()
                .all(|e| matches!(e, ValidationError::BoundaryCrossesItselfUndecided { .. })) =>
        {
            "undecided"
        }
        Err(_) => "other",
    }
}

#[test]
fn probe_pockets() {
    let eps = tol().eps();
    let mut x = std::env::var("SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(77_u64);
    let mut u = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut tally = std::collections::BTreeMap::new();
    for i in 0..60 {
        let phi = 0.16 + 1.0 * u();
        let _ = i;
        let angle = 5e-6_f64.max(100.0 * eps) * (2e2_f64).powf(u());
        let slope = angle * (0.5 + 5.0 * u()) * if u() < 0.5 { 1.0 } else { -1.0 };
        let k = Keel {
            angle,
            slope,
            fit: (0.1 * eps / (4.0 / 27.0 * slope.abs() * 2.0 * HALF)).min(0.2),
            phi,
        };
        let down = u() < 0.5;
        let built = std::panic::catch_unwind(|| {
            let (body, ties) = block::<f64>(k, down, k.slope, &Affine3::identity());
            let records = crate::test_support::records(&body, ties);
            let r = validate_pseudomanifold(&body, &records, tol());
            (say(&r), r.err())
        });
        let Ok((said, why)) = built else {
            *tally.entry(("unbuilt", down)).or_insert(0) += 1;
            continue;
        };
        *tally.entry((said, down)).or_insert(0) += 1;
        let depth = HALF * angle / 2.0;
        let bad = (down && said == "PASS") || (!down && said == "CROSS");
        println!(
            "{}{said} down {down} depth/eps {:.1} {k:?} {:?}",
            if bad { "**WRONG** " } else { "" },
            depth / eps,
            why.filter(|_| said == "other" || said == "undecided")
        );
    }
    println!("pockets eps {eps:e} {tally:?}");
    panic!("report");
}

/// Two voids in one block that meet at the corner (1, 1, 1): a unit cube under
/// a spline top, two of whose rims are splines on the chart's own rows (as a
/// loft's are), and a plain cube.
#[test]
fn probe_spline_face_corner() {
    for (rise, spline) in [(0.0, false), (0.0, true), (0.3, false), (0.3, true)] {
        let (mut cube, _) = crate::test_support_fixtures::cube_topped_by(
            crate::test_support_fixtures::raised_top(rise),
        );
        if spline {
            let c = P::new(1.0, 1.0, 1.0);
            for q in [P::new(0.0, 1.0, 1.0), P::new(1.0, 0.0, 1.0)] {
                let (e, _) = edge(&cube, c, q);
                let (v0, v1) = cube.edge_vertices(e).unwrap();
                let (a, b) = (at(&cube, v0), at(&cube, v1));
                let (f, g) = crate::readback::edge_sides(&cube, e).unwrap().faces();
                let side = [f, g]
                    .into_iter()
                    .find(|&f| {
                        matches!(
                            cube.face(f).unwrap().surface(),
                            Ok(geom::Surface::Plane { .. })
                        )
                    })
                    .unwrap();
                let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
                let curve =
                    NurbsCurve3::new(knots, vec![a, a + (b - a) * 0.5, b], vec![1.0; 3]).unwrap();
                let spec = EdgeCurveSpec {
                    description: EdgeDescriptionSpec::chart(cube.get_face(side).unwrap().surface),
                    carrier: Curve3::Nurbs(std::sync::Arc::new(curve)),
                    param_start: 0.0,
                    param_end: 1.0,
                };
                cube.set_edge_curve(e, spec, tol()).unwrap();
            }
            println!(
                "minted {:?}",
                crate::pcurves::mint_pcurves(&mut cube, tol()).map(|_| ())
            );
        }
        let mut body = brick::<f64>((-1.0, 3.0), (-1.0, 3.0), (-1.0, 3.0), tol());
        graft_in_b(&mut body, &cube.reverted());
        let own: Vec<VertexKey> = body.vertices.keys().collect();
        graft_in_b(
            &mut body,
            &brick::<f64>((1.0, 2.0), (1.0, 2.0), (1.0, 2.0), tol()).reverted(),
        );
        let corner = |body: &Body<f64>, mine: bool| {
            body.vertices()
                .map(|(v, _)| v)
                .find(|&v| own.contains(&v) == mine && near(at(body, v), P::new(1.0, 1.0, 1.0)))
                .unwrap()
        };
        let (x, y) = (corner(&body, true), corner(&body, false));
        let ties = Ties {
            vv: vec![(x, y), (y, x)],
            ..Ties::default()
        };
        let geo = snapshot(&body);
        let keys = touch_keys(&geo, &ties, &[x]).unwrap();
        let s = census_entity_solid(&body, EntityId::Vertex(x)).unwrap();
        let said = self_touch_verdict(
            &body,
            &geo,
            &ties,
            s,
            &keys,
            geo.vmap[&x],
            Band::linear(tol()).unwrap(),
        );
        let records =
            crate::test_support::records(&body, [(crate::Cell::Vertex(x), crate::Cell::Vertex(y))]);
        let r = validate_pseudomanifold(&body, &records, tol());
        println!(
            "spline-face corner rise {rise} spline rims {spline}: link {said:?}; tier 3p {} {r:?}",
            say(&r)
        );
    }
    panic!("report");
}
