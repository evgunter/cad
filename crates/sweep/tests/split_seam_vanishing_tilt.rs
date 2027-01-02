//! A plane through a cylinder's seam vertex, tilted `ψ` off the wall's
//! tangent plane there: the split returns no side its own validator
//! refuses.
//!
//! The unit cylinder (`0 ≤ z ≤ 1`) turned `φ` about its axis has a seam
//! vertex at `v = (cos φ, sin φ, 0)`. The plane through `v` with normal
//! `n = cos ψ·w + sin ψ·ẑ` (`w` the wall's normal at `v`), its stored
//! origin moved `L` along the rim's tangent, cuts the wall in an
//! ellipse whose principal vertex is `v` and whose semi-major axis is
//! `1/sin ψ`. At small `ψ` the material is right, but the ellipse's
//! chart image at `v` is read through its centre, about `1/sin ψ` away,
//! so tier 3 cannot certify the ellipse's pcurve there
//! (`geom_brep::EnvelopeRead::MapResidual`, every refusal of these poses
//! at the default ε). The split refuses such a side at its at-rest gate, `SplitFinishError::ResultNotAtRest`, with the
//! validator's own finding and no tolerance lever: the input is
//! `ψ·1 m` off tangency, far outside the band, and the miss is the
//! carrier's.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use topo::splitting::{SplitError, SplitFinishError, SplitPart, split};
use topo::{AtRestBody, ValidationError, mass_properties, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

fn cylinder(phi: f64) -> AtRestBody<f64> {
    let circle = vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(-1.0, 0.0), 1.0)];
    let body = topo::finish(
        topo::Built::of(sweep::test_support::prism(circle, 1.0, tol())),
        tol(),
    )
    .expect("the unit cylinder is finished");
    let turn =
        Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), phi);
    let turned = topo::transform_rigid(&body, &geom_core::test_support::rigid(&turn, tol()))
        .expect("a rigid turn");
    topo::finish(topo::Built::of(turned), tol()).expect("the turned cylinder is finished")
}

/// The findings the ellipse's centre-form rounding, amplified by its
/// semi-major axis `1/sin ψ`, reaches at rest, each ending as the
/// carrier's own limit and never with a lever:
///
/// - check 7, the wall's loop read not closed within the band at `v`
///   (`PropsCheck::Inventory`): "no way through yet";
/// - check 7, the wall's quadrature budget spent: loosening as the last
///   resort;
/// - check 9's pinch corner: the side ends with maximal faces, so its
///   two half-walls merge across the seam and the wall's loop passes
///   `v` twice, between the rim and the ellipse leaving it at a turn of
///   about `ψ`; read in the band it is undecided, and past it at
///   ε = 1e-12 the rounding reads it crossed, both ending as a defect
///   (`work/borders/a-split-merging-a-two-piece-wall-reads-its-seam-vertex-as-a-pinch-corner.md`);
/// - check 8, a pcurve row the finish derives for the ellipse
///   ([`Seam::rounding`]).
pub(crate) fn carrier_resolution(e: &ValidationError, seam: &Seam) -> bool {
    use geom_brep::props::{PropsCheck, PropsError};
    use topo::{MassPropsError, PcurveMintError};
    let msg = e.render(geom_brep::recourse::Reading::AtRest);
    let ending = match e {
        ValidationError::VolumeUncomputable {
            source:
                MassPropsError::Face {
                    source:
                        PropsError::Escalated {
                            check: PropsCheck::Inventory,
                            ..
                        },
                    ..
                },
            ..
        } => msg.contains(geom_core::NOT_YET_ENDING),
        ValidationError::PinchCornerEscalated { .. }
        | ValidationError::PinchCornerCrossed { .. } => true,
        ValidationError::Pcurve {
            finding: PcurveMintError::Certify { half_edge, error },
        } => seam.rounding(*half_edge, error),
        _ => false,
    };
    ending && !msg.contains("tighten") && !msg.contains("move the")
}

/// The ulps of the ellipse's semi-major axis its chart image's rounding
/// reaches: each point is the centre plus a term of about the axis, and
/// the image reads its height and its map residual off a handful of such
/// sums.
const ROUNDING_ULPS: f64 = 4.0;

/// **What a split's seam ellipse can refuse at check 8 on rounding alone**:
/// the half-edges of the ellipse's edges (read off the split through its
/// join, whose kept records the finish keeps under their keys), the tilt
/// and ε.
pub(crate) struct Seam {
    ellipse: Vec<topo::HalfEdgeKey>,
    psi: f64,
    eps: f64,
}

impl Seam {
    /// The seam of the split of `operand` by `plane`, `psi` off the wall.
    pub(crate) fn of(
        operand: &AtRestBody<f64>,
        plane: &topo::SplitPlane<f64>,
        psi: f64,
        tol: Tol,
    ) -> Self {
        let joined = topo::test_support::split_through_the_join(operand, plane, tol)
            .expect("a split refused at rest runs through its join");
        let ellipse = joined
            .half_edges()
            .filter(|(_, h)| {
                joined
                    .get_edge(h.edge)
                    .and_then(|e| joined.get_curve_geom(e.curve))
                    .and_then(|g| g.certified())
                    .is_some_and(|c| matches!(c.carrier(), geom::Curve3::Ellipse(_)))
            })
            .map(|(k, _)| k)
            .collect();
        Self {
            ellipse,
            psi,
            eps: tol.eps(),
        }
    }

    /// The rounding bound: [`ROUNDING_ULPS`] ulps of the semi-major axis
    /// `1/sin ψ` (the ellipse's points are read off its centre, that far
    /// out).
    fn bound(&self) -> f64 {
        let axis = 1.0 / self.psi.sin();
        ROUNDING_ULPS * (f64::from_bits(axis.to_bits() + 1) - axis)
    }

    /// **Whether `error` on `half_edge` is the ellipse's rounding**: a
    /// half of the ellipse, refused on its map residual, its chart height
    /// (`EnvelopeTerm(FidelityV)`) or its centre's offset from the wall's
    /// axis (`EnvelopeTerm(Centre)`, read on the stored frame), and either
    /// undecided in the
    /// band with a margin within [`Self::bound`], or, at ε below 1e-9,
    /// past the band where the bound itself exceeds the band's zero.
    /// `ResidualExceeded` carries no residual, so its size is read off the
    /// pose, not the payload.
    fn rounding(
        &self,
        half_edge: topo::HalfEdgeKey,
        error: &geom_brep::PcurveCertifyError,
    ) -> bool {
        use geom_brep::{EnvelopeTerm, PcurveCertifyError as E, PcurveCheck};
        let read_off_the_centre = |check: &PcurveCheck| {
            matches!(
                check,
                PcurveCheck::MapResidual
                    | PcurveCheck::EnvelopeTerm(EnvelopeTerm::FidelityV | EnvelopeTerm::Centre)
            )
        };
        if !self.ellipse.contains(&half_edge) {
            return false;
        }
        match error {
            E::Escalated { check, cause, .. } if read_off_the_centre(check) => {
                let size = match cause.margin.diagnostic_f64_for_error_text() {
                    geom_core::ErrorTextReading::Value(m) => m.abs(),
                    geom_core::ErrorTextReading::Enclosure { lo, hi } => lo.abs().max(hi.abs()),
                    geom_core::ErrorTextReading::Invalid => return false,
                };
                size <= self.bound()
            }
            E::ResidualExceeded { check, .. } if read_off_the_centre(check) => {
                self.eps < 1e-9 && self.bound() > self.eps
            }
            _ => false,
        }
    }
}

/// Every pose: `φ` (the seam's azimuth), `ψ` (the tilt), `L` (the stored
/// origin's offset along the rim's tangent, in the plane) and the
/// normal's sign. `ψ = 10⁻³` builds at every ε row; the smaller tilts
/// put the ellipse's semi-major axis at `10⁶`–`10⁷`.
#[test]
fn a_split_through_a_seam_vertex_returns_no_side_tier_three_refuses() {
    // Pinned red at the least ε since EMBEDCORNER's PR 11495: beside the
    // ellipse's rounding, the side reads a decided crossing into a corner
    // (`work/embedcorner/a-rim-near-a-node-at-root-escalate-refuses-a-less-b-on-its-into-corner-bend-since-pr-11495.md`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[test_utils::least_eps()],
        "a split through a seam vertex returns no side tier three refuses",
        &[
            "every finding is the ellipse's own rounding",
            "EdgeIntoCornerUnparted {",
            "cause: Cross(",
        ],
        a_split_through_a_seam_vertex_returns_no_side_tier_three_refuses_row,
    );
}

/// The row [`a_split_through_a_seam_vertex_returns_no_side_tier_three_refuses`] runs, under its pin.
fn a_split_through_a_seam_vertex_returns_no_side_tier_three_refuses_row() {
    let mut answered = 0;
    let mut refused_at_rest = 0;
    for phi in [2.2_f64, 0.9] {
        let cyl = cylinder(phi);
        let (c, s) = (phi.cos(), phi.sin());
        let v = Point3::new(c, s, 0.0);
        let along = Vec3::new(-s, c, 0.0);
        for psi in [1e-7_f64, 1.1e-7, 1e-6, 1e-3] {
            for l in [0.0, 0.02, 0.1, 0.18, 0.5] {
                for sign in [1.0, -1.0] {
                    let pose = format!("φ {phi} ψ {psi:e} L {l} sign {sign}");
                    let n = Vec3::new(c * psi.cos(), s * psi.cos(), psi.sin()) * sign;
                    let plane = topo::test_support::split_plane(v + along * l, n, tol());
                    match split(&cyl, &plane, tol()) {
                        Ok(r) => {
                            answered += 1;
                            let mut volume = 0.0;
                            for (word, part) in [("above", &r.above), ("below", &r.below)] {
                                let SplitPart::Body(b) = part else { continue };
                                if let Err(errors) = validate_geometric(b, tol()) {
                                    panic!(
                                        "{pose}: the {word} side is returned but fails tier 3: {errors:?}"
                                    );
                                }
                                volume += mass_properties(
                                    b,
                                    tol(),
                                    topo::test_support::pinned_resolution(tol()),
                                )
                                .unwrap_or_else(|e| {
                                    panic!(
                                        "{pose}: {word} measures: {e_at}",
                                        e_at = e.render(geom_brep::recourse::Reading::AtRest)
                                    )
                                })
                                .met()
                                .expect("the pinned resolution is met")
                                .volume;
                            }
                            assert!(
                                (volume - PI).abs() < 1e-6,
                                "{pose}: the sides hold the cylinder's π, not {volume}"
                            );
                        }
                        Err(SplitError::Finish(
                            ref err @ SplitFinishError::ResultNotAtRest {
                                findings: ref errors,
                                ..
                            },
                        )) => {
                            refused_at_rest += 1;
                            assert!(
                                psi < 1e-3
                                    || !errors
                                        .iter()
                                        .any(|e| matches!(e, ValidationError::Pcurve { .. })),
                                "{pose}: a tilt of 10⁻³ off the wall certifies the ellipse's \
                                 rows at every ε row: {errors:?}"
                            );
                            let seam = Seam::of(&cyl, &plane, psi, tol());
                            assert!(
                                !errors.is_empty()
                                    && errors.iter().all(|e| carrier_resolution(e, &seam)),
                                "{pose}: every finding is the ellipse's own rounding, ending \
                                 with no lever: {errors:?}"
                            );
                            let msg = err.render(geom_brep::recourse::Reading::Build);
                            assert!(
                                msg.contains("is not a finished body")
                                    && msg.contains(
                                        &errors[0].render(geom_brep::recourse::Reading::AtRest)
                                    ),
                                "{pose}: the refusal renders its first finding whole: {msg}"
                            );
                        }
                        Err(err) => {
                            assert!(
                                psi < 1e-3,
                                "{pose}: a tilt of 10⁻³ off the wall builds at every ε row: \
                                 {err:?}"
                            );
                            assert!(
                                !matches!(
                                    err,
                                    SplitError::Finish(SplitFinishError::ResultInvalid { .. })
                                ),
                                "{pose}: a side the at-rest gate refuses on the carrier's \
                                 findings is `ResultNotAtRest`: {err:?}"
                            );
                        }
                    }
                }
            }
        }
    }
    assert!(answered >= 20, "the ψ = 10⁻³ poses answer: {answered}");
    // Measured: 10 at ε = 1e-9. None at 1e-6, where the semi-axis's rounding
    // stays inside ε, and none at the least ε, where every smaller tilt
    // stops before a side is built.
    if tol().eps() == 1e-9 {
        assert!(
            refused_at_rest > 0,
            "the witness poses reach the at-rest gate at ε = {:e}",
            tol().eps()
        );
    } else {
        test_utils::vacuity::clause_not_asked(
            "a_split_through_a_seam_vertex_returns_no_side_tier_three_refuses",
            "a pose reaches the at-rest gate",
            "no pose does at this ε; every pose's own check ran",
        );
    }
    eprintln!(
        "SEAM-TILT eps={:e}: answered {answered}, refused at the at-rest gate {refused_at_rest}",
        tol().eps()
    );
}
