//! **A band beside its supports, on a body** (C7): the class of its edges
//! is the description's for every reader of the body, through a split, a
//! motion and a mirror, and for as long as the faces across lie
//! on the surfaces that it names.
//!
//! The body is a block with one upright edge rounded by a ball of radius 1,
//! or cut by a chamfer of setback 1, whose face there is a blend's band
//! stated by hand. A quarter round's net is moved beside each foot, halfway
//! up, by a fraction of ε, as a fit's is: it stays within ε of the round,
//! and its normals turn by hundreds of times what the wedge resolves. So a
//! reader that measures refuses or finds a crease where the ball touches.
//!
//! The band's certificate is stated too, at the run's classification, so
//! the battery reads it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{
    ApproxWindow, BlendCertificate, BlendDescription, BlendForm, BlendSupport, Curve3,
    FitCertificate, NormalSide, NurbsSurface, OffsetClassification, Surface, SurfaceDescription,
    SurfaceSpec,
};
use geom_brep::nurbs_iso::{boundary_iso_u, reversed_column};
use geom_brep::{
    BandRow, BlendFoot, CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve,
    Structural, SurfacePair, WedgeVerdict,
};
use geom_core::spline::KnotVector;
use geom_core::{Arc2, Band, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::construction::{Construct as _, FaceSurface};
use topo::{Body, ContactMark, EdgeKey, FaceKey, SurfaceSlot};

/// Where the round's first knot across the band stands.
const KNOT: f64 = 1.0e-3;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// The band's net from `(1, 0)` to `(0, 1)`, `u` the height on `[0, 1]`:
/// the quarter round about `(1, 1)`, or the flat between.
fn net(form: BlendForm) -> NurbsSurface<f64> {
    let (rows, kv) = match form {
        BlendForm::Ball => {
            let w = std::f64::consts::FRAC_1_SQRT_2;
            // One knot put in at each end of the arc's one Bézier span, in
            // homogeneous form, which moves nothing.
            let [p0, p1, p2] = [[1.0, 0.0, 1.0], [0.0, 0.0, w], [0.0, 1.0, 1.0]];
            let mix =
                |a: [f64; 3], b: [f64; 3], s: f64| [0, 1, 2].map(|i| (1.0 - s) * a[i] + s * b[i]);
            let left = [p0, mix(p0, p1, KNOT), mix(p1, p2, KNOT), p2];
            let s = (1.0 - KNOT - KNOT) / (1.0 - KNOT);
            let rows = vec![
                left[0],
                left[1],
                mix(left[1], left[2], s),
                mix(left[2], left[3], s),
                left[3],
            ];
            let knots = vec![0.0, 0.0, 0.0, KNOT, 1.0 - KNOT, 1.0, 1.0, 1.0];
            (rows, KnotVector::clamped(knots, 2).unwrap())
        }
        BlendForm::Chamfer => (
            vec![[1.0, 0.0, 1.0], [0.0, 1.0, 1.0]],
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        ),
    };
    let off = 0.3 * tol().eps();
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for (k, z) in [0.0, 0.5, 1.0].into_iter().enumerate() {
        for (i, [x, y, w]) in rows.iter().copied().enumerate() {
            let (dx, dy) = match (k, i, rows.len()) {
                (1, 1, 5) => (0.0, off),
                (1, 3, 5) => (off, 0.0),
                _ => (0.0, 0.0),
            };
            control.push(Point3::new(x / w + dx, y / w + dy, z));
            weights.push(w);
        }
    }
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    NurbsSurface::new(ku, kv, control, weights).unwrap()
}

/// The block `[0, 3]² × [0, 1]` with its edge at the origin blended.
fn block(form: BlendForm) -> Body<f64> {
    let p = Point2::new;
    let across = match form {
        BlendForm::Ball => Segment::Arc(Arc2 {
            centre: p(1.0, 1.0),
            radius: 1.0,
            sweep: std::f64::consts::FRAC_PI_2,
        }),
        BlendForm::Chamfer => Segment::Line,
    };
    let outline = RawLoop::new([
        (p(1.0, 0.0), Segment::Line),
        (p(3.0, 0.0), Segment::Line),
        (p(3.0, 3.0), Segment::Line),
        (p(0.0, 3.0), Segment::Line),
        (p(0.0, 1.0), across),
    ]);
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, 0.0));
    let profile = Profile::new(plane, vec![outline]).validate(tol()).unwrap();
    let extrusion = Extrusion::Distance {
        depth: 1.0,
        side: ExtrudeSide::Along,
    };
    extrude(&profile, extrusion, tol())
        .unwrap()
        .body
        .into_body()
}

fn faces_of(body: &Body<f64>, edge: EdgeKey) -> [FaceKey; 2] {
    let e = body.get_edge(edge).unwrap();
    [e.he_plus, e.he_minus].map(|h| {
        let around = body.get_half_edge(h).unwrap().parent_loop;
        body.get_loop(around).unwrap().face
    })
}

fn ends(body: &Body<f64>, edge: EdgeKey) -> [Point3<f64>; 2] {
    let (a, b) = body.edge_vertices(edge).unwrap();
    [a, b].map(|v| body.vertex_points().find(|&(k, _)| k == v).unwrap().1)
}

/// The one edge both of whose ends are within `1e-6` of `(x, y)`.
fn upright(body: &Body<f64>, (x, y): (f64, f64)) -> EdgeKey {
    let near = |p: Point3<f64>| (p.x - x).abs() < 1e-6 && (p.y - y).abs() < 1e-6;
    let mut found = body
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| ends(body, e).into_iter().all(near));
    let edge = found.next().expect("the block has the edge");
    assert!(found.next().is_none());
    edge
}

/// The blended block and the band's face, its two edges along the supports
/// the band's rows, first foot first.
struct Blended {
    body: Body<f64>,
    band: FaceKey,
    feet: [EdgeKey; 2],
}

fn blended(form: BlendForm) -> Blended {
    let mut body = block(form);
    let feet = [(1.0, 0.0), (0.0, 1.0)].map(|at| upright(&body, at));
    let [first, second] = feet.map(|e| faces_of(&body, e));
    let band_face = *first.iter().find(|f| second.contains(f)).unwrap();
    let supports = [first, second].map(|faces| {
        let across = faces.into_iter().find(|&f| f != band_face).unwrap();
        let surface = body.face_surface(across).unwrap().clone();
        let Surface::Plane { frame } = &surface else {
            panic!("the supports are the block's planes")
        };
        let toward = frame.height(Point3::new(1.0, 1.0, 0.0));
        let side = if toward > 0.0 {
            NormalSide::Along
        } else {
            NormalSide::Against
        };
        BlendSupport { surface, side }
    });
    let fit = net(form);
    let spec = SurfaceSpec {
        description: SurfaceDescription::Blend(Arc::new(BlendDescription {
            form,
            supports,
            length: 1.0,
            witness: match form {
                BlendForm::Ball => Point3::new(1.0, 1.0, 0.5),
                BlendForm::Chamfer => Point3::new(0.0, 0.0, 0.5),
            },
        })),
        window: ApproxWindow::of(&fit),
        fit: fit.clone(),
    };
    let slot = SurfaceSlot::forged_for_tests::<()>(spec, |_, _, _| {
        let within = 0.5 * tol().eps();
        Ok((
            FitCertificate::Blend(BlendCertificate {
                form,
                length: 1.0,
                cells: 1,
                spine_sup: within,
                feet_sup: [0.0; 2],
                hull_sup: within,
            }),
            OffsetClassification {
                tolerance: tol().eps(),
                band: band(),
            },
        ))
    })
    .unwrap();
    let caps: Vec<EdgeKey> = body
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| faces_of(&body, e).contains(&band_face) && !feet.contains(&e))
        .collect();
    let key = body
        .set_face_surface_unvouched_for_tests(
            band_face,
            FaceSurface::Slot {
                slot,
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
    for cap in caps {
        let [start, _] = ends(&body, cap);
        let iso = boundary_iso_u(&fit, start.z > 0.5).unwrap();
        let (carrier, param_start, param_end) = if start.x > 0.5 {
            (iso, 0.0, 1.0)
        } else {
            (reversed_column(&iso), -1.0, 0.0)
        };
        // The band's own column at that height, run as the edge is.
        let run = if start.x > 0.5 { 1.0 } else { -1.0 };
        let image = Pcurve::iso_line_for_tests([start.z.round(), 0.0], [0.0, run]).unwrap();
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart_image(key, image),
            carrier: Curve3::Nurbs(Arc::new(carrier)),
            param_start,
            param_end,
        };
        body.set_edge_curve(cap, spec, tol())
            .unwrap_or_else(|e| panic!("the cap's edge: {e:?}"));
    }
    for (edge, foot) in feet.into_iter().zip([BlendFoot::First, BlendFoot::Second]) {
        let [start, end] = ends(&body, edge);
        assert!(start.z < end.z, "the extrusion runs its struts up");
        let across = faces_of(&body, edge)
            .into_iter()
            .find(|&f| f != band_face)
            .unwrap();
        let pair = SurfacePair::new(key, body.get_face(across).unwrap().surface);
        let row = BandRow::new(pair, key, foot).unwrap();
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair,
                selector: CurveSelector::Structural(Structural::BandRow(row)),
            },
            carrier: Curve3::line(start, UnitVec3::exact_z()),
            param_start: 0.0,
            param_end: 1.0,
        };
        body.set_edge_curve(edge, spec, tol())
            .unwrap_or_else(|e| panic!("the band's row at {foot:?}: {e:?}"));
    }
    topo::mint_pcurves(&mut body, tol()).unwrap();
    Blended {
        body,
        band: band_face,
        feet,
    }
}

fn wedge(body: &Body<f64>, edge: EdgeKey) -> WedgeVerdict {
    topo::edge_wedge(body, edge, band()).unwrap()
}

/// Each of `edges` reads as `form` says.
fn assert_described(what: &str, body: &Body<f64>, edges: &[EdgeKey], form: BlendForm) {
    for &edge in edges {
        let read = wedge(body, edge);
        let as_described = match form {
            BlendForm::Ball => matches!(read, WedgeVerdict::Seam { .. }),
            BlendForm::Chamfer => matches!(read, WedgeVerdict::Crease { .. }),
        };
        assert!(as_described, "{what}: {form:?} {edge:?}: {read:?}");
    }
}

const FORMS: [BlendForm; 2] = [BlendForm::Ball, BlendForm::Chamfer];

/// **Tier 3 passes the body and marks the fillet's edges tangent and the
/// chamfer's transverse.**
#[test]
fn tier_3_marks_a_fillets_edges_tangent_and_a_chamfers_transverse() {
    for (form, mark) in [
        (BlendForm::Ball, ContactMark::Tangent),
        (BlendForm::Chamfer, ContactMark::Transverse),
    ] {
        let of = blended(form);
        let marks = topo::contact_marks(&of.body, tol())
            .unwrap_or_else(|e| panic!("{form:?}: tier 3 refuses the body: {e:?}"));
        for edge in of.feet {
            assert_eq!(marks.get(edge), Some(&mark), "{form:?} {edge:?}");
        }
    }
}

/// **Each piece of a split edge reads as the whole did**, and is still the
/// band's row.
#[test]
fn each_piece_of_a_split_edge_reads_the_description() {
    for form in FORMS {
        let mut of = blended(form);
        for edge in of.feet {
            of.body.split_edge(edge, 0.3, tol()).unwrap();
        }
        let pieces: Vec<EdgeKey> = of
            .body
            .edges()
            .filter(|(_, e)| {
                of.body
                    .get_curve_geom(e.curve)
                    .and_then(topo::CurveGeom::certified)
                    .is_some_and(|c| c.description().band_row().is_some())
            })
            .map(|(e, _)| e)
            .collect();
        assert_eq!(pieces.len(), 4, "two pieces of each of two edges");
        assert_described("split", &of.body, &pieces, form);
    }
}

/// **A motion and a mirror each move the band and its supports together**,
/// so its edges read as they did. The map takes every normal off the axes,
/// and the mirror's reversal negates the planes that the faces wear.
#[test]
fn a_moved_and_a_mirrored_band_still_names_its_supports() {
    for form in FORMS {
        let of = blended(form);
        let axis = UnitVec3::squared(Vec3::new(0.3, -0.5, 0.8));
        let motion = RigidMotion::rotation_then_translation(axis, 0.7, Vec3::new(5.0, -2.0, 1.0))
            .expect("a rigid motion");
        let moved = topo::transform_rigid(&of.body, &motion).unwrap();
        assert_described("moved", &moved, &of.feet, form);
        let across = topo::Reflection::across_unit(Point3::new(0.2, 0.0, 0.0), axis);
        let mirrored = topo::mirror_body(&of.body, &across, tol()).unwrap();
        assert_described("mirrored", &mirrored, &of.feet, form);
    }
}

/// **Where a support is replaced its edge is measured**, and the other
/// foot's is read from the description still. The floor a hundredth of ε
/// away holds the edge as well as the first did, and is another surface.
#[test]
fn a_replaced_support_leaves_its_edge_to_the_measure() {
    let mut of = blended(BlendForm::Ball);
    let [first, second] = of.feet;
    let across = faces_of(&of.body, first)
        .into_iter()
        .find(|&f| f != of.band)
        .unwrap();
    let sense = of.body.get_face(across).unwrap().sense;
    let Surface::Plane { frame } = of.body.face_surface(across).unwrap().clone() else {
        panic!("a plane")
    };
    let near = Surface::Plane {
        frame: geom::Frame::new(
            frame.origin() + frame.axis() * (0.01 * tol().eps()),
            frame.axis(),
            frame.u_ref(),
        ),
    };
    of.body
        .set_face_surface_unvouched_for_tests(
            across,
            FaceSurface::New {
                surface: near,
                sense,
            },
        )
        .unwrap();
    assert!(
        !matches!(wedge(&of.body, first), WedgeVerdict::Seam { .. }),
        "the edge is measured: {:?}",
        wedge(&of.body, first)
    );
    assert_described("the other foot", &of.body, &[second], BlendForm::Ball);
}

/// **A blend asked of a fillet's own edges leaves them as they are**: they
/// join no chain, and the body handed back has the faces it had, its edges
/// reading as they did.
#[test]
fn a_blend_of_the_fillets_own_edges_leaves_them() {
    let of = blended(BlendForm::Ball);
    let faces = of.body.faces().count();
    let body = sweep::test_support::finished("the rounded block", of.body, tol());
    let built = sweep::blend::fillet_edges(&body, &of.feet, 0.25, tol())
        .unwrap_or_else(|e| panic!("the smooth edges are left: {e:?}"));
    assert_eq!(built.body.faces().count(), faces);
    for at in [(1.0, 0.0), (0.0, 1.0)] {
        let edge = upright(&built.body, at);
        assert_described("after", &built.body, &[edge], BlendForm::Ball);
    }
}
