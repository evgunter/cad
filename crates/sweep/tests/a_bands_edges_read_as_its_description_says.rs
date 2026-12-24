//! **A band beside its supports, on a body** (C7): the class of its edges
//! is the description's for every reader of the body, through a split, a
//! motion and a mirror, and for as long as the faces across lie
//! on the surfaces that it names.
//!
//! The body is a block with one upright edge rounded by a ball of radius 1,
//! or cut by a chamfer of setback 1, whose face there is a blend's band,
//! certified by the kernel's certifier. Its fit is the kernel's own, or one
//! stated by hand, whose feet cross their supports halfway up within a
//! fraction of ε, as a fit's may. It stays within ε of the band, and its
//! normals there turn by hundreds of times what the wedge resolves, so a
//! reader that measures refuses or finds a crease where the ball touches.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{
    ApproxWindow, BlendDescription, BlendForm, BlendSupport, Curve3, NormalSide, NurbsSurface,
    Surface, SurfaceDescription, SurfaceSpec,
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

/// The spans about the middle of [`net`], over which its feet cross their
/// supports.
const TURN: f64 = 1.0 / 1024.0;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// The band's net from `(1, 0)` to `(0, 1)`, `u` the height on `[0, 1]`:
/// the quarter round about `(1, 1)`, or the flat between, in the shape the
/// kernel fits a band in, a cubic along it and one conic across. The rows
/// of the feet stand off the supports by three tenths of ε, on one side
/// below the middle and on the other above it.
fn net(form: BlendForm) -> NurbsSurface<f64> {
    let across: &[[f64; 3]] = match form {
        BlendForm::Ball => &[
            [1.0, 0.0, 1.0],
            [0.0, 0.0, std::f64::consts::FRAC_1_SQRT_2],
            [0.0, 1.0, 1.0],
        ],
        BlendForm::Chamfer => &[[1.0, 0.0, 1.0], [0.0, 1.0, 1.0]],
    };
    let mut knots = vec![0.0; 4];
    knots.extend((-3..=3).map(|k| 0.5 + f64::from(k) * TURN));
    knots.extend([1.0; 4]);
    let off = 0.3 * tol().eps();
    let rows = [0.0, -off, -off, -off, -off, 0.0, off, off, off, off, 0.0];
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for (i, by) in rows.into_iter().enumerate() {
        // Heights that make `u` the height.
        let z = (knots[i + 1] + knots[i + 2] + knots[i + 3]) / 3.0;
        for &[x, y, w] in across {
            let (dx, dy) = (
                if y > 0.5 { by } else { 0.0 },
                if x > 0.5 { by } else { 0.0 },
            );
            control.push(Point3::new(x + dx, y + dy, z));
            weights.push(w);
        }
    }
    let degree = across.len() - 1;
    let kv = [vec![0.0; degree + 1], vec![1.0; degree + 1]].concat();
    let net = NurbsSurface::new(
        KnotVector::clamped(knots, 3).unwrap(),
        KnotVector::clamped(kv, degree).unwrap(),
        control,
        weights,
    )
    .unwrap();
    for i in 0..=200 {
        for u in [f64::from(i) / 200.0, 0.5 + f64::from(i - 100) * 0.05 * TURN] {
            for k in 0..=20 {
                let p = net.eval(u, f64::from(k) / 20.0);
                let from = match form {
                    BlendForm::Ball => (p.x - 1.0).hypot(p.y - 1.0) - 1.0,
                    BlendForm::Chamfer => (p.x + p.y - 1.0) * std::f64::consts::FRAC_1_SQRT_2,
                };
                assert!(from.abs() <= off + 1e-14, "{from:e} off the band at {u}");
            }
        }
    }
    net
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

/// Whose fit the band wears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fit {
    /// [`net`].
    Hand,
    /// The kernel's.
    Kernel,
}

fn blended(form: BlendForm) -> Blended {
    blended_by(form, Fit::Hand)
}

fn blended_by(form: BlendForm, by: Fit) -> Blended {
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
    let spine = |z| match form {
        BlendForm::Ball => Point3::new(1.0, 1.0, z),
        BlendForm::Chamfer => Point3::new(0.0, 0.0, z),
    };
    let description = Arc::new(BlendDescription {
        form,
        supports,
        length: 1.0,
        witness: spine(0.5),
    });
    let spec = match by {
        Fit::Hand => {
            let fit = net(form);
            SurfaceSpec {
                description: SurfaceDescription::Blend(description),
                window: ApproxWindow::of(&fit),
                fit,
            }
        }
        Fit::Kernel => geom_brep::OffsetFitLane::fit()
            .fit_blend_spec(
                description,
                geom_brep::SpineStretch {
                    start: spine(0.0),
                    along: Vec3::new(0.0, 0.0, 1.0),
                    end: geom_brep::StretchEnd::At(spine(1.0)),
                },
                tol(),
            )
            .unwrap_or_else(|e| panic!("{form:?}: the band fits: {e:?}")),
    };
    let fit = spec.fit.clone();
    let slot = SurfaceSlot::certify(spec, geom_brep::OffsetFitLane::fit(), tol())
        .unwrap_or_else(|e| panic!("{form:?} {by:?}: the band certifies: {e:?}"));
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
/// band's row; the pieces join again to the edge there was.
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
        let joined = of
            .body
            .join_edges(band(), tol())
            .unwrap_or_else(|e| panic!("{form:?}: the pieces join: {e:?}"));
        assert_eq!(joined.len(), 2, "one join on each edge");
        let whole = [(1.0, 0.0), (0.0, 1.0)].map(|at| upright(&of.body, at));
        assert_described("joined", &of.body, &whole, form);
    }
}

/// **What reads an edge's class off the body reads the description**: the
/// joint of the cap's loop between the band and a support is as smooth as
/// the ball's touch, and what the wedge asks the edge to store is the
/// band's row, whichever class it is.
#[test]
fn a_caps_joints_and_the_demanded_description_are_the_bands() {
    for (form, kind) in [
        (BlendForm::Ball, topo::LoopJointKind::Tangent),
        (BlendForm::Chamfer, topo::LoopJointKind::Corner),
    ] {
        let of = blended(form);
        let cap = of
            .body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| match of.body.face_surface(f).unwrap() {
                Surface::Plane { frame } => {
                    frame.axis().z.abs() > 0.5 && frame.origin().z.abs() < 1e-9
                }
                _ => false,
            })
            .expect("the bottom cap");
        let loops = topo::face_loop_joints(&of.body, cap, band()).unwrap();
        for edge in of.feet {
            let joint = loops
                .iter()
                .flat_map(|l| &l.joints)
                .find(|j| j.between == edge)
                .expect("a joint at the foot");
            assert_eq!(joint.kind, kind, "{form:?}: {joint:?}");
            let demanded = topo::edge_wedge_description(&of.body, edge, band());
            assert!(
                matches!(
                    demanded,
                    Some(Ok(geom_brep::MustCarryDescription::Intrinsic(
                        EdgeDescriptionSpec::Intersection {
                            selector: CurveSelector::Structural(Structural::BandRow(_)),
                            ..
                        }
                    )))
                ),
                "{form:?}: {demanded:?}"
            );
        }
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
        let motion =
            RigidMotion::rotation_then_translation(axis, 0.7, Vec3::new(5.0, -2.0, 1.0)).unwrap();
        let moved = topo::transform_rigid(&of.body, &motion).unwrap();
        assert_described("moved", &moved, &of.feet, form);
        let across = topo::Reflection::across_unit(Point3::new(0.2, 0.0, 0.0), axis);
        let mirrored = topo::mirror_body(&of.body, &across, tol()).unwrap();
        assert_described("mirrored", &mirrored, &of.feet, form);
    }
}

/// **Where a support is replaced its edge is measured**, and the other
/// foot's is read from the description still. The floor a hundredth of ε
/// away holds the edge as well as the first did, and is another surface;
/// the same floor in a second record is the same surface.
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
    let mut wear = |by: f64| {
        let surface = Surface::Plane {
            frame: geom::Frame::new(
                frame.origin() + frame.axis() * by,
                frame.axis(),
                frame.u_ref(),
            ),
        };
        of.body
            .set_face_surface_unvouched_for_tests(across, FaceSurface::New { surface, sense })
            .unwrap();
        wedge(&of.body, first)
    };
    let again = wear(0.0);
    assert!(
        matches!(again, WedgeVerdict::Seam { .. }),
        "a second record of the support: {again:?}"
    );
    wear(0.01 * tol().eps());
    assert!(
        !matches!(wedge(&of.body, first), WedgeVerdict::Seam { .. }),
        "the edge is measured: {:?}",
        wedge(&of.body, first)
    );
    assert_described("the other foot", &of.body, &[second], BlendForm::Ball);
}

/// The face across `edge` from the band.
fn support_of(of: &Blended, edge: EdgeKey) -> FaceKey {
    let mut around = faces_of(&of.body, edge).into_iter();
    around.find(|&f| f != of.band).unwrap()
}

/// **An offset that would move a blend's support refuses, naming the
/// blend**, and one of a face the blend does not stand on leaves the band's
/// edges as they read.
#[test]
fn an_offset_of_a_support_refuses_and_names_the_blend() {
    for form in FORMS {
        let mut of = blended(form);
        for edge in of.feet {
            let support = support_of(&of, edge);
            for d in [0.1, -0.1] {
                let refused = topo::replace_face_offset(&mut of.body, support, d, tol());
                assert!(
                    matches!(
                        refused,
                        Err(topo::ReplaceFaceError::BlendSupport { face, band })
                            if face == support && band == of.band
                    ),
                    "{form:?} by {d}: {refused:?}"
                );
            }
        }
        let far = of
            .body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| match of.body.face_surface(f).unwrap() {
                Surface::Plane { frame } => {
                    frame.axis().x.abs() > 0.5 && (frame.origin().x - 3.0).abs() < 1e-9
                }
                _ => false,
            })
            .expect("the wall at x = 3");
        topo::replace_face_offset(&mut of.body, far, -0.1, tol())
            .unwrap_or_else(|e| panic!("{form:?}: the far wall moves: {e:?}"));
        assert_described("the far wall moved", &of.body, &of.feet, form);
    }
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

/// The plain block `[3, 6] × [y0, 3] × [0, 1]`, its outline begun at another
/// corner than [`block`]'s, so that a wall of both is one plane under two
/// frames.
fn beside(y0: f64) -> Body<f64> {
    let p = Point2::new;
    let outline = RawLoop::new([
        (p(6.0, 3.0), Segment::Line),
        (p(3.0, 3.0), Segment::Line),
        (p(3.0, y0), Segment::Line),
        (p(6.0, y0), Segment::Line),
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

/// The surface of the wall `y = 0`, on whichever faces lie there, which is
/// to be one record.
fn front(body: &Body<f64>) -> Surface<f64> {
    let mut on = body.faces().filter(|&(f, _)| {
        matches!(
            body.face_surface(f).unwrap(),
            Surface::Plane { frame }
                if frame.axis().y.abs() > 0.5 && frame.origin().y.abs() < 1e-6
        )
    });
    let (face, data) = on.next().expect("the front wall");
    assert!(on.all(|(_, d)| d.surface == data.surface), "one record");
    body.face_surface(face).unwrap().clone()
}

/// **A glue that retires the record a support lies on restates the band on
/// the kept one**: whichever operand's record is kept, the band's
/// description names it, number for number, and its edges read as they did.
#[test]
fn a_band_is_restated_where_a_glue_keeps_another_record() {
    let same = |a: &Surface<f64>, b: &Surface<f64>| a.same_values(b, |x, y| x == y);
    let plain = sweep::test_support::finished("the plain block", beside(0.0), tol());
    for form in FORMS {
        let of = blended_by(form, Fit::Kernel);
        let blended = sweep::test_support::finished("the blended block", of.body, tol());
        assert!(!same(&front(&blended), &front(&plain)), "two frames");
        for (a, b) in [(&blended, &plain), (&plain, &blended)] {
            let joined =
                topo::union(a, b, tol()).unwrap_or_else(|e| panic!("{form:?}: they join: {e:?}"));
            let joined = &joined.body().unwrap().body;
            let kept = front(joined);
            assert!(same(&kept, &front(a)), "the first operand's record is kept");
            let band = joined
                .faces()
                .find_map(|(f, _)| joined.face_surface(f).unwrap().blend())
                .expect("the band");
            assert!(
                same(&band.supports[0].surface, &kept),
                "{form:?}: the band names {:?} and stands on {kept:?}",
                band.supports[0].surface
            );
            let feet = [(1.0, 0.0), (0.0, 1.0)].map(|at| upright(joined, at));
            assert_described("glued", joined, &feet, form);
        }
    }
}

/// **A glue that would put a support where its band no longer certifies
/// refuses, naming the blend.** The other wall is nine tenths of ε off, one
/// plane with the support to the glue, and the band's fit is three tenths
/// off its round the other way already.
#[test]
fn a_glue_that_a_band_does_not_follow_refuses_and_names_the_blend() {
    let of = blended(BlendForm::Ball);
    let blended = sweep::test_support::finished("the blended block", of.body, tol());
    let near = sweep::test_support::finished("the plain block", beside(-0.9 * tol().eps()), tol());
    topo::union(&blended, &near, tol())
        .unwrap_or_else(|e| panic!("the support's own record is kept: {e:?}"));
    let refused = topo::union(&near, &blended, tol()).err();
    assert!(
        matches!(
            refused,
            Some(topo::BooleanError::OneRecordUncertified {
                source: topo::EulerOpError::BandUnrestated { error: Some(_), .. },
            })
        ),
        "{refused:?}"
    );
}

mod mut_always {
    #[test]
    fn tier_3_marks_a_fillets_edges_tangent_and_a_chamfers_transverse() {
        super::tier_3_marks_a_fillets_edges_tangent_and_a_chamfers_transverse();
    }
    #[test]
    fn each_piece_of_a_split_edge_reads_the_description() {
        super::each_piece_of_a_split_edge_reads_the_description();
    }
    #[test]
    fn a_caps_joints_and_the_demanded_description_are_the_bands() {
        super::a_caps_joints_and_the_demanded_description_are_the_bands();
    }
    #[test]
    fn a_moved_and_a_mirrored_band_still_names_its_supports() {
        super::a_moved_and_a_mirrored_band_still_names_its_supports();
    }
    #[test]
    fn a_replaced_support_leaves_its_edge_to_the_measure() {
        super::a_replaced_support_leaves_its_edge_to_the_measure();
    }
    #[test]
    fn an_offset_of_a_support_refuses_and_names_the_blend() {
        super::an_offset_of_a_support_refuses_and_names_the_blend();
    }
    #[test]
    fn a_blend_of_the_fillets_own_edges_leaves_them() {
        super::a_blend_of_the_fillets_own_edges_leaves_them();
    }
    #[test]
    fn a_band_is_restated_where_a_glue_keeps_another_record() {
        super::a_band_is_restated_where_a_glue_keeps_another_record();
    }
    #[test]
    fn a_glue_that_a_band_does_not_follow_refuses_and_names_the_blend() {
        super::a_glue_that_a_band_does_not_follow_refuses_and_names_the_blend();
    }
}

mod mut_describe {
    #[test]
    fn tier_3_marks_a_fillets_edges_tangent_and_a_chamfers_transverse() {
        super::tier_3_marks_a_fillets_edges_tangent_and_a_chamfers_transverse();
    }
    #[test]
    fn each_piece_of_a_split_edge_reads_the_description() {
        super::each_piece_of_a_split_edge_reads_the_description();
    }
    #[test]
    fn a_caps_joints_and_the_demanded_description_are_the_bands() {
        super::a_caps_joints_and_the_demanded_description_are_the_bands();
    }
    #[test]
    fn a_moved_and_a_mirrored_band_still_names_its_supports() {
        super::a_moved_and_a_mirrored_band_still_names_its_supports();
    }
    #[test]
    fn a_replaced_support_leaves_its_edge_to_the_measure() {
        super::a_replaced_support_leaves_its_edge_to_the_measure();
    }
    #[test]
    fn an_offset_of_a_support_refuses_and_names_the_blend() {
        super::an_offset_of_a_support_refuses_and_names_the_blend();
    }
    #[test]
    fn a_blend_of_the_fillets_own_edges_leaves_them() {
        super::a_blend_of_the_fillets_own_edges_leaves_them();
    }
    #[test]
    fn a_band_is_restated_where_a_glue_keeps_another_record() {
        super::a_band_is_restated_where_a_glue_keeps_another_record();
    }
    #[test]
    fn a_glue_that_a_band_does_not_follow_refuses_and_names_the_blend() {
        super::a_glue_that_a_band_does_not_follow_refuses_and_names_the_blend();
    }
}

mod mut_join {
    #[test]
    fn tier_3_marks_a_fillets_edges_tangent_and_a_chamfers_transverse() {
        super::tier_3_marks_a_fillets_edges_tangent_and_a_chamfers_transverse();
    }
    #[test]
    fn each_piece_of_a_split_edge_reads_the_description() {
        super::each_piece_of_a_split_edge_reads_the_description();
    }
    #[test]
    fn a_caps_joints_and_the_demanded_description_are_the_bands() {
        super::a_caps_joints_and_the_demanded_description_are_the_bands();
    }
    #[test]
    fn a_moved_and_a_mirrored_band_still_names_its_supports() {
        super::a_moved_and_a_mirrored_band_still_names_its_supports();
    }
    #[test]
    fn a_replaced_support_leaves_its_edge_to_the_measure() {
        super::a_replaced_support_leaves_its_edge_to_the_measure();
    }
    #[test]
    fn an_offset_of_a_support_refuses_and_names_the_blend() {
        super::an_offset_of_a_support_refuses_and_names_the_blend();
    }
    #[test]
    fn a_blend_of_the_fillets_own_edges_leaves_them() {
        super::a_blend_of_the_fillets_own_edges_leaves_them();
    }
    #[test]
    fn a_band_is_restated_where_a_glue_keeps_another_record() {
        super::a_band_is_restated_where_a_glue_keeps_another_record();
    }
    #[test]
    fn a_glue_that_a_band_does_not_follow_refuses_and_names_the_blend() {
        super::a_glue_that_a_band_does_not_follow_refuses_and_names_the_blend();
    }
}

mod mut_joints {
    #[test]
    fn tier_3_marks_a_fillets_edges_tangent_and_a_chamfers_transverse() {
        super::tier_3_marks_a_fillets_edges_tangent_and_a_chamfers_transverse();
    }
    #[test]
    fn each_piece_of_a_split_edge_reads_the_description() {
        super::each_piece_of_a_split_edge_reads_the_description();
    }
    #[test]
    fn a_caps_joints_and_the_demanded_description_are_the_bands() {
        super::a_caps_joints_and_the_demanded_description_are_the_bands();
    }
    #[test]
    fn a_moved_and_a_mirrored_band_still_names_its_supports() {
        super::a_moved_and_a_mirrored_band_still_names_its_supports();
    }
    #[test]
    fn a_replaced_support_leaves_its_edge_to_the_measure() {
        super::a_replaced_support_leaves_its_edge_to_the_measure();
    }
    #[test]
    fn an_offset_of_a_support_refuses_and_names_the_blend() {
        super::an_offset_of_a_support_refuses_and_names_the_blend();
    }
    #[test]
    fn a_blend_of_the_fillets_own_edges_leaves_them() {
        super::a_blend_of_the_fillets_own_edges_leaves_them();
    }
    #[test]
    fn a_band_is_restated_where_a_glue_keeps_another_record() {
        super::a_band_is_restated_where_a_glue_keeps_another_record();
    }
    #[test]
    fn a_glue_that_a_band_does_not_follow_refuses_and_names_the_blend() {
        super::a_glue_that_a_band_does_not_follow_refuses_and_names_the_blend();
    }
}

mod mut_glue {
    #[test]
    fn tier_3_marks_a_fillets_edges_tangent_and_a_chamfers_transverse() {
        super::tier_3_marks_a_fillets_edges_tangent_and_a_chamfers_transverse();
    }
    #[test]
    fn each_piece_of_a_split_edge_reads_the_description() {
        super::each_piece_of_a_split_edge_reads_the_description();
    }
    #[test]
    fn a_caps_joints_and_the_demanded_description_are_the_bands() {
        super::a_caps_joints_and_the_demanded_description_are_the_bands();
    }
    #[test]
    fn a_moved_and_a_mirrored_band_still_names_its_supports() {
        super::a_moved_and_a_mirrored_band_still_names_its_supports();
    }
    #[test]
    fn a_replaced_support_leaves_its_edge_to_the_measure() {
        super::a_replaced_support_leaves_its_edge_to_the_measure();
    }
    #[test]
    fn an_offset_of_a_support_refuses_and_names_the_blend() {
        super::an_offset_of_a_support_refuses_and_names_the_blend();
    }
    #[test]
    fn a_blend_of_the_fillets_own_edges_leaves_them() {
        super::a_blend_of_the_fillets_own_edges_leaves_them();
    }
    #[test]
    fn a_band_is_restated_where_a_glue_keeps_another_record() {
        super::a_band_is_restated_where_a_glue_keeps_another_record();
    }
    #[test]
    fn a_glue_that_a_band_does_not_follow_refuses_and_names_the_blend() {
        super::a_glue_that_a_band_does_not_follow_refuses_and_names_the_blend();
    }
}

mod mut_support {
    #[test]
    fn tier_3_marks_a_fillets_edges_tangent_and_a_chamfers_transverse() {
        super::tier_3_marks_a_fillets_edges_tangent_and_a_chamfers_transverse();
    }
    #[test]
    fn each_piece_of_a_split_edge_reads_the_description() {
        super::each_piece_of_a_split_edge_reads_the_description();
    }
    #[test]
    fn a_caps_joints_and_the_demanded_description_are_the_bands() {
        super::a_caps_joints_and_the_demanded_description_are_the_bands();
    }
    #[test]
    fn a_moved_and_a_mirrored_band_still_names_its_supports() {
        super::a_moved_and_a_mirrored_band_still_names_its_supports();
    }
    #[test]
    fn a_replaced_support_leaves_its_edge_to_the_measure() {
        super::a_replaced_support_leaves_its_edge_to_the_measure();
    }
    #[test]
    fn an_offset_of_a_support_refuses_and_names_the_blend() {
        super::an_offset_of_a_support_refuses_and_names_the_blend();
    }
    #[test]
    fn a_blend_of_the_fillets_own_edges_leaves_them() {
        super::a_blend_of_the_fillets_own_edges_leaves_them();
    }
    #[test]
    fn a_band_is_restated_where_a_glue_keeps_another_record() {
        super::a_band_is_restated_where_a_glue_keeps_another_record();
    }
    #[test]
    fn a_glue_that_a_band_does_not_follow_refuses_and_names_the_blend() {
        super::a_glue_that_a_band_does_not_follow_refuses_and_names_the_blend();
    }
}

mod mut_demand {
    #[test]
    fn tier_3_marks_a_fillets_edges_tangent_and_a_chamfers_transverse() {
        super::tier_3_marks_a_fillets_edges_tangent_and_a_chamfers_transverse();
    }
    #[test]
    fn each_piece_of_a_split_edge_reads_the_description() {
        super::each_piece_of_a_split_edge_reads_the_description();
    }
    #[test]
    fn a_caps_joints_and_the_demanded_description_are_the_bands() {
        super::a_caps_joints_and_the_demanded_description_are_the_bands();
    }
    #[test]
    fn a_moved_and_a_mirrored_band_still_names_its_supports() {
        super::a_moved_and_a_mirrored_band_still_names_its_supports();
    }
    #[test]
    fn a_replaced_support_leaves_its_edge_to_the_measure() {
        super::a_replaced_support_leaves_its_edge_to_the_measure();
    }
    #[test]
    fn an_offset_of_a_support_refuses_and_names_the_blend() {
        super::an_offset_of_a_support_refuses_and_names_the_blend();
    }
    #[test]
    fn a_blend_of_the_fillets_own_edges_leaves_them() {
        super::a_blend_of_the_fillets_own_edges_leaves_them();
    }
    #[test]
    fn a_band_is_restated_where_a_glue_keeps_another_record() {
        super::a_band_is_restated_where_a_glue_keeps_another_record();
    }
    #[test]
    fn a_glue_that_a_band_does_not_follow_refuses_and_names_the_blend() {
        super::a_glue_that_a_band_does_not_follow_refuses_and_names_the_blend();
    }
}
