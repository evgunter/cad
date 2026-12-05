//! **The probe bodies of the one-record rule** (this crate's README
//! `[topo.one-record.kept]`): the kept record is the first, in the act's
//! written order, that every face moving onto it reads Zero against,
//! over that face; an undecided reading passes a record over.
//!
//! Each row builds its body in every member order and says which record
//! the act keeps. Leans are spelled in ε per unit length, so each row is
//! one pose at every ε row.

#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Point3, RigidMotion, Tol, Turns, UnitVec3};
use topo::test_support::{brick, finished, mapped_cube};
use topo::{AtRestBody, BooleanResult, MemberInputs, NaryEnd, NaryMember, NaryOp};

fn tol() -> Tol {
    Tol::witness()
}

/// A slab `x ∈ [x0, x1]`, `y ∈ [0, 1]`, bottom `z = −1`, its top
/// `z = slope · x`.
fn slab(x0: f64, x1: f64, slope: f64) -> AtRestBody<f64> {
    finished(
        "slab",
        mapped_cube::<f64>(
            move |x, y, z| {
                let gx = x0 + x * (x1 - x0);
                Point3::new(gx, y, -1.0 + z * (slope * gx + 1.0))
            },
            tol(),
        ),
        tol(),
    )
}

fn block(what: &str, x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    finished(what, brick::<f64>(x, y, z, tol()), tol())
}

/// The record of a plane face of `body` with an outward normal along
/// `±z` (`up`) and every boundary point within `0.25` of `z = z0`: its
/// key, and its normal's `x` in ε (a lean about `y`).
fn horizontal(body: &topo::Body<f64>, up: bool, z0: f64) -> Vec<(topo::SurfaceKey, f64)> {
    let eps = tol().eps();
    let mut out: Vec<(topo::SurfaceKey, f64)> = Vec::new();
    for (f, face) in body.faces() {
        let Ok(geom::Surface::Plane { frame, .. }) = body.face_surface(f) else {
            continue;
        };
        let n = frame.axis();
        let outward = if face.sense { n.z } else { -n.z };
        if (up && outward < 0.9) || (!up && outward > -0.9) {
            continue;
        }
        if (frame.origin().z - z0).abs() > 0.25 {
            continue;
        }
        if !out.iter().any(|&(k, _)| k == face.surface) {
            out.push((face.surface, n.x / eps));
        }
    }
    out
}

/// Whether a lean read off a record (its normal's `x`, in ε) is the
/// lean of a member tilted `slope` ε per unit, within a quarter of it.
fn leans(nx: f64, slope: f64) -> bool {
    (nx.abs() - slope).abs() <= 0.25 * slope.max(0.4)
}

/// `x ∪ y` held to tier 3, its body; the refusal's text where it
/// refuses.
fn united(x: &AtRestBody<f64>, y: &AtRestBody<f64>) -> Result<AtRestBody<f64>, String> {
    match topo::union(x, y, tol()) {
        Ok(BooleanResult::Body(bb)) => {
            topo::validate_geometric(&bb.body, tol()).map_err(|e| format!("tier 3: {e:?}"))?;
            Ok(bb.body)
        }
        Ok(_) => Err("empty".into()),
        Err(e) => Err(format!("{e:?}")),
    }
}

/// The n-ary union of `members` in `order`, held to tier 3.
fn nary(members: &[&AtRestBody<f64>], order: &[usize]) -> Result<AtRestBody<f64>, String> {
    let inputs: Vec<MemberInputs> = (0..members.len())
        .map(|rank| MemberInputs {
            rank: u32::try_from(rank).expect("a few members"),
            ..MemberInputs::default()
        })
        .collect();
    let ms: Vec<NaryMember<'_, f64>> = order
        .iter()
        .zip(&inputs)
        .map(|(&k, inputs)| NaryMember {
            body: members[k],
            inputs,
        })
        .collect();
    let built = topo::nary_boolean(NaryOp::Union, &ms, topo::SweepStrategy::Realized, tol());
    match &built.end {
        NaryEnd::Built => {
            let body = built.result().expect("built").body.clone();
            topo::validate_geometric(&body, tol()).map_err(|e| format!("tier 3: {e:?}"))?;
            Ok(body)
        }
        other => Err(format!("{other:?}").chars().take(600).collect()),
    }
}

const ORDERS3: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

/// **A short slab leaning `0.5 ε` per unit beside a level one `L`
/// long**, their tops meeting at `x = 0`: one top face at every `L`. The
/// leaning slab's record holds the level top only where that top is
/// short (`L = 1`, `0.5 ε` at its far end), so it is kept there where
/// it is written first; at `L = 15` the level top reads undecided
/// against it and at `L = 100` apart, and the level record, against
/// which the short top reads within `0.5 ε`, is kept in both orders.
#[test]
fn a_slab_pair_keeps_the_first_record_that_holds_at_every_length() {
    for len in [1.0, 15.0, 100.0] {
        let x = slab(-1.0, 0.0, 0.5 * tol().eps());
        let y = slab(0.0, len, 0.0);
        for (order, p, q, leaning_first) in [("X ∪ Y", &x, &y, true), ("Y ∪ X", &y, &x, false)]
        {
            let what = format!("{order} at L = {len}");
            let u = united(p, q).unwrap_or_else(|e| panic!("{what}: the union builds: {e}"));
            let tops = horizontal(&u, true, 0.0);
            assert_eq!(tops.len(), 1, "{what}: one top record: {tops:?}");
            let kept_leaning = leans(tops[0].1, 0.5);
            assert_eq!(
                kept_leaning,
                leaning_first && len < 2.0,
                "{what}: the kept top record leans {} ε",
                tops[0].1
            );
        }
    }
}

/// **A two-footed block on a plate**: a block whose bottom is two feet
/// on one record (a slot cut up from below between `x = 1` and `x = 30`),
/// turned `0.3 ε` per unit about `y`, its near foot resting on a plate
/// `x ∈ [−2, 1.5]` and its far foot overhanging. The plate's top reads
/// within `0.6 ε` of the block's bottom record and the near foot within
/// `0.3 ε` of the plate's, so each holds: the first written is kept.
/// The far foot is joined to the near one by no edge, so it moves with
/// neither and keeps the block's record in both orders.
#[test]
fn a_two_footed_block_keeps_the_first_written_record() {
    let eps = tol().eps();
    let solid = block("block", (0.0, 31.0), (0.0, 1.0), (0.0, 1.0));
    let slot = block("slot", (1.0, 30.0), (-1.0, 2.0), (-1.0, 0.5));
    let cut = match topo::subtract(&solid, &slot, tol()) {
        Ok(BooleanResult::Body(bb)) => finished("the footed block", (*bb.body).clone(), tol()),
        other => panic!("the slot cuts: {:?}", other.map(|_| ())),
    };
    let motion = geom_core::RigidMotion::rotation(geom_core::UnitVec3::exact_y(), -0.3 * eps)
        .expect("a rotation");
    let footed = finished(
        "the turned block",
        topo::transform_rigid(&cut, &motion).expect("the block turns"),
        tol(),
    );
    let plate = block("plate", (-2.0, 1.5), (0.0, 1.0), (-1.0, 0.0));
    for (order, p, q, plate_first) in [
        ("plate ∪ block", &plate, &footed, true),
        ("block ∪ plate", &footed, &plate, false),
    ] {
        let u = united(p, q).unwrap_or_else(|e| panic!("{order}: the union builds: {e}"));
        // The plate's top left beside the near foot.
        let tops = horizontal(&u, true, 0.0);
        assert_eq!(
            tops.len(),
            1,
            "{order}: one record on the plate's top: {tops:?}"
        );
        assert_eq!(
            leans(tops[0].1, 0.3),
            !plate_first,
            "{order}: the plate's top keeps the {} record, leaning {} ε",
            if plate_first { "plate's" } else { "block's" },
            tops[0].1
        );
        // The far foot's bottom keeps the block's record.
        let bottoms = horizontal(&u, false, 0.0);
        assert!(
            bottoms.iter().any(|&(_, nx)| leans(nx, 0.3)),
            "{order}: the far foot keeps the block's record: {bottoms:?}"
        );
    }
}

/// **Three adjacent walls of one prism**, each leaning `a` ε per unit
/// more than the last, merged: the run keeps the first record in its
/// face order that every wall reads Zero against, over that wall. At
/// `a = 0.7` the level wall's record and the steepest one's are each
/// read undecided by the wall at the far end from them, and the middle
/// wall's holds both: it is kept, and the run merges into one face.
#[test]
fn a_run_of_three_walls_keeps_the_record_that_holds_every_wall() {
    let eps = tol().eps();
    for a in [0.3, 0.7] {
        let y2 = a * eps;
        let y3 = y2 + 2.0 * a * eps;
        let profile = [
            (0.0, -1.0),
            (3.0, -1.0),
            (3.0, y3),
            (2.0, y2),
            (1.0, 0.0),
            (0.0, 0.0),
        ];
        let mut pr = topo::test_support::prism::<f64>(&profile, 1.0, tol());
        let walls = |body: &topo::Body<f64>| -> Vec<(topo::FaceKey, topo::SurfaceKey, f64)> {
            body.faces()
                .filter_map(|(f, face)| match body.face_surface(f) {
                    Ok(geom::Surface::Plane { frame, .. })
                        if frame.axis().y.abs() > 0.5 && frame.origin().y > -0.5 =>
                    {
                        Some((f, face.surface, frame.axis().x / eps))
                    }
                    _ => None,
                })
                .collect()
        };
        let before = walls(&pr.body);
        assert_eq!(before.len(), 3, "a = {a}: three walls before");
        let original = pr.body.clone();
        pr.body
            .merge_coplanar_faces(tol())
            .unwrap_or_else(|e| panic!("a = {a}: the run merges: {e:?}"));
        let after = walls(&pr.body);
        assert_eq!(after.len(), 1, "a = {a}: one wall after: {after:?}");
        if a > 0.5 {
            assert!(
                leans(after[0].2, a),
                "a = {a}: the middle wall's record is kept, not one leaning {} ε",
                after[0].2
            );
        }
        // The rule, read wall by wall in face order: the first record every
        // other wall reads Zero against over itself is the one kept, at
        // either lean (a reversed candidate order keeps another).
        let holds = |on: usize| {
            (0..before.len()).filter(|&w| w != on).all(|w| {
                topo::test_support::rule_reading(
                    (&original, before[w].0),
                    (&original, before[on].0),
                    geom_core::Band::linear(tol()).expect("the witness band"),
                ) == "Zero"
            })
        };
        let first = (0..before.len())
            .find(|&on| holds(on))
            .unwrap_or_else(|| panic!("a = {a}: a record holds the run"));
        assert_eq!(
            after[0].1, before[first].1,
            "a = {a}: the first record in face order that holds every wall is kept"
        );
    }
}

/// **Three slabs with flush tops**: `C` short and leaning `0.5 ε` per
/// unit, `A` level, `B` level and `L` long. The level record holds `C`'s
/// top (within `0.5 ε`) and every level top; `C`'s holds `A`'s and, at
/// `L = 1`, `B`'s. Every member order builds one top face, on the level
/// record wherever `C` is not written first or `L = 100`.
#[test]
#[ignore = "the n-ary door's sets are stage 2 of the one-record unit; run: cargo nextest run -p topo --run-ignored only -E 'test(one_record_per_set_probes)'"]
fn three_flush_slabs_build_one_top_in_every_order() {
    for len in [1.0, 100.0] {
        let c = slab(-1.0, 0.5, 0.5 * tol().eps());
        let a = slab(0.0, 1.0, 0.0);
        let b = slab(1.0, 1.0 + len, 0.0);
        for order in ORDERS3 {
            let what = format!("C=0, A=1, B=2 in {order:?} at L = {len}");
            let u = nary(&[&c, &a, &b], &order).unwrap_or_else(|e| panic!("{what}: builds: {e}"));
            let tops = horizontal(&u, true, 0.0);
            assert_eq!(tops.len(), 1, "{what}: one top record: {tops:?}");
            if order[0] != 0 || len > 2.0 {
                assert!(
                    !leans(tops[0].1, 0.5),
                    "{what}: the level record is kept, not one leaning {} ε",
                    tops[0].1
                );
            }
        }
    }
}

/// **A plate with two blocks**, one resting `0.9 ε` above its top and
/// one `0.9 ε` into it: on the plate's record each block's bottom reads
/// within `0.9 ε`, so every order builds.
#[test]
#[ignore = "the n-ary door's sets are stage 2 of the one-record unit; run: cargo nextest run -p topo --run-ignored only -E 'test(one_record_per_set_probes)'"]
fn a_plate_with_blocks_either_side_of_its_top_builds_in_every_order() {
    let eps = tol().eps();
    let p = block("P", (0.0, 4.0), (0.0, 1.0), (-1.0, 0.0));
    let x = block("X", (0.5, 1.5), (0.0, 1.0), (0.9 * eps, 1.0));
    let y = block("Y", (2.5, 3.5), (0.0, 1.0), (-0.9 * eps, 1.0));
    for order in ORDERS3 {
        nary(&[&p, &x, &y], &order)
            .unwrap_or_else(|e| panic!("P=0, X=1, Y=2 in {order:?}: builds: {e}"));
    }
}

/// **A three-box chain**: `m0`'s top at `z = 0`, `m1`'s beside it at
/// `0.9 ε`, `m2` resting on `m1` from `1.8 ε`. Every order builds.
#[test]
#[ignore = "the n-ary door's sets are stage 2 of the one-record unit; run: cargo nextest run -p topo --run-ignored only -E 'test(one_record_per_set_probes)'"]
fn a_three_box_chain_builds_in_every_order() {
    let eps = tol().eps();
    let m0 = block("m0", (0.0, 1.0), (0.0, 1.0), (-1.0, 0.0));
    let m1 = block("m1", (1.0, 2.0), (0.0, 1.0), (-1.0, 0.9 * eps));
    let m2 = block("m2", (1.2, 2.0), (0.0, 1.0), (1.8 * eps, 1.0));
    for order in ORDERS3 {
        nary(&[&m0, &m1, &m2], &order)
            .unwrap_or_else(|e| panic!("m0=0, m1=1, m2=2 in {order:?}: builds: {e}"));
    }
}

/// **A set with faces of both operands ends on one record key in the
/// result**: two flush blocks side by side, their tops one set. The glue
/// door leaves B's top on its copy of A's record; the result makes the
/// two keys one, so the output merge, which joins only runs on one
/// record, joins the two tops into one face, in both orders. Red where
/// the result does not make the set's two keys one (the merge refuses a
/// run on two records).
#[test]
fn a_set_from_both_operands_ends_on_one_record_in_the_result() {
    let a = block("A", (0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
    let b = block("B", (1.0, 2.0), (0.0, 1.0), (0.0, 1.0));
    for (order, p, q) in [("A ∪ B", &a, &b), ("B ∪ A", &b, &a)] {
        let u = united(p, q).unwrap_or_else(|e| panic!("{order}: the union builds: {e}"));
        let tops: Vec<topo::FaceKey> = u
            .faces()
            .filter(|&(f, face)| {
                matches!(u.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                    if (if face.sense { frame.axis().z } else { -frame.axis().z }) > 0.9)
            })
            .map(|(f, _)| f)
            .collect();
        assert_eq!(tops.len(), 1, "{order}: one top face: {tops:?}");
        assert_eq!(
            horizontal(&u, true, 1.0).len(),
            1,
            "{order}: one top record"
        );
    }
}

/// **A face the result holds is read back to the operands as the glue
/// door's act left them**: a short slab leaning `0.5 ε` per unit over
/// `x ∈ [0.2, 0.8]`, inside a level one `100` long from `x = 0`, their
/// tops one set on the level record (the leaning top reads within
/// `0.4 ε` of it over itself; the level top reads `50 ε` apart from the
/// leaning one). Where the level slab is written first the union keeps
/// its copy of the shared region and drops the short top whole, which
/// the kept face holds; that holding is read against the dropped face's
/// carrier. On the operands as given the leaning top lies `50 ε` off the
/// finished level face over the two; on the operands as the act left
/// them it wears the level record.
/// Every finished face holds the operand faces it is a piece of. Red
/// where the holdings are read against the operands as given.
#[test]
fn the_holdings_read_the_operands_as_the_act_left_them() {
    let x = slab(0.2, 0.8, 0.5 * tol().eps());
    let y = slab(0.0, 100.0, 0.0);
    for (order, p, q) in [("X ∪ Y", &x, &y), ("Y ∪ X", &y, &x)] {
        let out = match topo::union(p, q, tol()) {
            Ok(BooleanResult::Body(bb)) => bb,
            other => panic!("{order}: the union builds: {:?}", other.map(|_| ())),
        };
        for (f, held) in out.holdings.faces() {
            assert!(
                held.faces().is_some(),
                "{order}: finished face {f:?} holds its operand faces: {held:?}"
            );
        }
    }
}

/// **A set no record holds refuses the operation**: `A` is two slabs
/// whose tops lean `1 ε` per unit opposite ways about `x = 1.1`, one
/// over `x ∈ [−9, 1]` and one over `[1.2, 11.2]`, and `B` a block
/// resting across both from `x = 0.5` to `1.7`, its bottom level at
/// `z = 0`. Each top holds `B`'s bottom over that bottom (within
/// `0.6 ε`), so the two pairs chain into one set; but each top reads the
/// other's record apart at its far end (`20 ε`), and `B`'s level record
/// reads each top past the band at its far end (`10 ε`): no record holds
/// the set, in either order.
#[test]
fn a_set_no_record_holds_refuses_the_operation() {
    let eps = tol().eps();
    let left = finished(
        "left",
        mapped_cube::<f64>(
            move |x, y, z| {
                let gx = -9.0 + 10.0 * x;
                Point3::new(gx, y, -1.0 + z * (1.0 + eps * (gx - 1.1)))
            },
            tol(),
        ),
        tol(),
    );
    let right = finished(
        "right",
        mapped_cube::<f64>(
            move |x, y, z| {
                let gx = 1.2 + 10.0 * x;
                Point3::new(gx, y, -1.0 + z * (1.0 - eps * (gx - 1.1)))
            },
            tol(),
        ),
        tol(),
    );
    let a = united(&left, &right).unwrap_or_else(|e| panic!("the two slabs unite: {e}"));
    let b = block("B", (0.5, 1.7), (0.0, 1.0), (0.0, 1.0));
    for (order, p, q) in [("A ∪ B", &a, &b), ("B ∪ A", &b, &a)] {
        match topo::union(p, q, tol()) {
            Err(topo::BooleanError::NoRecordHolds { faces, undecided }) => {
                assert_eq!(
                    faces.iter().map(Vec::len).sum::<usize>(),
                    3,
                    "{order}: the set is the two tops and the bottom: {faces:?}"
                );
                assert!(
                    undecided,
                    "{order}: B's level record is passed over in band (each top's far end \
                     stands 10 ε off it), not ruled out definitely"
                );
            }
            other => panic!(
                "{order}: refuses, no record holding the set: {:?}",
                other.map(|_| ())
            ),
        }
    }
}

/// **A run no record holds refuses the merge**: five adjacent walls of
/// one prism, each `1` long and leaning `0.6 ε` per unit more than the
/// last. Each adjacent pair reads one carrier over the two of them, so
/// the five are one run; but every wall's record reads a wall at the far
/// end of the run at least `1.8 ε` off it, in band, so none holds the run
/// and the merge refuses the call.
#[test]
fn a_run_no_record_holds_refuses_the_merge() {
    let s = 0.6 * tol().eps();
    let profile = [
        (0.0, -1.0),
        (5.0, -1.0),
        (5.0, 10.0 * s),
        (4.0, 6.0 * s),
        (3.0, 3.0 * s),
        (2.0, s),
        (1.0, 0.0),
        (0.0, 0.0),
    ];
    let mut pr = topo::test_support::prism::<f64>(&profile, 1.0, tol());
    match pr.body.merge_coplanar_faces(tol()) {
        Err(topo::MergeCoplanarError::RunUnheld { faces, undecided }) => {
            assert_eq!(faces.len(), 5, "the run is the five walls: {faces:?}");
            assert!(undecided, "each record is passed over on readings in band");
        }
        other => panic!(
            "the merge refuses the run: {:?}",
            other.map(|o| o.groups.len())
        ),
    }
}

/// The walled body of PR 8351: a slab `x ∈ [−len, 1]` whose top leans
/// `0.3 ε` per unit, a wall `[1, 2] × [0, 1] × [−1, 1]`, and a level
/// slab `x ∈ [2, 3 + len]`, united; its two long tops are two records
/// in one plane within the band, kept apart by the wall.
fn walled(len: f64) -> AtRestBody<f64> {
    let eps = tol().eps();
    let lean = finished(
        "the leaning slab",
        mapped_cube::<f64>(
            move |x, y, z| {
                let gx = -len + x * (1.0 + len);
                Point3::new(gx, y, -1.0 + z * (0.3 * eps * gx + 1.0))
            },
            tol(),
        ),
        tol(),
    );
    let wall = block("the wall", (1.0, 2.0), (0.0, 1.0), (-1.0, 1.0));
    let level = block("the level slab", (2.0, 3.0 + len), (0.0, 1.0), (-1.0, 0.0));
    let a = united(&lean, &wall).unwrap_or_else(|e| panic!("the slab and the wall unite: {e}"));
    united(&a, &level).unwrap_or_else(|e| panic!("the walled body unites: {e}"))
}

/// **A cut between two long tops that lean apart refuses with no record
/// holding** (PR 8351's body; `work/oneround/a-cut-between-two-long-tops-that-lean-apart-refuses-with-no-record-holding.md`).
/// The tool is the wall's top half, `[1, 2] × [0, 1] × [0, 1]`: its
/// bottom touches each long top along an edge only (`x = 1`, `x = 2`),
/// reads Zero against each top's record over itself, and so chains the
/// two tops into one set; at length 50 the tops part by `15 ε`, past the
/// band, and no record holds both. Every op, in both orders, refuses at
/// the door. The base built all six (`A ∪ B` 104, `A ∖ B` 103, `A ∩ B`
/// 1). At length 1 the tops part by `0.3 ε` and every op builds. Red
/// where the door stops chaining edge contacts, which is PR 8351's
/// question.
#[test]
fn a_cut_between_two_long_tops_that_lean_apart_refuses_with_no_record_holding() {
    let tool = block("the tool", (1.0, 2.0), (0.0, 1.0), (0.0, 1.0));
    type Op = fn(
        &AtRestBody<f64>,
        &AtRestBody<f64>,
        Tol,
    ) -> Result<BooleanResult<f64>, topo::BooleanError>;
    let ops: [(&str, Op); 3] = [
        ("∪", |a, b, t| topo::union(a, b, t)),
        ("∖", |a, b, t| topo::subtract(a, b, t)),
        ("∩", |a, b, t| topo::intersect(a, b, t)),
    ];
    let long = walled(50.0);
    let short = walled(1.0);
    for (name, op) in ops {
        for (order, p, q) in [("A·B", &long, &tool), ("B·A", &tool, &long)] {
            match op(p, q, tol()) {
                Err(topo::BooleanError::NoRecordHolds { faces, undecided }) => {
                    assert_eq!(
                        faces.iter().map(Vec::len).sum::<usize>(),
                        3,
                        "{order} {name}: the set is the two tops and the tool's bottom: {faces:?}"
                    );
                    assert!(undecided, "{order} {name}: a record passed over in band");
                }
                other => panic!(
                    "{order} {name}: refuses with no record holding: {:?}",
                    other.map(|_| ())
                ),
            }
        }
        for (order, p, q) in [("A·B", &short, &tool), ("B·A", &tool, &short)] {
            assert!(
                op(p, q, tol()).is_ok(),
                "{order} {name}: at length 1 the op builds"
            );
        }
    }
}

/// **The door holds a pair whose faces never meet where the frame makes
/// their boxes overlap** (`work/oneround/the-glue-doors-pairs-come-from-box-overlap-so-what-is-held-depends-on-the-frame.md`,
/// parked on PR 8351). The walled body at length 50 united with
/// `[1.2, 2] × [0, 1] × [0, 1]`, whose bottom is `0.2` short of the
/// leaning top: axis-aligned the door never pairs the two and the union
/// builds; both turned 45° about `z`, their boxes overlap, the door
/// holds the pair on its Zero reading, chains it with the level top's,
/// and refuses. Pins the body as it stands; red when the door tests a
/// touch.
#[test]
fn a_turned_cut_holds_a_pair_whose_faces_never_meet() {
    let a = walled(50.0);
    let b = block("the short tool", (1.2, 2.0), (0.0, 1.0), (0.0, 1.0));
    assert!(united(&a, &b).is_ok(), "axis-aligned, the union builds");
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
    match topo::union(&turned(&a), &turned(&b), tol()) {
        Err(topo::BooleanError::NoRecordHolds { faces, .. }) => assert_eq!(
            faces.iter().map(Vec::len).sum::<usize>(),
            3,
            "the set is the two tops and the tool's bottom: {faces:?}"
        ),
        other => panic!(
            "turned 45°, the door chains a pair 0.2 apart and refuses: {:?}",
            other.map(|_| ())
        ),
    }
}

/// **A cut's set on a plane is restated across the reverted operand**:
/// under `∖` the second operand is reverted, and a plane's reverted
/// record is its frame run back, so the result's act moves the tool's
/// faces on the copy of the kept record onto it with each sense restated
/// (`boolean::ops::OneRecordTokens::of_result`). The walled body at
/// length 1 less the wall's top half: the pit's floor is the tool's
/// bottom, glued to the level top, and the cut builds, tier 3 green, at
/// `6 − 1 = 5`. Red where the result's act takes the
/// copy's chart as facing the kept one's under `∖`.
#[test]
fn a_cut_restates_its_floor_across_the_reverted_tool() {
    let a = walled(1.0);
    let tool = block("the tool", (1.0, 2.0), (0.0, 1.0), (0.0, 1.0));
    match topo::subtract(&a, &tool, tol()) {
        Ok(BooleanResult::Body(bb)) => {
            topo::validate_geometric(&bb.body, tol())
                .unwrap_or_else(|e| panic!("the cut holds tier 3: {e:?}"));
            let v = topo::test_support::volume_at("the cut", &bb.body, tol(), tol().eps()).volume;
            assert!(
                (v - 5.0).abs() < 1e-6_f64.max(10.0 * tol().eps()) * 5.0,
                "the cut's volume: {v}"
            );
        }
        other => panic!("the cut builds: {:?}", other.map(|_| ())),
    }
}
