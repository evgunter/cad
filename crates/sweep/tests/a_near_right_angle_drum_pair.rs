//! **A drum pair a hair short of square reads its pierces' sector side
//! by the bound's departure.** The drum `cyl(0.5, 1.0)` against itself,
//! B turned about `x` by `π/2 − δ` and moved by `(0.3, 0.2, 0.1)`. A's
//! seam pierces B's wall twice, and at each pierce the section leaves
//! along A's sector bisector to within the miss: the bisector departs
//! B's tangent plane at a slope of about `0.92·δ`, while its curvature
//! charge `s²·R/4` is decided Zero. A bound with a curve behind it reads
//! its side where that curve goes past the pierce, by its departure
//! (`boolean::sectors::side_read`); a bound that reaches the charged
//! reading instead (`charged_read`) is refused on the charge's Zero.
//! Where the departure decides, both member orders of the union build at
//! the crossed cylinders' sliced volume (`common::crossed_cylinders`).
//!
//! - `δ = 1e-6`: the departure decides at the default band and both
//!   orders build SOUND; at 1e-6 the body's enclosure is wider than the
//!   shared budget (pinned); at 1e-12 the bound reaches the charged
//!   reading, which refuses the charge's Zero (pinned).
//! - `δ ≈ 2.68e-8`, the turn `1.5707963` the pose was filed at: its
//!   first-order rise (8.4e-9) is in the default band, and the departure
//!   decides, so both orders build SOUND there too, and at 1e-12 as well:
//!   the turn closer to square builds where the microradian turn refuses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::crossed_cylinders::{self as crossed, Cylinder, Op};
use crate::common::differential::outcome;
use crate::common::germ_pair::{cyl, spin};
use core::f64::consts::FRAC_PI_2;
use geom_core::{Affine3, Point3, Tol, Vec3};
use sweep::test_support::finished;
use topo::{AtRestBody, BooleanError, BooleanResult};

/// The turn the pose was filed at: `π/2` cut to eight places, the miss
/// being the pose.
#[allow(clippy::approx_constant)]
const FILED_TURN: f64 = 1.5707963;

/// The two drums, B turned `turn` about `x` and moved, with the closed
/// form of their union.
fn drums(turn: f64) -> (AtRestBody<f64>, AtRestBody<f64>, f64) {
    let tol = Tol::witness();
    let shift = Vec3::new(0.3, 0.2, 0.1);
    let b = spin(&cyl(0.5, 1.0), Vec3::unit_x(), turn);
    let b = topo::transform_rigid(
        &b,
        &geom_core::test_support::rigid(&Affine3::translation(shift), tol),
    )
    .unwrap();
    let want = crossed::volume(
        Cylinder::upright(0.0, 0.0, 0.5, (-1.0, 1.0)),
        Cylinder::upright(0.0, 0.0, 0.5, (-1.0, 1.0))
            .under(Affine3::rotation_about_axis(
                Point3::origin(),
                Vec3::unit_x(),
                turn,
            ))
            .under(Affine3::translation(shift)),
        Op::Union,
    );
    (
        finished("A", cyl(0.5, 1.0), tol),
        finished("B", b, tol),
        want,
    )
}

/// `A ∪ B` and `B ∪ A`, labelled.
type Unions = [(&'static str, Result<BooleanResult<f64>, BooleanError>); 2];

fn unions(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Unions {
    let tol = Tol::witness();
    [
        ("A ∪ B", topo::union(a, b, tol)),
        ("B ∪ A", topo::union(b, a, tol)),
    ]
}

/// Both orders build SOUND at the closed form.
fn sound(turn: f64) {
    let tol = Tol::witness();
    let (a, b, want) = drums(turn);
    for (label, r) in unions(&a, &b) {
        let line = outcome(r, want, tol);
        assert!(line.starts_with("OK SOUND"), "turn {turn}, {label}: {line}");
    }
}

/// **A microradian short of square, the departure decides the bound's
/// side at the default band**, and both orders build SOUND. At 1e-12 the
/// bound reaches the charged reading, which refuses the charge's Zero
/// (1.05e-13) in both orders.
#[test]
fn a_turn_a_microradian_short_of_square_builds_at_its_sliced_volume() {
    // Pinned red at 1e-6: the union's enclosure holds the closed form and
    // is wider than the row's ceiling
    // (`work/spiricarm/main-red-three-cylinder-pair-volume-pads-pass-the-fixed-budget-at-1e-6.md`).
    // Pinned red at 1e-12: the sector bound reaches the charged reading
    // there, which refuses the charge's Zero
    // (`work/splice/the-microradian-drum-unions-sector-bound-reads-no-departure-at-1e-12.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6],
        "a microradian short of square",
        &["A ∪ B: OK BAD", "v=2.660151792 pad=2.5e-7 want=2.660151791"],
        || sound(FRAC_PI_2 - 1e-6),
    );
}

/// **At the filed turn both orders build SOUND at the default band**:
/// the bound's first-order rise is in band, and its departure past the
/// pierce decides its side. At 1e-6 the rise is in the zero band and the
/// union builds at its sliced volume over the budget, as the microradian
/// turn's does.
#[test]
fn the_filed_turn_builds_at_its_sliced_volume_at_the_default_band() {
    let eps = Tol::witness().eps();
    if test_utils::kernel_limit::at_row(eps, &[1e-12]) {
        println!(
            "SKIPPED at ε {eps:e} for its cost alone (878 s, probe 48283270613): both orders \
             build SOUND at the closed form there, and no other row stands in for it"
        );
        return;
    }
    if test_utils::kernel_limit::at_row(eps, &[1e-6]) {
        let (a, b, want) = drums(FILED_TURN);
        for (label, r) in unions(&a, &b) {
            let line = outcome(r, want, Tol::witness());
            assert!(
                line.starts_with("OK BAD") && line.contains("want=2.660151791"),
                "{label}: builds over the budget: {line}"
            );
        }
        return;
    }
    sound(FILED_TURN);
}

/// **The union's own embedding ask refuses where a wall stuck at the
/// pierce meets its partner's row, not at the depth floor.** Each order's
/// one solid is asked of the verdict door at the gate's budget. One
/// wall's part is stuck at the vertex where A's seam pierces B's wall,
/// and its partner's part there is bounded by the section, a row no
/// carrier signs (`injective::unsigned_by_row`): no arm reads the cells
/// holding that vertex at any depth, so the walk refuses on reaching
/// them. [`EARLY`] tells that refusal from the same refusal read at the
/// depth floor.
#[test]
fn the_unions_ask_refuses_where_the_stuck_wall_meets_the_row() {
    unions_ask_refuses_early();
}

/// **The most splits an early refusal takes.** Each order's ask refuses
/// early in 221 to 278 splits at the default band and at 1e-6, and at the
/// depth floor in 935 to 1,630 (`unsigned_by_row` acting nowhere), as
/// measured on main `47fbdfc848`. 512 sits about 1.8 times past the most
/// of the first and short of the least of the second. The ceiling itself
/// guards the first count; nothing re-takes the second, since only a walk
/// with the reading disabled reaches it, so a walk change that brings the
/// depth-floor refusal under 512 leaves this row green and separating
/// nothing: re-take it then.
const EARLY: usize = 512;

fn unions_ask_refuses_early() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let budgets = topo::clearance::Budgets {
        max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let (a, b, _) = drums(FRAC_PI_2 - 1e-6);
    for (label, r) in unions(&a, &b) {
        let r = r.unwrap_or_else(|e| panic!("{label}: builds, got {e:?}"));
        let body = &r.body().expect("a body").body;
        let solids: Vec<_> = body.solids().map(|(s, _)| s).collect();
        assert_eq!(solids.len(), 1, "{label}: one solid");
        let faces = body.faces_of_solid(solids[0]).expect("its faces");
        let report = topo::clearance::embedded(&body.geometric(), faces, band, budgets);
        assert!(
            matches!(
                report.verdict,
                topo::clearance::Embedding::Refused(topo::clearance::EngineRefusal::Uncertified {
                    arm: topo::clearance::CertificateArm::Departure,
                    shared: topo::clearance::SharedCell::Edge(_),
                    ..
                })
            ),
            "{label}: refuses the departure at an edge, got {:?}",
            report.verdict
        );
        assert!(
            report.receipt.splits <= EARLY,
            "{label}: refuses where the stuck wall meets the row, not at the depth floor: {} \
             splits",
            report.receipt.splits
        );
    }
}

/// Probe only: prints both orders' judged lines and asks, then panics.
#[test]
fn zz_probe_the_microradian_union_lines() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let budgets = topo::clearance::Budgets {
        max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let (a, b, want) = drums(FRAC_PI_2 - 1e-6);
    let mut out = vec![format!("eps {:e} want {want:.15}", tol.eps())];
    for (label, r) in unions(&a, &b) {
        let ask = r.as_ref().ok().and_then(|r| r.body()).map(|bb| {
            let body = &bb.body;
            let solids: Vec<_> = body.solids().map(|(s, _)| s).collect();
            let faces = body.faces_of_solid(solids[0]).expect("its faces");
            let nf = faces.len();
            let report = topo::clearance::embedded(&body.geometric(), faces, band, budgets);
            let v = format!("{:?}", report.verdict);
            let v: String = v.chars().take(200).collect();
            format!(
                "solids={} faces={nf} splits={} verdict={v}",
                solids.len(),
                report.receipt.splits
            )
        });
        let j = crate::common::differential::judged(r, Some(want), tol);
        out.push(format!(
            "{label}: {} || v={:?} pad={:?} |v-want|={:?} stop={:?} verdict={:?} ask={:?}",
            j.line,
            j.volume,
            j.pad,
            j.volume.map(|v| (v - want).abs()),
            j.stop,
            j.verdict,
            ask
        ));
    }
    panic!("PROBE\n{}", out.join("\n"));
}
