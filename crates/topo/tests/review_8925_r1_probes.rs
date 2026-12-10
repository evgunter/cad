//! Review probes for PR 8925 (R1): scenes the PR's member-order table
//! did not try. Each probe reports; the asserting ones say what they
//! assert. Run by hand: `cargo nextest run -p topo --test all
//! review_8925_r1_probes --run-ignored all --no-capture`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Tol, Vec3};
use topo::test_support::{brick, finished, prism_z, seamless_drum};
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

/// The planes square to `up` the body's faces wear: (count, normals).
fn across(body: &Body<f64>, up: [f64; 3]) -> Vec<[f64; 3]> {
    body.faces()
        .filter_map(|(_, face)| match body.get_surface(face.surface) {
            Ok(geom::Surface::Plane { frame, .. }) => {
                let n = frame.axis();
                ((n.x * up[0] + n.y * up[1] + n.z * up[2]).abs() > 0.9).then_some([n.x, n.y, n.z])
            }
            _ => None,
        })
        .collect()
}

type End = Result<(usize, usize, Vec<[f64; 3]>), String>;

fn nary(op: topo::NaryOp, blocks: &[AtRestBody<f64>], order: &[usize], up: [f64; 3]) -> End {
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
            let a = across(&result.body, up);
            Ok((a.len(), result.body.faces().count(), a))
        }
        (end, _) => Err(format!("{end:?} (steps run: {})", run.steps.len())),
    }
}

fn slab(x0: f64, x1: f64, z: impl Fn(f64) -> f64) -> Body<f64> {
    let profile = [(x0, 0.0), (x1, 0.0), (x1, z(x1)), (x0, z(x0))];
    prism_z::<f64>(&profile, 0.0, 1.0, tol()).body
}

fn fin(what: &str, b: Body<f64>) -> AtRestBody<f64> {
    finished(what, b, tol())
}

/// **Claim 5: the worn-outside census against "the first-listed that
/// holds".** The lever of length 3 (A flat over `[0, 1]`, B falling `s`
/// from A's edge, C continuing B's plane), except A is a U: a slab over
/// `[-3, 1]` with a notch cut out of its top over `[-2, 0]`, so its top
/// is two faces on one record, the right prong in the class, the left
/// one outside it. B's record holds every cell the class moves (A's
/// right prong within `s`, C exactly); A's does not hold C's far corner
/// (`4s` off). The plain lever is printed beside it.
#[test]
#[ignore = "review probe"]
fn r1_claim5_a_u_shaped_first_member_whose_record_is_worn_outside() {
    let eps = tol().eps();
    let s = -0.4 * eps;
    let z = move |x: f64| if x <= 1.0 { 1.0 } else { 1.0 - s * (x - 1.0) };
    let u = {
        let base = fin("the U's slab", slab(-3.0, 1.0, z));
        let notch = fin(
            "the notch",
            brick((-2.0, 0.0), (0.5, 2.0), (-1.0, 2.0), tol()),
        );
        match topo::subtract(&base, &notch, tol()) {
            Ok(topo::BooleanResult::Body(b)) => b.body,
            other => panic!("the U: {other:?}"),
        }
    };
    let tops: Vec<_> = u
        .faces()
        .filter(|(_, f)| match u.get_surface(f.surface) {
            Ok(geom::Surface::Plane { frame, .. }) => frame.axis().y.abs() > 0.9,
            _ => false,
        })
        .map(|(k, f)| (k, f.surface))
        .collect();
    println!("U's faces across y (face, record): {tops:?}");
    let plain = vec![
        fin("A", slab(0.0, 1.0, z)),
        fin("B", slab(1.0, 2.0, z)),
        fin("C", slab(2.0, 5.0, z)),
    ];
    let with_u = vec![u, fin("B", slab(1.0, 2.0, z)), fin("C", slab(2.0, 5.0, z))];
    for (name, blocks) in [("plain lever 3", &plain), ("U lever 3", &with_u)] {
        for order in orders(3) {
            println!(
                "CLAIM5 [{name}] {order:?}: {:?}",
                nary(topo::NaryOp::Union, blocks, &order, [0.0, 1.0, 0.0]).map(|(a, f, _)| (a, f))
            );
        }
    }
}

/// **Claim 1/2: an n-ary subtract whose tools' tops are flush with the
/// kept block's top.** The class of the block's top and each tool's top
/// is decided before the fold and the tools' copies re-charted onto the
/// block's plane. Every order of the tools, the block first, against
/// the binary chain.
#[test]
#[ignore = "review probe"]
fn r1_claim2_an_nary_subtract_with_flush_tool_tops() {
    let eps = tol().eps();
    for lift in [0.0, 0.3 * eps, -0.3 * eps] {
        let block = fin("block", brick((0.0, 6.0), (0.0, 1.0), (0.0, 1.0), tol()));
        let t1 = fin(
            "t1",
            brick((1.0, 2.0), (-1.0, 2.0), (0.5, 1.0 + lift), tol()),
        );
        let t2 = fin(
            "t2",
            brick((3.0, 4.0), (-1.0, 2.0), (0.5, 1.0 + lift), tol()),
        );
        let t3 = fin("t3", brick((4.5, 5.0), (-1.0, 2.0), (0.5, 2.0), tol()));
        let blocks = [block, t1, t2, t3];
        for tools in orders(3) {
            let order: Vec<usize> = core::iter::once(0)
                .chain(tools.iter().map(|t| t + 1))
                .collect();
            let n = nary(topo::NaryOp::Subtract, &blocks, &order, [0.0, 0.0, 1.0]);
            let mut acc = blocks[0].clone();
            let mut chain = Ok(());
            for &i in &order[1..] {
                match topo::subtract(&acc, &blocks[i], tol()) {
                    Ok(topo::BooleanResult::Body(b)) => acc = b.body,
                    other => {
                        chain = Err(format!("{other:?}"));
                        break;
                    }
                }
            }
            println!(
                "SUBTRACT lift {:.2}ε {order:?}: n-ary {:?}; chain {:?} {}",
                lift / eps,
                n.as_ref().map(|(a, f, _)| (a, f)),
                chain,
                acc.faces().count()
            );
        }
    }
}

/// **Claim 2: three coaxial drums stacked along z whose radii step by
/// `0.6ε`**: the middle wall holds both ends, the ends stand `1.2ε`
/// apart. Every order.
#[test]
#[ignore = "review probe"]
fn r1_claim2_three_coaxial_drums_whose_radii_step() {
    let eps = tol().eps();
    let drum = |r: f64, z0: f64| {
        let b = seamless_drum::<f64>(r, 1.0, tol());
        let m =
            geom_core::test_support::rigid(&Affine3::translation(Vec3::new(0.0, 0.0, z0)), tol());
        fin("drum", topo::transform_rigid(&b, &m).expect("moved"))
    };
    for step in [0.0, 0.6 * eps] {
        let blocks = [
            drum(1.0, 0.0),
            drum(1.0 + step, 1.0),
            drum(1.0 + 2.0 * step, 2.0),
        ];
        for order in orders(3) {
            println!(
                "DRUMS step {:.1}ε {order:?}: {:?}",
                step / eps,
                nary(topo::NaryOp::Union, &blocks, &order, [0.0, 0.0, 1.0]).map(|(a, f, _)| (a, f))
            );
        }
    }
}

/// **Claim 2: the kept description turns on member order** (by design,
/// `[operations.operators]`): the lever of length 3's top normal in each
/// order.
#[test]
#[ignore = "review probe"]
fn r1_claim2_the_kept_description_in_each_order() {
    let eps = tol().eps();
    let s = -0.4 * eps;
    let z = move |x: f64| if x <= 1.0 { 1.0 } else { 1.0 - s * (x - 1.0) };
    let blocks = vec![
        fin("A", slab(0.0, 1.0, z)),
        fin("B", slab(1.0, 2.0, z)),
        fin("C", slab(2.0, 5.0, z)),
    ];
    for order in orders(3) {
        let end = nary(topo::NaryOp::Union, &blocks, &order, [0.0, 1.0, 0.0]);
        println!(
            "KEPT {order:?}: {:?}",
            end.map(|(_, _, n)| n
                .into_iter()
                .filter(|n| n[1] > 0.0)
                .map(|n| n[0] / eps)
                .collect::<Vec<_>>())
        );
    }
}
