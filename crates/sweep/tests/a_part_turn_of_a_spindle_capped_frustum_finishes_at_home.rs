//! **A frustum capped by a spindle sheet, revolved through a part turn,
//! finishes at home**, its volume that part of the full turn's.
//!
//! The cap is an arc whose circle crosses the axis: it reaches the axis
//! at its upper apex, a vertex of the cap, and the sheet's lower apex
//! lies off the cap, placed by no boundary reading. Tier 3 shows that
//! apex outside the face by walking the cap's loop through the sheet's
//! chart (`geom_brep::chart_singularity::walk_loop`), the loop's step
//! across the upper apex a detour round it; the walk refines that step
//! until the loop's area clears its bound, every step it leaves
//! certified again.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::certify::CertifyError;
use geom_brep::edge_nurbs::AnalyticRung3Refusal;
use geom_core::{Point2, Tol};
use sweep::Revolution;
use sweep::test_support::try_revolved_about_y_at;

test_utils::gated_to![
    "crates/geom-brep/src/chart_singularity.rs",
    "crates/topo/src/validate.rs",
    "crates/sweep/src/revolve/",
];

fn pv(x: f64, y: f64, bulge: f64) -> (Point2<f64>, f64) {
    (Point2::new(x, y), bulge)
}

/// Whether the revolve door refused a turn at the frustum's cone rim,
/// past the kernel's limit.
fn at_the_kernel_limit(e: &sweep::RevolveError) -> bool {
    matches!(
        e,
        sweep::RevolveError::Op {
            source: topo::EulerOpError::DescriptionUncertified {
                error: CertifyError::AnalyticRung3(AnalyticRung3Refusal::KernelLimit { .. }),
                ..
            },
        }
    )
}

const PART_TURNS: [f64; 3] = [1.1, 3.0, -2.3];

#[test]
fn a_part_turn_of_a_spindle_capped_frustum_finishes_with_its_share_of_the_volume() {
    let tol = Tol::witness();
    let t8 = (core::f64::consts::PI / 8.0).tan();
    let profile = vec![
        pv(0.0, -100.0, 0.0),
        pv(300.0, -100.0, 0.0),
        pv(200.0, 200.0, 0.8 * t8),
        pv(0.0, 320.0, 0.0),
    ];
    // At 1e-12 the frustum's cone rim is past the kernel's limit, and the
    // revolve door refuses every turn of it at home, each part turn as
    // the full turn.
    let full = match try_revolved_about_y_at(profile.clone(), Revolution::Full, tol) {
        Ok(body) => body,
        Err(e) if at_the_kernel_limit(&e) => {
            let wrong: Vec<String> = PART_TURNS
                .iter()
                .filter_map(|&angle| {
                    match try_revolved_about_y_at(profile.clone(), Revolution::Partial(angle), tol)
                    {
                        Err(e) if at_the_kernel_limit(&e) => None,
                        other => Some(format!(
                            "the part turn through {angle} rad: {:?}",
                            other.map(|_| "revolves")
                        )),
                    }
                })
                .collect();
            assert!(
                wrong.is_empty(),
                "ε = {}: the full turn is refused at the kernel's limit, and each part \
                 turn is refused as it is:\n{}",
                tol.eps(),
                wrong.join("\n")
            );
            test_utils::vacuity::stood_down(
                &format!("ε = {}", tol.eps()),
                "every turn is refused at the cone rim's kernel limit, so none finishes",
            );
            return;
        }
        Err(e) => panic!("the full turn revolves: {e:?}"),
    };
    let full = topo::test_support::finished("the full turn", full, tol);
    let whole = topo::test_support::pinned_volume("the full turn", &full, tol);
    let width = 2.0 * topo::test_support::pinned_len(tol) * whole.surface_area;
    let mut failures = Vec::new();
    for angle in PART_TURNS {
        let what = format!("the part turn through {angle} rad");
        let body = match try_revolved_about_y_at(profile.clone(), Revolution::Partial(angle), tol) {
            Ok(body) => body,
            Err(e) => {
                failures.push(format!("{what} is refused at home: {e:?}"));
                continue;
            }
        };
        let finished = topo::test_support::finished(&what, body, tol);
        let v = topo::test_support::pinned_volume(&what, &finished, tol).volume;
        let share = whole.volume * angle.abs() / core::f64::consts::TAU;
        if (v - share).abs() > width {
            failures.push(format!(
                "{what}: volume {v} against {share}, its share of the full turn's, past {width}"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
