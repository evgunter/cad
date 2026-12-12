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
