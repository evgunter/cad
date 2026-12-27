//! Review: a thin triangle of a post wholly under a round post, by the public
//! doors alone. The one is over the other, so it does not release.
#![allow(clippy::unwrap_used, clippy::print_stdout)]
use geom_core::{Band, Point2, Tol, UnitVec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{extruded, finished, sketch_at};
use topo::{FinishedBody as _, Release, releases_along};

#[test]
fn a_post_under_a_round_one_is_not_released() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let post = |c: &[(f64, f64, f64)], z: f64| {
        let c = c.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect();
        finished("a post", extruded(sketch_at(z), vec![bulge_loop(c)], 0.3, tol), tol)
    };
    let mut wrong = 0;
    for (tri, (x, y), r) in [
        (
            [(-0.2031875982832143, -0.6906646395433365, 0.0), (0.007352671317910772, -0.5019368890263431, 0.0), (-0.033096252020430164, -0.5186913816564735, 0.0)],
            (-0.4909832629001345, -0.11885464797145495),
            0.6402593013371287,
        ),
        (
            [(-0.26094122292795163, 0.43582139105080886, 0.0), (-0.5920088496057517, 0.166913301327674, 0.0), (-0.5148581912647784, 0.19887015035851807, 0.0)],
            (0.088549204909939, -0.34661366968857044),
            0.8613110415241503,
        ),
    ] {
        let low = post(&tri, 0.0);
        let high = post(&[(x - r, y, 1.0), (x + r, y, 1.0)], 0.7);
        for (a, b, _) in tri {
            assert!((a - x).hypot(b - y) < r, "a corner is out of the round post");
        }
        let mut all = high.into_body();
        topo::graft_disjoint(&mut all, &low).unwrap();
        let all = finished("both", all, tol);
        let says = releases_along(&all, UnitVec3::exact_z(), band, tol);
        println!("{says:?}");
        wrong += usize::from(matches!(says, Release::Proven));
    }
    assert_eq!(wrong, 0, "said to release");
}
