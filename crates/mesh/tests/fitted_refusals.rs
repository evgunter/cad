//! **MIN-2 (the #218 review): the two `Pcurve::Fitted` refusal arms,
//! EXECUTED.** Both arms were confirmed fail-loud by reading; this
//! suite makes them executed facts with a genuinely certified fitted
//! cache — no arm of the boundary-tightening contract stays dead.
//!
//! The cache comes through the real fitted door
//! (`PcurveCache::certify_fitted`) on a spline chart, the only chart a
//! fitted image certifies on: a ruling of a rational quarter-cylinder
//! wall, reproduced from `geom-brep`'s `pcurve_general` rows (mesh
//! cannot import another crate's test module). Attaching it
//! to another body's half-edge is the `attach_pcurve` trust posture:
//! the type guarantees certification, coherence is downstream's
//! problem — and these refusal arms are exactly that downstream.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;
use sweep::ExtrudeSide;
use topo::construction::Construct;

use geom::Surface;
use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface};
use geom_brep::PcurveCache;
use geom_core::Tol;
use geom_core::spline::KnotVector;
use geom_core::{Band, Point2, Point3, Vec3};
use mesh::TessellateError;
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::test_support::loft_prism;
use sweep::{Extrusion, extrude};
use topo::splitting::{SplitPart, split};
use topo::{Body, HalfEdgeKey};

// ---- The certified fitted cache (geom-brep's `pcurve_general` rows,
// reproduced here) --------------------------------------------------

/// A rational quarter-cylinder wall of radius 1 about `z`: its `u = 0`
/// boundary column is the ruling `x = 1, y = 0`.
fn quarter_cylinder_wall() -> Surface<f64> {
    let w = core::f64::consts::FRAC_1_SQRT_2;
    let control = vec![
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0, 0.0, 1.0),
        Point3::new(1.0, 1.0, 0.0),
        Point3::new(1.0, 1.0, 1.0),
        Point3::new(0.0, 1.0, 0.0),
        Point3::new(0.0, 1.0, 1.0),
    ];
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    Surface::Nurbs(Arc::new(
        NurbsSurface::new(ku, kv, control, vec![1.0, 1.0, w, w, 1.0, 1.0]).unwrap(),
    ))
}

/// A genuinely certified `Pcurve::Fitted` cache: the wall's `u = 0`
/// ruling as a rung-3 carrier and its chart image `(0, v)`. A fitted
/// image is certified on a spline chart only (an analytic chart's image
/// of a spline carrier is the projected one).
fn build_fitted_cache() -> PcurveCache<f64> {
    let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let ruling = NurbsCurve3::new(
        k(),
        vec![Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 1.0)],
        vec![1.0, 1.0],
    )
    .unwrap();
    let image = NurbsCurve2::new(
        k(),
        vec![Point2::new(0.0, 0.0), Point2::new(0.0, 1.0)],
        vec![1.0, 1.0],
    )
    .unwrap();
    PcurveCache::<f64>::certify_fitted(
        Arc::new(image),
        0.0,
        1.0,
        &Curve3::Nurbs(Arc::new(ruling)),
        &quarter_cylinder_wall(),
        Band::linear(Tol::witness()).unwrap(),
        geom_brep::FittedLane::certified(),
    )
    .expect("the fitted cache certifies through the fitted door")
}

// ---- Host bodies ---------------------------------------------------

/// The m5_pr11_trimmed suite's split cylinder (trimmed cylinder walls
/// with Harmonic caches), lower half — `disc`/`halves` verbatim.
fn split_cylinder_half() -> topo::AtRestBody<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(-1.0, 0.0), 1.0),
        (Point2::new(1.0, 0.0), 1.0),
    ]);
    let disc = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    let cylinder = extrude(
        &disc,
        Extrusion::Distance {
            depth: 2.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap()
    .body;
    let cylinder = topo::test_support::finished("the cylinder", cylinder, Tol::witness());
    let plane = topo::test_support::split_plane(
        Point3::new(0.0, 0.0, 1.0),
        Vec3::new(0.3f64.sin(), 0.0, 0.3f64.cos()),
        geom_core::Tol::witness(),
    );
    let result = split(&cylinder, &plane, Tol::witness()).unwrap();
    let SplitPart::Body(ref below) = result.below else {
        panic!("the lower side carries material");
    };
    topo::test_support::finished("the body", Body::clone(below), geom_core::Tol::witness())
}

/// A half-edge of `body` whose parent loop's face satisfies `want`,
/// and which carries a stored pcurve cache.
fn cached_half_edge_on(
    body: &topo::AtRestBody<f64>,
    want: impl Fn(&Surface<f64>) -> bool,
) -> HalfEdgeKey {
    let keys: Vec<HalfEdgeKey> = body.pcurves().map(|(h, _)| h).collect();
    for hek in keys {
        let he = body.get_half_edge(hek).unwrap();
        let lp = body.get_loop(he.parent_loop).unwrap();
        if want(body.face_surface(lp.face).unwrap()) {
            return hek;
        }
    }
    panic!("no cached half-edge on a matching face");
}

// ---- The two arms, executed ---------------------------------------

/// **Both `Pcurve::Fitted` refusal arms, on ONE certified cache.**
///
/// - **Arm 1 (`chords::tighten`)**: a NURBS-face half-edge
///   carrying a FITTED cache refuses typed at the CHORD pass — there is
///   no certified UV speed bound for a fitted image's chord schedule.
/// - **Arm 2 (`trimmed::trim_polygon`)**: a FITTED cache on an ANALYTIC
///   (cylinder) trimmed face passes the chord pass — the NURBS
///   tightening rightly skips analytic faces — and refuses typed in the
///   trim walk instead. No door certifies a fitted image on an analytic
///   chart, so only `attach_pcurve`'s trust posture puts one there; the
///   arm is that downstream.
///
/// # One cache, both arms
///
/// One test, not two: the cache is a value, immutable, and each arm
/// attaches its own clone to its OWN host body, so nothing crosses
/// between them but the cache itself.
///
/// What the split bought and a merged row cannot is failure ISOLATION:
/// the chord pass and the trim walk are two independent failure modes
/// under one test id now. So each assertion NAMES its arm — `CHORD` /
/// `TRIM-WALK` — and the message alone says which door broke.
#[test]
fn a_fitted_cache_refuses_typed_at_the_chord_pass_and_in_the_trim_walk() {
    let cache = build_fitted_cache();

    // ---- Arm 1: the CHORD pass, on a NURBS face --------------------
    //
    // The refusal is pinned to THIS EDGE, not merely to the variant.
    // `tessellate` is a whole-body call and any later lane can refuse
    // for its own reasons; an arm that admitted the fitted image would
    // then very likely still return `Err`, from somewhere downstream,
    // and a note-only assertion would read that as the door holding.
    // The edge key is what distinguishes "the chord pass refused this
    // cache" from "the body did not mesh".
    let mut body = loft_prism(Tol::witness());
    let hek = cached_half_edge_on(
        &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        |s| matches!(s, Surface::Nurbs(_)),
    );
    let fitted_edge = body.get_half_edge(hek).expect("the cached half-edge").edge;
    body.attach_pcurve(hek, cache.clone());
    match mesh::tessellate(
        &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        1e-2,
        Tol::witness(),
    ) {
        Err(TessellateError::UnsupportedCurve { edge, note }) => {
            assert!(
                note.contains("FITTED") && note.contains("UV speed bound"),
                "CHORD: the chord arm's note names the real blocker: {note}"
            );
            assert_eq!(
                edge, fitted_edge,
                "CHORD: the refusal is the FITTED cache's own edge, not a downstream \
                 lane refusing something else: {note}"
            );
        }
        other => panic!(
            "CHORD: expected the chord-pass fitted refusal on {fitted_edge:?}, got {:?}",
            other.map(|_| ())
        ),
    }

    // ---- Arm 2: the TRIM WALK, on an analytic trimmed face ---------
    let mut body = split_cylinder_half().into_body();
    let hek = cached_half_edge_on(
        &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        |s| matches!(s, Surface::Cylinder { .. }),
    );
    let fitted_edge = body.get_half_edge(hek).expect("the cached half-edge").edge;
    body.attach_pcurve(hek, cache);
    match mesh::tessellate(
        &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        1e-2,
        Tol::witness(),
    ) {
        Err(TessellateError::UnsupportedCurve { edge, note }) => {
            assert!(
                note.contains("FITTED") && note.contains("boolean layer"),
                "TRIM-WALK: the trim-walk arm's note names the real blocker: {note}"
            );
            assert_eq!(
                edge, fitted_edge,
                "TRIM-WALK: the refusal is the FITTED cache's own edge, not a \
                 downstream lane refusing something else: {note}"
            );
        }
        other => panic!(
            "TRIM-WALK: expected the trim-walk fitted refusal on {fitted_edge:?}, got {:?}",
            other.map(|_| ())
        ),
    }
}
