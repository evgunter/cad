//! **The join of two edges between two planes, from both sides**
//! (`edge_join.rs`, `off_the_planes_line`): what is one line is one
//! edge whatever frame it is computed in and however shallow the planes
//! cross, and what is a corner stays.

#![allow(clippy::expect_used, clippy::panic)]

use crate::two_long_tops_beside_a_wall::shown_off_the_planes_line;
use geom_core::{Point3, RigidMotion, Tol, Turns, UnitVec3, Vec3};
use topo::test_support::finished;
use topo::{AtRestBody, BooleanResult};

type Outline = [(f64, f64)];

fn tol() -> Tol {
    Tol::witness()
}

/// The prism over `outline`, from `bottom` to `top` plus `lean` per unit of
/// `x`, in the frame `turn` moves it to.
fn over(
    outline: &Outline,
    (bottom, top): (f64, f64),
    lean: f64,
    turn: &RigidMotion<f64>,
) -> AtRestBody<f64> {
    let mut body = topo::Body::<f64>::new();
    topo::test_support::prism_ops(
        &mut body,
        outline,
        (0.0, 1.0),
        move |x, y, w| Point3::new(x, y, bottom + w * (top + lean * x - bottom)),
        topo::test_support::FaceGeometry::Certified,
        tol(),
    );
    topo::test_support::describe_as_intersections(&mut body, tol());
    let body = finished("the prism", body, tol());
    let moved = topo::transform_rigid(&body, turn).expect("the turn moves the body");
    finished("the prism, turned", moved, tol())
}

/// A turn about no axis of the frame, one for each `k`.
fn turn(k: u8) -> RigidMotion<f64> {
    let f = f64::from(k);
    RigidMotion::turned(
        Point3::new(0.0, 0.0, 0.0),
        UnitVec3::along(Vec3::new(
            (f * 1.7).sin(),
            (f * 0.9).cos(),
            0.4 + (f * 2.3).sin(),
        )),
        Turns::new(3 + i64::from(k), 31).expect("a turn"),
    )
}

fn built(what: &str, out: Result<BooleanResult<f64>, topo::BooleanError>) -> AtRestBody<f64> {
    match out {
        Ok(BooleanResult::Body(bb)) => bb.body,
        Ok(_) => panic!("{what}: a body"),
        Err(e) => panic!("{what}: builds: {e:?}"),
    }
}

fn cut(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    built(what, topo::subtract(a, b, tol()))
}

/// **A shallow top planed in two halves is the top planed at once.** A block
/// 10 long whose top crosses `z = 0` at `x0`, decidedly, is cut off at
/// `z = 0` by one tool, and by two side by side. The edge where the cut meets
/// the top is one line either way, so both bodies have 10 vertices. In a
/// turned frame the two halves' vertices round, by an ulp of the coordinates
/// over the slope along the planes. Red where that puts the shared vertex off
/// the planes' line and the two short edges off each other's: it stays, or
/// the second cut refuses.
#[test]
fn a_shallow_top_planed_in_two_halves_is_the_top_planed_at_once() {
    let eps = tol().eps();
    let mut wrong = Vec::new();
    for x0 in [0.0, 20.0] {
        for slope in [100.0 * eps, 1000.0 * eps] {
            for k in 1..3 {
                let (lo, hi) = (x0 - 5.0, x0 + 5.0);
                let block = [(lo, 0.0), (hi, 0.0), (hi, 3.0), (lo, 3.0)];
                let block = over(&block, (-5.0, -slope * x0), slope, &turn(k));
                let tool = |y0: f64, y1: f64| {
                    let (lo, hi) = (x0 - 10.0, x0 + 10.0);
                    let square = [(lo, y0), (hi, y0), (hi, y1), (lo, y1)];
                    over(&square, (0.0, 5.0), 0.0, &turn(k))
                };
                let what = format!("x0 {x0}, slope {slope:e}, turn {k}");
                let once = cut(&what, &block, &tool(-1.0, 4.0));
                assert_eq!(once.vertices().count(), 10, "{what}: planed at once");
                let half = cut(&what, &block, &tool(-1.0, 1.1));
                match topo::subtract(&half, &tool(1.1, 4.0), tol()) {
                    Ok(BooleanResult::Body(bb)) if bb.body.vertices().count() == 10 => {}
                    Ok(BooleanResult::Body(bb)) => {
                        wrong.push(format!("{what}: {} vertices", bb.body.vertices().count()));
                    }
                    Ok(_) => panic!("{what}: a body"),
                    Err(e) => wrong.push(format!("{what}: {e}")),
                }
            }
        }
    }
    assert!(wrong.is_empty(), "eps {eps:e}: {wrong:#?}");
}

/// **So is a top far wider than its crossing stands from any origin.** The
/// block runs 900 either side of the crossing, and the crossing passes within
/// 3 of the world's origin and of both planes'. The shared vertex is cut out
/// of an edge that long, so it rounds by an ulp of 900 and not of 3, and
/// nothing that the pair and its three vertices store says so. Red where the
/// reading takes the vertex's rounding for one of its own lengths: the vertex
/// stays, or the second cut refuses. The second row trims the block to 5
/// either side between the two cuts, so that no vertex of the body is far off
/// by the time the join reads it.
#[test]
fn a_wide_shallow_top_planed_in_two_halves_is_the_top_planed_at_once() {
    let eps = tol().eps();
    let mut wrong = Vec::new();
    for trimmed in [false, true] {
        for slope in [100.0 * eps, 1000.0 * eps] {
            for k in 1..3 {
                let half = 900.0;
                let block = |x: (f64, f64), y: (f64, f64), z: (f64, f64), lean: f64| {
                    let square = [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
                    over(&square, z, lean, &turn(k))
                };
                let what = format!("slope {slope:e}, turn {k}, trimmed {trimmed}");
                let top = block((-half, half), (0.0, 3.0), (-5.0, 0.0), slope);
                let once = |y| block((-half - 10.0, half + 10.0), y, (0.0, 5.0), 0.0);
                let whole = cut(&what, &top, &once((-1.0, 4.0)));
                assert_eq!(whole.vertices().count(), 10, "{what}: planed at once");
                let mut first = cut(&what, &top, &once((-1.0, 1.1)));
                if trimmed {
                    for x in [(5.0, half + 10.0), (-half - 10.0, -5.0)] {
                        first = cut(&what, &first, &block(x, (-1.0, 4.0), (-9.0, 9.0), 0.0));
                    }
                }
                match topo::subtract(&first, &once((1.1, 4.0)), tol()) {
                    Ok(BooleanResult::Body(bb)) if bb.body.vertices().count() == 10 => {}
                    Ok(BooleanResult::Body(bb)) => {
                        wrong.push(format!("{what}: {} vertices", bb.body.vertices().count()));
                    }
                    Ok(_) => panic!("{what}: a body"),
                    Err(e) => wrong.push(format!("{what}: {e}")),
                }
            }
        }
    }
    assert!(wrong.is_empty(), "eps {eps:e}: {wrong:#?}");
}

/// **Two halves planed at two heights within the band meet the top on two
/// lines.** The second tool stands `0.6ε` above the first, so the floor is one
/// plane, and the top, which rises by `1e-4` per unit, meets the second
/// half `6000ε` along from the first. The edge turns between them and keeps its
/// vertex. Red where the join takes the pair for the line: the second half's
/// edge is drawn across from the first's.
#[test]
fn two_halves_planed_an_in_band_step_apart_keep_the_corner_between() {
    let (step, slope) = (0.6 * tol().eps(), 1e-4);
    if !shown_off_the_planes_line(step) {
        test_utils::vacuity::stood_down(
            "two_halves_planed_an_in_band_step_apart_keep_the_corner_between",
            "that a corner stays between two halves cut at heights nearer than this ε can tell \
             from rounding",
        );
        return;
    }
    let flat = RigidMotion::identity();
    let block = [(-5.0, 0.0), (5.0, 0.0), (5.0, 3.0), (-5.0, 3.0)];
    let block = over(&block, (-5.0, 0.0), slope, &flat);
    let tool = |y0: f64, y1: f64, z: f64| {
        let square = [(-10.0, y0), (10.0, y0), (10.0, y1), (-10.0, y1)];
        over(&square, (z, 5.0), 0.0, &flat)
    };
    let half = cut("the first half", &block, &tool(-1.0, 1.1, 0.0));
    let both = cut("the second half", &half, &tool(1.1, 4.0, step));
    assert_eq!(topo::validate_geometric(&both, tol()), Ok(()));
    assert_eq!(both.vertices().count(), 11, "ten, and the corner between");
}

/// **Every corner of a floor against a leaning top stays, whichever side of
/// the planes' own line it is on**, with a hole across that line and without,
/// turned and not. The top leans `0.3ε` per unit, over 50 and over 200, and
/// crosses the floor's plane at `x = 0`. Where only the corner is on that
/// line, its neighbours say that the two edges are not, and where only its
/// neighbours are, the corner does.
#[test]
fn corners_on_either_side_of_the_planes_own_line_stay() {
    let eps = tol().eps();
    if !shown_off_the_planes_line(0.3 * 0.3 * eps) {
        test_utils::vacuity::stood_down(
            "corners_on_either_side_of_the_planes_own_line_stay",
            "that a corner stays between two planes nearer there than this ε can tell from \
             rounding",
        );
        return;
    }
    let area = |o: &Outline| {
        let next = o.iter().cycle().skip(1);
        o.iter()
            .zip(next)
            .map(|(p, q)| (p.0 * q.1 - q.0 * p.1) / 2.0)
            .sum::<f64>()
    };
    let rows: [(&str, &Outline, bool); 8] = [
        (
            "over the own line",
            &[(0.4, 0.0), (-0.4, 0.5), (0.4, 1.0)],
            false,
        ),
        (
            "three edges",
            &[(0.2, 0.0), (0.6, 0.3), (0.1, 0.6), (0.3, 1.0)],
            false,
        ),
        (
            "four edges over the own line twice",
            &[(0.3, 0.0), (-0.3, 0.3), (0.3, 0.6), (-0.3, 1.0)],
            false,
        ),
        (
            "four edges over the own line once",
            &[(0.3, 0.0), (0.4, 0.4), (-0.4, 0.5), (-0.3, 1.0)],
            false,
        ),
        (
            "a step square across the own line",
            &[(0.3, 0.0), (0.3, 0.4), (-0.3, 0.4), (-0.3, 1.0)],
            false,
        ),
        (
            "a hole across the own line",
            &[(1.0, 0.0), (1.5, 0.5), (1.0, 1.0)],
            true,
        ),
        (
            "the turn on the own line",
            &[(0.3, 0.0), (0.0, 0.5), (0.3, 1.0)],
            false,
        ),
        (
            "its neighbours on the own line",
            &[(0.0, 0.0), (0.5, 0.5), (0.0, 1.0)],
            false,
        ),
    ];
    for (name, turns, hole) in rows {
        for (k, len) in [(0, 50.0), (1, 200.0)] {
            let what = format!("{name}, slab {len}, turn {k}");
            let turn = if k == 0 {
                RigidMotion::identity()
            } else {
                turn(k)
            };
            let slab = [&[(-len, 0.0)], turns, &[(-len, 1.0)]].concat();
            let back: Vec<_> = turns.iter().rev().take(turns.len() - 1).copied().collect();
            let wall = [&[turns[0], (3.0, 0.0), (3.0, 1.0)][..], &back].concat();
            let mut want = area(&slab) + area(&wall) - 0.3 * eps * len * len / 2.0;
            let mut a = over(&slab, (-1.0, 0.0), 0.3 * eps, &turn);
            if hole {
                let square = [(-0.2, 0.4), (0.2, 0.4), (0.2, 0.6), (-0.2, 0.6)];
                a = cut(&what, &a, &over(&square, (-2.0, 1.0), 0.0, &turn));
                want -= area(&square);
            }
            let wall_body = over(&wall, (-1.0, 1.0), 0.0, &turn);
            let a = built(&what, topo::union(&a, &wall_body, tol()));
            let out = cut(&what, &a, &over(&wall, (0.0, 1.0), 0.0, &turn));
            assert_eq!(topo::validate_geometric(&out, tol()), Ok(()), "{what}");
            let corners = 8 + turns.len() + if hole { 8 } else { 0 };
            assert_eq!(out.vertices().count(), corners, "{what}: its vertices");
            let got = topo::test_support::volume_at(&what, &out, tol(), eps.max(1e-9)).volume;
            // The lean's part under the wall is a few ε, and a sum over 200
            // rounds.
            assert!(
                (got - want).abs() <= 10.0 * eps + 1e-9,
                "{what}: volume {got}, want {want}"
            );
        }
    }
}
