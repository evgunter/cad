//! Review probe for the rim-free wedge (issue 542): the coincident
//! pair — meridian half-planes a hair apart — reached through
//! `revolve`. The revolve door's angle headroom is levered at the
//! profile's radial extent `r_max`; the sphere arm's cusp decide at the
//! sphere radius `R`. A cylinder with a spherical dimple (`r_max ≫ R`)
//! opens a window `10ε/r_max ≤ δ < ε/R` where a `Partial(2π − δ)`
//! revolve is admitted and the dimple's lune turns back on itself at
//! the poles within the band: there its two rims leave each pole along
//! one ray on what the census reads as one circle, and tier 3 reads
//! their two wedges, the lune between them within the band, and refuses
//! the tie typed (`CoincidentWedgesOverlapUndecided`, in band); the
//! measure the finish would have read refuses the pair typed too
//! (`props_sphere_loop_cusp`); the ambiguity band escalates; past it the
//! arm reads `2π − δ`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::revolve_common;

use geom_core::{Point2, Tol};
use profile::{ProfileLoop, test_support::bulge_loop};
use revolve_common::*;
use sweep::Revolution;

/// The trapezoid `(0, ∓r) – (w, ∓(r + 1))` less the half-disc of radius
/// `r` on the axis (the arc bulges into it; the slanted sides keep the
/// pole joints non-tangent), counterclockwise. Revolved by `α` its
/// volume is `α·(r·w² + (2/3)·w² − (2/3)·r³)` by Pappus.
fn dimple(r: f64, w: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(0.0, -r), 0.0),
        (Point2::new(w, -r - 1.0), 0.0),
        (Point2::new(w, r + 1.0), 0.0),
        (Point2::new(0.0, r), -1.0),
    ])
}

/// What the props door answers for the dimple revolved by `angle`,
/// printed with the tiers and the two closed forms (the exact one and
/// the one a lune measured at `π` would give), beside what the finish
/// refused (empty where it finished); `None` when `revolve` itself
/// refuses the angle, with its refusal printed.
fn report(
    label: &str,
    r: f64,
    w: f64,
    angle: f64,
) -> Option<(
    Result<f64, topo::MassPropsError>,
    Vec<topo::ValidationError>,
)> {
    let vp = validated(vec![dimple(r, w)]);
    // The construction: the door's own finish refuses the lune its
    // tiers below measure, so the probe reads the body before it.
    let t = match sweep::test_support::revolve_construction(
        &vp,
        axis_y(),
        Revolution::Partial(angle),
        Tol::witness(),
    ) {
        Ok(t) => t,
        Err(e) => {
            println!(
                "[bool5r1 {label}] angle = 2pi - {:e}: revolve refused {e:?}",
                TAU - angle
            );
            return None;
        }
    };
    let at_rest = topo::finish(topo::Built::of(topo::Body::clone(&t.body)), Tol::witness());
    let tiers = (
        topo::validate(&t.body),
        topo::validate_closed(&t.body),
        at_rest.as_ref().map(|_| ()).map_err(Clone::clone),
    );
    let solid = r * w * w + 2.0 / 3.0 * w * w;
    let exact = angle * (solid - 2.0 / 3.0 * r * r * r);
    let blind = angle * solid - 2.0 / 3.0 * r * r * r * PI;
    let mp = match &at_rest {
        Ok(finished) => topo::mass_properties(finished, Tol::witness(), topo::test_support::pinned_resolution(Tol::witness())),
        Err(errors) => {
            assert!(
                errors.iter().all(|e| matches!(
                    e,
                    topo::ValidationError::VolumeUncomputable { .. }
                        | topo::ValidationError::TiedVertexUnread { .. }
                        | topo::ValidationError::CoincidentWedgesOverlapUndecided { .. }
                )),
                "[bool5r1 {label}] tier 3 refuses the lune with more than its volume check and its tied poles: {errors:?}"
            );
            // Raw door: tier 3 cannot measure this lune (VolumeUncomputable), and the measurement's own typed refusal of it is the subject.
            topo::test_support::measure_unvalidated(&t.body, Tol::witness(), topo::test_support::pinned_resolution(Tol::witness()))
        }
    }
    .map(|m| m.enclosure.volume);
    println!(
        "[bool5r1 {label}] angle = 2pi - {:e}: tiers = {tiers:?}; volume = {mp:?}; exact = {exact:.15e}; \
         with the lune at pi = {blind:.15e}",
        TAU - angle
    );
    if let Ok(v) = mp {
        let rel_exact = (v - exact).abs() / exact;
        let rel_blind = (v - blind).abs() / blind;
        println!(
            "[bool5r1 {label}] rel to exact {rel_exact:.3e}, rel to the blind answer {rel_blind:.3e}"
        );
    }
    Some((
        mp,
        at_rest
            .err()
            .map(topo::NotFinished::into_findings)
            .unwrap_or_default(),
    ))
}

fn dimple_exact(r: f64, w: f64, angle: f64) -> f64 {
    angle * (r * w * w + 2.0 / 3.0 * w * w - 2.0 / 3.0 * r * r * r)
}

fn is_slit_refusal(got: &Result<f64, topo::MassPropsError>) -> bool {
    matches!(
        got,
        Err(topo::MassPropsError::Face {
            source: geom_brep::PropsError::SphereLoop {
                what: "props_sphere_loop_cusp"
            },
            ..
        })
    )
}

#[test]
fn probe_the_dimple_lune_through_revolve_across_the_slit_window() {
    let (r, w) = (0.1, 5.0);
    let eps = Tol::witness().get().eps;
    let control = report("control quarter turn", r, w, FRAC_PI_2)
        .expect("the control revolves")
        .0
        .expect("the control measures");
    let exact = dimple_exact(r, w, FRAC_PI_2);
    assert!(
        (control - exact).abs() / exact < 1e-12,
        "control {control:.15e} vs {exact:.15e}"
    );
    // Inside the window: admitted by the door (δ·r_max ≥ 10ε), a cusp at
    // the sphere's lever (δ·R < ε) — and refused there, typed. At each
    // pole the lune's two rims leave along one ray on what the census
    // reads as one circle, so tier 3 reads their two wedges, and the lune
    // between them lies in the band: it refuses the tie typed as an
    // undecided wedge reading (`[topology.tiers]`). The measure tier 3
    // would have read refuses the pair typed as well.
    let lo = 10.0 * eps / w;
    let hi = eps / r;
    let (window, refused) = report("slit in the blind window", r, w, TAU - 0.5 * (lo + hi))
        .expect("the window's angle is definite at the revolve door");
    assert!(
        !refused.is_empty()
            && refused.iter().all(|e| matches!(
                e,
                topo::ValidationError::CoincidentWedgesOverlapUndecided {
                    why: topo::TouchUnread::InBand,
                    ..
                }
            )),
        "the hairline slit's poles refuse at tier 3 on their wedges, in band, got {refused:?}"
    );
    assert!(
        is_slit_refusal(&window),
        "the hairline slit's measure refuses typed as a cusp, got {window:?}"
    );
    // The ambiguity band, ε ≤ δ·R < 10ε: an escalation, at whichever
    // door meets the hairline first — `revolve`'s own pcurve
    // certification (the near-coincident caps' trim containment sits
    // in the same band) or, if the body builds, the cusp decide. Tier 3
    // refuses the poles' tie there: the census's one-circle reading is in
    // band too, so it reads no overlap for tier 3 to leave the pair to.
    match report("slit in the band", r, w, TAU - 3.0 * eps / r) {
        None => {}
        Some((banded, refused)) => {
            assert!(
                matches!(
                    banded,
                    Err(topo::MassPropsError::Face {
                        source: geom_brep::PropsError::Escalated { .. },
                        ..
                    })
                ),
                "the band escalates, got {banded:?}"
            );
            assert!(
                refused.iter().any(|e| matches!(
                    e,
                    topo::ValidationError::TiedVertexUnread {
                        cause: topo::TieRefused::HigherOrder,
                        ..
                    }
                )),
                "the band's poles refuse at tier 3, got {refused:?}"
            );
        }
    }
    // Past the band: the arm reads 2π − δ.
    let angle = TAU - 50.0 * eps / r;
    let past = report("slit past the band", r, w, angle)
        .expect("the angle is definite at the revolve door")
        .0
        .expect("the arm measures");
    let exact = dimple_exact(r, w, angle);
    assert!(
        (past - exact).abs() / exact < 1e-9,
        "past the band {past:.15e} vs {exact:.15e}"
    );
}
