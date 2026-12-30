//! **An ℝ³ edge ends at a node only where the node stands within ε of
//! its end** (C2's node end, `ssi::certify`'s `cube_ends`), at a cone's
//! apex and at a crossing tangency, through both doors that certify such
//! an edge: [`certify_rung3`], the section's, and [`EdgeCurve::certify`],
//! the edge's at rest.
//!
//! The carriers are exact, on both surfaces everywhere, so the one thing a
//! pose varies is where its end stands: `off` ε along the section from the
//! node, past it where positive. Within ε either side both doors certify,
//! the chain ending in the node's cube. Past ε, on either side, both
//! refuse and name limb 3: the tube's transverse enclosure holds the node,
//! where the two gradients are parallel (a crossing) or the cone has none
//! (an apex). The one pose another limb reaches first is the edge's end
//! past an apex: it stands on the double cone's other half, `off` ε from the
//! apex, which is the cone's nearest point, and the cone's residual refuses it
//! there.
//!
//! Red, each with the pose it reds at, under:
//!
//! - an apex, or a crossing, taken as the end's wherever it is found, 40 ε
//!   off (`1.1` past, and every pose past ε after it);
//! - the band's escalation read for its zero (`1.1`);
//! - no end taken as at a node (`0` to `0.9`);
//! - the apex, a point of the cone, not read as one by its residual (`0.9`,
//!   past the apex and within ε of it).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4};
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, Surface};
use geom_brep::ssi::{SsiOperand, SsiTube, certify_rung3};
use geom_brep::{
    AnalyticRung3Refusal, CertCheck, CertifyError, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec,
    NurbsLane, Rung3Limb, SsiError, SsiLimb, SurfaceKey, SurfacePair,
};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};
use slotmap::SlotMap;

use crate::shared::tol::band;

/// The 45° cone about `z`, its apex at the origin.
fn cone() -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        geom::ConeSlope::fixture_half_angle(FRAC_PI_4),
    ))
}

/// The plane `x = 0`, which cuts [`cone`] in two rulings through the apex.
fn plane() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_x(), Vec3::unit_y()),
    }
}

/// The rod along `x` about `(0, 0, 1)` of radius `1/√2`: a crossing
/// tangency with [`cone`] at `(0, ½, ½)`.
fn rod() -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_x(), Vec3::unit_y()),
        radius: geom::Radius::fixture(FRAC_1_SQRT_2, geom_core::Tol::witness()),
    }
}

/// The section's parameter at each break, zero at the node and one metre a
/// unit there: spans that halve toward the node, and the end `off` from it.
fn breaks(off: f64) -> Vec<f64> {
    let mut s: Vec<f64> = (0..=14).map(|k| -0.2 * 0.5f64.powi(k)).collect();
    assert!(
        s[s.len() - 1] < off,
        "FIXTURE: the end {off:e} stands past the last break"
    );
    s.push(off);
    s
}

/// The ruling `y = z` into [`cone`]'s apex, over the breaks `s`.
fn ruling(s: &[f64]) -> NurbsCurve3<f64> {
    let (lo, hi) = (s[0], s[s.len() - 1]);
    let mut knots = vec![0.0];
    knots.extend(s.iter().map(|x| (x - lo) / (hi - lo)));
    knots.push(1.0);
    let at = |x: f64| Point3::new(0.0, -x * FRAC_1_SQRT_2, -x * FRAC_1_SQRT_2);
    NurbsCurve3::new(
        KnotVector::clamped(knots, 1).unwrap(),
        s.iter().map(|&x| at(x)).collect(),
        vec![1.0; s.len()],
    )
    .unwrap()
}

/// The section of [`cone`] and [`rod`] on the plane `z = ½ + x/√2`, an
/// ellipse through the crossing, exact as a rational quadratic over the
/// breaks `s`.
fn ellipse(s: &[f64]) -> NurbsCurve3<f64> {
    let (lo, hi) = (s[0], s[s.len() - 1]);
    let map = |c: f64, s: f64| {
        Point3::new(
            FRAC_1_SQRT_2 + c,
            s * FRAC_1_SQRT_2,
            1.0 + c * FRAC_1_SQRT_2,
        )
    };
    let node = 3.0 * FRAC_PI_4;
    let (mut ctl, mut w, mut knots) = (Vec::new(), Vec::new(), vec![0.0; 3]);
    let a = node + lo;
    ctl.push(map(a.cos(), a.sin()));
    w.push(1.0);
    for p in s.windows(2) {
        let (m, half) = (node + 0.5 * (p[0] + p[1]), 0.5 * (p[1] - p[0]));
        ctl.push(map(m.cos() / half.cos(), m.sin() / half.cos()));
        w.push(half.cos());
        let b = node + p[1];
        ctl.push(map(b.cos(), b.sin()));
        w.push(1.0);
        let k = (p[1] - lo) / (hi - lo);
        knots.extend([k, k]);
    }
    knots.push(1.0);
    NurbsCurve3::new(KnotVector::clamped(knots, 2).unwrap(), ctl, w).unwrap()
}

/// The verdict of [`EdgeCurve::certify`], the edge's door.
fn at_rest(
    c: &NurbsCurve3<f64>,
    (a, b): (&Surface<f64>, &Surface<f64>),
) -> Result<(), CertifyError> {
    let carrier = Curve3::Nurbs(Arc::new(c.clone()));
    let mut arena: SlotMap<SurfaceKey, Surface<f64>> = SlotMap::with_key();
    let (k1, k2) = (arena.insert(a.clone()), arena.insert(b.clone()));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(k1, k2),
            selector: geom_brep::CurveSelector::Witness(carrier.eval(0.5)),
        },
        carrier: geom_brep::StatedCurve::new(carrier.clone()),
        param_start: 0.0,
        param_end: 1.0,
    };
    EdgeCurve::certify(
        spec,
        carrier.eval(0.0),
        carrier.eval(1.0),
        |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        band(),
        NurbsLane::certified(),
    )
    .map(|_| ())
}

/// Both doors' verdicts on the chain of [`cone`] and `partner` that
/// `carrier` lays, its end `off` ε from the node for each `off`: a node's
/// end within ε of it, and limb 3's refusal past ε, on either side.
fn ends_at_the_node_within_eps(
    partner: &Surface<f64>,
    carrier: fn(&[f64]) -> NurbsCurve3<f64>,
    names_the_node: fn(f64, &SsiError, &CertifyError) -> bool,
) {
    let cone = cone();
    for off in [0.0, 0.9, -0.9, 1.1, 35.0, -1.1, -10.0] {
        let c = carrier(&breaks(off * band().zero()));
        let section = certify_rung3(
            &c,
            None,
            &SsiOperand::Analytic(&cone),
            &SsiOperand::Analytic(partner),
            1.0,
            band(),
        )
        .map(|c| c.tube);
        let edge = at_rest(&c, (&cone, partner));
        if off.abs() < 1.0 {
            assert!(
                matches!(
                    section,
                    Ok(SsiTube::Spatial {
                        nodes: [None, Some(_)],
                        ..
                    })
                ),
                "{off} ε past the node, the section's door: {section:?}"
            );
            assert_eq!(edge, Ok(()), "{off} ε past the node, the edge's door");
        } else {
            let (Err(section), Err(edge)) = (&section, &edge) else {
                panic!("{off} ε past the node, both doors refuse: {section:?}, {edge:?}");
            };
            assert!(
                names_the_node(off, section, edge),
                "{off} ε past the node, the tube is refused: {section:?}, {edge:?}"
            );
        }
    }
}

/// The cone has no gradient at its apex, so every rung of the tube's
/// ladder is refused there. The cone ends at its apex, so an end past it is
/// refused by its residual against the cone.
#[test]
fn an_edge_ends_at_an_apex_only_within_eps_of_it() {
    ends_at_the_node_within_eps(&plane(), ruling, |off, section, edge| {
        let named = match edge {
            CertifyError::AnalyticRung3(AnalyticRung3Refusal::Tube(_)) => off < 0.0,
            CertifyError::Escalated {
                check: CertCheck::SurfaceResidual { .. },
                ..
            }
            | CertifyError::ResidualExceeded {
                check: CertCheck::SurfaceResidual { .. },
                ..
            } => off > 0.0,
            _ => false,
        };
        named && matches!(section, SsiError::TubeProbeSilent { rungs, refused } if rungs == refused)
    });
}

/// The two gradients are parallel at a crossing, so the tube's
/// transversality straddles zero there.
#[test]
fn an_edge_ends_at_a_crossing_only_within_eps_of_it() {
    ends_at_the_node_within_eps(&rod(), ellipse, |_, section, edge| {
        matches!(
            section,
            SsiError::CertificateEscalated {
                limb: SsiLimb::Tube,
                ..
            }
        ) && matches!(
            edge,
            CertifyError::AnalyticRung3(AnalyticRung3Refusal::Escalated {
                limb: Rung3Limb::Tube,
                ..
            })
        )
    });
}
