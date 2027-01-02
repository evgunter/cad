//! **A plane that a loft only touches leaves it whole on its one side**, with
//! nothing on the other, whatever it touches at: a corner edge, a ring edge, a
//! line of a wall, a point of one, or a face lying in the plane.
//!
//! The lofts are squares and circles of radius `r(z)`, through their stations
//! at `z = 0, 1, …`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::FRAC_PI_2;

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{finished, stacked_at};
use topo::{AtRestBody, SplitError, SplitPart, SplitReduceError, SplitResult};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    Square,
    Round,
}
use Shape::{Round, Square};

fn loft(shape: Shape, radii: &[f64], degree: usize) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let section = |&r: &f64| {
        let corners = match shape {
            Square => [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .map(|(x, y)| (Point2::new(r * x, r * y), 0.0))
                .to_vec(),
            Round => vec![(Point2::new(r, 0.0), 1.0), (Point2::new(-r, 0.0), 1.0)],
        };
        vec![bulge_loop(corners)]
    };
    let sections: Vec<_> = radii.iter().map(section).collect();
    #[allow(clippy::cast_precision_loss)]
    let at: Vec<f64> = (0..radii.len()).map(|k| k as f64).collect();
    let made = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&at),
        &sweep::LoftMatch::InOrder,
        degree,
        tol,
    );
    finished("the loft", made.unwrap().body.into_body(), tol)
}

/// Split at `offset` along the horizontal direction `turn` from `x`, the
/// plane facing out (`out` 1) or in (−1).
fn split(
    body: &AtRestBody<f64>,
    (turn, offset): (f64, f64),
    out: f64,
) -> Result<SplitResult<f64>, SplitError> {
    let tol = Tol::witness();
    let along = Vec3::new(turn.cos(), turn.sin(), 0.0);
    let at = Point3::new(0.0, 0.0, 0.0) + along * offset;
    let plane = topo::test_support::split_plane(at, along * out, tol);
    topo::split(body, &plane, tol)
}

/// The part inside the plane and the one past it.
fn parts(got: SplitResult<f64>, out: f64) -> [SplitPart<f64>; 2] {
    if out > 0.0 {
        [got.below, got.above]
    } else {
        [got.above, got.below]
    }
}

/// What a body holds: its cells, its points and its volume.
fn holds(body: &AtRestBody<f64>) -> ([usize; 3], Vec<[u64; 3]>, f64) {
    let cells = [
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
    ];
    let points = body.vertex_points();
    let points = points.map(|(_, p)| [p.x, p.y, p.z].map(f64::to_bits));
    let tol = Tol::witness();
    let read = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol));
    (cells, points.collect(), read.unwrap().enclosure.volume)
}

/// `split` leaves `body` whole inside the plane, as a plane clear of it does.
fn whole(body: &AtRestBody<f64>, at: (f64, f64), told: &str) {
    for out in [1.0, -1.0] {
        let of = |at| {
            let got = split(body, at, out).unwrap_or_else(|e| panic!("{told}, {out}: {e:?}"));
            let [inside, past] = parts(got, out);
            assert!(past.body().is_none(), "{told}, {out}: something past");
            holds(inside.body().expect("the loft is inside"))
        };
        let got = of(at);
        assert_eq!(got, of((at.0, 9.0)), "{told}, {out}");
        assert_eq!(got, holds(body), "{told}, {out}");
    }
}

/// A direction with no corner and no seam of a loft on it.
const CLEAR: f64 = 0.7;

const BELLY: &[f64] = &[1.0, 1.4, 1.0];
const TWO: &[f64] = &[1.0, 1.4, 1.0, 1.4, 1.0];
const DRUM: &[f64] = &[1.0, 1.4, 1.4, 1.0];

/// **At a loft's widest station the plane touches a ring's edge, or a wall's
/// crest at one point of an edge.**
#[test]
fn a_loft_touched_at_its_widest_ring_stays_whole() {
    for (shape, radii, degree) in [
        (Square, BELLY, 1),
        (Square, TWO, 1),
        (Square, BELLY, 2),
        (Round, BELLY, 1),
        (Round, TWO, 1),
        (Round, BELLY, 2),
    ] {
        whole(
            &loft(shape, radii, degree),
            (0.0, 1.4),
            &format!("{shape:?} {radii:?} {degree}"),
        );
    }
}

/// **Clear of its corners and seams a round loft is touched inside an edge,
/// where two frusta meet, or inside a wall.**
#[test]
fn a_round_loft_touched_off_its_vertices_stays_whole() {
    for (radii, degree) in [(BELLY, 1), (TWO, 1), (BELLY, 2)] {
        whole(
            &loft(Round, radii, degree),
            (CLEAR, 1.4),
            &format!("{radii:?} {degree}"),
        );
    }
}

/// **A wall that touches along a line, down its seam or inside it, and one
/// that lies in the plane.**
#[test]
fn a_drum_touched_down_its_side_stays_whole() {
    whole(&loft(Round, DRUM, 1), (0.0, 1.4), "down the seam");
    whole(&loft(Round, DRUM, 1), (CLEAR, 1.4), "down the wall");
    whole(&loft(Square, DRUM, 1), (0.0, 1.4), "a side in the plane");
}

/// **A loft past the plane is held to the band's zero**: standing out by half
/// of `ε` it is whole, and by three it refuses. By a hundred it is cut, though
/// the ridge cut off has no volume that the finish can sign; by a millimetre
/// it is two halves.
#[test]
fn a_loft_that_stands_out_by_more_than_the_zero_is_not_whole() {
    let eps = Tol::witness().eps();
    let body = loft(Square, BELLY, 1);
    let volume = holds(&body).2;
    whole(&body, (0.0, 1.4 - 0.5 * eps), "half of it");
    for out in [1.0, -1.0] {
        let got = split(&body, (0.0, 1.4 - 3.0 * eps), out);
        assert!(
            matches!(
                got,
                Err(SplitError::Reduce(SplitReduceError::SliverVertex { .. }))
            ),
            "{out}: {got:?}"
        );
    }
    let ridge = split(&body, (0.0, 1.4 - 100.0 * eps), 1.0);
    assert!(
        match &ridge {
            Ok(got) => got.above.body().is_some() && got.below.body().is_some(),
            Err(e) => matches!(e, SplitError::Finish(_)),
        },
        "{ridge:?}"
    );
    let got = split(&body, (0.0, 1.399), 1.0).unwrap();
    let halves = parts(got, 1.0).map(|part| holds(part.body().expect("two halves")).2);
    let sum = halves[0] + halves[1];
    assert!(
        (sum - volume).abs() < 1e-6 && halves[1] > 1e-7,
        "{halves:?} of {volume}"
    );
    let body = loft(Round, BELLY, 2);
    whole(&body, (CLEAR, 1.4 - 0.5 * eps), "half of it, inside a wall");
    // A round loft has a wall over each quarter turn.
    for quarter in 0..4 {
        let at = CLEAR + f64::from(quarter) * FRAC_PI_2;
        let got = split(&body, (at, 1.4 - 3.0 * eps), 1.0);
        assert!(
            matches!(
                got,
                Err(SplitError::Reduce(SplitReduceError::WallSection { .. }))
            ),
            "three of it, inside the wall at {at}: {got:?}"
        );
    }
}

/// The part of `body` below the plane through `(0, 0, z)` that falls by `lean`
/// along the horizontal direction `turn` from `x`.
fn below(body: &AtRestBody<f64>, z: f64, (turn, lean): (f64, f64)) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let up = Vec3::new(lean * turn.cos(), lean * turn.sin(), 1.0).normalize();
    let plane = topo::test_support::split_plane(Point3::new(0.0, 0.0, z), up, tol);
    match topo::split(body, &plane, tol).unwrap().below {
        SplitPart::Body(half) => half,
        SplitPart::Empty => panic!("the cut leaves a lower part"),
    }
}

/// **A wall counts as far as its face runs.** The lower part of a belly, cut
/// below its widest height, is touched at its rim by a plane that the wall's
/// surface runs past above the cut; one that its rim runs past, between
/// vertices that are all inside, is cut.
#[test]
fn a_cut_loft_is_whole_by_its_faces_and_not_their_surfaces() {
    let rim = 1.0 + 0.4 * 0.6 * 1.4;
    let square = loft(Square, BELLY, 2);
    whole(&below(&square, 0.6, (0.0, 0.0)), (0.0, rim), "a square rim");
    let round = below(&loft(Round, BELLY, 2), 0.6, (0.0, 0.0));
    whole(&round, (CLEAR, rim), "a round rim");
    if let Ok(got) = split(&round, (CLEAR, rim - 0.01), 1.0) {
        assert!(got.above.body().is_some() && got.below.body().is_some());
    }
}

/// **Under a leaning cut the wall's chart holds its crest and its face does
/// not.** The rim is lowest, at `z = 1/2`, on the side that the plane touches,
/// and past `z = 1` where the wall ends a quarter turn on: the crest between
/// stands past the plane, above the rim.
#[test]
fn a_wall_whose_crest_is_past_the_plane_over_its_rim_is_whole() {
    let (turn, lean) = (0.2, 0.55);
    let (z, r) = (0.5, 1.3);
    let leaning = below(&loft(Round, BELLY, 2), z + lean * r, (turn, lean));
    whole(&leaning, (turn, r), "a leaning rim");
}
