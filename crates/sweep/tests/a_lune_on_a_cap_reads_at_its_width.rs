//! **A lune is read at its width.** Two unit rods at right angles: `A`
//! about `z` over `[−2, 2]`, `B` about `y` capped `d` off `A`'s axis
//! (`bisector_nodes`'s one-cap pose). `B`'s rim crosses `A`'s wall twice,
//! `2d` apart, and between the crossings stands `d²/2` off it, so a cell
//! that keeps that piece of `B`'s cap (`∪` in both orders, `B ∖ A`) holds
//! a lune: a face whose two edges, the rim's arc and the line the cap's
//! plane cuts `A`'s wall in, meet at both ends. Tier 3 reads its width,
//! `d²/2`, the height of one edge's span off the other's carrier
//! (`topo::tied_vertex`'s lune), and refuses it where that is not decided
//! past the band, as `TieRefused::Narrow`: the two curve apart at a rate
//! of one, so they are not alike. The operation reads the same width first,
//! as how far the lune and `A`'s wall part along the line between them, and
//! refuses that edge (`SeamWedge`). The cells that do not keep it (`∩` in
//! both orders, `A ∖ B`) build at their closed forms.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use crate::common::germ_pair::spin;
use geom_core::{Tol, Vec3};
use sweep::test_support::finished;
use topo::{Body, BooleanResult, TieGap, TieRefused, ValidationError};

/// The seam turn about each rod's own axis, as `bisector_nodes` sets it.
const PHI: f64 = 0.4;

/// A unit rod about `z` over `[z0, z1]`, its seam turned by [`PHI`].
fn rod(z0: f64, z1: f64) -> Body<f64> {
    use sweep::{ExtrudeSide, Extrusion, extrude};
    let tol = Tol::witness();
    let lp = profile::circle(geom_core::Point2::new(0.0, 0.0), 1.0, tol).unwrap();
    let plane = profile::SketchPlane::xy_at(geom_core::Point3::new(0.0, 0.0, z0));
    let p = profile::Profile::new(plane, vec![lp.into()])
        .validate(tol)
        .unwrap();
    let b = extrude(
        &p,
        Extrusion::Distance {
            depth: z1 - z0,
            side: ExtrudeSide::Along,
        },
        tol,
    )
    .unwrap()
    .body;
    spin(&b, Vec3::new(0.0, 0.0, 1.0), PHI)
}

/// How a cell that keeps the lune is owed to refuse.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Width {
    Zero,
    InBand,
}

/// Every cell of the one-cap pose at `d`: the three that keep the lune
/// refuse with `width` where it is given, and build where it
/// is `None`; the other three build at their closed forms.
fn one_cap(d: f64, width: Option<Width>, what: &str) {
    let tol = Tol::witness();
    let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0);
    let a = finished("A", rod(-2.0, 2.0), tol);
    let b = finished("B", across(&rod(d, 2.0)), tol);
    let (va, vb) = (4.0 * PI, PI * (2.0 - d));
    // The piece of each rod beyond a plane `d` off the other's axis.
    let shared = {
        let s = (1.0 - d * d).sqrt();
        2.0 * (s.powi(3) / 3.0 - d * d.acos() + s)
    };
    for (op, r, want, keeps) in [
        ("A ∪ B", topo::union(&a, &b, tol), va + vb - shared, true),
        ("B ∪ A", topo::union(&b, &a, tol), va + vb - shared, true),
        ("B ∖ A", topo::subtract(&b, &a, tol), vb - shared, true),
        ("A ∩ B", topo::intersect(&a, &b, tol), shared, false),
        ("B ∩ A", topo::intersect(&b, &a, tol), shared, false),
        ("A ∖ B", topo::subtract(&a, &b, tol), va - shared, false),
    ] {
        let cut = format!("{what}, d {d:e}, {op}");
        match (keeps, width) {
            (true, Some(width)) => {
                if let Err(topo::BooleanError::Escalated {
                    decision: topo::BooleanDecision::SeamWedge,
                    diag,
                }) = &r
                {
                    assert!(
                        matches!(
                            diag.predicate,
                            Some("dihedral_wedge" | "dihedral_wedge_straddle")
                        ),
                        "{cut}: the edge refuses on its faces' parting: {diag:?}"
                    );
                    continue;
                }
                let Err(topo::BooleanError::ResultInvalid { findings }) = &r else {
                    panic!("{cut}: the lune refuses, got {r:?}");
                };
                let ties: Vec<_> = findings
                    .as_slice()
                    .iter()
                    .filter_map(|f| match f {
                        ValidationError::TiedVertexUnread { cause, .. } => Some(*cause),
                        _ => None,
                    })
                    .collect();
                assert!(!ties.is_empty(), "{cut}: a tie refused: {findings:?}");
                for cause in ties {
                    assert!(
                        match width {
                            Width::Zero => cause == TieRefused::Narrow(TieGap::Zero),
                            Width::InBand => {
                                matches!(cause, TieRefused::Narrow(TieGap::InBand(_)))
                            }
                        },
                        "{cut}: the lune reads narrow, {width:?}: {cause:?}"
                    );
                }
            }
            _ => {
                let Ok(BooleanResult::Body(out)) = r else {
                    panic!("{cut}: builds, got {r:?}");
                };
                let m = topo::mass_properties(
                    &out.body,
                    tol,
                    topo::test_support::pinned_resolution(tol),
                )
                .unwrap();
                assert!(
                    (m.enclosure.volume - want).abs() <= m.enclosure.volume_pad + 1e-9,
                    "{cut}: volume {} ± {}, want {want}",
                    m.enclosure.volume,
                    m.enclosure.volume_pad
                );
            }
        }
    }
}

/// **Within the zero, and in the band, the lune refuses narrow.** At
/// 15, 3000, 30000 and 50000 zeros of the band, and at `√escalate`, the
/// lune is `d²/2` wide, which the run's band classes: at the witness ε
/// the first three under the zero (30000 zeros, 4.5e-10), the last two in
/// band (`√escalate`, 5e-9). Red at `√escalate` if the lune is read at
/// its vertex, the sine or the parting levered at the arm `2d` (`2d²`,
/// past the band), where every cell built; red at the Zero offsets if the
/// cause is chosen without reading the curvatures (`CurveAlike`).
#[test]
fn a_lune_within_the_band_refuses_narrow_in_the_cells_that_keep_it() {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let zero = band.zero();
    let offsets = [15.0, 3000.0, 30000.0, 50000.0]
        .map(|k| (k * zero, format!("{k} zeros")))
        .into_iter()
        .chain([(band.escalate().sqrt(), "√escalate".to_string())]);
    let (mut zeros, mut in_band) = (0, 0);
    for (d, what) in offsets {
        let w = d * d / 2.0;
        // No offset is let land within a tenth of a threshold.
        let width = if w < 0.9 * zero {
            zeros += 1;
            Width::Zero
        } else if w > 1.1 * zero && w < 0.9 * band.escalate() {
            in_band += 1;
            Width::InBand
        } else {
            assert!(
                w > 1.1 * band.escalate(),
                "{what}: width {w:e} beside a threshold"
            );
            continue;
        };
        one_cap(d, Some(width), &what);
    }
    assert!(
        zeros >= 1 && in_band >= 1,
        "both classes read: {zeros} zero, {in_band} in band"
    );
}

/// **The band's edge is the width's.** The lune is `d²/2` wide, so its
/// width leaves the band at `d = √(2·escalate)`: a hundredth short of it
/// every cell that keeps it refuses in band, a hundredth past it every
/// cell builds (`bisector_nodes`'s
/// `a_single_cap_just_past_the_band_builds_as_the_parting_leaves_it`
/// puts the honest edge there too). Red if the width is read wider than
/// it is (the refusal goes), or narrower (the build goes).
#[test]
fn a_lune_just_past_the_band_builds_and_one_just_short_refuses() {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let edge = (2.0 * band.escalate()).sqrt();
    one_cap(
        0.99 * edge,
        Some(Width::InBand),
        "just short of the band's edge",
    );
    one_cap(1.01 * edge, None, "just past the band's edge");
}
