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
//! normals there turn. Measured, those faces can read smooth too, and the
//! class then carries the margin it was decided on. A tangency that is
//! stated carries none, which is how these rows tell the two apart.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{
    ApproxWindow, BlendDescription, BlendForm, BlendSupport, Curve3, NormalSide, NurbsSurface,
    Surface, SurfaceDescription, SurfaceSpec,
};
use geom_brep::nurbs_iso::boundary_iso_u;
use geom_brep::{
    BandRow, BlendFoot, CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve,
    Structural, SurfacePair, WedgeVerdict,
};
use geom_core::spline::KnotVector;
use geom_core::{Arc2, Band, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3, WorkAllowance};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::construction::{Construct as _, FaceSurface, Rechart, Redescription};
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
    block_past(form, &[])
}

/// [`block`], its outline running through `past` on its way from the first
/// foot to `(3, 0)`.
fn block_past(form: BlendForm, past: &[(f64, f64)]) -> Body<f64> {
    let p = Point2::new;
    let across = match form {
        BlendForm::Ball => Segment::Arc(Arc2 {
            centre: p(1.0, 1.0),
            radius: 1.0,
            sweep: std::f64::consts::FRAC_PI_2,
        }),
        BlendForm::Chamfer => Segment::Line,
    };
    let mut corners = vec![(p(1.0, 0.0), Segment::Line)];
    corners.extend(past.iter().map(|&(x, y)| (p(x, y), Segment::Line)));
    corners.extend([
        (p(3.0, 0.0), Segment::Line),
        (p(3.0, 3.0), Segment::Line),
        (p(0.0, 3.0), Segment::Line),
        (p(0.0, 1.0), across),
    ]);
    let outline = RawLoop::new(corners);
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, 0.0));
    let profile = Profile::new(plane, vec![outline]).validate(tol()).unwrap();
    let extrusion = Extrusion::Distance {
        depth: 1.0,
        side: ExtrudeSide::Along,
        slide: None,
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
    blended_on(block(form), form, by)
}

fn blended_on(mut body: Body<f64>, form: BlendForm, by: Fit) -> Blended {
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
            (iso.reversed(), -1.0, 0.0)
        };
        // The band's own column at that height, run as the edge is.
        let run = if start.x > 0.5 { 1.0 } else { -1.0 };
        let image = Pcurve::iso_line_for_tests([start.z.round(), 0.0], [0.0, run]).unwrap();
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart_image(key, image),
            carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(carrier))),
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
            carrier: geom_brep::StatedCurve::new(Curve3::line(start, UnitVec3::exact_z())),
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

/// Whether `read` is a tangency taken from a band's description, which no
/// margin decided.
fn is_stated_touch(read: &WedgeVerdict) -> bool {
    matches!(read, WedgeVerdict::Seam { margin: None, .. })
}

/// Each of `edges` reads as `form` says.
fn assert_described(what: &str, body: &Body<f64>, edges: &[EdgeKey], form: BlendForm) {
    for &edge in edges {
        let read = wedge(body, edge);
        let as_described = match form {
            BlendForm::Ball => is_stated_touch(&read),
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
        let axis = UnitVec3::along(Vec3::new(0.3, -0.5, 0.8));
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
        is_stated_touch(&again),
        "a second record of the support: {again:?}"
    );
    wear(0.01 * tol().eps());
    assert!(
        !is_stated_touch(&wedge(&of.body, first)),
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
                let refused =
                    topo::replace_face_offset(&mut of.body, support, d, tol(), WorkAllowance::ONE);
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
        topo::replace_face_offset(&mut of.body, far, -0.1, tol(), WorkAllowance::ONE)
            .unwrap_or_else(|e| panic!("{form:?}: the far wall moves: {e:?}"));
        assert_described("the far wall moved", &of.body, &of.feet, form);
    }
}

/// **A face on a support's plane that the blend does not meet moves
/// freely**: past a notch the wall `y = 0` goes on as another face, on a
/// record with the support's own numbers.
#[test]
fn a_separate_face_on_a_supports_plane_moves() {
    let notch = [(1.5, 0.0), (1.5, 0.5), (2.0, 0.5), (2.0, 0.0)];
    for form in FORMS {
        let mut of = blended_on(block_past(form, &notch), form, Fit::Hand);
        let support = support_of(&of, of.feet[0]);
        let surface = of.body.face_surface(support).unwrap().clone();
        let past = faces_of(&of.body, upright(&of.body, (2.0, 0.0)))
            .into_iter()
            .find(|&f| faces_of(&of.body, upright(&of.body, (3.0, 0.0))).contains(&f))
            .expect("the wall past the notch");
        assert_ne!(past, support);
        let sense = of.body.get_face(past).unwrap().sense;
        let charts = vec![Rechart::new(surface, past, sense)];
        let carried = of.body.carried_redescriptions(&charts).unwrap();
        let carried = Redescription::keeping_curves(carried);
        of.body
            .set_face_surfaces_describing(charts, &carried, tol())
            .unwrap();
        topo::mint_pcurves(&mut of.body, tol()).unwrap();
        topo::replace_face_offset(&mut of.body, past, -0.1, tol(), WorkAllowance::ONE)
            .unwrap_or_else(|e| panic!("{form:?}: the wall past the notch moves: {e:?}"));
        assert_described("the wall past the notch moved", &of.body, &of.feet, form);
        let refused =
            topo::replace_face_offset(&mut of.body, support, -0.1, tol(), WorkAllowance::ONE);
        assert!(
            matches!(refused, Err(topo::ReplaceFaceError::BlendSupport { face, .. }) if face == support),
            "{form:?}: {refused:?}"
        );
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
        slide: None,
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

/// **A glue asks the description, and not how the foot is stored.** The
/// foot on the wall `y = 0` stated as the band's own chart row, the edge is
/// measured, and the wall is the band's support all the same: a glue that
/// moves it restates the chamfer's band. The ball's edge has no class by
/// measure, so its body refuses either way round, before any glue.
#[test]
fn a_glue_restates_a_band_whose_foot_is_stored_as_its_chart_row() {
    let same = |a: &Surface<f64>, b: &Surface<f64>| a.same_values(b, |x, y| x == y);
    let plain = sweep::test_support::finished("the plain block", beside(0.0), tol());
    for form in FORMS {
        let mut of = blended_by(form, Fit::Kernel);
        let key = of.body.get_face(of.band).unwrap().surface;
        let edge = of.feet[0];
        let [start, _] = ends(&of.body, edge);
        assert!(start.y.abs() < 1e-6, "the foot on y = 0");
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart_image(key, BlendFoot::First.image()),
            carrier: geom_brep::StatedCurve::new(Curve3::line(start, UnitVec3::exact_z())),
            param_start: 0.0,
            param_end: 1.0,
        };
        of.body.set_edge_curve(edge, spec, tol()).unwrap();
        topo::mint_pcurves(&mut of.body, tol()).unwrap();
        let blended = sweep::test_support::finished("the blended block", of.body, tol());
        for (a, b) in [(&blended, &plain), (&plain, &blended)] {
            let joined = match (form, topo::union(a, b, tol())) {
                (BlendForm::Chamfer, Ok(joined)) => joined,
                (BlendForm::Ball, Err(topo::BooleanError::Escalated { .. })) => continue,
                (_, other) => panic!("{form:?}: {:?}", other.map(|_| "joined")),
            };
            let joined = &joined.body().unwrap().body;
            let kept = front(joined);
            assert!(same(&kept, &front(a)), "the first operand's record is kept");
            let band = joined
                .faces()
                .find_map(|(f, _)| joined.face_surface(f).unwrap().blend())
                .expect("the band");
            assert!(same(&band.supports[0].surface, &kept), "{form:?}");
        }
    }
}

/// **A door that changes a support's surface and restates no band refuses,
/// naming the blend**, though the surface it hands the face is the same
/// plane in another frame.
#[test]
fn a_support_given_another_surface_refuses_and_names_the_blend() {
    for form in FORMS {
        let of = blended(form);
        let support = support_of(&of, of.feet[0]);
        let sense = of.body.get_face(support).unwrap().sense;
        let Surface::Plane { frame } = of.body.face_surface(support).unwrap().clone() else {
            panic!("a plane")
        };
        let along = |by: f64| Surface::Plane {
            frame: geom::Frame::new(
                frame.origin() + frame.u_ref() * by,
                frame.axis(),
                frame.u_ref(),
            ),
        };
        let names = |refused: Option<topo::EulerOpError>| {
            assert!(
                matches!(
                    refused,
                    Some(topo::EulerOpError::BandUnrestated { band, support: s, why: topo::BandUnrestated::NotAsked })
                        if band == of.band && s == support
                ),
                "{form:?}: {refused:?}"
            );
        };
        let mut body = of.body.clone();
        let describing = |body: &mut Body<f64>, by| {
            let charts = vec![Rechart::new(along(by), support, sense)];
            let carried = body.carried_redescriptions(&charts).unwrap();
            let carried = Redescription::keeping_curves(carried);
            body.set_face_surfaces_describing(charts, &carried, tol())
        };
        names(describing(&mut body, 0.5).err());
        names(
            body.set_face_surface(
                support,
                FaceSurface::New {
                    surface: along(0.5),
                    sense,
                },
            )
            .err(),
        );
        describing(&mut body, 0.0)
            .unwrap_or_else(|e| panic!("{form:?}: a second record of the support: {e:?}"));
    }
}

/// **The doors that move several faces at once, and the draft, ask the
/// same**: a support named without its band refuses, naming the blend,
/// before any other precondition.
#[test]
fn every_door_that_moves_a_support_names_the_blend() {
    for form in FORMS {
        let of = blended(form);
        let wall = support_of(&of, of.feet[0]);
        let moves = [topo::ChartMove {
            faces: vec![wall],
            distance: 0.1,
        }];
        let names = |what: &str, refused: Option<topo::ReplaceFaceError<f64>>| {
            assert!(
                matches!(
                    refused,
                    Some(topo::ReplaceFaceError::BlendSupport { face, band })
                        if face == wall && band == of.band
                ),
                "{what}, {form:?}: {refused:?}"
            );
        };
        let mut body = of.body.clone();
        names(
            "planes",
            topo::offset_planes_together(&mut body, &moves, band(), tol()).err(),
        );
        names(
            "charts",
            topo::offset_charts_together(&mut body, &moves, band(), tol()).err(),
        );
        names(
            "surfaces",
            topo::offset_surfaces_together(&mut body, &moves, band(), tol(), WorkAllowance::ONE)
                .err(),
        );
        let draft = topo::Draft {
            pull: UnitVec3::exact_z(),
            neutral: topo::NeutralPlane {
                origin: Point3::new(0.0, 0.0, 0.0),
                normal: UnitVec3::exact_z(),
            },
            angle: geom_core::Angle::radians(0.05),
        };
        let finished = sweep::test_support::finished("the blended block", of.body.clone(), tol());
        let refused = topo::draft_faces(&finished, &[wall], draft, tol()).err();
        assert!(
            matches!(
                refused,
                Some(topo::DraftError::BlendSupport { wall: w, band })
                    if w == wall && band == of.band
            ),
            "{form:?}: {refused:?}"
        );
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
                source: topo::EulerOpError::BandUnrestated {
                    why: topo::BandUnrestated::Uncertified { .. },
                    ..
                },
            })
        ),
        "{refused:?}"
    );
}
