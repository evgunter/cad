//! Review probes for PR 8925 (one operation reads each glued class once).
//! Each probe folds a scene in every member order and prints the end;
//! the assertions state what the ratified rule predicts.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use topo::test_support::{finished, prism_z, seamless_drum};
use topo::{AtRestBody, Body, NaryEnd};

fn tol() -> Tol {
    Tol::witness()
}

fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![Vec::new()];
    }
    let mut out = Vec::new();
    for rest in orders(n - 1) {
        for at in 0..=rest.len() {
            let mut order = rest.clone();
            order.insert(at, n - 1);
            out.push(order);
        }
    }
    out
}

type End = Result<usize, String>;

fn nary(blocks: &[AtRestBody<f64>], order: &[usize]) -> End {
    let members: Vec<topo::NaryMember<'_, f64>> = order
        .iter()
        .zip(0..)
        .map(|(&i, rank)| topo::NaryMember {
            body: &blocks[i],
            rank,
        })
        .collect();
    let run = topo::nary_boolean(
        topo::NaryOp::Union,
        &members,
        topo::SweepStrategy::Realized,
        tol(),
    );
    match (&run.end, run.result()) {
        (NaryEnd::Built, Some(result)) => {
            topo::validate_geometric(&result.body, tol())
                .map_err(|e| format!("built and fails tier 3: {e:?}"))?;
            Ok(result.body.faces().count())
        }
        (end, _) => Err(format!("{end:?}")),
    }
}

fn slab(x0: f64, x1: f64, z: impl Fn(f64) -> f64) -> AtRestBody<f64> {
    let profile = [(x0, 0.0), (x1, 0.0), (x1, z(x1)), (x0, z(x0))];
    finished(
        "a slab",
        prism_z::<f64>(&profile, 0.0, 1.0, tol()).body,
        tol(),
    )
}

fn boxed(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    let profile = [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
    finished(
        "a box",
        prism_z::<f64>(&profile, z.0, z.1, tol()).body,
        tol(),
    )
}

fn report(name: &str, blocks: &[AtRestBody<f64>]) -> Vec<(Vec<usize>, End)> {
    let ends: Vec<(Vec<usize>, End)> = orders(blocks.len())
        .into_iter()
        .map(|o| {
            let e = nary(blocks, &o);
            (o, e)
        })
        .collect();
    for (o, e) in &ends {
        println!("PROBE [{name}] {o:?}: {e:?}");
    }
    ends
}

fn alike(ends: &[(Vec<usize>, End)]) -> bool {
    ends.iter().all(|(_, e)| e.is_ok() == ends[0].1.is_ok())
}

/// Three level stairs, each `step` above the last: the middle top holds
/// both others within `step`.
#[test]
fn three_stairs_whose_middle_holds_build_in_every_order() {
    let eps = tol().eps();
    for k in [0.6, 0.9] {
        let step = k * eps;
        let blocks: Vec<_> = (0..3)
            .map(|i| {
                let top = 1.0 + step * f64::from(i);
                slab(f64::from(i), f64::from(i + 1), move |_| top)
            })
            .collect();
        let ends = report(&format!("three stairs {k}ε"), &blocks);
        assert!(alike(&ends), "three stairs {k}ε: orders part: {ends:?}");
        assert!(ends[0].1.is_ok(), "three stairs {k}ε: the middle holds: {ends:?}");
    }
}

/// Three overlapping slabs, tops `step` apart: three overlapping
/// one-carrier pairs over one region.
#[test]
fn three_overlapping_slabs_fold_alike() {
    let eps = tol().eps();
    for k in [0.4, 0.6, 0.9] {
        let step = k * eps;
        let blocks: Vec<_> = (0..3)
            .map(|i| {
                let top = 1.0 + step * f64::from(i);
                slab(f64::from(i), f64::from(i) + 2.0, move |_| top)
            })
            .collect();
        let ends = report(&format!("overlap {k}ε"), &blocks);
        assert!(alike(&ends), "overlap {k}ε: orders part: {ends:?}");
    }
}

/// A Rest pair and a Continuation pair in one class: a box sat on slab
/// A's top, A's top continuing B's.
#[test]
fn a_mixed_rest_and_continuation_class_folds_alike() {
    let eps = tol().eps();
    for k in [0.0, 0.4, 0.8] {
        let s = k * eps;
        let blocks = vec![
            slab(0.0, 1.0, |_| 1.0),
            slab(1.0, 2.0, move |_| 1.0 + s),
            boxed((0.25, 0.75), (1.0 + 0.5 * s, 2.0), (0.25, 0.75)),
        ];
        let ends = report(&format!("mixed {k}ε"), &blocks);
        assert!(alike(&ends), "mixed {k}ε: orders part: {ends:?}");
        assert!(ends[0].1.is_ok(), "mixed {k}ε: builds: {ends:?}");
    }
}

/// Curved carriers: three drums stacked on z, radii one apart by `k`ε.
#[test]
fn three_stacked_drums_fold_alike() {
    let eps = tol().eps();
    for k in [0.0, 0.4, 0.6] {
        let blocks: Vec<AtRestBody<f64>> = (0..3)
            .map(|i| {
                let r = 1.0 + k * eps * f64::from(i);
                let body: Body<f64> = seamless_drum(r, 1.0, tol());
                let moved = topo::transform_rigid(
                    &body,
                    &geom_core::RigidMotion::translation(geom_core::Vec3::new(
                        0.0,
                        0.0,
                        f64::from(i),
                    ))
                    .unwrap(),
                )
                .unwrap();
                finished("a drum", moved, tol())
            })
            .collect();
        let ends = report(&format!("drums {k}ε"), &blocks);
        assert!(alike(&ends), "drums {k}ε: orders part: {ends:?}");
    }
}

/// `[topo.one-record.kept]` against `[operations.operators]`: member 0
/// is a slab with a slot cut down through its top, so its two top
/// fragments wear one record; member 1 continues the right fragment
/// falling `s` per unit for `len`. The flat record (worn outside the
/// class, by the left fragment) misses member 1's far corner by
/// `s·len`; member 1's falling record holds the right fragment's
/// corners within `s`. The key rule refuses; "first-listed that holds"
/// builds. A third member under member 0 makes the fold n-ary.
#[test]
fn a_record_worn_outside_the_class_that_does_not_hold() {
    let eps = tol().eps();
    let (s, len) = (0.4 * eps, 30.0);
    let base = slab(0.0, 3.0, |_| 1.0);
    let tool = boxed((1.0, 2.0), (0.5, 2.0), (-1.0, 2.0));
    let notched = match topo::subtract(&base, &tool, tol()) {
        Ok(topo::BooleanResult::Body(b)) => b.body,
        other => panic!("the slot: {other:?}"),
    };
    let tops: Vec<_> = notched
        .faces()
        .filter(|(_, f)| match notched.get_surface(f.surface) {
            Ok(geom::Surface::Plane { frame, .. }) => frame.axis().y.abs() > 0.9,
            _ => false,
        })
        .map(|(k, f)| (k, f.surface))
        .collect();
    println!("PROBE [worn outside] y-faces of the slotted slab: {tops:?}");
    let falling = move |x: f64| 1.0 - s * (x - 3.0);
    let blocks = vec![
        notched,
        slab(3.0, 4.0, falling),
        slab(4.0, 4.0 + len, falling),
    ];
    let ends = report("worn outside, n-ary", &blocks);
    // The control: member 0 is tower B alone, so its record is worn by no face outside the class.
    let control = vec![
        slab(2.0, 3.0, |_| 1.0),
        slab(3.0, 4.0, falling),
        slab(4.0, 4.0 + len, falling),
    ];
    let control_ends = report("worn outside control (unslotted)", &control);
    assert!(alike(&control_ends), "control: orders part: {control_ends:?}");
    assert!(alike(&ends), "worn outside: orders part: {ends:?}");
}

fn nary_op(op: topo::NaryOp, blocks: &[AtRestBody<f64>], order: &[usize]) -> End {
    let members: Vec<topo::NaryMember<'_, f64>> = order
        .iter()
        .zip(0..)
        .map(|(&i, rank)| topo::NaryMember {
            body: &blocks[i],
            rank,
        })
        .collect();
    let run = topo::nary_boolean(op, &members, topo::SweepStrategy::Realized, tol());
    match (&run.end, run.result()) {
        (NaryEnd::Built, Some(result)) => {
            topo::validate_geometric(&result.body, tol())
                .map_err(|e| format!("built and fails tier 3: {e:?}"))?;
            Ok(result.body.faces().count())
        }
        (NaryEnd::Empty, _) => Err("empty".to_owned()),
        (end, _) => Err(format!("{end:?}")),
    }
}

/// A subtract's tools flush with the kept body's top: the tools' tops
/// and the kept top are one class across the members, read with the
/// tools turned. Both tool orders; exact and `k`ε proud.
#[test]
fn a_subtract_whose_tools_are_flush_with_the_top_folds_alike() {
    let eps = tol().eps();
    for k in [0.0, 0.4] {
        let d = k * eps;
        let blocks = vec![
            boxed((0.0, 3.0), (0.0, 3.0), (0.0, 3.0)),
            boxed((-1.0, 1.0), (-1.0, 4.0), (2.0, 3.0 + d)),
            boxed((2.0, 4.0), (-1.0, 4.0), (2.0, 3.0 - d)),
            boxed((1.2, 1.8), (1.2, 1.8), (2.5, 3.0 + 0.5 * d)),
        ];
        for order in [vec![0, 1, 2, 3], vec![0, 2, 1, 3], vec![0, 3, 1, 2], vec![0, 3, 2, 1]] {
            let e = nary_op(topo::NaryOp::Subtract, &blocks, &order);
            println!("PROBE [subtract flush {k}ε] {order:?}: {e:?}");
        }
        for order in [vec![0, 1, 2], vec![0, 2, 1]] {
            let e = nary_op(topo::NaryOp::Subtract, &blocks, &order);
            println!("PROBE [subtract flush {k}ε, two tools] {order:?}: {e:?}");
        }
    }
}

/// An intersect of three boxes sharing a top within ε.
#[test]
fn an_intersect_sharing_a_top_folds_alike() {
    let eps = tol().eps();
    for k in [0.0, 0.4] {
        let d = k * eps;
        let blocks = vec![
            boxed((0.0, 3.0), (0.0, 3.0), (0.0, 3.0)),
            boxed((0.5, 3.5), (0.5, 3.5), (-1.0, 3.0 + d)),
            boxed((-0.5, 2.5), (-0.5, 2.5), (-1.0, 3.0 + 2.0 * d)),
        ];
        let ends: Vec<_> = orders(3)
            .into_iter()
            .map(|o| {
                let e = nary_op(topo::NaryOp::Intersect, &blocks, &o);
                println!("PROBE [intersect top {k}ε] {o:?}: {e:?}");
                (o, e)
            })
            .collect();
        assert!(alike(&ends), "intersect {k}ε: {ends:?}");
    }
}
