//! In-crate tier-3 tests (M2 PR 3): the corruption directions only the
//! raw arenas can reach — a certified body whose stored geometry is
//! then made wrong must be caught by [`crate::validate_geometric`]'s
//! re-checks at rest (the other half of the attachment/at-rest pair;
//! the attachment-side rejections live in `tests/geometric_cube.rs`).
//!
//! The corruptions here replace whole arena entries (an [`EdgeCurve`]
//! is only constructible certified, so "a wrong cache" means "a
//! certified cache for *different* data sitting at this edge's slot" —
//! exactly what re-certification against the edge's own endpoints
//! exists to catch).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::solid_contain::SolidPointRead;
use geom::{NurbsSurface, Surface};
use geom_brep::EdgeCurveSpec;
use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};

use crate::Body;
use crate::construction::{MefSite, MevSite};
use crate::euler::FaceSurface;
use crate::fixtures::{refile_shells, test_curve};
use crate::policy_lane::KernelSite;
use crate::validate::{ValidationError, validate, validate_geometric, wedge_reading};
use geom_brep::WedgeEnd;
use geom_core::Indeterminate;
use geom_core::Tol;

/// A geometric digon pillow: two vertices, two chord edges, two
/// coplanar faces (the z = 0 plane on both sides) — the minimal body
/// checks 1–6 pass clean, and the coplanar-split smooth-dihedral case.
pub(crate) fn coplanar_pillow(tol: Tol) -> (Body<f64>, crate::construction::MefCreated) {
    let mut body = Body::<f64>::new();
    let seed = body
        .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    let seg = body
        .mev_line(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            Point3::new(1.0, 0.0, 0.0),
            tol,
        )
        .unwrap();
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
    };
    let split = body
        .mef(
            MefSite::Chords {
                he1: seg.he_plus,
                he2: seg.he_minus,
            },
            EdgeCurveSpec::line_between(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)),
            FaceSurface::New {
                surface: plane.clone(),
                sense: geom_brep::FaceSense::ALONG,
            },
            tol,
        )
        .unwrap();
    // The seed face shares the same geometric plane under its own key
    // (identical-by-construction would share the KEY in a sweep; here
    // the point is the smooth-dihedral classification, which compares
    // the surfaces' tangent planes, not their keys).
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: plane,
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    // Both chords were built through the SCAFFOLDING door, because
    // neither face's surface existed when its `mev`/`mef` ran. The
    // body is at rest now and both faces have charts, so both edges
    // are re-described where they rest (D3's transience fence — tier
    // 3 refuses a scaffold on a body with faces).
    let chart = body.get_face(split.face).unwrap().surface;
    for e in [seg.edge, split.edge] {
        let spec =
            EdgeCurveSpec::line_between(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0))
                .at_rest_in_chart(chart, false);
        body.set_edge_curve(e, spec, tol).unwrap();
    }
    (body, split)
}

/// **The pillow at rest: check 7 is its one reading finding.** Its two
/// faces are digons of zero area on one plane, so no face offers a ray to
/// aim and its volume is zero: a solid whose orientation no reading
/// decides (D1 tier 3). Both faces wear the plane facing one way, so
/// check 12 reads them one face across each chord; every other check of
/// the tier passes.
fn assert_pillow_rests(body: &Body<f64>, tol: Tol) {
    let found = validate_geometric(body, tol);
    let found = crate::test_support::but_mergeable_at(
        found,
        // Both of its edges: the merge's surgery refuses two digons of
        // zero area (an outline would shrink to a vertex), so its kill set
        // is not there to read, and check 12 reads each chord a glue.
        &body.edges().map(|(k, _)| k).collect::<Vec<_>>(),
    );
    assert!(
        matches!(
            found.as_slice(),
            [ValidationError::OrientationUndecided {
                reading: crate::OrientationUnread::Volume { .. },
                ..
            }]
        ),
        "the pillow's findings are its unread orientation and its one plane: {found:?}"
    );
}

#[test]
fn coplanar_split_is_smooth_and_only_its_orientation_unread() {
    let tol = Tol::witness();
    let (body, _) = coplanar_pillow(tol);
    assert_pillow_rests(&body, tol);
}

/// **The transience fence** (U2's Q2 as corrected, 2026-08-27), red
/// then green on ONE edge of one body.
///
/// RED: the scaffolding door describes a locus for an edge whose
/// surfaces do not exist yet. Put that description back on an edge of
/// a body AT REST — two faces, two charts — and tier 3 names it.
///
/// GREEN: the same edge, same carrier, same interval, described where
/// it rests (an image in the chart it lies in) validates clean. Only
/// the description moves, which is the whole content of the fence.
#[test]
fn a_scaffold_at_rest_is_refused_and_the_chart_description_is_not() {
    let tol = Tol::witness();
    let (mut body, split) = coplanar_pillow(tol);
    assert_pillow_rests(&body, tol);

    // RED — back through the scaffolding door.
    let scaffolded =
        EdgeCurveSpec::line_between(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
    body.set_edge_curve(split.edge, scaffolded.clone(), tol)
        .expect("the door itself is legal: certification is not where the fence lives");
    let errors = validate_geometric(&body, tol).expect_err("a scaffold at rest is refused");
    assert!(
        errors.contains(&ValidationError::ScaffoldAtRest { edge: split.edge }),
        "tier 3 must name the scaffolded edge, got {errors:?}",
    );

    // GREEN — the same edge described where it rests.
    let chart = body.get_face(split.face).unwrap().surface;
    body.set_edge_curve(split.edge, scaffolded.at_rest_in_chart(chart, false), tol)
        .unwrap();
    assert_pillow_rests(&body, tol);
}

/// The other half of the fence: the door it exists to keep open. An
/// edge whose surfaces genuinely do not exist yet — a `mev` chord in a
/// half-built ring — carries a scaffolding description and is NOT
/// refused, because the fence is TRANSIENCE and this edge is transient.
#[test]
fn the_scaffolding_door_still_passes_mid_construction() {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    let seed = body
        .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    body.mev_line(
        MevSite::Lone {
            r#loop: seed.r#loop,
        },
        Point3::new(1.0, 0.0, 0.0),
        tol,
    )
    .unwrap();
    // No surface anywhere yet, so the chord could not name a chart
    // even in principle — and tier 3 says nothing about it.
    assert_eq!(validate(&body), Ok(()));
}

// ----------------------------------------------------------------------
// Tier 3, check 1: a `Nurbs` face surface's net. The pending slot's
// own verdict row is `tests/geometric_cube.rs`'s
// `without_the_top_cap_tier3_rejects_the_nurbs_seed`; the ladder below
// covers where a net stops being finite.
// ----------------------------------------------------------------------

/// A bilinear net over the given control points, on the pillow's face.
fn bilinear_net(control: Vec<Point3<f64>>) -> Surface<f64> {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(kv.clone(), kv, control, vec![1.0; 4]).unwrap(),
    ))
}

/// A finite control point of the unit-square net.
fn finite_point(i: i32) -> Point3<f64> {
    Point3::new(f64::from(i % 2), f64::from(i / 2), 0.0)
}

/// A net that is not finite: every control point carries poison in `x` over
/// finite `y`/`z`.
fn poisoned_net() -> Surface<f64> {
    bilinear_net(
        (0..4)
            .map(|i| Point3::new(f64::NAN, f64::from(i), 2.0))
            .collect(),
    )
}

/// A finite net: the same knots and weights over finite
/// control points.
fn finite_net() -> Surface<f64> {
    bilinear_net((0..4).map(finite_point).collect())
}

/// The refusals a body draws once the check-1 surface verdicts are
/// taken out of it — what the REST of tier 3 says about the same face.
fn without_surface_verdicts(errs: &[ValidationError]) -> Vec<ValidationError> {
    errs.iter()
        .filter(|e| {
            !matches!(
                e,
                ValidationError::UncertifiableSurface { .. }
                    | ValidationError::PoisonedSurfaceDescription { .. }
            )
        })
        .cloned()
        .collect()
}

/// The pillow with `surface` on its split face, and tier 3's verdict on
/// it: the gate's, or, where the session box refuses the face first for
/// having no cover, the checks' own, so check 1's verdict is the row's.
fn pillow_on(surface: Surface<f64>, tol: Tol) -> (Vec<ValidationError>, crate::entity::FaceKey) {
    let (mut body, split) = coplanar_pillow(tol);
    assert_pillow_rests(&body, tol);
    // Lifts RechartStrandsDescriptions: tier 3's surface verdicts on the swapped face are the row's, whatever it strands.
    body.set_face_surface_unvouched_for_tests(
        split.face,
        FaceSurface::New {
            surface,
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    assert_eq!(validate(&body), Ok(()), "structurally still coherent");
    let errors = validate_geometric(&body, tol).expect_err("the swapped chart is refused at rest");
    // A face with no cover (a net that bounds no region, a datum that is
    // not a finite number) is refused by the session box at the gate,
    // alone, before check 1 runs; its verdict is read off the checks.
    match &errors[..] {
        [ValidationError::SessionBoxUncovered { face, .. }] if *face == split.face => (
            crate::validate::tier3_local_checks(&body, tol, None).0,
            split.face,
        ),
        _ => (errors, split.face),
    }
}

/// A face carrying a net that is poisoned in one channel is named by
/// check 1 ITSELF, as corrupt: not the pending slot's verdict.
#[test]
fn a_described_net_carrying_poison_is_named_by_the_surface_check() {
    let tol = Tol::witness();
    let (errs, face) = pillow_on(poisoned_net(), tol);
    assert!(
        errs.contains(&ValidationError::PoisonedSurfaceDescription { face }),
        "check 1 must name the corrupt described surface: {errs:?}",
    );
    assert!(
        !errs
            .iter()
            .any(|e| matches!(e, ValidationError::UncertifiableSurface { .. })),
        "the pending slot's verdict is a different answer: {errs:?}",
    );
}

/// The control: the same face, the same knots and weights, FINITE
/// control points. Real geometry earns no surface verdict of either
/// kind, whatever else the body reports.
#[test]
fn a_finite_described_net_draws_no_surface_verdict() {
    let tol = Tol::witness();
    let (finite, _) = pillow_on(finite_net(), tol);
    assert_eq!(
        without_surface_verdicts(&finite),
        finite,
        "real geometry earns no verdict from the surface check: {finite:?}",
    );
}

/// **Where a net stops being finite**, on one body per rung: check 1
/// refuses a net exactly when some channel of some control point is not
/// a finite number (NaN or `±∞`), each face draws at most one surface
/// verdict, and the face named is the swapped one. A net is never the
/// pending slot's verdict, however much of it is poison.
#[test]
fn the_finiteness_ladder_decides_check_1s_verdict() {
    let tol = Tol::witness();
    let cases: Vec<(&str, Surface<f64>)> = vec![
        (
            "all channels of all points, hand-built",
            bilinear_net(
                (0..4)
                    .map(|_| Point3::new(f64::NAN, f64::NAN, f64::NAN))
                    .collect(),
            ),
        ),
        ("finite", finite_net()),
        ("poison x at every point", poisoned_net()),
        (
            "poison y at every point",
            bilinear_net(
                (0..4)
                    .map(|i| Point3::new(f64::from(i), f64::NAN, 2.0))
                    .collect(),
            ),
        ),
        (
            "poison z at ONE point",
            bilinear_net(
                (0..4)
                    .map(|i| {
                        let p = finite_point(i);
                        if i == 2 {
                            Point3::new(p.x, p.y, f64::NAN)
                        } else {
                            p
                        }
                    })
                    .collect(),
            ),
        ),
        (
            "all channels of ONE point",
            bilinear_net(
                (0..4)
                    .map(|i| {
                        if i == 3 {
                            Point3::new(f64::NAN, f64::NAN, f64::NAN)
                        } else {
                            finite_point(i)
                        }
                    })
                    .collect(),
            ),
        ),
        (
            "negative infinity at one point",
            bilinear_net(
                (0..4)
                    .map(|i| {
                        if i == 1 {
                            Point3::new(0.0, f64::NEG_INFINITY, 0.0)
                        } else {
                            finite_point(i)
                        }
                    })
                    .collect(),
            ),
        ),
        (
            "infinite x at every point",
            bilinear_net(
                (0..4)
                    .map(|i| Point3::new(f64::INFINITY, f64::from(i), 2.0))
                    .collect(),
            ),
        ),
    ];

    for (name, surface) in cases {
        let Surface::Nurbs(payload) = &surface else {
            unreachable!("every rung is a Nurbs surface")
        };
        let finite = payload
            .control()
            .iter()
            .all(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite());
        assert_eq!(
            payload.is_finite(),
            finite,
            "{name}: the predicate reads every channel"
        );
        let (errs, face) = pillow_on(surface.clone(), tol);
        let pending = errs.contains(&ValidationError::UncertifiableSurface { face });
        let poisoned = errs.contains(&ValidationError::PoisonedSurfaceDescription { face });
        assert_eq!(
            (pending, poisoned),
            (false, !finite),
            "{name}: finite: {finite}, and check 1 answered {errs:?}",
        );
        // No other face is named by a surface verdict, ever.
        for e in &errs {
            match e {
                ValidationError::UncertifiableSurface { face: f }
                | ValidationError::PoisonedSurfaceDescription { face: f } => {
                    assert_eq!(*f, face, "{name}: a surface verdict names the wrong face");
                }
                _ => {}
            }
        }
    }
}

/// The check-1 datum verdicts a body draws, in report order.
fn datum_verdicts(errs: &[ValidationError]) -> Vec<ValidationError> {
    errs.iter()
        .filter(|e| matches!(e, ValidationError::PoisonedSurfaceDatum { .. }))
        .cloned()
        .collect()
}

fn cylinder(radius: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    }
}

fn sphere(radius: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    }
}

fn cone(half_angle: f64) -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        geom::ConeSlope::fixture_half_angle(half_angle),
    ))
}

fn torus(major_radius: f64, minor_radius: f64) -> Surface<f64> {
    Surface::Torus {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(major_radius, minor_radius, geom_core::Tol::witness()),
    }
}

fn plane(origin: Point3<f64>, normal: Vec3<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(origin, normal, Vec3::unit_x()),
    }
}

/// **Check 1 names an analytic surface's datum when it describes no
/// locus**, on the tier-3-clean pillow with one face's surface swapped:
/// the datum verdict is the FIRST finding the body draws — check 1 runs
/// before the checks that read the surface for other questions — and it
/// names the face, the kind and the datum.
///
/// A datum that is not a number (NaN or `±∞`), or a stored direction
/// (`normal`, `axis`, `u_ref`) that is the zero vector, is
/// `PoisonedSurfaceDatum`. No scalar datum is read: each kind's
/// convention is held by its type (a radius, a ring, a sheet, a
/// half-angle). The first six rungs are the
/// measurement the carried row took before check 1 read any analytic
/// datum, when every one of them was refused only by checks 3–5's
/// escalations.
#[test]
fn check_1_names_the_analytic_datum_that_describes_no_locus() {
    use geom::SurfaceDatum as D;
    use geom::SurfaceKind as K;
    enum Verdict {
        Poisoned,
    }
    let tol = Tol::witness();
    let o = Point3::new(0.0, 0.0, 0.0);
    let cases: Vec<(&str, Surface<f64>, K, D, Verdict)> = vec![
        (
            "plane, NaN origin",
            plane(Point3::new(f64::NAN, 0.0, 0.0), Vec3::unit_z()),
            K::Plane,
            D::Origin,
            Verdict::Poisoned,
        ),
        (
            "plane, zero normal",
            plane(o, Vec3::new(0.0, 0.0, 0.0)),
            K::Plane,
            D::Normal,
            Verdict::Poisoned,
        ),
        (
            "plane, NaN normal",
            plane(o, Vec3::new(f64::NAN, f64::NAN, f64::NAN)),
            K::Plane,
            D::Normal,
            Verdict::Poisoned,
        ),
        (
            "plane, infinite origin",
            plane(Point3::new(0.0, f64::INFINITY, 0.0), Vec3::unit_z()),
            K::Plane,
            D::Origin,
            Verdict::Poisoned,
        ),
        (
            "plane, NaN u_ref",
            Surface::Plane {
                frame: geom::Frame::new(o, Vec3::unit_z(), Vec3::new(f64::NAN, 0.0, 0.0)),
            },
            K::Plane,
            D::URef,
            Verdict::Poisoned,
        ),
        (
            "cone, NaN apex",
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(
                    Point3::new(0.0, f64::NAN, 0.0),
                    Vec3::unit_z(),
                    Vec3::unit_x(),
                ),
                geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
            )),
            K::Cone,
            D::Origin,
            Verdict::Poisoned,
        ),
        (
            "cylinder, infinite axis",
            Surface::Cylinder {
                frame: geom::Frame::new(o, Vec3::new(0.0, 0.0, f64::INFINITY), Vec3::unit_x()),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            K::Cylinder,
            D::Axis,
            Verdict::Poisoned,
        ),
        (
            "sphere, NaN center",
            Surface::Sphere {
                frame: geom::Frame::new(
                    Point3::new(f64::NAN, 0.0, 0.0),
                    Vec3::unit_z(),
                    Vec3::unit_x(),
                ),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            K::Sphere,
            D::Center,
            Verdict::Poisoned,
        ),
        (
            "cylinder, zero axis",
            Surface::Cylinder {
                frame: geom::Frame::new(o, Vec3::new(0.0, 0.0, 0.0), Vec3::unit_x()),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            K::Cylinder,
            D::Axis,
            Verdict::Poisoned,
        ),
        (
            "cylinder, zero u_ref",
            Surface::Cylinder {
                frame: geom::Frame::new(o, Vec3::unit_z(), Vec3::new(0.0, 0.0, 0.0)),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            K::Cylinder,
            D::URef,
            Verdict::Poisoned,
        ),
        (
            "plane, zero u_ref",
            Surface::Plane {
                frame: geom::Frame::new(o, Vec3::unit_z(), Vec3::new(0.0, 0.0, 0.0)),
            },
            K::Plane,
            D::URef,
            Verdict::Poisoned,
        ),
        (
            "cone, zero axis",
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(o, Vec3::new(0.0, 0.0, 0.0), Vec3::unit_x()),
                geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
            )),
            K::Cone,
            D::Axis,
            Verdict::Poisoned,
        ),
        (
            "sphere, zero u_ref",
            Surface::Sphere {
                frame: geom::Frame::new(o, Vec3::unit_z(), Vec3::new(0.0, 0.0, 0.0)),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            K::Sphere,
            D::URef,
            Verdict::Poisoned,
        ),
        (
            "torus, zero axis",
            Surface::Torus {
                frame: geom::Frame::new(o, Vec3::new(0.0, 0.0, 0.0), Vec3::unit_x()),
                ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
            },
            K::Torus,
            D::Axis,
            Verdict::Poisoned,
        ),
    ];
    for (name, surface, kind, datum, verdict) in cases {
        let (errs, face) = pillow_on(surface, tol);
        // A frame is squared where it is stated, so an axis that is not a
        // number poisons the seam squared against it too: the frame's two
        // datums, in order.
        let frame_axis = matches!(datum, D::Axis | D::Normal);
        let expected = match verdict {
            Verdict::Poisoned if frame_axis => vec![
                ValidationError::PoisonedSurfaceDatum { face, kind, datum },
                ValidationError::PoisonedSurfaceDatum {
                    face,
                    kind,
                    datum: D::URef,
                },
            ],
            Verdict::Poisoned => vec![ValidationError::PoisonedSurfaceDatum { face, kind, datum }],
        };
        assert_eq!(
            errs.first(),
            expected.first(),
            "{name}: check 1's datum verdict is the first finding: {errs:?}",
        );
        assert_eq!(
            datum_verdicts(&errs),
            expected,
            "{name}: the datum verdicts, on the swapped face: {errs:?}",
        );
    }
}

/// The control, and the boundary on the inside: surfaces whose every
/// datum is a number inside its convention draw no datum verdict,
/// whatever else the swap costs the body — a cone ONE ULP inside either
/// end of `(0, π/2)` (so a bound carrying any tolerance reds), a plane
/// whose normal underflows its length without being zero, a plane
/// whose finite normal's NORM overflows (a direction, not the zero
/// vector), a cylinder whose frame is off unit by less than ε of locus
/// movement, and a plane whose frame is not unit at all (it spans the
/// same plane) included.
#[test]
fn datums_inside_their_conventions_draw_no_datum_verdict() {
    let tol = Tol::witness();
    let cases: Vec<(&str, Surface<f64>)> = vec![
        ("unit cylinder", cylinder(1.0)),
        ("unit sphere", sphere(1.0)),
        ("cone at pi/4", cone(core::f64::consts::FRAC_PI_4)),
        ("cone one ulp above 0", cone(f64::from_bits(1))),
        (
            "cone one ulp below pi/2",
            cone(f64::from_bits(core::f64::consts::FRAC_PI_2.to_bits() - 1)),
        ),
        ("ring torus", torus(2.0, 0.5)),
        (
            "cylinder, u_ref eps/100 long at r = 1",
            Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::unit_z(),
                    Vec3::new(1.0 + 0.01 * tol.get().eps, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
        ),
        (
            "plane, normal and u_ref of length 3 (the same plane)",
            Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 3.0),
                    Vec3::new(3.0, 0.0, 0.0),
                ),
            },
        ),
        (
            "plane, normal underflowed but not zero",
            plane(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1e-200)),
        ),
        (
            "plane, normal whose norm overflows at f64 (1e160)",
            plane(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1e160)),
        ),
        (
            "plane, normal whose norm overflows at f64 (1e200)",
            plane(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1e200)),
        ),
    ];
    for (name, surface) in cases {
        let (mut body, split) = coplanar_pillow(tol);
        // Lifts RechartStrandsDescriptions: the datum verdicts are the row's, whatever else the swap costs the body.
        body.set_face_surface_unvouched_for_tests(
            split.face,
            FaceSurface::New {
                surface,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let errs = validate_geometric(&body, tol).err().unwrap_or_default();
        assert_eq!(
            datum_verdicts(&errs),
            vec![],
            "{name}: a datum inside its convention earns no verdict: {errs:?}",
        );
    }
}

/// The check-1 carrier-datum verdicts a body draws, in report order.
fn curve_datum_verdicts(errs: &[ValidationError]) -> Vec<ValidationError> {
    errs.iter()
        .filter(|e| matches!(e, ValidationError::PoisonedCurveDatum { .. }))
        .cloned()
        .collect()
}

/// The pillow with one chord's carrier re-minted through the public
/// attach door as `carrier` over `(t0, t1)`, described in the face's
/// plane chart; `Err` is the mint's refusal.
fn pillow_with_carrier(
    carrier: geom::Curve3<f64>,
    t0: f64,
    t1: f64,
    tol: Tol,
) -> Result<(Body<f64>, crate::entity::EdgeKey), crate::EulerOpError> {
    let (mut body, split) = coplanar_pillow(tol);
    let chart = body.get_face(split.face).unwrap().surface;
    body.set_edge_curve(
        split.edge,
        EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::chart(chart),
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: t0,
            param_end: t1,
        },
        tol,
    )?;
    Ok((body, split.edge))
}

/// **An edge carrier's frame describes its curve where it is stated**,
/// on the pillow with one chord re-minted through the public attach door
/// as a half-arc from `(0,0,0)` to `(1,0,0)`. A circle or ellipse stated
/// on a zero axis squares to a poisoned frame, which the mint refuses
/// before any body holds it; one stated on an axis of length 2 squares
/// to a unit frame and draws no carrier-datum verdict.
///
/// The honest twins mint and draw no carrier-datum verdict either. (They
/// are not clean: a bulged chord leaves one of the pillow's two coplanar
/// faces wound against its bit, which check 6 refuses on either bulge
/// side; that verdict is the fixture's.)
#[test]
fn check_1_names_the_carrier_datum_that_describes_no_curve() {
    use geom::Curve3;
    let tol = Tol::witness();
    let pi = core::f64::consts::PI;
    let c = Point3::new(0.5, 0.0, 0.0);
    let zero = Vec3::new(0.0, 0.0, 0.0);
    let x = Vec3::unit_x();
    let circle = |axis: Vec3<f64>| Curve3::circle(c, axis, geom_core::Size::fixture(0.5), -x);
    let ellipse = |axis: Vec3<f64>, major: f64, u_ref: Vec3<f64>| {
        Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(c, axis, u_ref),
            geom_core::Size::fixture(major),
            geom_core::Size::fixture(0.3),
        ))
    };
    let axis = Vec3::unit_z();
    for (name, honest) in [
        ("circle", circle(axis)),
        ("ellipse", ellipse(axis, 0.5, -x)),
    ] {
        let (body, _) = pillow_with_carrier(honest, 0.0, pi, tol).unwrap();
        let errs = validate_geometric(&body, tol).err().unwrap_or_default();
        assert_eq!(
            curve_datum_verdicts(&errs),
            vec![],
            "the honest {name} draws no carrier-datum verdict: {errs:?}"
        );
    }
    // A zero axis squares to a poisoned frame where the carrier is
    // stated, so the mint refuses it before any arena holds it, as it
    // refuses every datum that is not a number; a stated axis of any
    // other length squares to unit.
    for (name, carrier) in [
        ("circle, zero axis", circle(zero)),
        ("ellipse, zero axis", ellipse(zero, 0.5, -x)),
    ] {
        assert!(
            pillow_with_carrier(carrier, 0.0, pi, tol).is_err(),
            "{name}: the mint refuses a poisoned frame"
        );
    }
    let long = pillow_with_carrier(circle(axis * 2.0), 0.0, pi, tol).unwrap();
    let errs = validate_geometric(&long.0, tol).err().unwrap_or_default();
    assert_eq!(
        curve_datum_verdicts(&errs),
        vec![],
        "a circle stated on an axis of length 2 is squared to unit: {errs:?}"
    );
}

// ----------------------------------------------------------------------
// Tier 3, check 1: a crease in a spline's knots (DESIGN `[topology]`:
// every face chart and edge carrier is C¹ by its knot structure
// strictly inside its cell).
// ----------------------------------------------------------------------

/// A net on the `z = 0` plane over the unit square, with knots `u` at
/// degree `pu` and `v` at degree `pv`: its control points spaced evenly
/// in each parameter, so every net here is the same flat square.
fn flat_net(u: Vec<f64>, pu: usize, v: Vec<f64>, pv: usize) -> NurbsSurface<f64> {
    let (ku, kv) = (
        KnotVector::clamped(u, pu).unwrap(),
        KnotVector::clamped(v, pv).unwrap(),
    );
    let (nu, nv) = (ku.control_count(), kv.control_count());
    let at = |i: usize, n: usize| {
        f64::from(u32::try_from(i).unwrap()) / f64::from(u32::try_from(n - 1).unwrap())
    };
    let control = (0..nu)
        .flat_map(|iu| (0..nv).map(move |iv| Point3::new(at(iu, nu), at(iv, nv), 0.0)))
        .collect();
    NurbsSurface::new(ku, kv, control, vec![1.0; nu * nv]).unwrap()
}

/// **Check 1 names a face chart's crease**, by its axis, value and
/// multiplicity, read off the knots: a degree-1 interior knot in `u` or
/// in `v`, and a double knot at degree 2. The same flat square with no
/// interior knot, or with a simple one at degree 2, draws none: a
/// crease is a run of multiplicity at least the degree, not any knot.
///
/// The read is asked of the net directly: tier 3 calls it on every
/// `Nurbs` face surface (check 1's face loop in `validate.rs`), and a
/// whole-body run per case would time the battery, not the read.
#[test]
fn check_1_names_a_face_charts_crease() {
    use geom_brep::ChartAxis;
    let face = crate::entity::FaceKey::default();
    let cases = [
        (
            "degree 1, a knot in u",
            flat_net(
                vec![0.0, 0.0, 0.5, 1.0, 1.0],
                1,
                vec![0.0, 0.0, 1.0, 1.0],
                1,
            ),
            vec![(ChartAxis::U, 0.5, 1, 1)],
        ),
        (
            "degree 1, a knot in v",
            flat_net(
                vec![0.0, 0.0, 1.0, 1.0],
                1,
                vec![0.0, 0.0, 0.25, 1.0, 1.0],
                1,
            ),
            vec![(ChartAxis::V, 0.25, 1, 1)],
        ),
        (
            "degree 2, a double knot in u and a simple one in v",
            flat_net(
                vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
                2,
                vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0],
                2,
            ),
            vec![(ChartAxis::U, 0.5, 2, 2)],
        ),
        (
            "degree 1, no interior knot",
            flat_net(vec![0.0, 0.0, 1.0, 1.0], 1, vec![0.0, 0.0, 1.0, 1.0], 1),
            vec![],
        ),
        (
            "degree 2, a simple knot in each",
            flat_net(
                vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0],
                2,
                vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0],
                2,
            ),
            vec![],
        ),
    ];
    for (name, net, expected) in cases {
        let expected: Vec<ValidationError> = expected
            .into_iter()
            .map(
                |(axis, knot, multiplicity, degree)| ValidationError::CreasedSurface {
                    face,
                    axis,
                    knot,
                    multiplicity,
                    degree,
                },
            )
            .collect();
        assert_eq!(
            crate::validate::surface_crease_errors(face, &net),
            expected,
            "{name}"
        );
    }
}

/// **Check 1 names an edge carrier's crease**: a segment re-minted as a
/// degree-1 spline through its midpoint, the same segment with a knot
/// at `½`, draws one finding naming that knot. The same segment with no
/// interior knot draws none, and so does an analytic kind (a line).
///
/// The read is asked of the carrier directly: tier 3 calls it on every
/// certified edge carrier (check 1's carrier loop in `validate.rs`), and
/// `sweep`'s `a_spline_edge_whose_belly_crosses_the_plane_is_cut_there` reads
/// the finding through `finish` on a whole body.
#[test]
fn check_1_names_an_edge_carriers_crease() {
    let edge = crate::entity::EdgeKey::default();
    let (p0, p1) = (Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
    let mid = p0.lerp(p1, 0.5);
    let spline = |knots: Vec<f64>, control: Vec<Point3<f64>>| {
        let weights = vec![1.0; control.len()];
        geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(KnotVector::clamped(knots, 1).unwrap(), control, weights)
                .unwrap(),
        ))
    };
    let line = geom::Curve3::line(p0, geom::stated_direction(Vec3::unit_x()));
    let smooth = spline(vec![0.0, 0.0, 1.0, 1.0], vec![p0, p1]);
    for (name, carrier) in [("a line", line), ("the smooth segment", smooth)] {
        assert_eq!(
            crate::validate::curve_crease_errors(edge, &carrier),
            vec![],
            "{name}"
        );
    }
    let creased = spline(vec![0.0, 0.0, 0.5, 1.0, 1.0], vec![p0, mid, p1]);
    assert_eq!(
        crate::validate::curve_crease_errors(edge, &creased),
        vec![ValidationError::CreasedCurve {
            edge,
            knot: 0.5,
            multiplicity: 1,
            degree: 1,
        }],
        "the creased segment"
    );
}

/// **The carrier-datum read over the datums no mint lets through**:
/// certification refuses a carrier whose datum is not a number, or
/// whose radius or either semi-axis is not positive, before it reaches
/// an arena (the carried row's measurement: `StatedInterval` or an
/// escalated endpoint or span predicate), so no body can carry one to
/// check 1. The read is asked of the carrier directly, so that it names
/// each such datum the day a door stops refusing it — and so that the
/// kinds the body row cannot mint (a line, a spiric) are covered.
#[test]
fn the_carrier_datum_read_names_every_datum_that_describes_no_curve() {
    use crate::validate::poisoned_curve_datums;
    use geom::Curve3;
    use geom::CurveDatum as D;
    let nan = f64::NAN;
    let inf = f64::INFINITY;
    let o = Point3::new(0.0, 0.0, 0.0);
    let z = Vec3::unit_z();
    let x = Vec3::unit_x();
    let zero = Vec3::new(0.0, 0.0, 0.0);
    let circle = |center, axis, radius, u_ref| {
        Curve3::Circle(geom::Circle::new(
            geom::Frame::new(center, axis, u_ref),
            geom_core::Size::fixture(radius),
        ))
    };
    let spiric = |minor_radius: f64, offset: f64| Curve3::Spiric {
        frame: geom::Frame::new(o, z, x),
        ring: geom::RingTorus::fixture(2.0, minor_radius, geom_core::Tol::witness()),
        offset,
    };
    type Row = (&'static str, Curve3<f64>, Vec<D>);
    let cases: Vec<Row> = vec![
        (
            "honest line",
            Curve3::Line(geom::Line {
                origin: o,
                dir: geom::stated_direction(x),
            }),
            vec![],
        ),
        (
            // A zero vector has no direction, and reads as poison.
            "line, zero dir squared",
            Curve3::Line(geom::Line {
                origin: o,
                dir: geom_core::UnitVec3::along(zero),
            }),
            vec![D::Dir],
        ),
        (
            "line, NaN origin and infinite dir squared",
            Curve3::line(
                Point3::new(nan, 0.0, 0.0),
                geom_core::UnitVec3::along(Vec3::new(inf, 0.0, 0.0)),
            ),
            vec![D::Origin, D::Dir],
        ),
        ("honest circle", circle(o, z, 1.0, x), vec![]),
        (
            "circle, infinite center",
            circle(Point3::new(0.0, inf, 0.0), z, 1.0, x),
            vec![D::Center],
        ),
        ("circle, zero u_ref", circle(o, z, 1.0, zero), vec![D::URef]),
        ("honest spiric", spiric(0.5, 0.3), vec![]),
        ("spiric, NaN offset", spiric(0.5, nan), vec![D::Offset]),
        (
            "finite NURBS carrier",
            line_net(Point3::new(1.0, 0.0, 0.0)),
            vec![],
        ),
        (
            "NURBS carrier, infinite control point",
            line_net(Point3::new(inf, 0.0, 0.0)),
            vec![D::Control],
        ),
        (
            "NURBS carrier, NaN control point",
            line_net(Point3::new(0.0, nan, 0.0)),
            vec![D::Control],
        ),
    ];
    // The carriers whose frame, stated with a poisoned column, names no
    // rotation: lifted to an enclosure the frame is answered poisoned
    // whole (`Real::enclose_rotation`), so the read names both of its
    // datums there, where at `f64` it names the one the statement
    // poisoned.
    let lift_poisons_the_frame = ["circle, zero u_ref"];
    for (name, carrier, expected) in cases {
        assert_eq!(poisoned_curve_datums(&carrier), expected, "{name}, at f64");
        let lifted: Curve3<geom_core::Interval> = carrier.fixture_at(geom_core::lift::Stated(
            <geom_core::Interval as geom_core::Real>::from_f64,
        ));
        let expected = if lift_poisons_the_frame.contains(&name) {
            vec![D::Axis, D::URef]
        } else {
            expected
        };
        assert_eq!(
            poisoned_curve_datums(&lifted),
            expected,
            "{name}, at Interval"
        );
    }
}

/// A two-point linear NURBS carrier from the origin to `end`.
fn line_net(end: Point3<f64>) -> geom::Curve3<f64> {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    geom::Curve3::Nurbs(std::sync::Arc::new(
        geom::NurbsCurve3::new(kv, vec![Point3::new(0.0, 0.0, 0.0), end], vec![1.0; 2]).unwrap(),
    ))
}

/// **The carrier poison read reads every scalar**: each scalar of each
/// analytic kind ([`geom::test_support::analytic_curves`]), made NaN
/// alone, is named by [`crate::validate::poisoned_curve_datums`] as the
/// datum the walk ([`geom::Curve3::data`]) says owns it, except a
/// conic's size, which its constructor refuses. The walk's
/// scalars must be exactly the builder's, so a walk that drops a field
/// reds on the count, and a fold that skips a datum reds on that
/// datum's rows.
#[test]
fn the_carrier_poison_read_reads_every_scalar() {
    use crate::validate::poisoned_curve_datums;
    let base = geom::test_support::scalar_base();
    for kind in geom::test_support::analytic_curves() {
        let at_rest = (kind.build)(&base, geom_core::Tol::witness());
        assert!(
            poisoned_curve_datums(&at_rest).is_empty(),
            "{at_rest:?}: a finite carrier has no poisoned datum"
        );
        let geom::CurveData::Analytic(data) = at_rest.data() else {
            panic!("{at_rest:?}: an analytic kind reads as analytic data")
        };
        let walked: Vec<(geom::CurveDatum, f64)> = data
            .into_iter()
            .flat_map(|(datum, value)| value.scalars().map(move |x| (datum, x)))
            .collect();
        // A frame and a line's direction are squared where they are
        // stated, so their datums read the squared axes, not the
        // builder's scalars; every other datum reads its scalars as given.
        let frame = |d: geom::CurveDatum| {
            matches!(
                d,
                geom::CurveDatum::Axis | geom::CurveDatum::URef | geom::CurveDatum::Dir
            )
        };
        assert_eq!(
            walked.len(),
            kind.scalars,
            "{at_rest:?}: the walk reads every scalar"
        );
        for (i, &(datum, x)) in walked.iter().enumerate() {
            assert!(
                frame(datum) || x == base[i],
                "{at_rest:?}: the walk yields the builder's scalar {i}, in its order"
            );
        }
        for (i, &(datum, _)) in walked.iter().enumerate() {
            let mut poisoned = base.clone();
            poisoned[i] = f64::NAN;
            // A conic's size is no stored datum when it is NaN: its
            // constructor refuses it (`geom::Circle::new`,
            // `geom::Ellipse::new`), so no carrier at rest holds one.
            // Nor is a spiric's ring: its radii are its torus's
            // (`geom::RingTorus`), minted only decided a ring.
            let size = match at_rest {
                geom::Curve3::Circle(_) => datum == geom::CurveDatum::Radius,
                geom::Curve3::Spiric { .. } => matches!(
                    datum,
                    geom::CurveDatum::MajorRadius | geom::CurveDatum::MinorRadius
                ),
                geom::Curve3::Ellipse(_) => {
                    matches!(datum, geom::CurveDatum::SemiU | geom::CurveDatum::SemiV)
                }
                _ => false,
            };
            if size {
                assert!(
                    std::panic::catch_unwind(|| (kind.build)(&poisoned, geom_core::Tol::witness()))
                        .is_err(),
                    "{at_rest:?}: a NaN {} is refused at construction",
                    datum.name()
                );
                continue;
            }
            // An axis that is not a number poisons the seam squared
            // against it too.
            let want = match datum {
                geom::CurveDatum::Axis => vec![datum, geom::CurveDatum::URef],
                _ => vec![datum],
            };
            assert_eq!(
                poisoned_curve_datums(&(kind.build)(&poisoned, geom_core::Tol::witness())),
                want,
                "{at_rest:?}: check 1 missed a NaN in {} (scalar {i})",
                datum.name()
            );
        }
    }
}

/// **An elliptic arc's perimeter lever holds the arc, whichever
/// semi-axis is stored first** (`geom_brep::props::closed_segment_term`,
/// read by the merge's role assigner, check 6 and the boolean join's
/// `ring_run_turn`), on an ellipse the mint certifies with `minor >
/// major`. The lever is no less than an inscribed polygon's length and
/// within a tenth of it. A lever of `|Δ|·major` reads it too short, a
/// lower bound on the arc length, which overstates the metered width.
#[test]
fn the_elliptic_lever_holds_the_arc_whichever_semi_axis_is_larger() {
    use geom::Curve3;
    let tol = Tol::witness();
    let pi = core::f64::consts::PI;
    // `minor > major`, `u_ref` along the minor axis.
    let carrier = Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(Point3::new(0.5, 0.0, 0.0), Vec3::unit_z(), -Vec3::unit_x()),
        geom_core::Size::fixture(0.5),
        geom_core::Size::fixture(0.7),
    ));
    let (body, edge) = pillow_with_carrier(carrier, 0.0, pi, tol)
        .unwrap_or_else(|e| panic!("the mint certifies it: {e:?}"));
    let curve = body
        .get_curve_geom(body.get_edge(edge).unwrap().curve)
        .and_then(crate::null::CurveGeom::certified)
        .unwrap();
    let lever = geom_brep::props::closed_segment_term((curve.carrier(), curve.params()), true)
        .unwrap()
        .length;
    let at = |k: u32| curve.carrier().eval(pi * f64::from(k) / 4096.0);
    let polygon: f64 = (0..4096).map(|k| (at(k + 1) - at(k)).norm()).sum();
    assert!(
        pi * 0.5 < polygon,
        "the premise: the first-stored semi-axis reads under the arc's {polygon}"
    );
    assert!(
        polygon <= lever && lever < 1.1 * polygon,
        "the lever {lever} against an inscribed polygon's {polygon}"
    );
}

#[test]
fn wrong_cache_at_rest_is_rejected_by_tier3() {
    let tol = Tol::witness();
    // Certified body; then swap one edge's stored curve for a certified
    // curve of DIFFERENT data (a whole-turn circle at a far point).
    // Attachment can't see it (raw arenas); tier 3's re-certification
    // must.
    let (mut body, split) = coplanar_pillow(tol);
    let curve_key = body.get_edge(split.edge).unwrap().curve;
    *body.curves.get_mut(curve_key).unwrap() =
        crate::null::CurveGeom::Certified(test_curve(Point3::new(50.0, 0.0, 0.0), tol));
    assert_eq!(validate(&body), Ok(()), "structurally still coherent");
    let errs = validate_geometric(&body, tol).unwrap_err();
    assert!(
        errs.iter().any(|e| matches!(
            e,
            ValidationError::EdgeCertification { edge, .. } if *edge == split.edge
        )),
        "{errs:?}"
    );
}

/// **A stored arc past a full turn is typed at rest** (`[failure]`): an
/// arc minted at a band coarser than the run's, whose headroom to a full
/// turn that band read as zero, planted in a body's arena (a state no
/// door produces). The tier-3 validator reports it as a defect at rest.
#[test]
fn a_planted_arc_past_a_turn_is_typed_at_rest() {
    let tol = Tol::witness();
    let (mut body, split) = coplanar_pillow(tol);
    let past = 10.0 * tol.k() * tol.eps();
    let circle = geom::Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let t1 = core::f64::consts::TAU + past;
    let spec = EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(circle), 0.0, t1).unwrap();
    let (start, end) = (spec.carrier.eval(0.0), spec.carrier.eval(t1));
    let coarse = geom_core::Band::new(2.0 * past, 20.0 * past).unwrap();
    let planted = geom_brep::EdgeCurve::certify(
        spec,
        start,
        end,
        |_| Err(crate::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        coarse,
        geom_brep::NurbsLane::certified(),
    )
    .expect("a headroom the coarse band reads as zero passes");
    let curve_key = body.get_edge(split.edge).unwrap().curve;
    *body.curves.get_mut(curve_key).unwrap() = crate::null::CurveGeom::Certified(planted);

    let errs = validate_geometric(&body, tol).unwrap_err();
    assert!(
        errs.iter().any(|e| matches!(
            e,
            ValidationError::EdgeCertification {
                edge,
                error: geom_brep::CertifyError::StatedInterval { .. },
            } if *edge == split.edge
        )),
        "at rest, typed: {errs:?}"
    );
}

/// The pillow with its split chord's curve swapped for an arc of the
/// unit circle over `[0, τ + past]`, described in the split face's chart
/// and minted at a band coarse enough to read its headroom to a full
/// turn as zero (a state no door produces).
fn pillow_with_an_arc_past_a_turn(
    tol: Tol,
    past: f64,
) -> (crate::Body<f64>, crate::construction::MefCreated) {
    pillow_with_an_arc_past_a_turn_in(tol, past, ArcChart::Face)
}

/// The chart a planted arc's description names.
#[derive(Clone, Copy)]
enum ArcChart {
    /// The split face's own.
    Face,
    /// The split face's, as a wrap edge: a wrap needs a periodic chart,
    /// so that chart is planted as the unit cylinder about the z axis,
    /// on which the arc lies.
    Wrap,
    /// A second record of the split face's plane, which no face wears.
    Unworn,
    /// The pair of the two faces' records, where an edge between two
    /// records rests.
    Pair,
}

/// [`pillow_with_an_arc_past_a_turn`], its description in `named`.
fn pillow_with_an_arc_past_a_turn_in(
    tol: Tol,
    past: f64,
    named: ArcChart,
) -> (crate::Body<f64>, crate::construction::MefCreated) {
    let (mut body, split) = coplanar_pillow(tol);
    let face_chart = body.get_face(split.face).unwrap().surface;
    let (chart, wrap) = match named {
        ArcChart::Face | ArcChart::Pair => (face_chart, false),
        ArcChart::Wrap => {
            *body.surface_mut(face_chart).unwrap() = Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            };
            (face_chart, true)
        }
        ArcChart::Unworn => {
            let plane = body.get_surface(face_chart).unwrap().clone();
            (body.add_surface(plane), false)
        }
    };
    let circle = geom::Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let t1 = core::f64::consts::TAU + past;
    let arc = EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(circle), 0.0, t1).unwrap();
    let spec = match named {
        ArcChart::Pair => {
            let [f1, f2] = crate::wedge_reach::edge_faces(&body, split.edge);
            let record = |f| body.get_face(f).unwrap().surface;
            arc.at_rest_on_pair(geom_brep::SurfacePair::new(record(f1), record(f2)))
        }
        _ => arc.at_rest_in_chart(chart, wrap),
    };
    let (start, end) = (spec.carrier.eval(0.0), spec.carrier.eval(t1));
    let coarse = geom_core::Band::new(2.0 * past, 20.0 * past).unwrap();
    let planted = geom_brep::EdgeCurve::certify(
        spec,
        start,
        end,
        |k| body.get_surface(k).cloned(),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        coarse,
        geom_brep::NurbsLane::certified(),
    )
    .expect("a headroom the coarse band reads as zero passes");
    let curve_key = body.get_edge(split.edge).unwrap().curve;
    *body.curves.get_mut(curve_key).unwrap() = crate::null::CurveGeom::Certified(planted);
    (body, split)
}

/// `re_mint` panics as a kernel bug naming `site`.
fn panics_as_a_kernel_bug_at(site: KernelSite, re_mint: impl FnOnce()) {
    let message = test_utils::panic_capture::caught(std::panic::AssertUnwindSafe(re_mint))
        .unwrap_or_else(|| panic!("{site}: the re-mint returned rather than panicking"));
    assert!(
        message.contains(&format!("{site}: ")) && message.contains("a kernel bug"),
        "{site}: {message}"
    );
}

/// **A split child of a stored arc past a full turn is the kernel's own
/// re-mint** (`[failure]`): split short of the arc's far end, the child
/// before the split still spans past a turn at the run's band, and its
/// certification panics at the split's call site.
#[test]
fn a_split_child_past_a_turn_is_a_kernel_bug() {
    let tol = Tol::witness();
    let past = 20.0 * tol.k() * tol.eps();
    let (mut body, split) = pillow_with_an_arc_past_a_turn(tol, past);
    let t = core::f64::consts::TAU + past / 2.0;
    panics_as_a_kernel_bug_at(KernelSite::SplitChild, || {
        let _ = body.split_edge(split.edge, t, tol);
    });
}

/// **A graft's re-certification of a stored arc past a full turn is the
/// kernel's own** (`[failure]`): it panics at the graft's call site.
#[test]
fn a_grafted_arc_past_a_turn_is_a_kernel_bug() {
    let tol = Tol::witness();
    let (src, _) = pillow_with_an_arc_past_a_turn(tol, 10.0 * tol.k() * tol.eps());
    let mut dst = src.clone();
    let solid = dst.solids().next().unwrap().0;
    panics_as_a_kernel_bug_at(KernelSite::Graft, || {
        let _ = crate::graft::graft_solid(&mut dst, solid, &src, tol);
    });
}

/// **A described move's re-certification of a stored arc past a full
/// turn is the kernel's own** (`[failure]`): the description is the
/// caller's, the carrier and interval the body's, and it panics at the
/// move's call site.
#[test]
fn a_redescribed_arc_past_a_turn_is_a_kernel_bug() {
    let tol = Tol::witness();
    let (body, split) = pillow_with_an_arc_past_a_turn(tol, 10.0 * tol.k() * tol.eps());
    let chart = body.get_face(split.face).unwrap().surface;
    panics_as_a_kernel_bug_at(KernelSite::ReDescription, || {
        let _ = body.vouch_described_move(
            crate::euler::RechartDoor::SetFaceSurface,
            split.face,
            (chart, chart),
            &[split.edge],
            |_, _, _| false,
            false,
            &[(split.edge, geom_brep::EdgeDescriptionSpec::chart(chart))],
            tol,
        );
    });
}

/// **A re-based run's re-certification of a stored arc past a full turn
/// is the kernel's own** (`[failure]`): it panics at the run's call
/// site, whether or not the vertex moves.
#[test]
fn a_re_based_arc_past_a_turn_is_a_kernel_bug() {
    let tol = Tol::witness();
    let (body, split) = pillow_with_an_arc_past_a_turn(tol, 10.0 * tol.k() * tol.eps());
    let v = body.get_half_edge(split.he_plus).unwrap().start;
    let here = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    panics_as_a_kernel_bug_at(KernelSite::ReBasedRun, || {
        let _ = body.certify_rebased_run(&[split.he_plus], here, tol);
    });
}

/// The pillow's face that is not `split`'s.
fn other_face(
    body: &crate::Body<f64>,
    split: &crate::construction::MefCreated,
) -> crate::entity::FaceKey {
    [split.he_plus, split.he_minus]
        .into_iter()
        .filter_map(|he| body.face_of_half_edge(he))
        .find(|&f| f != split.face)
        .unwrap()
}

/// The planted pillow with its other face's plane turned about the
/// x axis, so the arc's midpoint (on that axis) reads a transverse
/// dihedral.
fn tilted_pillow_with_an_arc_past_a_turn(
    tol: Tol,
) -> (crate::Body<f64>, crate::construction::MefCreated) {
    let (mut body, split) = pillow_with_an_arc_past_a_turn(tol, 10.0 * tol.k() * tol.eps());
    let other = other_face(&body, &split);
    let key = body.get_face(other).unwrap().surface;
    let theta: f64 = 0.5;
    *body.surface_mut(key).unwrap() = Surface::Plane {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, theta.sin(), theta.cos()),
            Vec3::unit_x(),
        ),
    };
    (body, split)
}

/// **The seam description pass restates a stored curved carrier**
/// (`[failure]`): a transverse seam keeps its carrier and interval, so
/// a stored arc past a full turn panics at the pass's call site.
#[test]
fn a_seam_described_on_an_arc_past_a_turn_is_a_kernel_bug() {
    let tol = Tol::witness();
    let (mut body, split) = tilted_pillow_with_an_arc_past_a_turn(tol);
    let band = geom_core::Band::linear(tol).unwrap();
    panics_as_a_kernel_bug_at(KernelSite::SeamIntersection, || {
        let _ = crate::describe::describe_edges(&mut body, [split.edge], &[], band, tol);
    });
}

/// **A split's section boundary description restates a stored curved
/// carrier** (`[failure]`): it panics at the description's call site.
#[test]
fn a_section_boundary_on_an_arc_past_a_turn_is_a_kernel_bug() {
    let tol = Tol::witness();
    let (mut body, split) = tilted_pillow_with_an_arc_past_a_turn(tol);
    let band = geom_core::Band::linear(tol).unwrap();
    panics_as_a_kernel_bug_at(KernelSite::SectionIntersection, || {
        let _ =
            crate::splitting::finish::describe_section_boundary(&mut body, split.face, band, tol);
    });
}

/// **A split's section re-chart restates the edges it strands**
/// (`[failure]`): a stored arc past a full turn among them panics at the
/// re-chart's call site.
#[test]
fn a_section_rechart_of_an_arc_past_a_turn_is_a_kernel_bug() {
    let tol = Tol::witness();
    let (mut body, split) = pillow_with_an_arc_past_a_turn(tol, 10.0 * tol.k() * tol.eps());
    let other = other_face(&body, &split);
    let onto = body.get_face(other).unwrap().surface;
    let charts = vec![crate::attach::Rechart::shared(
        onto,
        split.face,
        geom_brep::FaceSense::ALONG,
    )];
    let stranded = body.stranded_by(&charts).unwrap();
    let restated =
        crate::splitting::finish::section_plane_restatements(&body, split.face, &stranded);
    assert!(
        restated.iter().any(|(e, _)| *e == split.edge),
        "the re-chart strands the planted arc: {restated:?}"
    );
    panics_as_a_kernel_bug_at(KernelSite::SectionRechart, || {
        let _ = crate::splitting::finish::rechart_section(&mut body, charts, &restated, tol);
    });
}

/// **A shell's rim re-chart re-keys stored edges** (`[failure]`): a
/// stored arc past a full turn on the loop panics at the re-chart's
/// call site.
#[test]
fn a_rim_rechart_of_an_arc_past_a_turn_is_a_kernel_bug() {
    let tol = Tol::witness();
    let (mut body, split) = pillow_with_an_arc_past_a_turn(tol, 10.0 * tol.k() * tol.eps());
    let other = other_face(&body, &split);
    let dead = body.get_face(split.face).unwrap().surface;
    let live = body.get_face(other).unwrap().surface;
    let outer = body.get_face(split.face).unwrap().outer;
    panics_as_a_kernel_bug_at(KernelSite::RimRechart, || {
        let _ = crate::shell::rechart_rekeyed(
            &mut body,
            (split.face, outer),
            (dead, live),
            geom_brep::FaceSense::ALONG,
            tol,
        );
    });
}

/// **`describe_at_rest` restates the stored edge** (`[failure]`): a
/// stored arc past a full turn, resting on the pair of the pillow's two
/// records, panics at its call site.
#[test]
fn an_arc_past_a_turn_described_at_rest_is_a_kernel_bug() {
    let tol = Tol::witness();
    let (mut body, split) =
        pillow_with_an_arc_past_a_turn_in(tol, 10.0 * tol.k() * tol.eps(), ArcChart::Pair);
    panics_as_a_kernel_bug_at(KernelSite::AtRest, || {
        let _ = body.describe_at_rest(split.edge, tol);
    });
}

/// **A parted wrap edge's restatement is the kernel's** (`[failure]`):
/// a stored wrap arc past a full turn, its halves on two faces, panics
/// at the restatement's call site.
#[test]
fn a_parted_wrap_arc_past_a_turn_is_a_kernel_bug() {
    let tol = Tol::witness();
    let (mut body, _) =
        pillow_with_an_arc_past_a_turn_in(tol, 10.0 * tol.k() * tol.eps(), ArcChart::Wrap);
    panics_as_a_kernel_bug_at(KernelSite::PartedWrap, || {
        let _ = body.rest_parted_wrap_edges(tol);
    });
}

/// **The public restatement door re-describes the stored edge as the
/// kernel's** (`[failure]`): a stored arc past a full turn, restated
/// under a description its caller chose, panics at the door's site.
#[test]
fn a_stored_arc_past_a_turn_restated_is_a_kernel_bug() {
    let tol = Tol::witness();
    let (mut body, split) = pillow_with_an_arc_past_a_turn(tol, 10.0 * tol.k() * tol.eps());
    let chart = body.get_face(split.face).unwrap().surface;
    panics_as_a_kernel_bug_at(KernelSite::StoredRestatement, || {
        let _ = body.restate_stored_edge(
            split.edge,
            geom_brep::EdgeDescriptionSpec::chart(chart),
            tol,
        );
    });
}

/// **A re-chart certifies an edge it keeps as the kernel's, and one it
/// gives a curve as the caller's** (`[failure]`): through the public
/// door, the stored arc past a full turn panics where its listing keeps
/// it, and is refused typed where its listing brings the same arc.
#[test]
fn a_rechart_reads_a_kept_arc_past_a_turn_as_the_kernels() {
    use crate::construction::Redescription;
    let tol = Tol::witness();
    let (mut body, split) = pillow_with_an_arc_past_a_turn(tol, 10.0 * tol.k() * tol.eps());
    let chart = body.get_face(split.face).unwrap().surface;
    let on_chart = geom_brep::EdgeDescriptionSpec::chart(chart);
    let brought = body
        .proven_edge(split.edge)
        .certified()
        .unwrap()
        .restated_as(on_chart.clone());
    let taken = [(split.edge, Redescription::TakesCurve(brought))];
    let got = body.set_face_surfaces_describing(Vec::new(), &taken, tol);
    assert!(
        matches!(
            got,
            Err(crate::EulerOpError::DescriptionUncertified {
                error: geom_brep::CertifyError::StatedInterval { .. },
                ..
            })
        ),
        "a curve the caller brings is the caller's: {got:?}"
    );
    let kept = [(split.edge, Redescription::KeepsCurve(on_chart))];
    panics_as_a_kernel_bug_at(KernelSite::RechartKept, || {
        let _ = body.set_face_surfaces_describing(Vec::new(), &kept, tol);
    });
}

/// **A smooth seam its surfaces determine restates its stored carrier**
/// (`[failure]`): the pillow's faces re-charted as the unit cylinder and
/// the unit sphere about the arc's centre, tangent along its circle, so
/// the seam is described as their `TangentIntersection` on the stored
/// arc, and panics at that arm's call site.
#[test]
fn a_seam_tangency_on_an_arc_past_a_turn_is_a_kernel_bug() {
    let tol = Tol::witness();
    let (mut body, split) = pillow_with_an_arc_past_a_turn(tol, 10.0 * tol.k() * tol.eps());
    let own = body.get_face(split.face).unwrap().surface;
    let theirs = body.get_face(other_face(&body, &split)).unwrap().surface;
    *body.surface_mut(own).unwrap() = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    *body.surface_mut(theirs).unwrap() = Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let band = geom_core::Band::linear(tol).unwrap();
    panics_as_a_kernel_bug_at(KernelSite::SeamTangency, || {
        let _ = crate::describe::describe_edges(&mut body, [split.edge], &[], band, tol);
    });
}

/// **A smooth seam whose description went stale restates its stored
/// carrier where it rests** (`[failure]`): the pillow's flush faces
/// under-determine the arc, described in a chart neither wears, so it
/// panics at that arm's call site.
#[test]
fn a_stale_seam_on_an_arc_past_a_turn_is_a_kernel_bug() {
    let tol = Tol::witness();
    let (mut body, split) =
        pillow_with_an_arc_past_a_turn_in(tol, 10.0 * tol.k() * tol.eps(), ArcChart::Unworn);
    let band = geom_core::Band::linear(tol).unwrap();
    panics_as_a_kernel_bug_at(KernelSite::SeamAtRest, || {
        let _ = crate::describe::describe_edges(&mut body, [split.edge], &[], band, tol);
    });
}

/// **A smooth section boundary edge restates its stored carrier**
/// (`[failure]`): the pillow's flush faces under-determine the arc,
/// described in a chart neither wears, so the must-carry rule's
/// conventional description is written on the stored arc, and panics at
/// that arm's call site.
#[test]
fn a_smooth_section_boundary_on_an_arc_past_a_turn_is_a_kernel_bug() {
    let tol = Tol::witness();
    let (mut body, split) =
        pillow_with_an_arc_past_a_turn_in(tol, 10.0 * tol.k() * tol.eps(), ArcChart::Unworn);
    let band = geom_core::Band::linear(tol).unwrap();
    panics_as_a_kernel_bug_at(KernelSite::SectionSmooth, || {
        let _ =
            crate::splitting::finish::describe_section_boundary(&mut body, split.face, band, tol);
    });
}

/// **A transverse edge's chord is the caller's spec** (`[failure]`): a
/// drafted chord is certified as the caller's, so a span its certification
/// refuses is a typed stated interval, never a kernel bug. Neither
/// description pass can hand it one (a chord of no length fails the
/// dihedral's arm gate first), so the row hands the shared door a chord
/// stated backwards over the pillow's split edge.
#[test]
fn a_drafted_chord_refused_its_span_is_typed() {
    let tol = Tol::witness();
    let (mut body, split) = coplanar_pillow(tol);
    let own = body.get_face(split.face).unwrap().surface;
    let theirs = body.get_face(other_face(&body, &split)).unwrap().surface;
    let chord = EdgeCurveSpec {
        description: geom_brep::EdgeDescriptionSpec::Intersection {
            pair: geom_brep::SurfacePair::new(own, theirs),
            selector: geom_brep::CurveSelector::Witness(Point3::new(0.5, 0.0, 0.0)),
        },
        carrier: geom_brep::StatedCurve::new(geom::Curve3::line(
            Point3::origin(),
            geom_core::UnitVec3::exact_x(),
        )),
        param_start: 1.0,
        param_end: 0.0,
    };
    let refusal = crate::wedge_reach::Describing::of(&mut body)
        .describe_intersection(
            KernelSite::SeamIntersection,
            split.edge,
            geom_brep::DraftedIntersection::Chord(chord),
            tol,
        )
        .expect_err("a chord stated backwards refuses");
    assert!(
        matches!(
            refusal,
            crate::euler::EulerOpError::DescriptionUncertified {
                error: geom_brep::CertifyError::StatedInterval { .. },
                ..
            }
        ),
        "the chord's span refuses typed: {refusal:?}"
    );
}

#[test]
fn offset_plane_at_rest_fails_planar_residuals() {
    let tol = Tol::witness();
    // Move a face's stored plane 100·ε off its vertices: the
    // Newell-cache re-check (tier 3, check 3) reports every vertex of
    // that face.
    let (mut body, split) = coplanar_pillow(tol);
    let eps = tol.eps();
    let surface_key = body.get_face(split.face).unwrap().surface;
    *body.surface_mut(surface_key).unwrap() = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 100.0 * eps),
            Vec3::unit_z(),
            Vec3::unit_x(),
        ),
    };
    let errs = validate_geometric(&body, tol).unwrap_err();
    let off_plane = errs
        .iter()
        .filter(|e| matches!(e, ValidationError::PlanarFaceResidual { face, .. } if *face == split.face))
        .count();
    assert_eq!(off_plane, 2, "both pillow vertices reported: {errs:?}");
}

/// **Two copies of one plane, their edges stated as the pair's line**: the
/// certificate asks only that the line lies on both, so both edges stand,
/// and that the two faces are one is check 12's to say, of the faces.
#[test]
fn two_copies_of_one_plane_are_refused_as_mergeable_and_not_at_their_edge() {
    let tol = Tol::witness();
    let (mut body, _) = coplanar_pillow(tol);
    let edges: Vec<_> = body.edges().map(|(edge, _)| edge).collect();
    for edge in edges {
        let [a, b] =
            crate::edge_faces(&body, edge).map(|face| body.get_face(face).unwrap().surface);
        assert_ne!(a, b, "two records of the plane");
        let mut spec =
            EdgeCurveSpec::line_between(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
        spec.description = geom_brep::EdgeDescriptionSpec::Intersection {
            pair: geom_brep::SurfacePair::new(a, b),
            selector: geom_brep::CurveSelector::Witness(Point3::new(0.5, 0.0, 0.0)),
        };
        body.set_edge_curve(edge, spec, tol)
            .expect("it lies on both");
    }
    assert_pillow_rests(&body, tol);
}

/// [`coplanar_pillow`] with the split face's plane tilted by the
/// run-scaled sliver angle 3ε about its chords, facing the way the seed's
/// does (`turn` = 1) or against it (−1). The chart descriptions carry no
/// dihedral requirement, so the edges stay legal as they were stored.
fn tilted_pillow(turn: f64, tol: Tol) -> Body<f64> {
    let (mut body, split) = coplanar_pillow(tol);
    let theta = 3.0 * tol.eps();
    let surface_key = body.get_face(split.face).unwrap().surface;
    *body.surface_mut(surface_key).unwrap() = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, turn * theta.sin(), turn * theta.cos()),
            Vec3::unit_x(),
        ),
    };
    body
}

/// Whether tier 3 finds a sliver wedge in `body`.
fn finds_a_sliver_wedge(body: &Body<f64>, tol: Tol) -> bool {
    validate_geometric(body, tol).unwrap_err().iter().any(|e| {
        matches!(
            e,
            ValidationError::SliverDihedral {
                check: crate::validate::WedgeCheck::Dihedral,
                ..
            }
        )
    })
}

/// **An angle in the band refuses where the faces stand over each other**,
/// their normals opposed, and is asked for nothing where the normals agree
/// and the faces run on to opposite sides of the edge (DESIGN `[edges]`).
#[test]
fn a_sliver_wedge_is_rejected_where_the_normals_oppose() {
    let tol = Tol::witness();
    assert!(finds_a_sliver_wedge(&tilted_pillow(-1.0, tol), tol));
    assert!(!finds_a_sliver_wedge(&tilted_pillow(1.0, tol), tol));
}

#[test]
fn dangling_description_is_a_tier1_error() {
    let tol = Tol::witness();
    // An Intersection description whose surface key is ripped out of
    // the arena: the geometry-to-geometry reference check (tier 1,
    // pass 1) fires — alongside the face's own dangling reference.
    let (mut body, split) = coplanar_pillow(tol);
    let s_plus = body.get_face(split.face).unwrap().surface;
    let seed_face = body.face_of_half_edge(split.he_plus).unwrap();
    let s_seed = body.get_face(seed_face).unwrap().surface;
    let mut spec =
        EdgeCurveSpec::line_between(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
    spec.description = geom_brep::EdgeDescriptionSpec::Intersection {
        pair: geom_brep::SurfacePair::new(s_seed, s_plus),
        selector: geom_brep::CurveSelector::Witness(Point3::new(0.5, 0.0, 0.0)),
    };
    // Tilt the split face off the seed's plane first (a legal corner), so
    // that the two planes determine the line, then upgrade.
    *body.surface_mut(s_plus).unwrap() = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_y(), Vec3::unit_x()),
    };
    body.set_edge_curve(split.edge, spec, tol).unwrap();
    // Rip the referenced surface out (raw removal past the hygiene
    // guard).
    body.surfaces.remove(s_plus);
    let errs = validate(&body).unwrap_err();
    assert!(
        errs.iter()
            .any(|e| matches!(e, ValidationError::DanglingDescription { .. })),
        "{errs:?}"
    );
}

#[test]
fn description_references_keep_a_surface_alive() {
    let tol = Tol::witness();
    // A surface referenced ONLY by an edge description is not orphaned:
    // the hygiene guard refuses to remove it and tier 1 does not report
    // OrphanGeometry.
    let (mut body, split) = coplanar_pillow(tol);
    let s_plus = body.get_face(split.face).unwrap().surface;
    let seed_face = body.face_of_half_edge(split.he_plus).unwrap();
    let s_seed = body.get_face(seed_face).unwrap().surface;
    // Make the corner genuine, then describe the edge intrinsically.
    *body.surface_mut(s_plus).unwrap() = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_y(), Vec3::unit_x()),
    };
    let mut spec =
        EdgeCurveSpec::line_between(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
    spec.description = geom_brep::EdgeDescriptionSpec::Intersection {
        pair: geom_brep::SurfacePair::new(s_seed, s_plus),
        selector: geom_brep::CurveSelector::Witness(Point3::new(0.5, 0.0, 0.0)),
    };
    body.set_edge_curve(split.edge, spec, tol).unwrap();
    // Repoint the split face to a NEW surface: the old one is now
    // referenced only by the description — and must survive.
    // Lifts RechartStrandsDescriptions: the stranded description keeping the old surface alive is the row.
    body.set_face_surface_unvouched_for_tests(
        split.face,
        FaceSurface::New {
            surface: Surface::Plane {
                frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_y(), Vec3::unit_x()),
            },
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    assert!(body.get_surface(s_plus).is_ok(), "kept alive");
    assert_eq!(validate(&body), Ok(()), "no OrphanGeometry");
    // (Tier 3 now reports the adjacency incoherence — the description
    // names a surface that is no longer the face's — which is exactly
    // the loud trail this state should leave.)
    let errs = validate_geometric(&body, tol).unwrap_err();
    assert!(
        errs.iter().any(|e| matches!(
            e,
            ValidationError::DescriptionNotAdjacent { edge } if *edge == split.edge
        )),
        "{errs:?}"
    );
}

/// **The ruling's own figure**: two kissing cylinders with one side cut
/// away, the smallest SOLID that carries a cusp edge.
///
/// Cross-section in `z = const`: the crescent between two internally
/// tangent circles — inner centre `(0, 1)` radius 1, outer centre
/// `(0, 2)` radius 2, kissing at the origin — cut by the plane `x = 0`
/// so the material is the `x ≥ 0` lip only and the body stays a
/// manifold (the two-lipped form is the doubled cusp, which is F2's
/// coincident-distinct-edges class, not one edge). Extruded along `z`
/// from 0 to 1, that is a triangular prism's topology exactly: three
/// walls (inner cylinder, the flat cut, outer cylinder) and two caps.
///
/// The cusp edge is the vertical line at the kissing point, `ev[0]`:
/// its two faces are tangent there, and their material sides oppose —
/// the inner wall's material is OUTSIDE its cylinder (`sense: false`),
/// the outer wall's INSIDE its own. Every other edge is a definite
/// corner.
pub(crate) fn cusp_prism(tol: Tol) -> crate::fixtures::RawPrism {
    cusp_prism_of(2.0, std::f64::consts::PI, tol)
}

/// [`cusp_prism`] with the outer circle of radius `r` about `(0, r)`,
/// and the inner arc running `phi` from the kiss to its far end, where
/// the flat cut meets it (`π`: its far point).
fn cusp_prism_of(r: f64, phi: f64, tol: Tol) -> crate::fixtures::RawPrism {
    let mut p = crate::fixtures::raw_prism(3, tol);
    let inner_far = (phi.sin(), 1.0 - phi.cos());
    // Cross-section corners, in the winding the fixture's caps expect
    // (counterclockwise from +z): the kiss, the outer circle's far
    // point, the inner circle's far point.
    let xy = [(0.0, 0.0), (0.0, 2.0 * r), inner_far];
    for (i, (x, y)) in xy.into_iter().enumerate() {
        for (v, z) in [(p.t[i], 1.0), (p.u[i], 0.0)] {
            let point = p.body.get_vertex(v).unwrap().point;
            *p.body.points.get_mut(point).unwrap() = Point3::new(x, y, z);
        }
    }
    let inner = Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 1.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let outer = Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, r, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    };
    // The flat cut through the outer arc's far point and the inner's,
    // its outward normal to the cut's left (`−x` for a cut along `x = 0`).
    let cut = Vec3::new(inner_far.0, inner_far.1 - 2.0 * r, 0.0).normalize();
    let flat = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 2.0 * r, 0.0),
            Vec3::new(cut.y, -cut.x, 0.0),
            cut,
        ),
    };
    let cap_top = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
    };
    let cap_bottom = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), -Vec3::unit_z(), Vec3::unit_x()),
    };
    for (face, surface) in [
        (p.face_top, cap_top),
        (p.face_bottom, cap_bottom),
        (p.face_side[0], outer),
        (p.face_side[1], flat),
        (p.face_side[2], inner),
    ] {
        p.body
            .set_face_surface(
                face,
                FaceSurface::New {
                    surface,
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
    }
    // The inner wall's material is OUTSIDE its cylinder, so its outward
    // normal is the chart normal reversed — the one sense bit this
    // body needs, and the reason the kissing edge is a cusp rather
    // than a seam.
    p.body
        .set_face_sense(p.face_side[2], geom_brep::FaceSense::AGAINST)
        .unwrap();
    for (e, kind) in [
        (p.et[0], Carrier::Arc(r)),
        (p.et[1], Carrier::Segment),
        (p.et[2], Carrier::Arc(1.0)),
        (p.eb[0], Carrier::Arc(r)),
        (p.eb[1], Carrier::Segment),
        (p.eb[2], Carrier::Arc(1.0)),
        (p.ev[0], Carrier::Segment),
        (p.ev[1], Carrier::Segment),
        (p.ev[2], Carrier::Segment),
    ] {
        let spec = edge_spec(&p.body, e, kind);
        p.body.set_edge_curve(e, spec, tol).unwrap();
    }
    // The assembly's rows completed, as its finish would: its two
    // cylinder walls store their rows at rest (C4).
    crate::pcurves::complete_pcurves(&mut p.body, tol).unwrap();
    p
}

/// Which carrier an edge of [`cusp_prism`] takes: the straight ones
/// (the three vertical meridians and the cut face's side) or an arc of
/// one of the two kissing circles, traversed through `x > 0`.
#[derive(Clone, Copy)]
enum Carrier {
    Segment,
    Arc(f64),
}

/// The carrier and description for one edge of [`cusp_prism`], read off
/// the body so the forward contract (increasing parameter runs
/// `he_plus`) holds whichever way the fixture wound it.
fn edge_spec(body: &Body<f64>, edge: crate::entity::EdgeKey, kind: Carrier) -> EdgeCurveSpec<f64> {
    let (start_v, end_v) = body.edge_vertices(edge).unwrap();
    let p0 = *body
        .get_point(body.get_vertex(start_v).unwrap().point)
        .unwrap();
    let p1 = *body
        .get_point(body.get_vertex(end_v).unwrap().point)
        .unwrap();
    let (s1, s2) = adjacent_surfaces(body, edge);
    let (carrier, t0, t1) = match kind {
        Carrier::Segment => {
            let len = p0.distance(p1);
            (
                geom::Curve3::line(p0, geom::stated_direction((p1 - p0) / len)),
                0.0,
                len,
            )
        }
        // θ = 0 is placed at the start point and the axis is chosen so
        // that `v_ref = axis × u_ref` points at +x: the half turn from
        // θ = 0 to θ = π is then the lip's arc, never its mirror.
        Carrier::Arc(radius) => {
            let center = Point3::new(0.0, radius, p0.z);
            let u_ref = (p0 - center) / radius;
            let lip = if u_ref.y < 0.0 {
                Vec3::unit_z()
            } else {
                -Vec3::unit_z()
            };
            // From `p0` to `p1` about `axis`, in `[0, 2π)`: a half turn on
            // the lip's side, any shorter arc the short way round.
            let span = |axis: Vec3<f64>| {
                let w = (p1 - center) / radius;
                let a = w.dot(axis.cross(u_ref)).atan2(w.dot(u_ref));
                if a < 0.0 {
                    a + std::f64::consts::TAU
                } else {
                    a
                }
            };
            let half = |a: f64| (a - std::f64::consts::PI).abs() < 1e-9;
            let axis = if half(span(lip)) || span(lip) < std::f64::consts::PI {
                lip
            } else {
                -lip
            };
            let t1 = if half(span(axis)) {
                std::f64::consts::PI
            } else {
                span(axis)
            };
            (
                geom::Curve3::Circle(geom::Circle::new(
                    geom::Frame::new(center, axis, u_ref),
                    geom_core::Size::fixture(radius),
                )),
                0.0,
                t1,
            )
        }
    };
    let witness = carrier.eval(0.5 * (t0 + t1));
    // The kissing edge is the one whose two faces are the two
    // cylinders; every other edge here is a definite corner.
    let description = if adjacent_are_the_two_cylinders(body, edge) {
        geom_brep::EdgeDescriptionSpec::TangentIntersection {
            pair: geom_brep::SurfacePair::new(s1, s2),
            witness,
        }
    } else {
        geom_brep::EdgeDescriptionSpec::Intersection {
            pair: geom_brep::SurfacePair::new(s1, s2),
            selector: geom_brep::CurveSelector::Witness(witness),
        }
    };
    EdgeCurveSpec {
        description,
        carrier: geom_brep::StatedCurve::new(carrier),
        param_start: t0,
        param_end: t1,
    }
}

fn adjacent_surfaces(
    body: &Body<f64>,
    edge: crate::entity::EdgeKey,
) -> (geom_brep::SurfaceKey, geom_brep::SurfaceKey) {
    let e = body.get_edge(edge).unwrap();
    let face_of = |he| body.face_of_half_edge(he).unwrap();
    (
        body.get_face(face_of(e.he_plus)).unwrap().surface,
        body.get_face(face_of(e.he_minus)).unwrap().surface,
    )
}

fn adjacent_are_the_two_cylinders(body: &Body<f64>, edge: crate::entity::EdgeKey) -> bool {
    let (s1, s2) = adjacent_surfaces(body, edge);
    [s1, s2]
        .iter()
        .all(|&k| matches!(body.get_surface(k), Ok(geom::Surface::Cylinder { .. })))
}

// ------------------------------------------------------------------
// D1's material-wedge verdict table (the #131 ruling), one row per
// arm. Every row that can be red-first is: the arms that refuse are
// pinned on bodies that validated clean before the arm existed, and
// the two legal arms are pinned green on the same fixtures.
// ------------------------------------------------------------------

/// **Row: transverse, legal at the θ = ε/r margin.** The cusp prism's
/// other eight edges are definite corners — cylinder against plane,
/// plane against plane, cylinder against cap — and none of them earns
/// a wedge refusal: the whole body is tier-3 clean.
#[test]
fn transverse_wedges_stay_legal_and_earn_no_wedge_verdict() {
    let tol = Tol::witness();
    let p = cusp_prism(tol);
    assert_eq!(p.body.edges().count(), 9);
    assert_eq!(validate_geometric(&p.body, tol), Ok(()));
}

/// **Row: wedge π, legal.** Two coplanar faces whose material sides
/// AGREE continue one another across the seam — the legal smooth case,
/// unchanged by the material arm.
///
/// **Row: the lamina, refused.** The same geometry with one face's
/// material side flipped is a zero-thickness sheet: the sides oppose
/// and the jets osculate exactly (one plane against another). It
/// validated clean before this arm existed — the unsigned dihedral
/// pass cannot tell it from the seam above, and that is the whole
/// content of "unsigned" — and now refuses per edge: the jets
/// osculate, so the tangency is not jet-determinate.
#[test]
fn the_seam_is_legal_and_the_same_geometry_flipped_is_a_lamina() {
    let tol = Tol::witness();
    let (body, split) = coplanar_pillow(tol);
    assert_pillow_rests(&body, tol);
    let flipped = body
        .flipped_face_sense_for_tests(split.face, geom_core::Tol::witness())
        .unwrap();
    let errs = validate_geometric(&flipped, tol).unwrap_err();
    assert!(
        errs.iter()
            .all(|e| matches!(e, ValidationError::LaminaWedge { .. })),
        "{errs:?}"
    );
    assert_eq!(errs.len(), 2, "one per edge of the digon: {errs:?}");
}

/// **Row: a horn is a tied vertex, decided and kept.** At each end of
/// the cusp prism's kiss edge the cap's two arcs (radii 2 and 1) leave
/// the vertex along `+x`, the cap the horn between them: tier 3 keeps
/// one tie there, the cap's corner, `Cusp`, the two arcs' relative
/// curvature `1 − 1/2` square to the ray, and none at the prism's
/// other vertices. Red if a tie is not detected or not kept, if the
/// horn's side is read about the wrong normal, or if κ_rel is not the
/// two curvatures' difference.
#[test]
fn a_horn_at_the_kiss_is_a_tied_vertex_tier_3_keeps() {
    let tol = Tol::witness();
    let p = cusp_prism(tol);
    let geometric = crate::geometric(&p.body, tol).expect("the cusp prism passes tier 3");
    let facts = geometric.facts();
    for (vertex, cap, arcs) in [
        (p.t[0], p.face_top, [p.et[0], p.et[2]]),
        (p.u[0], p.face_bottom, [p.eb[0], p.eb[2]]),
    ] {
        let ties = facts.ties(vertex);
        assert_eq!(ties.len(), 1, "{vertex:?}: one tie, the cap's corner");
        let tie = ties[0];
        assert_eq!(tie.horn(), Some((cap, WedgeEnd::Cusp)), "{vertex:?}");
        let mut edges = tie.sides().map(|he| p.body.get_half_edge(he).unwrap().edge);
        edges.sort();
        let mut want = arcs;
        want.sort();
        assert_eq!(edges, want, "{vertex:?}: the two arcs");
        assert!(
            (tie.kappa_rel() - 0.5).abs() < 1e-12,
            "{vertex:?}: κ_rel {}",
            tie.kappa_rel()
        );
        assert!(
            (tie.ray() - Vec3::unit_x()).norm() < 1e-12,
            "{vertex:?}: ray {:?}",
            tie.ray()
        );
        assert!(
            tie.across().dot(tie.ray()).abs() < 1e-12,
            "{vertex:?}: across ⊥ ray"
        );
    }
    for (vertex, _) in p.body.vertices() {
        if vertex != p.t[0] && vertex != p.u[0] {
            assert!(facts.ties(vertex).is_empty(), "{vertex:?}: no tie");
        }
    }
}

/// **Row: tier 3 keeps which ends a crease closes at.** On the top piece
/// of `A ∖ B`, two equal cylinders with meeting axes, the walls are tangent
/// at the nodes `(±r, 0, 0)`. One arc of their ellipses runs from node to
/// node and closes at both ends; the other ellipse's is split
/// midway, so of its two arcs one closes at its start alone and one at its
/// end. The rim closes at neither, and the seam, no crease, has no ends
/// read. Red if an end is not kept, is kept of an edge that does not close
/// there, or is taken for the other.
#[test]
fn tier_3_keeps_the_ends_a_crease_closes_at() {
    use geom_brep::contact::CreaseCloses;
    let tol = Tol::witness();
    let r = 1.0;
    let body = crate::node_lens::node_lens(r, core::f64::consts::FRAC_PI_2, 0.0);
    let geometric = crate::geometric(&body, tol).expect("the piece passes tier 3");
    let facts = geometric.facts();
    let mut closing = Vec::new();
    for (key, edge) in body.edges() {
        let at_node = |he| {
            let v = body.get_half_edge(he).unwrap().start;
            let p = crate::readback::vertex_point(&body, v).unwrap();
            (p.x.abs() - r).abs() < 1e-9 && p.y.abs() < 1e-9 && p.z.abs() < 1e-9
        };
        let ellipse = matches!(
            body.edge(key).unwrap().certified().unwrap().carrier(),
            geom::Curve3::Ellipse(_)
        );
        let end = |he| ellipse && at_node(he);
        let want = CreaseCloses {
            start: end(edge.he_plus),
            end: end(edge.he_minus),
        };
        let crease = matches!(facts.class(key), Some(crate::EdgeClass::Crease(_)));
        assert_eq!(facts.closes(key), crease.then_some(want), "{key:?}");
        closing.push((want.start, want.end));
    }
    closing.sort_unstable();
    assert_eq!(
        closing,
        [
            (false, false),
            (false, false),
            (false, true),
            (true, false),
            (true, true)
        ],
        "the rim, the seam and the three arcs"
    );
}

/// **Row: the ends a crease closes at go with the body.** The piece of
/// [`tier_3_keeps_the_ends_a_crease_closes_at`] as built, mirrored, turned,
/// and gathered beside its moved mirror image: on every edge, what is kept
/// is what tier 3 derives on that body, and creases that close at one end
/// alone are among them, so a start taken for an end shows. Red if a graft,
/// the gathering of two, a turn or a mirror drops the ends or swaps them.
#[test]
fn the_ends_a_crease_closes_at_go_with_the_body() {
    use crate::FinishedBody as _;
    let tol = Tol::witness();
    let lens = crate::node_lens::node_lens(1.0, core::f64::consts::FRAC_PI_2, 0.0);
    let turn = geom_core::RigidMotion::rotation(geom_core::UnitVec3::exact_z(), 0.3)
        .unwrap()
        .translated(Vec3::new(10.0, 0.5, 0.2))
        .unwrap();
    let mirror =
        crate::Reflection::across(Point3::new(5.0, 0.0, 0.0), Vec3::unit_x(), tol).unwrap();
    let mirrored = lens.mirrored(&mirror, tol).expect("the mirror image");
    let turned = lens
        .moved_by(&crate::Isometry::Proper(turn), tol)
        .expect("the turned piece");
    let mut both = crate::Assembled::<f64>::new();
    both.graft_finished(&lens, None, tol).expect("the piece");
    both.graft_finished(&mirrored, Some(turn), tol)
        .expect("its mirror image, moved");
    assert!(both.carries_its_arrivals(), "the gathering carries");
    let both = crate::finish_assembled(both, tol)
        .expect("the two finish")
        .body;
    for (what, body, pieces) in [
        ("as built", &lens, 1),
        ("mirrored", &mirrored, 1),
        ("turned", &turned, 1),
        ("gathered", &both, 2),
    ] {
        let derived = crate::geometric(body, tol).expect("the body passes tier 3");
        let kept = body.geometric();
        let mut one_ended = 0;
        for (edge, _) in body.edges() {
            let closes = kept.facts().closes(edge);
            assert_eq!(closes, derived.facts().closes(edge), "{what}, {edge:?}");
            one_ended += usize::from(closes.is_some_and(|c| c.start != c.end));
        }
        assert_eq!(one_ended, 2 * pieces, "{what}: arcs closing at one end");
    }
}

/// One tied pair as [`tied_faces_at`] states it: the faces, each corner's
/// edges, the way the second stands past the first, and the shared
/// creases among the rims.
type TiedPairStated = (
    [crate::FaceKey; 2],
    [[crate::EdgeKey; 2]; 2],
    Vec3<f64>,
    Vec<crate::EdgeKey>,
);

/// The pairs of corners at `vertex` a side is kept of, with that side.
fn kept_at(
    facts: &crate::Tier3Facts<f64>,
    vertex: crate::VertexKey,
) -> Vec<(crate::TiedFaces<f64>, crate::KeptSide<f64>)> {
    let read = facts.tied_faces(vertex).iter();
    read.filter_map(|t| Some((*t, t.side().ok()?))).collect()
}

/// A vertex's tied faces with the order of each pair taken out: the lesser
/// face first.
fn tied_faces_at(facts: &crate::Tier3Facts<f64>, vertex: crate::VertexKey) -> Vec<TiedPairStated> {
    kept_at(facts, vertex)
        .into_iter()
        .map(|(t, kept)| {
            let ([a, b], [ca, cb]) = (t.faces(), t.edges());
            let toward = match kept.side() {
                geom_core::Sign::Positive => kept.normal(),
                geom_core::Sign::Negative => -kept.normal(),
                geom_core::Sign::Zero => panic!("no pair is kept on no side"),
            };
            let mut creases: Vec<crate::EdgeKey> = kept
                .rims()
                .into_iter()
                .filter_map(|r| match r {
                    crate::SectorRim::Crease(e) => Some(e),
                    crate::SectorRim::Decided => None,
                })
                .collect();
            creases.sort_unstable();
            if a < b {
                ([a, b], [ca, cb], toward, creases)
            } else {
                ([b, a], [cb, ca], -toward, creases)
            }
        })
        .collect()
}

/// **Row: tier 3 keeps the two walls of a lens tied at its nodes, and
/// nowhere else, and the fact goes with the body.** The top piece of
/// `A ∖ B`: at each node its wall and its lune share a sector between two
/// arcs that close there, the material between them, so the second stands
/// behind the first, off along the node's radius toward the axis from the
/// wall. As built, mirrored, turned, and gathered beside its moved mirror
/// image, each node keeps one pair, what tier 3 derives on that body. Red
/// if the pair is not kept, if a crease's side is read turned over, if two
/// faces with no sector between them are kept, or if a graft, the gathering
/// of two, a turn or a mirror drops the pair or leaves a part of it behind.
#[test]
fn tier_3_keeps_a_lens_s_walls_tied_at_its_nodes_and_the_fact_goes_with_the_body() {
    use crate::FinishedBody as _;
    let tol = Tol::witness();
    let lens = crate::node_lens::node_lens(1.0, 0.7, 0.0);
    let built = lens.geometric();
    for (vertex, _) in lens.vertices() {
        let p = crate::readback::vertex_point(&lens, vertex).unwrap();
        let node = (p.x.abs() - 1.0).abs() < 1e-9 && p.z.abs() < 1e-9;
        let tied = kept_at(built.facts(), vertex);
        assert_eq!(tied.len(), usize::from(node), "{p:?}: {tied:?}");
        for (_, t) in tied {
            assert_eq!(t.side(), geom_core::Sign::Negative, "{p:?}: a sliver");
            assert!(
                t.rims()
                    .iter()
                    .all(|r| matches!(r, crate::SectorRim::Crease(_))),
                "{p:?}: {t:?}"
            );
        }
    }
    let turn = geom_core::RigidMotion::rotation(geom_core::UnitVec3::exact_z(), 0.3)
        .unwrap()
        .translated(Vec3::new(10.0, 0.5, 0.2))
        .unwrap();
    let mirror =
        crate::Reflection::across(Point3::new(5.0, 0.0, 0.0), Vec3::unit_x(), tol).unwrap();
    let mirrored = lens.mirrored(&mirror, tol).expect("the mirror image");
    let turned = lens
        .moved_by(&crate::Isometry::Proper(turn), tol)
        .expect("the turned piece");
    let mut both = crate::Assembled::<f64>::new();
    both.graft_finished(&lens, None, tol).expect("the piece");
    both.graft_finished(&mirrored, Some(turn), tol)
        .expect("its mirror image, moved");
    let both = crate::finish_assembled(both, tol)
        .expect("the two finish")
        .body;
    for (what, body, pieces) in [
        ("as built", &lens, 1),
        ("mirrored", &mirrored, 1),
        ("turned", &turned, 1),
        ("gathered", &both, 2),
    ] {
        let derived = crate::geometric(body, tol).expect("the body passes tier 3");
        let kept = body.geometric();
        let mut nodes = 0;
        for (vertex, _) in body.vertices() {
            for (_, t) in kept_at(kept.facts(), vertex) {
                // The rims run counterclockwise about the first's normal.
                let away = t.rims().map(|rim| {
                    let crate::SectorRim::Crease(e) = rim else {
                        panic!("{what}: a lens's rims are creases: {t:?}");
                    };
                    let plus = body.get_edge(e).unwrap().he_plus;
                    let plus = body.get_half_edge(plus).unwrap().start == vertex;
                    let curve = body.edge(e).unwrap().certified().unwrap();
                    curve.walk_tangents(plus).0
                });
                assert!(
                    t.normal().dot(away[0].cross(away[1])) > 0.0,
                    "{what}: the rims' order"
                );
            }
            let (kept, derived) = (
                tied_faces_at(kept.facts(), vertex),
                tied_faces_at(derived.facts(), vertex),
            );
            assert_eq!(kept.len(), derived.len(), "{what}, {vertex:?}");
            nodes += kept.len();
            for (k, d) in kept.iter().zip(&derived) {
                assert_eq!((k.0, k.1, &k.3), (d.0, d.1, &d.3), "{what}, {vertex:?}");
                assert!((k.2 - d.2).norm() < 1e-9, "{what}: {:?}, {:?}", k.2, d.2);
            }
        }
        assert_eq!(nodes, 2 * pieces, "{what}: a pair at each node");
    }
}

/// **Row: what a rim read goes with the body, whichever it is.** The lens's
/// kept pairs with their rims stated as a crease and one decided, on its
/// mirror image and on the aggregate a graft makes of it. A mirror runs the
/// rims the other way round and changes neither's reading; a graft names the
/// crease by its new key and keeps the order. Red if either drops a rim's
/// reading, or takes one for the other's.
#[test]
fn what_a_rim_read_goes_with_the_body() {
    use crate::SectorRim::{Crease, Decided};
    let tol = Tol::witness();
    let lens = crate::node_lens::node_lens(1.0, 0.7, 0.0);
    let kept = crate::geometric(&lens, tol).expect("the lens passes tier 3");
    let mirror = geom_core::Affine3::from_parts(
        geom_core::Mat3::from_cols(-Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()),
        Vec3::zero(),
    );
    let mut dst = crate::Body::<f64>::new();
    let keys = crate::graft_disjoint_all_keyed(&mut dst, &lens).expect("the lens grafts");
    let mut facts = kept.facts().clone();
    let mut stated = Vec::new();
    for (vertex, _) in lens.vertices() {
        for (k, pair) in facts.tied_faces_mut(vertex).iter_mut().enumerate() {
            let Ok(side) = &mut pair.side else {
                continue;
            };
            let Crease(e) = side.rims[0] else {
                panic!("a lens's rims are creases");
            };
            side.rims = [Crease(e), Decided];
            stated.push((vertex, k, e));
        }
    }
    assert_eq!(stated.len(), 2, "a pair at each node");
    let moved = facts.moved(&lens, &mirror, true).expect("the mirror image");
    let mut grafted = crate::Tier3Facts::default();
    grafted.graft_in(&facts, &lens, &dst, &keys);
    let rims = |pair: &crate::TiedFaces<f64>| pair.side().map(|side| side.rims());
    for (vertex, k, e) in stated {
        let read = rims(&moved.tied_faces(vertex)[k]);
        assert_eq!(read, Ok([Decided, Crease(e)]));
        let (v, e) = (keys.vertex(vertex).unwrap(), keys.edge(e).unwrap());
        let read = rims(&grafted.tied_faces(v)[k]);
        assert_eq!(read, Ok([Crease(e), Decided]));
    }
}

/// A unit cube, its vertical edge `x = y = 1` carried as a segment spline
/// standing `a` and `b` of the band out of the edge's two planes all along,
/// its ends within ε of their vertices; and that edge. A segment is its own
/// hull, so limb 2's bound is the distance.
fn cube_with_an_edge_stood_off(
    (a, b): (f64, f64),
    tol: Tol,
) -> (Body<f64>, crate::entity::EdgeKey) {
    let unit = (0.0, 1.0);
    let mut body = crate::test_support_fixtures::brick::<f64>(unit, unit, unit, tol);
    let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let on = |q: Point3<f64>| q.x == 1.0 && q.y == 1.0;
    let (edge, p0, p1) = body
        .edges()
        .find_map(|(k, _)| {
            let (v0, v1) = body.edge_vertices(k)?;
            (on(at(v0)) && on(at(v1))).then(|| (k, at(v0), at(v1)))
        })
        .expect("the vertical edge");
    let sides = crate::readback::edge_sides(&body, edge).unwrap();
    let out = Vec3::new(a * tol.eps(), b * tol.eps(), 0.0);
    let knots = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let net = geom::NurbsCurve3::new(knots, vec![p0 + out, p1 + out], vec![1.0; 2]).unwrap();
    let spec = EdgeCurveSpec {
        description: geom_brep::EdgeDescriptionSpec::Intersection {
            pair: geom_brep::SurfacePair::new(sides.plus.surface, sides.minus.surface),
            selector: geom_brep::CurveSelector::Witness(p0.lerp(p1, 0.5) + out),
        },
        carrier: geom_brep::StatedCurve::new(geom::Curve3::Nurbs(std::sync::Arc::new(net))),
        param_start: 0.0,
        param_end: 1.0,
    };
    body.set_edge_curve(edge, spec, tol).unwrap();
    (body, edge)
}

/// **An edge whose image on one face lies past the band off the other keeps
/// no fact, though each distance is within it**
/// ([`crate::Tier3Facts::on_surface`]): the spline edge of
/// [`cube_with_an_edge_stood_off`]. Its image on either plane is its
/// projection, one distance off the carrier, and the carrier stands the other
/// off the other plane. Each is within ε, so tier 3 passes the cube; the fact
/// is kept on both faces where the sum is within ε, and on neither where it
/// is past it. Red if the two are not summed, or if either is counted as the
/// band.
#[test]
fn an_edge_is_kept_on_a_surface_by_the_sum_of_two_distances() {
    let tol = Tol::witness();
    for (a, b, kept) in [
        (0.55, 0.55, false),
        (0.9, 0.2, false),
        (0.2, 0.9, false),
        (0.45, 0.45, true),
        (0.9, 0.05, true),
        (0.0, 0.95, true),
    ] {
        let (body, edge) = cube_with_an_edge_stood_off((a, b), tol);
        let sides = crate::readback::edge_sides(&body, edge).unwrap();
        let of = crate::geometric(&body, tol).expect("each distance is within the band");
        for side in [sides.plus, sides.minus] {
            let on = of.facts().on_surface(side.face).any(|(e, _)| e == edge);
            assert_eq!(on, kept, "{a} and {b} of the band, {:?}", side.face);
        }
    }
}

/// **The image is asked on the surface of the face that keeps the fact**
/// ([`crate::Tier3Facts::on_surface`]): the half disc's top arc as a spline
/// 0.05 of the band out of the wall and 0.6 of it above the top, its row on
/// the wall slipped a fifth of the band round the axis. As bounded, the row's
/// image is then 0.53 off the carrier and the carrier 0.66 off the top and 0.08
/// off the wall. So the row's image is 1.19 off the top, and the projection onto
/// the top 0.74 off the wall: the wall keeps the edge and the top does not. Red
/// if the carrier's distance is read from the surface that the image is on: the
/// top's sum is then 0.61.
#[test]
fn an_edges_image_is_asked_on_the_surface_that_keeps_it() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let eps = tol.eps();
    let mut body = half_disc(1.0, 1.0, (0.0, 0.0, 0.0), false, tol);
    let (edge, sides, wall_first) = body
        .edges()
        .find_map(|(k, _)| {
            let sides = crate::readback::edge_sides(&body, k).ok()?;
            let kind = |f| body.face(f)?.surface().ok();
            let is_wall = |f| matches!(kind(f), Some(Surface::Cylinder { .. }));
            let is_top =
                |f| matches!(kind(f), Some(Surface::Plane { frame }) if frame.origin().z == 1.0);
            let (a, b) = (sides.plus.face, sides.minus.face);
            (is_wall(a) && is_top(b) || is_wall(b) && is_top(a)).then(|| (k, sides, is_wall(a)))
        })
        .expect("the top arc");
    let (wall, top) = if wall_first {
        (sides.plus, sides.minus)
    } else {
        (sides.minus, sides.plus)
    };
    let (v0, _) = body.edge_vertices(edge).unwrap();
    let from = *body.get_point(body.get_vertex(v0).unwrap().point).unwrap();
    // Half round from the edge's start, by `+y`.
    let way = if from.x > 0.0 { 1.0 } else { -1.0 };
    // A half circle as one rational cubic: the ends, and over each the corner
    // of the box two radii high.
    let arc = |out: f64, up: f64, slip: f64| {
        let (sin, cos) = slip.sin_cos();
        let at = |(x, y): (f64, f64)| {
            let (x, y) = ((1.0 + out) * x * way, (1.0 + out) * y);
            Point3::new(x * cos - y * sin, x * sin + y * cos, 1.0 + up)
        };
        let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
        let net = geom::NurbsCurve3::new(
            KnotVector::clamped(knots, 3).unwrap(),
            [(1.0, 0.0), (1.0, 2.0), (-1.0, 2.0), (-1.0, 0.0)]
                .map(at)
                .to_vec(),
            vec![1.0, 1.0 / 3.0, 1.0 / 3.0, 1.0],
        )
        .unwrap();
        geom::Curve3::Nurbs(std::sync::Arc::new(net))
    };
    let carrier = arc(0.05 * eps, 0.6 * eps, 0.0);
    let spec = EdgeCurveSpec {
        description: geom_brep::EdgeDescriptionSpec::Intersection {
            pair: geom_brep::SurfacePair::new(wall.surface, top.surface),
            selector: geom_brep::CurveSelector::Witness(carrier.eval(0.5)),
        },
        carrier: geom_brep::StatedCurve::new(carrier.clone()),
        param_start: 0.0,
        param_end: 1.0,
    };
    body.set_edge_curve(edge, spec, tol).unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    let on = body.face(wall.face).unwrap().surface().unwrap().clone();
    let slipped = arc(0.05 * eps, 0.6 * eps, 0.2 * eps);
    let row = geom_brep::chart_pcurve_over(&slipped, 0.0, 1.0, &on, band).unwrap();
    let geom_brep::Pcurve::Projected(image) = row else {
        panic!("a spline's image on a cylinder is projected")
    };
    let lane = Some(geom_brep::FittedLane::certified());
    let cache =
        geom_brep::PcurveCache::certify_projected(*image, 0.0, 1.0, &carrier, &on, band, lane)
            .expect("the slipped row is within the band");
    body.attach_pcurve(wall.half_edge, cache);
    let of = crate::geometric(&body, tol).expect("each distance is within the band");
    let keeps = |face| of.facts().on_surface(face).any(|(e, _)| e == edge);
    assert!(
        keeps(wall.face),
        "the projection onto the top, off the wall"
    );
    assert!(!keeps(top.face), "the wall's row, off the top");
}

/// **The edges on each face's surface go with the body**
/// ([`crate::Tier3Facts::on_surface`]): a cube whose spline edge keeps the
/// fact ([`cube_with_an_edge_stood_off`]), as built, mirrored, turned, and
/// gathered beside its moved mirror image. On every face what is kept is what
/// tier 3 derives on that body, and the spline edge is kept on both of its
/// own. Red if a graft, the gathering of two, a turn or a mirror drops an edge
/// from its surface.
#[test]
fn the_edges_on_each_surface_go_with_the_body() {
    use crate::FinishedBody as _;
    let tol = Tol::witness();
    let (cube, _) = cube_with_an_edge_stood_off((0.3, 0.3), tol);
    let cube = crate::test_support::finished("the cube", cube, tol);
    let turn = geom_core::RigidMotion::rotation(geom_core::UnitVec3::exact_z(), 0.3)
        .unwrap()
        .translated(Vec3::new(10.0, 0.5, 0.2))
        .unwrap();
    let mirror =
        crate::Reflection::across(Point3::new(5.0, 0.0, 0.0), Vec3::unit_x(), tol).unwrap();
    let mirrored = cube.mirrored(&mirror, tol).expect("the mirror image");
    let turned = cube
        .moved_by(&crate::Isometry::Proper(turn), tol)
        .expect("the turned cube");
    let mut both = crate::Assembled::<f64>::new();
    both.graft_finished(&cube, None, tol).expect("the cube");
    both.graft_finished(&mirrored, Some(turn), tol)
        .expect("its mirror image, moved");
    assert!(both.carries_its_arrivals(), "the gathering carries");
    let both = crate::finish_assembled(both, tol)
        .expect("the two finish")
        .body;
    for (what, body, cubes) in [
        ("as built", &cube, 1),
        ("mirrored", &mirrored, 1),
        ("turned", &turned, 1),
        ("gathered", &both, 2),
    ] {
        let derived = crate::geometric(body, tol).expect("the body passes tier 3");
        let mut splines = 0;
        for (face, _) in body.faces() {
            let on = |f: &crate::Tier3Facts<f64>| {
                let mut on: Vec<_> = f.on_surface(face).map(|(e, _)| e).collect();
                on.sort_unstable();
                on
            };
            let kept = on(body.geometric().facts());
            assert_eq!(kept, on(derived.facts()), "{what}, {face:?}");
            splines += kept
                .iter()
                .filter_map(|&e| body.edge(e)?.certified())
                .filter(|c| matches!(c.carrier(), geom::Curve3::Nurbs(_)))
                .count();
        }
        assert_eq!(splines, 2 * cubes, "{what}: the spline edge on both faces");
    }
}

/// **Row: a horn whose arcs curve alike within the band refuses typed,
/// naming its vertex.** The cusp prism with its outer arc's radius
/// `1/(1 − κ)`, `κ = 1e-2`, and its inner arc cut short where the arcs'
/// sagitta over it lies in the band: tier 3 refuses
/// `TiedVertexUnread` in band at each end of the kiss, whatever else it
/// finds there (check 4's own reading of the kiss edge). Red if
/// an in-band tie passes, or is refused at another vertex or untyped.
#[test]
fn a_horn_whose_arcs_curve_alike_within_the_band_refuses_typed() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    // The arcs' relative curvature κ = 1e-2, and the inner arc cut at
    // the length over which their sagitta `κ·φ²/2` is the band's
    // midpoint, so the crescent stays wide at every ε.
    let kappa = 1e-2;
    let phi = ((band.zero() + band.escalate()) / kappa).sqrt();
    let p = cusp_prism_of(1.0 / (1.0 - kappa), phi, tol);
    let errs = validate_geometric(&p.body, tol).expect_err("an in-band tie refuses");
    let at: Vec<_> = errs
        .iter()
        .filter_map(|e| match e {
            ValidationError::TiedVertexUnread {
                vertex,
                cause: crate::TieRefused::InBand(_),
                ..
            } => Some(*vertex),
            _ => None,
        })
        .collect();
    let mut want = vec![p.t[0], p.u[0]];
    let mut got = at.clone();
    want.sort();
    got.sort();
    assert_eq!(got, want, "{errs:?}");
}

/// **Row: wedge 0, legal because jet-determinate.** The ruling's own
/// figure — two kissing cylinders with one side cut away — meets along
/// one shared edge whose faces' outward normals oppose and whose
/// κ_rel is definite (radii 1 and 2): the tangency is determined by
/// the body, exactly as a π seam's is, and the body is tier-3 clean
/// with nothing declared. The kiss edge's contact mark is `Tangent`:
/// check 4 judged a jet-determinate tangency there rather than
/// exempting the edge. The mark alone does not say which END — a π
/// seam is marked the same — so the row reads the end off the same
/// sign chain the arm uses ([`material_end`]).
#[test]
fn a_jet_determinate_cusp_is_legal_at_rest_with_nothing_declared() {
    let tol = Tol::witness();
    let p = cusp_prism(tol);
    let kiss = kiss_edge(&p);
    assert_eq!(material_end(&p.body, kiss), WedgeEnd::Cusp);
    assert_eq!(validate_geometric(&p.body, tol), Ok(()));
    let marks = crate::validate::contact_marks(&p.body, tol).expect("the cusp prism is valid");
    assert_eq!(
        marks.get(kiss),
        Some(&crate::validate::ContactMark::Tangent)
    );
}

/// **Row: a transverse corner beside a legal cusp still owes its
/// intrinsic description.** A definitely-transverse edge of the cusp
/// prism, stored in a declared conventional form, refuses
/// `TransverseNotIntrinsic` and nothing else: the legal cusp beside it
/// contributes no verdict of its own.
#[test]
fn a_transverse_corner_beside_a_legal_cusp_still_refuses_its_conventional_form() {
    let tol = Tol::witness();
    let mut p = cusp_prism(tol);
    // ev[1]: the vertical meridian where the outer wall meets the flat
    // cut — a definite corner — re-stored as a line at rest in the flat
    // face's chart.
    let corner = p.ev[1];
    let (v0, v1) = p.body.edge_vertices(corner).unwrap();
    let at = |v| {
        *p.body
            .get_point(p.body.get_vertex(v).unwrap().point)
            .unwrap()
    };
    let (start, end) = (at(v0), at(v1));
    let flat_chart = p.body.get_face(p.face_side[1]).unwrap().surface;
    let spec = EdgeCurveSpec::line_between(start, end).at_rest_in_chart(flat_chart, false);
    p.body.set_edge_curve(corner, spec, tol).unwrap();
    assert_eq!(
        validate_geometric(&p.body, tol).unwrap_err(),
        vec![ValidationError::TransverseNotIntrinsic { edge: corner }],
        "the corner's demand refuses; the cusp beside it adds nothing"
    );
}
/// **Rows: wedge 0 ↔ wedge 2π under `revert`.** Reverting negates
/// every face's outward normal at once, which negates the material
/// κ_rel — so the same body, same keys, reads as the knife slit, and
/// the arm's verdict is the mirror row: legal together or not at all.
///
/// **Why the reverted body is not asserted wholly green**: `revert`
/// bounds the COMPLEMENTARY volume, so tier 3's positive-volume
/// invariant refuses every reverted bounded solid. That is a fact
/// about `revert`, not about cusps, and the cube control row below is
/// the evidence. What the wedge arm owes is that it contributes
/// nothing to the reverted body's verdict — the slit is legal on the
/// cusp's terms — pinned here on arenas that are key-for-key the
/// source's, which is what "bit-faithfully" buys. The validator no
/// longer names the end it saw, so the row reads it off the arm's own
/// sign chain ([`material_end`]).
#[test]
fn revert_maps_the_legal_cusp_to_the_legal_slit() {
    let tol = Tol::witness();
    let p = cusp_prism(tol);
    let kiss = kiss_edge(&p);
    let reverted = p.body.revert().unwrap();
    assert_eq!(validate(&reverted), Ok(()));
    assert_eq!(material_end(&p.body, kiss), WedgeEnd::Cusp);
    assert_eq!(
        material_end(&reverted, kiss),
        WedgeEnd::Slit,
        "the cusp's revert image is the slit"
    );
    assert_eq!(
        validate_geometric(&reverted, tol).unwrap_err(),
        vec![ValidationError::NegativeVolume {
            solid: reverted.solids().next().expect("one solid").0
        }],
        "the wedge arm contributes nothing to the slit's verdict"
    );
    // That residue is `revert`'s own ratified posture — a reverted
    // body is tier-2 currency and never tier-3, failing exactly
    // `NegativeVolume` (`crate::revert` module docs, pinned on a real
    // cube by the M3 PR 1 acceptance row) — so it says nothing about
    // this body's wedges.
    // Bit-faithful: revert is an involution, so the pair really is one
    // body read two ways.
    let back = reverted.revert().unwrap();
    assert_eq!(
        crate::fixtures::deep_snapshot(&back),
        crate::fixtures::deep_snapshot(&p.body)
    );
}

/// **Row: the second-order band, all three outcomes**, on one family
/// where only κ_rel moves: two cylinders kissing along the y axis with
/// opposed material sides, the outer radius chosen to put the jet
/// margin definitely outside the band, exactly at zero, and inside the
/// band.
///
/// - determinate (radii 1 and 2) — the wedge is decided and legal, so
///   the only verdict left is the prefer-intrinsic demand on the
///   conventional line both edges carry;
/// - osculating (radii 1 and 1) — conformal along the locus, the
///   lamina the material arm does not admit;
/// - in-band (κ_rel = 24ε levered at the faces' reach, half the
///   seam, so the sagitta margin is 3ε at every CI ε row) — the
///   honest escalation, naming
///   `geom_brep::WedgeRead::SecondOrder`, and NOT a refusal: ε-tightening escalates
///   an edge, it never flips a valid body to invalid.
#[test]
fn the_second_order_band_has_three_outcomes_and_they_are_three_answers() {
    let tol = Tol::witness();
    let eps = tol.get().eps;
    let (determinate, [seg, split]) = kissing_cylinder_pillow(tol, 2.0);
    assert_eq!(
        determinate,
        vec![
            ValidationError::TangentNotIntrinsic { edge: seg },
            ValidationError::TangentNotIntrinsic { edge: split },
        ]
    );
    let (osculating, _) = kissing_cylinder_pillow(tol, 1.0);
    assert!(
        osculating
            .iter()
            .all(|e| matches!(e, ValidationError::LaminaWedge { .. })),
        "{osculating:?}"
    );
    let (in_band, _) = kissing_cylinder_pillow(tol, 1.0 / (1.0 - 24.0 * eps));
    assert!(
        in_band.iter().all(|e| matches!(
            e,
            ValidationError::SliverDihedral {
                check: crate::validate::WedgeCheck::SecondOrder,
                cause: Indeterminate {
                    predicate: read,
                    ..
                },
                ..
            } if *read == geom_brep::WedgeRead::SecondOrder.erased())),
        "{in_band:?}"
    );
}

/// **Check 4, the shared-rim routing and the edge's own door spell no
/// wedge reading of their own.** Each reads an edge's wedge through
/// `geom_brep::edge_wedge_over` once, over a walk built by its one door:
/// an edge's `WedgeWalk::along_edge` (inside `edge_wedge_walk`, which
/// check 4 and `crate::edge_wedge` share), the rim's
/// `WedgeWalk::around_circle`. The walk, its hook, the edge's interior
/// stations and the pairing of a corner are out of their reach by type
/// (crate-private, or asked only of a tangency token), so what this row
/// pins is the rest: a class read (`classify_dihedral`),
/// a sign or a pairing (`.convexity(`, `geom_brep::WedgeRead::Sign`, `.pairing(`,
/// `gradient_alignment(`, `normals_alignment(`), a station minted by
/// hand, a `geom_brep::WedgeRead::SecondOrder` decide or a material read inlined
/// back into either file's production code reds here. The link's
/// reading one order down (`link/second_order.rs`) reads another picture
/// (a cone's cut at a tied ray, not a dihedral along an edge): it calls
/// no fold or walk and spells none of these. The
/// `#[cfg(test)]` modules are blanked first: a row there asserting a
/// predicate name is not a second spelling.
#[test]
fn check_4_and_the_rim_read_the_wedge_through_the_one_fold() {
    // The code-and-literals view with every `#[cfg(test)] mod … { … }`
    // blanked, carved on the code-only view where every bracket is real.
    let production = |text: &str| {
        use test_utils::source::{balanced_end, code_and_literals, code_only, skip_ws, word_at};
        let code = code_only(text);
        let mut kept = code_and_literals(text).into_bytes();
        assert_eq!(code.len(), kept.len(), "the two views align byte for byte");
        let mut from = 0;
        while let Some(at) = code[from..].find("#[cfg(test)]").map(|i| i + from) {
            let mut item = skip_ws(&code, at + "#[cfg(test)]".len());
            while code[item..].starts_with("#[") {
                let attr_end = balanced_end(&code, item + 1).expect("an attribute closes");
                item = skip_ws(&code, attr_end + 1);
            }
            from = item;
            if !word_at(&code, item, "mod") {
                continue;
            }
            let open = item + code[item..].find('{').expect("a test module has a body");
            let close = balanced_end(&code, open).expect("a test module closes");
            kept[at..=close].fill(b' ');
            from = close;
        }
        String::from_utf8(kept).expect("only ASCII spans are blanked")
    };
    let scan = |file: &str, calls: &[(&str, usize)], spellings: &[&str]| {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
        let source = production(&std::fs::read_to_string(path).unwrap());
        for &(call, count) in calls {
            assert_eq!(
                source.matches(call).count(),
                count,
                "`{file}` calls `{call}` {count} time(s)"
            );
        }
        for spelling in spellings {
            assert!(
                !source.contains(spelling),
                "`{file}` spells `{spelling}` beside the walk"
            );
        }
    };
    let reads = [
        "\"geom_brep::WedgeRead::SecondOrder\"",
        "geom_brep::WedgeRead::SecondOrder(",
        "tangent_jet(",
        "classify_dihedral(",
        ".convexity(",
        "\"geom_brep::WedgeRead::Sign\"",
        ".pairing(",
        "gradient_alignment(",
        "normals_alignment(",
        "Station::on(",
        "material_bend(",
    ];
    let material = [
        "\"geom_brep::WedgeRead::CuspSide\"",
        "\"geom_brep::WedgeRead::MaterialSide\"",
        "folded_lever_arm(",
    ];
    scan(
        "src/validate.rs",
        &[
            ("edge_wedge_over(", 0),
            ("edge_wedge_over_as(", 0),
            ("WedgeWalk::along_edge(", 0),
            ("WedgeWalk::around_circle(", 0),
        ],
        &reads,
    );
    scan(
        "src/edge_wedge.rs",
        &[
            ("edge_wedge_over_as(", 1),
            ("edge_wedge_over(", 0),
            ("WedgeWalk::along_edge(", 1),
            ("WedgeWalk::around_circle(", 0),
        ],
        &reads,
    );
    scan(
        "src/rim_wedge.rs",
        &[
            ("edge_wedge_over(", 0),
            ("edge_wedge_over_as(", 0),
            ("rim_routing_wedge(", 1),
            ("WedgeWalk::around_circle(", 1),
            ("WedgeWalk::along_edge(", 0),
        ],
        &[reads.as_slice(), material.as_slice()].concat(),
    );
    // The link's reading one order down reads another picture: no fold,
    // no walk, and none of the readers' names.
    scan(
        "src/link/second_order.rs",
        &[
            ("edge_wedge_over(", 0),
            ("second_order_walk(", 0),
            ("WedgeWalk::", 0),
        ],
        &[reads.as_slice(), material.as_slice()].concat(),
    );
}

/// **Row: the must-carry rule and tier 3 read one second-order walk.**
/// The family above, asked of both callers of
/// `geom_brep::second_order_walk` at once: the rule a constructor asks
/// (`geom_brep::must_carry_over_edge`) and tier 3's check 4. Each pair
/// below is one radius read by both, so a change to the walk's decision
/// moves both halves of a row together.
#[test]
fn the_must_carry_rule_and_tier_3_answer_one_family_through_one_walk() {
    use geom_brep::{MustCarryRung, MustCarryVerdict, must_carry_over_edge};
    let tol = Tol::witness();
    let eps = tol.get().eps;
    let band = geom_core::Band::linear(tol).expect("the witness band");
    let cylinder = |radius: f64| Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, radius),
            Vec3::unit_y(),
            Vec3::unit_x(),
        ),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    };
    let carrier = geom::Curve3::line(Point3::new(0.0, 0.0, 0.0), geom_core::UnitVec3::exact_y());
    // The pillow's two faces are bounded by its two coincident seams, so
    // each reaches half a seam from the seam's middle: the wedge's
    // reach tier 3 reads (`crate::wedge_reach`).
    let reach = 0.5;
    let rule = |r2: f64| {
        must_carry_over_edge(
            &cylinder(1.0),
            &cylinder(r2),
            &carrier,
            0.0,
            1.0,
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(reach)),
            band,
        )
    };

    let (tier3, [seg, split]) = kissing_cylinder_pillow(tol, 2.0);
    assert_eq!(
        (rule(2.0), tier3),
        (
            MustCarryVerdict::JetDeterminate,
            vec![
                ValidationError::TangentNotIntrinsic { edge: seg },
                ValidationError::TangentNotIntrinsic { edge: split },
            ]
        ),
        "determinate: the rule demands the intrinsic tangency and tier 3 refuses its absence"
    );

    let (tier3, _) = kissing_cylinder_pillow(tol, 1.0);
    assert_eq!(
        rule(1.0),
        MustCarryVerdict::UnderDetermined,
        "osculating: the rule"
    );
    assert!(
        !tier3.is_empty()
            && tier3
                .iter()
                .all(|e| matches!(e, ValidationError::LaminaWedge { .. })),
        "osculating: tier 3 reads the same under-determination as a lamina: {tier3:?}"
    );

    let r2 = 1.0 / (1.0 - 24.0 * eps);
    let (tier3, _) = kissing_cylinder_pillow(tol, r2);
    assert!(
        matches!(
            rule(r2),
            MustCarryVerdict::InBand(e) if e.rung() == MustCarryRung::Bend
                && e.diag().predicate == geom_brep::WedgeRead::SecondOrder.erased()
        ),
        "in band: the rule escalates second-order: {:?}",
        rule(r2)
    );
    assert!(
        !tier3.is_empty()
            && tier3.iter().all(|e| matches!(
                e,
                ValidationError::SliverDihedral {
                    check: crate::validate::WedgeCheck::SecondOrder,
                    cause: Indeterminate {
                        predicate: read,
                        ..
                    },
                    ..
                } if *read == geom_brep::WedgeRead::SecondOrder.erased())),
        "in band: tier 3 escalates second-order: {tier3:?}"
    );
}

/// The 3′ pass judges a wedge end exactly as tier 3 does: the local
/// battery reads no contact record, so a jet-determinate cusp passes
/// 3′ with no records. A face–face record of the cusp's two walls is
/// the census's to read, never the battery's, and the census reads it
/// stale: the walls are tangent along their shared edge, which both
/// bound, so their interiors do not meet along it, whatever their
/// sides (the cusp's material is the crescent between them).
#[test]
fn the_pseudomanifold_gate_judges_a_cusp_as_tier_3_does() {
    let tol = Tol::witness();
    let p = cusp_prism(tol);
    assert_eq!(
        crate::validate::validate_pseudomanifold(&p.body, &crate::ContactRecords::default(), tol),
        Ok(())
    );
    let records: crate::ContactRecords = [crate::Cited::new(
        crate::Contact::new(
            &p.body,
            crate::Cell::Face(p.face_side[0]),
            crate::Cell::Face(p.face_side[2]),
        )
        .unwrap(),
        crate::Cites::decided(0),
    )]
    .into_iter()
    .collect();
    let errors = crate::validate::validate_pseudomanifold(&p.body, &records, tol)
        .expect_err("the census reads the record");
    assert!(
        matches!(
            &errors[..],
            [ValidationError::StaleContactDeclaration {
                declaration: crate::validate::StaleDeclaration::Patch { .. }
            }]
        ),
        "only the record's own confirm refuses, stale: {errors:?}"
    );
}

/// The kissing edge of a [`cusp_prism`]: the vertical meridian at the
/// tangency, between the two cylinder walls.
fn kiss_edge(p: &crate::fixtures::RawPrism) -> crate::entity::EdgeKey {
    p.ev[0]
}

/// Which END of the wedge range `edge` sits at, read at its mid sample
/// through the sign chain check 4's material arm uses: the jet's κ_rel
/// signed into the plus face's outward frame, positive the cusp and
/// negative the slit. For an edge whose faces' material sides oppose
/// and whose κ_rel is definite — the caller's fixture guarantees both.
fn material_end(body: &Body<f64>, edge: crate::entity::EdgeKey) -> WedgeEnd {
    let e = body.get_edge(edge).unwrap();
    let curve = body
        .get_curve_geom(e.curve)
        .and_then(crate::CurveGeom::certified)
        .unwrap();
    let face = |he| body.get_face(body.face_of_half_edge(he).unwrap()).unwrap();
    let (plus, minus) = (face(e.he_plus), face(e.he_minus));
    let t = curve.sample_param(geom_brep::CERT_SAMPLES / 2);
    let (point, tau) = curve.carrier().ders1(t);
    let jet = geom_brep::tangent_jet(
        body.get_surface(plus.surface).unwrap(),
        body.get_surface(minus.surface).unwrap(),
        point,
        tau,
    );
    let bend = jet.material_bend(plus.sense).decide(
        geom_brep::WedgeRead::CuspSide,
        geom_core::test_support::fixture_lever(1.0),
        geom_core::Band::linear(Tol::witness()).unwrap(),
    );
    match bend.map(|decided| decided.sign) {
        Ok(geom_core::Sign::Positive) => WedgeEnd::Cusp,
        Ok(geom_core::Sign::Negative) => WedgeEnd::Slit,
        other => panic!("a definite κ_rel is the fixture's premise: {other:?}"),
    }
}

/// The tier-3 verdict on a digon pillow whose two faces are cylinders
/// kissing along the shared chord — radius 1 against `r2` — with the
/// second face's material side flipped so the pair is the wedge-0/2π
/// arm. The body is deliberately degenerate (zero-area faces): what it
/// is for is the SECOND-ORDER band, which needs only two tangent
/// surfaces and an edge between them. Neither face has a side to read, so
/// check 6 refuses both, and what is returned is the rest.
fn kissing_cylinder_pillow(
    tol: Tol,
    r2: f64,
) -> (Vec<ValidationError>, [crate::entity::EdgeKey; 2]) {
    let mut body = Body::<f64>::new();
    let seed = body
        .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    let seg = body
        .mev_line(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            Point3::new(0.0, 1.0, 0.0),
            tol,
        )
        .unwrap();
    let cylinder = |radius: f64| Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, radius),
            Vec3::unit_y(),
            Vec3::unit_x(),
        ),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    };
    let split = body
        .mef(
            MefSite::Chords {
                he1: seg.he_plus,
                he2: seg.he_minus,
            },
            EdgeCurveSpec::line_between(Point3::new(0.0, 0.0, 0.0), Point3::new(0.0, 1.0, 0.0)),
            FaceSurface::New {
                surface: cylinder(r2),
                sense: geom_brep::FaceSense::ALONG,
            },
            tol,
        )
        .unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: cylinder(1.0),
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let chart = body.get_face(split.face).unwrap().surface;
    for e in [seg.edge, split.edge] {
        let spec =
            EdgeCurveSpec::line_between(Point3::new(0.0, 0.0, 0.0), Point3::new(0.0, 1.0, 0.0))
                .at_rest_in_chart(chart, false);
        body.set_edge_curve(e, spec, tol).unwrap();
    }
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    let flipped = body
        .flipped_face_sense_for_tests(split.face, geom_core::Tol::witness())
        .unwrap();
    let found = validate_geometric(&flipped, tol).unwrap_err();
    let (unread, rest): (Vec<_>, Vec<_>) = found
        .into_iter()
        .partition(|e| matches!(e, ValidationError::CurvedSideUnread { .. }));
    assert_eq!(unread.len(), 2, "a face of no area has no side: {unread:?}");
    (rest, [seg.edge, split.edge])
}

/// **What each verdict of the fold EMITS at tier 3, and the mark it
/// earns** — `wedge_reading`, check 4's half of the decision, called
/// with every verdict because the pairing and end disagreements are
/// states no fixture can reach: a mutation dropping their finding on the
/// floor would keep every fixture green while restoring the silence the
/// finding exists to end.
///
/// Every settled wedge is legal — the two ends included, because the
/// fold hands one out only over a jet-determinate tangency — and the
/// lamina and every mixed edge are what refuse. A crease refuses only a
/// conventional description; a wrap edge is marked a seam by kind
/// wherever its wedge settled.
#[test]
fn wedge_reading_table() {
    use crate::validate::ContactMark as M;
    use geom_brep::{Bend, Convexity, MixedStations, WedgeVerdict as V};
    let edge = crate::fixtures::raw_prism(3, Tol::witness())
        .body
        .edges()
        .next()
        .expect("the fixture has edges")
        .0;
    let read = |verdict, wrap, conventional| wedge_reading(verdict, edge, wrap, conventional);
    let margin = geom_core::MarginDiag::value(1e-3);
    let crease = |convexity| V::Crease {
        convexity,
        margin,
        closes: None,
    };
    let settled = [
        (crease(Convexity::Convex), M::Transverse),
        (crease(Convexity::Concave), M::Transverse),
        (
            V::Seam {
                bend: Bend::Determinate,
                margin: None,
            },
            M::Tangent,
        ),
        (
            V::Seam {
                bend: Bend::UnderDetermined,
                margin: None,
            },
            M::SmoothUnderdetermined,
        ),
        (
            V::End {
                end: WedgeEnd::Cusp,
                bend: Bend::Determinate,
                margin,
            },
            M::Tangent,
        ),
        (
            V::End {
                end: WedgeEnd::Slit,
                bend: Bend::Determinate,
                margin,
            },
            M::Tangent,
        ),
        (
            V::End {
                end: WedgeEnd::Cusp,
                bend: Bend::UnderDetermined,
                margin,
            },
            M::SmoothUnderdetermined,
        ),
    ];
    for (verdict, mark) in settled {
        assert_eq!(
            read(verdict, false, false),
            (mark, None),
            "{verdict:?} is legal at rest"
        );
        assert_eq!(
            read(verdict, true, false),
            (M::Seam, None),
            "{verdict:?} on a wrap edge"
        );
    }
    assert!(
        matches!(
            read(crease(Convexity::Convex), false, true),
            (
                M::Transverse,
                Some(ValidationError::TransverseNotIntrinsic { .. })
            )
        ),
        "a crease refuses a conventional description"
    );
    assert!(
        matches!(
            read(V::Lamina, false, false),
            (
                M::SmoothUnderdetermined,
                Some(ValidationError::LaminaWedge { .. })
            )
        ),
        "a lamina is refused"
    );
    for (stations, ending) in [
        (
            MixedStations::Sign {
                convex: 2,
                concave: 3,
            },
            None,
        ),
        (
            MixedStations::Class {
                transverse: 1,
                smooth: 2,
            },
            None,
        ),
        (
            MixedStations::Pairing {
                aligned: 1,
                opposed: 2,
            },
            Some(geom_core::KERNEL_OR_FILE_DEFECT_ENDING),
        ),
        (
            MixedStations::End { cusp: 3, slit: 4 },
            Some(geom_core::KERNEL_OR_FILE_DEFECT_ENDING),
        ),
        (
            MixedStations::Contrary { crossing: true },
            Some(geom_core::KERNEL_OR_FILE_DEFECT_ENDING),
        ),
        (
            MixedStations::Contrary { crossing: false },
            Some(geom_core::KERNEL_OR_FILE_DEFECT_ENDING),
        ),
    ] {
        let (mark, finding) = read(V::Mixed(stations), true, false);
        assert_eq!(mark, M::Unmarked, "{stations:?}");
        let Some(finding @ ValidationError::MixedDihedral { stations: s, .. }) = finding else {
            panic!("a mixed edge is refused, naming its stations, wrap or not: {stations:?}");
        };
        assert_eq!(s, stations);
        let text = finding.render(geom_brep::recourse::Reading::AtRest);
        match ending {
            Some(defect) => assert!(text.ends_with(defect), "{text}"),
            None => assert!(text.contains(geom_core::MOVE_RECOURSE), "{text}"),
        }
    }
}

/// The tolerance a refusal's text offers, read off its sentence.
fn offered_tolerance(text: &str) -> f64 {
    let after = text
        .split("tighten the tolerance below ")
        .nth(1)
        .unwrap_or_else(|| panic!("no tolerance offered: {text}"));
    after.trim_end_matches(" m").parse().unwrap()
}

/// **The material reads stop with the margin their decision decided,
/// and check 4 ends each stop as its decision.** At `K = 1.2` and an
/// arm of `1.3·ε` the arm gate passes, and a plane leaning 42° or 30°
/// off another reads smooth there (the wedge `sin θ · arm` is within
/// ε): the state check 4 reaches. Their pairing margin `cos θ · arm` is
/// decided zero at 42° and in band at 30°, and both refuse as the one
/// pairing decision — the arm's lever with a tolerance that decides it.
/// At 30° the wedge reads zero at the pairing's own `m/K`, which is
/// offered; at 42° it would not, so the offer is the wedge's `w/K`,
/// where the wedge and the pairing both decide. An end read that decided
/// Zero, past a magnitude decided positive, ends as a defect.
#[test]
fn material_reads_stop_with_their_decided_margin_and_end_as_their_decision() {
    let (eps, k) = (1e-9, 1.2);
    let band = geom_core::Band::new(eps, k * eps).unwrap();
    let arm = 1.3 * eps;
    let edge = crate::fixtures::raw_prism(3, Tol::witness())
        .body
        .edges()
        .next()
        .expect("the fixture has edges")
        .0;
    let origin = Point3::new(0.0, 0.0, 0.0);
    let floor = Surface::Plane {
        frame: geom::Frame::new(origin, Vec3::unit_z(), Vec3::unit_x()),
    };
    let leaning = |degrees: f64| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        Surface::Plane {
            frame: geom::Frame::new(origin, Vec3::new(sin, 0.0, cos), Vec3::unit_y()),
        }
    };
    let lead = "which side of an edge the material of its two smoothly meeting faces lies on \
                is undecided. Recourse: move the geometry so that edge's faces clearly run farther \
                and none curves tightly there, or, if this length is intended, tighten the \
                tolerance below ";
    let sin42 = 42.0_f64.to_radians().sin();
    let cos30 = 30.0_f64.to_radians().cos();
    for (label, degrees, offered) in [
        ("decided zero", 42.0, sin42 * arm / k),
        ("in band", 30.0, cos30 * arm / k),
    ] {
        let wall = leaning(degrees);
        // Both planes hold the y axis: the walk along it reads every
        // station tangent, and the pairing stops it.
        let axis = geom::Curve3::line(origin, geom_core::UnitVec3::exact_y());
        let side = |surface| geom_brep::SideFace {
            surface,
            sense: geom_brep::FaceSense::ALONG,
        };
        let walk = geom_brep::WedgeWalk::along_edge(side(&floor), side(&wall), &axis, 0.0, 1.0);
        let geom_brep::WedgeVerdict::InBand(stop) = geom_brep::edge_wedge_over(
            &walk,
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(arm)),
            band,
        ) else {
            panic!("{label}: the pairing stops the walk");
        };
        assert_eq!(stop.rung(), geom_brep::WedgeRung::Pairing, "{label}");
        let text = crate::validate::dihedral_finding(edge, stop)
            .render(geom_brep::recourse::Reading::AtRest);
        assert!(text.starts_with(lead), "{label}: {text}");
        let quoted = offered_tolerance(&text);
        assert!(
            geom_core::test_support::is_told_offer_of(quoted, offered),
            "{label}: offers {quoted:e}, wants {offered:e} told as a bound"
        );
    }
    // The end read's own stop, as the fold raises it, through check 4's
    // finding: a broken rung-to-check mapping reds this.
    let stop = geom_brep::edge_wedge::zero_end_stop(band);
    let finding = crate::validate::dihedral_finding(edge, stop);
    assert!(
        matches!(
            finding,
            ValidationError::SliverDihedral {
                check: crate::validate::WedgeCheck::MaterialSide,
                ..
            }
        ),
        "{finding:?}"
    );
    assert_eq!(
        finding.render(geom_brep::recourse::Reading::AtRest),
        format!(
            "which side of an edge the material of its two smoothly meeting faces lies on could \
             not be read consistently along it. {}",
            geom_core::KERNEL_OR_FILE_DEFECT_ENDING
        ),
        "the cusp side's contradiction ends as a defect"
    );
}

// ---------------------------------------------------------------------
// Check 7's subject — the per-SOLID volume sign, and what tier 3
// deliberately does NOT read about a solid's shells.
//
// The bodies below are hand-assembled from cubes because that is the
// shape the states have: a second solid beside the first, and several
// shells filed under one solid. Both are states the public verbs
// produce (a boolean leaves multi-solid results; graft-onto fuses two
// disjoint bodies into one solid) and neither is reachable from this
// crate's own doors, which is what the raw arenas are for here
// (module docs).
// ---------------------------------------------------------------------

/// A cube of side `s` at `origin`, into `body` as its own solid —
/// mirrored in x when `inside_out`, which is the orientation flip
/// `review_m2_pr7` pins as invisible to tiers 1 and 2.
pub(crate) fn cube_solid(
    body: &mut Body<f64>,
    origin: (f64, f64, f64),
    s: f64,
    inside_out: bool,
    tol: Tol,
) {
    let (ox, oy, oz) = origin;
    crate::test_support_fixtures::cube_into(
        body,
        move |x, y, z| {
            let x = if inside_out { 1.0 - x } else { x };
            Point3::new(ox + x * s, oy + y * s, oz + z * s)
        },
        tol,
    );
}

/// The solid keys of `body`, in arena order.
pub(crate) fn solids_of(body: &Body<f64>) -> Vec<crate::entity::SolidKey> {
    body.solids().map(|(k, _)| k).collect()
}

/// The axis-aligned extent of `shell`'s stored vertex positions.
/// A read of the geometry rather than of the fixture's literals: a
/// cube placed somewhere else moves this.
fn shell_extent(body: &Body<f64>, shell: crate::entity::ShellKey) -> (Point3<f64>, Point3<f64>) {
    let mut lo = Point3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
    let mut hi = Point3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for &face in &body.get_shell(shell).expect("a live shell").faces {
        let f = body.proven_face(face);
        for (_, l, _) in f.loops() {
            let crate::entity::LoopBoundary::Cycle { first } = l.boundary else {
                panic!("a cube's loops are cycles")
            };
            for he in body.loop_cycle(first).expect("a closed cycle") {
                let v = body.get_half_edge(he).expect("a live half-edge").start;
                let p = *body
                    .get_point(body.get_vertex(v).expect("a live vertex").point)
                    .expect("a live point");
                lo = lo.min(p);
                hi = hi.max(p);
            }
        }
    }
    (lo, hi)
}

/// `inner`'s extent lies strictly inside `outer`'s, componentwise.
fn strictly_within(inner: (Point3<f64>, Point3<f64>), outer: (Point3<f64>, Point3<f64>)) -> bool {
    let axes = Point3::to_array;
    let (ilo, ihi) = (axes(inner.0), axes(inner.1));
    let (olo, ohi) = (axes(outer.0), axes(outer.1));
    (0..3).all(|i| ilo[i] > olo[i] && ihi[i] < ohi[i])
}

/// **An inside-out part beside a larger ordinary one certifies when
/// only the body TOTAL is pinned.**
///
/// The body's total signed volume is `1 - 0.125 = +0.875`, so a check
/// reading the sum sees nothing; the small solid is inside-out and its
/// own volume is `-0.125`. Red without the per-solid subject: the
/// runtime value that makes the assertion false is `errs` coming back
/// empty, which is what a body-total read produces here.
#[test]
fn an_inside_out_part_beside_an_ordinary_one_refuses_by_name() {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    cube_solid(&mut body, (0.0, 0.0, 0.0), 1.0, false, tol);
    cube_solid(&mut body, (5.0, 0.0, 0.0), 0.5, true, tol);
    let [ordinary, reverted] = solids_of(&body)[..] else {
        panic!("two cubes are two solids");
    };
    // Raw door: the measured body is an inside-out body, which tier 3 refuses (NegativeVolume).
    let total = crate::test_support::measure_unvalidated(
        &body,
        tol,
        crate::test_support::pinned_resolution(tol),
    )
    .expect("both cubes measure");
    assert!(
        total.enclosure.volume > 0.0,
        "the fixture's point is a POSITIVE total: {}",
        total.enclosure.volume
    );
    let errs = validate_geometric(&body, tol).unwrap_err();
    assert_eq!(
        errs,
        vec![ValidationError::NegativeVolume { solid: reverted }],
        "check 7 names the inside-out solid and says nothing about the other \
         one, which {ordinary:?} is not in"
    );
}

/// **The false-refusal direction, on the same shape**: two ordinary
/// solids in one body certify. A per-solid check that read a
/// neighbour's faces, or that refused a body for holding two solids at
/// all, reds here.
#[test]
fn two_ordinary_solids_in_one_body_certify() {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    cube_solid(&mut body, (0.0, 0.0, 0.0), 1.0, false, tol);
    cube_solid(&mut body, (5.0, 0.0, 0.0), 0.5, false, tol);
    assert_eq!(solids_of(&body).len(), 2, "two cubes are two solids");
    assert_eq!(validate_geometric(&body, tol), Ok(()));
}

/// **The number a multi-solid body's certificate door continues to is
/// the whole-body measurement, bit for bit.**
///
/// Check 7's subject is a SOLID, so the tier-3′ door's certificate is
/// the per-solid walks assembled into face-arena order, and the number
/// a caller asks of it is that assembly continued to the reporting
/// target. The continuation carries exactly one promise — that it is
/// the number [`crate::mass_properties`] would give — and this row is
/// what reds if the two ever diverge. (That no further arena-wide read
/// is taken is a COUNT, and it lives where a quadrature body can be
/// built: `sweep`'s `tcost_k3_certificate`.)
#[test]
fn a_multi_solid_certificate_is_the_whole_body_measurement() {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    cube_solid(&mut body, (0.0, 0.0, 0.0), 1.0, false, tol);
    cube_solid(&mut body, (5.0, 0.0, 0.0), 0.5, false, tol);
    assert_eq!(solids_of(&body).len(), 2, "two cubes are two solids");
    let certified =
        crate::validate_pseudomanifold_certificate(&body, &crate::ContactRecords::default(), tol)
            .expect("two ordinary cubes certify")
            .measure(crate::test_support::pinned_resolution(tol))
            .expect("two ordinary cubes measure")
            .met()
            .expect("the pinned resolution is met");
    let measured = crate::mass_properties(
        &crate::test_support::finished("the measured body", body.clone(), tol),
        tol,
        crate::test_support::pinned_resolution(tol),
    )
    .expect("the cubes measure");
    assert_eq!(
        (
            certified.volume.to_bits(),
            certified.surface_area.to_bits(),
            certified.volume_pad.to_bits(),
            certified.area_pad.to_bits()
        ),
        (
            measured.enclosure.volume.to_bits(),
            measured.enclosure.surface_area.to_bits(),
            measured.enclosure.volume_pad.to_bits(),
            measured.enclosure.area_pad.to_bits()
        ),
        "the door's certificate, continued, is the measurement door's"
    );
}

/// **A `_structural` certificate is continued at a scalar that may not
/// certify, to the closed form's own number.**
///
/// `SignCertificate`'s continuation is generic over `Decide`, so the
/// certificate the no-lane tier-3′ door hands back at a
/// [`geom_core::Dual64`] can be asked for its number: it carries no lane,
/// every face is closed-form and finished at round 0, and the
/// continuation is the fold of what it holds. That fold must BE
/// [`crate::mass_properties_structural`] on the same body — value and
/// derivative, compared through `Debug` (which renders every `f64`
/// round-trip exactly) — over two solids, so the assembly re-orders
/// real parts.
#[test]
fn a_structural_certificate_continues_at_a_dual_to_the_closed_form() {
    use geom_core::Dual64;
    use geom_core::Real as _;
    let tol = Tol::witness();
    let mut body = Body::<Dual64>::new();
    for (ox, s) in [(0.0, 1.0), (5.0, 0.5)] {
        crate::test_support_fixtures::cube_into(
            &mut body,
            move |x, y, z| {
                Point3::new(
                    Dual64::from_f64(ox + x * s),
                    Dual64::from_f64(y * s),
                    Dual64::from_f64(z * s),
                )
            },
            tol,
        );
    }
    assert_eq!(body.solids().count(), 2, "two boxes are two solids");
    let continued = crate::validate_pseudomanifold_certificate_structural(
        &body,
        &crate::ContactRecords::default(),
        tol,
    )
    .expect("two closed-form boxes pass the no-lane tier-3′ door at a dual")
    .measure(crate::test_support::pinned_resolution(tol))
    .expect("a closed-form certificate's continuation cannot refuse")
    .met()
    .expect("the pinned resolution is met");
    let measured = crate::mass_properties_structural(
        &crate::test_support::finished("the two boxes", body.clone(), tol),
        tol,
    )
    .expect("the closed form measures two boxes");
    assert_eq!(
        format!("{continued:?}"),
        format!("{measured:?}"),
        "the continued no-lane certificate is the closed form's own measurement"
    );
}

/// **A solid holding SEVERAL outer boundaries refuses: a solid is one
/// piece of material** (`docs/DESIGN.md`, "A solid is one piece of
/// material"; check 10's count).
///
/// One solid, three shells: the outer cube, a cavity wall inside it,
/// and an island inside that cavity. Two of those shells enclose
/// definitely-positive volume, so the island is a second piece, and its
/// own solid. The winding alone would admit the shape (`+1 - 1 + 1 = 1`
/// inside the island), which is why the count is its own refusal.
#[test]
fn a_solid_holding_several_outer_shells_refuses() {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    cube_solid(&mut body, (0.0, 0.0, 0.0), 1.0, false, tol);
    cube_solid(&mut body, (0.2, 0.2, 0.2), 0.5, true, tol);
    cube_solid(&mut body, (0.3, 0.3, 0.3), 0.2, false, tol);
    let [keeper, cavity, island] = solids_of(&body)[..] else {
        panic!("three cubes are three solids");
    };
    let shell_of = |body: &Body<f64>, solid| {
        let shells = body.shells_of_solid(solid).expect("a live solid");
        assert_eq!(shells.len(), 1, "a cube arrives as one shell");
        shells[0]
    };
    let (wall, void, isle) = (
        shell_of(&body, keeper),
        shell_of(&body, cavity),
        shell_of(&body, island),
    );
    refile_shells(&mut body, cavity, keeper);
    refile_shells(&mut body, island, keeper);
    assert_eq!(
        body.shells_of_solid(keeper).expect("the one solid").len(),
        3,
        "one solid, three shells"
    );

    // The premise, read off the body rather than off the fixture's
    // literals: TWO of the three shells classify `Outer`, and the
    // island is nested in the cavity that is nested in the wall. Move
    // the island cube beside the others and both reads move with it,
    // which is what stops this row from passing while no longer being
    // about several outer boundaries.
    // Raw door: the measured body is a solid filed with two outer shells, which tier 3 refuses (SolidOuterShells).
    let roles: std::collections::BTreeMap<_, _> =
        crate::test_support::classify_unvalidated(&body, tol)
            .expect("the cubes classify")
            .into_iter()
            .map(|c| (c.shell, c.role))
            .collect();
    assert_eq!(
        (roles[&wall], roles[&void], roles[&isle]),
        (
            crate::ShellRole::Outer,
            crate::ShellRole::Void,
            crate::ShellRole::Outer
        ),
        "two outer boundaries and one cavity, filed under one solid: {roles:?}"
    );
    let (wall_box, void_box, isle_box) = (
        shell_extent(&body, wall),
        shell_extent(&body, void),
        shell_extent(&body, isle),
    );
    assert!(
        strictly_within(isle_box, void_box) && strictly_within(void_box, wall_box),
        "the island sits inside the cavity inside the wall: \
         {isle_box:?} in {void_box:?} in {wall_box:?}"
    );

    // Raw door: the measured body is a solid filed with two outer shells, which tier 3 refuses (SolidOuterShells).
    assert!(
        crate::test_support::measure_unvalidated(
            &body,
            tol,
            crate::test_support::pinned_resolution(tol)
        )
        .expect("the cubes measure")
        .met()
        .expect("the pinned resolution is met")
        .volume
            > 0.0,
        "check 7's subject is this solid, and its volume is positive"
    );
    assert_eq!(
        validate_geometric(&body, tol),
        Err(vec![ValidationError::SolidOuterShells {
            solid: keeper,
            outer: 2
        }])
    );
}

/// **Check 7 sums a solid's whole boundary, cavity included**: a solid
/// with one outer shell and one void certifies. A per-solid walk that
/// read only one of a solid's shells would red here — the outer cube
/// alone measures `+1`, the cavity wall alone `-0.125`, and only their
/// sum is the solid's `+0.875`.
#[test]
fn a_solid_with_a_genuine_cavity_certifies() {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    cube_solid(&mut body, (0.0, 0.0, 0.0), 1.0, false, tol);
    cube_solid(&mut body, (0.2, 0.2, 0.2), 0.5, true, tol);
    let [keeper, cavity] = solids_of(&body)[..] else {
        panic!("two cubes are two solids");
    };
    refile_shells(&mut body, cavity, keeper);
    assert_eq!(
        body.shells_of_solid(keeper).expect("the one solid").len(),
        2,
        "one solid, two shells"
    );
    assert_eq!(validate_geometric(&body, tol), Ok(()));
}

/// **The carve drops only records no kept record names.** Carving the
/// cavity off a two-shell solid keeps the outer wall; where a kept
/// half-edge or lone-vertex loop names a cavity vertex, or a kept edge
/// a cavity half-edge, the carve refuses rather than leave the link dangling.
#[test]
fn the_carve_refuses_to_drop_a_record_a_kept_one_names() {
    use crate::carve::{CarveError, carve};
    use crate::entity::LoopBoundary;
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    cube_solid(&mut body, (0.0, 0.0, 0.0), 1.0, false, tol);
    cube_solid(&mut body, (0.2, 0.2, 0.2), 0.5, true, tol);
    let [keeper, cavity] = solids_of(&body)[..] else {
        panic!("two cubes are two solids");
    };
    refile_shells(&mut body, cavity, keeper);
    let shells = body.shells_of_solid(keeper).unwrap().to_vec();
    let carved = carve(&body, keeper, &shells[..1]).expect("the cavity carves off");
    assert_eq!(
        carved.shells_of_solid(keeper).unwrap().len(),
        1,
        "one shell kept"
    );
    // A member of each shell's first face's outer loop.
    let member = |shell| {
        let face = body.get_shell(shell).unwrap().faces[0];
        let outer = body.get_face(face).unwrap().outer;
        let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            panic!("a cube face's outer loop is a cycle");
        };
        first
    };
    let (kept, dropped) = (member(shells[0]), member(shells[1]));
    let mut shared_vertex = body.clone();
    shared_vertex.half_edges[kept].start = body.get_half_edge(dropped).unwrap().start;
    assert!(
        matches!(
            carve(&shared_vertex, keeper, &shells[..1]),
            Err(CarveError::KeptStartsAtDropped { .. })
        ),
        "a kept half-edge starting at a dropped vertex"
    );
    let mut shared_edge = body.clone();
    let edge = body.get_half_edge(kept).unwrap().edge;
    let e = &mut shared_edge.edges[edge];
    if e.he_plus == kept {
        e.he_minus = dropped;
    } else {
        e.he_plus = dropped;
    }
    assert!(
        matches!(
            carve(&shared_edge, keeper, &shells[..1]),
            Err(CarveError::KeptSharesEdge { .. })
        ),
        "a kept edge naming a dropped half-edge"
    );
    let mut shared_lone = body.clone();
    let lone = body.get_half_edge(kept).unwrap().parent_loop;
    shared_lone.loops[lone].boundary = LoopBoundary::Empty {
        vertex: body.get_half_edge(dropped).unwrap().start,
    };
    assert!(
        matches!(
            carve(&shared_lone, keeper, &shells[..1]),
            Err(CarveError::KeptLoopHoldsDropped { .. })
        ),
        "a kept lone-vertex loop holding a dropped vertex"
    );
}

/// **Check 10's per-shell contribution, both arms.** The point-in-solid
/// walk over ONE shell's faces answers whether a point is in the
/// material that shell alone bounds. For the outer wall that is its
/// inside; for the cavity wall, whose faces point into the cavity, it is
/// the cavity's COMPLEMENT — so a point in the cavity reads `Out` and a
/// point anywhere else reads `In`, the far one included (where the walk
/// may cross nothing and read the selection's negative volume at
/// infinity). Check 10's `[In] - [Void]` is exactly this: `-1` in the
/// cavity, `0` outside it. A walk that read a void selection as its
/// ENCLOSED region would flip both void rows below.
#[test]
fn a_shell_selection_reads_the_material_that_shell_alone_bounds() {
    use crate::solid_contain::SolidContainment::{In, Out};
    use crate::solid_contain::{SolidFaces, point_in_solid_faces};
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    cube_solid(&mut body, (0.0, 0.0, 0.0), 1.0, false, tol);
    cube_solid(&mut body, (0.2, 0.2, 0.2), 0.5, true, tol);
    let [keeper, cavity] = solids_of(&body)[..] else {
        panic!("two cubes are two solids");
    };
    let (wall, void) = (
        body.shells_of_solid(keeper).expect("live")[0],
        body.shells_of_solid(cavity).expect("live")[0],
    );
    refile_shells(&mut body, cavity, keeper);
    let roles: std::collections::BTreeMap<_, _> = crate::classify_shells(
        &crate::test_support::finished("the measured body", body.clone(), tol),
        tol,
    )
    .expect("the cubes classify")
    .into_iter()
    .map(|c| (c.shell, c.role))
    .collect();
    assert_eq!(
        (roles[&wall], roles[&void]),
        (crate::ShellRole::Outer, crate::ShellRole::Void)
    );
    let band = geom_core::Band::linear(tol).expect("a band");
    let probe = |shell, p: Point3<f64>| {
        let sel = SolidFaces::of_shell(&body, shell);
        point_in_solid_faces(&sel, p, band, tol).expect("the walk answers")
    };
    let in_cavity = Point3::new(0.43, 0.41, 0.47);
    let in_wall = Point3::new(0.1, 0.13, 0.11);
    let beside = Point3::new(2.0, 0.37, 0.41);
    let far = Point3::new(100.0, 90.0, 80.0);
    assert_eq!(
        [
            probe(wall, in_cavity),
            probe(wall, in_wall),
            probe(wall, beside),
            probe(wall, far)
        ],
        [In, In, Out, Out],
        "the outer wall's material is its inside"
    );
    assert_eq!(
        [
            probe(void, in_cavity),
            probe(void, in_wall),
            probe(void, beside),
            probe(void, far)
        ],
        [Out, In, In, In],
        "the cavity wall's material is everything outside the cavity"
    );
    // The far point's answer is the AT-INFINITY arm's: the schedule's
    // first ray (+x) from it crosses nothing, so the walk reads the
    // selection's side at infinity off a ray aimed at one of its faces
    // from beyond it — its closest crossing exits the cavity wall's
    // material, hence `In` — and never off its volume. Pinned by the door
    // watch: the side reader answered, on one of the cavity's six faces
    // (its first attempts; its volume is the last), inside the point's
    // first scheduled ray, so a far point that a ray happened to reach
    // through a face could not pass for it. The verdict log holds the
    // point's side and nothing of either reader's rays.
    let watch = geom_core::k_stats::door_watch::watch();
    let bracket = geom_core::k_stats::Bracket::open();
    assert_eq!(probe(void, far), In);
    let log = bracket.finish();
    let answered = watch.finish();
    let read: Vec<_> = log.verdicts.iter().map(|v| v.predicate).collect();
    let at = |name| {
        answered
            .iter()
            .filter(|a| a.name == name)
            .map(|a| a.at)
            .collect::<Vec<_>>()
    };
    assert!(
        matches!(at(crate::side_reader::SideAtInfinityRead::Side.erased())[..], [aim] if aim < 6)
            && at(SolidPointRead::Read.erased()) == [0],
        "the far probe must be answered at infinity by an aimed ray, got {answered:?}"
    );
    assert_eq!(
        read.iter()
            .filter(|&&p| p != SolidPointRead::OnPlane.erased())
            .collect::<Vec<_>>(),
        [&SolidPointRead::Read.erased()],
        "the log holds the point's side and nothing of a ray"
    );
    assert_eq!(validate_geometric(&body, tol), Ok(()));
}

/// **Check 10 skips a witness where two shells TOUCH, and reads the
/// next one.** A small cavity hangs from the ceiling of a larger one in
/// a cube, all under one solid, so the space inside the small cavity
/// winds `-1` — and its top lies ON the larger cavity's ceiling. The
/// first vertex the check reads is on that face (asserted below, from
/// the body), where the walk answers `OnBoundary`; a check that stopped
/// there would be silent. The small cavity's lower vertices touch
/// nothing, and one of them refuses the body.
#[test]
fn check_10_reads_past_a_witness_where_two_shells_touch() {
    use crate::solid_contain::SolidContainment;
    use crate::solid_contain::{SolidFaces, point_in_solid_faces};
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    cube_solid(&mut body, (0.0, 0.0, 0.0), 3.0, false, tol);
    cube_solid(&mut body, (0.5, 0.5, 0.5), 2.0, true, tol);
    cube_solid(&mut body, (1.0, 1.0, 2.0), 0.5, true, tol);
    let [keeper, big, small] = solids_of(&body)[..] else {
        panic!("three cubes are three solids");
    };
    let big_void = body.shells_of_solid(big).expect("live")[0];
    let small_void = body.shells_of_solid(small).expect("live")[0];
    refile_shells(&mut body, big, keeper);
    refile_shells(&mut body, small, keeper);

    let band = geom_core::Band::linear(tol).expect("a band");
    let sel = SolidFaces::of_shell(&body, big_void);
    let first = body
        .faces()
        .find(|(_, f)| f.shell == small_void)
        .and_then(|(_, f)| match body.get_loop(f.outer)?.boundary {
            crate::entity::LoopBoundary::Cycle { first } => body.half_edge_start_point(first),
            crate::entity::LoopBoundary::Empty { .. } => None,
        })
        .expect("the cube has vertices");
    assert_eq!(
        point_in_solid_faces(&sel, first, band, tol).expect("the walk answers"),
        SolidContainment::OnBoundary,
        "the premise: the first witness {first:?} touches the larger cavity"
    );
    assert_eq!(
        validate_geometric(&body, tol),
        Err(vec![ValidationError::ShellWinding {
            solid: keeper,
            shell: small_void,
            winding: 0,
            bounded: -1,
        }])
    );
}

/// A `w × w × t` slab at `x0` whose six carrier planes are re-anchored
/// about `far` metres along themselves (and `0.37·far` across): the
/// same planes, and so the same body, but each face's closed form sums
/// its vector area about an origin that far from the face.
pub(crate) fn far_anchored_slab<T: geom_core::Decide + crate::props::AtRestPolicy>(
    x0: f64,
    w: f64,
    t: f64,
    far: f64,
    tol: Tol,
) -> Body<T> {
    let mut body = crate::test_support::brick::<T>((x0, x0 + w), (0.0, w), (0.0, t), tol);
    let surfaces: Vec<_> = body.faces().map(|(_, f)| f.surface).collect();
    for key in surfaces {
        let surface = body.surface_mut(key).unwrap();
        let Surface::Plane {
            frame: carrier_frame,
        } = surface.clone()
        else {
            panic!("a brick's faces are planes");
        };
        let (origin, normal, u_ref) = (
            carrier_frame.origin(),
            carrier_frame.axis(),
            carrier_frame.u_ref(),
        );
        let along = (u_ref + normal.cross(u_ref) * T::from_f64(0.37)) * T::from_f64(far);
        *surface = Surface::Plane {
            frame: geom::Frame::new(origin + along, normal, u_ref),
        };
    }
    body
}

/// `body`'s one shell's role off the sign of its volume, the role
/// reader's fallback where no face offers an aim, through the certified
/// lane.
fn volume_role_of(body: &Body<f64>, tol: Tol) -> crate::ShellRole {
    let band = geom_core::Band::linear(tol).expect("a band");
    let (shell, _) = body.shells.iter().next().expect("one shell");
    let lane = Some(crate::props::QuadLane::certified());
    crate::props::shell_volume_role(body, shell, band, tol, lane)
        .expect("the volume's sign decides a role")
}

/// Whether a slab anchored `far` away stores its planes' origins past
/// the box the door asks a carrier's stored extent against
/// (`geom_core::tolerance::stored_extent_bound`; at the least ε the
/// session box, past the 5 km these rows anchor at): if so, `body` is
/// pinned to its refusal there, at its planes' stored origins and nothing
/// else, and the row's reading is not reached at that anchor. The refusal
/// is right: these planes are put that far out by hand, and a carrier
/// stays where it was put (the geom-core README, "Where a carrier is
/// held").
fn far_anchor_past_reach(far: f64, body: &Body<f64>, tol: Tol, what: &str) -> bool {
    let bound = geom_core::tolerance::stored_extent_bound(tol.eps(), tol.k());
    if far <= bound {
        return false;
    }
    let got = validate_geometric(body, tol);
    assert!(
        matches!(&got, Err(found) if !found.is_empty() && found.iter().all(|e| matches!(
            e,
            ValidationError::PastRoundingReach { past, .. }
                if past.what == geom_brep::session_box::Kept::Extent(geom::StoredPoint::PlaneOrigin)
        ))),
        "{what}, anchored {far} m away: past the scaled box {bound:e}, refused at its planes' \
         origins alone: {got:?}"
    );
    true
}

/// **The gate asks a face its own carrier, whatever its edges read**: a
/// 10 m slab at the origin whose six planes are stored half again past the
/// scaled box, along themselves, and whose edges' lines are stored at their
/// own ends. It is refused naming each of the six faces, by its plane's
/// origin, and no edge; anchored at half the box instead, it is valid.
/// *Breaks if* the gate asks only the edges' carriers, at every ε.
#[test]
fn a_face_alone_past_the_scaled_box_is_refused_by_the_gate() {
    let tol = Tol::witness();
    let bound = geom_core::tolerance::stored_extent_bound(tol.eps(), tol.k());
    let slab = |far| far_anchored_slab::<f64>(0.0, 10.0, 10.0, far, tol);
    let found = validate_geometric(&slab(1.5 * bound), tol).expect_err("its planes are past");
    assert!(
        found.len() == 6
            && found.iter().all(|e| matches!(
                e,
                ValidationError::PastRoundingReach { edge: None, past, .. }
                    if past.what == geom_brep::session_box::Kept::Extent(geom::StoredPoint::PlaneOrigin)
            )),
        "six faces, by their planes' origins: {found:?}"
    );
    validate_geometric(&slab(0.5 * bound), tol).unwrap_or_else(|e| panic!("within it: {e:?}"));
}

/// **A sign is read off the exact volume, not off a record's anchor.**
/// The slab of 1 mm × 1 mm × 100 nm whose records are anchored 5 km
/// away: each face is read at the face (`[tolerance.epsilon]`), so the
/// walk's `f64` sum reads it at its exact `1e-3 · 1e-3 · 1e-7 = +1e-13`,
/// where a sum about the records' origins once read it negative. The
/// volume's role read, where the role reader falls back to it, reads the
/// interval re-derivation, and gives the exact answer both ways; check 7
/// and the shell classification agree. (ε ≤ 1e-9: wider, the slab is
/// thinner than the band.)
#[test]
fn a_sign_is_read_off_the_exact_volume_not_its_rounding() {
    use crate::ShellRole::{Outer, Void};
    let tol = Tol::witness();
    if tol.eps() > 1e-9 {
        test_utils::vacuity::stood_down(
            "eps above 1e-9",
            "the slab's 100 nm walls are below a band this wide, so it is not a body here",
        );
        return;
    }
    let upright = far_anchored_slab::<f64>(0.0, 1e-3, 1e-7, 5e3, tol);
    if far_anchor_past_reach(5e3, &upright, tol, "the measured slab") {
        return;
    }
    let exact = 1e-3 * 1e-3 * 1e-7;
    let read = crate::mass_properties(
        &crate::test_support::finished("the measured body", upright.clone(), tol),
        tol,
        crate::test_support::pinned_resolution(tol),
    )
    .expect("the slab measures");
    assert!(
        (read.enclosure.volume - exact).abs() <= 1e-3 * exact,
        "the walk reads the slab at its exact volume {exact:e}: {read:?}"
    );
    assert_eq!(
        validate_geometric(&upright, tol),
        Ok(()),
        "upright: check 7"
    );
    assert_eq!(
        volume_role_of(&upright, tol),
        Outer,
        "upright: the volume's role"
    );
    let inverted = upright.revert().unwrap();
    let solid = inverted.solids().next().expect("one solid").0;
    assert_eq!(
        validate_geometric(&inverted, tol),
        Err(vec![ValidationError::NegativeVolume { solid }]),
        "inside-out: check 7"
    );
    assert_eq!(
        volume_role_of(&inverted, tol),
        Void,
        "inside-out: the volume's role"
    );
    // A solid's only shell is outer by arity, however it is wound: its
    // orientation is check 7's.
    let classes = [
        crate::classify_shells(
            &crate::test_support::finished("the upright slab", upright.clone(), tol),
            tol,
        ),
        // Raw door: the inside-out twin, which tier 3 refuses (NegativeVolume), as check 7 above asserts.
        crate::test_support::classify_unvalidated(&inverted, tol),
    ];
    for classified in classes {
        assert_eq!(
            classified.expect("the shell classifies")[0].role,
            Outer,
            "the classification reads a lone shell by arity"
        );
    }
    // Point containment's side at infinity reads the same sign: inside
    // and beside the slab, both ways round.
    use crate::solid_contain::SolidContainment::{In, Out};
    let band = geom_core::Band::linear(tol).expect("a band");
    let (inside, beside) = (Point3::new(5e-4, 5e-4, 5e-8), Point3::new(5e-3, 5e-4, 5e-8));
    for (body, name, want) in [
        (&upright, "upright", [In, Out]),
        (&inverted, "inside out", [Out, In]),
    ] {
        let got = [inside, beside].map(|p| {
            crate::solid_contain::point_in_solid(body, p, band, tol).expect("containment answers")
        });
        assert_eq!(got, want, "{name}: inside and beside the slab");
    }
}

/// **The census's void screen reads a shell's role as the rest of the
/// crate does.** The far-anchored slab of the row above: a volume read
/// once called the upright slab a `Void`, its sum taken about the
/// records' far origins, and a cross-solid gate dropped it as one. Each
/// face is read at the face now, and a read measured in closed form
/// certifies the slab's own sign, `Outer` (asserted), and the
/// gate reads what the shell classification reads, both ways round: a
/// lone shell is outer by arity.
#[test]
fn the_census_gate_reads_a_shell_role_as_the_classification_does() {
    use crate::ShellRole::Outer;
    let tol = Tol::witness();
    if tol.eps() > 1e-9 {
        test_utils::vacuity::stood_down(
            "eps above 1e-9",
            "the slab's 100 nm walls are below a band this wide, so it is not a body here",
        );
        return;
    }
    let band = geom_core::Band::linear(tol).expect("a band");
    let upright = far_anchored_slab::<f64>(0.0, 1e-3, 1e-7, 5e3, tol);
    if far_anchor_past_reach(5e3, &upright, tol, "the upright slab") {
        return;
    }
    let shell = upright.shells.iter().next().expect("one shell").0;
    assert_eq!(
        crate::props::shell_volume_role(&upright, shell, band, tol, None),
        Ok(Outer),
        "measured in closed form, the upright slab is outer"
    );
    let inverted = upright.revert().unwrap();
    for (body, want, finishes) in [(&upright, Outer, true), (&inverted, Outer, false)] {
        let classified = if finishes {
            crate::classify_shells(
                &crate::test_support::finished("the upright slab", body.clone(), tol),
                tol,
            )
        } else {
            // Raw door: the inside-out twin, which tier 3 refuses (NegativeVolume).
            crate::test_support::classify_unvalidated(body, tol)
        }
        .expect("the shell classifies")[0]
            .role;
        let gate = crate::census::gate_role(body, shell, band, tol);
        assert_eq!(
            (gate, classified),
            (Some(want), want),
            "the gate and the classification"
        );
    }
}

/// **An inside-out body just past the band is refused**, at every ε. A
/// far-anchored 1 mm² slab whose thickness `t = 4·K·ε` puts its mean
/// thickness `V/A ≈ t/2` at twice the band's escalation threshold:
/// check 7 must refuse it, and an enclosure loose enough to straddle
/// zero there (as one summed about the far carrier origins is, its
/// width some 25× the walk's own rounding) lets it through.
#[test]
fn an_inside_out_slab_just_past_the_band_is_refused() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).expect("a band");
    let t = 4.0 * band.escalate();
    for far in [0.0, 1e3, 5e3] {
        let inverted = far_anchored_slab::<f64>(0.0, 1e-3, t, far, tol)
            .revert()
            .unwrap();
        if far_anchor_past_reach(far, &inverted, tol, "the inside-out slab") {
            continue;
        }
        let solid = inverted.solids().next().expect("one solid").0;
        assert_eq!(
            validate_geometric(&inverted, tol),
            Err(vec![ValidationError::NegativeVolume { solid }]),
            "a {t:e} m slab anchored {far} m away, inside out"
        );
    }
}

/// **A half-disc of radius `r` and height `h` with its axis corner at
/// `(cx, cy, z0)`**: a two-sided prism whose cross-section is the half of
/// the circle on `+y` and its chord, so one wall is a cylinder and the
/// walk is not all-planar. Its exact volume is `π r² h / 2`.
///
/// `far` stores the same geometry with every carrier anchored at a far
/// point of itself (the planes at their feet on the world's axes, the
/// cylinder at `z = 0` on its axis), as a construction that places
/// its carriers' origins away from the body does.
pub(crate) fn half_disc(
    r: f64,
    h: f64,
    (cx, cy, z0): (f64, f64, f64),
    far: bool,
    tol: Tol,
) -> Body<f64> {
    let k = if far { 0.0 } else { 1.0 };
    let mut p = crate::fixtures::raw_prism(2, tol);
    let xy = [(cx + r, cy), (cx - r, cy)];
    for (i, (x, y)) in xy.into_iter().enumerate() {
        for (v, z) in [(p.t[i], z0 + h), (p.u[i], z0)] {
            let point = p.body.get_vertex(v).unwrap().point;
            *p.body.points.get_mut(point).unwrap() = Point3::new(x, y, z);
        }
    }
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(cx, cy, k * z0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    };
    let chord = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(k * cx, cy, k * z0),
            -Vec3::unit_y(),
            Vec3::unit_x(),
        ),
    };
    let top = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(k * cx, k * cy, z0 + h),
            Vec3::unit_z(),
            Vec3::unit_x(),
        ),
    };
    let bottom = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(k * cx, k * cy, z0),
            -Vec3::unit_z(),
            Vec3::unit_x(),
        ),
    };
    for (face, surface) in [
        (p.face_top, top),
        (p.face_bottom, bottom),
        (p.face_side[0], wall),
        (p.face_side[1], chord),
    ] {
        p.body
            .set_face_surface(
                face,
                FaceSurface::New {
                    surface,
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
    }
    let arc = |body: &Body<f64>, edge| {
        let he = body.get_edge(edge).unwrap().he_plus;
        let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let p0 = at(body.get_half_edge(he).unwrap().start);
        let center = Point3::new(cx, cy, p0.z);
        let u_ref = (p0 - center) / r;
        geom::Curve3::circle(
            center,
            u_ref.cross(Vec3::unit_y()),
            geom_core::Size::fixture(r),
            u_ref,
        )
    };
    let segment = |body: &Body<f64>, edge| {
        let (v0, v1) = body.edge_vertices(edge).unwrap();
        let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let (p0, p1) = (at(v0), at(v1));
        geom::Curve3::line(p0, geom::stated_direction((p1 - p0) / p0.distance(p1)))
    };
    for e in [p.et[0], p.eb[0], p.et[1], p.eb[1], p.ev[0], p.ev[1]] {
        let is_arc = e == p.et[0] || e == p.eb[0];
        let carrier = if is_arc {
            arc(&p.body, e)
        } else {
            segment(&p.body, e)
        };
        let (v0, v1) = p.body.edge_vertices(e).unwrap();
        let at = |v| {
            *p.body
                .get_point(p.body.get_vertex(v).unwrap().point)
                .unwrap()
        };
        let (p0, p1) = (at(v0), at(v1));
        let t1 = if is_arc {
            std::f64::consts::PI
        } else {
            p0.distance(p1)
        };
        let (s1, s2) = adjacent_surfaces(&p.body, e);
        let witness = carrier.eval(0.5 * t1);
        let spec = EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(s1, s2),
                selector: geom_brep::CurveSelector::Witness(witness),
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: 0.0,
            param_end: t1,
        };
        p.body.set_edge_curve(e, spec, tol).unwrap();
    }
    crate::pcurves::mint_pcurves(&mut p.body, tol).unwrap();
    p.body
}

/// **Reviewer probes (CONTACTHOLD census review): a line edge crossing
/// or touching a coplanar conic rim never validates clean.** The
/// census's edge passes never read a line × conic event
/// (`census-edge-pass-reads-no-line-conic-crossing`, closed on the
/// measurement that every verdict on such a configuration refuses).
/// These rows are that measurement as a guard: each goes red the day
/// one of these seats validates clean, which is the day the missing
/// event costs soundness rather than vocabulary. The half-disc post is
/// `half_disc(0.25, 0.5, (0.3, 0.2, 0.0))`: its cap is the half of the
/// circle `|(x, y) - (0.3, 0.2)| = 0.25` on `+y`, at `z = 0.5`, so its
/// rim's apex is `(0.3, 0.45, 0.5)`.
mod line_conic_review {
    use super::*;
    use crate::Cell;
    use crate::FaceKey;
    use crate::test_support_fixtures::{
        FaceGeometry, describe_as_intersections, prism_ops, prism_z,
    };
    use crate::{Contact, ContactRecords};

    const APEX: (f64, f64, f64) = (0.3, 0.45, 0.5);

    fn post() -> (Body<f64>, FaceKey) {
        let body = half_disc(0.25, 0.5, (0.3, 0.2, 0.0), false, Tol::witness());
        let cap = body
            .faces
            .iter()
            .find(|(_, f)| {
                matches!(
                    body.get_surface(f.surface).ok(),
                    Some(Surface::Plane { frame, .. })
                        if frame.axis().z == 1.0 && frame.origin().z == 0.5
                )
            })
            .map(|(k, _)| k)
            .expect("the cap");
        (body, cap)
    }

    /// The post beside a box `[x] × [y] × [z]`, with the cap and the
    /// box's underside.
    fn post_and_box(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> (Body<f64>, FaceKey, FaceKey) {
        let (mut body, cap) = post();
        let shelf: crate::test_support_fixtures::Prism<f64> = prism_z(
            &[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)],
            z.0,
            z.1,
            Tol::witness(),
        );
        let keys = crate::graft_disjoint_all_keyed(&mut body, &shelf.body).expect("a graft");
        let under = keys.face(shelf.bottom_face).expect("the underside");
        (body, cap, under)
    }

    fn patch(a: FaceKey, b: FaceKey) -> ContactRecords {
        [crate::Cited::new(
            Contact::of(Cell::Face(a), Cell::Face(b)).unwrap(),
            crate::Cites::decided(0),
        )]
        .into_iter()
        .collect()
    }

    fn validate(body: &Body<f64>, records: &ContactRecords) -> Vec<ValidationError> {
        crate::validate::validate_pseudomanifold(body, records, Tol::witness())
            .expect_err("a line × conic seat never validates clean")
    }

    /// The row's own seat: the shelf's `y = 0.30` underside edge crosses
    /// the cap's rim twice, coplanar. Bare, the seat is a hard finding;
    /// with the (cap, underside) patch, the round wall is, against the side
    /// of the shelf that its rim crosses.
    #[test]
    fn a_shelf_edge_crossing_the_rim_in_plane_never_validates_clean() {
        let (body, cap, under) = post_and_box((0.0, 0.9), (0.0, 0.30), (0.5, 0.54));
        let bare = validate(&body, &ContactRecords::default());
        assert!(
            bare.iter().any(|e| matches!(
                e,
                ValidationError::UnrecordedContact {
                    contact: crate::CensusContact::ConformalPatch { finding },
                    ..
                } if [finding.pair.a, finding.pair.b].contains(&cap)
                    && [finding.pair.a, finding.pair.b].contains(&under)
            )),
            "the shelf rests on the cap: {bare:?}"
        );
        // The record answers for the seat, and the round wall stays below the
        // shelf's underside; the shelf's side it meets where its rim crosses.
        let recorded = validate(&body, &patch(cap, under));
        let round = |f| {
            !matches!(
                body.proven_face(f).surface(),
                Ok(geom::Surface::Plane { .. })
            )
        };
        assert!(
            recorded.iter().any(|e| matches!(
                e,
                ValidationError::CensusUndecidable {
                    a: crate::EntityId::Face(a),
                    b: crate::EntityId::Face(b),
                    ..
                } if round(*a) != round(*b) && ![*a, *b].contains(&under)
            )),
            "the wall against the shelf stays hard: {recorded:?}"
        );
    }

    /// The tangent case: the box's `y = 0.45` underside edge touches the
    /// rim at its apex only, coplanar, so no cell lies in the cap and no
    /// pass reads the touch. It refuses all the same (measured: the
    /// backstop's `CurvedWithinReach` on the wall and the cap against the
    /// box's faces; with the patch, Door 2's `NonPlanarTrim` as well).
    #[test]
    fn a_shelf_edge_tangent_to_the_rim_in_plane_never_validates_clean() {
        let (body, cap, under) = post_and_box((0.0, 0.9), (APEX.1, 0.75), (0.5, 0.54));
        for records in [ContactRecords::default(), patch(cap, under)] {
            validate(&body, &records);
        }
    }

    /// The tangent case beside the post rather than on it: a block whose
    /// `y = 0.45` face is tangent to the wall along the ruling through
    /// the apex and whose top is flush with the cap, so its top edge
    /// touches the rim at the apex from outside. Measured: the backstop
    /// refuses the wall and the two arc-bounded planar faces against the
    /// block's faces.
    #[test]
    fn a_flush_block_tangent_to_the_wall_never_validates_clean() {
        let (body, _, _) = post_and_box((0.0, 0.6), (APEX.1, 0.7), (0.0, 0.5));
        validate(&body, &ContactRecords::default());
    }

    /// The transverse case: a wedge whose edge runs along `(0, 1, -1)`
    /// through the apex touches the post there and nowhere else (above
    /// the cap on one side of the apex, outside the wall on the other).
    /// Pass 4 reads the touch as `OnEdge` of the cap and reports nothing,
    /// pass 5 never sees the arc, and the cross-solid backstop refuses;
    /// pass 5′ reads the touch itself, the rim's and the wedge edge's
    /// interiors meeting with no record.
    #[test]
    fn a_wedge_edge_touching_the_rim_transversally_never_validates_clean() {
        let (mut body, cap) = post();
        let s = std::f64::consts::FRAC_1_SQRT_2;
        let (x0, y0, z0) = APEX;
        let mut wedge = Body::<f64>::new();
        // local (a, b, c) → apex + a·x̂ + b·(0, s, s) + c·(0, -s, s):
        // a rotation, so the profile's winding carries over. The wedge's
        // material is on b ≥ 0, its edge the line a = b = 0.
        prism_ops(
            &mut wedge,
            &[(0.0, 0.0), (0.1, 0.1), (-0.1, 0.1)],
            (-0.15, 0.15),
            move |a, b, c| Point3::new(x0 + a, y0 + s * (b - c), z0 + s * (b + c)),
            FaceGeometry::Certified,
            Tol::witness(),
        );
        describe_as_intersections(&mut wedge, Tol::witness());
        crate::graft_disjoint_all_keyed(&mut body, &wedge).expect("a graft");
        let errors = validate(&body, &ContactRecords::default());
        assert!(
            errors.iter().any(|e| matches!(
                e,
                ValidationError::CensusUndecidable { a, b, .. }
                    if *a == crate::EntityId::Face(cap) || *b == crate::EntityId::Face(cap)
            )),
            "the backstop holds the cap against the wedge: {errors:?}"
        );
        let rim_touch = errors
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    ValidationError::UnrecordedContact {
                        contact: crate::CensusContact::EdgeEdgeCross { side: None, .. },
                        ..
                    }
                )
            })
            .count();
        assert_eq!(rim_touch, 1, "pass 5′ reads the touch itself: {errors:?}");
    }
}

/// **A curved walk's sign is read off its exact volume too.** A 1 mm
/// half-disc 1 µm thick, 900 m from the world origin, inside the session
/// box (exact volume
/// `π·(1e-3)²·1e-6/2`): upright it passes check 7 and reads `Outer`,
/// inside out it is refused `NegativeVolume` and reads `Void`, whether
/// its carriers are anchored at the body or far along themselves. Taken
/// about the world origin, the far-anchored disc's enclosure straddles
/// zero, and the inside-out body passed.
#[test]
fn a_far_thin_curved_body_is_read_by_its_exact_volume() {
    let tol = Tol::witness();
    if tol.eps() > 1e-9 {
        test_utils::vacuity::stood_down(
            "eps above 1e-9",
            "the half-disc's 1 µm walls are below a band this wide",
        );
        return;
    }
    for far in [false, true] {
        if far && tol.eps() < 1e-9 {
            test_utils::vacuity::stood_down(
                "a far-anchored half-disc below ε 1e-9",
                "its edge curves do not certify on carriers anchored kilometres away",
            );
            continue;
        }
        far_thin_half_disc_reads(far, tol);
    }
}

fn far_thin_half_disc_reads(far: bool, tol: Tol) {
    use crate::ShellRole::{Outer, Void};
    let d = 9e2;
    let upright = half_disc(1e-3, 1e-6, (0.6 * d, 0.48 * d, 0.64 * d), far, tol);
    let exact = std::f64::consts::PI * 1e-6 * 1e-6 / 2.0;
    // The far-anchored disc's `f64` sum is the filed measurement
    // (`work/nearpoint/a-planar-face-sums-its-area-about-a-far-carrier-origin`),
    // not this row's subject; the sign is read off the certified walk.
    if !far {
        let read = crate::mass_properties(
            &crate::test_support::finished("the measured body", upright.clone(), tol),
            tol,
            crate::test_support::pinned_resolution(tol),
        )
        .expect("the half-disc measures");
        assert!(
            (read.enclosure.volume - exact).abs() <= 1e-3 * exact,
            "the oracle: {read:?} vs {exact:e}"
        );
    }
    // Check 7 on the inside-out body first: an enclosure that lets it
    // pass is the defect this row exists to see.
    let inverted = upright.revert().unwrap();
    let solid = inverted.solids().next().expect("one solid").0;
    assert_eq!(
        validate_geometric(&inverted, tol),
        Err(vec![ValidationError::NegativeVolume { solid }]),
        "far {far}, inside-out: check 7"
    );
    assert_eq!(
        validate_geometric(&upright, tol),
        Ok(()),
        "far {far}, upright: check 7"
    );
    assert_eq!(
        volume_role_of(&upright, tol),
        Outer,
        "far {far}, upright: the volume's role"
    );
    assert_eq!(
        volume_role_of(&inverted, tol),
        Void,
        "far {far}, inside-out: the volume's role"
    );
}

/// **Check 10 reads every shell's role.** A 1 m cube with a 1 mm × 1 mm
/// slab filed under the same solid beside it, anchored 900 m away (its
/// planes' stored origins inside the session box, which at the least ε
/// is the box the door asks a carrier's stored extent against). With
/// 100 nm walls upright the slab is a second piece of material
/// (`SolidOuterShells`), inside out a void outside every outer
/// (`ShellWinding`). With walls of `1.5·K·ε`, the thinnest an edge may
/// be, its mean thickness `V/A` is inside the band, but its two faces
/// are a definite pair and a ray aimed at one of them reads its role: a
/// second piece again.
#[test]
fn check_10_reads_every_shell_s_role_or_refuses_the_solid() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).expect("a band");
    let solid_with = |t: f64, inside_out: bool| {
        let mut body = Body::<f64>::new();
        cube_solid(&mut body, (0.0, 0.0, 0.0), 1.0, false, tol);
        let mut slab = far_anchored_slab::<f64>(3.0, 1e-3, t, 9e2, tol);
        if inside_out {
            slab = slab.revert().unwrap();
        }
        crate::graft_disjoint_all_keyed(&mut body, &slab).expect("the slab grafts");
        let [keeper, donor] = solids_of(&body)[..] else {
            panic!("a cube and a slab are two solids");
        };
        refile_shells(&mut body, donor, keeper);
        (body, keeper)
    };
    if tol.eps() <= 1e-9 {
        let (body, solid) = solid_with(1e-7, false);
        assert_eq!(
            validate_geometric(&body, tol),
            Err(vec![ValidationError::SolidOuterShells { solid, outer: 2 }]),
            "an upright slab beside the cube is a second piece"
        );
        let (body, solid) = solid_with(1e-7, true);
        let verdict = validate_geometric(&body, tol).unwrap_err();
        assert!(
            matches!(
                verdict.as_slice(),
                [ValidationError::ShellWinding { solid: s, winding: 0, bounded: -1, .. }]
                    if *s == solid
            ),
            "an inside-out slab beside the cube is a void outside every outer: {verdict:?}"
        );
    } else {
        test_utils::vacuity::stood_down(
            "eps above 1e-9",
            "the 100 nm slab is below a band this wide; the thin arm below still runs",
        );
    }
    let (body, solid) = solid_with(1.5 * band.escalate(), false);
    assert_eq!(
        validate_geometric(&body, tol),
        Err(vec![ValidationError::SolidOuterShells { solid, outer: 2 }]),
        "a slab whose V/A is in band reads its role off its pair: a second piece"
    );
}

/// **The census's cross-solid gate keeps an `Outer` its rounded sum
/// calls a cavity**, end to end. The far-anchored slab, filed under one
/// solid with a true cavity beside it, stands wholly inside a second
/// solid's material. Read off a sum about its records' far origins both
/// its shells once read `Void`, so the gate held none of that solid's
/// hulls and cleared the pair unprobed (no finding at all). Its role is
/// certified through the scalar's lane: the slab is an `Outer`, its hull
/// is inside the other's reach, and its vertices probe inside:
/// interference.
#[test]
fn the_census_gate_finds_a_far_slab_nested_in_another_solid() {
    let tol = Tol::witness();
    if tol.eps() > 1e-9 {
        test_utils::vacuity::stood_down(
            "eps above 1e-9",
            "the slab's 100 nm walls are below a band this wide, so it is not a body here",
        );
        return;
    }
    let band = geom_core::Band::linear(tol).expect("a band");
    let mut body = far_anchored_slab::<f64>(0.0, 1e-3, 1e-7, 5e3, tol);
    let cavity = crate::test_support::brick::<f64>((5e-3, 6e-3), (0.0, 1e-3), (0.0, 1e-3), tol)
        .revert()
        .unwrap();
    crate::graft_disjoint_all_keyed(&mut body, &cavity).expect("the graft");
    body.merge_all_solids().expect("one solid");
    let [slab] = solids_of(&body)[..] else {
        panic!("the slab and its cavity are one solid");
    };
    let around =
        crate::test_support::brick::<f64>((-1e-3, 2e-3), (-1e-3, 2e-3), (-1e-3, 1e-3), tol);
    crate::graft_disjoint_all_keyed(&mut body, &around).expect("the graft");
    let block = solids_of(&body)
        .into_iter()
        .find(|&s| s != slab)
        .expect("the block is a solid of its own");
    let errors = crate::census::census_and_certify(
        &body,
        &crate::ContactRecords::default(),
        band,
        tol,
        None,
    );
    assert!(
        errors.iter().any(|e| matches!(
            e,
            ValidationError::InstanceInterference { outer, inner, .. }
                if *outer == block && *inner == slab
        )),
        "the slab stands inside the block's material: {errors:?}"
    );
}

/// The cusp prism and a brick whose top face y = 0 is tangent to the
/// outer wall along the cusp's line (x = 0, y = 0), the normals opposed.
mod a_tangent_record_off_the_cusp {
    use super::*;
    use crate::Cell;
    use crate::ContactRecords;

    /// **A face–face record on two carriers needs the faces to meet.**
    /// The brick stands 4 m above the prism along the tangent line, so
    /// the record of the outer wall and the brick's top names two faces
    /// whose extents along the line are disjoint: stale, and so is the
    /// inner wall's, before any sense is read. Red when the table runs
    /// over the union of the two extents.
    #[test]
    fn a_tangent_record_of_two_faces_four_metres_apart_is_stale() {
        let tol = Tol::witness();
        let mut p = cusp_prism(tol);
        let block =
            crate::test_support_fixtures::brick::<f64>((-0.5, 0.5), (-1.0, 0.0), (5.0, 6.0), tol);
        let keys = crate::graft_disjoint_all_keyed(&mut p.body, &block).unwrap();
        let top = block
            .faces()
            .find(|(_, f)| match block.get_surface(f.surface) {
                Ok(Surface::Plane { frame, .. }) => {
                    let (origin, normal) = (frame.origin(), frame.axis());
                    normal.y.abs() > 0.5 && origin.y.abs() < 1e-12
                }
                _ => false,
            })
            .and_then(|(k, _)| keys.face(k))
            .unwrap();
        let record = |wall| -> ContactRecords {
            [crate::Cited::new(
                crate::Contact::new(&p.body, Cell::Face(wall), Cell::Face(top)).unwrap(),
                crate::Cites::decided(0),
            )]
            .into_iter()
            .collect()
        };
        let gate = |r: &ContactRecords| crate::validate::validate_pseudomanifold(&p.body, r, tol);
        assert_eq!(
            gate(&ContactRecords::default()),
            Ok(()),
            "apart, unrecorded"
        );
        let outer = gate(&record(p.face_side[0])).expect_err("apart along the line");
        assert!(
            outer.iter().any(|e| matches!(
                e,
                ValidationError::StaleContactDeclaration {
                    declaration: crate::validate::StaleDeclaration::Patch { .. }
                }
            )),
            "{outer:?}"
        );
        let inner = gate(&record(p.face_side[2])).expect_err("apart along the line");
        assert_eq!(inner.len(), 1, "{inner:?}");
        assert!(
            matches!(
                inner[0],
                ValidationError::StaleContactDeclaration {
                    declaration: crate::validate::StaleDeclaration::Patch { .. }
                }
            ),
            "{inner:?}"
        );
    }
}

/// **A role measured in closed form is certified through the scalar's
/// own lane**: the far-anchored slab's volume role, read with no
/// quadrature lane, is the role the certified lane reads, `Outer`
/// upright and `Void` inside out, its sign read off the faces'
/// interval re-derivation and never off the walk's sum; and the
/// structural door gives the certified door's verdict both ways round.
#[test]
fn a_closed_form_role_is_certified_through_the_scalars_lane() {
    let tol = Tol::witness();
    if tol.eps() > 1e-9 {
        test_utils::vacuity::stood_down(
            "eps above 1e-9",
            "the slab's 100 nm walls are below a band this wide, so it is not a body here",
        );
        return;
    }
    let band = geom_core::Band::linear(tol).expect("the witness band");
    let upright = far_anchored_slab::<f64>(0.0, 1e-3, 1e-7, 5e3, tol);
    let lane = Some(crate::props::QuadLane::certified());
    for (what, body, role) in [
        ("upright", upright.clone(), crate::ShellRole::Outer),
        (
            "inside out",
            upright.revert().unwrap(),
            crate::ShellRole::Void,
        ),
    ] {
        let (shell, _) = body.shells.iter().next().expect("one shell");
        assert_eq!(
            crate::props::shell_volume_role(&body, shell, band, tol, None),
            Ok(role),
            "{what}: the closed-form volume role"
        );
        assert_eq!(
            crate::props::shell_volume_role(&body, shell, band, tol, lane),
            Ok(role),
            "{what}: the certified volume role"
        );
        assert_eq!(
            crate::validate::validate_geometric_structural(&body, tol),
            crate::validate_geometric(&body, tol),
            "{what}: the structural door is the certified door's"
        );
    }
}

/// **Check 4's door reads each corner's sign by the kernel's convention**
/// (`geom_brep::Convexity`): on an L-shaped prism every edge is a convex
/// crease but the one vertical edge at the inner corner, which is
/// concave. A door that handed the fold its faces swapped against the
/// walk, or a fold whose convention flipped, reads every row the other
/// way round.
#[test]
fn the_wedge_door_signs_an_l_prisms_corners() {
    let tol = Tol::witness();
    let body = crate::test_support_fixtures::prism_z::<f64>(
        &[
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ],
        0.0,
        1.0,
        tol,
    )
    .body;
    let band = geom_core::Band::linear(tol).unwrap();
    let mut concave = Vec::new();
    for (edge, e) in body.edges() {
        let verdict = crate::edge_wedge(&body, edge, band).expect("a live edge");
        let geom_brep::WedgeVerdict::Crease {
            convexity: sign, ..
        } = verdict
        else {
            panic!("every edge of a prism is a crease: {verdict:?}");
        };
        if sign == geom_brep::Convexity::Concave {
            let p = |he| {
                let v = body.get_half_edge(he).unwrap().start;
                *body.get_point(body.get_vertex(v).unwrap().point).unwrap()
            };
            concave.push((p(e.he_plus), p(e.he_minus)));
        }
    }
    let [(a, b)] = concave[..] else {
        panic!("one concave edge, got {concave:?}");
    };
    for q in [a, b] {
        assert!(
            (q.x - 1.0).abs() < 1e-12 && (q.y - 1.0).abs() < 1e-12,
            "the concave edge is the inner corner's: {a:?} {b:?}"
        );
    }
}

/// **Tier 3 and tier 2 record every decision as a check**
/// (`geom_core::k_stats::Role`): each reads a body already built, so
/// another sign can only refuse it. A decision either recorded as a
/// choice would be read by the first-turn reading as a turn that built
/// something.
#[test]
fn tier_three_and_tier_two_record_every_decision_as_a_check() {
    use geom_core::k_stats::{Bracket, Role};
    let tol = Tol::witness();
    let body = crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 2.0), (0.0, 3.0), tol);
    let bracket = Bracket::open();
    assert!(
        crate::AtRestBody::validate(crate::Built::of(body.clone()), tol).is_ok(),
        "tier 3 passes the brick"
    );
    let tier3 = bracket.finish();
    let bracket = Bracket::open();
    assert!(
        crate::Replay::of(crate::Built::of(body)).is_ok(),
        "tier 2 passes the brick"
    );
    let tier2 = bracket.finish();
    // Tier 2 is combinatorial and decides nothing on a brick; its scope
    // is held for what it reads on a body that has curves to replay.
    assert!(!tier3.verdicts.is_empty(), "tier 3 decides something");
    for (what, log) in [("tier 3", tier3), ("tier 2", tier2)] {
        let choices: Vec<_> = log
            .verdicts
            .iter()
            .filter(|v| v.role == Role::Choice)
            .map(|v| v.predicate)
            .collect();
        assert!(choices.is_empty(), "{what} recorded choices: {choices:?}");
    }
}

/// **The gate confirms a body's records as checks**: a bolt on a plate,
/// its seat recorded, finished with those records, and grafted as one
/// arrival of a `⊔`. Each gate's census confirms the records
/// ([`crate::census::confirm_only`]: the finish's own, and the `⊔`'s of
/// what its arrival carried) as checks, as tier 3 does, so a confirm
/// read at another sign refuses the body and is never read as a turn
/// that built it. The `⊔`'s census of the touches between arrivals is
/// its deciding operation, a choice, and is not this row's.
///
/// Red where either confirm runs outside `k_stats::checking`: the
/// finish's records its confirm as choices, and the `⊔`'s records no
/// check more with its arrival's records than without them.
#[test]
fn the_gate_confirms_a_bodys_records_as_checks() {
    use crate::test_support_meeting::{Pose, posed_boxes};
    use geom_core::k_stats::{Bracket, Recorded, Role};
    let tol = Tol::witness();
    let body = crate::AtRestBody::into_body(posed_boxes(
        "a bolt on a plate",
        &[
            [(-0.2, 0.2), (-0.2, 0.2), (0.2, 1.2)],
            [(-1.0, 1.0), (-1.0, 1.0), (0.0, 0.2)],
        ],
        &Pose::rest(),
        tol,
    ));
    let groups: std::collections::BTreeMap<crate::SolidKey, u32> =
        body.solids().map(|(s, _)| s).zip(0..).collect();
    let recorded = crate::record_at_rest(
        &body,
        &Default::default(),
        |records| {
            crate::validate_pseudomanifold(&body, records, tol)
                .err()
                .unwrap_or_default()
        },
        &|s| groups.get(&s).copied(),
        geom_core::Band::linear(geom_core::Tol::witness()).expect("the witness band"),
    );
    assert!(
        recorded.findings.is_empty() && !recorded.records.is_empty(),
        "the premise: the seat is recorded: {:?}",
        recorded.findings
    );
    let finished = |records| {
        let bracket = Bracket::open();
        let built = crate::Built::of(body.clone()).recording(records);
        let finished = crate::AtRestBody::validate(built, tol).expect("the gate finishes the seat");
        (finished, bracket.finish())
    };
    let checks = |log: &Recorded| {
        log.verdicts
            .iter()
            .filter(|v| v.role == Role::Check)
            .count()
    };
    let (bare, bare_log) = finished(Default::default());
    let (held, log) = finished(recorded.records);
    assert!(
        log.verdicts.len() > bare_log.verdicts.len(),
        "confirming the records decided nothing"
    );
    let choices: Vec<_> = log
        .verdicts
        .iter()
        .filter(|v| v.role == Role::Choice)
        .map(|v| v.predicate)
        .collect();
    assert!(choices.is_empty(), "the gate recorded choices: {choices:?}");
    let assembled = |arrival: &crate::AtRestBody<f64>| {
        let mut graft = crate::Assembled::<f64>::new();
        graft
            .graft_finished(arrival, None, tol)
            .expect("the seat grafts");
        let bracket = Bracket::open();
        let censused = <f64 as crate::AtRestPolicy>::finish_assembled(graft, tol);
        assert!(censused.is_ok(), "the ⊔ finishes the seat");
        checks(&bracket.finish())
    };
    assert!(
        assembled(&held) > assembled(&bare),
        "the ⊔ recorded no check confirming its arrival's records"
    );
}

/// **Check 1 names a described net carrying poison at the interval
/// scalar, and not as a pending face**, read off the checks: at the gate
/// the session box refuses the face first, its net bounding no region
/// (`topo`'s `interval_body` row pins that refusal, its cause the
/// poisoned description), so check 1's own verdict at `Interval` is
/// asked of the checks directly. Poison is the scalar's own
/// (`Real::from_f64(NaN)` is NaI there), so the lift keeps the state.
/// *Breaks if* check 1 reads the lifted net as a pending face, or names
/// nothing of it at `Interval`.
#[test]
fn check_1_names_a_described_net_carrying_poison_at_interval() {
    use geom_core::spline::Knots;
    use geom_core::{Interval, Real};
    let tol = Tol::witness();
    let t = crate::test_support_fixtures::geometric_cube::<Interval>(tol);
    let mut body = t.body;
    crate::test_support_fixtures::describe_as_intersections(&mut body, tol);
    let face = t.mefs[0].face;
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control: Vec<Point3<Interval>> = (0..4)
        .map(|i| {
            Point3::new(
                Interval::from_f64(f64::NAN),
                Interval::from_f64(f64::from(i)),
                Interval::from_f64(2.0),
            )
        })
        .collect();
    let net = NurbsSurface::new(
        Knots::from(kv.clone()).fixture_at(Real::from_f64),
        Knots::from(kv).fixture_at(Real::from_f64),
        control,
        vec![Real::one(); 4],
    )
    .unwrap();
    assert!(
        !net.is_finite(),
        "the fixture is a corrupt net at this scalar"
    );
    // Lifts RechartStrandsDescriptions: the poisoned described net is the surface check's subject.
    body.set_face_surface_unvouched_for_tests(
        face,
        FaceSurface::New {
            surface: Surface::Nurbs(std::sync::Arc::new(net)),
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let errs = crate::validate::tier3_local_checks(&body, tol, None).0;
    assert!(
        errs.contains(&ValidationError::PoisonedSurfaceDescription { face }),
        "check 1 names the corrupt described surface: {errs:?}"
    );
    assert!(
        !errs
            .iter()
            .any(|e| matches!(e, ValidationError::UncertifiableSurface { .. })),
        "the placeholder's verdict is a different state's answer: {errs:?}"
    );
}

/// **Check 1 and the description check name a pending wall and its
/// four stranded edges**, read off the checks: a brick with one face
/// moved onto a pending slot draws one `UncertifiableSurface` on that
/// face and one `DescriptionNotAdjacent` for each of its four boundary
/// edges, whose lines lie on no surface the face wears, and nothing
/// else. At the gate the session box refuses the face first and alone
/// (`review_m3_pr4`'s `a_pending_wall_is_refused_at_rest` pins that), so
/// these are what a person reads once the face has a surface. *Breaks if* either
/// check stops naming its part, or names more.
#[test]
fn a_pending_wall_draws_its_surface_and_its_four_edges() {
    let tol = Tol::witness();
    let mut body =
        crate::test_support_fixtures::brick::<f64>((0.5, 1.5), (0.0, 1.0), (0.0, 1.0), tol);
    let face = body.faces().next().unwrap().0;
    // Lifts RechartStrandsDescriptions: the pending wall is the checks' input; its edges are the row.
    body.set_face_surface_unvouched_for_tests(
        face,
        FaceSurface::Pending {
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let mut edges: Vec<_> = body
        .proven_face(face)
        .boundary()
        .filter_map(|m| match m {
            crate::live::BoundaryMember::Edge { edge, .. } => Some(edge.key()),
            crate::live::BoundaryMember::Isolated { .. } => None,
        })
        .collect();
    edges.sort();
    assert_eq!(edges.len(), 4);
    let errs = crate::validate::tier3_local_checks(&body, tol, None).0;
    let mut stranded: Vec<_> = errs
        .iter()
        .filter_map(|e| match e {
            ValidationError::DescriptionNotAdjacent { edge } => Some(*edge),
            _ => None,
        })
        .collect();
    stranded.sort();
    assert_eq!(errs.len(), 5, "one surface and four edges: {errs:?}");
    assert_eq!(
        errs[0],
        ValidationError::UncertifiableSurface { face },
        "the pending face is named: {errs:?}"
    );
    assert_eq!(stranded, edges, "{errs:?}");
}

/// **A re-cite that refuses leaves a finished body as it was**: its
/// records, and what each cites ([`crate::FinishedBody::try_recite`],
/// the kernel's alone). Red on a re-cite that takes the records before
/// its map can refuse: the body came back holding none.
#[test]
fn a_refused_recite_leaves_a_finished_body_its_records() {
    use crate::FinishedBody;
    let tol = geom_core::Tol::witness();
    let mut kiss = crate::validate::unconfirmed::kiss_holding_a_false_record(tol);
    let held = kiss.records().clone();
    assert!(!held.is_empty(), "the fixture holds records");
    let refused: Result<(), &str> = FinishedBody::try_recite(
        &mut kiss,
        crate::finish::KernelOnly(()),
        |_| Err("no"),
        |_| "uncited",
    );
    assert_eq!(refused, Err("no"));
    assert_eq!(kiss.records(), &held, "the refusal changed nothing");
}

/// **A body whose net volume is zero through a quadrature is unresolved
/// at the quadrature's limit by check 7**: a domed cube beside its own
/// reverse in one solid. No aimed ray reads its side, and its volume's
/// enclosure holds zero by the dome's quadrature width. Red with the
/// quadrature's width read as the body's own rounding.
#[test]
fn a_net_zero_domed_body_is_unresolved_at_the_quadratures_limit() {
    let tol = Tol::witness();
    let (domed, _) = crate::test_support_fixtures::domed_cube();
    let mut body = domed.clone();
    crate::graft_disjoint_all_keyed(&mut body, &domed.revert().unwrap()).unwrap();
    body.merge_all_solids().unwrap();
    let errors = validate_geometric(&body, tol).unwrap_err();
    assert!(
        errors.iter().any(|e| matches!(
            e,
            ValidationError::VolumeSignUnresolved {
                limit: crate::props::SignLimit::Quadrature,
                ..
            }
        )),
        "{errors:?}"
    );
}
