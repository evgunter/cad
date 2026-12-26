//! **Two long tops beside a wall** (`crates/topo/README.md`,
//! `[topo.one-record.boolean]`): the walled body, cut by the wall's top
//! half, whose bottom meets each long top along an edge only.
//!
//! A is a slab `x ∈ [−len, 1]`, `y ∈ [0, 1]`, from `z = −1` to a top
//! leaning `0.3ε` per unit, united with a wall `[1, 2] × [0, 1] × [−1, 1]`
//! and a level slab `x ∈ [2, 3 + len]` whose top is `z = 0`. Its two long
//! tops are two records in one plane within the band, kept apart by the
//! wall. The glue door reads a candidate pair over one ball round both
//! faces, so it never proposes the leaning top with the tool's bottom:
//! at length 50 the top parts from the tool's plane by `15ε`.

#![allow(clippy::expect_used, clippy::panic)]

use geom_brep::EdgeDescription;
use geom_core::{Point3, RigidMotion, Tol, Turns, UnitVec3};
use topo::test_support::{brick, finished, mapped_cube};
use topo::{AtRestBody, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

fn block(what: &str, x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    finished(what, brick::<f64>(x, y, z, tol()), tol())
}

/// `x ∈ [x0, x1]`, `y ∈ [0, 1]`, bottom `z = −1`, top `z = slope · ε · x`.
fn slab(x0: f64, x1: f64, slope: f64) -> AtRestBody<f64> {
    let eps = tol().eps();
    finished(
        "slab",
        mapped_cube::<f64>(
            move |u, v, w| {
                let gx = x0 + u * (x1 - x0);
                Point3::new(gx, v, -1.0 + w * (slope * eps * gx + 1.0))
            },
            tol(),
        ),
        tol(),
    )
}

fn united(p: &AtRestBody<f64>, q: &AtRestBody<f64>) -> AtRestBody<f64> {
    match topo::union(p, q, tol()) {
        Ok(BooleanResult::Body(bb)) => bb.body,
        other => panic!("the walled body unites: {:?}", other.map(|_| ())),
    }
}

fn walled(len: f64) -> AtRestBody<f64> {
    let wall = block("the wall", (1.0, 2.0), (0.0, 1.0), (-1.0, 1.0));
    united(
        &united(&slab(-len, 1.0, 0.3), &wall),
        &slab(2.0, 3.0 + len, 0.0),
    )
}

fn the_tool() -> AtRestBody<f64> {
    block("the wall's top half", (1.0, 2.0), (0.0, 1.0), (0.0, 1.0))
}

/// The certified volume of `out`, `0` where it is empty, its body held
/// to tier 3.
fn volume(what: &str, out: Result<BooleanResult<f64>, topo::BooleanError>) -> f64 {
    match out {
        Ok(BooleanResult::Body(bb)) => {
            topo::validate_geometric(&bb.body, tol())
                .unwrap_or_else(|e| panic!("{what}: tier 3: {e:?}"));
            topo::test_support::volume_at(what, &bb.body, tol(), tol().eps()).volume
        }
        Ok(_) => 0.0,
        Err(e) => panic!("{what}: builds: {e:?}"),
    }
}

fn close(got: f64, want: f64) -> bool {
    (got - want).abs() <= 1e-6_f64.max(10.0 * tol().eps()) * want.max(1.0)
}

/// **A cut between two long tops that lean apart builds every
/// operation.** The tool's bottom meets the leaning top along `x = 1` and
/// the level one along `x = 2`; the glue door glues the level top's pair
/// and never proposes the leaning one's, so no class joins the two tops.
/// Every operation in both orders builds at its volume, at length 50
/// (`A ∪ B` 104, `A ∖ B` 103, `A ∩ B` 1, `B ∖ A` empty) and at length 1 (6,
/// 5, 1, empty). Red where an edge contact chains the two tops into one
/// class, which no record holds at length 50.
#[test]
fn a_cut_between_two_long_tops_that_lean_apart_builds_every_op() {
    let tool = the_tool();
    for (len, whole) in [(50.0, 104.0), (1.0, 6.0)] {
        let a = walled(len);
        let rows = [
            ("A ∪ B", topo::union(&a, &tool, tol()), whole),
            ("B ∪ A", topo::union(&tool, &a, tol()), whole),
            ("A ∖ B", topo::subtract(&a, &tool, tol()), whole - 1.0),
            ("B ∖ A", topo::subtract(&tool, &a, tol()), 0.0),
            ("A ∩ B", topo::intersect(&a, &tool, tol()), 1.0),
            ("B ∩ A", topo::intersect(&tool, &a, tol()), 1.0),
        ];
        for (op, out, want) in rows {
            let got = volume(&format!("length {len}, {op}"), out);
            assert!(
                close(got, want),
                "length {len}, {op}: volume {got}, want {want}"
            );
        }
    }
}

/// **A tool short of the leaning top builds in either frame.** The tool
/// `[1.2, 2] × [0, 1] × [0, 1]` stands `0.2` short of the leaning top.
/// Turned `45°` about `z` the two faces' boxes overlap, so the glue door's
/// box search offers the pair, and its reading over one ball round both
/// faces reads it apart: the union builds at 104 in both frames. Red where
/// a pair whose faces never meet is glued in the turned frame
/// (`work/partframes/the-glue-doors-pairs-come-from-box-overlap-with-no-touch-test.md`).
#[test]
fn a_short_tool_beside_a_leaning_top_builds_turned_or_not() {
    let a = walled(50.0);
    let b = block("the short tool", (1.2, 2.0), (0.0, 1.0), (0.0, 1.0));
    let turn = RigidMotion::turned(
        Point3::new(0.0, 0.0, 0.0),
        UnitVec3::exact_z(),
        Turns::new(1, 8).expect("an eighth of a turn"),
    );
    let turned = |body: &AtRestBody<f64>| {
        finished(
            "turned",
            topo::transform_rigid(body, &turn).expect("the turn moves the body"),
            tol(),
        )
    };
    for (frame, got) in [
        (
            "axis-aligned",
            volume("axis-aligned", topo::union(&a, &b, tol())),
        ),
        (
            "turned 45°",
            volume("turned", topo::union(&turned(&a), &turned(&b), tol())),
        ),
    ] {
        assert!(close(got, 104.0), "{frame}: the union's volume {got}");
    }
}

/// **A cut restates its floor across the reverted tool.** The walled body
/// at length 1 less the wall's top half: the pit's floor is the tool's
/// bottom, glued to the level top, and under `∖` the tool is reverted:
/// a plane's reverted record is its frame run back (its sense unchanged,
/// `revert::reverted_sense`), so the glued pair's material sides read
/// turned (`boolean::ops::GluedClasses::of_result`, `glue.aligned() !=
/// subtracts`). The cut builds, tier 3 green, at `6 − 1 = 5`. Red where
/// the lowering takes the pair's relation as read, unturned under `∖`
/// (the floor then lands inverted: `LaminaWedge`, `LoopRoleInverted`).
#[test]
fn a_cut_restates_its_floor_across_the_reverted_tool() {
    let got = volume("the cut", topo::subtract(&walled(1.0), &the_tool(), tol()));
    assert!(close(got, 5.0), "the cut's volume: {got}");
}

/// **The cut's floor edge stores the pair of two near-parallel records.**
/// Pins today's behaviour, a defect filed as
/// `work/topo/an-edge-between-near-parallel-records-stores-the-intersection-of-a-pair-whose-line-runs-elsewhere.md`:
/// at length 50, `A ∖ B`'s edge between the leaning top (`z = 0.3ε · x`)
/// and the floor (on the level top's record, `z = 0`) lies at `x = 1`,
/// and stores `Intersection` of those two records, whose own line runs
/// at `x = 0`. Moves when that row is fixed.
#[test]
fn the_cut_floors_edge_stores_the_pair_of_two_near_parallel_records() {
    let out = match topo::subtract(&walled(50.0), &the_tool(), tol()) {
        Ok(BooleanResult::Body(bb)) => bb.body,
        other => panic!("the cut builds: {:?}", other.map(|_| ())),
    };
    // The two upward faces near z = 0: the leaning top and the floor.
    let mut tops: Vec<(topo::SurfaceKey, Point3<f64>, geom_core::Vec3<f64>)> = Vec::new();
    for (f, face) in out.faces() {
        if let Ok(geom::Surface::Plane { frame, .. }) = out.face_surface(f) {
            let n = frame.axis();
            if n.z.abs() > 0.9 && frame.origin().z.abs() < 0.5 && frame.origin().z > -0.5 {
                tops.push((face.surface, frame.origin(), n));
            }
        }
    }
    let leaning = tops.iter().find(|t| t.2.x != 0.0).expect("the leaning top");
    let floor = tops
        .iter()
        .find(|t| t.2.x == 0.0 && t.1.z == 0.0)
        .expect("the floor, on the level top's record");
    let named: Vec<(f64, f64)> = out
        .edges()
        .filter_map(|(e, _)| {
            let curve = out.edge(e)?.certified()?;
            let EdgeDescription::Intersection { pair, .. } = curve.description() else {
                return None;
            };
            let keys = pair.keys();
            (keys.contains(&leaning.0) && keys.contains(&floor.0)).then(|| {
                let (o, n) = (leaning.1, leaning.2);
                // The pair's line: the leaning plane where it meets z = 0.
                let line_x = o.x + n.z * o.z / n.x;
                (curve.mid_point().x, line_x)
            })
        })
        .collect();
    assert_eq!(
        named.len(),
        1,
        "one edge names the two tops' pair (an-edge-between-near-parallel-records-…): {named:?}"
    );
    let (edge_x, line_x) = named[0];
    assert!(
        (edge_x - 1.0).abs() < 1e-6 && line_x.abs() < 1e-3,
        "today the edge at x = 1 names a pair whose line runs at x = 0 \
         (work/topo/an-edge-between-near-parallel-records-stores-the-intersection-of-a-pair-whose-line-runs-elsewhere.md); \
         edge at {edge_x}, the pair's line at {line_x}"
    );
}

/// The prism over `outline`, from `bottom` to `top` plus `lean · ε` per
/// unit of `x`.
fn over(
    what: &str,
    outline: &[(f64, f64)],
    (bottom, top): (f64, f64),
    lean: f64,
) -> AtRestBody<f64> {
    let eps = tol().eps();
    let mut body = topo::Body::<f64>::new();
    topo::test_support::prism_ops(
        &mut body,
        outline,
        (0.0, 1.0),
        move |x, y, w| Point3::new(x, y, bottom + w * (top + lean * eps * x - bottom)),
        topo::test_support::FaceGeometry::Certified,
        tol(),
    );
    topo::test_support::describe_as_intersections(&mut body, tol());
    finished(what, body, tol())
}

/// The corners of an outline in the plane, in order.
type Outline = [(f64, f64)];

/// The area of `outline`, and the integral of `x` over it.
fn moments(outline: &Outline) -> (f64, f64) {
    let next = outline.iter().cycle().skip(1);
    outline.iter().zip(next).fold((0.0, 0.0), |(a, m), (p, q)| {
        let twice = p.0 * q.1 - q.0 * p.1;
        (a + twice / 2.0, m + twice * (p.0 + q.0) / 6.0)
    })
}

/// How many of `body`'s vertices stand within `1e-3` of `(x, y, 0)`.
fn at_the_top(body: &AtRestBody<f64>, (x, y): (f64, f64)) -> usize {
    body.vertices()
        .map(|(_, v)| *body.get_point(v.point).expect("a vertex has a point"))
        .filter(|p| p.distance(Point3::new(x, y, 0.0)) < 1e-3)
        .count()
}

/// **A cut whose floor meets a leaning top round a corner.** `slab`, from
/// `z = −1` to a top leaning `0.3ε` per unit, less a hole through it over
/// `hole`, united with `wall` from `z = −1` to `1`, less the wall's top half.
/// The two outlines share their corners `turns`, where the floor's edge
/// against the leaning top turns, every one within the band of both planes
/// and none on the line that the two meet in. The cut builds at tier 3,
/// holding every corner, with `vertices` vertices. Its volume is the
/// outlines'.
fn holds_the_turns(
    what: &str,
    (slab, wall): (&Outline, &Outline),
    hole: Option<&Outline>,
    turns: &Outline,
    vertices: usize,
) {
    let of = |what: &str, out: Result<BooleanResult<f64>, topo::BooleanError>| match out {
        Ok(BooleanResult::Body(bb)) => bb.body,
        Ok(_) => panic!("{what}: a body"),
        Err(e) => panic!("{what}: builds: {e:?}"),
    };
    let lean = 0.3 * tol().eps();
    let solid = |outline: &Outline| {
        let (area, x) = moments(outline);
        area + lean * x
    };
    let mut a = over("the slab", slab, (-1.0, 0.0), 0.3);
    let mut want = solid(slab);
    if let Some(hole) = hole {
        a = of(
            what,
            topo::subtract(&a, &over("the hole", hole, (-2.0, 1.0), 0.0), tol()),
        );
        want -= solid(hole);
    }
    let a = united(&a, &over("the wall", wall, (-1.0, 1.0), 0.0));
    // A wall inside the slab stands in its volume already.
    if !what.starts_with("a post") {
        want += moments(wall).0;
    }
    let tool = over("the wall's top half", wall, (0.0, 1.0), 0.0);
    let cut = of(what, topo::subtract(&a, &tool, tol()));
    assert_eq!(topo::validate_geometric(&cut, tol()), Ok(()), "{what}");
    for &turn in turns {
        assert_eq!(at_the_top(&cut, turn), 1, "{what}: the corner at {turn:?}");
    }
    assert_eq!(cut.vertices().count(), vertices, "{what}: its vertices");
    let got = topo::test_support::volume_at(what, &cut, tol(), tol().eps()).volume;
    // Two long tops part by less than ε over the floor.
    assert!(
        (got - want).abs() <= tol().eps(),
        "{what}: volume {got}, want {want}"
    );
}

/// **A corner of a floor against a leaning top stays a vertex.** The two
/// edges that meet at it name one pair of planes, and run two ways within
/// the band of both ([`holds_the_turns`]). Red where the join takes the
/// pair for the line: the corner goes, and one edge runs across it, through
/// the hole where there is one.
#[test]
fn a_corner_between_two_near_parallel_tops_stays() {
    for (what, tip, hole, vertices) in [
        ("the slab's point in the wall", (1.5, 0.5), false, 11),
        ("the wall's point in the slab", (0.5, 0.5), false, 11),
        ("a hole beside the corner", (1.5, 0.5), true, 19),
    ] {
        let turns = [(1.0, 0.0), tip, (1.0, 1.0)];
        let slab = [(-50.0, 0.0), turns[0], tip, turns[2], (-50.0, 1.0)];
        let wall = [turns[0], (2.0, 0.0), (2.0, 1.0), turns[2], tip];
        let square = [(1.1, 0.4), (1.3, 0.4), (1.3, 0.6), (1.1, 0.6)];
        let hole = hole.then_some(&square[..]);
        holds_the_turns(what, (&slab, &wall), hole, &turns, vertices);
    }
}

/// **So do the corners of an outline that the chord across them would
/// cross, and of a floor inside the leaning top** ([`holds_the_turns`]):
/// a slab bent round a void, and a square post cut off flush, whose floor's
/// four corners would all go. Red as the row above.
#[test]
fn the_corners_of_a_bent_top_and_of_a_floor_inside_one_stay() {
    let turns = [(1.0, 0.0), (1.5, 0.5), (1.0, 1.0)];
    let round = [(-50.0, 1.0), (-50.0, 0.9), (0.9, 0.9), (1.3, 0.5)];
    let slab = [&turns[..], &round[..]].concat();
    let wall = [turns[0], (2.0, 0.0), (2.0, 1.0), turns[2], turns[1]];
    holds_the_turns("a slab bent round a void", (&slab, &wall), None, &turns, 16);

    let slab = [(-50.0, 0.0), (3.0, 0.0), (3.0, 2.0), (-50.0, 2.0)];
    let post = [(1.0, 0.5), (1.5, 1.0), (1.0, 1.5), (0.5, 1.0)];
    holds_the_turns("a post in the slab", (&slab, &post), None, &post, 12);
}

/// **Two pieces of one line off the planes' own still join.** The walled
/// body's top half is cut away in two, so the floor's edge against the
/// leaning top, at `x = 1` where the two planes meet at `x = 0`, comes in
/// two pieces that run on from each other. The second cut leaves one, as one
/// cut does. Red where a vertex off the planes' line is kept unread.
#[test]
fn two_pieces_of_one_line_off_the_planes_own_join() {
    let half = |y| block("half the wall's top half", (1.0, 2.0), y, (0.0, 1.0));
    let cut = [half((0.0, 0.5)), half((0.5, 1.0))]
        .iter()
        .fold(walled(50.0), |body, tool| {
            match topo::subtract(&body, tool, tol()) {
                Ok(BooleanResult::Body(bb)) => bb.body,
                other => panic!("the cut builds: {:?}", other.map(|_| ())),
            }
        });
    assert_eq!(topo::validate_geometric(&cut, tol()), Ok(()));
    assert_eq!(
        at_the_top(&cut, (1.0, 0.5)),
        0,
        "the cuts' shared corner goes"
    );
    assert_eq!(cut.vertices().count(), 10);
}
