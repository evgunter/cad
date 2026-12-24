//! **Reviewer rows: the searches that no row pinned name what stands**
//! (PR 10503): the section certificate's walk, the result sort's shells, and
//! a placed copy against another. Each is red where its search answers a
//! candidate that stands clear.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Bracket, CandidateRead, MarkItem};
use geom_core::{RigidMotion, Tol, Vec3};
use sweep::test_support::{ball_poled_z, brick, finished};
use topo::{AtRestBody, BooleanResult};

const UNIT: (f64, f64) = (0.0, 1.0);

fn cube((lo, hi): (f64, f64)) -> AtRestBody<f64> {
    let at = (lo, hi);
    finished(
        "a cube",
        brick::<f64>(at, at, at, Tol::witness()),
        Tol::witness(),
    )
}

/// The candidates that `run` leaves standing in the search `site`, each
/// once, in ascending order.
fn standing(site: &str, run: impl FnOnce()) -> Vec<[u32; 2]> {
    let bracket = Bracket::open();
    run();
    let marks = bracket.finish().marks;
    let stands = |item| match item {
        MarkItem::Named(CandidateRead::Stands, pair) => Some(pair),
        _ => None,
    };
    let of_site = marks.iter().filter(|m| m.site.name == site);
    let mut out: Vec<_> = of_site.filter_map(|m| stands(m.item)).collect();
    out.sort_unstable();
    out.dedup();
    out
}

fn builds(built: Result<BooleanResult<f64>, topo::BooleanError>) -> AtRestBody<f64> {
    match built {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{other:?}"),
    }
}

/// A ball whose seam passes a cube's side by meets it in a circle that no
/// edge crosses: the certificate refuses that one pair, and the operation
/// cuts the circle in.
#[test]
fn a_circle_no_edge_crosses_stands_in_the_section_certificates_walk() {
    let tol = Tol::witness();
    let unit = cube(UNIT);
    let ball = finished(
        "a ball",
        ball_poled_z(0.3, Vec3::new(0.5, 1.1, 0.5), tol),
        tol,
    );
    let walked = |a, b| {
        standing("bool_walk_pairs", || {
            builds(topo::union(a, b, tol));
        })
    };
    assert_eq!(walked(&unit, &ball), [[4, 0]]);
    assert_eq!(walked(&ball, &unit), [[0, 4]]);
}

/// A cube in another's cavity lies inside the outer shell: that shell
/// stands for the cavity's and for the cube's, and the cavity's for the
/// cube's.
#[test]
fn the_shells_that_enclose_another_stand_in_the_result_sort() {
    let tol = Tol::witness();
    let hollow = builds(topo::subtract(&cube(UNIT), &cube((0.2, 0.8)), tol));
    let stand = standing("shell_enclosers", || {
        builds(topo::union(&hollow, &cube((0.4, 0.6)), tol));
    });
    assert_eq!(stand, [[1, 0], [2, 0], [2, 1]]);
}

/// Of three copies of a cube, the first two overlap and the third is clear
/// of both.
#[test]
fn a_copy_that_meets_another_stands_and_one_apart_does_not() {
    let tol = Tol::witness();
    let unit = cube(UNIT);
    let separation = topo::Separation::of(&unit, tol).expect("a cube has boxes");
    let maps =
        [0.0, 0.5, 3.0].map(|x| RigidMotion::translation(Vec3::new(x, 0.0, 0.0)).expect("a slide"));
    let mut apart = Vec::new();
    let stand = standing("separation_placed_copies", || {
        apart = separation.apart(&maps);
    });
    assert_eq!(apart, [(0, 2), (1, 2)]);
    assert_eq!(stand, [[1, 0]]);
}
