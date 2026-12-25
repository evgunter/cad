//! The PR's two rows, run alone (`cargo test -p sweep --example r10929_rows`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code, unused_imports)]
#[path = "../../topo/tests/a_band_cut_at_its_hole_alone.rs"]
mod band;
use geom_core::{Point2, Point3, Tol, Vec3};
use sweep::test_support::finished;
use topo::splitting::split;
use topo::validate::validate_geometric;
fn tol() -> Tol { Tol::witness() }
fn volume(half: &(impl topo::test_support::Finishing<Scalar = f64> + Clone)) -> f64 {
    topo::test_support::pinned_volume("half", &finished("half", half.clone(), tol()), tol()).volume
}
fn main() {}
#[test]
fn a_cut_at_the_edge_two_walls_meet_in_copies_it() {
    let p = |x: f64, y: f64| (Point2::new(x, y), 0.0);
    let half_turn = finished(
        "the half turn",
        sweep::test_support::revolved_about_y(
            vec![
                p(0.0, 0.0),
                p(1.0, 0.0),
                p(1.0, 1.0),
                p(0.5, 2.0),
                p(0.0, 2.0),
            ],
            sweep::Revolution::Partial(core::f64::consts::PI),
            tol(),
        ),
        tol(),
    );
    let pi = core::f64::consts::PI;
    // Half the cylinder, and half the frustum `π/3 · (1 + 1/2 + 1/4)`.
    let (below, above) = (pi / 2.0, pi / 6.0 * 1.75);
    for up in [1.0, -1.0] {
        let plane = topo::test_support::split_plane(
            Point3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, up, 0.0),
            tol(),
        );
        let r = split(&half_turn, &plane, tol()).unwrap();
        let want = if up > 0.0 {
            [above, below]
        } else {
            [below, above]
        };
        for (part, want) in [&r.above, &r.below].into_iter().zip(want) {
            let half = part.body().expect("both sides hold material");
            assert_eq!(validate_geometric(half, tol()), Ok(()), "{up:+}");
            let got = volume(half);
            assert!((got - want).abs() < 1e-9, "{up:+}: {got}, want {want}");
        }
        let arcs = half_turn
            .edges()
            .filter(|&(e, _)| {
                topo::query::edge_carrier_kind(&half_turn, e) == Some(geom::CurveKind::Circle)
            })
            .map(|(e, _)| e)
            .collect::<Vec<_>>();
        let copied = r.naming.edge_copies.rows();
        assert!(
            copied.iter().any(|(_, of)| arcs.contains(of)),
            "{up:+}: {copied:?} copies no arc"
        );
    }
}
