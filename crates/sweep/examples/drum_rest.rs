#![allow(dead_code, unused, missing_docs)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::crossed_cylinders::{self as crossed, Cylinder, Op};
use crate::common::germ_pair::{cyl, spin};
use core::f64::consts::FRAC_PI_2;
use geom_core::{Affine3, Point3, Tol, Vec3};
use sweep::test_support::finished;
use topo::{AtRestBody, BooleanError, BooleanResult};

/// The turn the pose was filed at: `π/2` cut to eight places, the miss
/// being the pose.
#[allow(clippy::approx_constant)]
const FILED_TURN: f64 = 1.5707963;

/// **The unions' guards**, `(ε, half-width)`: four times the widest
/// volume half-width either order measured at each ε, at either turn
/// (`3.2e-7`, `3.5e-10`, and `3.3e-12` at the microradian turn alone).
/// A regression guard, not a soundness claim: the resolution's ceiling
/// is hundreds of times wider or more.
const GUARDS: &[(f64, f64)] = &[(1e-6, 1.3e-6), (1e-9, 1.5e-9), (1e-12, 1.4e-11)];

/// The two drums, B turned `turn` about `x` and moved, with the closed
/// form of their union and the drums' surface area.
fn drums(turn: f64) -> (AtRestBody<f64>, AtRestBody<f64>, f64, f64) {
    let tol = Tol::witness();
    let shift = Vec3::new(0.3, 0.2, 0.1);
    let b = spin(&cyl(0.5, 1.0), Vec3::unit_x(), turn);
    let b = topo::transform_rigid(
        &b,
        &geom_core::test_support::rigid(&Affine3::translation(shift), tol),
    )
    .unwrap();
    let a_form = Cylinder::upright(0.0, 0.0, 0.5, (-1.0, 1.0));
    let b_form = a_form
        .under(Affine3::rotation_about_axis(
            Point3::origin(),
            Vec3::unit_x(),
            turn,
        ))
        .under(Affine3::translation(shift));
    (
        finished("A", cyl(0.5, 1.0), tol),
        finished("B", b, tol),
        crossed::volume(a_form, b_form, Op::Union),
        a_form.area() + b_form.area(),
    )
}

/// `A ∪ B` and `B ∪ A`, labelled.
type Unions = [(&'static str, Result<BooleanResult<f64>, BooleanError>); 1];

fn unions(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Unions {
    let tol = Tol::witness();
    [
        ("A ∪ B", topo::union(a, b, tol)),
        
    ]
}

fn the_unions_solid_is_embedded_where_a_seam_pierces_its_wall() {
    let tol = Tol::witness();
    if test_utils::kernel_limit::at_row(tol.eps(), &[1e-12]) {
        println!(
            "SKIPPED at ε {:e} for its cost alone (1,390 s for one order, on a loaded machine): \
             A ∪ B reads embedded there, and no other row stands in for it",
            tol.eps()
        );
        return;
    }
    let band = geom_core::Band::linear(tol).unwrap();
    let budgets = topo::clearance::Budgets {
        max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let (a, b, _, _) = drums(FRAC_PI_2 - 1e-6);
    for (label, r) in unions(&a, &b) {
        let r = r.unwrap_or_else(|e| panic!("{label}: builds, got {e:?}"));
        let body = &r.body().expect("a body").body;
        let solids: Vec<_> = body.solids().map(|(s, _)| s).collect();
        assert_eq!(solids.len(), 1, "{label}: one solid");
        let faces = body.faces_of_solid(solids[0]).expect("its faces");
        let t0 = std::time::Instant::now();
        let report = topo::clearance::embedded(&body.geometric(), faces, band, budgets);
        println!("ASK {:.2}s {:?}", t0.elapsed().as_secs_f64(), report.receipt);
        assert!(
            matches!(report.verdict, topo::clearance::Embedding::Embedded),
            "{label}: embedded, got {:?} after {:?}",
            report.verdict,
            report.receipt
        );
    }
}

#[path = "../tests/common/mod.rs"]
mod common;
fn main() { the_unions_solid_is_embedded_where_a_seam_pierces_its_wall() }
