//! M2 PR 4 acceptance: extrusion end-to-end from profile data through
//! public ops only — the L-profile, the holed profile (ring path), arc
//! profiles (cylinder side patches, both smooth-join classes), both
//! extrusion directions with orientation verified, the error paths, and
//! D9 determinism. All tests are ε-parameterized (they read the run's
//! tolerance); the Interval lane lives in `extrude_interval.rs`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_8;
use profile::RawLoop;
use sweep::ExtrudeSide;

use geom::Surface;
use geom_brep::{EdgeDescription, newell_plane};
use geom_core::Tol;
use geom_core::{Band, Point2, Point3, RigidMotion, Vec3};
use profile::{Profile, ProfileLoop, SketchPlane, ValidatedProfile, test_support::bulge_loop};
use sweep::{ExtrudeError, Extruded, Extrusion, extrude};
use topo::readback::{EulerCounts, euler_counts};
use topo::{
    Body, EdgeKey, EulerOpError, FaceKey, LoopBoundary, validate, validate_closed,
    validate_geometric,
};

fn eps() -> f64 {
    Tol::witness().get().eps
}

fn validated(loops: Vec<ProfileLoop<f64>>) -> ValidatedProfile<f64> {
    Profile::new(SketchPlane::xy(), loops)
        .validate(Tol::witness())
        .unwrap()
}

/// The 6-vertex all-line L (counterclockwise).
fn l_loop() -> ProfileLoop<f64> {
    ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(2.0, 0.0),
        Point2::new(2.0, 1.0),
        Point2::new(1.0, 1.0),
        Point2::new(1.0, 2.0),
        Point2::new(0.0, 2.0),
    ])
}

/// A two-vertex circle (two semicircular arcs) centered at `(cx, cy)`
/// with radius `r`, counterclockwise as written.
fn circle_loop(cx: f64, cy: f64, r: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(cx - r, cy), 1.0),
        (Point2::new(cx + r, cy), 1.0),
    ])
}

/// (v, e, f, r) of a body.
fn counts(body: &Body<f64>) -> (i64, i64, i64, i64) {
    let EulerCounts { v, e, f, r, .. } = euler_counts(body);
    (v, e, f, r)
}

/// Asserts tiers 1–3 all pass.
fn assert_all_tiers(body: &Body<f64>) {
    assert_eq!(validate(body), Ok(()));
    assert_eq!(validate_closed(body), Ok(()));
    assert_eq!(validate_geometric(body, Tol::witness()), Ok(()));
}

/// The vertex points of a loop's cycle in `next` order.
fn loop_points(body: &Body<f64>, r#loop: topo::LoopKey) -> Vec<Point3<f64>> {
    let LoopBoundary::Cycle { first } = body.get_loop(r#loop).unwrap().boundary else {
        panic!("loop has no cycle");
    };
    body.loop_cycle(first)
        .unwrap()
        .iter()
        .map(|&he| {
            let v = body.get_half_edge(he).unwrap().start;
            *body.get_point(body.get_vertex(v).unwrap().point).unwrap()
        })
        .collect()
}

/// Plane/winding probe points of a loop in `next` order: each start
/// vertex plus its edge carrier's parameter midpoint, so loops with
/// fewer than three vertices (arc digons) still determine a plane.
fn loop_probe_points(body: &Body<f64>, r#loop: topo::LoopKey) -> Vec<Point3<f64>> {
    let LoopBoundary::Cycle { first } = body.get_loop(r#loop).unwrap().boundary else {
        panic!("loop has no cycle");
    };
    let mut pts = Vec::new();
    for he in body.loop_cycle(first).unwrap() {
        let he_data = body.get_half_edge(he).unwrap();
        pts.push(
            *body
                .get_point(body.get_vertex(he_data.start).unwrap().point)
                .unwrap(),
        );
        let ec = body
            .get_curve_geom(body.get_edge(he_data.edge).unwrap().curve)
            .unwrap();
        let ec = ec.certified().unwrap();
        let (t0, t1) = ec.params();
        pts.push(ec.carrier().eval((t0 + t1) * 0.5));
    }
    pts
}

/// The right-hand Newell normal of a face's outer loop in `next` order
/// — the outward normal under the interior-left convention.
fn outward_normal(body: &Body<f64>, face: FaceKey) -> Vec3<f64> {
    let outer = body.get_face(face).unwrap().outer;
    let pts = loop_probe_points(body, outer);
    let Surface::Plane { frame, .. } =
        newell_plane(&pts, pts[1] - pts[0], Band::linear(Tol::witness()).unwrap()).unwrap()
    else {
        panic!("newell returns a plane");
    };

    frame.axis()
}

/// The edge's stored description.
fn description(body: &Body<f64>, edge: EdgeKey) -> EdgeDescription<f64> {
    let curve = body.get_edge(edge).unwrap().curve;
    body.get_curve_geom(curve)
        .unwrap()
        .certified()
        .unwrap()
        .description()
        .clone()
}

/// The edge's **authority record** (U2 Q3): who determined its locus.
/// The datum that survived the `IsoCurve` / `MappedCurve` collapse —
/// a pushforward no longer says by BEING the description that a sketch
/// entity declared the locus, so it says it here.
fn authority(body: &Body<f64>, edge: EdgeKey) -> geom_brep::EdgeAuthority<f64> {
    let curve = body.get_edge(edge).unwrap().curve;
    body.get_curve_geom(curve)
        .unwrap()
        .certified()
        .unwrap()
        .authority()
}

/// **A conventional description the profile DECLARED**: an image in
/// `chart` that is not that chart's parameterization seam, carrying
/// the sketch entity's pushforward as its authority. The post-collapse
/// spelling of "this strut stays a `MappedCurve`" — stricter, because
/// it pins the chart the image is drawn in as well.
fn assert_declared_image_in(body: &Body<f64>, edge: EdgeKey, chart: topo::SurfaceKey) {
    match description(body, edge) {
        EdgeDescription::Chart(c) => {
            assert_eq!(c.surface, chart, "the image must be drawn in {chart:?}");
            assert!(!c.wrap, "a declared image is not the chart's seam");
        }
        other => panic!("expected a conventional chart image, got {other:?}"),
    }
    assert!(
        authority(body, edge).is_declared(),
        "a sketch entity under the sweep map determined this locus"
    );
}

#[test]
fn extruded_l_profile_passes_all_tiers() {
    // (a) The L-prism: 8 faces, genus 0, every join a corner.
    let t = extrude(
        &validated(vec![l_loop()]),
        Extrusion::Distance {
            depth: 1.5,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap();
    assert_all_tiers(&t.body);
    let (v, e, f, r) = counts(&t.body);
    assert_eq!((v, e, f, r), (12, 18, 8, 0));
    // Component Euler–Poincaré at rest: v − e + f − r = 2(1 − g), g = 0.
    assert_eq!(v - e + f - r, 2);
    // All-plane surfaces: 2 caps + 6 sides.
    assert_eq!(t.body.described_surfaces().count(), 8);
    assert!(
        t.body
            .described_surfaces()
            .all(|(_, s)| matches!(s, Surface::Plane { .. }))
    );
    // Every profile join is a corner: all six struts carry the upgraded
    // Intersection description (prefer-intrinsic, D2).
    assert_eq!(t.strut_edges()[0].len(), 6);
    for edge in t.strut_edges()[0].iter().map(|e| e.unwrap()) {
        assert!(matches!(
            description(&t.body, edge),
            EdgeDescription::Intersection { .. }
        ));
    }
    // Rim edges upgrade too (the ratified rim decision, M2 PR 4 fix
    // pass): every edge of the L-prism is definitely transverse, so all
    // 18 (6 struts + 12 rims) carry Intersection at rest.
    let intersections = t
        .body
        .curves()
        .filter(|(_, c)| {
            matches!(
                c.certified().map(topo::EdgeCurve::description),
                Some(EdgeDescription::Intersection { .. })
            )
        })
        .count();
    assert_eq!(intersections, 18);
    // Orientation: top cap outward along +z, bottom along −z.
    assert!(outward_normal(&t.body, t.regions[0].top).z > 0.99);
    assert!(outward_normal(&t.body, t.regions[0].bottom).z < -0.99);
}

#[test]
fn extruded_profile_with_hole_builds_the_ring_path() {
    // (b) Square outer + circular hole (two-vertex bulge loop): rings
    // in both caps, a two-face cylindrical hole wall sharing one
    // carrier surface, genus 1 (the boundary of a solid with a through
    // hole is a torus — v − e + f − r = 0 = 2(1 − g)).
    let outer = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(1.0, 1.0),
        Point2::new(0.0, 1.0),
    ]);
    let hole = circle_loop(0.5, 0.5, 0.1);
    let t = extrude(
        &validated(vec![outer, hole]),
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap();
    assert_all_tiers(&t.body);
    let (v, e, f, r) = counts(&t.body);
    assert_eq!((v, e, f, r), (12, 18, 8, 2));
    assert_eq!(v - e + f - r, 0); // g = 1
    // Both caps carry exactly one ring.
    assert_eq!(t.body.get_face(t.regions[0].top).unwrap().rings.len(), 1);
    assert_eq!(t.body.get_face(t.regions[0].bottom).unwrap().rings.len(), 1);
    // The hole wall is TWO faces (the carrier is split at the profile's
    // seam vertices) on ONE shared cylinder surface.
    assert_eq!(t.side_faces()[1].len(), 2);
    let k0 = t.body.get_face(t.side_faces()[1][0]).unwrap().surface;
    let k1 = t.body.get_face(t.side_faces()[1][1]).unwrap().surface;
    assert_eq!(k0, k1, "same-carrier hole walls share one surface key");
    assert!(matches!(
        t.body.get_surface(k0).unwrap(),
        Surface::Cylinder { .. }
    ));
    // The hole's joins are same-carrier smooth: ONE cylinder on both
    // sides under-determines the strut's locus, so it cannot be cited
    // as an Intersection and is described as an image in that one
    // chart, declared by the profile vertex's extrusion.
    //
    // **Re-expressed at PCURVE P-1b.** "Stays `MappedCurve`" was a
    // variant test; U2 collapsed the conventional forms into one, so
    // the variant no longer separates a declared locus from a derived
    // one. The authority record (U2 Q3) does, and the chart key — the
    // very key asserted shared two lines above — is now pinned too.
    for edge in t.strut_edges()[1].iter().map(|e| e.unwrap()) {
        assert_declared_image_in(&t.body, edge, k0);
    }
    // The outer square's corners upgrade to Intersection.
    for edge in t.strut_edges()[0].iter().map(|e| e.unwrap()) {
        assert!(matches!(
            description(&t.body, edge),
            EdgeDescription::Intersection { .. }
        ));
    }
    // Ring orientation: rings run clockwise viewed from outside, so
    // their next-order Newell normal points INTO the solid — opposite
    // the cap's outward normal.
    for cap in [t.regions[0].top, t.regions[0].bottom] {
        let outward = outward_normal(&t.body, cap);
        let ring = t.body.get_face(cap).unwrap().rings[0];
        let pts = loop_probe_points(&t.body, ring);
        let Surface::Plane { frame, .. } =
            newell_plane(&pts, pts[1] - pts[0], Band::linear(Tol::witness()).unwrap()).unwrap()
        else {
            panic!("plane");
        };
        let normal = frame.axis();
        assert!(normal.dot(outward) < -0.99, "ring winds against its cap");
    }
}

#[test]
fn rounded_square_exercises_tangent_line_arc_joins() {
    // (c) Rounded-corner square: 4 line + 4 arc segments, every join an
    // exact line–arc tangency — smooth joins across genuinely distinct
    // surfaces (plane–cylinder): distinct surface keys, conventional
    // MappedCurve struts.
    let b = FRAC_PI_8.tan();
    // All eight joints are exact tangencies. Each
    // vertex carries the bulge of the segment LEAVING it: the four
    // straight legs leave with 0, the four quarter-arcs with b.
    let lp = bulge_loop(vec![
        (Point2::new(0.25, 0.0), 0.0),
        (Point2::new(0.75, 0.0), b),
        (Point2::new(1.0, 0.25), 0.0),
        (Point2::new(1.0, 0.75), b),
        (Point2::new(0.75, 1.0), 0.0),
        (Point2::new(0.25, 1.0), b),
        (Point2::new(0.0, 0.75), 0.0),
        (Point2::new(0.0, 0.25), b),
    ]);
    let t = extrude(
        &validated(vec![lp]),
        Extrusion::Distance {
            depth: 0.5,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap();
    assert_all_tiers(&t.body);
    let (v, e, f, r) = counts(&t.body);
    assert_eq!((v, e, f, r), (16, 24, 10, 0));
    assert_eq!(v - e + f - r, 2);
    // 4 plane walls + 4 cylinder walls + 2 caps, no sharing.
    assert_eq!(t.body.described_surfaces().count(), 10);
    let cylinders = t
        .body
        .described_surfaces()
        .filter(|(_, s)| matches!(s, Surface::Cylinder { .. }))
        .count();
    assert_eq!(cylinders, 4);
    // All eight joins are smooth at first order — and since M5 PR 9
    // the upgrade pass descends one order (OQ7's must-carry at
    // construction): a line–arc tangency is JET-DETERMINATE (the
    // plane and cylinder DETERMINE the ruling; κ_rel = 1/r definite),
    // so the eight struts now carry the intrinsic TangentIntersection
    // description — the fillet-grade class, upgraded exactly as
    // transverse joins upgrade to Intersection.
    for edge in t.strut_edges()[0].iter().map(|e| e.unwrap()) {
        assert!(matches!(
            description(&t.body, edge),
            EdgeDescription::TangentIntersection { .. }
        ));
    }
    // The sixteen cap-wall rims are all transverse and upgrade to
    // Intersection (the ratified rim decision, M2 PR 4 fix pass).
    let intersections = t
        .body
        .curves()
        .filter(|(_, c)| {
            matches!(
                c.certified().map(topo::EdgeCurve::description),
                Some(EdgeDescription::Intersection { .. })
            )
        })
        .count();
    assert_eq!(intersections, 16);
    // Adjacent walls at each tangent join really are distinct surfaces.
    for j in 0..8 {
        let a = t.body.get_face(t.side_faces()[0][j]).unwrap().surface;
        let b = t
            .body
            .get_face(t.side_faces()[0][(j + 1) % 8])
            .unwrap()
            .surface;
        assert_ne!(a, b, "line–arc tangency keeps distinct surfaces");
    }
}

/// **An extruded arc's wall mints its radius under the convention's
/// row**, through the door: a disc's two arcs sweep one cylinder, whose
/// radius witness the extrude's log shows decided as a stated radius
/// (`geom::RadiusMint::Convention`) and under no other producer's row.
///
/// Mutant: `side_surface` minting under the offset's row
/// (`RadiusMint::Offset`) logs `geom::RadiusMint::Offset`.
#[test]
fn an_extruded_arcs_wall_mints_its_radius_under_the_conventions_row() {
    let log = geom_core::k_stats::Bracket::open();
    let t = extrude(
        &validated(vec![circle_loop(0.0, 0.0, 0.5)]),
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap();
    let recorded = log.finish();
    assert!(
        t.body.described_surfaces().any(|(_, s)| matches!(
            s,
            geom::Surface::Cylinder { radius, .. } if radius.get() == 0.5
        )),
        "the wall is the disc's cylinder"
    );
    let radius_rows: Vec<geom_core::Predicate> = recorded
        .verdicts
        .iter()
        .map(|v| v.predicate)
        .filter(|p| geom::RadiusMint::ALL.iter().any(|m| m.erased() == *p))
        .collect();
    assert!(
        !radius_rows.is_empty()
            && radius_rows
                .iter()
                .all(|&p| p == geom::RadiusMint::Convention.erased()),
        "the wall's radius is minted as a stated one: {radius_rows:?}"
    );
}

#[test]
fn disc_extrudes_to_a_shared_carrier_cylinder() {
    // (c continued) A two-arc disc: the wall is one carrier circle
    // split into two faces sharing ONE cylinder key (the arc–arc
    // same-carrier smooth-join class).
    let t = extrude(
        &validated(vec![circle_loop(0.0, 0.0, 0.5)]),
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap();
    assert_all_tiers(&t.body);
    let (v, e, f, r) = counts(&t.body);
    assert_eq!((v, e, f, r), (4, 6, 4, 0));
    assert_eq!(v - e + f - r, 2);
    // 2 cap planes + exactly one shared cylinder.
    assert_eq!(t.body.described_surfaces().count(), 3);
    let k0 = t.body.get_face(t.side_faces()[0][0]).unwrap().surface;
    let k1 = t.body.get_face(t.side_faces()[0][1]).unwrap().surface;
    assert_eq!(k0, k1);
    // Both joins smooth on ONE shared carrier: the surfaces
    // under-determine each strut's locus, so each is an image in that
    // single cylinder chart declared by the profile vertex's
    // extrusion — not an Intersection, which the shared key could not
    // support. (Pre-U2 this asserted the `MappedCurve` variant; the
    // authority record is where "the profile declared it" lives now,
    // and the shared chart is pinned besides.)
    for edge in t.strut_edges()[0].iter().map(|e| e.unwrap()) {
        assert_declared_image_in(&t.body, edge, k0);
    }
}

#[test]
fn d_profile_mixes_plane_and_cylinder_corners() {
    // (c continued) The D: one chord + one semicircular arc; both
    // joins are 90° corners, so both struts upgrade to plane×cylinder
    // Intersections.
    // The chord leaves (-1,0) straight; the closing semicircle leaves
    // (1,0) with bulge 1.
    let lp = bulge_loop(vec![
        (Point2::new(-1.0, 0.0), 0.0),
        (Point2::new(1.0, 0.0), 1.0),
    ]);
    let t = extrude(
        &validated(vec![lp]),
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap();
    assert_all_tiers(&t.body);
    let (v, e, f, r) = counts(&t.body);
    assert_eq!((v, e, f, r), (4, 6, 4, 0));
    assert_eq!(t.body.described_surfaces().count(), 4);
    for edge in t.strut_edges()[0].iter().map(|e| e.unwrap()) {
        assert!(matches!(
            description(&t.body, edge),
            EdgeDescription::Intersection { .. }
        ));
    }
}

#[test]
fn both_extrusion_directions_build_outward_solids() {
    // (d) ±normal with orientation verified: the cap on the far side of
    // the sweep is outward along w; the sketch-plane cap is outward
    // along −w.
    let vp = validated(vec![l_loop()]);
    let up = extrude(
        &vp,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap();
    assert_all_tiers(&up.body);
    assert!(outward_normal(&up.body, up.regions[0].top).z > 0.99);
    assert!(outward_normal(&up.body, up.regions[0].bottom).z < -0.99);

    let down = extrude(
        &vp,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Against,
        },
        Tol::witness(),
    )
    .unwrap();
    assert_all_tiers(&down.body);
    // Downward: the swept (top) cap sits at z = −1, outward −z; the
    // bottom cap keeps the sketch plane, outward +z.
    assert!(outward_normal(&down.body, down.regions[0].top).z < -0.99);
    assert!(outward_normal(&down.body, down.regions[0].bottom).z > 0.99);
    let top_pts = loop_points(
        &down.body,
        down.body.get_face(down.regions[0].top).unwrap().outer,
    );
    assert!(top_pts.iter().all(|p| (p.z + 1.0).abs() < 1e-12));

    // The vector form agrees with the distance form structurally.
    let vec_down = extrude(
        &vp,
        Extrusion::Vector(Vec3::new(0.0, 0.0, -1.0)),
        Tol::witness(),
    )
    .unwrap();
    assert_all_tiers(&vec_down.body);
    assert_eq!(counts(&vec_down.body), counts(&down.body));
    assert!(outward_normal(&vec_down.body, vec_down.regions[0].top).z < -0.99);

    // A holed profile extruded downward keeps its ring/genus structure.
    let outer = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(1.0, 1.0),
        Point2::new(0.0, 1.0),
    ]);
    let holed = extrude(
        &validated(vec![outer, circle_loop(0.5, 0.5, 0.1)]),
        Extrusion::Distance {
            depth: 0.5,
            side: ExtrudeSide::Against,
        },
        Tol::witness(),
    )
    .unwrap();
    assert_all_tiers(&holed.body);
    let (v, e, f, r) = counts(&holed.body);
    assert_eq!(v - e + f - r, 0); // g = 1
    assert!(outward_normal(&holed.body, holed.regions[0].top).z < -0.99);
}

#[test]
fn placed_profile_extrudes_along_its_own_normal() {
    // The placement is the profile's own: an exact rigid frame with
    // normal +y (u = ẑ, v = x̂), offset from the origin.
    let plane = SketchPlane::from_frame(RigidMotion::axes_zx(Point3::new(2.0, 1.0, 3.0)));
    let vp = Profile::new(plane, vec![l_loop()])
        .validate(Tol::witness())
        .unwrap();
    let t = extrude(
        &vp,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap();
    assert_all_tiers(&t.body);
    assert!(outward_normal(&t.body, t.regions[0].top).y > 0.99);
    assert!(outward_normal(&t.body, t.regions[0].bottom).y < -0.99);
}

/// **A depth is a size.** A definitely negative one refuses
/// `NegativeDepth`, carrying the side it was written with and the value
/// it saw, and its sentence quotes that value and names the OTHER side
/// as the recourse. Followed — the depth made positive, the side
/// flipped — it builds the very body the vector door builds along the
/// direction the signed depth used to mean, bit for bit. A depth within
/// the tolerance of zero, of either sign, stays `DegenerateExtrusion`:
/// only the definite arm gains the recourse.
#[test]
fn a_negative_depth_refuses_naming_the_other_side() {
    let vp = validated(vec![l_loop()]);
    let normal = vp.plane().normal().get();
    for side in ExtrudeSide::ALL {
        let err = extrude(
            &vp,
            Extrusion::Distance { depth: -1.0, side },
            Tol::witness(),
        )
        .unwrap_err();
        assert!(
            matches!(err, ExtrudeError::NegativeDepth { side: s, .. } if s == side),
            "{side:?}: {err:?}"
        );
        let text = err.render(geom_brep::recourse::Reading::Build);
        let problems = test_utils::refusal::problems("NegativeDepth", &text, &[], false);
        assert!(problems.is_empty(), "{problems:#?}");
        assert!(
            text.contains("evaluated to -1 m"),
            "the sentence quotes the value it refused: {text}"
        );
        assert!(
            text.contains(&format!("set the side to {}", side.flipped().noun())),
            "the recourse names the other side: {text}"
        );
        let mended = extrude(
            &vp,
            Extrusion::Distance {
                depth: 1.0,
                side: side.flipped(),
            },
            Tol::witness(),
        )
        .unwrap_or_else(|e| {
            panic!(
                "the recourse, followed, builds ({side:?}): {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
        // What `-1` along `side` meant before a depth was a size: one
        // unit toward the OTHER side.
        let toward = match side {
            ExtrudeSide::Along => normal * -1.0,
            ExtrudeSide::Against => normal,
        };
        let vector = extrude(&vp, Extrusion::Vector(toward), Tol::witness()).unwrap();
        assert_eq!(
            point_bits(&mended.body),
            point_bits(&vector.body),
            "{side:?}: the recourse builds the vector door's body"
        );
    }
    for depth in [-0.0, -0.5 * eps()] {
        assert_eq!(
            extrude(
                &vp,
                Extrusion::Distance {
                    depth,
                    side: ExtrudeSide::Along
                },
                Tol::witness()
            )
            .unwrap_err(),
            ExtrudeError::DegenerateExtrusion,
            "depth {depth}"
        );
    }
}

#[test]
fn error_paths_are_typed_and_leave_no_body() {
    let vp = validated(vec![l_loop()]);
    // In-plane vector: no normal component.
    assert_eq!(
        extrude(
            &vp,
            Extrusion::Vector(Vec3::new(1.0, 0.0, 0.0)),
            Tol::witness()
        )
        .unwrap_err(),
        ExtrudeError::DegenerateExtrusion
    );
    // Zero distance.
    assert_eq!(
        extrude(
            &vp,
            Extrusion::Distance {
                depth: 0.0,
                side: ExtrudeSide::Along
            },
            Tol::witness()
        )
        .unwrap_err(),
        ExtrudeError::DegenerateExtrusion
    );
    // Sliver distance: strictly inside the band (ε, K·ε) escalates.
    let err = extrude(
        &vp,
        Extrusion::Distance {
            depth: 3.0 * eps(),
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap_err();
    assert!(
        matches!(err, ExtrudeError::ExtrusionEscalated { ref source }
            if source.predicate == Some(sweep::ExtrusionRead::NormalComponent.erased())),
        "{err:?}"
    );
    // Oblique vector: definite normal + definite in-plane component.
    assert_eq!(
        extrude(
            &vp,
            Extrusion::Vector(Vec3::new(0.5, 0.0, 1.0)),
            Tol::witness()
        )
        .unwrap_err(),
        ExtrudeError::ObliqueExtrusion
    );
}

#[test]
fn a_definite_profile_corner_extruded_short_is_a_corner_at_rest() {
    // (e) A definite profile corner, turn angle θ = 3000ε, extruded
    // 1e-3: its wedge, levered at the strut's own length, would be
    // ≈ 3ε, in the band at every CI ε row. The strut levers it at its
    // walls' extent (`topo::wedge_reach`), the metre the profile corner
    // is definite at, so the corner is a corner: the body builds and
    // tier 3 (which refuses a conventional description on a definite
    // corner) passes.
    let theta = 3000.0 * eps();
    let lp = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(1.0 + theta.cos(), theta.sin()),
        Point2::new(0.0, 1.0),
    ]);
    let body = extrude(
        &validated(vec![lp]),
        Extrusion::Distance {
            depth: 1.0e-3,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("the short corner extrudes")
    .body;
    assert_eq!(topo::validate_geometric(&body, Tol::witness()), Ok(()));
}

#[test]
fn certification_failures_surface_the_report() {
    // A degenerate profile cannot exist post-validation, so corrupt the
    // extrusion instead: a poisoned vector escalates (typed, no panic).
    let vp = validated(vec![l_loop()]);
    let err = extrude(
        &vp,
        Extrusion::Vector(Vec3::new(0.0, 0.0, f64::NAN)),
        Tol::witness(),
    )
    .unwrap_err();
    assert!(
        matches!(err, ExtrudeError::ExtrusionEscalated { .. }),
        "{err:?}"
    );
    // And the Op wrapper carries certification reports verbatim when an
    // operator-level gate fires (exercised here through the public
    // sweep API only as the absence case: a clean build has none).
    let ok = extrude(
        &vp,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    );
    assert!(ok.is_ok());
    drop(ok);
    // Shape check: the error type embeds EulerOpError::DescriptionUncertified.
    fn _static_shape(e: EulerOpError) -> ExtrudeError {
        ExtrudeError::from(e)
    }
}

#[test]
fn rebuild_is_byte_identical() {
    // D9: identical input replays into a byte-identical body — keys,
    // points, certified parameter caches, certificates, surfaces.
    let dump = |t: &Extruded<f64>| {
        let mut s = String::new();
        for (k, p) in t.body.points() {
            s.push_str(&format!("{k:?} {p:?}\n"));
        }
        for (k, c) in t.body.curves() {
            match c.certified() {
                Some(c) => s.push_str(&format!(
                    "{k:?} {:?} {:?} {:?}\n",
                    c.description(),
                    c.params(),
                    c.certificate()
                )),
                None => s.push_str(&format!("{k:?} {c:?}\n")),
            }
        }
        for (k, srf) in t.body.described_surfaces() {
            s.push_str(&format!("{k:?} {srf:?}\n"));
        }
        for (k, f) in t.body.faces() {
            s.push_str(&format!("{k:?} {f:?}\n"));
        }
        s
    };
    let outer = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(1.0, 1.0),
        Point2::new(0.0, 1.0),
    ]);
    let build = || {
        extrude(
            &validated(vec![outer.clone(), circle_loop(0.5, 0.5, 0.1)]),
            Extrusion::Distance {
                depth: 1.0,
                side: ExtrudeSide::Along,
            },
            Tol::witness(),
        )
        .unwrap()
    };
    let a = build();
    let b = build();
    assert_eq!(dump(&a), dump(&b));
    assert_eq!(
        format!("{:?}", a.strut_edges()),
        format!("{:?}", b.strut_edges())
    );
    assert_eq!(
        format!("{:?}", a.side_faces()),
        format!("{:?}", b.side_faces())
    );
}

#[test]
fn dual_lane_value_channel_matches_f64_bitwise() {
    // The Dual build takes the identical decision path; certificate
    // value channels equal the f64 build bitwise (tangent data never
    // decides).
    use geom_core::{Dual, Dual64};
    let f = extrude(
        &validated(vec![l_loop()]),
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap();
    let dp = Profile::new(
        SketchPlane::<Dual64>::xy(),
        vec![l_loop().fixture_at(Dual::constant)],
    )
    .validate(Tol::witness())
    .unwrap();
    let d = extrude(
        &dp,
        Extrusion::Distance {
            depth: Dual::constant(1.0),
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap();
    // The dual takes the `_structural` twin: the whole battery holding no
    // certified lane (check 7 through the closed form, which computes on
    // this planar body), and where the certificates compared below are
    // produced — and the f64 row beside it runs the composed door on the
    // same construction, so both scalars answer the same question.
    assert_eq!(
        topo::validate_geometric_structural(&d.body, Tol::witness()),
        Ok(())
    );
    assert_eq!(validate_geometric(&f.body, Tol::witness()), Ok(()));
    // The dual's edges carry no certificate (DL3), and their intervals are
    // the vertices' own; what each edge computes at its scalar — its
    // carrier, the carrier at its interval's middle, and check 2's turn —
    // is the f64 build's, value channel for value channel.
    let fc = topo::test_support::computed_edge_channels(&f.body, |x| x);
    let dc = topo::test_support::computed_edge_channels(&d.body, |x| x.value);
    assert!(!fc.is_empty(), "the row compares edges");
    assert_eq!(fc, dc);
}

/// Every stored vertex point's coordinate bits, sorted, beside the
/// body's census: equal for two bodies only when they agree bit for bit
/// on where every vertex is and how many entities they hold.
fn point_bits(body: &Body<f64>) -> (usize, usize, usize, Vec<[u64; 3]>) {
    let mut coords: Vec<[u64; 3]> = body
        .vertex_points()
        .map(|(_, p)| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()])
        .collect();
    coords.sort_unstable();
    (
        body.vertices().count(),
        body.edges().count(),
        body.faces().count(),
        coords,
    )
}

/// **Two builders of one box describe it identically, edge for edge.**
/// The Euler-built box (`topo::test_support::brick`, described by
/// `describe_as_intersections`) and the extruded one
/// (`sweep::test_support::prism_at` over the same rectangle) are one
/// topology, and each edge's intrinsic description names one locus, so
/// the two descriptions are equal — whatever order each builder named
/// the surfaces in. Before `SurfacePair` the extrude path wrote the
/// four bottom rims `(cap, wall)` and the describer `(he_plus,
/// he_minus)`, and 8 of the 12 edges compared equal.
#[test]
fn an_extruded_box_and_an_euler_box_describe_every_edge_alike() {
    let tol = Tol::witness();
    let (x, y, z) = ((0.0, 2.0), (0.0, 1.0), (0.0, 3.0));
    let euler: Body<f64> = topo::test_support::brick(x, y, z, tol);
    let corners = [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
    let extruded: Body<f64> = sweep::test_support::prism_at(
        corners.map(|(u, v)| (Point2::new(u, v), 0.0)).to_vec(),
        z.0,
        z.1 - z.0,
        tol,
    );
    let edges = |b: &Body<f64>| b.edges().map(|(k, _)| k).collect::<Vec<EdgeKey>>();
    assert_eq!(
        edges(&euler),
        edges(&extruded),
        "one edge arena, key for key"
    );
    let description = |b: &Body<f64>, k: EdgeKey| {
        b.get_curve_geom(b.get_edge(k).unwrap().curve)
            .and_then(topo::CurveGeom::certified)
            .unwrap_or_else(|| panic!("{k:?} is certified"))
            .description()
            .clone()
    };
    let mut intrinsic = 0;
    for k in edges(&euler) {
        let (a, b) = (description(&euler, k), description(&extruded, k));
        assert!(
            matches!(a, EdgeDescription::Intersection { .. }),
            "{k:?}: the box edge is an intersection: {a:?}"
        );
        assert_eq!(a.pair(), b.pair(), "{k:?}: one surface pair");
        assert_eq!(format!("{a:?}"), format!("{b:?}"), "{k:?}: one description");
        intrinsic += 1;
    }
    assert_eq!(intrinsic, 12, "every edge of the box was compared");
}

/// **A profile with no loops validates, and every sweep refuses it at
/// its own door**: the empty region sweeps nothing. The extrude, the
/// revolve refuse `EmptyProfile` in its words; a loft names the first
/// empty section in the same words, and a path sweep its one profile.
#[test]
fn a_profile_with_no_loops_refuses_at_every_sweep() {
    use sweep::{LoftError, ProfileRefusal, Revolution, RevolveAxis, RevolveError, SkinError};
    const WORDS: &str =
        "the profile has no loops — nothing to sweep. Recourse: add a loop to the profile";
    let tol = Tol::witness();
    let at = |z: f64| SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
    let empty = Profile::<f64>::new(at(0.0), vec![])
        .validate(tol)
        .expect("no loops validates");
    let extruded = extrude(
        &empty,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        tol,
    )
    .map(|_| ());
    assert_eq!(extruded, Err(ExtrudeError::EmptyProfile), "extrude");
    assert_eq!(
        ExtrudeError::EmptyProfile.render(geom_brep::recourse::Reading::Build),
        WORDS,
        "extrude"
    );
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: geom_core::Vec2::new(0.0, 1.0),
    };
    let revolved = sweep::revolve(&empty, axis, Revolution::Full, tol).map(|_| ());
    assert_eq!(revolved, Err(RevolveError::EmptyProfile), "revolve");
    assert_eq!(
        RevolveError::EmptyProfile.render(geom_brep::recourse::Reading::Build),
        WORDS,
        "revolve"
    );

    let in_section_1 = SkinError::Section {
        section: 1,
        source: ProfileRefusal::Empty,
    };
    assert_eq!(
        in_section_1.to_string(),
        format!("in loft section 2, {WORDS}"),
        "a loft's section"
    );
    let square = Profile::new(at(1.0), vec![l_loop()])
        .validate(tol)
        .expect("the L validates");
    let lofted = sweep::loft_profiles(&[square, empty.clone().on_plane(at(2.0))], 1, tol);
    assert!(
        matches!(&lofted, Err(LoftError::Skin(e)) if *e == in_section_1),
        "loft_profiles names the empty section: {:?}",
        lofted.map(|_| ())
    );
    let sections: Vec<sweep::Section> = vec![vec![l_loop()], vec![]];
    let lofted = sweep::loft_body(&sections, &[at(0.0), at(1.0)], 1, tol);
    assert!(
        matches!(&lofted, Err(LoftError::Skin(e)) if *e == in_section_1),
        "loft_body names the empty section: {:?}",
        lofted.map(|_| ())
    );

    // A path sweep's caller passed one profile: its words, no section.
    let one_profile = SkinError::Profile(ProfileRefusal::Empty);
    assert_eq!(
        one_profile.to_string(),
        format!("in the path sweep, {WORDS}"),
        "a path sweep"
    );
    let path = sweep::segment_curve(geom_brep::SketchSegment::Line(
        geom_brep::SketchLine::through(Point2::new(0.0, 0.0), Point2::new(1.0, 0.0))
            .expect("two distinct points"),
    ))
    .expect("a straight path");
    let no_loops: Vec<ProfileLoop<f64>> = Vec::new();
    let swept = sweep::sweep_geometry(&no_loops, at(0.0), &path, 3, 1, tol);
    assert!(
        matches!(&swept, Err(e) if *e == one_profile),
        "sweep_geometry: {:?}",
        swept.map(|_| ())
    );
    let swept = sweep::sweep_body(&no_loops, at(0.0), &path, 3, 1, tol);
    assert!(
        matches!(&swept, Err(LoftError::Skin(e)) if *e == one_profile),
        "sweep_body: {:?}",
        swept.map(|_| ())
    );
}
