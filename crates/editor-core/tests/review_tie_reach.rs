//! Review probes of PR 10991: a reference read at a divider's reach.
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout, clippy::all)]

use crate::blocks::{failure, run};
use crate::fixture::{self, desc, insert, len, plane_on, table};
use editor_core::{Bodies, BodyRead, Node, Operand, ProfileDoc, RecipeNodeId, RoleSeg, Sense};
use geom_core::Tol;

fn prism(doc: ProfileDoc, corners: Vec<(f64, f64)>, height: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(doc, Node::Profile(desc(vec![corners])));
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(height),
            slide: editor_core::straight(),
        },
    )
}

#[derive(Clone, Copy, Debug)]
struct Pose {
    height: f64,
    long: f64,
    turn: f64,
    lean: f64,
    split: bool,
    swap: bool,
    op: u8,
}

/// The document of `emit_crossing_sense_at_a_tie`, its blocks `height` tall
/// and the tool's edge at their middle.
fn senses(p: Pose) -> Result<Vec<Vec<Sense>>, String> {
    let doc = ProfileDoc::empty_derived("review-tie-reach", Tol::witness());
    let first = vec![(1.5, 1.5), (1.0, 1.5), (1.0, 1.0), (1.5, 1.0)];
    let second = vec![(1.5 - p.lean, 1.5), (1.5, 1.0), (2.0, 1.0), (2.0, 1.5)];
    let (doc, a) = prism(doc, first, p.height);
    let read = fixture::body_read(&doc, a.into());
    let (doc, a) = insert(doc, fixture::stood(BodyRead::plain(read)));
    let (doc, b) = prism(doc, second, p.height);
    let (doc, b) = fixture::slid(doc, a, b, [0.0; 3]);
    let members = if p.swap {
        vec![b.into(), a.into()]
    } else {
        vec![a.into(), b.into()]
    };
    let (doc, both) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(members),
        },
    );
    let (doc, side) = if p.split {
        let plane = plane_on(&doc, both, [0.0, 1.4, 0.0], [0.0, 1.0, 0.0]);
        let (doc, split) = insert(
            doc,
            Node::Split {
                target: both.into(),
                tool: plane,
            },
        );
        (
            doc,
            BodyRead::plain(Operand::Output {
                node: split,
                port: 1,
            }),
        )
    } else {
        (doc, BodyRead::plain(Operand::from(both)))
    };
    let (s, c) = p.turn.sin_cos();
    let (c, s) = (c * p.long, s * p.long);
    let tool = vec![(1.5 - c, 1.0 - s), (1.5 + c, 1.0 + s), (1.5 - s, 1.0 + c)];
    let (doc, tool) = prism(doc, tool, p.height);
    let (doc, tool) = fixture::slid(doc, a, tool, [0.0, 0.0, 0.5 * p.height]);
    let verb = match p.op {
        0 => Node::Subtract {
            from: side,
            tool: Bodies::spelled(vec![tool.into()]),
        },
        1 => Node::Intersect {
            members: Bodies::spelled(vec![side, tool.into()]),
        },
        _ => Node::Union {
            members: Bodies::spelled(vec![side, tool.into()]),
        },
    };
    let (doc, out) = insert(doc, verb);
    let ev = run(&doc);
    if let Some(why) = failure(&ev, out) {
        return Err(format!("{why:?}").chars().take(160).collect());
    }
    let mut senses: Vec<Vec<Sense>> = table(&ev, out)
        .iter()
        .filter_map(|(name, _)| match name.path.as_slice() {
            [RoleSeg::EdgeCrossing(run)] => Some(run.iter().map(|l| l.sense.clone()).collect()),
            [RoleSeg::Crossing { sense, .. }] => Some(vec![sense.clone()]),
            _ => None,
        })
        .collect();
    senses.sort();
    Ok(senses)
}

/// Every pose against its flush one.
#[test]
fn probe_heights() {
    let zero = Tol::witness().eps();
    let mut tally = std::collections::BTreeMap::<String, [usize; 5]>::new();
    let (mut shown, mut lost) = (0, 0);
    for height in heights() {
        for long in [1.0, 30.0] {
            for turn in [255.0_f64, 285.0, 340.0] {
                for swap in [false, true] {
                    for split in [true, false] {
                        for op in 0..3 {
                            let at = |lean: f64| {
                                senses(Pose {
                                    height,
                                    long,
                                    turn: turn.to_radians(),
                                    lean,
                                    split,
                                    swap,
                                    op,
                                })
                            };
                            let flush = at(0.0);
                            for d in [0.3, 0.9, -0.9] {
                                let got = at(d * zero);
                                let row = tally
                                    .entry(format!("h {height:>4} long {long:>3} lean {d:>4}"))
                                    .or_default();
                                match (&flush, &got) {
                                    (Ok(f), Ok(g)) if f == g => row[0] += 1,
                                    (Ok(f), Ok(g)) => {
                                        row[1] += 1;
                                        if shown < 10 {
                                            shown += 1;
                                            println!(
                                                "OTHER h {height} long {long} turn {turn} swap {swap} split {split} op {op} lean {d}\n  {f:?}\n  {g:?}"
                                            );
                                        }
                                    }
                                    (Ok(_), Err(w)) => {
                                        row[2] += 1;
                                        if lost < 3 {
                                            lost += 1;
                                            println!(
                                                "LOST h {height} long {long} turn {turn} swap {swap} split {split} op {op} lean {d} {w}"
                                            );
                                        }
                                    }
                                    (Err(_), Ok(_)) => row[3] += 1,
                                    (Err(_), Err(_)) => row[4] += 1,
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    println!("[same, OTHER, refused where flush builds, builds where flush refuses, both refuse]");
    for (k, v) in tally {
        println!("  {k}: {v:?}");
    }
}

fn heights() -> Vec<f64> {
    std::env::var("REVIEW_HEIGHTS").map_or(vec![0.5, 8.0, 20.0, 60.0], |v| {
        v.split(',').map(|h| h.parse().unwrap()).collect()
    })
}

/// A shim, a wedge one long and `wide` wide, against a long prism whose edge
/// crosses the shim's thin edge at its middle. One line a pose.
#[test]
fn probe_shims() {
    let zero = Tol::witness().eps();
    for wide in [1.0, 0.1, 0.02] {
        for thick in [100.0, 1000.0, 1e4, 1e6] {
            for turn in [240.0_f64, 60.0, 100.0] {
                for op in 0..4 {
                    let said = shim(wide, thick * zero, turn, op);
                    println!("SHIM wide {wide} thick {thick} turn {turn} op {op}: {said:?}");
                }
            }
        }
    }
}

/// **A seam within the band of two tall blocks is named as a flush one.** The
/// document of `emit_crossing_sense_at_a_tie`, its blocks 20 and 60 tall: the
/// edge crosses the seam's own edge at its middle, a straight corner of each
/// side, whose divider is read as far out as the corner's edges run, 10 or
/// more, over a side half as wide as one.
#[test]
fn a_long_edge_over_a_tall_seam_within_the_band_is_named_as_over_a_flush_one() {
    let zero = Tol::witness().eps();
    let mut bad = Vec::new();
    for height in [0.5, 20.0, 60.0] {
        for op in [0, 1] {
            let at = |lean| {
                senses(Pose {
                    height,
                    long: 30.0,
                    turn: 0.966_f64.atan2(0.26) + std::f64::consts::PI,
                    lean,
                    split: true,
                    swap: false,
                    op,
                })
            };
            let flush = at(0.0);
            for share in [0.3, 0.9] {
                let got = at(share * zero);
                println!(
                    "TALL {height} op {op} lean {share}: {}",
                    if got == flush {
                        "same".into()
                    } else {
                        format!("{got:?}\n   flush {flush:?}")
                    }
                );
                if flush.is_ok() && got.is_ok() && got != flush {
                    bad.push((height, op, share));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

/// **A shim one long, 0.02 wide and 1000 ε thick at its back is cut, met,
/// united and taken from a prism through its thin edge.** All four build on
/// `main`.
#[test]
fn a_shim_with_a_short_thin_edge_builds() {
    let zero = Tol::witness().eps();
    for op in 0..4 {
        let said = shim(0.02, 1000.0 * zero, 240.0, op);
        assert!(said.is_ok(), "op {op}: {said:?}");
    }
}

fn shim(wide: f64, t: f64, turn: f64, op: u8) -> Result<usize, String> {
    let doc = ProfileDoc::empty_derived("review-shim", Tol::witness());
    let (doc, shim) = prism(
        doc,
        vec![(1.0, 1.0), (2.0, 1.0 - 0.5 * t), (2.0, 1.0 + 0.5 * t)],
        wide,
    );
    let read = fixture::body_read(&doc, shim.into());
    let (doc, shim) = insert(doc, fixture::stood(BodyRead::plain(read)));
    let (s, c) = turn.to_radians().sin_cos();
    let (doc, tool) = prism(
        doc,
        vec![(1.0 - c, 1.0 - s), (1.0 + c, 1.0 + s), (1.0 - s, 1.0 + c)],
        1.0,
    );
    let (doc, tool) = fixture::slid(doc, shim, tool, [0.0, 0.0, 0.5 * wide]);
    let of = |n: RecipeNodeId| BodyRead::plain(Operand::from(n));
    let verb = match op {
        0 => Node::Subtract {
            from: of(shim),
            tool: Bodies::spelled(vec![of(tool)]),
        },
        1 => Node::Intersect {
            members: Bodies::spelled(vec![of(shim), of(tool)]),
        },
        2 => Node::Union {
            members: Bodies::spelled(vec![of(shim), of(tool)]),
        },
        _ => Node::Subtract {
            from: of(tool),
            tool: Bodies::spelled(vec![of(shim)]),
        },
    };
    let (doc, out) = insert(doc, verb);
    let ev = run(&doc);
    match failure(&ev, out) {
        Some(why) => Err(format!("{why:?}").chars().take(400).collect()),
        None => Ok(table(&ev, out).iter().count()),
    }
}
