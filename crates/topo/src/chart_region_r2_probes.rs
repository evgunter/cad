//! Blinded review R2 probes for M9-2 PR-1's chart-region predicate.
//! Adversarial only — nothing here ships; the module is `cfg(test)`.

use super::tests::{band, face_of, rect, sheet, uv, xy_plane, xy_plane_rotated};
use super::*;
use crate::euler::FaceSurface;
use geom_brep::Pcurve;
use geom_core::{Point3, Vec3};

// ---------------------------------------------------------------
// CLAIM 1 — the structural inventory gate
// ---------------------------------------------------------------

fn harmonic(pa: (f64, f64), pb: (f64, f64)) -> Pcurve<f64> {
    Pcurve::free_harmonic(
        Point2::new(0.0, 0.0),
        Vec2::new(pa.0, pa.1),
        Vec2::new(pb.0, pb.1),
        Vec2::new(1.0, 0.0),
    )
}

#[test]
fn probe_every_almost_zero_channel_refuses() {
    // A denormal, the smallest normal, a negative denormal, and a
    // "line-like" 1e-300 — each in each of the four channels.
    let tinies = [1e-300_f64, f64::MIN_POSITIVE, -1e-300, 5e-324, 1e-16];
    for t in tinies {
        for slot in 0..4 {
            let (mut pa, mut pb) = ((0.0, 0.0), (0.0, 0.0));
            match slot {
                0 => pa.0 = t,
                1 => pa.1 = t,
                2 => pb.0 = t,
                _ => pb.1 = t,
            }
            assert!(
                pcurve_entry(&harmonic(pa, pb), (0.0, 1.0), true, None,).is_err(),
                "channel {slot} = {t:e} must REFUSE (no scalar zero-test)"
            );
        }
    }
    // Signed structural zeros are still structural zeros.
    assert!(pcurve_entry(&harmonic((0.0, -0.0), (-0.0, 0.0)), (0.0, 1.0), true, None,).is_ok());
}

#[test]
fn probe_line_like_but_not_structurally_zero_refuses() {
    // pa alive, pl DEAD: the UV image is genuinely a straight segment
    // (u = cos t, v const) yet sinusoidally parameterized. A chord
    // read would accept it; the variant/structure gate refuses. This
    // is the conservative direction, and it is what "no scalar
    // zero-test on T" costs.
    let p = Pcurve::free_harmonic(
        Point2::new(0.0, 0.0),
        Vec2::new(1.0, 0.0),
        Vec2::new(0.0, 0.0),
        Vec2::new(0.0, 0.0),
    );
    assert!(pcurve_entry(&p, (0.0, 1.0), true, None).is_err());
    // A genuinely curved image (u sinusoid, v linear) also refuses.
    let q = Pcurve::free_harmonic(
        Point2::new(0.0, 0.0),
        Vec2::new(1.0, 0.0),
        Vec2::new(0.0, 0.0),
        Vec2::new(0.0, 1.0),
    );
    assert!(pcurve_entry(&q, (0.0, 1.0), true, None).is_err());
}

// ---------------------------------------------------------------
// CLAIM 2 — the same-chart lane
// ---------------------------------------------------------------

#[test]
fn probe_same_locus_different_chart_frame_never_certifies() {
    // Two bodies, the SAME plane locus, different chart frames
    // (u_ref x vs y): must diverge.
    let mut ba = Body::<f64>::new();
    let fa = sheet(
        &mut ba,
        0.0,
        0.0,
        2.0,
        2.0,
        FaceSurface::New {
            surface: xy_plane(),
            sense: geom_brep::FaceSense::ALONG,
        },
    );
    let mut bb = Body::<f64>::new();
    let fb = sheet(
        &mut bb,
        0.0,
        0.0,
        2.0,
        2.0,
        FaceSurface::New {
            surface: xy_plane_rotated(),
            sense: geom_brep::FaceSense::ALONG,
        },
    );
    match chart_region_overlap(&ba, fa, &bb, fb, band()) {
        Err(ChartRegionError::ChartDivergence { .. }) => {}
        other => panic!("different chart frames must diverge, got {other:?}"),
    }
    // The BIT-IDENTICAL surface across two bodies is one chart: the
    // descriptions' bits, not where they came from, are the test.
    let mut bc = Body::<f64>::new();
    let fc = sheet(
        &mut bc,
        0.0,
        0.0,
        2.0,
        2.0,
        FaceSurface::New {
            surface: xy_plane(),
            sense: geom_brep::FaceSense::ALONG,
        },
    );
    let got = chart_region_overlap(&ba, fa, &bc, fc, band());
    assert!(
        !matches!(got, Err(ChartRegionError::ChartDivergence { .. })),
        "bit-identical cross-body charts are one chart, got {got:?}"
    );
}

// ---------------------------------------------------------------
// CLAIM 3/4 — arms, dimensions, mm-vs-metre twins
// ---------------------------------------------------------------

/// Re-derived: the cone and torus arms are no longer refusals per se
/// — they are certified INF arms, and each refuses exactly at its own
/// degeneracy. The probe's claim survives in the shape that matters:
/// neither chart is ever handed a `sup` arm, and neither certifies
/// where its stretch honestly collapses.
#[test]
fn probe_cone_and_torus_arms_are_inf_side_and_refuse_at_the_degeneracy() {
    let cone = Surface::Cone {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        half_angle: geom::HalfAngle::fixture(0.4),
    };
    // Clear of the apex: the inf arm is `v_inf·sin α`, strictly under
    // the sup arm `v_sup·sin α` that the escape lane would quote.
    let (arm_u, arm_v) = arm_values(certified_arms(&cone, 1.0, 3.0, band())).unwrap();
    assert!((arm_u - 1.0 * 0.4_f64.sin()).abs() < 1e-15, "got {arm_u}");
    assert_eq!(arm_v, 1.0);
    assert!(arm_u < 3.0 * 0.4_f64.sin(), "the sup arm is the other side");
    // Straddling the apex: the azimuth extent honestly collapses.
    match arm_values(certified_arms(&cone, -1.0, 3.0, band())) {
        Err(ChartRegionError::ArmUnbounded { chart }) => assert_eq!(chart, "cone"),
        other => panic!("an apex-straddling window must refuse, got {other:?}"),
    }
    let torus = |major: f64| Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(major, 0.5, geom_core::Tol::witness()),
    };
    // A ring torus certifies `R − r` in azimuth and `r` in the
    // meridian; the degenerate one (R = r, the horn) is a sheet's data
    // now (a torus holds a ring, `geom::RingTorus`), and refuses where
    // its window reaches the cusp.
    assert_eq!(
        arm_values(certified_arms(&torus(2.0), -3.0, 3.0, band())).unwrap(),
        (1.5, 0.5)
    );
    let horn = Surface::Spindle {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        sheet: geom::SpindleSheet::fixture(0.5, 0.5, geom_core::Tol::witness()),
    };
    match arm_values(certified_arms(&horn, -3.5, 3.5, band())) {
        Err(ChartRegionError::ArmUnbounded { chart }) => assert_eq!(chart, "spindle"),
        other => panic!("a horn sheet's cusp must refuse, got {other:?}"),
    }
}

/// mm-vs-metre twin: the SAME shape at 1000× and 1/1000× scale. Every
/// row is metres, so the verdict must track the ABSOLUTE band — a
/// scale-invariant answer would prove a dimensionless (dishonest) row.
#[test]
fn probe_metre_scale_twins_move_the_verdict() {
    let w = 3e-9; // in-band at metre scale
    let run = |s: f64| {
        let a = face_of(rect(0.0, 0.0, 1.0 * s, 1.0 * s), &[]);
        let b = face_of(rect(1.0 * s - w * s, -0.3 * s, 2.0 * s, 1.3 * s), &[]);
        overlap_of_regions(&a, &b, false, band())
    };
    // Metre scale: in band ⇒ escalate.
    assert!(matches!(run(1.0), Err(ChartRegionError::Escalated(_))));
    // Millimetre-sized model (1e-3): the strip is 3e-12 m ⇒ still not
    // certifiable, and NEVER silently "Empty".
    let small = run(1e-3);
    assert!(
        !matches!(small, Ok(ChartOverlap::PositiveArea)),
        "a 3e-12 m strip must never certify: {small:?}"
    );
    println!("1e-3 scale => {small:?}");
    // Kilometre-sized model (1e3): the strip is 3e-6 m ⇒ certifies.
    assert!(matches!(run(1e3), Ok(ChartOverlap::PositiveArea)));
}

/// The band is what bites: the SAME sliver certifies under a tighter
/// band and escalates under the shipped one.
#[test]
fn probe_mutating_the_band_moves_the_sliver_row() {
    let a = face_of(rect(0.0, 0.0, 1.0, 1.0), &[]);
    let b = face_of(rect(1.0 - 3e-9, -0.3, 2.0, 1.3), &[]);
    assert!(matches!(
        overlap_of_regions(&a, &b, false, band()),
        Err(ChartRegionError::Escalated(_))
    ));
    let tight = Band::new(1e-12, 1e-11).unwrap();
    assert!(matches!(
        overlap_of_regions(&a, &b, false, tight),
        Ok(ChartOverlap::PositiveArea)
    ));
    let loose = Band::new(1e-6, 1e-5).unwrap();
    assert!(overlap_of_regions(&a, &b, false, loose).is_err());
}

/// The mean-width derivation, checked by hand on a known intersection.
#[test]
fn probe_mean_width_matches_the_hand_derivation() {
    // A = [0,1]², B = [0.9,3]×[-1,2]: intersection is 0.1 × 1.
    let a = face_of(rect(0.0, 0.0, 1.0, 1.0), &[]);
    let b = face_of(rect(0.9, -1.0, 3.0, 2.0), &[]);
    let crossings = proper_crossings(&a.outer, &b.outer, band()).unwrap();
    let pieces = intersection_pieces(&a.outer, &b.outer, &crossings, band()).unwrap();
    let (mut a2, mut p) = (0.0, 0.0);
    for pc in &pieces {
        let (x, y) = loop_measures(pc);
        a2 += x;
        p += y;
    }
    assert!((a2 - 0.2).abs() < 1e-12, "2A = 2·(0.1·1) = 0.2, got {a2}");
    assert!((p - 2.2).abs() < 1e-12, "P = 2(0.1+1) = 2.2, got {p}");
    // mean width 2A/P = 0.2/2.2 = 0.0909… — NOT the 0.1 true width, it
    // UNDER-states it. Under-stating is the safe direction.
    assert!((a2 / p - 0.090_909_090_909).abs() < 1e-9);
}

// ---------------------------------------------------------------
// CLAIM 7 — the clip walk under adversarial loops
// ---------------------------------------------------------------

#[test]
fn probe_corner_touch_and_edge_share_refuse_typed() {
    let a = face_of(rect(0.0, 0.0, 1.0, 1.0), &[]);
    // Corner-only touch.
    let corner = face_of(rect(1.0, 1.0, 2.0, 2.0), &[]);
    assert!(matches!(
        overlap_of_regions(&a, &corner, false, band()),
        Err(ChartRegionError::TouchingBoundary)
    ));
    // Full shared edge.
    let edge = face_of(rect(1.0, 0.0, 2.0, 1.0), &[]);
    assert!(matches!(
        overlap_of_regions(&a, &edge, false, band()),
        Err(ChartRegionError::TouchingBoundary)
    ));
    // Partial shared edge (offset).
    let part = face_of(rect(1.0, 0.5, 2.0, 1.5), &[]);
    assert!(matches!(
        overlap_of_regions(&a, &part, false, band()),
        Err(ChartRegionError::TouchingBoundary)
    ));
    // Contained-but-edge-flush: B shares A's left edge line.
    let flush = face_of(rect(0.0, 0.25, 0.5, 0.75), &[]);
    let got = overlap_of_regions(&a, &flush, false, band());
    println!("edge-flush containment => {got:?}");
    assert!(matches!(got, Err(ChartRegionError::TouchingBoundary)));
}

#[test]
fn probe_collinear_runs_do_not_disturb_the_walk() {
    // A's bottom edge carries three extra COLLINEAR vertices.
    let a = face_of(
        vec![
            Point2::new(0.0, 0.0),
            Point2::new(0.25, 0.0),
            Point2::new(0.5, 0.0),
            Point2::new(0.75, 0.0),
            Point2::new(1.0, 0.0),
            Point2::new(1.0, 1.0),
            Point2::new(0.0, 1.0),
        ],
        &[],
    );
    let b = face_of(rect(0.5, 0.5, 1.5, 1.5), &[]);
    assert_eq!(
        overlap_of_regions(&a, &b, false, band()).unwrap(),
        ChartOverlap::PositiveArea
    );
    let crossings = proper_crossings(&a.outer, &b.outer, band()).unwrap();
    let pieces = intersection_pieces(&a.outer, &b.outer, &crossings, band()).unwrap();
    let (a2, _) = loop_measures(&pieces[0]);
    assert!((a2 - 2.0 * 0.25).abs() < 1e-12, "2A of 0.5×0.5, got {a2}");
}

#[test]
fn probe_comb_yields_three_pieces_with_exact_area() {
    // A three-tooth comb crossed by a horizontal bar: three pieces.
    let comb = vec![
        Point2::new(0.0, 0.0),
        Point2::new(5.0, 0.0),
        Point2::new(5.0, 3.0),
        Point2::new(4.0, 3.0),
        Point2::new(4.0, 1.0),
        Point2::new(3.0, 1.0),
        Point2::new(3.0, 3.0),
        Point2::new(2.0, 3.0),
        Point2::new(2.0, 1.0),
        Point2::new(1.0, 1.0),
        Point2::new(1.0, 3.0),
        Point2::new(0.0, 3.0),
    ];
    let a = face_of(comb, &[]);
    let bar = face_of(rect(-1.0, 2.0, 6.0, 2.5), &[]);
    let crossings = proper_crossings(&a.outer, &bar.outer, band()).unwrap();
    assert_eq!(
        crossings.len(),
        12,
        "three teeth ⇒ each tooth's two walls crossed twice"
    );
    let pieces = intersection_pieces(&a.outer, &bar.outer, &crossings, band()).unwrap();
    assert_eq!(pieces.len(), 3, "three teeth ⇒ three pieces");
    let total: f64 = pieces.iter().map(|p| loop_measures(p).0).sum();
    assert!(
        (total - 2.0 * 3.0 * 0.5).abs() < 1e-12,
        "2A = 2·(3 teeth × 1 × 0.5), got {total}"
    );
    assert_eq!(
        overlap_of_regions(&a, &bar, false, band()).unwrap(),
        ChartOverlap::PositiveArea
    );
}

#[test]
fn probe_crossing_on_edge_zero_and_the_order_wrap() {
    // B's boundary crosses A's edge 0 twice, forcing the a_order wrap
    // branch of `push_between`.
    let a = face_of(rect(0.0, 0.0, 2.0, 2.0), &[]);
    let b = face_of(rect(0.5, -1.0, 1.5, 1.0), &[]);
    let crossings = proper_crossings(&a.outer, &b.outer, band()).unwrap();
    assert_eq!(crossings.len(), 2);
    assert!(crossings.iter().all(|c| c.ai == 0), "both on A's edge 0");
    let pieces = intersection_pieces(&a.outer, &b.outer, &crossings, band()).unwrap();
    assert_eq!(pieces.len(), 1);
    let (a2, _) = loop_measures(&pieces[0]);
    assert!((a2 - 2.0 * 1.0).abs() < 1e-12, "2A of 1×1, got {a2}");
}

#[test]
fn probe_ring_swallowing_the_overlap_never_answers_empty() {
    // A hole in A that dwarfs the outer intersection: the true answer
    // is empty, but "empty" is not decidable this way — must escalate.
    let a = face_of(rect(0.0, 0.0, 4.0, 4.0), &[rect(0.5, 0.5, 3.5, 3.5)]);
    let b = face_of(rect(1.0, 1.0, 2.0, 2.0), &[]);
    let got = overlap_of_regions(&a, &b, false, band());
    println!("hole-swallowed overlap => {got:?}");
    assert!(matches!(got, Err(ChartRegionError::Escalated(_))));
}

#[test]
fn a_near_copy_is_matched_under_any_rotation() {
    let a = face_of(rect(0.0, 0.0, 1.0, 1.0), &[]);
    // Same cycle, rotated start vertex.
    let b = face_of(
        vec![
            Point2::new(1.0, 0.0),
            Point2::new(1.0, 1.0),
            Point2::new(0.0, 1.0),
            Point2::new(0.0, 0.0),
        ],
        &[],
    );
    assert_eq!(
        overlap_of_regions(&a, &b, false, band()).unwrap(),
        ChartOverlap::PositiveArea
    );
    // One coordinate an ulp off, and one half the band's zero off. Red
    // where the match is read by bits.
    for x1 in [
        f64::from_bits(1.0_f64.to_bits() + 1),
        1.0 + 0.5 * band().zero(),
    ] {
        let c = face_of(rect(0.0, 0.0, x1, 1.0), &[]);
        assert_eq!(
            overlap_of_regions(&a, &c, false, band()),
            Ok(ChartOverlap::PositiveArea)
        );
    }
    // Three zeros off, in band: no match, and the walk cannot serve it.
    let c = face_of(rect(0.0, 0.0, 1.0 + 3.0 * band().zero(), 1.0), &[]);
    let got = overlap_of_regions(&a, &c, false, band());
    assert!(
        matches!(
            got,
            Err(ChartRegionError::Escalated(_) | ChartRegionError::TouchingBoundary)
        ),
        "{got:?}"
    );
}

/// **The matched area pays for the gap.** A strip `1.05` escalations
/// wide against its copy `0.9` zeros along: the strip's own mean width is
/// past the band, and less the gap it is in it, so the pair refuses on
/// the area. Red where the nominal area is read.
#[test]
fn a_matched_regions_area_is_read_less_the_gap() {
    let width = 1.05 * band().escalate();
    let a = face_of(rect(0.0, 0.0, 1.0, width), &[]);
    let gap = 0.9 * band().zero();
    let b = face_of(rect(gap, 0.0, 1.0 + gap, width), &[]);
    assert_eq!(
        overlap_of_regions(&a, &a, false, band()),
        Ok(ChartOverlap::PositiveArea),
        "with no gap the strip is past the band"
    );
    let got = overlap_of_regions(&a, &b, false, band());
    assert!(
        matches!(got, Err(ChartRegionError::Escalated(d)) if d.predicate == Some("chart_region_area")),
        "{got:?}"
    );
}

// ---------------------------------------------------------------
// CLAIM 6 — determinism replay
// ---------------------------------------------------------------

#[test]
fn probe_replay_determinism() {
    let mut body = Body::<f64>::new();
    let f1 = sheet(
        &mut body,
        0.0,
        0.0,
        2.0,
        2.0,
        FaceSurface::New {
            surface: xy_plane(),
            sense: geom_brep::FaceSense::ALONG,
        },
    );
    let key = body.get_face(f1).unwrap().surface;
    let f2 = sheet(
        &mut body,
        1.0,
        1.0,
        3.0,
        3.0,
        FaceSurface::Shared {
            key,
            sense: geom_brep::FaceSense::ALONG,
        },
    );
    let first = chart_region_overlap(&body, f1, &body, f2, band()).unwrap();
    for _ in 0..64 {
        assert_eq!(
            chart_region_overlap(&body, f1, &body, f2, band()).unwrap(),
            first
        );
    }
    // Argument order symmetry.
    assert_eq!(
        chart_region_overlap(&body, f2, &body, f1, band()).unwrap(),
        first
    );
}

// ---------------------------------------------------------------
// CLAIM 5 — the seam branch
// ---------------------------------------------------------------

#[test]
fn probe_seam_straddle_and_exact_full_wrap() {
    let cyl = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
    };
    // period: fixture — a test oracle or fixture compiled for test support
    let tau = std::f64::consts::TAU;
    // Same branch: fine.
    let a = uv(rect(0.1, 0.0, 1.0, 1.0), vec![]);
    let b = uv(rect(0.5, 0.0, 1.5, 1.0), vec![]);
    assert!(seam_gate(&cyl, &a, &b, band()).is_ok());
    // τ apart: different pinned branches.
    let c = uv(rect(0.1 + tau, 0.0, 1.0 + tau, 1.0), vec![]);
    assert!(matches!(
        seam_gate(&cyl, &a, &c, band()),
        Err(ChartRegionError::SeamBranch)
    ));
    // EXACT full wrap: span is exactly τ ⇒ the Zero outcome passes.
    let w = uv(rect(0.0, 0.0, tau, 1.0), vec![]);
    assert!(seam_gate(&cyl, &w, &w, band()).is_ok());
    // A hair over τ, well outside the band at r = 2: refuses.
    let over = uv(rect(0.0, 0.0, tau + 1e-6, 1.0), vec![]);
    assert!(matches!(
        seam_gate(&cyl, &over, &over, band()),
        Err(ChartRegionError::SeamBranch)
    ));
    // A hair over τ but INSIDE the band (3e-9 rad × 2 m = 6e-9 m):
    // three-outcome honesty says this must not silently pass.
    let inband = uv(rect(0.0, 0.0, tau + 3e-9, 1.0), vec![]);
    let got = seam_gate(&cyl, &inband, &inband, band());
    println!("in-band seam excess => {got:?}");
    assert!(matches!(got, Err(ChartRegionError::Escalated(_))));
}

/// The one theoretical false-`Empty`: `polygon_relation(a, b)` answering
/// `None` (every A vertex on B's boundary) falls into the `_` arm and
/// can reach `Ok(Empty)` via the b-side `Some(Out)`. Attempts to build
/// a witness — every configuration refuses earlier, at the crossing
/// rows — so the arm is unreachable in practice but undefended.
#[test]
fn probe_all_vertices_on_the_other_boundary_never_answers_empty() {
    let b = face_of(rect(0.0, 0.0, 2.0, 2.0), &[]);
    // (i) the inscribed diamond on B's edge midpoints.
    let diamond = face_of(
        vec![
            Point2::new(1.0, 0.0),
            Point2::new(2.0, 1.0),
            Point2::new(1.0, 2.0),
            Point2::new(0.0, 1.0),
        ],
        &[],
    );
    let got = overlap_of_regions(&diamond, &b, false, band());
    println!("inscribed diamond => {got:?}");
    assert!(!matches!(got, Ok(ChartOverlap::Empty)), "{got:?}");
    // (ii) A ⊂ B sharing three whole edges.
    let flush = face_of(rect(0.0, 0.0, 1.0, 2.0), &[]);
    let got2 = overlap_of_regions(&flush, &b, false, band());
    println!("three-edge-flush subset => {got2:?}");
    assert!(!matches!(got2, Ok(ChartOverlap::Empty)), "{got2:?}");
    // (iii) A ⊂ B touching B's boundary at one corner only.
    let corner = face_of(rect(0.0, 0.0, 1.0, 1.0), &[]);
    let got3 = overlap_of_regions(&corner, &b, false, band());
    println!("corner-anchored subset => {got3:?}");
    assert!(!matches!(got3, Ok(ChartOverlap::Empty)), "{got3:?}");
}

mod review2_tilt {
    use super::*;
    use geom_core::Interval;

    fn ngon<T: Decide + Bounds>(
        n: usize,
        cx: f64,
        w: f64,
        mk: impl Fn(f64, f64) -> T,
    ) -> ScaledFace<T> {
        let outer: Vec<Point2<T>> = (0..n)
            .map(|i| {
                let t = core::f64::consts::TAU * i as f64 / n as f64;
                Point2::new(mk(cx + t.cos(), w), mk(t.sin(), w))
            })
            .collect();
        let (outer_2a, outer_p) = loop_measures(&outer);
        ScaledFace {
            outer,
            outer_2a,
            outer_p,
            rings: vec![],
        }
    }

    #[test]
    fn r2_tilt_cost() {
        for n in [4usize, 32, 128, 256] {
            for (cx, less) in [(0.5, 0), (0.5, 1), (5.0, 0), (5.0, 1)] {
                let (a, b) = (
                    ngon(n, 0.0, 0.0, |x, _| x),
                    ngon(n - less, cx, 0.0, |x, _| x),
                );
                let best = |g: &dyn Fn()| {
                    (0..15)
                        .map(|_| {
                            let t = std::time::Instant::now();
                            let k = geom_core::k_stats::Bracket::open();
                            g();
                            let e = t.elapsed();
                            let _ = k.finish();
                            e
                        })
                        .min()
                        .unwrap()
                };
                let got = overlap_of_regions(&a, &b, false, band());
                let f = best(&|| {
                    let _ = overlap_of_regions(&a, &b, false, band());
                });
                let mk = |x: f64, w: f64| Interval::from_bounds(x - w, x + w);
                let (a, b) = (ngon(n, 0.0, 1e-12, mk), ngon(n - less, cx, 1e-12, mk));
                let goti = overlap_of_regions(&a, &b, false, band());
                let ti = best(&|| {
                    let _ = overlap_of_regions(&a, &b, false, band());
                });
                println!(
                    "COST n={n} less {less} cx={cx}: f64 {f:?} {:?}; interval {:?} {:?}",
                    got.is_ok(),
                    ti,
                    goti.is_ok()
                );
            }
        }
    }

    /// A box's own width against the band: where the matched gap is
    /// undecided over the box and decided at f64.
    #[test]
    fn r2_tilt_width_sweep() {
        for w in [1e-12, 1e-10, 3e-10, 5e-10, 1e-9, 3e-9, 1e-8] {
            let mk = |x: f64, w: f64| Interval::from_bounds(x - w, x + w);
            let sq = |w: f64| {
                let outer: Vec<_> = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
                    .map(|(x, y)| Point2::new(mk(x, w), mk(y, w)))
                    .to_vec();
                let (outer_2a, outer_p) = loop_measures(&outer);
                ScaledFace {
                    outer,
                    outer_2a,
                    outer_p,
                    rings: vec![],
                }
            };
            let got = overlap_of_regions(&sq(w), &sq(w), false, band());
            println!(
                "WIDTH {w:e}: {:?}",
                got.map_err(|e| format!("{e:?}").chars().take(90).collect::<String>())
            );
        }
    }
}

mod review2_delta {
    use super::*;
    use crate::test_support_fixtures::{CylFrame, FaceGeometry, cyl_wall_sheet, prism_ops};
    use geom_core::k_stats::Bracket;
    use geom_core::sym::{ParamSymbol, SymBudget, with_session};
    use geom_core::{Interval, Point3, Sym, Tol};

    fn said(e: &ChartRegionError) -> String {
        let kind = format!("{e:?}");
        let standing = match e.refusal() {
            Ok(geom_core::ladder::Refusal::Margin(d)) => {
                format!("CensusEscalated[{:?}]", d.predicate)
            }
            _ => "CensusUnsupported".into(),
        };
        format!("{} {standing}", kind.split([' ', '(', '{']).next().unwrap())
    }
    type Asked = (String, Vec<String>, Vec<Option<&'static str>>);

    fn asked<T: geom_brep::ScalarLanes + CertifiedBounds>(
        a: &(Body<T>, FaceKey),
        b: &(Body<T>, FaceKey),
        premise: CarrierPremise,
    ) -> Asked {
        let bracket = Bracket::open();
        let got = glued_pair_overlap(&a.0, a.1, &b.0, b.1, premise, band());
        let log = bracket.finish();
        (
            match got {
                Ok(x) => format!("{x:?}"),
                Err(e) => format!("Err {}", said(&e)),
            },
            log.verdicts
                .iter()
                .map(|v| format!("{}:{:?}", v.predicate, v.sign))
                .collect(),
            log.escalations.iter().map(|e| e.source.predicate).collect(),
        )
    }
    fn sym<R>(work: impl FnOnce() -> R) -> R {
        with_session(
            SymBudget {
                max_terms: 256,
                max_degree: 16,
            },
            work,
        )
        .0
    }
    fn over(name: &str, lo: f64, hi: f64) -> Sym<Interval> {
        Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id(name)),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        )
    }
    fn wall<T: crate::props::AtRestPolicy>(
        f: CylFrame,
        u: (f64, f64),
        v: (f64, f64),
    ) -> (Body<T>, FaceKey) {
        let mut body = Body::<T>::new();
        let face = cyl_wall_sheet(&mut body, f, u, v, Tol::witness());
        (body, face)
    }
    fn against(at: &Asked, l: &Asked) -> String {
        let p = at.1.iter().zip(&l.1).position(|(x, y)| x != y);
        format!(
            "{}{} esc {:?}{}",
            l.0,
            if at.1 == l.1 { " SAMELOG" } else { " PARTED" },
            l.2,
            if at.1 == l.1 {
                String::new()
            } else {
                format!(
                    " at {p:?} {:?} / {:?} (len {} / {})",
                    p.map(|i| &at.1[i]),
                    p.map(|i| &l.1[i]),
                    at.1.len(),
                    l.1.len()
                )
            }
        )
    }

    #[test]
    fn r2d_windows() {
        let t = core::f64::consts::TAU;
        let p = core::f64::consts::PI;
        for (fname, frame) in [
            ("canon", CylFrame::canonical(1.0)),
            ("tilt", CylFrame::tilted(1.0, 0.3)),
        ] {
            for (name, a, za, b, zb) in [
                ("same", (0.2, 1.2), (0.0, 1.0), (0.2, 1.2), (0.0, 1.0)),
                ("inside", (0.2, 1.2), (0.0, 1.0), (0.4, 0.9), (0.2, 0.7)),
                ("cross", (0.2, 1.2), (0.0, 1.0), (0.7, 1.9), (0.2, 1.7)),
                ("flush", (0.2, 1.2), (0.0, 1.0), (0.2, 1.2), (0.0, 0.5)),
                ("apart", (0.2, 1.2), (0.0, 1.0), (2.0, 3.0), (0.0, 1.0)),
                (
                    "apart axially",
                    (0.2, 1.2),
                    (0.0, 1.0),
                    (0.2, 1.2),
                    (2.0, 3.0),
                ),
                ("halves", (0.0, p), (0.0, 1.0), (p, t), (0.0, 1.0)),
                (
                    "quarters opposite",
                    (0.0, p / 2.0),
                    (0.0, 1.0),
                    (p, 1.5 * p),
                    (0.0, 1.0),
                ),
                (
                    "quarters seam",
                    (0.0, p / 2.0),
                    (0.0, 1.0),
                    (1.5 * p, t),
                    (0.0, 1.0),
                ),
                (
                    "quarters no seam",
                    (0.0, p / 2.0),
                    (0.0, 1.0),
                    (0.5 * p, p),
                    (0.0, 1.0),
                ),
                (
                    "far windows",
                    (0.1, 0.4),
                    (0.0, 1.0),
                    (5.0, 6.0),
                    (0.0, 1.0),
                ),
                (
                    "three quarters",
                    (0.0, 1.5 * p),
                    (0.0, 1.0),
                    (0.0, 1.5 * p),
                    (0.0, 1.0),
                ),
                ("turn same", (0.0, t), (0.0, 1.0), (0.0, t), (0.0, 1.0)),
                ("turn longer", (0.0, t), (0.0, 1.0), (0.0, t), (0.3, 1.5)),
                (
                    "turn seams part",
                    (0.0, t),
                    (0.0, 1.0),
                    (1.0, 1.0 + t),
                    (0.3, 1.5),
                ),
                ("turn apart", (0.0, t), (0.0, 1.0), (0.0, t), (2.0, 3.0)),
                ("turn and arc", (0.0, t), (0.0, 1.0), (0.4, 0.9), (0.2, 0.7)),
            ] {
                for premise in [CarrierPremise::Decided, CarrierPremise::InBand] {
                    macro_rules! at {
                        ($t:ty) => {
                            asked(
                                &wall::<$t>(frame, a, za),
                                &wall::<$t>(frame, b, zb),
                                premise,
                            )
                        };
                    }
                    let r = std::panic::catch_unwind(|| {
                        let f = at!(f64);
                        let i = at!(Interval);
                        let s = sym(|| at!(Sym<Interval>));
                        format!(
                            "{} esc {:?} | IV {} | SYM {}",
                            f.0,
                            f.2,
                            against(&f, &i),
                            against(&f, &s)
                        )
                    });
                    println!(
                        "WIN {fname} {name} {premise:?}: {}",
                        r.unwrap_or_else(|_| "PANIC".into())
                    );
                }
            }
        }
    }

    /// Tops of two unit prisms, `[x0, x1] x [0, 1]` each, over a box.
    fn top<T: crate::props::AtRestPolicy>(x0: T, x1: T) -> (Body<T>, FaceKey) {
        let mut body = Body::<T>::new();
        let at = |x: f64, y: f64, z: f64| {
            let p = Point3::new(x, y, z).map(T::from_f64);
            Point3::new(if x == 0.0 { x0 } else { x1 }, p.y, p.z)
        };
        let sq = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let faces = prism_ops(
            &mut body,
            &sq,
            (0.0, 1.0),
            at,
            FaceGeometry::Certified,
            Tol::witness(),
        );
        let face = faces.seed.face;
        (body, face)
    }
    #[test]
    fn r2d_planes_over_boxes() {
        for premise in [CarrierPremise::Decided, CarrierPremise::InBand] {
            for nominal in [0.0, 1e-3] {
                let f = asked(&top(0.0, 1.0), &top(0.0, 1.0 + nominal), premise);
                println!(
                    "PLANE end g={nominal:e} {premise:?} f64 {} esc {:?}",
                    f.0, f.2
                );
                for w in [1e-13, 1e-10, 9e-10, 2e-9, 9e-9, 1e-7, 1e-4] {
                    let s = sym(|| {
                        use geom_core::Real;
                        let (z, o) = (Sym::<Interval>::zero(), Sym::<Interval>::one());
                        asked(
                            &top(z, o),
                            &top(z, over("r2d_g", 1.0 + nominal - w, 1.0 + nominal + w)),
                            premise,
                        )
                    });
                    println!("PLANE   w={w:e} SYM {}", against(&f, &s));
                }
            }
            let f = asked(&top(2.0, 3.0), &top(2.0, 3.0), premise);
            for w in [1e-13] {
                let s = sym(|| {
                    use geom_core::Real;
                    let c = || {
                        let s = over("r2d_s", 2.0 - w, 2.0 + w);
                        top(s, s + Sym::one())
                    };
                    asked(&c(), &c(), premise)
                });
                let i = {
                    let c = || {
                        top(
                            Interval::from_bounds(2.0 - w, 2.0 + w),
                            Interval::from_bounds(3.0 - w, 3.0 + w),
                        )
                    };
                    asked(&c(), &c(), premise)
                };
                println!(
                    "PLANE slide w={w:e} {premise:?} f64 {} IV {} SYM {}",
                    f.0,
                    against(&f, &i),
                    against(&f, &s)
                );
            }
        }
    }

    /// The metred-region question alone, one edge of the second rectangle over a
    /// box about the first's: with no witness, as a cylinder pair has none.
    #[test]
    fn r2d_no_witness_over_boxes() {
        fn rect_of<T: Decide + Bounds>(h: T) -> ScaledFace<T> {
            let (z, o) = (T::zero(), T::one());
            let outer = vec![
                Point2::new(z, z),
                Point2::new(o, z),
                Point2::new(o, h),
                Point2::new(z, h),
            ];
            let (outer_2a, outer_p) = loop_measures(&outer);
            ScaledFace {
                outer,
                outer_2a,
                outer_p,
                rings: vec![],
            }
        }
        fn go<T: Decide + Bounds>(h: T) -> Asked {
            let bracket = Bracket::open();
            let got = overlap_of_regions(&rect_of(T::one()), &rect_of(h), false, band());
            let log = bracket.finish();
            (
                match got {
                    Ok(x) => format!("{x:?}"),
                    Err(e) => format!("Err {}", said(&e)),
                },
                log.verdicts
                    .iter()
                    .map(|v| format!("{}:{:?}", v.predicate, v.sign))
                    .collect(),
                log.escalations.iter().map(|e| e.source.predicate).collect(),
            )
        }
        for nominal in [0.0, 2e-9, 1e-3] {
            let f = go(1.0 + nominal);
            println!("BARE g={nominal:e} f64 {} esc {:?} {:?}", f.0, f.2, f.1);
            for w in [1e-13, 1e-10, 9e-10, 2e-9, 9e-9, 1e-7, 1e-4] {
                let s = sym(|| go(over("r2d_h", 1.0 + nominal - w, 1.0 + nominal + w)));
                let i = go(Interval::from_bounds(1.0 + nominal - w, 1.0 + nominal + w));
                println!(
                    "BARE   w={w:e} IV {} | SYM {}",
                    against(&f, &i),
                    against(&f, &s)
                );
            }
        }
    }

    /// Two tops side by side, sharing part of the edge `x = 1`, the second
    /// slid along it by `g`, from each start vertex: no rotation matches them.
    #[test]
    fn r2d_abutting_tops_by_start_vertex() {
        fn at<T: crate::props::AtRestPolicy + geom_brep::ScalarLanes + CertifiedBounds>(
            g: T,
            start: usize,
        ) -> Asked {
            let block = |x0: f64, g: T| {
                let mut body = Body::<T>::new();
                let mut sq = [(x0, 0.0), (x0 + 1.0, 0.0), (x0 + 1.0, 1.0), (x0, 1.0)];
                sq.rotate_left(if x0 == 0.0 { start } else { 0 });
                let place = |x: f64, y: f64, z: f64| {
                    let p = Point3::new(x, y, z).map(T::from_f64);
                    Point3::new(p.x, p.y + g, p.z)
                };
                let faces = prism_ops(
                    &mut body,
                    &sq,
                    (0.0, 1.0),
                    place,
                    FaceGeometry::Certified,
                    Tol::witness(),
                );
                let face = faces.seed.face;
                (body, face)
            };
            asked(
                &block(0.0, T::zero()),
                &block(1.0, g),
                CarrierPremise::Decided,
            )
        }
        for start in 0..4 {
            for g in [0.0, 3e-9, 1e-3] {
                let f = at(g, start);
                println!("ABUT start {start} g={g:e} f64 {} esc {:?}", f.0, f.2);
            }
            let s = sym(|| at(over("r2d_ab", 0.0, 2e-3), start));
            println!("ABUT start {start} box [0, 2e-3] {} esc {:?}", s.0, s.2);
        }
    }
}
