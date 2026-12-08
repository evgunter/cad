//! **A revolve by a whole fraction of a turn meshes alike however its
//! angle was read.** A unit cylinder, a cone to its apex and a ball,
//! each revolved by a quarter, a half and three quarters of a turn
//! through the public doors, the angle read exactly, three ulps either
//! side and `10⁻¹³` either side: at a δ where every step is the angular
//! cap's (`δ = 10³`, every theorem vacuous) and at one where every step
//! is its theorem's, under the cap (`δ = 0.05`: the cylinder's 0.64, the
//! cone's 0.76, the sphere's 0.45, against 0.88), each (body, fraction,
//! δ) meshes closed to one triangle count. With the cap at a round
//! fraction of a turn a window a few ulps long counted one piece more.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use geom_core::{Point2, Tol};
use profile::ProfileLoop;
use profile::RawLoop as _;
use profile::test_support::bulge_loop;
use sweep::{Revolution, revolve};
use topo::Body;

use crate::common::{axis_y, validated};

/// A profile loop, built afresh for each revolve.
type Profile = fn() -> ProfileLoop<f64>;

fn turned(lp: ProfileLoop<f64>, angle: f64) -> Body<f64> {
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(angle),
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body()
}

/// The angle read three ulps and `10⁻¹³` either side of `exact`.
fn reads(exact: f64) -> Vec<f64> {
    let (mut up, mut down) = (exact, exact);
    for _ in 0..3 {
        (up, down) = (up.next_up(), down.next_down());
    }
    vec![exact, up, down, exact + 1e-13, exact - 1e-13]
}

#[test]
fn a_revolve_by_a_whole_fraction_of_a_turn_meshes_alike_however_it_was_read() {
    let bodies: [(&str, Profile); 3] = [
        ("cylinder", || {
            ProfileLoop::polygon([
                Point2::new(0.0, 0.0),
                Point2::new(1.0, 0.0),
                Point2::new(1.0, 1.0),
                Point2::new(0.0, 1.0),
            ])
        }),
        ("cone", || {
            ProfileLoop::polygon([
                Point2::new(0.0, 0.0),
                Point2::new(1.0, 0.0),
                Point2::new(0.0, 1.0),
            ])
        }),
        ("ball", || {
            bulge_loop(vec![
                (Point2::new(0.0, -1.0), 1.0),
                (Point2::new(0.0, 1.0), 0.0),
            ])
        }),
    ];
    for (what, lp) in bodies {
        for quarters in [1.0_f64, 2.0, 3.0] {
            for delta in [1e3, 0.05] {
                let counts: Vec<(f64, usize)> = reads(quarters * TAU / 4.0)
                    .into_iter()
                    .map(|angle| {
                        let body = turned(lp(), angle);
                        let mesh = mesh::tessellate(&body, delta, Tol::witness())
                            .unwrap_or_else(|e| panic!("{what} by {angle}, δ {delta}: {e:?}"));
                        mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| {
                            panic!("{what} by {angle}, δ {delta}: a closed mesh, got {e:?}")
                        });
                        let n = mesh.patches.iter().map(|p| p.triangles.len()).sum();
                        (angle, n)
                    })
                    .collect();
                assert!(
                    counts.iter().all(|&(_, n)| n == counts[0].1),
                    "{what} by {quarters} quarter turns, δ {delta}: {counts:?}"
                );
            }
        }
    }
}
