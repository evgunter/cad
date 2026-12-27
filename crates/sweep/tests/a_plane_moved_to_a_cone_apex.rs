//! **A plane face moved to within the band of a cone's apex still cuts
//! the cone.** A frustum cut across by a plane leaning nearly along a
//! generator has an elliptical rim shared by its cone wall and the
//! plane face. Offsetting that face toward the apex moves the plane
//! parallel to itself, and parallel planes cut the cone in ellipses
//! homothetic about the apex: the moved plane, its apex gap Zero, still
//! cuts an ellipse whose farthest point is `|δ|/|D|` from the apex (`δ`
//! the gap, `D` the plane-through-apex discriminant), past the band
//! when `D` is small. That ellipse is the rim's section; the apex point
//! is not, and the door must not read it as a plane that no longer
//! meets its neighbour.
//!
//! A plane through the apex holding two generators, moved into the band
//! of it, cuts a hyperbola instead, whose branches start `|δ|/D` from
//! the apex. On a needle that is past the band, and the door must not
//! keep the generator through the apex as the section there.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::solid_truth::{self, Op, Solid, Want};
use crate::revolve_common::{axis_y, validated};
use core::f64::consts::{FRAC_PI_2, FRAC_PI_6, PI};
use geom::Surface;
use geom_brep::curve_face::conic_oracle::cone_cut::ConeCut;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::{brick, finished};
use sweep::{Revolution, revolve};
use topo::{AtRestBody, Body, FaceKey};

fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}

/// The cone's half-angle.
const ALPHA: f64 = core::f64::consts::FRAC_PI_3;
/// The cut plane's discriminant `sin α·‖a×n‖ − cos α·|a·n|`: negative
/// (the plane through the apex clears the cone) and small, so the
/// ellipse is long against the plane's gap.
///
/// Beside the apex the plane and the wall cross at a sine near its size,
/// and the wall bends at a radius near the plane's gap, so the cut's rim
/// crosses by about the product of the two, a length. The rows here ask
/// how the section is planned and not whether so shallow a rim is read,
/// so where the tolerance would put that length within the band
/// (`1/2¹⁷` at ε = 1e-6), the lean grows until it is four times past it.
fn discr() -> f64 {
    let tol = Tol::witness();
    -(1.0 / 256.0_f64).max((4.0 * tol.k() * tol.eps() / REACH).sqrt())
}
/// How far the cut's ellipse reaches along a generator from the apex:
/// the plane's gap over its discriminant's size.
const REACH: f64 = 0.5;
/// The cut plane's gap from the apex.
fn gap() -> f64 {
    REACH * -discr()
}

/// A frustum of the cone with apex at the origin and axis `+y`, from
/// `y = 1/2048` to `y = 3/8`, cut by the plane [`gap`] above the apex
/// whose normal leans off the axis toward `+x` until its discriminant
/// is [`discr`]; the part away from the apex. Its rim on the cone wall is
/// the ellipse the plane cuts ([`REACH`] along a generator,
/// inside the frustum's slant window).
fn cut_frustum() -> Body<f64> {
    let (y0, y1, t) = (1.0 / 2048.0, 3.0 / 8.0, ALPHA.tan());
    let meridian = ProfileLoop::polygon([
        Point2::new(0.0, y0),
        Point2::new(y0 * t, y0),
        Point2::new(y1 * t, y1),
        Point2::new(0.0, y1),
    ]);
    let frustum = revolve(
        &validated(vec![meridian]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .expect("the meridian revolves")
    .body;
    let frustum = topo::test_support::finished("the frustum", frustum, Tol::witness());
    let lean = (-discr()).acos() - ALPHA;
    let n = Vec3::new(lean.sin(), lean.cos(), 0.0);
    let plane = topo::test_support::split_plane(Point3::origin() + n * gap(), n, Tol::witness());
    let split = topo::splitting::split(&frustum, &plane, Tol::witness()).expect("the cut splits");
    let topo::splitting::SplitPart::Body(above) = split.above else {
        panic!("the part away from the apex carries material");
    };
    above.into_body()
}

fn surface_of(body: &Body<f64>, face: FaceKey) -> Surface<f64> {
    body.face_surface(face).unwrap().clone()
}

/// **Every rim arc of the moved face plans its section.** The cut face
/// is offset toward the apex by its gap less `0.9·ε`, so the moved
/// plane's apex gap is in the zero band while the ellipse it cuts
/// reaches `0.9·ε/|D|` (`≈ 230·ε`) from the apex. Each rim arc between
/// the face and the cone wall is planned (`Ok(None)`): a deferred
/// `NoBranch` refusal is the apex point read as the section.
#[test]
fn a_plane_moved_to_the_apex_band_plans_the_ellipse_it_cuts() {
    let tol = Tol::witness();
    let (eps, k) = (tol.eps(), tol.k());
    let body = cut_frustum();
    let face = body
        .faces()
        .map(|(f, _)| f)
        .find(|&f| {
            matches!(surface_of(&body, f), Surface::Plane { frame, .. } if frame.axis().x.abs() > 0.1)
        })
        .expect("the cut face");
    let Surface::Plane {
        frame: carrier_frame,
        ..
    } = surface_of(&body, face)
    else {
        unreachable!("the cut face is a plane")
    };
    let (origin, normal) = (carrier_frame.origin(), carrier_frame.axis());
    let Some(Surface::Cone(cone)) = body
        .faces()
        .map(|(f, _)| surface_of(&body, f))
        .find(|s| matches!(s, Surface::Cone(_)))
    else {
        panic!("the frustum's wall is a cone");
    };
    let (apex, axis, slope) = (cone.apex(), cone.axis(), cone.slope());

    // The face's outward normal faces the apex, so a positive offset
    // closes the gap.
    let gap = (apex - origin).dot(normal);
    assert!(
        (gap - self::gap()).abs() < 1e-12,
        "the cut face stands {gap} off the apex"
    );
    let d = gap - 0.9 * eps;
    let moved_gap = (apex - (origin + normal * d)).dot(normal);
    let discr = slope.sin() * axis.cross(normal).norm() - slope.cos() * axis.dot(normal).abs();
    assert!(
        moved_gap.abs() <= eps,
        "the moved plane's apex gap {moved_gap:e} is in the zero band"
    );
    assert!(
        moved_gap.abs() / discr.abs() > k * eps,
        "the moved plane's ellipse reaches {:e}, past the band",
        moved_gap.abs() / discr.abs()
    );

    let plans =
        topo::offset_edge_plans_for_tests(&body, face, d, tol, geom_core::WorkAllowance::ONE);
    assert!(!plans.is_empty(), "the cut face has rim edges");
    for (edge, plan) in plans {
        let carrier = body
            .get_curve_geom(body.get_edge(edge).unwrap().curve)
            .and_then(topo::CurveGeom::certified)
            .unwrap()
            .carrier()
            .clone();
        assert!(
            matches!(carrier, geom::Curve3::Ellipse(..)),
            "{edge:?}: the rim is the cut's ellipse, got {carrier:?}"
        );
        assert!(
            matches!(plan, Ok(None)),
            "{edge:?}: the moved plane's ellipse is the rim's section, got {plan:?}"
        );
    }
}

/// A quarter wedge of the cone of half-angle `atan(t)` with its apex at
/// the origin and axis `+y`, from the apex to `y = 3/8`: its two caps are
/// planes containing the axis, each meeting the wall along a generator
/// from the apex vertex.
fn apex_wedge(t: f64) -> Body<f64> {
    let meridian = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(0.375 * t, 0.375),
        Point2::new(0.0, 0.375),
    ]);
    revolve(
        &validated(vec![meridian]),
        axis_y(),
        Revolution::Partial(FRAC_PI_2),
        Tol::witness(),
    )
    .expect("the meridian revolves")
    .body
    .into_body()
}

/// The caps of a wedge about `+y`: its plane faces whose normals lie
/// across the axis.
fn axial_caps(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            matches!(surface_of(body, f), Surface::Plane { frame, .. } if frame.axis().y.abs() < 0.5)
        })
        .collect()
}

/// The single cone surface of `body`.
fn cone_of(body: &Body<f64>) -> Surface<f64> {
    body.faces()
        .map(|(f, _)| surface_of(body, f))
        .find(|s| matches!(s, Surface::Cone(_)))
        .expect("the body has a cone wall")
}

/// The oracle's cut of `cone` by the plane `(origin, normal)`, in
/// double-double arithmetic off the stored `f64`s
/// ([`geom_brep::curve_face::conic_oracle::cone_cut`]); it never reads the arm's bound.
fn cut(cone: &Surface<f64>, origin: Point3<f64>, normal: Vec3<f64>) -> ConeCut {
    let Surface::Cone(cone) = *cone else {
        unreachable!("a cone")
    };
    let (apex, axis) = (cone.apex(), cone.axis());
    let p3 = |q: Point3<f64>| [q.x, q.y, q.z];
    let w3 = |v: Vec3<f64>| [v.x, v.y, v.z];
    ConeCut::new(
        p3(apex),
        w3(axis),
        cone.slope().get(),
        (p3(origin), w3(normal)),
    )
}

/// Where the section of the plane `(origin, normal)` starts on `cone`'s
/// `+axis` and `−axis` nappes, and the farther of the two, by the oracle.
fn nappe_starts(cone: &Surface<f64>, origin: Point3<f64>, normal: Vec3<f64>) -> (f64, f64, f64) {
    let cut = cut(cone, origin, normal);
    let (plus, minus) = (cut.start(1.0), cut.start(-1.0));
    (plus, minus, plus.max(minus))
}

/// How far the line pair through the apex parallel to the plane
/// `(origin, normal)` stands from its section with `cone` over the
/// points `(lo, hi)` along the axis from the apex, by the oracle: both
/// ways round, each section point from the nearer line and each line
/// point from the section.
fn pair_miss(
    cone: &Surface<f64>,
    (origin, normal): (Point3<f64>, Vec3<f64>),
    (lo, hi): (f64, f64),
) -> f64 {
    let Surface::Cone(held_cone) = *cone else {
        unreachable!("a cone")
    };
    let cos = held_cone.slope().cos();
    cut(cone, origin, normal).pair_miss((lo / cos, hi / cos))
}

/// What the plane×cone arm serves for a pair whose far branch starts
/// `start` from the apex: the pair within the zero band, an escalation
/// in it, the hyperbola past it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Start {
    Served,
    InBand,
    Past,
}

fn start_class(start: f64) -> Start {
    let tol = Tol::witness();
    if start <= tol.eps() {
        Start::Served
    } else if start <= tol.k() * tol.eps() {
        Start::InBand
    } else {
        Start::Past
    }
}

/// **A cap moved off a needle's apex does not keep the generator its
/// plane no longer holds.** A cap of [`apex_wedge`]`(1/64)` moved by `±0.9·ε`
/// stands in the zero band of the apex, and its plane cuts the wall in
/// a hyperbola whose branches start `0.9·ε/D` (`D = sin α ≈ 1/64`, so
/// `≈ 58·ε`) from the apex, past the band. The cap's wall edge runs from
/// the apex vertex, so the line pair through the apex is not its
/// section there: the edge refuses typed, naming the hyperbola,
/// where the door had planned the old generator. The cap's other edges,
/// against planes, plan.
#[test]
fn a_cap_moved_off_a_needle_apex_refuses_the_hyperbola() {
    let tol = Tol::witness();
    let (eps, k) = (tol.eps(), tol.k());
    let body = apex_wedge(1.0 / 64.0);
    let cone = cone_of(&body);
    let caps = axial_caps(&body);
    assert_eq!(caps.len(), 2, "the wedge has two caps");
    for face in caps {
        let Surface::Plane {
            frame: carrier_frame,
            ..
        } = surface_of(&body, face)
        else {
            unreachable!("a cap is a plane")
        };
        let (origin, normal) = (carrier_frame.origin(), carrier_frame.axis());
        for d in [0.9 * eps, -0.9 * eps] {
            let moved = origin + normal * d;
            let Surface::Cone(held_cone) = cone else {
                unreachable!("a cone")
            };
            let apex = held_cone.apex();
            let moved_gap = (apex - moved).dot(normal);
            let (.., far) = nappe_starts(&cone, moved, normal);
            assert!(
                moved_gap.abs() <= eps && far > k * eps,
                "{face:?} by {d:e}: the moved gap {moved_gap:e} is in the zero band and the \
                 hyperbola starts {far:e} off the apex, past it"
            );
            let mut walls = 0;
            for (edge, plan) in topo::offset_edge_plans_for_tests(
                &body,
                face,
                d,
                tol,
                geom_core::WorkAllowance::ONE,
            ) {
                match plan {
                    Err(topo::ReplaceFaceError::EdgeSection {
                        other_kind: geom::SurfaceKind::Cone,
                        verdict:
                            topo::SectionVerdict::OpenConic {
                                conic: geom_brep::OpenConic::Hyperbola,
                            },
                        ..
                    }) => walls += 1,
                    Ok(None) => {}
                    other => panic!("{face:?} by {d:e}, {edge:?}: got {other:?}"),
                }
            }
            assert_eq!(
                walls, 1,
                "{face:?} by {d:e}: the cap's one wall edge refuses"
            );
        }
    }
}

/// **A cap moved into the band of a wedge's apex escalates, where the
/// door had returned a body that fails tier 3.** A cap of
/// [`apex_wedge`]`(1/4)` moved by `−0.3·ε` cuts the wall in a hyperbola
/// whose branches start `0.3·ε/sin α ≈ 1.24·ε` from the apex vertex,
/// inside the band: the offset escalates naming `geom_brep::SectionPoseRead::PlaneConeApexPair`
/// and leaves the body untouched. The door used to serve the generator
/// pair there and return a body whose volume tier 3 cannot compute.
#[test]
fn a_cap_moved_into_the_band_of_a_wedge_apex_escalates() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let body = apex_wedge(0.25);
    let cone = cone_of(&body);
    let caps = axial_caps(&body);
    assert_eq!(caps.len(), 2, "the wedge has two caps");
    for face in caps {
        let Surface::Plane { frame, .. } = surface_of(&body, face) else {
            unreachable!("a cap is a plane")
        };
        let (origin, normal) = (frame.origin(), frame.axis());
        let d = -0.3 * eps;
        let (.., far) = nappe_starts(&cone, origin + normal * d, normal);
        assert_eq!(
            start_class(far),
            Start::InBand,
            "{face:?}: the hyperbola starts {far:e} off the apex"
        );
        let mut moved = body.clone();
        match topo::replace_face_offset(&mut moved, face, d, tol, geom_core::WorkAllowance::ONE) {
            Err(topo::ReplaceFaceError::Escalated { source }) => assert_eq!(
                source.predicate,
                geom_brep::SectionPoseRead::PlaneConeApexPair.erased(),
                "{face:?}: escalates on the pair's reach"
            ),
            other => panic!("{face:?}: wanted the pair's escalation, got {other:?}"),
        }
        assert_eq!(
            moved.faces().count(),
            body.faces().count(),
            "{face:?}: the body is untouched on the refusal"
        );
    }
}

/// **A cap moved off a frustum wedge's apex plans its wall edge.** A cap
/// of the quarter wedge of the `tan α = 1/64` frustum from `y = 1/256`
/// to `y = 3/8` moved by `±0.9·ε` cuts the wall in a hyperbola whose
/// branches start `≈ 58·ε` from the apex, past the band. The wall edge
/// the cap shares stays `1/256` clear of the apex, and over that span
/// the pair stands within ε of the hyperbola by the oracle
/// ([`pair_miss`]), so the
/// offset keeps the generator: every edge plans, and the offset door
/// moves the cap.
///
/// The truth is read off the circles the wall is made of: at height
/// `y` the moved plane, `d` off the axis, meets the wall's circle of
/// radius `r = y·tan α` at the angle `asin(d/r)` past the cap's
/// generator, so a point of the planned wall edge at that height
/// stands `|x − x'|` off the section point `x'` there, which this row
/// reads over the edge's span.
///
/// The moved body is right: its volume is `V + d·A` (`A` the cap's
/// area) within `ε·A/4`, it passes tier 3, and `point_in_solid` agrees
/// with the wedge's membership at every point of a grid over its upper
/// span: the wall is read from its boundary edges, whatever azimuths its
/// two rims span.
#[test]
fn a_cap_moved_off_a_frustum_wedge_apex_plans_its_wall_edge() {
    let tol = Tol::witness();
    let (eps, k) = (tol.eps(), tol.k());
    let (y0, y1, t) = (1.0 / 256.0, 0.375, 1.0 / 64.0);
    let body = frustum_wedge_body(y0, y1, t);
    let cone = cone_of(&body);
    let caps = axial_caps(&body);
    let v = PI * t * t * (y1.powi(3) - y0.powi(3)) / 12.0;
    let cap_area = t * (y1 * y1 - y0 * y0) / 2.0;
    // The moved cap stands `0.9·ε` off the wedge's, well inside the
    // truth's margin, so the wedge's own membership is the truth.
    let truth = Solid::Revolved {
        y0,
        y1,
        r0: y0 * t,
        k: t,
        window: Some(FRAC_PI_2),
    };
    let named = [p(0.0, 0.2, 0.5), p(0.5, 0.2, 0.0)];
    let points = solid_truth::grid(p(-0.002, 0.17, -0.008), p(0.008, 0.41, 0.002), 6);
    assert_eq!(caps.len(), 2, "the wedge has two caps");
    for face in caps {
        let Surface::Plane { frame, .. } = surface_of(&body, face) else {
            unreachable!("a cap is a plane")
        };
        let (origin, normal) = (frame.origin(), frame.axis());
        for d in [0.9 * eps, -0.9 * eps] {
            let moved = origin + normal * d;
            let label = format!("{face:?} by {d:e}");
            let (.., far) = nappe_starts(&cone, moved, normal);
            assert!(
                far > k * eps,
                "{label}: the hyperbola starts {far:e} off the apex"
            );
            let bound = pair_miss(&cone, (moved, normal), (y0, y1));
            assert_eq!(
                start_class(bound),
                Start::Served,
                "{label}: the pair stands {bound:e} off the section over the wall edge"
            );
            for (edge, plan) in topo::offset_edge_plans_for_tests(
                &body,
                face,
                d,
                tol,
                geom_core::WorkAllowance::ONE,
            ) {
                assert!(matches!(plan, Ok(None)), "{label}, {edge:?}: got {plan:?}");
            }
            let mut walls = 0;
            for (edge, spec) in topo::offset_edge_specs_for_tests(
                &body,
                face,
                d,
                tol,
                geom_core::WorkAllowance::ONE,
            ) {
                let spec = spec.unwrap_or_else(|e| panic!("{label}, {edge:?}: refused {e:?}"));
                // The cap's other edges are against planes: its wall
                // edge is a generator, a line at the half-angle off the
                // axis, read here at every height of the wall's span.
                let geom::Curve3::Line(geom::Line { origin: o, dir }) = *spec.carrier else {
                    continue;
                };
                if (dir.get().x.hypot(dir.get().z) - t * dir.get().y.abs()).abs()
                    > 1e-6 * dir.get().norm()
                {
                    continue;
                }
                let at = |s: f64| {
                    let y = y0 + (y1 - y0) * s;
                    o + dir.get() * ((y - o.y) / dir.get().y)
                };
                walls += 1;
                let miss = (0..=64)
                    .map(|i| at(f64::from(i) / 64.0))
                    .fold(0.0_f64, |miss, x| {
                        let off = Vec3::new(x.x, 0.0, x.z);
                        let r = x.y * t;
                        let along = off - normal * off.dot(normal);
                        let across = (d / r).clamp(-1.0, 1.0);
                        let truth = p(0.0, x.y, 0.0)
                            + along.normalize() * (r * (1.0 - across * across).sqrt())
                            + normal * (r * across);
                        miss.max((x - truth).norm())
                    });
                assert!(
                    miss <= eps,
                    "{label}, {edge:?}: the planned wall edge stands {:.3}·ε off the section",
                    miss / eps
                );
            }
            assert_eq!(walls, 1, "{label}: the cap has one wall edge");
            let mut offset = body.clone();
            topo::replace_face_offset(&mut offset, face, d, tol, geom_core::WorkAllowance::ONE)
                .unwrap_or_else(|e| panic!("{label}: the offset refused {e:?}"));
            solid_truth::assert_body_is(
                &label,
                &finished(&label, offset, tol),
                (v + d * cap_area, 1e-12 * v + 0.25 * eps * cap_area),
                &|q| truth.depth(q),
                &named,
                &points,
            );
        }
    }
}

/// A quarter wedge of the frustum of half-angle `atan(t)`, apex at the
/// origin and axis `+y`, from `y = y0` to `y = y1`: its caps are planes
/// containing the axis, and its wall stays `y0` clear of the apex.
fn frustum_wedge_body(y0: f64, y1: f64, t: f64) -> Body<f64> {
    let meridian = ProfileLoop::polygon([
        Point2::new(0.0, y0),
        Point2::new(y0 * t, y0),
        Point2::new(y1 * t, y1),
        Point2::new(0.0, y1),
    ]);
    revolve(
        &validated(vec![meridian]),
        axis_y(),
        Revolution::Partial(FRAC_PI_2),
        Tol::witness(),
    )
    .expect("the meridian revolves")
    .body
    .into_body()
}

/// [`frustum_wedge_body`] to `y = 1`, finished, with its truth.
fn frustum_wedge(y0: f64, t: f64) -> (AtRestBody<f64>, Solid) {
    let tol = Tol::witness();
    let body = frustum_wedge_body(y0, 1.0, t);
    (
        finished("the frustum wedge", body, tol),
        Solid::Revolved {
            y0,
            y1: 1.0,
            r0: y0 * t,
            k: t,
            window: Some(FRAC_PI_2),
        },
    )
}

/// **A half-space flush with a frustum wedge's cap builds the union.**
/// The brick `[−2, 2] × [−1, 2] × [−δ, 2]` overlaps the `z = 0` cap of
/// [`frustum_wedge`] by `δ ∈ {0.5·ε, 0.9·ε}`, for `y0 ∈ {1/4, 1/512}`
/// and `tan α ∈ {1/64, 1/2, 1}`, in both orders. Its face holds no
/// generator: it meets the cone in a hyperbola whose branches start
/// `δ/sin α` from the apex on both nappes (the plane is parallel to the
/// axis, so `D = M`), past the band at `tan α = 1/64` and in it at
/// `1/2`.
///
/// The wedge's wall, and the section the join reads on it, stay `y0`
/// clear of the apex, on one nappe. Over that span the pair stands
/// about `δ·(1 + δ/(y0·sin α))` off the hyperbola, within ε at every
/// pose by the oracle ([`pair_miss`]), so the arm serves the pair
/// and the union builds: `V_wedge + V_brick − overlap`, against the
/// closed-form volume, tier 3 and `point_in_solid` on a grid. Read at
/// the apex alone, 20 of the 24 refuse.
#[test]
fn a_half_space_flush_with_a_frustum_wedge_cap_builds_the_union() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let mut past_the_apex_reading = 0;
    for y0 in [0.25, 1.0 / 512.0] {
        for t in [1.0 / 64.0, 0.5, 1.0] {
            for off in [0.5, 0.9] {
                let d = off * eps;
                let (wedge, sw) = frustum_wedge(y0, t);
                let bx = [(-2.0, 2.0), (-1.0, 2.0), (-d, 2.0)];
                let brick = finished(
                    "the half-space",
                    brick::<f64>(bx[0], bx[1], bx[2], tol),
                    tol,
                );
                let sb = Solid::Brick(bx);
                let label = format!("y0 = {y0}, tan α = {t}, {off}·ε over the cap");
                let face = brick
                    .faces()
                    .map(|(f, _)| surface_of(&brick, f))
                    .find(|s| matches!(s, Surface::Plane { frame, .. } if frame.axis().z.abs() > 0.5 && frame.origin().z < 1.0))
                    .expect("the brick's face over the cap");
                let Surface::Plane { frame, .. } = face else {
                    unreachable!("a plane")
                };
                let (origin, normal) = (frame.origin(), frame.axis());
                let cone = cone_of(&wedge);
                let (plus, minus, far) = nappe_starts(&cone, origin, normal);
                assert!(
                    (plus - minus).abs() <= 1e-12 * far,
                    "{label}: the face parallel to the axis starts the hyperbola as far on both \
                     nappes, {plus:e} and {minus:e}"
                );
                if start_class(far) != Start::Served {
                    past_the_apex_reading += 1;
                }
                let bound = pair_miss(&cone, (origin, normal), (y0, 1.0));
                assert_eq!(
                    start_class(bound),
                    Start::Served,
                    "{label}: the pair stands {:.3}·ε off the section over the wall",
                    bound / eps
                );
                let cap_area = t * (1.0 - y0 * y0) / 2.0;
                let v =
                    PI * t * t * (1.0 - y0.powi(3)) / 12.0 + 4.0 * 3.0 * (2.0 + d) - d * cap_area;
                let points = solid_truth::grid(p(-0.1, 0.0, -1.1), p(1.1, 1.1, 0.1), 6);
                let named = [p(0.3 * t, 0.6, -0.3 * t), p(0.0, 0.5, 1.0)];
                for (order, got) in [
                    ("wedge ∪ half-space", topo::union(&wedge, &brick, tol)),
                    ("half-space ∪ wedge", topo::union(&brick, &wedge, tol)),
                ] {
                    // The flush slab is decided within the band, so the
                    // volume is good to ε over the cap.
                    solid_truth::assert_is(
                        &format!("{label}, {order} (start {:.3}·ε)", far / eps),
                        &got,
                        Want::Body(v, 1e-9 * v + 2.0 * eps * cap_area),
                        &|q| Op::Union.depth(&sw, &sb, q),
                        &named,
                        &points,
                    );
                }
            }
        }
    }
    assert_eq!(
        past_the_apex_reading, 10,
        "the poses the far start alone refuses: 20 of the 24 unions"
    );
}

/// The frustum of the cone of half-angle π/6 about `+y` with its apex at
/// `(0, apex_y, 0)`, from `y = y0` to `y = 1`, and the box
/// `[0, 2] × [−2, 2]²` turned about the apex until its `x = 0` face is a
/// plane through the apex `w` rad past the tangent plane along a
/// generator (`D = sin w`), then moved `shift` along that face's normal,
/// the pair posed together by `pose`.
fn frustum_and_virtual_apex_box(
    (apex_y, y0): (f64, f64),
    pose: &Affine3<f64>,
    (w, shift): (f64, f64),
) -> [(AtRestBody<f64>, Solid); 2] {
    let tol = Tol::witness();
    let t = FRAC_PI_6.tan();
    let y1 = 1.0;
    let meridian = ProfileLoop::polygon([
        Point2::new(0.0, y0),
        Point2::new((y0 - apex_y) * t, y0),
        Point2::new((y1 - apex_y) * t, y1),
        Point2::new(0.0, y1),
    ]);
    let mut frustum = revolve(&validated(vec![meridian]), axis_y(), Revolution::Full, tol)
        .expect("the meridian revolves")
        .body
        .into_body();
    frustum.merge_coplanar_faces(tol).unwrap();
    let frustum =
        topo::transform_rigid(&frustum, &geom_core::test_support::rigid(pose, tol)).unwrap();
    let apex = Point3::new(0.0, apex_y, 0.0);
    let turn = *pose
        * Affine3::rotation_about_axis(apex, Vec3::new(0.0, 0.0, 1.0), w - FRAC_PI_6)
        * Affine3::translation((apex - Point3::origin()) + Vec3::new(shift, 0.0, 0.0));
    let bx = [(0.0, 2.0), (-2.0, 2.0), (-2.0, 2.0)];
    let boxed = topo::transform_rigid(
        &brick(bx[0], bx[1], bx[2], tol),
        &geom_core::test_support::rigid(&turn, tol),
    )
    .unwrap();
    [
        (
            finished("the frustum", frustum, tol),
            Solid::Revolved {
                y0,
                y1,
                r0: (y0 - apex_y) * t,
                k: t,
                window: None,
            }
            .posed(*pose),
        ),
        (
            finished("the box", boxed, tol),
            Solid::Brick(bx).posed(turn),
        ),
    ]
}

/// **Every op of [`frustum_and_virtual_apex_box`] builds its closed
/// form**: union, intersection and both differences, each in both member
/// orders, against the volume (good to `1e-9` relative, and `slack` over
/// it for a face moved off the apex), tier 3 and `point_in_solid` on a
/// grid through `pose`.
fn every_op_builds(
    label: &str,
    [(frustum, sf), (boxed, sb)]: [(&AtRestBody<f64>, &Solid); 2],
    (apex_y, y0, w): (f64, f64, f64),
    pose: &Affine3<f64>,
    slack: f64,
) {
    let tol = Tol::witness();
    // The sliver of the frustum past the box face: a circular
    // segment of depth `(y − apex_y)·(tan α − tan φ)` at height `y`,
    // `φ` the face's turn, integrated by midpoints.
    let (t, tp) = (FRAC_PI_6.tan(), (FRAC_PI_6 - w).tan());
    let n = 20000;
    let vi = (0..n)
        .map(|i| {
            let y = y0 + (1.0 - y0) * (i as f64 + 0.5) / n as f64;
            let (r, h) = ((y - apex_y) * t, (y - apex_y) * (t - tp));
            r * r * ((r - h) / r).acos() - (r - h) * (2.0 * r * h - h * h).sqrt()
        })
        .sum::<f64>()
        * (1.0 - y0)
        / n as f64;
    let vf = PI * t * t * ((1.0 - apex_y).powi(3) - (y0 - apex_y).powi(3)) / 3.0;
    let vb = 32.0;
    let points: Vec<_> = solid_truth::grid(p(-0.7, y0 - 0.05, -0.7), p(0.7, 1.05, 0.7), 7)
        .into_iter()
        .map(|q| pose.transform_point(q))
        .collect();
    let ops = [
        (
            "frustum ∪ box",
            topo::union(frustum, boxed, tol),
            Op::Union,
            sf,
            sb,
            vf + vb - vi,
        ),
        (
            "box ∪ frustum",
            topo::union(boxed, frustum, tol),
            Op::Union,
            sf,
            sb,
            vf + vb - vi,
        ),
        (
            "frustum ∩ box",
            topo::intersect(frustum, boxed, tol),
            Op::Intersect,
            sf,
            sb,
            vi,
        ),
        (
            "box ∩ frustum",
            topo::intersect(boxed, frustum, tol),
            Op::Intersect,
            sf,
            sb,
            vi,
        ),
        (
            "frustum ∖ box",
            topo::subtract(frustum, boxed, tol),
            Op::Subtract,
            sf,
            sb,
            vf - vi,
        ),
        (
            "box ∖ frustum",
            topo::subtract(boxed, frustum, tol),
            Op::Subtract,
            sb,
            sf,
            vb - vi,
        ),
    ];
    for (op, got, truth, a, b, v) in ops {
        solid_truth::assert_is(
            &format!("{label}, {op}"),
            &got,
            Want::Body(v, 1e-9 * v.max(1.0) + slack),
            &|q| truth.depth(a, b, q),
            &[],
            &points,
        );
    }
}

/// **A box face built through a frustum's virtual apex builds every
/// op.** The face is a plane through the apex of
/// [`frustum_and_virtual_apex_box`] with `D = sin(1e-6)`, posed off the
/// axes, so it stands only a rounding gap `|δ| ≈ 7e-17` off the apex.
/// The far branch starts `|δ|/D ≈ 7e-11` from it: within ε at the
/// default ε, past the band at 1e-12.
///
/// The frustum stays `≈ 0.55/cos α` clear of the apex, and over that
/// span the pair stands within ε of the section by the oracle
/// ([`pair_miss`]), so every op builds, in both orders, at both ε, against the
/// closed-form truth. The two apex heights put the frustum on the near
/// nappe (start `|δ|/M ≈ 1e-16`) and on the far one.
///
/// At 1e-6, `D` itself lies in the band, and the row skips loudly.
#[test]
fn a_box_face_through_a_virtual_apex_builds_every_op() {
    let tol = Tol::witness();
    let pose = Affine3::translation(Vec3::new(0.3, 0.1, 0.2))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 2.0, 3.0).normalize(), 0.3);
    let mut own = Vec::new();
    for apex_y in [-0.3, -0.17] {
        let [(frustum, sf), (boxed, sb)] =
            frustum_and_virtual_apex_box((apex_y, 0.25), &pose, (1e-6, 0.0));
        let cone = cone_of(&frustum);
        let Surface::Cone(held_cone) = cone else {
            unreachable!("a cone")
        };
        let frame = held_cone.held_frame();
        let (apex, axis) = (held_cone.apex(), frame.axis());
        let (origin, normal) = boxed
            .faces()
            .find_map(|(f, _)| match surface_of(&boxed, f) {
                Surface::Plane { frame, .. }
                    if (apex - frame.origin()).dot(frame.axis()).abs() < 1e-9 =>
                {
                    let (origin, normal) = (frame.origin(), frame.axis());
                    Some((origin, normal))
                }
                _ => None,
            })
            .expect("the box face through the apex");
        let gap = (apex - origin).dot(normal);
        assert!(
            gap != 0.0,
            "apex at {apex_y}: the face stands a rounding gap off the apex"
        );
        let (plus, minus, far) = nappe_starts(&cone, origin, normal);
        let (eps, k) = (tol.eps(), tol.k());
        let rims = [0.25, 1.0].map(|y| (pose.transform_point(p(0.0, y, 0.0)) - apex).dot(axis));
        let Surface::Cone(held_cone) = cone else {
            unreachable!("a cone")
        };
        let slope = held_cone.slope();
        let d = slope.sin() * axis.cross(normal).norm() - slope.cos() * axis.dot(normal).abs();
        if d <= k * eps {
            test_utils::vacuity::stood_down(
                "a box face through a virtual apex",
                &format!(
                    "at ε = {eps:e}, D = {d:e} leaves the box face within the band of tangent \
                     to the cone, which the boolean decides as a coincidence before the apex \
                     lane: no op is built or checked"
                ),
            );
            return;
        }
        let inside = pose.transform_point(p(0.0, 0.6, 0.0));
        let start = if (inside - apex).dot(axis) > 0.0 {
            plus
        } else {
            minus
        };
        own.push((start, far));
        let label = format!("apex at {apex_y}, start {far:e} (its own nappe {start:e})");
        let bound = pair_miss(
            &cone,
            (origin, normal),
            (rims[0].min(rims[1]), rims[0].max(rims[1])),
        );
        assert_eq!(
            start_class(bound),
            Start::Served,
            "{label}: the pair stands {bound:e} off the section over the frustum"
        );
        every_op_builds(
            &label,
            [(&frustum, &sf), (&boxed, &sb)],
            (apex_y, 0.25, 1e-6),
            &pose,
            0.0,
        );
    }
    assert!(
        own.iter().any(|&(s, far)| s < 1e-3 * far) && own.iter().any(|&(s, far)| s == far),
        "one pose puts the frustum on the near nappe and one on the far: {own:?}"
    );
}

/// **A box face moved within ε of a frustum's virtual apex builds every
/// op.** The face of [`frustum_and_virtual_apex_box`] is turned `0.1` rad
/// past the tangent plane (`D ≈ 0.1`) and moved `±ε/2` along its normal,
/// so it stands within ε of the apex while its section's far branch
/// starts `|δ|/D ≈ 5·ε` from it, in the band: a reading over the
/// operation's region, which holds the apex, refuses
/// (`geom_brep::SectionPoseRead::PlaneConeApexPair`). The section table
/// reads the pair over the region its own faces can share (C3), where
/// the cone's window along its axis starts `≈ 0.55` past the apex. The
/// frustum stays `≈ 0.55/cos α` clear of the apex, and over that span
/// the line pair through the apex stands within ε of the section by the
/// oracle ([`pair_miss`]), so the value holds the line pair cut to the
/// window, the join carries it, and every op builds in both orders
/// against its closed form, at every ε. Both apex heights: the frustum
/// on the near nappe and on the far one.
#[test]
fn a_box_face_moved_within_eps_of_a_virtual_apex_builds_every_op() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let pose = Affine3::translation(Vec3::new(0.3, 0.1, 0.2))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 2.0, 3.0).normalize(), 0.3);
    let w = 0.1;
    for apex_y in [-0.3, -0.17] {
        for off in [0.5, -0.5] {
            let [(frustum, sf), (boxed, sb)] =
                frustum_and_virtual_apex_box((apex_y, 0.25), &pose, (w, off * eps));
            let cone = cone_of(&frustum);
            let Surface::Cone(held_cone) = cone else {
                unreachable!("a cone")
            };
            let frame = held_cone.held_frame();
            let (apex, axis) = (held_cone.apex(), frame.axis());
            let (origin, normal) = boxed
                .faces()
                .filter_map(|(f, _)| match surface_of(&boxed, f) {
                    Surface::Plane { frame, .. } => Some((frame.origin(), frame.axis())),
                    _ => None,
                })
                .min_by(|x, y| {
                    let gap = |(o, n): &(Point3<f64>, Vec3<f64>)| (apex - *o).dot(*n).abs();
                    gap(x).total_cmp(&gap(y))
                })
                .expect("the box face nearest the apex");
            let label = format!("apex at {apex_y}, the face {off}·ε off it");
            let gap = (apex - origin).dot(normal);
            assert!(
                gap.abs() < eps,
                "{label}: the face stands within ε of the apex, {:.3}·ε",
                gap / eps
            );
            let (_, _, far) = nappe_starts(&cone, origin, normal);
            assert!(
                far > eps,
                "{label}: the far branch starts past ε, {:.3}·ε",
                far / eps
            );
            let rims = [0.25, 1.0].map(|y| (pose.transform_point(p(0.0, y, 0.0)) - apex).dot(axis));
            let bound = pair_miss(
                &cone,
                (origin, normal),
                (rims[0].min(rims[1]), rims[0].max(rims[1])),
            );
            assert_eq!(
                start_class(bound),
                Start::Served,
                "{label}: the pair stands {:.3}·ε off the section over the frustum",
                bound / eps
            );
            // The face moved by `ε/2` moves each body by at most `ε/2`
            // times the face's area inside the frustum, short of `ε`.
            every_op_builds(
                &format!("{label} (start {:.3}·ε)", far / eps),
                [(&frustum, &sf), (&boxed, &sb)],
                (apex_y, 0.25, w),
                &pose,
                4.0 * eps,
            );
        }
    }
}

/// **Every op of a box face moved within ε of a frustum's virtual apex is
/// embedded**: one pose of
/// `a_box_face_moved_within_eps_of_a_virtual_apex_builds_every_op`, each
/// op asked the embedding question whole at the gate's budgets. The box
/// face cuts the wall along two lines that run beside its rulings, so they
/// are no coordinate lines of its chart. Where one meets a rim the cone's
/// corner is a coordinate line's and a curve's, and faces that share the
/// vertex alone with the wall are parted from that corner's quadrant
/// (`topo::injective`'s `present_vertex_corner`). Red, refused at the
/// depth floor, if a cone's corner at a vertex shared alone is read by
/// nothing.
#[test]
fn the_ops_of_a_box_face_within_eps_of_a_virtual_apex_are_embedded() {
    use topo::BooleanResult;
    use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
    let tol = Tol::witness();
    let pose = Affine3::translation(Vec3::new(0.3, 0.1, 0.2))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 2.0, 3.0).normalize(), 0.3);
    let [(frustum, _), (boxed, _)] =
        frustum_and_virtual_apex_box((-0.3, 0.25), &pose, (0.1, 0.5 * tol.eps()));
    for (what, built) in [
        ("frustum ∪ box", topo::union(&frustum, &boxed, tol)),
        ("frustum ∩ box", topo::intersect(&frustum, &boxed, tol)),
        ("frustum ∖ box", topo::subtract(&frustum, &boxed, tol)),
        ("box ∖ frustum", topo::subtract(&boxed, &frustum, tol)),
    ] {
        let Ok(BooleanResult::Body(built)) = built else {
            panic!("{what} builds");
        };
        let report = embedded(
            &built.body.geometric(),
            built.body.faces().map(|(k, _)| k).collect(),
            geom_core::Band::linear(tol).unwrap(),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
            },
        );
        assert_eq!(
            report.verdict,
            Embedding::Embedded,
            "{what}: {:?}",
            report.receipt
        );
    }
}

/// **A frustum whose near rim stands close to its virtual apex builds
/// every op against a box face moved within ε of that apex.** The
/// frustum of [`frustum_and_virtual_apex_box`] starts `d` along the axis
/// past its apex, and its box face is turned `w` past the tangent plane
/// and moved `±ε/2` along its normal. The near rim's germs then lie
/// `≈ d` from the apex, where the section, a hyperbola arm whose far
/// branch starts `ε/(2·D)` from the apex, leans off the line pair by
/// `≈ (a/x)²/2` at a site `x` from the apex: read as the germ's own
/// tangent carried along the chord, the lean stands past the band. Read
/// over the region the pair's own faces can share (C3), whose window
/// along the cone's axis starts at the near rim, the value holds the
/// line pair cut to that window, and the germs ride its generators.
///
/// The poses, per ε, are where main `48aea303da` builds them (probe runs
/// 50722360340 and 50723822181): at the default ε, `d` from `3e-5` down
/// to `1e-6`; at 1e-6, `d = 1e-3`, and `1e-4` at `w = 0.3`; at 1e-12,
/// `d = 1e-2` and `1e-3`. Below those main refuses or builds an invalid
/// body, except at the default ε, where main builds `d = 3e-7` at
/// `w = 0.1` on the probe's runner but one such pose refuses a pcurve's
/// certification (`geom_brep::EnvelopeRead::Envelope`, 1.5·ε) on another machine: the row
/// stops short of it.
/// Both apex heights, every op in both
/// orders, against volume, tier 3 and `point_in_solid`; it asserts the
/// class (the face within ε of the apex, the line pair within ε of the
/// section over the frustum).
#[test]
fn a_frustum_whose_near_rim_stands_near_its_virtual_apex_builds_every_op() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let pose = Affine3::translation(Vec3::new(0.3, 0.1, 0.2))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 2.0, 3.0).normalize(), 0.3);
    let poses: &[(f64, f64)] = if eps >= 1e-7 {
        &[(1e-3, 0.1), (1e-3, 0.5), (1e-4, 0.3)]
    } else if eps <= 1e-11 {
        &[(1e-2, 0.1), (1e-3, 0.1), (1e-3, 0.5)]
    } else {
        &[
            (3e-5, 0.1),
            (1e-5, 0.1),
            (1e-5, 0.5),
            (1e-6, 0.1),
            (1e-6, 0.5),
        ]
    };
    for apex_y in [-0.3, -0.17] {
        for &(d, w) in poses {
            for off in [0.5, -0.5] {
                let y0 = apex_y + d;
                let [(frustum, sf), (boxed, sb)] =
                    frustum_and_virtual_apex_box((apex_y, y0), &pose, (w, off * eps));
                let cone = cone_of(&frustum);
                let Surface::Cone(held_cone) = cone else {
                    unreachable!("a cone")
                };
                let frame = held_cone.held_frame();
                let (apex, axis) = (held_cone.apex(), frame.axis());
                let (origin, normal) = boxed
                    .faces()
                    .filter_map(|(f, _)| match surface_of(&boxed, f) {
                        Surface::Plane { frame, .. } => Some((frame.origin(), frame.axis())),
                        _ => None,
                    })
                    .min_by(|x, y| {
                        let gap = |(o, n): &(Point3<f64>, Vec3<f64>)| (apex - *o).dot(*n).abs();
                        gap(x).total_cmp(&gap(y))
                    })
                    .expect("the box face nearest the apex");
                let label = format!("apex at {apex_y}, near rim {d:e} past it, w = {w}, {off}·ε");
                let gap = (apex - origin).dot(normal);
                assert!(
                    gap.abs() < eps,
                    "{label}: the face stands within ε of the apex, {:.3}·ε",
                    gap / eps
                );
                let rims =
                    [y0, 1.0].map(|y| (pose.transform_point(p(0.0, y, 0.0)) - apex).dot(axis));
                let (lo, hi) = (rims[0].min(rims[1]), rims[0].max(rims[1]));
                assert!(
                    (lo - d).abs() < 1e-9,
                    "{label}: the near rim stands {lo:e} along the axis from the apex"
                );
                let bound = pair_miss(&cone, (origin, normal), (lo, hi));
                assert_eq!(
                    start_class(bound),
                    Start::Served,
                    "{label}: the pair stands {:.3}·ε off the section over the frustum",
                    bound / eps
                );
                let (_, _, far) = nappe_starts(&cone, origin, normal);
                every_op_builds(
                    &format!("{label} (start {:.3}·ε)", far / eps),
                    [(&frustum, &sf), (&boxed, &sb)],
                    (apex_y, y0, w),
                    &pose,
                    4.0 * eps,
                );
            }
        }
    }
}

/// A plate of radius 1 and thickness `H = 1` about `+y`, from `y = 0`,
/// with a hole of radius `RH` through it, countersunk at 90° to the rim
/// radius `R` at its top face: the countersink is a cone of half-angle
/// π/4 whose apex stands on the axis at `y = H − R`, inside the plate's
/// hull and below the countersink, in the hole. Turned about the axis by
/// `spin` (so its seam is no axis of the section plane), then posed by
/// `pose`; with its oracle, which reads no kernel code: the disc less the
/// hole and the countersink's cone.
const RH: f64 = 0.2;
/// The countersink's rim radius.
const R: f64 = 0.5;
/// The plate's thickness, past the rim radius.
const H: f64 = 1.0;

/// An oracle's depth at a point: positive inside the solid it reads.
type Truth<'a> = dyn Fn(Point3<f64>) -> f64 + 'a;

fn countersunk_plate(pose: &Affine3<f64>, spin: f64) -> (AtRestBody<f64>, [Solid; 2]) {
    let tol = Tol::witness();
    let sink_foot = H - (R - RH);
    let meridian = ProfileLoop::polygon([
        Point2::new(RH, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(1.0, H),
        Point2::new(R, H),
        Point2::new(RH, sink_foot),
    ]);
    let mut plate = revolve(&validated(vec![meridian]), axis_y(), Revolution::Full, tol)
        .expect("the meridian revolves")
        .body
        .into_body();
    plate.merge_coplanar_faces(tol).unwrap();
    let placed =
        *pose * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), spin);
    let plate =
        topo::transform_rigid(&plate, &geom_core::test_support::rigid(&placed, tol)).unwrap();
    let disc = Solid::Revolved {
        y0: 0.0,
        y1: H,
        r0: 1.0,
        k: 0.0,
        window: None,
    }
    .posed(*pose);
    let void = Solid::Lumps(vec![
        Solid::Revolved {
            y0: -1.0,
            y1: H + 1.0,
            r0: RH,
            k: 0.0,
            window: None,
        },
        Solid::Revolved {
            y0: sink_foot,
            y1: H + 1.0,
            r0: RH,
            k: 1.0,
            window: None,
        },
    ])
    .posed(*pose);
    (finished("the plate", plate, tol), [disc, void])
}

/// **The plate ∩ half-space volume of [`countersunk_plate`]**, in the
/// plate's own frame: the half-space `(q − apex)·n ≥ shift`, `n =
/// (cos θ, sin θ, 0)`, sliced across the axis. Each slice is the annulus
/// between the hole (radius `RH`, widening at 45° through the
/// countersink) and the rim (radius 1), cut by the line `x = c(y)`; its
/// area is two circular segments, and the slices are summed by midpoints
/// at a step whose error at the segments' square-root ends is below
/// `1e-10` of the volume.
fn countersunk_cut_volume(theta: f64, shift: f64) -> f64 {
    let (sin, cos) = theta.sin_cos();
    let (apex_y, sink_foot) = (H - R, H - (R - RH));
    let seg = |r: f64, c: f64| {
        let t = (c / r).clamp(-1.0, 1.0);
        r * r * t.acos() - c * (r * r - c * c).max(0.0).sqrt()
    };
    let n = 2_000_000;
    let h = H / n as f64;
    (0..n)
        .map(|i| {
            let y = (i as f64 + 0.5) * h;
            let c = (shift - (y - apex_y) * sin) / cos;
            let inner = RH + (y - sink_foot).max(0.0);
            seg(1.0, c) - seg(inner, c)
        })
        .sum::<f64>()
        * h
}

/// **A section plane through a countersunk hole's virtual apex builds
/// every op** (designer B's countersink, `[ev]` PR 10628). The plate of
/// [`countersunk_plate`] is thicker than its countersink's rim radius,
/// so the countersink's virtual apex stands inside the plate's hull,
/// where the two operands' covers meet: the operation's one region holds
/// it, and so would that region held as a cover. The box `[0, 3] ×
/// [−3, 3]²` stands with its `x = 0` face through the apex, turned `w`
/// past the plane tangent along a generator (`D = sin w`) and moved
/// `shift` along its normal: `w = π/4` is the plane through the hole's
/// axis, exact (posed off the axes, a rounding gap from the apex) and
/// `±ε/2` off it; `w = 0.1` stands `0.3·ε` off the apex and `w = 0.3`
/// `ε/2`, each with the section's far branch starting `|δ|/D`, past ε,
/// from it, so a
/// reading over a region that holds the apex refuses in band
/// (`ApexStandOff`). Read over where the pair's own faces can share, the
/// countersink's window along its axis starts `RH` past the apex, the
/// line pair through it stands within ε of the section there
/// ([`pair_miss`]), and every op builds in both orders against the
/// oracle, which reads no kernel code: volume (sliced, good to `1e-9`
/// relative and the shift's slab), tier 3 and `point_in_solid` on a
/// grid. The volume is read at a resolution of ε, its bracket charged:
/// the pinned reading's bracket (`1024·ε` of mean boundary displacement)
/// is wider than that band, `6.7e-6` on the union at `w = 0.3`, where it
/// reads `1.2e-7` under the oracle and the reading at ε `1.8e-11`. Two
/// poses: the axes, and an oblique turn with the plate moved.
#[test]
fn a_section_plane_through_a_countersunk_holes_virtual_apex_builds_every_op() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let sink_foot = H - (R - RH);
    let apex_y = H - R;
    assert!(
        0.0 < apex_y && apex_y < sink_foot,
        "the apex stands inside the plate's thickness, below the countersink"
    );
    let oblique = Affine3::translation(Vec3::new(0.3, 0.1, 0.2))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 2.0, 3.0).normalize(), 0.3);
    let alpha = core::f64::consts::FRAC_PI_4;
    // The meridian's area: the plate's cross-section in a plane through
    // the axis is twice it, and a tilted one no more than its slant.
    let meridian_area = (1.0 - RH) * H - (R - RH).powi(2) / 2.0;
    let sink = (R - RH) * PI / 3.0 * (RH * RH + RH * R + R * R);
    let vp = PI * H - PI * RH * RH * sink_foot - sink;
    let vb = 3.0 * 6.0 * 6.0;
    let poses = [
        (alpha, 0.0),
        (alpha, 0.5),
        (alpha, -0.5),
        (0.1, 0.3),
        (0.1, -0.3),
        (0.3, 0.5),
        (0.3, -0.5),
    ];
    for (what, pose) in [("on the axes", Affine3::identity()), ("oblique", oblique)] {
        for (w, off) in poses {
            let shift = off * eps;
            let (plate, [disc, void]) = countersunk_plate(&pose, 0.4);
            let bx = [(0.0, 3.0), (-3.0, 3.0), (-3.0, 3.0)];
            let apex_local = p(0.0, apex_y, 0.0);
            let local =
                Affine3::rotation_about_axis(apex_local, Vec3::new(0.0, 0.0, 1.0), w - alpha)
                    * Affine3::translation(
                        (apex_local - Point3::origin()) + Vec3::new(shift, 0.0, 0.0),
                    );
            let turn = pose * local;
            let boxed = finished(
                "the box",
                topo::transform_rigid(
                    &brick(bx[0], bx[1], bx[2], tol),
                    &geom_core::test_support::rigid(&turn, tol),
                )
                .unwrap(),
                tol,
            );
            let sb = Solid::Brick(bx).posed(turn);
            let label = format!("{what}, w = {w:.3}, the face {off}·ε off the apex");
            let cone = cone_of(&plate);
            let Surface::Cone(held) = &cone else {
                unreachable!("a cone")
            };
            let (apex, axis) = (held.apex(), held.axis());
            assert!(
                (apex - pose.transform_point(apex_local)).norm() < 1e-12,
                "{label}: the countersink's apex is the plate's virtual apex"
            );
            let (origin, normal) = boxed
                .faces()
                .filter_map(|(f, _)| match surface_of(&boxed, f) {
                    Surface::Plane { frame, .. } => Some((frame.origin(), frame.axis())),
                    _ => None,
                })
                .min_by(|x, y| {
                    let gap = |(o, n): &(Point3<f64>, Vec3<f64>)| (apex - *o).dot(*n).abs();
                    gap(x).total_cmp(&gap(y))
                })
                .expect("the box face through the apex");
            assert!(
                (apex - origin).dot(normal).abs() < eps,
                "{label}: the face stands within ε of the apex"
            );
            let rims =
                [sink_foot, H].map(|y| (pose.transform_point(p(0.0, y, 0.0)) - apex).dot(axis));
            let (lo, hi) = (rims[0].min(rims[1]), rims[0].max(rims[1]));
            assert!(
                (lo - RH).abs() < 1e-9,
                "{label}: the countersink's window starts RH past the apex, {lo:e}"
            );
            let bound = pair_miss(&cone, (origin, normal), (lo, hi));
            assert_eq!(
                start_class(bound),
                Start::Served,
                "{label}: the line pair stands {:.3}·ε off the section over the countersink",
                bound / eps
            );
            let (_, _, far) = nappe_starts(&cone, origin, normal);
            if w < 0.4 {
                assert!(
                    far > eps,
                    "{label}: the far branch starts past ε, {:.3}·ε",
                    far / eps
                );
            }
            let plate_depth = |q: Point3<f64>| Op::Subtract.depth(&disc, &void, q);
            let vi = countersunk_cut_volume(w - alpha, shift);
            let slack = 4.0 * eps * meridian_area / w.sin();
            let points: Vec<_> = solid_truth::grid(p(-1.1, -0.05, -1.1), p(1.1, H + 0.05, 1.1), 8)
                .into_iter()
                .map(|q| pose.transform_point(q))
                .collect();
            let ops: [(&str, _, f64, &Truth<'_>); 6] = [
                (
                    "plate ∪ box",
                    topo::union(&plate, &boxed, tol),
                    vp + vb - vi,
                    &|q| plate_depth(q).max(sb.depth(q)),
                ),
                (
                    "box ∪ plate",
                    topo::union(&boxed, &plate, tol),
                    vp + vb - vi,
                    &|q| plate_depth(q).max(sb.depth(q)),
                ),
                (
                    "plate ∩ box",
                    topo::intersect(&plate, &boxed, tol),
                    vi,
                    &|q| plate_depth(q).min(sb.depth(q)),
                ),
                (
                    "box ∩ plate",
                    topo::intersect(&boxed, &plate, tol),
                    vi,
                    &|q| plate_depth(q).min(sb.depth(q)),
                ),
                (
                    "plate ∖ box",
                    topo::subtract(&plate, &boxed, tol),
                    vp - vi,
                    &|q| plate_depth(q).min(-sb.depth(q)),
                ),
                (
                    "box ∖ plate",
                    topo::subtract(&boxed, &plate, tol),
                    vb - vi,
                    &|q| sb.depth(q).min(-plate_depth(q)),
                ),
            ];
            for (op, got, v, truth) in ops {
                let what = format!("{label} (start {:.3}·ε), {op}", far / eps);
                let band = 1e-9 * v.max(1.0) + slack;
                // The volume read at ε, its bracket charged; the pinned
                // reading's own bracket is wider than the band, so the
                // pinned check is held to it.
                let pinned_pad = match &got {
                    Ok(topo::BooleanResult::Body(b)) => {
                        let sharp = topo::test_support::volume_at(&what, &b.body, tol, eps);
                        topo::test_support::assert_volume_near(
                            &what,
                            sharp.volume,
                            sharp.volume_pad,
                            v,
                            band,
                        );
                        topo::test_support::pinned_volume(&what, &b.body, tol).volume_pad
                    }
                    _ => 0.0,
                };
                solid_truth::assert_is(
                    &what,
                    &got,
                    Want::Body(v, band + pinned_pad),
                    truth,
                    &[],
                    &points,
                );
            }
        }
    }
}

// ---------------------------------------------------------------------
// Review probe (review-11236-r1): mutants and pose batteries. Not for merge.
// ---------------------------------------------------------------------

type ReviewGot = Result<topo::BooleanResult<f64>, topo::BooleanError>;

/// Whether `row` goes red under mutant `m`.
fn review_killed(m: u8, row: fn()) -> bool {
    geom_brep::REVIEW_MUTANT.store(m, std::sync::atomic::Ordering::SeqCst);
    let r = std::panic::catch_unwind(row);
    geom_brep::REVIEW_MUTANT.store(0, std::sync::atomic::Ordering::SeqCst);
    r.is_err()
}

#[test]
fn review_probe_m1_through() {
    assert!(
        review_killed(1, a_box_face_through_a_virtual_apex_builds_every_op),
        "mutant survived"
    );
}
#[test]
fn review_probe_m1_moved() {
    assert!(
        review_killed(
            1,
            a_box_face_moved_within_eps_of_a_virtual_apex_builds_every_op
        ),
        "mutant survived"
    );
}
#[test]
fn review_probe_m1_near_rim() {
    assert!(
        review_killed(
            1,
            a_frustum_whose_near_rim_stands_near_its_virtual_apex_builds_every_op
        ),
        "mutant survived"
    );
}
#[test]
fn review_probe_m1_countersink() {
    assert!(
        review_killed(
            1,
            a_section_plane_through_a_countersunk_holes_virtual_apex_builds_every_op
        ),
        "mutant survived"
    );
}
#[test]
fn review_probe_m5_countersink() {
    assert!(
        review_killed(
            5,
            a_section_plane_through_a_countersunk_holes_virtual_apex_builds_every_op
        ),
        "mutant survived"
    );
}
#[test]
fn review_probe_m3_moved() {
    assert!(
        review_killed(
            3,
            a_box_face_moved_within_eps_of_a_virtual_apex_builds_every_op
        ),
        "mutant survived"
    );
}
#[test]
fn review_probe_m4_moved() {
    assert!(
        review_killed(
            4,
            a_box_face_moved_within_eps_of_a_virtual_apex_builds_every_op
        ),
        "mutant survived"
    );
}
#[test]
fn review_probe_m2_near_rim() {
    assert!(
        review_killed(
            2,
            a_frustum_whose_near_rim_stands_near_its_virtual_apex_builds_every_op
        ),
        "mutant survived"
    );
}
#[test]
fn review_probe_m0_baseline_rows() {
    assert!(!review_killed(
        0,
        a_box_face_through_a_virtual_apex_builds_every_op
    ));
    assert!(!review_killed(
        0,
        a_box_face_moved_within_eps_of_a_virtual_apex_builds_every_op
    ));
    assert!(!review_killed(
        0,
        a_frustum_whose_near_rim_stands_near_its_virtual_apex_builds_every_op
    ));
}

fn review_panic_text(e: &(dyn std::any::Any + Send)) -> String {
    let s = e
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_string()))
        .unwrap_or_default();
    s.chars().take(300).collect()
}

/// One op's outcome, read against its truth: `ok`, `refused <error>`,
/// `WRONG <check>` or `PANIC <message>`.
fn review_outcome(
    label: &str,
    run: impl FnOnce() -> Result<topo::BooleanResult<f64>, topo::BooleanError>,
    v: f64,
    band: f64,
    truth: &Truth<'_>,
    points: &[Point3<f64>],
) -> String {
    let got = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)) {
        Err(e) => return format!("PANIC {}", review_panic_text(&*e)),
        Ok(got) => got,
    };
    match &got {
        Err(e) => {
            let s = format!("{e:?}");
            format!("refused {}", s.chars().take(220).collect::<String>())
        }
        Ok(_) => {
            let pinned_pad = match &got {
                Ok(topo::BooleanResult::Body(b)) => {
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        topo::test_support::pinned_volume(label, &b.body, Tol::witness()).volume_pad
                    }))
                    .unwrap_or(0.0)
                }
                _ => 0.0,
            };
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                solid_truth::assert_is(
                    label,
                    &got,
                    Want::Body(v, band + pinned_pad),
                    truth,
                    &[],
                    points,
                )
            })) {
                Ok(_) => "ok".to_string(),
                Err(e) => format!("WRONG {}", review_panic_text(&*e)),
            }
        }
    }
}

/// The frustum-sliver volumes of [`every_op_builds`] over `[ya, yb]`.
fn review_slivers(apex_y: f64, w: f64, (ya, yb): (f64, f64)) -> (f64, f64) {
    let (t, tp) = (FRAC_PI_6.tan(), (FRAC_PI_6 - w).tan());
    let n = 20000;
    let vi = (0..n)
        .map(|i| {
            let y = ya + (yb - ya) * (i as f64 + 0.5) / n as f64;
            let (r, h) = ((y - apex_y) * t, (y - apex_y) * (t - tp));
            r * r * ((r - h) / r).acos() - (r - h) * (2.0 * r * h - h * h).sqrt()
        })
        .sum::<f64>()
        * (yb - ya)
        / n as f64;
    let vf = PI * t * t * ((yb - apex_y).powi(3) - (ya - apex_y).powi(3)) / 3.0;
    (vf, vi)
}

/// Every op of `frustum` (truth `sf`, its `ranges` of `y`) against the
/// box (truth `sb`), both orders, as outcome lines.
#[allow(clippy::too_many_arguments)]
fn review_frustum_ops(
    label: &str,
    (frustum, sf): (&AtRestBody<f64>, &Solid),
    (boxed, sb): (&AtRestBody<f64>, &Solid),
    apex_y: f64,
    w: f64,
    ranges: &[(f64, f64)],
    pose: &Affine3<f64>,
    slack: f64,
) -> Vec<String> {
    let tol = Tol::witness();
    let (mut vf, mut vi) = (0.0, 0.0);
    for &r in ranges {
        let (f, i) = review_slivers(apex_y, w, r);
        vf += f;
        vi += i;
    }
    let vb = 32.0;
    let y0 = ranges[0].0;
    let points: Vec<_> = solid_truth::grid(p(-0.7, y0 - 0.05, -0.7), p(0.7, 1.05, 0.7), 7)
        .into_iter()
        .map(|q| pose.transform_point(q))
        .collect();
    let mut out = Vec::new();
    let ops: [(&str, &dyn Fn() -> ReviewGot, f64, Op, bool); 6] = [
        (
            "F∪B",
            &|| topo::union(frustum, boxed, tol),
            vf + vb - vi,
            Op::Union,
            false,
        ),
        (
            "B∪F",
            &|| topo::union(boxed, frustum, tol),
            vf + vb - vi,
            Op::Union,
            false,
        ),
        (
            "F∩B",
            &|| topo::intersect(frustum, boxed, tol),
            vi,
            Op::Intersect,
            false,
        ),
        (
            "B∩F",
            &|| topo::intersect(boxed, frustum, tol),
            vi,
            Op::Intersect,
            false,
        ),
        (
            "F∖B",
            &|| topo::subtract(frustum, boxed, tol),
            vf - vi,
            Op::Subtract,
            false,
        ),
        (
            "B∖F",
            &|| topo::subtract(boxed, frustum, tol),
            vb - vi,
            Op::Subtract,
            true,
        ),
    ];
    for (name, run, v, op, swap) in ops {
        let what = format!("{label}, {name}");
        let truth = |q: Point3<f64>| {
            if swap {
                op.depth(sb, sf, q)
            } else {
                op.depth(sf, sb, q)
            }
        };
        let o = review_outcome(&what, run, v, 1e-9 * v.max(1.0) + slack, &truth, &points);
        out.push(format!("{what}: {o}"));
    }
    out
}

fn review_report(lines: Vec<String>) -> ! {
    let bad = lines
        .iter()
        .any(|l| l.contains(": WRONG") || l.contains(": PANIC"));
    panic!(
        "REVIEW-REPORT {} at eps {:e}\n{}",
        if bad { "BAD" } else { "CLEAN" },
        Tol::witness().eps(),
        lines.join("\n")
    );
}

fn review_oblique2() -> Affine3<f64> {
    Affine3::translation(Vec3::new(-0.4, 0.25, 0.15))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(-2.0, 1.0, 0.5).normalize(), 1.1)
}

/// Pose facts of a frustum and its box: the face nearest the apex, its
/// gap, the far branch's start and the pair's miss over `(lo, hi)`.
fn review_pose_facts(
    frustum: &AtRestBody<f64>,
    boxed: &AtRestBody<f64>,
    y_range: (f64, f64),
    pose: &Affine3<f64>,
) -> String {
    let cone = cone_of(frustum);
    let Surface::Cone(held_cone) = cone else {
        unreachable!("a cone")
    };
    let (apex, axis) = (held_cone.apex(), held_cone.held_frame().axis());
    let (origin, normal) = boxed
        .faces()
        .filter_map(|(f, _)| match surface_of(boxed, f) {
            Surface::Plane { frame, .. } => Some((frame.origin(), frame.axis())),
            _ => None,
        })
        .min_by(|x, y| {
            let gap = |(o, n): &(Point3<f64>, Vec3<f64>)| (apex - *o).dot(*n).abs();
            gap(x).total_cmp(&gap(y))
        })
        .unwrap();
    let eps = Tol::witness().eps();
    let gap = (apex - origin).dot(normal);
    let (_, _, far) = nappe_starts(&cone, origin, normal);
    let rims =
        [y_range.0, y_range.1].map(|y| (pose.transform_point(p(0.0, y, 0.0)) - apex).dot(axis));
    let miss = pair_miss(
        &cone,
        (origin, normal),
        (rims[0].min(rims[1]), rims[0].max(rims[1])),
    );
    format!(
        "gap {:.3}ε, far start {:.3}ε, pair miss {:.3}ε ({:?})",
        gap / eps,
        far / eps,
        miss / eps,
        start_class(miss)
    )
}

/// **Claim 4, the item rows' poses moved and on the axes.**
#[test]
fn review_probe_item_poses_moved() {
    let eps = Tol::witness().eps();
    let mut lines = Vec::new();
    for (pname, pose) in [
        ("axes", Affine3::identity()),
        ("oblique2", review_oblique2()),
    ] {
        for apex_y in [-0.3, -0.17] {
            for (w, off) in [
                (0.05, 0.3),
                (0.2, -0.7),
                (0.5, 0.45),
                (0.1, 0.5),
                (1e-3, 0.0),
            ] {
                let label = format!("{pname}, apex {apex_y}, w {w}, off {off}ε");
                let built = std::panic::catch_unwind(|| {
                    frustum_and_virtual_apex_box((apex_y, 0.25), &pose, (w, off * eps))
                });
                let Ok([(frustum, sf), (boxed, sb)]) = built else {
                    lines.push(format!("{label}: FIXTURE PANIC"));
                    continue;
                };
                lines.push(format!(
                    "{label}: {}",
                    review_pose_facts(&frustum, &boxed, (0.25, 1.0), &pose)
                ));
                lines.extend(review_frustum_ops(
                    &label,
                    (&frustum, &sf),
                    (&boxed, &sb),
                    apex_y,
                    w,
                    &[(0.25, 1.0)],
                    &pose,
                    4.0 * eps,
                ));
            }
        }
    }
    review_report(lines);
}

/// **Claim 4, a frustum whose near rim is within ε of its apex**, and
/// just past it.
#[test]
fn review_probe_near_rim_within_eps() {
    let eps = Tol::witness().eps();
    let pose = Affine3::translation(Vec3::new(0.3, 0.1, 0.2))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 2.0, 3.0).normalize(), 0.3);
    let mut lines = Vec::new();
    let apex_y = -0.3;
    for d in [0.5 * eps, 3.0 * eps, 30.0 * eps, 1e-7, 1e-6] {
        for (w, off) in [(0.1, 0.5), (0.3, -0.5)] {
            let y0 = apex_y + d;
            let label = format!("near rim {d:e}, w {w}, off {off}ε");
            let built = std::panic::catch_unwind(|| {
                frustum_and_virtual_apex_box((apex_y, y0), &pose, (w, off * eps))
            });
            let Ok([(frustum, sf), (boxed, sb)]) = built else {
                lines.push(format!("{label}: FIXTURE PANIC"));
                continue;
            };
            lines.push(format!(
                "{label}: {}",
                review_pose_facts(&frustum, &boxed, (y0, 1.0), &pose)
            ));
            lines.extend(review_frustum_ops(
                &label,
                (&frustum, &sf),
                (&boxed, &sb),
                apex_y,
                w,
                &[(y0, 1.0)],
                &pose,
                4.0 * eps,
            ));
        }
    }
    review_report(lines);
}

/// Two lumps on one cone carrier: the frustum of
/// [`frustum_and_virtual_apex_box`] from `y0` to 1 less the slab
/// `y ∈ [ya, yb]`, and its box.
fn review_two_lumps(
    (apex_y, y0): (f64, f64),
    (ya, yb): (f64, f64),
    pose: &Affine3<f64>,
    (w, shift): (f64, f64),
) -> Result<(AtRestBody<f64>, Solid, AtRestBody<f64>, Solid, String), String> {
    let tol = Tol::witness();
    let t = FRAC_PI_6.tan();
    let [(frustum, _), (boxed, sb)] = frustum_and_virtual_apex_box((apex_y, y0), pose, (w, shift));
    let slab = finished(
        "the slab",
        topo::transform_rigid(
            &brick((-2.0, 2.0), (ya, yb), (-2.0, 2.0), tol),
            &geom_core::test_support::rigid(pose, tol),
        )
        .unwrap(),
        tol,
    );
    let lumps = match topo::subtract(&frustum, &slab, tol) {
        Ok(topo::BooleanResult::Body(b)) => b.body,
        other => return Err(format!("the slab cut: {:?}", other.map(|_| ()))),
    };
    let cones: Vec<_> = lumps
        .faces()
        .filter(|(f, _)| matches!(surface_of(&lumps, *f), Surface::Cone(_)))
        .map(|(_, face)| face.surface)
        .collect();
    let mut keys = Vec::new();
    for k in &cones {
        if !keys.contains(k) {
            keys.push(*k);
        }
    }
    let facts = format!("{} cone faces on {} surface keys", cones.len(), keys.len());
    let sf = Solid::Lumps(vec![
        Solid::Revolved {
            y0,
            y1: ya,
            r0: (y0 - apex_y) * t,
            k: t,
            window: None,
        },
        Solid::Revolved {
            y0: yb,
            y1: 1.0,
            r0: (yb - apex_y) * t,
            k: t,
            window: None,
        },
    ])
    .posed(*pose);
    Ok((lumps, sf, boxed, sb, facts))
}

fn review_two_faces_lines() -> Vec<String> {
    let eps = Tol::witness().eps();
    let pose = Affine3::translation(Vec3::new(0.3, 0.1, 0.2))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 2.0, 3.0).normalize(), 0.3);
    let apex_y = -0.3;
    let (ya, yb) = (0.0, 0.25);
    let mut lines = Vec::new();
    for dn in [0.2, 1e-4, 1e-6, 1e-8] {
        for (w, off) in [(0.1, 0.5), (0.3, -0.5)] {
            let y0 = apex_y + dn;
            let label = format!("two lumps, near rim {dn:e}, w {w}, off {off}ε");
            let built = std::panic::catch_unwind(|| {
                review_two_lumps((apex_y, y0), (ya, yb), &pose, (w, off * eps))
            });
            let (lumps, sf, boxed, sb, facts) = match built {
                Err(e) => {
                    lines.push(format!("{label}: FIXTURE PANIC {}", review_panic_text(&*e)));
                    continue;
                }
                Ok(Err(e)) => {
                    lines.push(format!("{label}: FIXTURE {e}"));
                    continue;
                }
                Ok(Ok(x)) => x,
            };
            lines.push(format!(
                "{label}: {facts}; near {}; far {}",
                review_pose_facts(&lumps, &boxed, (y0, ya), &pose),
                review_pose_facts(&lumps, &boxed, (yb, 1.0), &pose)
            ));
            lines.extend(review_frustum_ops(
                &label,
                (&lumps, &sf),
                (&boxed, &sb),
                apex_y,
                w,
                &[(y0, ya), (yb, 1.0)],
                &pose,
                4.0 * eps,
            ));
        }
    }
    lines
}

/// **Claim 4, two faces on one cone carrier**, one near the apex and one
/// far.
#[test]
fn review_probe_two_faces_on_one_carrier() {
    review_report(review_two_faces_lines());
}

/// The same under mutant 7 (the region is the first face pair's meet).
#[test]
fn review_probe_two_faces_on_one_carrier_m7() {
    geom_brep::REVIEW_MUTANT.store(7, std::sync::atomic::Ordering::SeqCst);
    review_report(review_two_faces_lines());
}

/// **Claim 4, the countersink moved**: the seam on the section plane, other
/// poses and shifts.
#[test]
fn review_probe_countersink_variants() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let sink_foot = H - (R - RH);
    let apex_y = H - R;
    let alpha = core::f64::consts::FRAC_PI_4;
    let meridian_area = (1.0 - RH) * H - (R - RH).powi(2) / 2.0;
    let sink = (R - RH) * PI / 3.0 * (RH * RH + RH * R + R * R);
    let vp = PI * H - PI * RH * RH * sink_foot - sink;
    let vb = 3.0 * 6.0 * 6.0;
    let mut lines = Vec::new();
    for (what, pose) in [
        ("axes", Affine3::identity()),
        ("oblique2", review_oblique2()),
    ] {
        for spin in [0.0, FRAC_PI_2] {
            for (w, off) in [(alpha, 0.0), (alpha, 0.4), (0.2, -0.4), (0.6, 0.3)] {
                let shift = off * eps;
                let label = format!("countersink {what}, spin {spin:.3}, w {w:.3}, off {off}ε");
                let built = std::panic::catch_unwind(|| countersunk_plate(&pose, spin));
                let Ok((plate, [disc, void])) = built else {
                    lines.push(format!("{label}: FIXTURE PANIC"));
                    continue;
                };
                let bx = [(0.0, 3.0), (-3.0, 3.0), (-3.0, 3.0)];
                let apex_local = p(0.0, apex_y, 0.0);
                let local =
                    Affine3::rotation_about_axis(apex_local, Vec3::new(0.0, 0.0, 1.0), w - alpha)
                        * Affine3::translation(
                            (apex_local - Point3::origin()) + Vec3::new(shift, 0.0, 0.0),
                        );
                let turn = pose * local;
                let boxed = finished(
                    "the box",
                    topo::transform_rigid(
                        &brick(bx[0], bx[1], bx[2], tol),
                        &geom_core::test_support::rigid(&turn, tol),
                    )
                    .unwrap(),
                    tol,
                );
                let sb = Solid::Brick(bx).posed(turn);
                let plate_depth = |q: Point3<f64>| Op::Subtract.depth(&disc, &void, q);
                let vi = countersunk_cut_volume(w - alpha, shift);
                let slack = 4.0 * eps * meridian_area / w.sin();
                let points: Vec<_> =
                    solid_truth::grid(p(-1.1, -0.05, -1.1), p(1.1, H + 0.05, 1.1), 8)
                        .into_iter()
                        .map(|q| pose.transform_point(q))
                        .collect();
                let ops: [(&str, &dyn Fn() -> ReviewGot, f64, &Truth<'_>); 6] = [
                    (
                        "P∪B",
                        &|| topo::union(&plate, &boxed, tol),
                        vp + vb - vi,
                        &|q| plate_depth(q).max(sb.depth(q)),
                    ),
                    (
                        "B∪P",
                        &|| topo::union(&boxed, &plate, tol),
                        vp + vb - vi,
                        &|q| plate_depth(q).max(sb.depth(q)),
                    ),
                    (
                        "P∩B",
                        &|| topo::intersect(&plate, &boxed, tol),
                        vi,
                        &|q| plate_depth(q).min(sb.depth(q)),
                    ),
                    (
                        "B∩P",
                        &|| topo::intersect(&boxed, &plate, tol),
                        vi,
                        &|q| plate_depth(q).min(sb.depth(q)),
                    ),
                    (
                        "P∖B",
                        &|| topo::subtract(&plate, &boxed, tol),
                        vp - vi,
                        &|q| plate_depth(q).min(-sb.depth(q)),
                    ),
                    (
                        "B∖P",
                        &|| topo::subtract(&boxed, &plate, tol),
                        vb - vi,
                        &|q| sb.depth(q).min(-plate_depth(q)),
                    ),
                ];
                for (name, run, v, truth) in ops {
                    let what = format!("{label}, {name}");
                    let o =
                        review_outcome(&what, run, v, 1e-9 * v.max(1.0) + slack, truth, &points);
                    lines.push(format!("{what}: {o}"));
                }
            }
        }
    }
    review_report(lines);
}

/// Two lumps on one carrier at shallow `w`, where the near face's window
/// may not serve the line pair while the far face's does; and each lump's
/// frustum alone as a control.
fn review_shallow_lines() -> Vec<String> {
    let eps = Tol::witness().eps();
    let pose = Affine3::translation(Vec3::new(0.3, 0.1, 0.2))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 2.0, 3.0).normalize(), 0.3);
    let apex_y = -0.3;
    let (ya, yb) = (0.0, 0.25);
    let mut lines = Vec::new();
    let dn = if eps > 1e-7 { 1e-4 } else { 1e-6 };
    for w in [0.005, 0.01, 0.02, 0.05] {
        let off = 0.5;
        let y0 = apex_y + dn;
        let label = format!("shallow two lumps, near rim {dn:e}, w {w}, off {off}ε");
        let built = std::panic::catch_unwind(|| {
            review_two_lumps((apex_y, y0), (ya, yb), &pose, (w, off * eps))
        });
        match built {
            Err(e) => lines.push(format!("{label}: FIXTURE PANIC {}", review_panic_text(&*e))),
            Ok(Err(e)) => lines.push(format!("{label}: FIXTURE {e}")),
            Ok(Ok((lumps, sf, boxed, sb, facts))) => {
                lines.push(format!(
                    "{label}: {facts}; near {}; far {}",
                    review_pose_facts(&lumps, &boxed, (y0, ya), &pose),
                    review_pose_facts(&lumps, &boxed, (yb, 1.0), &pose)
                ));
                lines.extend(review_frustum_ops(
                    &label,
                    (&lumps, &sf),
                    (&boxed, &sb),
                    apex_y,
                    w,
                    &[(y0, ya), (yb, 1.0)],
                    &pose,
                    4.0 * eps,
                ));
            }
        }
        // Controls: the far frustum alone.
        let label = format!("shallow far frustum alone [{yb}, 1], w {w}, off {off}ε");
        if let Ok([(frustum, sf), (boxed, sb)]) = std::panic::catch_unwind(|| {
            frustum_and_virtual_apex_box((apex_y, yb), &pose, (w, off * eps))
        }) {
            lines.push(format!(
                "{label}: {}",
                review_pose_facts(&frustum, &boxed, (yb, 1.0), &pose)
            ));
            lines.extend(review_frustum_ops(
                &label,
                (&frustum, &sf),
                (&boxed, &sb),
                apex_y,
                w,
                &[(yb, 1.0)],
                &pose,
                4.0 * eps,
            ));
        }
    }
    lines
}

#[test]
fn review_probe_two_faces_shallow() {
    review_report(review_shallow_lines());
}

#[test]
fn review_probe_two_faces_shallow_m7() {
    geom_brep::REVIEW_MUTANT.store(7, std::sync::atomic::Ordering::SeqCst);
    review_report(review_shallow_lines());
}

/// Two frusta on both nappes of one cone (apex at `apex_y`, half-angle
/// π/6 about `y`): `y ∈ [apex_y + 0.25, 1]` and `[apex_y − 1, apex_y −
/// 0.25]`, revolved from one meridian of two loops, posed.
fn review_bowtie(apex_y: f64, pose: &Affine3<f64>) -> Result<(AtRestBody<f64>, String), String> {
    let tol = Tol::witness();
    let t = FRAC_PI_6.tan();
    let up = ProfileLoop::polygon([
        Point2::new(0.0, apex_y + 0.25),
        Point2::new(0.25 * t, apex_y + 0.25),
        Point2::new(1.3 * t, 1.0),
        Point2::new(0.0, 1.0),
    ]);
    let down = ProfileLoop::polygon([
        Point2::new(0.0, apex_y - 1.0),
        Point2::new(1.0 * t, apex_y - 1.0),
        Point2::new(0.25 * t, apex_y - 0.25),
        Point2::new(0.0, apex_y - 0.25),
    ]);
    let made = std::panic::catch_unwind(|| {
        revolve(&validated(vec![up, down]), axis_y(), Revolution::Full, tol)
    })
    .map_err(|e| format!("revolve panicked: {}", review_panic_text(&*e)))?
    .map_err(|e| format!("revolve refused: {e:?}"))?;
    let mut body = made.body.into_body();
    body.merge_coplanar_faces(tol).unwrap();
    let body = topo::transform_rigid(&body, &geom_core::test_support::rigid(pose, tol)).unwrap();
    let body = finished("the bowtie", body, tol);
    let cones: Vec<_> = body
        .faces()
        .filter(|(f, _)| matches!(surface_of(&body, *f), Surface::Cone(_)))
        .map(|(_, face)| face.surface)
        .collect();
    let mut keys = Vec::new();
    for k in &cones {
        if !keys.contains(k) {
            keys.push(*k);
        }
    }
    Ok((
        body,
        format!("{} cone faces on {} surface keys", cones.len(), keys.len()),
    ))
}

/// **Claim 4/1: a cover whose axis window straddles the apex while no
/// face reaches it**: frusta on both nappes of one carrier, a box face
/// through (or near) the apex.
#[test]
fn review_probe_bowtie_two_nappes() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let t = FRAC_PI_6.tan();
    let apex_y = -0.3;
    let mut lines = Vec::new();
    for (pname, pose) in [
        ("axes", Affine3::identity()),
        (
            "oblique",
            Affine3::translation(Vec3::new(0.3, 0.1, 0.2))
                * Affine3::rotation_about_axis(
                    Point3::origin(),
                    Vec3::new(1.0, 2.0, 3.0).normalize(),
                    0.3,
                ),
        ),
    ] {
        for (w, off) in [(0.1, 0.0), (0.1, 0.5), (0.3, -0.5), (0.6, 0.0)] {
            let label = format!("bowtie {pname}, w {w}, off {off}ε");
            let (body, facts) = match review_bowtie(apex_y, &pose) {
                Ok(x) => x,
                Err(e) => {
                    lines.push(format!("{label}: FIXTURE {e}"));
                    continue;
                }
            };
            let [(_, _), (boxed, sb)] =
                frustum_and_virtual_apex_box((apex_y, 0.25), &pose, (w, off * eps));
            let sf = Solid::Lumps(vec![
                Solid::Revolved {
                    y0: apex_y - 1.0,
                    y1: apex_y - 0.25,
                    r0: 1.0 * t,
                    k: -t,
                    window: None,
                },
                Solid::Revolved {
                    y0: apex_y + 0.25,
                    y1: 1.0,
                    r0: 0.25 * t,
                    k: t,
                    window: None,
                },
            ])
            .posed(pose);
            // Volumes by slices: r = |y − apex|·t, the box face's chord at
            // c = (y − apex)·tan(π/6 − w) from the axis.
            let tp = (FRAC_PI_6 - w).tan();
            let slab = |ya: f64, yb: f64| {
                let n = 40000;
                let (mut vf, mut vi) = (0.0, 0.0);
                for i in 0..n {
                    let y = ya + (yb - ya) * (i as f64 + 0.5) / n as f64;
                    let r = (y - apex_y).abs() * t;
                    let c = ((y - apex_y) * tp + off * eps / (FRAC_PI_6 - w).cos()).clamp(-r, r);
                    vf += PI * r * r;
                    vi += r * r * (c / r).acos() - c * (r * r - c * c).max(0.0).sqrt();
                }
                let h = (yb - ya) / n as f64;
                (vf * h, vi * h)
            };
            let (f1, i1) = slab(apex_y - 1.0, apex_y - 0.25);
            let (f2, i2) = slab(apex_y + 0.25, 1.0);
            let (vf, vi, vb) = (f1 + f2, i1 + i2, 32.0);
            let points: Vec<_> = solid_truth::grid(p(-0.7, -1.35, -0.7), p(0.7, 1.05, 0.7), 8)
                .into_iter()
                .map(|q| pose.transform_point(q))
                .collect();
            lines.push(format!("{label}: {facts}"));
            let ops: [(&str, &dyn Fn() -> ReviewGot, f64, Op, bool); 6] = [
                (
                    "F∪B",
                    &|| topo::union(&body, &boxed, tol),
                    vf + vb - vi,
                    Op::Union,
                    false,
                ),
                (
                    "B∪F",
                    &|| topo::union(&boxed, &body, tol),
                    vf + vb - vi,
                    Op::Union,
                    false,
                ),
                (
                    "F∩B",
                    &|| topo::intersect(&body, &boxed, tol),
                    vi,
                    Op::Intersect,
                    false,
                ),
                (
                    "B∩F",
                    &|| topo::intersect(&boxed, &body, tol),
                    vi,
                    Op::Intersect,
                    false,
                ),
                (
                    "F∖B",
                    &|| topo::subtract(&body, &boxed, tol),
                    vf - vi,
                    Op::Subtract,
                    false,
                ),
                (
                    "B∖F",
                    &|| topo::subtract(&boxed, &body, tol),
                    vb - vi,
                    Op::Subtract,
                    true,
                ),
            ];
            for (name, run, v, op, swap) in ops {
                let what = format!("{label}, {name}");
                let truth = |q: Point3<f64>| {
                    if swap {
                        op.depth(&sb, &sf, q)
                    } else {
                        op.depth(&sf, &sb, q)
                    }
                };
                // The shift moves the face by `off·ε`: a slab of that
                // depth across the bodies' section.
                let o = review_outcome(
                    &what,
                    run,
                    v,
                    1e-8 * v.max(1.0) + 10.0 * eps,
                    &truth,
                    &points,
                );
                lines.push(format!("{what}: {o}"));
            }
        }
    }
    review_report(lines);
}
