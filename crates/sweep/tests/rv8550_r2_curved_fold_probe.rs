//! Reviewer R2's probe of PR 8550: a curved class through the n-ary
//! fold. Three stacked rods whose walls' descriptions step, so each
//! adjacent pair of walls reads one carrier and the third rod's wall
//! stands twice a step off the first's record.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::circle_split;
use sweep::test_support::{extruded, finished, sketch_at};
use topo::AtRestBody;

fn tol() -> Tol {
    Tol::witness()
}

fn rod(z0: f64, radius: f64) -> AtRestBody<f64> {
    let rim = circle_split(Point2::new(0.0, 0.0), radius, 2, 0.0, tol())
        .expect("the two-arc rim authors");
    finished(
        "the rod",
        extruded(sketch_at(z0), vec![rim.into()], 1.0, tol()),
        tol(),
    )
}

/// Prints how the fold of three rods ends at each radius step (in ε).
#[test]
fn three_stacked_rods_whose_radii_step_print_their_end() {
    let eps = tol().eps();
    for step in [0.0, 0.4, 0.8, 6.0] {
        let rods = [
            rod(0.0, 1.0),
            rod(1.0, 1.0 + step * eps),
            rod(2.0, 1.0 + 2.0 * step * eps),
        ];
        let members: Vec<topo::NaryMember<'_, f64>> = rods
            .iter()
            .zip(0..)
            .map(|(body, rank)| topo::NaryMember { body, rank })
            .collect();
        let run = topo::nary_boolean(
            topo::NaryOp::Union,
            &members,
            topo::SweepStrategy::Realized,
            tol(),
        );
        match &run.end {
            topo::NaryEnd::Refused(topo::NaryRefusal::Step { member, error }) => println!(
                "rods step {step}ε: refused at member {member}: kind {:?}: {}",
                error.kind(),
                error.to_string().chars().take(500).collect::<String>()
            ),
            other => println!(
                "rods step {step}ε: {}",
                format!("{other:?}").chars().take(200).collect::<String>()
            ),
        }
    }
}
