//! M6-6 acceptance: the **curved sense-flip tier gate** (check 6's
//! curved arm) — the pin matrix from the executed substrate truth
//! table.
//!
//! Before this unit, NO gate caught a single-face curved sense flip:
//! flipped cylinder walls, cone laterals, rim-bearing sphere zones and
//! torus bands all certified tier-3 GREEN with volumes BIT-IDENTICAL
//! to the honest bodies, and fully inside-out washer/cone/donut/
//! lantern bodies certified green with positive volume (their planar
//! caps are arc-bounded, which the planar check-6 arm then skipped;
//! it examines loops of line and circle carriers now, so those caps
//! refuse too). These rows pin the closure: per kind and per direction where the
//! corpus offers them, the hand-flipped body now refuses with
//! `CurvedSenseInverted` naming the flipped face, a torus band excepted,
//! whose loops say no side (the donut's rows say what refuses it) — and every HONEST
//! body, including the S11 `sense: false` faces (a washer's bore, a
//! die's dimples, a countersink's conical bore), still certifies
//! green. The rimless sphere band is pinned AS the documented
//! residual: its boundary encodes no side, so a half-flipped ball
//! stays exempt (V = 0, Zero-exempt posture) while the fully-flipped
//! ball remains check 7's `NegativeVolume`. The QUADRATURE-owned
//! conic-trimmed class is likewise pinned AS residual (adversarial
//! review, M2): a wall trimmed by an ellipse rim slips BOTH layers —
//! the kernel arm exempts on the boundary parse's typed refusal, the
//! import rider finds no circle-rim pair. A single wall flip is now
//! caught one dimension down (`LaminaWedge`), and a whole-body
//! inversion at both planar faces — the circle-bounded bottom cap and
//! the ellipse-bounded section face (`LoopRoleInverted` each). A wall
//! that is one face, with no second wall on its cylinder, refuses its
//! lone flip by check 7 or at its pinch corners.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::{ball, cone, cube, cut_cylinder, die_pips, donut, lily_lantern, notched, washer};
use geom::Surface;
use geom_core::Point2;
use geom_core::Tol;
use profile::RawLoop;
use topo::{Body, FaceKey, ValidationError, validate_geometric};

/// The faces of `body` whose surface matches `pred`, with their S10
/// sense bits.
fn faces_where(body: &Body<f64>, pred: fn(&Surface<f64>) -> bool) -> Vec<(FaceKey, bool)> {
    body.faces()
        .filter_map(|(k, f)| {
            let s = body.face_surface(k).ok()?;
            pred(s).then_some((k, f.sense.same_sense()))
        })
        .collect()
}

/// One direction of one pin row: flipping exactly `face` must refuse
/// with `CurvedSenseInverted` naming exactly that face.
fn assert_flip_refuses(body: &Body<f64>, face: FaceKey, label: &str) {
    let flipped = body
        .flipped_face_sense_for_tests(face, geom_core::Tol::witness())
        .expect("live face key");
    let errs = validate_geometric(&flipped, Tol::witness())
        .expect_err(&format!("{label}: a sense-flipped curved face must refuse"));
    assert!(
        errs.iter()
            .any(|e| matches!(e, ValidationError::CurvedSenseInverted { face: f } if *f == face)),
        "{label}: expected CurvedSenseInverted on the flipped face, got {errs:?}"
    );
}

/// Every face's sense inverted — the whole-body inversion the
/// substrate executed (curved `revert`'s at-rest image).
fn flip_all(body: &Body<f64>) -> Body<f64> {
    let keys: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
    keys.iter().fold(body.clone(), |b, &k| {
        b.flipped_face_sense_for_tests(k, geom_core::Tol::witness())
            .expect("live face key")
    })
}

/// A washer with a conical bore: the corpus's missing native-`.F.`
/// cone (the F→T pin direction). Revolving [(1,0),(2,0),(2,1),(0.5,1)]
/// about the sketch axis slants the inner wall — a truncated-cone bore
/// whose material lies radially OUTSIDE it, so S11 mints `sense:
/// false` with the winding still interior-left.
fn countersink() -> Body<f64> {
    use profile::{Profile, ProfileLoop, SketchPlane};
    use sweep::{Revolution, RevolveAxis, revolve};
    let lp = ProfileLoop::polygon([
        Point2::new(1.0, 0.0),
        Point2::new(2.0, 0.0),
        Point2::new(2.0, 1.0),
        Point2::new(0.5, 1.0),
    ]);
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    revolve(
        &profile,
        RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: geom_core::Vec2::new(0.0, 1.0),
        },
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body()
}

/// Cylinder, both directions: the washer's outer wall (T→F) and its
/// native-`.F.` bore (F→T). The honest body — including the bore, the
/// gate's defining negative control — certifies green.
#[test]
fn washer_cylinder_walls_both_directions() {
    let body = washer();
    assert!(
        validate_geometric(&body, Tol::witness()).is_ok(),
        "honest washer green"
    );
    let walls = faces_where(&body, |s| matches!(s, Surface::Cylinder { .. }));
    assert_eq!(walls.len(), 2, "washer: outer wall + bore");
    assert!(
        walls.iter().any(|&(_, s)| s) && walls.iter().any(|&(_, s)| !s),
        "S11: outer wall sense true, bore sense false: {walls:?}"
    );
    for (k, sense) in walls {
        let dir = if sense { "outer T->F" } else { "bore F->T" };
        assert_flip_refuses(&body, k, &format!("washer {dir}"));
    }
}

/// Cylinder on an extrude, both directions: the notched prism's convex
/// bulge (T→F) and concave bite (F→T).
#[test]
fn notched_walls_both_directions() {
    let body = notched();
    assert!(
        validate_geometric(&body, Tol::witness()).is_ok(),
        "honest notched green"
    );
    let walls = faces_where(&body, |s| matches!(s, Surface::Cylinder { .. }));
    assert_eq!(walls.len(), 2, "notched: convex + concave wall");
    assert!(
        walls.iter().any(|&(_, s)| s) && walls.iter().any(|&(_, s)| !s),
        "S11: convex true, concave false: {walls:?}"
    );
    for (k, sense) in walls {
        let dir = if sense { "convex T->F" } else { "concave F->T" };
        assert_flip_refuses(&body, k, &format!("notched {dir}"));
    }
}

/// Cone T→F: the apex cone's lateral half-faces.
#[test]
fn cone_lateral_flip_refuses() {
    let body = cone();
    assert!(
        validate_geometric(&body, Tol::witness()).is_ok(),
        "honest cone green"
    );
    let laterals = faces_where(&body, |s| matches!(s, Surface::Cone { .. }));
    assert!(!laterals.is_empty(), "cone: lateral faces present");
    for (k, sense) in laterals {
        assert!(sense, "cone lateral is sense true");
        assert_flip_refuses(&body, k, "cone lateral T->F");
    }
}

/// Cone F→T: the corpus has no native-`.F.` cone, so one is MINTED —
/// the countersink revolve's conical bore (implementer's-call arm of
/// the pin matrix, reported in the unit writeup).
#[test]
fn countersink_cone_bore_both_directions() {
    let body = countersink();
    assert!(
        validate_geometric(&body, Tol::witness()).is_ok(),
        "honest countersink green (S11 negative control for the cone arm)"
    );
    let bores = faces_where(&body, |s| matches!(s, Surface::Cone { .. }));
    assert!(!bores.is_empty(), "countersink: conical bore present");
    for (k, sense) in bores {
        assert!(!sense, "the conical bore is native sense false (S11)");
        assert_flip_refuses(&body, k, "countersink bore F->T");
    }
}

/// Cone T→F on the lantern's pucker + rim-bearing sphere T→F on its
/// doubly-truncated zone (the corpus's pole-free sphere face).
#[test]
fn lily_lantern_zone_and_pucker_flips_refuse() {
    let body = lily_lantern();
    assert!(
        validate_geometric(&body, Tol::witness()).is_ok(),
        "honest lantern green"
    );
    let zones = faces_where(&body, |s| matches!(s, Surface::Sphere { .. }));
    let cones = faces_where(&body, |s| matches!(s, Surface::Cone { .. }));
    assert!(!zones.is_empty() && !cones.is_empty(), "zone + pucker");
    for (k, sense) in zones {
        assert!(sense, "lantern zone is sense true");
        assert_flip_refuses(&body, k, "lantern sphere zone T->F");
    }
    for (k, sense) in cones {
        assert!(sense, "lantern pucker is sense true");
        assert_flip_refuses(&body, k, "lantern cone pucker T->F");
    }
}

/// Rim-bearing sphere F→T: one of the die's forty native-`.F.` dimple
/// caps (the sphere arm's S11 negative control is the honest die).
#[test]
fn die_pips_dimple_flip_refuses() {
    let body = die_pips();
    assert!(
        validate_geometric(&body, Tol::witness()).is_ok(),
        "honest die green"
    );
    let dimples = faces_where(&body, |s| matches!(s, Surface::Sphere { .. }));
    let (k, sense) = *dimples.first().expect("die: dimple caps present");
    assert!(!sense, "dimple caps are native sense false (S11)");
    assert_flip_refuses(&body, k, "die dimple F->T");
}

/// Torus T→F: both of the donut's half-band faces. A torus's loops say no
/// side, so what refuses the flip is what the face then does: it folds onto
/// its neighbour at the edges they share, and crosses itself at its rims.
#[test]
fn donut_torus_flips_refuse() {
    let body = donut();
    assert!(
        validate_geometric(&body, Tol::witness()).is_ok(),
        "honest donut green"
    );
    let bands = faces_where(&body, |s| matches!(s, Surface::Torus { .. }));
    assert_eq!(bands.len(), 2, "donut: two torus half-bands");
    for (k, sense) in bands {
        assert!(sense, "donut band is sense true");
        let flipped = body
            .flipped_face_sense_for_tests(k, geom_core::Tol::witness())
            .expect("live face key");
        let errs = validate_geometric(&flipped, Tol::witness())
            .expect_err("a sense-flipped torus band must refuse");
        let folds = |e: &ValidationError| matches!(e, ValidationError::LaminaWedge { .. });
        let crosses = |e: &ValidationError| matches!(e, ValidationError::PinchCornerCrossed { face, .. } if *face == k);
        assert!(
            errs.iter().any(folds)
                && errs.iter().any(crosses)
                && errs.iter().all(|e| folds(e) || crosses(e)),
            "donut torus T->F: {errs:?}"
        );
    }
}

/// The rimless-ball residual, RE-CUT: caught, and by the edge rather
/// than by the face.
///
/// The recorded posture was that a rimless sphere band's boundary
/// encodes no material side (`Unencoded`), so a half-flipped ball was
/// invisible to this gate BY DESIGN — its volume meters exactly 0 and
/// the Zero-exempt posture (escalation never flips valid → invalid)
/// kept it green — and that closing it would need a shell-level
/// orientation-agreement check.
///
/// It did not: tier 3's material-wedge arm sees it at the two bands'
/// SHARED EDGES. Both bands lie on one sphere, so flipping one makes
/// their material sides oppose there while their jets osculate
/// exactly — a lamina, the zero-volume defect this body always was.
/// The face-level exemption is untouched; the pair-level question is
/// simply a different one.
#[test]
fn ball_half_flip_is_caught_at_the_shared_edge() {
    // The ball cut into two lunes: a full revolve's ball is one face.
    let mut body = ball();
    sweep::test_support::two_lunes(&mut body, Tol::witness());
    assert!(
        validate_geometric(&body, Tol::witness()).is_ok(),
        "honest ball green"
    );
    let bands = faces_where(&body, |s| matches!(s, Surface::Sphere { .. }));
    assert_eq!(bands.len(), 2, "ball: two rimless half-bands");
    let flipped = body
        .flipped_face_sense_for_tests(bands[0].0, geom_core::Tol::witness())
        .expect("live face key");
    let errs = validate_geometric(&flipped, Tol::witness())
        .expect_err("a half-flipped ball is a lamina at the bands' shared edges");
    assert!(
        errs.iter()
            .all(|e| matches!(e, ValidationError::LaminaWedge { .. })),
        "the material-wedge arm is what catches it: {errs:?}"
    );
}

/// The HEADLINE pins: whole-body inversions that certified GREEN with
/// positive, bit-identical volume before the curved arm (the volume is
/// traversal-derived, blind to the bits) refuse with
/// `CurvedSenseInverted` on every rim-bearing curved face, and the donut,
/// whose loops say no side, where each band crosses itself at its rims.
#[test]
fn whole_body_inversions_refuse() {
    for (label, body) in [
        ("washer", washer()),
        ("cone", cone()),
        ("donut", donut()),
        ("lily_lantern", lily_lantern()),
    ] {
        let inverted = flip_all(&body);
        let errs = validate_geometric(&inverted, Tol::witness())
            .expect_err(&format!("{label}: whole-body inversion must refuse"));
        let named = |e: &ValidationError| match label {
            "donut" => matches!(e, ValidationError::PinchCornerCrossed { .. }),
            _ => matches!(e, ValidationError::CurvedSenseInverted { .. }),
        };
        assert!(errs.iter().any(named), "{label}: {errs:?}");
    }
}

/// The fully-inverted ball stays check 7's: both rimless bands flip,
/// the volume is genuinely −4πr³/3, and `NegativeVolume` (not the
/// curved arm, which has nothing to read on a rimless band) refuses.
#[test]
fn whole_body_inverted_ball_stays_negative_volume() {
    let inverted = flip_all(&ball());
    let errs =
        validate_geometric(&inverted, Tol::witness()).expect_err("inverted ball must refuse");
    assert!(
        errs.iter()
            .any(|e| matches!(e, ValidationError::NegativeVolume { .. })),
        "expected NegativeVolume, got {errs:?}"
    );
    assert!(
        !errs
            .iter()
            .any(|e| matches!(e, ValidationError::CurvedSenseInverted { .. })),
        "the rimless bands are Unencoded — the curved arm must stay silent: {errs:?}"
    );
}

/// Planar control, unchanged: a cube face flip is still the planar
/// arm's `LoopRoleInverted`, never the curved variant.
#[test]
fn planar_control_unchanged() {
    let body = cube();
    let face = body.faces().next().map(|(k, _)| k).expect("cube face");
    let flipped = body
        .flipped_face_sense_for_tests(face, geom_core::Tol::witness())
        .expect("live face key");
    let errs =
        validate_geometric(&flipped, Tol::witness()).expect_err("flipped cube face must refuse");
    assert!(
        errs.iter()
            .any(|e| matches!(e, ValidationError::LoopRoleInverted { .. })),
        "planar arm unchanged: {errs:?}"
    );
    assert!(
        !errs
            .iter()
            .any(|e| matches!(e, ValidationError::CurvedSenseInverted { .. })),
        "the curved arm must not fire on a plane: {errs:?}"
    );
}

/// The conic-trim residual, closed: the single-face flip and the
/// whole-body inversion are both caught, the inversion at both planar
/// faces.
///
/// `cut_cylinder`'s wall is trimmed by a tilted-section ELLIPSE, so its
/// flux is quadrature-owned (winding-derived, bit-free) and its
/// boundary parse refuses typed, so the curved sense arm reads its side
/// off the quadrature lane's signed chart area instead
/// (`QuadLaneOf::material_sign`). Flipping ONE wall is caught there
/// (`CurvedSenseInverted` on that wall) and by tier 3's material-wedge
/// arm one dimension down: the two trimmed walls share a cylinder, so
/// their material sides oppose along the two edges they share while
/// their jets osculate exactly — a lamina (`ValidationError::LaminaWedge`).
///
/// The WHOLE-BODY inversion leaves no pair's material sides in
/// disagreement, so the wedge arm has nothing to say, and the volume
/// stays positive. What refuses it is check 6, once per face: the
/// planar arm at the bottom cap, whose loop rides circle arcs, and at
/// the section face, whose loop rides the `Ellipse` (`LoopRoleInverted`
/// each), and the curved arm at each wall (`CurvedSenseInverted`), and
/// nothing else.
#[test]
fn cut_cylinder_conic_trim_wall_flip_is_caught_and_the_inversion_refuses_at_both_planes() {
    let body = cut_cylinder();
    assert!(
        validate_geometric(&body, Tol::witness()).is_ok(),
        "honest cut_cylinder green"
    );
    let walls = faces_where(&body, |s| matches!(s, Surface::Cylinder { .. }));
    assert!(!walls.is_empty(), "cut_cylinder: trimmed wall present");
    for &(k, _) in &walls {
        let flipped = body
            .flipped_face_sense_for_tests(k, geom_core::Tol::witness())
            .expect("live face key");
        let errs = validate_geometric(&flipped, Tol::witness())
            .expect_err("a lone conic-trimmed wall flip is a lamina at its shared edges");
        assert!(
            errs.iter().all(|e| match e {
                ValidationError::CurvedSenseInverted { face } => *face == k,
                _ => matches!(e, ValidationError::LaminaWedge { .. }),
            }),
            "the material-wedge arm and the curved arm's lane reading catch it: {errs:?}"
        );
        assert!(
            errs.iter()
                .any(|e| matches!(e, ValidationError::CurvedSenseInverted { face } if *face == k)),
            "the curved arm reads the flipped wall's side off its chart area: {errs:?}"
        );
    }
    // The planar faces, split by whether their outer loop rides the
    // section `Ellipse`.
    let rides_ellipse = |f: FaceKey| {
        let face = body.get_face(f).expect("live face");
        let topo::entity::LoopBoundary::Cycle { first } =
            body.get_loop(face.outer).expect("live loop").boundary
        else {
            return false;
        };
        body.loop_cycle(first)
            .expect("a live cycle closes")
            .iter()
            .any(|&he| {
                body.get_half_edge(he)
                    .and_then(|hd| body.get_edge(hd.edge))
                    .and_then(|e| body.get_curve_geom(e.curve))
                    .and_then(topo::null::CurveGeom::certified)
                    .is_some_and(|c| matches!(c.carrier(), geom::Curve3::Ellipse(..)))
            })
    };
    let planes = faces_where(&body, |s| matches!(s, Surface::Plane { .. }));
    let (section, caps): (Vec<FaceKey>, Vec<FaceKey>) = planes
        .iter()
        .map(|&(k, _)| k)
        .partition(|&k| rides_ellipse(k));
    assert_eq!(
        section.len(),
        1,
        "one planar face rides the section ellipse"
    );
    assert_eq!(caps.len(), 1, "one planar cap rides circle arcs");

    let inverted = flip_all(&body);
    let errs = validate_geometric(&inverted, Tol::witness())
        .expect_err("the whole-body inversion is refused at the planar faces");
    let (mut named, mut curved): (Vec<FaceKey>, Vec<FaceKey>) = (Vec::new(), Vec::new());
    for e in &errs {
        match e {
            ValidationError::LoopRoleInverted { face, .. } => named.push(*face),
            ValidationError::CurvedSenseInverted { face } => curved.push(*face),
            other => panic!("only check 6's two arms refuse the inversion, got {other:?}"),
        }
    }
    named.sort();
    curved.sort();
    let mut planar: Vec<FaceKey> = caps.iter().chain(&section).copied().collect();
    planar.sort();
    assert_eq!(
        named, planar,
        "exactly the circle-bounded cap and the ellipse-bounded section face refuse, once each"
    );
    let mut wall_keys: Vec<FaceKey> = walls.iter().map(|&(k, _)| k).collect();
    wall_keys.sort();
    assert_eq!(
        curved, wall_keys,
        "the curved arm reads each inverted wall's side off its chart area, once each"
    );
    // Raw door: the measured body is a body whose loop roles are inverted, which tier 3 refuses (LoopRoleInverted).
    let v = topo::test_support::measure_unvalidated(
        &inverted,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect("volume computes")
    .met()
    .expect("the pinned resolution is met")
    .volume;
    assert!(
        v > 0.0,
        "the inverted body keeps its positive volume ({v}): no volume gate sees the \
         inversion, only the cap's winding does"
    );
}

/// **A one-face conic-trimmed wall's flip refuses too.** The washer's
/// bore and outer wall are each one face with a self-mated seam; split
/// by a plane tilted 0.3 rad off the axis, each half's two walls are
/// trimmed by section ellipses, which no closed form parses, so the
/// curved arm reads each wall's side off the quadrature lane's signed
/// chart area, as it does `cut_cylinder`'s. No second wall shares either
/// cylinder, so the wedge arm has no lamina to see; the lone flip is
/// named by the curved arm (`CurvedSenseInverted`), and may also
/// refuse at the bore's pinch corners (`PinchCornerCrossed`) and on
/// either wall by the region arm (`CycleOffFaceSide`): a flipped face's
/// two rims each lie off its side of the other. Check 7 does not run:
/// it reads the volume only of a body check 6 passes.
#[test]
fn a_one_face_conic_trimmed_wall_flip_refuses() {
    use topo::splitting::{SplitPart, split};
    let tol = Tol::witness();
    let body = topo::test_support::finished("the washer", washer(), tol);
    let plane = topo::test_support::split_plane(
        geom_core::Point3::new(0.0, 0.5, 0.0),
        geom_core::Vec3::new(0.3_f64.sin(), 0.3_f64.cos(), 0.0),
        tol,
    );
    let result = split(&body, &plane, tol).unwrap();
    for (name, part) in [("above", &result.above), ("below", &result.below)] {
        let SplitPart::Body(half) = part else {
            panic!("the {name} half carries material");
        };
        let half = Body::clone(half);
        assert!(
            validate_geometric(&half, tol).is_ok(),
            "{name}: honest half green"
        );
        let walls = faces_where(&half, |s| matches!(s, Surface::Cylinder { .. }));
        assert_eq!(
            walls.len(),
            2,
            "{name}: the bore and the outer wall, one face each"
        );
        for (k, sense) in walls {
            let flipped = half
                .flipped_face_sense_for_tests(k, geom_core::Tol::witness())
                .expect("live face key");
            let errs = validate_geometric(&flipped, tol)
                .expect_err("a lone one-face conic-trimmed wall flip refuses");
            assert!(
                errs.iter().all(|e| match e {
                    ValidationError::CycleOffFaceSide { face, .. }
                    | ValidationError::CurvedSenseInverted { face } => *face == k,
                    _ => {
                        matches!(e, ValidationError::PinchCornerCrossed { face, .. } if *face == k)
                    }
                }),
                "{name}: the wall of sense {sense}: {errs:?}"
            );
            assert!(
                errs.iter().any(
                    |e| matches!(e, ValidationError::CurvedSenseInverted { face } if *face == k)
                ),
                "{name}: the curved arm reads the flipped wall's side off its chart area: {errs:?}"
            );
        }
    }
}
