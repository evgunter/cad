//! **BLEND-14 review probes (lane r1)** — rows the unit's suite
//! (`contact_edge_must_carry.rs`) does not hold, each an ordinary test
//! the fix pass may adopt.
//!
//! What they draw, beyond the unit's rows:
//!
//! - the in-band verdict reached through the OTHER door the surgery
//!   has — the closed rim's annulus band (`ContactCarrier::Exact`, a
//!   full-period circle whose extent is the carrier diameter), on a
//!   SPHERE support of the band's own convexity: a sphere zone's
//!   equator at `R/r = 10`, scaled so the sphere side's
//!   `(1/r − 1/R)·r²/2` sits at `0.945·Kε` while the plane side's `r/2`
//!   and the headroom are definite — and BOTH clauses of the recourse
//!   followed on that support (enlarge toward `R/2`; scale the feature);
//! - the screened ratio (`R/r = 1.1`) scaled until the clearance
//!   screen's own margin would sit in the band: the mill refuses the
//!   body first (the flat's belly graze in band), so "a definite
//!   negative whatever the scale" is a claim about the screen at
//!   ordinary scale, and the family is unreachable either way;
//! - the D-bore's concave crease through the extrude door, requested
//!   alone: its end vertices sit on a RING of each cap (asserted), and
//!   the ruled band carves it there;
//! - the corner ball's own arcs on a SLIM WEDGE (the skewed cavity of
//!   `blend4_r1_probes`): levered at the faces' extent the arc's margin
//!   is the radius's, so the skews that put an arc levered at its own
//!   length in band or under it build determinate;
//! - the K cost on the die (48 contact edges, corner arcs included):
//!   `48 × 2 × 7` samples of `geom_brep::WedgeRead::SecondOrder` beside the door's
//!   finish, under `probe`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::SurfaceKind;
use geom_brep::EdgeDescription;
use geom_core::{Band, ErrorTextReading, Point2, Tol};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::ExtrudeSide;
use sweep::Revolution;
use sweep::blend::{
    BlendDecision, BlendError, BlendRefusal, BlendSite, FILLET3_CONTACT_RECOURSE, Filleted,
    fillet_edges,
};
use sweep::test_support::{revolved_about_y, rod_upper_crease, rod_with_flat_at};
use sweep::{Extrusion, extrude};
use topo::query::{self, SurfaceKindSet};
use topo::{Body, EdgeKey};

use crate::common::cavity::skewed_cavity_edges;
use crate::common::contact_edges::intrinsic_edges;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).expect("the run's linear band")
}

/// The typed in-band refusal of the must-carry rule, or a panic naming
/// what came instead; returns the deciding station's margin.
fn contact_in_band_margin(result: Result<Filleted<f64>, BlendRefusal>, what: &str) -> f64 {
    match result {
        Ok(out) => panic!(
            "{what}: built, storing {} intrinsic tangencies, where the rule reads in band",
            intrinsic_edges(&out.body)
        ),
        Err(BlendRefusal { error, .. }) => {
            let BlendError::Escalated {
                site: BlendSite::Link { .. },
                decision: BlendDecision::ContactSecondOrder,
                source,
            } = &error
            else {
                panic!(
                    "{what}: refused, but not as the rule's in-band escalation: {error_at}",
                    error_at = error.render(geom_brep::recourse::Reading::Build)
                );
            };
            assert_eq!(
                source.predicate,
                Some(geom_brep::WedgeRead::SecondOrder.erased()),
                "{what}"
            );
            let ErrorTextReading::Value(m) = source.margin.diagnostic_f64_for_error_text() else {
                panic!("{what}: the deciding station's margin is a value, got {source:?}");
            };
            let b = band();
            assert!(
                m > b.zero() && m < b.escalate(),
                "{what}: the escalated margin {m:e} lies strictly inside ({:e}, {:e})",
                b.zero(),
                b.escalate()
            );
            assert!(
                error
                    .render(geom_brep::recourse::Reading::Build)
                    .contains(FILLET3_CONTACT_RECOURSE),
                "{what}: the refusal carries the contact recourse.\n  got: {error_at}",
                error_at = error.render(geom_brep::recourse::Reading::Build)
            );
            m
        }
    }
}

// ---------------------------------------------------------------
// The annulus door: a sphere support of the band's own convexity.
// ---------------------------------------------------------------

/// **A sphere zone on a flat base annulus**, of sphere radius `big_r`:
/// the base `(0.2R, 0) → (R, 0)`, a 60° arc of the sphere up from the
/// equator, and a top annulus back to the on-axis bore at `0.2R` —
/// the dome's shape with an arc whose sagitta (`0.13·R`) and whose
/// top segment (`0.3·R`) stay definite at a few `K·ε`, where the
/// dome fixture's own 45° arc escalates `profile::Gate::SegmentStraightness`.
fn sphere_zone_on_base(big_r: f64) -> Body<f64> {
    let (c, s) = (60f64.to_radians().cos(), 60f64.to_radians().sin());
    let bulge = (60f64.to_radians() / 4.0).tan();
    revolved_about_y(
        vec![
            (Point2::new(0.2 * big_r, 0.0), 0.0),
            (Point2::new(big_r, 0.0), bulge),
            (Point2::new(big_r * c, big_r * s), 0.0),
            (Point2::new(0.2 * big_r, big_r * s), 0.0),
        ],
        Revolution::Full,
        tol(),
    )
}

/// The zone's equator — its ONE plane–sphere rim of the larger radius
/// (the top rim is the other plane–sphere circle).
fn equator(body: &Body<f64>) -> EdgeKey {
    let mut rims: Vec<(f64, EdgeKey)> = query::all_edges(body)
        .into_iter()
        .filter(|&k| {
            query::edge_adjacent_matches(
                body,
                k,
                SurfaceKindSet::just(SurfaceKind::Plane),
                SurfaceKindSet::just(SurfaceKind::Sphere),
            )
        })
        .map(|k| {
            let c = body
                .get_curve_geom(body.get_edge(k).unwrap().curve)
                .and_then(|g| g.certified())
                .expect("a certified rim");
            let geom::Curve3::Circle(conic_k) = *c.carrier() else {
                panic!("a rim is a circle");
            };
            let radius = conic_k.radius();
            (radius, k)
        })
        .collect();
    assert_eq!(rims.len(), 2, "the zone's two plane–sphere rims");
    rims.sort_by(|a, b| a.0.total_cmp(&b.0));
    rims[1].1
}

/// The difference branch's closed form on a sphere support.
fn sphere_side_margin(r: f64, big_r: f64) -> f64 {
    (1.0 / r - 1.0 / big_r) * r * r * 0.5
}

/// **A sphere-supported rim scaled into the band's octave refuses
/// typed at the annulus door, and both clauses of the recourse are
/// followable on it.** `R/r = 10`, `r = 2.1·Kε`: the sphere-side contact
/// edge's margin `(1 − 1/10)·r/2 = 0.945·Kε` is in band while the plane
/// side's `r/2 = 1.05·Kε` and the headroom `(1 − 1/10)·r = 1.9·Kε` are
/// definite. Then: "enlarge the radius toward `R/2`" — `r' = 0.3·R`
/// reads `0.105·R = 2.2·Kε`, definite, and builds with both contact
/// edges intrinsic (the peak itself is NOT reachable on a plane–sphere
/// rim: at `r = 0.4·R` the spine's own regularity margin
/// `(1 − r/ρ_spine)·r` is already in band, and at `R/2` the ball's
/// centre sits on the axis); and "blend a larger feature" — the zone
/// and its blend scaled by two build the same way.
#[test]
fn r1_a_sphere_supported_rim_in_the_octave_refuses_typed_at_the_annulus_door() {
    let b = band();
    let r = 2.1 * b.escalate();
    let big_r = 10.0 * r;
    let body = sphere_zone_on_base(big_r);
    let rim = equator(&body);
    let m = contact_in_band_margin(
        fillet_edges(
            &sweep::test_support::at_rest(&body, tol()),
            &[rim],
            r,
            tol(),
        ),
        "the zone's equator at R/r = 10, r = 2.1·Kε",
    );
    let predicted = sphere_side_margin(r, big_r);
    assert!(
        ((m - predicted) / predicted).abs() < 1e-6,
        "the deciding station reads the closed form: {m:e} vs {predicted:e}"
    );
    // Clause one, on the sphere support: enlarge toward R/2.
    let r1 = 0.3 * big_r;
    assert!(sphere_side_margin(r1, big_r) > b.escalate());
    let out = fillet_edges(
        &sweep::test_support::at_rest(&body, tol()),
        &[rim],
        r1,
        tol(),
    )
    .unwrap_or_else(|e| {
        panic!(
            "the zone at r = 0.3·R builds: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    });
    assert_eq!(
        intrinsic_edges(&out.body),
        2,
        "both contact edges intrinsic"
    );
    // Clause two: twice the feature.
    let body = sphere_zone_on_base(2.0 * big_r);
    let rim = equator(&body);
    let out = fillet_edges(
        &sweep::test_support::at_rest(&body, tol()),
        &[rim],
        2.0 * r,
        tol(),
    )
    .unwrap_or_else(|e| {
        panic!(
            "the zone at twice the scale builds: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    });
    assert_eq!(
        intrinsic_edges(&out.body),
        2,
        "both contact edges intrinsic"
    );
}

// ---------------------------------------------------------------
// The ruled door: the screened ratio, scaled.
// ---------------------------------------------------------------

/// **The screened ratio cannot be scaled into the band at all.** At
/// `R/r = 1.1` the clearance screen's margin is `≈ −0.27·r` (the unit
/// measured `−2.717e-2` at `r = 0.1`), so a member whose screen reading
/// would sit in the band has `r ≈ 1.8·Kε` — and there the mill refuses
/// first: the flat grazes the cylinder at `R − r = 0.1·r`, in band, and
/// the boolean's glue door escalates the plane×cylinder tangency it
/// cannot decide (`geom_brep::SectionPoseRead::PlaneCylinderGap`). The family is out of the rule's reach
/// at every scale, but the unit's "definite negative whatever the
/// scale" describes the screen at ordinary scale only: at this one the
/// body is not buildable.
#[test]
fn r1_the_screened_ratio_scaled_into_the_band_is_refused_at_the_mill() {
    let b = band();
    let r = 0.5 * b.escalate() / 0.2717;
    match rod_with_flat_at(1.1 * r, r, 10.0 * r, 2.2 * r, tol()) {
        Err(text) => assert!(
            text.contains(geom_brep::SectionPoseRead::PlaneCylinderGap.erased()),
            "the mill escalates the belly graze at the glue door: {text}"
        ),
        Ok(body) => {
            let crease = rod_upper_crease(&body);
            panic!(
                "the rod mills at this scale; the door then says {:?}",
                fillet_edges(
                    &sweep::test_support::at_rest(&body, tol()),
                    &[crease],
                    r,
                    tol()
                )
                .err()
            );
        }
    }
}

// ---------------------------------------------------------------
// A D-bore's crease at the ruled door.
// ---------------------------------------------------------------

/// A block `[−1, 1]² × [0, len]` with a D-shaped through-hole of
/// radius `big_r` and flat at `x = flat`, as one profile with a ring.
fn block_with_d_bore(big_r: f64, flat: f64, len: f64) -> Body<f64> {
    let block = bulge_loop(
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .into_iter()
            .map(|(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
    );
    let y = (big_r * big_r - flat * flat).sqrt();
    let theta = 2.0 * (core::f64::consts::PI - y.atan2(flat));
    let bulge = (theta / 4.0).tan();
    let hole = bulge_loop(vec![
        (Point2::new(flat, y), bulge),
        (Point2::new(flat, -y), 0.0),
    ]);
    let profile = Profile::new(SketchPlane::xy(), vec![block, hole])
        .validate(tol())
        .expect("the D-bore profile validates");
    extrude(
        &profile,
        Extrusion::Distance {
            depth: len,
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .expect("the D-bore extrudes")
    .body
    .into_body()
}

/// **The D-bore's concave crease carves in its caps' RINGS**, requested
/// alone, at `R/r = 2`. The crease's two end vertices each lie on a
/// loop that is a ring of a face that is not one of the crease's
/// supports — the cap — and `chord_site` hangs the cut-off arc in
/// whichever of the cap's cycles carries the old vertex, so the one
/// band carves: one band face, the census delta of one cut-off band,
/// tier 3.
#[test]
fn r1_the_d_bore_crease_carves_in_its_caps_ring() {
    let body = block_with_d_bore(0.2, 0.1, 1.0);
    topo::validate(&body).expect("the D-bored block holds together");
    let crease = rod_upper_crease(&body);
    let e = body.get_edge(crease).unwrap();
    let supports = [
        body.get_loop(body.get_half_edge(e.he_plus).unwrap().parent_loop)
            .unwrap()
            .face,
        body.get_loop(body.get_half_edge(e.he_minus).unwrap().parent_loop)
            .unwrap()
            .face,
    ];
    let (start, end) = body.edge_vertices(crease).unwrap();
    for v in [start, end] {
        let on_a_cap_ring = body.half_edges().any(|(_, h)| {
            if h.start != v {
                return false;
            }
            let l = h.parent_loop;
            let f = body.get_loop(l).unwrap().face;
            !supports.contains(&f) && body.get_face(f).unwrap().rings.contains(&l)
        });
        assert!(
            on_a_cap_ring,
            "the crease's end {v:?} sits on a ring of its cap"
        );
    }
    let out = fillet_edges(
        &sweep::test_support::at_rest(&body, tol()),
        &[crease],
        0.1,
        tol(),
    )
    .unwrap_or_else(|e| {
        panic!(
            "the D-bore's crease carves, got {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    });
    assert_eq!(out.blend_faces.len(), 1, "one band");
    let census = |b: &Body<f64>| (b.vertices().count(), b.edges().count(), b.faces().count());
    let (v0, e0, f0) = census(&body);
    assert_eq!(
        census(&out.body),
        (v0 + 2, e0 + 3, f0 + 1),
        "the census delta of one cut-off band"
    );
    topo::validate_geometric(&out.body, tol()).expect("the carved D-bore is tier-3 valid");
    // Cut off IN each cap's ring: the chord's and the arc's surviving
    // pieces plus the one cut-off arc, three edges per ring.
    let ring_edges: Vec<usize> = out
        .body
        .faces()
        .flat_map(|(_, f)| f.rings.clone())
        .map(|lp| {
            out.body
                .half_edges()
                .filter(|(_, h)| h.parent_loop == lp)
                .count()
        })
        .collect();
    assert_eq!(ring_edges, [3, 3], "each cap's ring gains the cut-off arc");
    // The concave band adds back what the same ball rolling inside the
    // D-rod removes: `ΔV = +A·L` for the one crease.
    let vol = |b: &Body<f64>| {
        topo::test_support::pinned_volume(
            "closed-form props",
            &topo::test_support::finished("the measured body", topo::Body::clone(b), tol()),
            tol(),
        )
        .volume
    };
    let dv = vol(&out.body) - vol(&body);
    let a = sweep::test_support::rod_section_cut(0.2, 0.1, 0.1);
    assert!((dv - a).abs() < 1e-12, "ΔV = +A·L: measured {dv} vs {a}");
}

// ---------------------------------------------------------------
// The K cost on the die.
// ---------------------------------------------------------------

/// **The die's 48 contact edges — 24 trimlines and 24 corner arcs —
/// each spend the schedule's interior once in the rule and once in
/// the certificate**: `48 × 2 × 7` samples of `geom_brep::WedgeRead::SecondOrder`
/// beside the door's finish (`finish_spend`, the same again), and
/// nothing else on the carve samples that predicate.
#[cfg(feature = "probe")]
#[test]
fn r1_the_die_spends_the_rules_stations_once_per_contact_edge_beside_the_certificates() {
    use geom_brep::CERT_SAMPLES;
    use geom_core::k_stats::{self, Probe};
    let interior = usize::try_from(CERT_SAMPLES - 2).expect("a small count");
    // The unit die through the extrude door at the `Probe` scalar.
    let p = |x: f64, y: f64| (Point2::new(Probe(x), Probe(y)), Probe(0.0));
    let square = bulge_loop(vec![p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)]);
    let profile = Profile::new(SketchPlane::<Probe>::xy(), vec![square])
        .validate(tol())
        .expect("the die's profile validates");
    let die: Body<Probe> = extrude(
        &profile,
        Extrusion::Distance {
            depth: Probe(1.0),
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .expect("the die extrudes")
    .body
    .into_body();
    let edges = query::all_edges(&die);
    k_stats::start_recording();
    let out = fillet_edges(
        &sweep::test_support::at_rest(&die, tol()),
        &edges,
        Probe(0.15),
        tol(),
    )
    .unwrap_or_else(|e| {
        panic!(
            "the die carves: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    });
    let spent = k_stats::take_samples()
        .iter()
        .filter(|s| s.predicate == geom_brep::WedgeRead::SecondOrder.erased())
        .count();
    let contact = intrinsic_edges(&out.body);
    assert_eq!(contact, 48, "the die's 24 trimlines and 24 corner arcs");
    let finish = crate::contact_edge_must_carry::finish_spend(
        &out.body,
        geom_brep::WedgeRead::SecondOrder.erased(),
        tol(),
    );
    assert_eq!(
        finish,
        contact * 2 * interior,
        "the door's finish reads each contact edge's stations twice more: tier 2's edge wedge and tier 3's recertification"
    );
    assert_eq!(spent - finish, contact * 2 * interior);
}

// ---------------------------------------------------------------
// The corner ball's own arcs on a slim wedge: the EXTENT lever.
// ---------------------------------------------------------------

/// Edges of a carved body stored as a non-seam chart image (a boolean's
/// rims among them): a whole-body count.
fn chart_contact_edges(body: &Body<f64>) -> usize {
    body.edges()
        .filter(|(_, e)| {
            matches!(
                body.get_curve_geom(e.curve)
                    .and_then(|g| g.certified())
                    .map(|c| c.description()),
                Some(EdgeDescription::Chart(c)) if !c.wrap
            )
        })
        .count()
}

/// Edges of a carved body storing the conventional pair (`OnPair`) —
/// the rule's UNDER-DETERMINED description: a whole-body count.
fn pair_edges(body: &Body<f64>) -> usize {
    body.edges()
        .filter(|(_, e)| {
            matches!(
                body.get_curve_geom(e.curve)
                    .and_then(|g| g.certified())
                    .map(|c| c.description()),
                Some(EdgeDescription::OnPair { .. })
            )
        })
        .count()
}

/// **The corner ball's arcs on a slim wedge are determinate.** At a
/// wedge of skew `θ` the corner arc between the band and the ball is
/// `r·θ` long, and levered at that length its margin would be
/// `2r·sin²(θ/2) ≈ θ²·r/2`. The rule levers it at the faces' extent
/// (`topo::wedge_reach`): the band runs the wedge's length, so the arm
/// is the radius and the margin `r/2`, definite. At the skews where the
/// arc's own length put the margin at `0.75·Kε` and at `0.5·ε` the
/// request builds, tier-3 valid, with every one of the 48 contact
/// edges the intrinsic tangency (the vent's two chart edges are the
/// boolean's). The radius is `8.7e-5` on the 4 m block at the default
/// ε, the WHOLE fixture scaled with `ε` across the rows. The arc's
/// in-band and under-determined verdicts these poses reached have no
/// row now (`work/hone/the-arms-the-faces-lever-left-without-a-row.md`).
#[test]
fn r1_a_slim_wedges_corner_arcs_are_the_intrinsic_tangency() {
    let b = band();
    let scale = b.zero() / 1e-9;
    if scale > 1e2 {
        test_utils::vacuity::stood_down(
            "eps above 1e-7",
            "the skewed cavity scales with eps, and past 1e-7 it leaves the session box",
        );
        return;
    }
    let r = 8.7e-5 * scale;
    for theta in [(1.5 * b.escalate() / r).sqrt(), (b.zero() / r).sqrt()] {
        let (body, edges) = skewed_cavity_edges(theta, scale);
        let out = fillet_edges(
            &sweep::test_support::at_rest(&body, tol()),
            &edges,
            r,
            tol(),
        )
        .unwrap_or_else(|e| {
            panic!(
                "the skew at θ = {theta:e} builds: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
        assert_eq!(
            topo::validate_geometric(&out.body, tol()),
            Ok(()),
            "θ = {theta:e}: the carve is tier-3 valid"
        );
        assert_eq!(
            (
                intrinsic_edges(&out.body),
                pair_edges(&out.body),
                chart_contact_edges(&out.body)
            ),
            (48, 0, 2),
            "θ = {theta:e}: every contact edge is the intrinsic tangency"
        );
    }
}
