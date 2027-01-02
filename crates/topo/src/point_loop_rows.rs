//! **What a loop with no extent means to a question about a face's
//! region** ([`crate::live`]'s module docs), on every surface kind: as
//! the outer loop, every area reader refuses the face; as a ring, every
//! one reads the face as it reads it without the ring, and the ring's
//! point as a point of its boundary.

#![allow(clippy::unwrap_used, clippy::panic)]

use crate::construction::{FaceSurface, MefSite, MevSite, NewVertexSide};
use crate::contain::{
    ContainError, CurvedPlacement, FaceContainment, contfp, loop_placement, placement_unheld,
};
use crate::entity::LoopBoundary;
use crate::loop_winding::{LoopWinding, Unwound};
use crate::null::{CurveGeom, NoCarrier};
use crate::pcurves::{LiftGap, RingPlacementError};
use crate::spline_region::rows::{rect, sheet, twisted};
use crate::{Body, FaceKey, HalfEdgeKey, LoopKey, NoOutline, PointInLoopError};
use geom::Surface;
use geom_core::{Band, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn frame() -> geom::Frame<f64> {
    geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
}

/// The shapes of a loop that is one point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Shape {
    LoneVertex,
    NullEdge,
    /// Two null edges fanned at one vertex.
    NullStar,
    /// One null joint.
    Joint,
}

pub(crate) const SHAPES: [Shape; 4] = [
    Shape::LoneVertex,
    Shape::NullEdge,
    Shape::NullStar,
    Shape::Joint,
];

/// The lone-vertex loop `lp` grown into `shape`.
pub(crate) fn grow(body: &mut Body<f64>, lp: LoopKey, shape: Shape) {
    if shape == Shape::LoneVertex {
        return;
    }
    let first = body
        .mev_null(MevSite::Lone { r#loop: lp }, NewVertexSide::Above)
        .unwrap();
    if shape == Shape::NullStar {
        let site = MevSite::Fan {
            he1: first.he_plus,
            he2: first.he_plus,
        };
        body.mev_null(site, NewVertexSide::Above).unwrap();
    }
    if shape == Shape::Joint {
        let curve = body.edges[first.edge].curve;
        body.curves[curve] = CurveGeom::NoCarrier(NoCarrier::Joint);
    }
}

/// The vertex loop `lp` starts at.
fn first_vertex(body: &Body<f64>, lp: LoopKey) -> crate::VertexKey {
    match body.loops[lp].boundary {
        LoopBoundary::Empty { vertex } => vertex,
        LoopBoundary::Cycle { first } => body.half_edges[first].start,
    }
}

/// A surface kind's name, a surface of it, a point on it, and another
/// away from it.
type Carried = (&'static str, Surface<f64>, [Point3<f64>; 2]);

/// A surface of each kind.
fn carriers() -> Vec<Carried> {
    let tol = Tol::witness();
    let unit = geom::Radius::fixture(1.0, tol);
    let slope = 0.5_f64.tan();
    let chart = twisted(0.6);
    let p = Point3::new;
    vec![
        (
            "plane",
            Surface::Plane { frame: frame() },
            [p(1.0, 0.0, 0.0), p(0.2, 0.3, 0.0)],
        ),
        (
            "cylinder",
            Surface::Cylinder {
                frame: frame(),
                radius: unit,
            },
            [p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.4)],
        ),
        (
            "elliptic cylinder",
            Surface::EllipticCylinder {
                frame: frame(),
                section: geom::SectionAxes::fixture(1.0, 0.5, geom_core::Tol::witness()),
            },
            [p(1.0, 0.0, 0.0), p(0.0, 0.5, 0.4)],
        ),
        (
            "cone",
            Surface::Cone(geom::Cone::at_apex(
                frame(),
                geom::ConeSlope::fixture_half_angle(0.5),
            )),
            [p(slope, 0.0, 1.0), p(0.0, 2.0 * slope, 2.0)],
        ),
        (
            "sphere",
            Surface::Sphere {
                frame: frame(),
                radius: unit,
            },
            [p(1.0, 0.0, 0.0), p(0.6, 0.8, 0.0)],
        ),
        (
            "torus",
            Surface::Torus {
                frame: frame(),
                ring: geom::RingTorus::fixture(2.0, 0.5, tol),
            },
            [p(2.5, 0.0, 0.0), p(0.0, 2.5, 0.0)],
        ),
        (
            "spline",
            Surface::Nurbs(std::sync::Arc::new(chart.clone())),
            [chart.eval(0.3, 0.3), chart.eval(0.5, 0.5)],
        ),
    ]
}

/// A face on `surface` whose outer loop is the lone vertex `at`.
fn seeded(surface: &Surface<f64>, at: Point3<f64>) -> (Body<f64>, FaceKey, LoopKey) {
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(at, geom_brep::FaceSense::ALONG).unwrap();
    let surface = FaceSurface::New {
        surface: surface.clone(),
        sense: geom_brep::FaceSense::ALONG,
    };
    body.set_face_surface(seed.face, surface).unwrap();
    (body, seed.face, seed.r#loop)
}

/// The one half-edge of loop `lp`, a self-loop's.
fn only_half(body: &Body<f64>, lp: LoopKey) -> HalfEdgeKey {
    match body.loop_halves(lp).unwrap()[..] {
        [he] => he,
        ref many => panic!("a self-loop's loop holds one half, got {many:?}"),
    }
}

/// Every area reader refuses `face`, which loop `lp` leaves with no
/// outline (`undescribed` its half of a self-loop with no curve, if that
/// is why): at its vertex's own point `at` and at `far` alike.
fn refused_by_every_area_reader(
    what: &str,
    body: &Body<f64>,
    (face, lp, undescribed): (FaceKey, LoopKey, Option<HalfEdgeKey>),
    [at, far]: [Point3<f64>; 2],
) {
    let no = NoOutline {
        face,
        r#loop: lp,
        vertex: first_vertex(body, lp),
        undescribed,
    };
    let view = body.proven_face(face);
    assert_eq!(view.area_loops().err(), Some(no), "{what}: the facet");
    let refusal = crate::solid_contain::no_outline(no);
    assert_eq!(
        crate::region::boundary::<crate::read_as::AsStored, _>(body, face, &[]).err(),
        Some(refusal.clone()),
        "{what}: the region gather"
    );
    assert!(
        matches!(
            crate::props::face_tips(view),
            Err(crate::MassPropsError::NoOutline(n)) if n == no
        ),
        "{what}: the measure"
    );
    assert!(
        matches!(crate::props::seam_region(body, face), Ok(None)),
        "{what}: the seam region is unread"
    );
    // The loop's half that has no curve is what a lift lacks.
    assert_eq!(
        body.face_lift(face, band()).err(),
        Some(
            undescribed.map_or(RingPlacementError::OuterEmpty, |half_edge| {
                RingPlacementError::Gap(LiftGap { half_edge })
            })
        ),
        "{what}: the lift"
    );
    for q in [at, far] {
        assert_eq!(
            placement_unheld(body, face, q, band()).err(),
            Some(ContainError::EmptyLoop(lp)),
            "{what}: the face door at {q:?}"
        );
    }
    match view.surface().unwrap() {
        Surface::Plane { frame } => {
            for q in [at, far] {
                let up = frame.axis();
                assert_eq!(
                    crate::solid_contain::point_in_face(body, face, up, q, band()),
                    Err(refusal.clone()),
                    "{what}: the ray walk at {q:?}"
                );
                assert_eq!(
                    crate::point_in_loop(body, lp, *frame, q, band()),
                    Err(PointInLoopError::LoneLoop { r#loop: lp }),
                    "{what}: the loop alone at {q:?}"
                );
                assert_eq!(
                    loop_placement(body, lp, up, q, band()),
                    Err(ContainError::EmptyLoop(lp)),
                    "{what}: the loop's own placement at {q:?}"
                );
            }
            let unwound = match undescribed {
                Some(_) => LoopWinding::Unsupported(Unwound::Undescribed),
                None => LoopWinding::EnclosesNothing,
            };
            assert_eq!(
                body.planar_loop_winding(lp, frame.axis(), band()),
                unwound,
                "{what}: the winding"
            );
        }
        Surface::Nurbs(chart) => {
            let cells = crate::spline_trim::bezier_cells(chart).unwrap();
            assert!(
                crate::spline_trim::Trim::of(body, face, chart, &cells, 1000, band()).is_none(),
                "{what}: the spline trim"
            );
            assert_eq!(
                crate::spline_trim::chart_side(body, face, band()),
                Err(crate::spline_trim::ChartSideUnread::NoOutline),
                "{what}: the spline chart's side"
            );
        }
        _ => {}
    }
    // A face that may be all of its surface is covered by nothing short
    // of it: no cover where the carrier is unbounded, and the carrier's
    // elsewhere, which holds the far point.
    let cover = crate::cover::face_cover(body, face, band());
    match view.surface().unwrap() {
        Surface::Plane { .. }
        | Surface::Cylinder { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Cone(_) => assert!(
            matches!(&cover, Err(why) if why
                .carrier()
                .unwrap()
                .unknowns()
                .iter()
                .all(|&(_, unknown)| unknown == geom::cover::Unknown::Unbounded)),
            "{what}: an unbounded face has no cover, got {cover:?}"
        ),
        _ => {
            let near = cover
                .unwrap()
                .distance_range(&geom::cover::Site::Point(far))
                .0;
            assert!(near <= 1e-9, "{what}: the cover stands {near} off a point");
        }
    }
}

/// **An outer loop that is one point leaves its face with no outline**, on
/// every surface kind, whether the point is a lone vertex or placeholders
/// alone. Red where a cycle of placeholders is read as an outline: the
/// plane then answers `Out`, the sphere `In`, and a ruled face's cover is
/// the one point.
#[test]
fn an_outer_point_loop_is_refused_by_every_area_reader_on_every_surface() {
    for (kind, surface, points) in carriers() {
        for shape in SHAPES {
            let (mut body, face, lp) = seeded(&surface, points[0]);
            grow(&mut body, lp, shape);
            let what = format!("{kind}, {shape:?}");
            refused_by_every_area_reader(&what, &body, (face, lp, None), points);
        }
    }
}

/// **A self-loop whose curve has not arrived leaves its face with no
/// outline**: it splits the face in two on one vertex, one side of it all
/// of the surface and the other nothing, and says of neither which it is.
#[test]
fn an_undescribed_outer_self_loop_is_refused_by_every_area_reader() {
    for (kind, surface, points) in carriers() {
        let (mut body, face, lp) = seeded(&surface, points[0]);
        let made = body
            .mef_chord(MefSite::Lone { r#loop: lp }, Tol::witness())
            .unwrap();
        for face in [face, made.face] {
            let outer = body.faces[face].outer;
            let what = format!("{kind}, a side of a self-loop");
            refused_by_every_area_reader(
                &what,
                &body,
                (face, outer, Some(only_half(&body, outer))),
                points,
            );
        }
    }
}

/// `face` of `body` with a lone-vertex ring at `at`, a point of it.
pub(crate) fn ringed<T: geom_core::Decide>(
    body: &mut Body<T>,
    face: FaceKey,
    at: Point3<T>,
) -> LoopKey {
    let he = body.proven_face(face).half_edges()[0];
    let strut = body
        .mev_null(MevSite::Fan { he1: he, he2: he }, NewVertexSide::Above)
        .unwrap();
    let ring = body.kemr(strut.he_plus, strut.he_minus).unwrap().ring;
    let point = body.add_point(at);
    body.get_vertex_mut(strut.vertex).unwrap().point = point;
    ring
}

/// A surface kind's name, a face of it with an outline, and two points
/// inside the face.
type Outlined = (&'static str, Body<f64>, FaceKey, [Point3<f64>; 2]);

/// A face with an outline of each kind.
fn outlined() -> Vec<Outlined> {
    use crate::test_support_fixtures as fixtures;
    let tol = Tol::witness();
    let p = Point3::new;
    let mut faces = Vec::new();

    let mut body = Body::new();
    let square = [
        p(0.0, 0.0, 0.0),
        p(1.0, 0.0, 0.0),
        p(1.0, 1.0, 0.0),
        p(0.0, 1.0, 0.0),
    ];
    let seed = body.mvfs(square[0], geom_brep::FaceSense::ALONG).unwrap();
    let mut site = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let (mut start, mut last) = (None, None);
    for corner in &square[1..] {
        let made = body.mev_line(site, *corner, tol).unwrap();
        start.get_or_insert(made.he_plus);
        last = Some(made.he_minus);
        site = MevSite::Fan {
            he1: made.he_minus,
            he2: made.he_minus,
        };
    }
    let made = body
        .mef_chord(
            MefSite::Chords {
                he1: last.unwrap(),
                he2: start.unwrap(),
            },
            tol,
        )
        .unwrap();
    body.set_face_surface(
        made.face,
        FaceSurface::New {
            surface: Surface::Plane { frame: frame() },
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    faces.push((
        "plane",
        body,
        made.face,
        [p(0.5, 0.5, 0.0), p(0.2, 0.7, 0.0)],
    ));

    let mut body = Body::new();
    let (face, _) = fixtures::unit_cyl_sheet(
        &mut body,
        None,
        (0.2, 1.6),
        (0.0, 1.0),
        geom_brep::FaceSense::AGAINST,
        tol,
    );
    let on = |u: f64, z| p(u.cos(), u.sin(), z);
    faces.push(("cylinder", body, face, [on(0.9, 0.3), on(1.2, 0.7)]));

    let (body, face) = fixtures::cone_cap(0.5, 1.0, tol);
    let on = |u: f64, z: f64| p(z * 0.5_f64.tan() * u.cos(), z * 0.5_f64.tan() * u.sin(), z);
    faces.push(("cone", body, face, [on(0.9, 0.3), on(1.2, 0.7)]));

    // A cap off its chart's poles, whose rim closes in the chart.
    let across = geom::Frame::new(Point3::origin(), Vec3::unit_x(), -Vec3::unit_z());
    let (body, face) = fixtures::sphere_cap_framed(-0.5, across, tol);
    faces.push(("sphere", body, face, [p(0.6, 0.0, -0.8), p(0.0, 0.8, -0.6)]));

    // A quarter of the torus's outer side, a rectangle in its chart, whose
    // cover is short of its carrier's through its chart window.
    let quarter = [(0.0, -0.8), (1.5, -0.8), (1.5, 0.8), (0.0, 0.8)];
    let (mut body, face) =
        crate::boolean::section_cert::section_cert_rows::torus_sheet((2.0, 0.5), &quarter);
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    let on = |u: f64, t: f64| {
        let rho = 2.0 + 0.5 * t.cos();
        p(rho * u.cos(), rho * u.sin(), 0.5 * t.sin())
    };
    faces.push(("torus", body, face, [on(0.6, 0.2), on(1.0, -0.3)]));

    let chart = twisted(0.6);
    let (body, face) = sheet(&chart, &rect((0.25, 0.75), (0.25, 0.75)));
    let inside = [chart.eval(0.4, 0.6), chart.eval(0.55, 0.45)];
    faces.push(("spline", body, face, inside));
    faces
}

/// **A ring that is one point bounds no area**, on every surface kind,
/// whether the point is a lone vertex or placeholders alone: the face
/// keeps its outline and its placement of every other point, its cover
/// still holds it, and the ring's point is a vertex of its boundary.
#[test]
fn a_point_ring_is_a_boundary_point_that_bounds_no_area_on_every_surface() {
    for (kind, bare, face, [at, far]) in outlined() {
        assert_eq!(
            placement_unheld(&bare, face, at, band()).unwrap().0,
            CurvedPlacement::Trim(Some(FaceContainment::In)),
            "{kind}: the premise, the ring's point inside the bare face"
        );
        for shape in SHAPES {
            let what = format!("{kind}, {shape:?}");
            let mut body = bare.clone();
            let ring = ringed(&mut body, face, at);
            grow(&mut body, ring, shape);

            let area = body.proven_face(face).area_loops().unwrap();
            assert_eq!(area.rings().count(), 0, "{what}: no ring bounds area");
            let [held] = area.point_rings() else {
                panic!("{what}: one point ring, got {:?}", area.point_rings())
            };
            let vertices = match shape {
                Shape::LoneVertex => 1,
                Shape::NullEdge | Shape::Joint => 2,
                Shape::NullStar => 4,
            };
            assert_eq!(
                (held.r#loop, held.vertices.len()),
                (ring, vertices),
                "{what}: the ring and a start for each step of its walk"
            );
            assert!(held.point.equals_exactly(at), "{what}: its point");

            assert_eq!(
                body.face_lift(face, band()).map(|lift| lift.rings().len()),
                bare.face_lift(face, band()).map(|lift| lift.rings().len()),
                "{what}: the ring has no lift to place"
            );
            let place = |q| placement_unheld(&body, face, q, band()).unwrap().0;
            assert_eq!(
                place(at),
                CurvedPlacement::Trim(Some(FaceContainment::OnVertex(first_vertex(&body, ring)))),
                "{what}: the ring's point"
            );
            assert_eq!(
                place(far),
                CurvedPlacement::Trim(Some(FaceContainment::In)),
                "{what}: a point beside the ring"
            );
            if let Ok(&Surface::Plane { frame }) = body.proven_face(face).surface() {
                let up = frame.axis();
                let hit = |q| crate::solid_contain::point_in_face(&body, face, up, q, band());
                assert_eq!(hit(at), Ok(None), "{what}: a ray through the ring grazes");
                assert_eq!(hit(far), Ok(Some(true)), "{what}: a ray beside it");
                assert_eq!(
                    contfp(&body, face, up, Point3::new(1.5, 0.5, 0.0), band()),
                    Ok(FaceContainment::Out),
                    "{what}: a point off the face"
                );
                assert_eq!(
                    body.planar_loop_winding(ring, up, band()),
                    LoopWinding::EnclosesNothing,
                    "{what}: the ring winds nothing"
                );
            }
            if kind == "spline" {
                let side = |body| crate::spline_trim::chart_side(body, face, band());
                assert_eq!(side(&body), side(&bare), "{what}: the chart's side");
                assert!(side(&bare).is_ok(), "the premise: the bare face's is read");
            }
            let covered = |body: &Body<f64>| {
                let cover = crate::cover::face_cover(body, face, band()).unwrap();
                [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()]
                    .map(|d| cover.range_along(Point3::origin(), d))
            };
            if kind == "torus" {
                let [(lo, _), ..] = covered(&bare);
                assert!(lo > -0.1, "the premise: the window bounds the cover, {lo}");
            }
            for ((lo, hi), (bare_lo, bare_hi)) in covered(&body).into_iter().zip(covered(&bare)) {
                assert!(
                    (bare_lo - lo).abs() <= 1e-9 && (hi - bare_hi).abs() <= 1e-9,
                    "{what}: the cover runs [{lo}, {hi}], the bare face's [{bare_lo}, {bare_hi}]"
                );
            }
        }
    }
}

/// **A ring whose curve has not arrived is no point ring**: it will cut a
/// hole, so the face's outline is not drawn, and every area reader
/// refuses the face naming the ring. Red where the ring is stepped over,
/// which drops the hole.
#[test]
fn an_undescribed_ring_is_refused_by_every_area_reader() {
    for (kind, mut body, face, points) in outlined() {
        let ring = ringed(&mut body, face, points[0]);
        body.mef_chord(MefSite::Lone { r#loop: ring }, Tol::witness())
            .unwrap();
        let half_edge = only_half(&body, ring);
        let no = body.proven_face(face).area_loops().err();
        assert_eq!(
            no.map(|no| (no.face, no.r#loop, no.undescribed)),
            Some((face, ring, Some(half_edge))),
            "{kind}: the facet"
        );
        assert_eq!(
            body.face_lift(face, band()).err(),
            Some(RingPlacementError::Gap(LiftGap { half_edge })),
            "{kind}: the lift names the half-edge, not the outer loop"
        );
        assert!(
            !crate::null::is_placeholder(&body, body.half_edges[half_edge].edge),
            "{kind}: a self-loop not drawn yet is no copy of a vertex"
        );
        assert!(
            matches!(crate::props::seam_region(&body, face), Ok(None)),
            "{kind}: the seam region is unread"
        );
        for q in points {
            assert_eq!(
                placement_unheld(&body, face, q, band()).err(),
                Some(ContainError::EmptyLoop(ring)),
                "{kind}: the face door"
            );
        }
        assert!(
            crate::region::boundary::<crate::read_as::AsStored, _>(&body, face, &[]).is_err(),
            "{kind}: the region gather"
        );
    }
}

/// **A ring whose null edge has parted is a gap, not a point**, on every
/// surface kind: its two ends sit on two points, so the ring has extent
/// that no carrier states, and a reader refuses it. Red where parted ends
/// are read as one point, which drops the gap with no word of it.
#[test]
fn a_ring_of_a_parted_null_edge_is_a_gap_and_no_point_ring() {
    for (kind, bare, face, [at, far]) in outlined() {
        for shape in [Shape::NullEdge, Shape::Joint] {
            let what = format!("{kind}, {shape:?}");
            let mut body = bare.clone();
            let ring = ringed(&mut body, face, at);
            grow(&mut body, ring, shape);
            let away = body.add_point(far);
            let moved = first_vertex(&body, ring);
            body.get_vertex_mut(moved).unwrap().point = away;

            let area = body.proven_face(face).area_loops().unwrap();
            assert!(area.point_rings().is_empty(), "{what}: no point ring");
            assert_eq!(
                area.rings().map(|(_, lp)| lp.key()).collect::<Vec<_>>(),
                [ring],
                "{what}: a ring with extent"
            );
            assert!(
                body.face_lift(face, band()).is_err(),
                "{what}: the lift refuses the gap"
            );
            assert!(
                !matches!(
                    crate::region::boundary::<crate::read_as::AsStored, _>(&body, face, &[]),
                    Ok(Some(_))
                ),
                "{what}: the region gather reads no boundary past the gap"
            );
        }
    }
}

/// **A loop with extent is wound past its placeholders, and not past a
/// self-loop with no curve**: a square's outline keeps its winding with a
/// null strut on it, and has none that can be read with a self-loop on it
/// whose curve has not arrived. Red where the self-loop is wound as its
/// zero-length chord.
#[test]
fn an_outline_is_wound_past_a_null_strut_and_not_past_an_undescribed_self_loop() {
    let (_, bare, face, _) = outlined().swap_remove(0);
    let up = Vec3::unit_z();
    let outer = bare.faces[face].outer;
    let wound = |body: &Body<f64>| body.planar_loop_winding(outer, up, band());
    let sign = wound(&bare);
    assert!(
        matches!(sign, LoopWinding::Wound(Ok(_))),
        "the premise: {sign:?}"
    );
    let he = bare.proven_face(face).half_edges()[0];

    let mut strut = bare.clone();
    strut
        .mev_null(MevSite::Fan { he1: he, he2: he }, NewVertexSide::Above)
        .unwrap();
    assert_eq!(wound(&strut), sign, "a null strut");

    let mut looped = bare;
    looped
        .mef_chord(MefSite::Chords { he1: he, he2: he }, Tol::witness())
        .unwrap();
    // The self-loop's one half on each side: the new face's loop is it
    // alone, and the other loop the square, so splice is not asked of `mef`
    // but read back off whichever loop holds four edges and it.
    let held: Vec<_> = looped
        .loops()
        .filter(|&(lp, _)| {
            looped
                .loop_halves(lp)
                .is_some_and(|halves| halves.len() > 4)
        })
        .map(|(lp, _)| lp)
        .collect();
    let [with] = held[..] else {
        panic!("one loop holds the square and the self-loop, got {held:?}")
    };
    assert_eq!(
        looped.planar_loop_winding(with, up, band()),
        LoopWinding::Unsupported(Unwound::Undescribed),
        "an undescribed self-loop"
    );
}
