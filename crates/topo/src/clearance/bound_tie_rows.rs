//! **A wall at its required clearance holds** (DESIGN `[verdicts.bound]`).
//! A 60 × 40 × 30 mm box shelled to 2 mm, and the inner and outer face of
//! one wall asked to stand at least `c` apart: two parallel planes 2 mm
//! apart, upright and turned about a skew axis.
//!
//! - `c` short of the wall by 40ε, or by ε/2, or at it, or past it by
//!   ε/2: it holds, on the root pair alone. Red where a margin that holds
//!   the bound and reaches above it is read undecided: the walk splits
//!   every pair to the pair budget and refuses (the box's enclosure for
//!   the upright wall, the support and depth gaps for the turned one).
//! - `c` past the wall by 40ε: violated, a verified pair at 2 mm.
//!
//! A bound past the wall by more than ε and less than Kε is in the band,
//! and no verdict there is pinned here: it refuses at the pair budget
//! after some eight seconds
//! (`work/clear/a-wall-in-the-band-past-its-required-clearance-refuses-by-budget.md`).
//!
//! The one-sided reading itself is `geom_core::k_stats::decide_bound`,
//! and its edges are its own rows' there.

use super::{BoundVerdict, Budgets, ClearanceBound, DEFAULT_MAX_CELL_DEPTH, Side, Sweep, Which};
use crate::test_support::finished;
use crate::test_support_fixtures::brick;
use geom_core::{Band, RigidMotion, Tol, UnitVec3, Vec3};

const WALL: f64 = 2e-3;

#[test]
fn a_wall_at_its_required_clearance_holds() {
    let tol = Tol::witness();
    let (band, eps) = (Band::linear(tol).unwrap(), tol.eps());
    for turned in [false, true] {
        let mut b = brick::<f64>((0.0, 0.06), (0.0, 0.04), (0.0, 0.03), tol);
        if turned {
            let axis = UnitVec3::new(
                Vec3::new(1.0, -2.0, 0.5),
                geom_core::test_support::StandIn::Reading,
                band,
            )
            .unwrap();
            b = crate::transform_rigid(&b, &RigidMotion::rotation(axis, 0.9).unwrap()).unwrap();
        }
        let operand = finished("the box", b, tol);
        let outer = operand.faces().map(|(k, _)| k).next().unwrap();
        let shelled = crate::shell(&operand, WALL, tol, geom_core::WorkAllowance::ONE).unwrap();
        let inner = shelled.naming.inner_of(outer).unwrap();
        let body = &*shelled.body;
        let side = |face, which| {
            Side {
                body,
                faces: vec![face],
            }
            .windows(
                which,
                geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
            )
            .unwrap()
        };
        let (wa, wb) = (side(outer, Which::First), side(inner, Which::Second));
        for (k, holds) in [
            (-40.0, true),
            (-0.5, true),
            (0.0, true),
            (0.5, true),
            (40.0, false),
        ] {
            let sweep = Sweep {
                bound: ClearanceBound::at_least(WALL + k * eps),
                band,
                budgets: Budgets {
                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 65_536,
                },
            };
            let report = sweep.run(&wa, &wb, true, |candidate| {
                let (ask, over) = (candidate.ask(), candidate.enclosure());
                let (la, lb) = candidate.on_face_stations();
                la.iter()
                    .flat_map(|&a| lb.iter().map(move |&b| (a, b)))
                    .find_map(|(a, b)| ask.confirms(over.separation(a, b), band).ok())
                    .ok_or_else(|| "no pair of stations answers".to_owned())
            });
            let what = format!(
                "turned {turned}, at least the wall plus {k}ε: {:?} {:?}",
                report.verdict, report.receipt
            );
            if holds {
                assert!(matches!(report.verdict, BoundVerdict::Holds), "{what}");
                assert!(report.receipt.splits == 0, "decided at the root: {what}");
            } else {
                assert!(
                    matches!(report.verdict, BoundVerdict::Violated(())),
                    "{what}"
                );
            }
        }
    }
}
