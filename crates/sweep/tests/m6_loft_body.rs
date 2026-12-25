//! **M6-3 Leg A acceptance: the loft/sweep BODY assembly** — shape
//! (iii)'s loft builds, is watertight, and validates tier 3 at rest
//! (described-NURBS faces pass check 1, and check 4 reads the
//! Nurbs-adjacent edges off the walls' jets, a crease classed only where
//! the walls' normal bound carries its stations across every span, a
//! tangency never), with every
//! wall boundary carrying a stored exact line-in-UV pcurve.
//!
//! The acceptance loft is a POLYLINE-profile loft (spec §3): three
//! quad sections, the middle one a trapezoid — NOT an affine image of
//! the squares (affine maps preserve parallelism; the trapezoid has a
//! non-parallel pair), so the walls are genuinely curved (v-degree 2)
//! and the R5 (iii) text's "≥3 sections, ≥1 non-affine pair" is met
//! without arcs (arc-bearing profiles skin to RATIONAL walls, whose
//! flux lane is banked — the honest partial, spec §3).

// Panicking is a test's failure mechanism (workspace lint policy).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use profile::RawLoop;
use profile::SketchPlane;
use sweep::ExtrudeSide;
use sweep::test_support::{PRISM_Z, finished, loft_prism_sections, stacked_at};
use sweep::{Section, loft_body};

/// The shape (iii) acceptance sections: squares at z = 0 and z = 2,
/// a trapezoid at z = 1 — `sweep::test_support`'s `loft_prism`
/// sections under the placement this suite's derivation assumes.
fn shape_iii_sections() -> (Vec<Section>, Vec<SketchPlane<f64>>) {
    (loft_prism_sections(), stacked_at(&PRISM_Z))
}

#[test]
fn shape_iii_loft_body_is_tier3_valid_at_rest() {
    let (sections, places) = shape_iii_sections();
    let lofted = loft_body::<f64>(
        &sections,
        &places,
        &sweep::LoftMatch::InOrder,
        2,
        Tol::witness(),
    )
    .expect("shape (iii) loft builds");
    let body = &lofted.body;
    assert_eq!(topo::validate(body), Ok(()), "tier 1");
    assert_eq!(topo::validate_closed(body), Ok(()), "tier 2 (watertight)");
    let report = topo::validate_geometric(body, Tol::witness());
    assert_eq!(report, Ok(()), "tier 3 at rest");
}

#[test]
fn loft_walls_store_exact_iso_pcurves() {
    let (sections, places) = shape_iii_sections();
    let lofted = loft_body::<f64>(
        &sections,
        &places,
        &sweep::LoftMatch::InOrder,
        2,
        Tol::witness(),
    )
    .expect("loft builds");
    let body = &lofted.body;
    // Every half-edge of a wall on its net carries a stored cache; the
    // planar faces (the caps, and the two walls whose corners keep to one
    // plane) store nothing.
    let mut wall_hes = 0usize;
    let mut cached = 0usize;
    for (he, _) in body.half_edges() {
        if body.pcurve(he).is_some() {
            cached += 1;
        }
    }
    for faces in &lofted.side_faces {
        for &f in faces.iter().flatten().flatten().flatten() {
            let face = body.get_face(f).expect("face resolves");
            if matches!(body.face_surface(f), Ok(geom::Surface::Plane { .. })) {
                continue;
            }
            let cycle = match face_outer_cycle(body, face) {
                Some(c) => c,
                None => panic!("wall outer loop resolves"),
            };
            wall_hes += cycle.len();
            for he in cycle {
                let cache = body.pcurve(he).expect("wall half-edge stores a pcurve");
                assert!(
                    matches!(cache.pcurve(), geom_brep::Pcurve::IsoLine { .. }),
                    "wall pcurves are the exact iso-line lane"
                );
                let cert = cache.certificate();
                assert!(
                    matches!(
                        cert.statement,
                        geom_brep::EnvelopeStatement::MapResidualIsoHull
                    ),
                    "iso lane statement"
                );
                assert!(cert.max_residual < 1e-9, "sampled residual in metres");
                assert!(cert.envelope < 1e-9, "sup envelope in metres");
            }
        }
    }
    assert_eq!(wall_hes, 8, "two walls of four edges keep their nets");
    assert_eq!(
        cached, wall_hes,
        "exactly the net walls' half-edges store caches"
    );
}

fn face_outer_cycle(body: &topo::Body<f64>, face: &topo::Face) -> Option<Vec<topo::HalfEdgeKey>> {
    let lp = body.get_loop(face.outer)?;
    let topo::LoopBoundary::Cycle { first } = lp.boundary else {
        return None;
    };
    body.loop_cycle(first)
}

/// **The derived closed-form volume** (the corpus `loft_prism`
/// module docs carry the same derivation): the degree-2 skin through
/// equal end sections has corner paths `P(v) = S + λ(v)·D` with
/// `λ = 4v(1−v)` and `z = 2v` exactly; each slice is a trapezoid of
/// area `4 + 2dλ` with `d = 0.375`, so
/// `V = 2·∫₀¹ (4 + 0.75·λ) dv = 8 + 0.75·(4/3)·? = 9 m³` exactly
/// (`∫₀¹ λ = 2/3`; `2·(4 + 0.75·2/3·…)` — spelled out: 2·4 = 8 plus
/// 2·(2d)·(2/3) = 8d/3·… with d = 0.375 gives exactly 1). The
/// certified enclosure must BRACKET it, and tightly.
#[test]
fn shape_iii_volume_matches_the_derived_closed_form() {
    let (sections, places) = shape_iii_sections();
    let lofted = loft_body::<f64>(
        &sections,
        &places,
        &sweep::LoftMatch::InOrder,
        2,
        Tol::witness(),
    )
    .expect("loft builds");
    let m = topo::mass_properties(
        &lofted.body,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect("mass properties");
    let exact = 9.0;
    assert!(
        (m.enclosure.volume - exact).abs() <= m.enclosure.volume_pad + 1e-9,
        "volume {} ± {} must bracket the derived {exact}",
        m.enclosure.volume,
        m.enclosure.volume_pad
    );
    assert!(
        m.enclosure.volume_pad < 1e-6,
        "the exact per-span lane is tight, pad = {}",
        m.enclosure.volume_pad
    );
    // The caps' closed forms contribute pad-free; the walls' area is
    // an honest enclosure — positive, and NARROW. Positivity and
    // containment are both monotone in the degrading direction, so a
    // ceiling is the only thing that reports a widening.
    //
    // This lane's pad is RESOLUTION-driven, not tolerance-driven — the
    // patch area rule is O(h) at a fixed cell count per knot span, and
    // the enclosure is built once, BEFORE the refinement rounds — so
    // the measured half-width of 0.3425 m² (a bracket 0.6850 m² wide, on
    // a 25.37 m² surface) is identical at every ε CI runs and on
    // `Interval`. The ceiling is 1.17x that half-width.
    //
    // Halving the cell count gives 0.6195 m², a factor of **1.81, not
    // 2**: the area rule intersects its padded midpoint with the cell
    // hull, and at the coarse resolution the hull is what binds on
    // some cells, so the O(h) doubling is an upper bound on how fast
    // this pad grows rather than an identity. The ceiling reds on that
    // halving, which is the property this row is for.
    //
    // The contrast is the point: this same body's certified VOLUME
    // half-width is 1.1e-13 m³. The flux lane refines to machine
    // precision; the area lane stays at whatever its fixed resolution
    // bought. Nothing in the kernel METERS it — by ruling, not by
    // omission (S-CERT Q1) — but `props/quad/`'s A2 gauge asserts a
    // generous outer ceiling on it. Widening every face's bracket by a
    // common factor reds THIS row at 1.17x and trips that assert two
    // and a half orders further out: the acceptance row is the tight
    // meter, the assert is the tripwire outside it, and neither
    // substitutes for the other. The tripwire's own figures are not
    // restated here — `props/quad/area.rs`'s `area_gauge_ok` is their one
    // home, and every restatement of them has gone stale once already.
    //
    // Spelled as a bare absolute because this loft has no closed-form
    // area to scale to (its walls are degree-2 skins); the cut-cylinder
    // rows in `m5_pr11_quad_props.rs` scale to theirs. The tree spells
    // this kind of ceiling four ways and unifying them is not this
    // row's job.
    assert!(m.enclosure.surface_area > 0.0);
    assert!(
        m.enclosure.area_pad < 0.4,
        "the walls' area half-width is {} m² (surface area {} m²)",
        m.enclosure.area_pad,
        m.enclosure.surface_area
    );
}

/// **The cut-loft row (M6-3 §7):** a boolean against the loft body
/// builds, never a silent skip and never a wrong body. The join reads the
/// cutter's planes against the loft's spline walls on their section
/// value, and the inside/outside test crosses the walls
/// (`geom_brep::curve_face::line_patch`): the cut validates, and its
/// volume is the loft's less the part the cutter takes.
#[test]
fn the_cut_loft_builds_and_takes_the_cutters_part() {
    let t = Tol::witness();
    let (sections, places) = shape_iii_sections();
    let loft = loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, 2, t)
        .expect("loft builds")
        .body;
    let cutter = {
        use geom_core::Point2;
        use profile::{Profile, ProfileLoop, SketchPlane};
        let lp = ProfileLoop::polygon([
            Point2::new(0.0, -2.0),
            Point2::new(2.0, -2.0),
            Point2::new(2.0, 2.0),
            Point2::new(0.0, 2.0),
        ]);
        let vp = Profile::new(SketchPlane::xy(), vec![lp])
            .validate(t)
            .unwrap();
        sweep::extrude(
            &vp,
            sweep::Extrusion::Distance {
                depth: 3.0,
                side: ExtrudeSide::Along,
            },
            t,
        )
        .unwrap()
        .body
    };
    let loft = finished("the loft", loft, t);
    let cutter = finished("the cutter", cutter, t);
    let volume = |b: &topo::AtRestBody<f64>| {
        topo::mass_properties(b, t, topo::test_support::pinned_resolution(t))
            .expect("the body measures")
            .met()
            .expect("the measure settles")
            .volume
    };
    let built = |r: Result<topo::BooleanResult<f64>, topo::BooleanError>, what: &str| {
        let r = r.unwrap_or_else(|e| panic!("{what} builds: {e:?}"));
        let b = r
            .body()
            .unwrap_or_else(|| panic!("{what} is not empty"))
            .body
            .clone();
        assert_eq!(topo::validate_geometric(&b, t), Ok(()), "{what}: tier 3");
        volume(&b)
    };
    let cut = built(topo::subtract(&loft, &cutter, t), "loft ∖ cutter");
    let taken = built(topo::intersect(&loft, &cutter, t), "loft ∩ cutter");
    let whole = volume(&loft);
    assert!(
        (cut + taken - whole).abs() < 1e-9 && taken > 0.0 && cut > 0.0,
        "the cut and the part it takes make the loft: {cut} + {taken} against {whole}"
    );
    // In closed form: the prism is 9 m³ and mirror-symmetric in `x`
    // (its sections are), and the cutter holds all of it on `x ≥ 0`.
    assert!(
        (whole - 9.0).abs() < 1e-9 && (taken - 4.5).abs() < 1e-9 && (cut - 4.5).abs() < 1e-9,
        "{whole}, ∩ {taken} and ∖ {cut} against 9, 4.5 and 4.5"
    );
}

/// **§9.3 interval rows:** the loft assembles at the INTERVAL scalar,
/// tier-3 green (the iso lane's hull bounds and the two flips at a
/// genuinely enclosure-valued scalar), and the certified volume
/// ENCLOSURE brackets the derived 9 m³ — asserted enclosure-style,
/// never by equality.
mod certified {
    use geom_core::interval::Interval;

    use super::*;

    #[test]
    fn the_loft_body_certifies_and_encloses_nine_at_interval() {
        let (sections, places) = shape_iii_sections();
        let lofted = loft_body::<Interval>(
            &sweep::test_support::lift_sections::<Interval>(&sections),
            &sweep::test_support::lift_places::<Interval>(&places, geom_core::Tol::witness()),
            &sweep::LoftMatch::InOrder,
            2,
            Tol::witness(),
        )
        .expect("the loft builds at Interval");
        assert_eq!(
            topo::validate_geometric(&lofted.body, Tol::witness()),
            Ok(()),
            "tier 3"
        );
        let m = topo::mass_properties(
            &topo::test_support::finished(
                "the measured body",
                topo::Body::clone(&lofted.body),
                Tol::witness(),
            ),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .expect("mass properties");
        let (lo, hi) = (
            geom_core::test_support::RawEnds::lo(m.enclosure.volume)
                - geom_core::test_support::RawEnds::hi(m.enclosure.volume_pad),
            geom_core::test_support::RawEnds::hi(m.enclosure.volume)
                + geom_core::test_support::RawEnds::hi(m.enclosure.volume_pad),
        );
        assert!(lo <= 9.0 && 9.0 <= hi, "9 ∈ [{lo}, {hi}]");
        // The same two ceilings the f64 row carries, against the same
        // measured half-widths — this row folds the pads into the
        // bracket, so without them any widening of either makes it
        // easier, and it is the only row that reads this body at
        // `Interval`. Both pads come out bit-identical to the f64
        // lane's, so the constants are shared deliberately.
        let (vpad, apad) = (
            geom_core::test_support::RawEnds::hi(m.enclosure.volume_pad),
            geom_core::test_support::RawEnds::hi(m.enclosure.area_pad),
        );
        assert!(
            vpad < 1e-6,
            "the exact per-span lane is tight, pad = {vpad}"
        );
        assert!(
            apad < 0.4,
            "the walls' area half-width is {apad} m² at Interval"
        );
    }
}
