//! Claim 6: boxes of poses against their members. A box that closes (no
//! escalation on its record) must give, at every member, the same outcome and
//! the same verdicts in the same order.
#![allow(clippy::all)]

mod common;
use common::*;
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::sym::with_session;
use geom_core::{Interval, ParamSymbol, Sym, SymBudget};
use topo::BooleanErrorKind;

/// The second solid of pose `id`, by its moving lengths `p` (quarters).
fn b_of<T: Scalar>(id: usize, p: &[T]) -> Vec<Prism<T>> {
    let k = T::from_f64;
    let q = |i: usize| p[i].clone();
    let boxed = |x: (T, T), y: (T, T), z: (T, T)| Prism {
        axis: 0,
        profile: vec![
            (y.0.clone(), z.0.clone()),
            (y.1.clone(), z.0.clone()),
            (y.1.clone(), z.1.clone()),
            (y.0.clone(), z.1.clone()),
        ],
        w: x,
    };
    let tri = |x: (T, T), pts: [(T, T); 3]| Prism {
        axis: 0,
        profile: pts.to_vec(),
        w: x,
    };
    match id {
        // the author's: the far wall moves
        0 => vec![boxed((k(2.5) + q(0), k(4.0)), (k(5.0), k(6.0)), (k(3.0), k(4.0)))],
        // the corner leaves the point along the face's edge
        1 => vec![boxed((k(2.5), k(4.0)), (k(5.0) + q(0), k(6.0)), (k(3.0), k(4.0)))],
        // the corner leaves the point square to the face's edge
        2 => vec![boxed((k(2.5), k(4.0)), (k(5.0), k(6.0)), (k(3.0) + q(0), k(4.0)))],
        // the wall passes through the plane of the touching face
        3 => vec![boxed((k(2.5), k(4.0) + q(0)), (k(5.0), k(6.0)), (k(3.0), k(4.0)))],
        // two lengths at once: the corner moves in the wall
        4 => vec![boxed((k(2.5), k(4.0)), (k(5.0) + q(0), k(6.0)), (k(3.0) + q(1), k(4.0)))],
        // a wedge through the wall whose edge turns through the box's bottom edge
        5 => vec![tri(
            (k(2.0), k(5.0)),
            [(k(5.0), k(3.0)), (k(6.0), k(3.0) + q(0)), (k(5.0), k(4.0))],
        )],
        // a wedge through the wall whose edge turns through the narrow wedge's slope
        6 => vec![tri(
            (k(2.0), k(5.0)),
            [(k(5.0), k(3.0)), (k(3.0), k(2.0) + q(0)), (k(4.0), k(1.0))],
        )],
        // a box across the wall with an edge through the point; the edge moves off
        7 => vec![boxed((k(2.0), k(4.0)), (k(5.0) + q(0), k(6.0)), (k(2.0), k(5.0)))],
        // the same, two walls at once
        8 => vec![boxed((k(2.0), k(4.0) + q(1)), (k(5.0) + q(0), k(6.0)), (k(2.0), k(5.0)))],
        // a wedge on the far side whose edge turns through the plane of the wall
        9 => vec![Prism {
            axis: 2,
            profile: vec![(k(4.0), k(5.0)), (k(6.0), k(5.0) ), (k(4.0) + q(0), k(7.0))],
            w: (k(3.0), k(4.0)),
        }],
        _ => unreachable!(),
    }
}

fn recorded<T: Scalar>(id: usize, p: &[T]) -> Vec<(Option<BooleanErrorKind>, Recorded)> {
    let a: Vec<Prism<T>> = touching(0, (0.0, 0.0), 4.0, 6.0, 3.0).iter().map(lift).collect();
    let a = solid(&a).expect("a builds");
    let b = solid(&b_of(id, p)).expect("b builds");
    (0..OPS.len())
        .map(|op| {
            let bracket = Bracket::open();
            let refused = operate(op, &a, &b).err().map(|why| why.kind());
            (refused, bracket.finish())
        })
        .collect()
}

fn run(id: usize, centre: &[f64], half: f64, report: &mut Vec<String>) -> usize {
    let n = centre.len();
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let over = std::panic::catch_unwind(|| {
        with_session(budget, || {
            let p: Vec<Sym<Interval>> = (0..n)
                .map(|i| {
                    let s = ParamSymbol::new(test_utils::symbol_id(&format!("p{i}")));
                    let (lo, hi) = (centre[i] - half, centre[i] + half);
                    Sym::param_over(s, Interval::from_bounds(lo, hi), lo, hi)
                })
                .collect();
            recorded(id, &p)
        })
        .0
    });
    let Ok(over) = over else {
        report.push(format!("pose {id} c={centre:?} h={half:e}: the box PANICS"));
        return 0;
    };
    let mut members: Vec<Vec<f64>> = Vec::new();
    for mask in 0..(1usize << n) {
        members.push((0..n).map(|i| centre[i] + if mask >> i & 1 == 1 { half } else { -half }).collect());
    }
    members.push(centre.to_vec());
    let mut d = Draw(id as u64 * 77 + 5);
    for _ in 0..3 {
        members.push(
            (0..n)
                .map(|i| centre[i] - half + 2.0 * half * (d.next() % 1000) as f64 / 999.0)
                .collect(),
        );
    }
    let mut closed = 0;
    let outs: Vec<String> = over
        .iter()
        .map(|o| {
            let c = if o.1.escalations.is_empty() { "closed" } else { "open" };
            format!("{}:{c}", o.0.map_or("builds".into(), |k| format!("{k:?}")))
        })
        .collect();
    println!("pose {id} c={centre:?} h={half:e}: {}", outs.join(" "));
    for m in &members {
        let got = std::panic::catch_unwind(|| recorded(id, m));
        let Ok(got) = got else {
            report.push(format!("pose {id} c={centre:?} h={half:e}: member {m:?} PANICS"));
            continue;
        };
        for (k, (over, member)) in over.iter().zip(&got).enumerate() {
            if !over.1.escalations.is_empty() {
                continue;
            }
            closed += 1;
            if over.0 != member.0 {
                report.push(format!(
                    "pose {id} c={centre:?} h={half:e} {} member {m:?}: box {:?}, member {:?}",
                    OPS[k].0, over.0, member.0
                ));
            } else if over.1.verdicts != member.1.verdicts {
                let at = over.1.verdicts.iter().zip(&member.1.verdicts).position(|(x, y)| x != y);
                report.push(format!(
                    "pose {id} c={centre:?} h={half:e} {} member {m:?}: verdicts differ ({} against {}), first at {at:?}: {:?} | {:?}",
                    OPS[k].0,
                    over.1.verdicts.len(),
                    member.1.verdicts.len(),
                    at.map(|i| &over.1.verdicts[i]),
                    at.map(|i| &member.1.verdicts[i]),
                ));
            }
        }
    }
    closed
}

#[test]
fn boxes_against_members() {
    std::panic::set_hook(Box::new(|_| {}));
    let only: Option<usize> = std::env::var("POSE").ok().and_then(|s| s.parse().ok());
    let mut report = Vec::new();
    let mut closed = 0;
    // (pose, centre, half-width)
    let mut runs: Vec<(usize, Vec<f64>, f64)> = Vec::new();
    for id in [0, 1, 2, 3, 5, 6, 7, 9] {
        for (c, h) in [
            (0.0, 1e-3),   // through the touching pose
            (0.0, 1e-8),   // inside the band
            (2e-3, 1e-3),  // clear, to one side
            (-2e-3, 1e-3), // clear, to the other
            (3e-6, 1e-6),  // just outside the band
            (-3e-6, 1e-6),
            (0.5, 1e-3),   // far
        ] {
            runs.push((id, vec![c], h));
        }
    }
    for id in [4, 8] {
        for (c, h) in [
            ([0.0, 0.0], 1e-3),
            ([0.0, 0.0], 1e-8),
            ([2e-3, 2e-3], 1e-3),
            ([-2e-3, 2e-3], 1e-3),
            ([2e-3, -2e-3], 1e-3),
            ([-2e-3, -2e-3], 1e-3),
            ([0.0, 2e-3], 1e-3),
            ([2e-3, 0.0], 1e-3),
            ([0.0, -2e-3], 1e-3),
            ([-2e-3, 0.0], 1e-3),
        ] {
            runs.push((id, c.to_vec(), h));
        }
    }
    for (id, c, h) in runs {
        if only.is_some_and(|o| o != id) {
            continue;
        }
        closed += run(id, &c, h, &mut report);
    }
    println!("closed operation-members: {closed}");
    println!("contradictions: {}", report.len());
    for r in &report {
        println!("  {r}");
    }
}
