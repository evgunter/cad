//! BLEND-2 (#935) review probes — unique-signal attacks on PR #1268's
//! load-bearing claims, driven as an OUTSIDE CONSUMER through the
//! `pncad` facade (no `sweep` internals, no `test_support` selectors).
//!
//! Review-lane only; not part of the PR under review. The fixture is a
//! new one on purpose — a four-rim annular vase whose sharing chains
//! one wall further than anything the PR rows use.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use demo_tour::booleans::at_rest;
use pncad::authoring::{p2, validated};
use pncad::geom_core::{Point2, Point3, Tol, Vec2};
use pncad::prelude::{ArcSweep, BlendError, Center, ConstructedLoop, Open, SketchPlane, Start};
use pncad::prelude::{fillet_edges, mass_properties, subtract, validate_geometric};
use pncad::sweep::blend::{BlendRefusal, FILLET3_CLEARANCE_SPLIT_RECOURSE, what_builds};
use pncad::sweep::{Revolution, RevolveAxis, revolve};
use pncad::topo::{AtRestBody, Body, EdgeKey, SolidContainment};

use crate::common::revolved_rims::{Rims, revolved_about_y};

fn tol() -> Tol {
    Tol::witness()
}

/// A bored vase: base annulus, lower cylinder, conical waist, upper
/// cylinder, top annulus, bore. FOUR closed latitude rims, and every
/// consecutive pair shares the wall between them — a sharing chain one
/// link longer than the PR's lantern triple.
fn vase() -> (Body<f64>, Rims) {
    let t = tol();
    let meridian: ConstructedLoop<f64> = Open
        .at(Point2::new(0.25, 0.0))
        .line_to(Point2::new(0.8, 0.0), t)
        .expect("base annulus")
        .line_to(Point2::new(1.0, 0.6), t)
        .expect("the flaring cone")
        .line_to(Point2::new(1.0, 1.2), t)
        .expect("the belly cylinder")
        .line_to(Point2::new(0.7, 1.8), t)
        .expect("the tapering cone")
        .line_to(Point2::new(0.25, 1.8), t)
        .expect("top annulus")
        .line_to(Start, t)
        .expect("the bore closes")
        .into();
    revolved_about_y(vec![meridian], t)
}

/// [`vase`]'s four rims bottom to top, by meridian vertex: base
/// `(0.8, 0)`, flare `(1, 0.6)`, belly top `(1, 1.2)`, taper
/// `(0.7, 1.8)`.
const VASE_RIMS: [usize; 4] = [1, 2, 3, 4];

/// A ball of radius `rad` centred at `(x, y, 0)`, authored as a
/// pole-touching revolve (one face, its equator one closed edge), finished as a
/// boolean operand.
fn ball(x: f64, y: f64, rad: f64) -> AtRestBody<f64> {
    let t = tol();
    let meridian: ConstructedLoop<f64> = Open
        .at(Point2::new(0.0, -rad))
        .arc_to(
            Center {
                c: Point2::new(0.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(0.0, rad),
            },
            t,
        )
        .expect("the half circle")
        .line_to(Start, t)
        .expect("the axis closes it")
        .into();
    let profile = validated(SketchPlane::xy(), vec![meridian], t).expect("ball meridian validates");
    let b = revolve(
        &profile,
        RevolveAxis {
            origin: p2(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        Revolution::Full,
        t,
    )
    .expect("the ball revolves")
    .body;
    let moved = pncad::prelude::transform_rigid(
        &b,
        &pncad::geom_core::RigidMotion::translation(pncad::geom_core::Vec3::new(x, y, 0.0))
            .expect("a finite translation"),
    )
    .expect("the ball moves");
    pncad::topo::finish(pncad::topo::Built::of(moved), t).expect("the ball is a finished body")
}

fn volume(body: &Body<f64>) -> f64 {
    let p = mass_properties(&at_rest(body, tol()), tol(), demo_tour::printed())
        .expect("mass properties");
    assert_eq!(p.enclosure.volume_pad, 0.0, "closed-form faces only");
    p.enclosure.volume
}

/// Whether two volumes of one construction are one sum taken in two
/// orders: equal to a few units in the last place.
fn summation_close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 4.0 * f64::EPSILON * a.abs()
}

/// What a body is made of whatever its arena keys: its faces' surfaces
/// and its vertices' points, every stored number to its digits, each
/// list sorted.
fn makeup(body: &Body<f64>) -> (Vec<String>, Vec<String>) {
    let sorted = |mut all: Vec<String>| {
        all.sort_unstable();
        all
    };
    (
        sorted(
            body.faces()
                .map(|(fk, _)| format!("{:?}", body.face_surface(fk).expect("a live face")))
                .collect(),
        ),
        sorted(
            body.vertex_points()
                .map(|(_, p)| format!("{p:?}"))
                .collect(),
        ),
    )
}

const ROLL: f64 = 0.05;

/// **P1 — the e2e: four chained shared-wall rims in ONE call, through
/// the public facade.** The PR's longest chain is three; this is four,
/// on a fixture with no relation to the zone, the lantern or the bud.
/// One call must build every band, stay tier-3 valid, and measure the
/// volume of the sequential composition — checked in TWO
/// sequential orders (bottom-up and top-down), since the refresh runs
/// against a differently-carved body in each. The bodies store the bands
/// in different orders, so `mass_properties` adds the same terms in
/// different orders and the volumes agree as such sums do
/// ([`summation_close`]). That the bodies are one body is P2's.
#[test]
fn p1_four_chained_rims_carve_in_one_call_through_the_facade() {
    let (src, rims) = vase();
    let mut all: Vec<EdgeKey> = Vec::new();
    for v in VASE_RIMS {
        let r = rims.rim_in(&src, 0, v);
        assert_eq!(r.len(), 1, "one closed rim at vertex {v}, got {}", r.len());
        all.extend(r);
    }
    let one = fillet_edges(&finished("src", src.clone(), tol()), &all, ROLL, tol())
        .unwrap_or_else(|e| panic!("four chained rims in one call, got {e:?}"));
    assert_eq!(one.band_faces.len(), 4, "one band per rim");
    validate_geometric(&one.body, tol()).unwrap_or_else(|e| panic!("tier 3, got {e:?}"));

    let sequential = |order: &[usize]| -> f64 {
        let (mut b, rims) = vase();
        for &v in order {
            let r = rims.rim_in(&b, 0, v);
            assert_eq!(r.len(), 1, "one rim at vertex {v} before its carve");
            b = fillet_edges(&finished("b", b.clone(), tol()), &r, ROLL, tol())
                .unwrap_or_else(|e| panic!("the vertex {v} rim fillets sequentially, got {e:?}"))
                .body
                .into_body();
        }
        validate_geometric(&b, tol()).expect("sequential tier 3");
        volume(&b)
    };
    let up = sequential(&VASE_RIMS);
    let mut down = VASE_RIMS;
    down.reverse();
    let down = sequential(&down);
    let v1 = volume(&one.body);
    assert!(
        summation_close(v1, up),
        "one call == bottom-up: {v1:.17e} vs {up:.17e}"
    );
    assert!(
        summation_close(v1, down),
        "one call == top-down: {v1:.17e} vs {down:.17e}"
    );
}

/// **P2 — the one call and the sequential composition are one body under
/// different arena keys**, in both orders: the same surfaces and the same
/// vertex points to the bit, and the same census. Only the keys differ, and
/// with them the order `mass_properties` adds the faces' terms in, which is
/// all that P1 and the bud demo allow their volumes to differ by. Red would
/// mean that the volumes differ for some other reason.
#[test]
fn p2_one_call_and_sequential_are_one_body_under_different_keys() {
    let (src, rims) = vase();
    let all: Vec<EdgeKey> = VASE_RIMS
        .iter()
        .flat_map(|&v| rims.rim_in(&src, 0, v))
        .collect();
    let one =
        fillet_edges(&finished("src", src.clone(), tol()), &all, ROLL, tol()).expect("one call");
    let census = |body: &Body<f64>| {
        (
            body.vertices().count(),
            body.edges().count(),
            body.faces().count(),
        )
    };
    let mut down = VASE_RIMS;
    down.reverse();
    for (name, order) in [("bottom-up", VASE_RIMS), ("top-down", down)] {
        let (mut b, rims) = vase();
        for v in order {
            b = fillet_edges(
                &finished("b", b.clone(), tol()),
                &rims.rim_in(&b, 0, v),
                ROLL,
                tol(),
            )
            .expect("sequential")
            .body
            .into_body();
        }
        assert_eq!(
            makeup(&one.body),
            makeup(&b),
            "{name}: the same surfaces and vertex points"
        );
        assert_eq!(census(&one.body), census(&b), "{name}: the same census");
    }
}

/// **P3 — what the refusal a consumer reads at the request's boundary
/// actually says** — FLIPPED in the fix pass from the absence pin the
/// review filed (the reviewer measured that no refusal named the
/// sequential recourse; `what_builds` names it where it builds —
/// `FILLET3_CLEARANCE_SPLIT_RECOURSE`, executed followably in
/// `blend_tworims`). On THIS fixture the first refusal
/// up the radius scan is the spine fold, which is not splittable and
/// must NOT name the split — one call and the sequential composition
/// refuse identically, and the probe pins that agreement; asked what
/// builds, the refusal names the split exactly where it is cross-chain
/// and the composition built.
#[test]
fn p3_the_boundary_refusal_names_the_split_exactly_when_it_is_splittable() {
    let (src, rims) = vase();
    let all: Vec<EdgeKey> = VASE_RIMS
        .iter()
        .flat_map(|&v| rims.rim_in(&src, 0, v))
        .collect();
    // Walk up until one call refuses.
    let mut found = None;
    let mut r = 0.05f64;
    while r < 0.45 {
        if let Err(e) = fillet_edges(&finished("src", src.clone(), tol()), &all, r, tol()) {
            found = Some((r, e));
            break;
        }
        r += 0.005;
    }
    let (r, err) = found.expect("some radius refuses the one-call request");
    println!(
        "   [blend2-r1] one call refuses at r = {r}: {err_at}",
        err_at = err.render(pncad::geom_brep::recourse::Reading::Build)
    );
    // The same radius, one rim at a time.
    let (mut b, rims) = vase();
    let mut sequential_ok = true;
    for &v in &VASE_RIMS {
        match fillet_edges(
            &finished("b", b.clone(), tol()),
            &rims.rim_in(&b, 0, v),
            r,
            tol(),
        ) {
            Ok(out) => b = out.body.into_body(),
            Err(e) => {
                println!(
                    "   [blend2-r1] sequential also refuses at vertex {v}: {e_at}",
                    e_at = e.render(pncad::geom_brep::recourse::Reading::Build)
                );
                sequential_ok = false;
                break;
            }
        }
    }
    // MEASURED: the vase's binding boundary is the SPINE FOLD, a
    // per-rim fact no request split changes — both paths refuse.
    assert!(
        !sequential_ok,
        "the vase's first one-call refusal (r = {r}) is per-rim; sequential must \
         refuse it too, and a build here means the boundary moved — re-measure"
    );
    let cross_chain = matches!(
        err.error,
        BlendError::FaceClearanceUncertified {
            cross_chain: true,
            ..
        }
    );
    let text = answered(&finished("src", src, tol()), &all, r, err);
    assert_eq!(
        text.contains(FILLET3_CLEARANCE_SPLIT_RECOURSE),
        cross_chain && sequential_ok,
        "the refusal names the split exactly when it is splittable: {text}"
    );
}

/// **P4 — the mixed (ladder + annulus) support is publicly
/// reachable.** A ball subtracted into the vase's top annulus mints a
/// plane face carrying both a pip ring and a revolution-wall cycle.
/// It builds, and the body is the closed form: the vase less the half
/// ball below its top. The blend gate's mixed arm (`shared_support_gate`) is already rowed on the
/// dome-topped boss (`ring_clearance_forms`).
#[test]
fn p4_a_ball_subtracted_into_a_revolves_cap_builds_its_closed_form() {
    let vase = pncad::topo::finish(pncad::topo::Built::of(vase().0), tol())
        .expect("the vase is a finished body");
    let out = subtract(&vase, &ball(0.45, 1.8, 0.08), tol())
        .expect("a ball subtracted into the vase's top annulus builds");
    let body = &out.body().expect("material remains").body;
    validate_geometric(body, tol()).unwrap_or_else(|e| panic!("tier 3, got {e:?}"));
    let got = mass_properties(body, tol(), demo_tour::printed())
        .expect("mass properties")
        .enclosure
        .volume;
    // The vase by Pappus over its meridian, less the half ball.
    let want = 1.4135 * core::f64::consts::PI - 2.0 / 3.0 * core::f64::consts::PI * 0.08f64.powi(3);
    assert!(
        (got - want).abs() <= 1e-9,
        "the vase less the half ball: {got} against {want}"
    );
    let band = pncad::prelude::Band::linear(tol()).expect("the band");
    for (q, want) in [
        (Point3::new(0.45, 1.76, 0.0), SolidContainment::Out), // the dimple
        (Point3::new(0.45, 1.6, 0.0), SolidContainment::In),   // under it
        (Point3::new(0.6, 1.75, 0.0), SolidContainment::In),   // beside it
        (Point3::new(0.1, 1.0, 0.0), SolidContainment::Out),   // the bore
    ] {
        let got = pncad::topo::point_in_solid(body, q, band, tol())
            .unwrap_or_else(|e| panic!("point_in_solid at {q:?} refused {e:?}"));
        assert_eq!(got, want, "at {q:?}");
    }
}

/// A narrow-belly variant of the vase: the cylinder between the two
/// middle rims is only 0.12 m tall, so two bands on it set back into
/// each other well before either band is geometrically impossible.
fn pinched_vase() -> (Body<f64>, Rims) {
    let t = tol();
    let meridian: ConstructedLoop<f64> = Open
        .at(Point2::new(0.25, 0.0))
        .line_to(Point2::new(1.0, 0.0), t)
        .expect("base annulus")
        .line_to(Point2::new(1.0, 1.0), t)
        .expect("the spool wall")
        .line_to(Point2::new(0.25, 1.0), t)
        .expect("top annulus")
        .line_to(Start, t)
        .expect("the bore closes")
        .into();
    revolved_about_y(vec![meridian], t)
}

/// [`pinched_vase`]'s two belly rims, by meridian vertex: `(1, 0)` and
/// `(1, 1)`.
const BELLY_RIMS: [usize; 2] = [1, 2];

/// **P5 — the spool measurement that RECHARACTERIZED the zone's
/// r = 0.749 gap.** On this plane×cylinder spool the screen's
/// straight-line gap IS the wall's own meridian, so one call and the
/// sequential composition refuse at the IDENTICAL radius (margin
/// −2.22e-16 at r ≈ 0.5): there is NO conservative gap here. The
/// zone's gap is therefore the clearance screen's pre-existing
/// chord-vs-arc direction-conservatism surfacing on a SPHERE wall — a
/// property of the fixture's geometry, not of one-call metering. The
/// refusal met here is cross-chain and no order of the two builds, so it
/// names no split: `blend_tworims` holds the one that builds and is
/// named.
#[test]
fn p5_the_spool_refuses_identically_both_ways_and_names_no_split() {
    let (src, rims) = pinched_vase();
    let both: Vec<EdgeKey> = BELLY_RIMS
        .iter()
        .flat_map(|&v| rims.rim_in(&src, 0, v))
        .collect();
    assert_eq!(both.len(), 2, "the two belly rims");
    let mut gap = None;
    let mut first_one = None;
    let mut first_seq: Option<f64> = None;
    let mut r = 0.30f64;
    while r < 0.60 {
        let one = fillet_edges(&finished("src", src.clone(), tol()), &both, r, tol());
        let (mut b, rims) = pinched_vase();
        let mut seq_ok = true;
        for &v in &BELLY_RIMS {
            match fillet_edges(
                &finished("b", b.clone(), tol()),
                &rims.rim_in(&b, 0, v),
                r,
                tol(),
            ) {
                Ok(out) => b = out.body.into_body(),
                Err(_) => {
                    seq_ok = false;
                    break;
                }
            }
        }
        if one.is_err() && first_one.is_none() {
            first_one = Some((r, one.clone().expect_err("err")));
        }
        if !seq_ok && first_seq.is_none() {
            first_seq = Some(r);
        }
        if one.is_err() && seq_ok {
            gap = Some((r, one.expect_err("just checked")));
            break;
        }
        r += 0.001;
    }
    assert!(
        gap.is_none(),
        "the spool grew a one-call/sequential gap at {gap:?} — the screen's exactness \
         on parallel opposed features moved; re-measure the recharacterization"
    );
    let (one_r, one) = first_one.expect("the scan reaches the spool's boundary");
    let seq_r = first_seq.expect("sequential reaches the same boundary");
    assert!(
        one_r == seq_r,
        "one call and sequential refuse at the identical radius on the spool: \
         {one_r} vs {seq_r}"
    );
    assert!(
        matches!(
            one.error,
            BlendError::FaceClearanceUncertified {
                cross_chain: true,
                ..
            }
        ),
        "the premise: two chains' setbacks refuse: {one:?}"
    );
    let one_text = answered(&finished("src", src, tol()), &both, one_r, one);
    assert!(
        !one_text.contains(FILLET3_CLEARANCE_SPLIT_RECOURSE),
        "the spool's refusal names a split that no order builds: {one_text}"
    );
    println!("   [blend2-r1] spool boundary identical both ways at r = {one_r}: {one_text}");
}

/// `refused`, the fillet of `edges` at `r`, with what builds in its place
/// asked: its whole text.
fn answered(body: &AtRestBody<f64>, edges: &[EdgeKey], r: f64, refused: BlendRefusal) -> String {
    what_builds(body, edges, (r, pncad::quantity::M), refused, tol(), || {
        false
    })
    .render(pncad::geom_brep::recourse::Reading::Build)
}

/// `body` finished for a blend door, which takes finished bodies only.
fn finished(what: &str, body: Body<f64>, tol: Tol) -> AtRestBody<f64> {
    pncad::topo::finish(pncad::topo::Built::of(body), tol)
        .unwrap_or_else(|e| panic!("{what} is not a finished body: {e:?}"))
}
