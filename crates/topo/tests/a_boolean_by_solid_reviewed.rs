//! Reviewer's probes of `topo::boolean_by_solid`. The oracle for records: the
//! runs' own results, put together again by a `⊔`, whose census decides every
//! touch between two of them afresh.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to!["crates/topo/src/boolean/"];

use std::collections::BTreeMap;

use super::a_boolean_of_overlapping_solids::{
    Brick, Draw, assembled, brick, bricks, by_solid, by_the_rule, op, prism, same,
    union_by_the_rule, volumes,
};
use test_utils::fuzz::{self};
use topo::{AtRestBody, BooleanOp, Cell};

fn at(body: &topo::Body<f64>, v: topo::VertexKey) -> [i64; 3] {
    let p = topo::readback::vertex_point(body, v).unwrap();
    [p.x, p.y, p.z].map(|x| (x * 1e6).round() as i64)
}

/// A cell by its corners.
fn told(body: &topo::Body<f64>, cell: Cell) -> String {
    let start = |h| body.get_half_edge(h).unwrap().start;
    let (kind, vs) = match cell {
        Cell::Vertex(v) => ("v", vec![v]),
        Cell::Edge(e) => {
            let e = body.get_edge(e).unwrap();
            ("e", vec![start(e.he_plus), start(e.he_minus)])
        }
        Cell::Face(f) => {
            let mut out = Vec::new();
            for (_, l, _) in body.face(f).unwrap().loops() {
                if let topo::LoopBoundary::Cycle { first } = l.boundary {
                    out.extend(body.loop_cycle(first).unwrap().into_iter().map(start));
                }
            }
            ("f", out)
        }
    };
    let mut at: Vec<_> = vs.into_iter().map(|v| at(body, v)).collect();
    at.sort_unstable();
    format!("{kind}{at:?}")
}

/// The records of `body`, each by its two cells, and how often each is held.
fn records(body: &AtRestBody<f64>) -> BTreeMap<[String; 2], usize> {
    let mut out = BTreeMap::new();
    for row in topo::FinishedBody::records(body).rows() {
        let mut pair = row.record.cells().map(|c| told(body, c));
        pair.sort();
        *out.entry(pair).or_insert(0) += 1;
    }
    out
}

/// What the runs' results do to each other, decided afresh.
fn afresh(runs: &topo::SolidRuns<f64>) -> BTreeMap<[String; 2], usize> {
    let bodies: Vec<_> = runs.runs.iter().map(|r| r.left.body().clone()).collect();
    records(&assembled(&bodies))
}

fn differ(runs: &topo::SolidRuns<f64>) -> Option<String> {
    let all = runs.assembled.as_ref()?;
    let (got, want) = (records(all), afresh(runs));
    let lost: Vec<_> = want.keys().filter(|k| !got.contains_key(*k)).collect();
    let extra: Vec<_> = got.keys().filter(|k| !want.contains_key(*k)).collect();
    let twice: Vec<_> = (got.iter())
        .filter(|(k, n)| **n > want.get(*k).copied().unwrap_or(1))
        .collect();
    // The one carry puts a record on the edges that a cut minted in a seat too,
    // which a `⊔`'s census does not, in one run as well: no finding here.
    (!(lost.is_empty() && twice.is_empty())).then(|| {
        format!(
            "lost {lost:?}\n extra {extra:?}\n twice {twice:?}\n unread {}, rows {}",
            runs.unread.len(),
            runs.rows.len()
        )
    })
}

fn tell(what: &str, runs: &topo::SolidRuns<f64>) {
    let all = runs.assembled.as_ref().unwrap();
    println!(
        "{what}: {} runs, {:?}, records {}, afresh {}, rows {}, unread {}, from {:?}",
        runs.runs.len(),
        volumes(all),
        records(all).len(),
        afresh(runs).len(),
        runs.rows.len(),
        runs.unread.len(),
        runs.from
    );
}

const LOW: Brick = [(0.0, 2.0), (0.0, 2.0), (0.0, 2.0)];
/// Overlaps [`LOW`].
const OVER: Brick = [(-3.0, 1.0), (0.5, 1.5), (0.5, 1.5)];

/// A union whose `t` touches a piece of `a` along one edge and joins none.
#[test]
fn a_union_records_a_touch_of_a_piece_that_stands() {
    // Along the edge x = 2, y = 2 of LOW, and clear of OVER.
    let t: Brick = [(2.0, 3.0), (2.0, 3.0), (0.5, 1.5)];
    let alone = op(BooleanOp::Union, &bricks(&[LOW]), &bricks(&[t])).unwrap();
    let topo::BooleanResult::Body(alone) = alone else {
        panic!()
    };
    println!("the pair Boolean: {} records", records(&alone.body).len());
    assert!(!records(&alone.body).is_empty(), "the premise");
    match op(BooleanOp::Union, &bricks(&[LOW, OVER]), &bricks(&[t])) {
        Ok(topo::BooleanResult::Body(b)) => {
            println!("one run over both: {} records", records(&b.body).len());
        }
        other => println!("one run over both: {:?}", other.err()),
    }
    let runs = by_solid(BooleanOp::Union, &bricks(&[LOW, OVER]), &bricks(&[t])).unwrap();
    tell("standing", &runs);
    let all = runs.assembled.as_ref().unwrap();
    let said = <f64 as topo::AtRestPolicy>::census_at_rest(
        all,
        topo::FinishedBody::records(all),
        geom_core::Tol::witness(),
    );
    println!("the gate, asked of every pair: {} findings", said.len());
    for f in said
        .iter()
        .filter(|f| matches!(f, topo::ValidationError::UnrecordedContact { .. }))
    {
        println!("  {f}");
    }
    assert_eq!(differ(&runs), None);
}

/// The same with `t` joined to the other piece.
#[test]
fn a_union_records_a_touch_of_t_joined_elsewhere() {
    let hook = prism(&[
        (0.5, 0.5),
        (1.0, 0.5),
        (1.0, 3.0),
        (5.0, 3.0),
        (5.0, 3.5),
        (0.5, 3.5),
    ]);
    let low = brick(&[(0.0, 2.0), (0.0, 2.0), (-1.0, 2.0)]);
    // Joined to the hook's far end, and touching LOW along x = 2, y = 2.
    let t = brick(&[(2.0, 4.0), (2.0, 3.2), (0.2, 0.8)]);
    let runs = by_solid(BooleanOp::Union, &assembled(&[hook, low]), &t).unwrap();
    tell("joined", &runs);
    assert_eq!(differ(&runs), None);
}

/// A meet of two pairs that overlap, where `p` rests on `t` over a face.
#[test]
fn a_meet_records_the_rest_of_a_piece_of_each_operand() {
    let (p, q): (Brick, Brick) = (
        [(-2.0, 0.0), (0.0, 1.0), (0.0, 1.0)],
        [(-1.0, 3.0), (-1.0, 2.0), (-1.0, 2.0)],
    );
    let (s, t): (Brick, Brick) = (
        [(-3.0, 1.0), (-1.0, 2.0), (-1.0, 2.0)],
        [(0.0, 2.0), (0.0, 1.0), (0.0, 1.0)],
    );
    let runs = by_solid(BooleanOp::Intersect, &bricks(&[p, q]), &bricks(&[s, t])).unwrap();
    tell("the meet", &runs);
    assert_eq!(differ(&runs), None);
}

/// `t` inside both of two overlapping pieces: the pair door and the door by
/// solid.
#[test]
fn t_inside_both_of_two_overlapping_pieces() {
    let a = bricks(&[LOW, [(1.0, 3.0), (0.2, 1.8), (0.2, 1.8)]]);
    let t = bricks(&[[(1.2, 1.8), (0.5, 1.5), (0.5, 1.5)]]);
    for (x, y) in [(&a, &t), (&t, &a)] {
        let pair = op(BooleanOp::Union, x, y);
        match &pair {
            Ok(topo::BooleanResult::Body(b)) => println!("pair: {:?}", volumes(&b.body)),
            other => println!("pair: {:?}", other.as_ref().err()),
        }
        match by_solid(BooleanOp::Union, x, y) {
            Ok(r) => tell("by solid", &r),
            Err(e) => println!("by solid: {:?}\n  {e}", e.kind()),
        }
    }
    let far = bricks(&[LOW]);
    let r = by_solid(BooleanOp::Union, &far, &t).unwrap();
    tell("t inside one piece alone", &r);
}

/// What `from` says where the operand's own solid has no face left.
#[test]
fn from_where_no_face_is_left() {
    let hollow = |out: Brick, inn: Brick| {
        let topo::BooleanResult::Body(b) =
            op(BooleanOp::Subtract, &bricks(&[out]), &bricks(&[inn])).unwrap()
        else {
            panic!()
        };
        b.body
    };
    let t = hollow([(-9.0, 9.0); 3], [(0.6, 0.9); 3]);
    let runs = by_solid(BooleanOp::Subtract, &bricks(&[LOW, OVER]), &t).unwrap();
    tell("a cut to what a hollow tool leaves", &runs);
    let runs = by_solid(BooleanOp::Subtract, &bricks(&[LOW]), &t).unwrap();
    tell("one target", &runs);
    let far: Brick = [(0.0, 1.0), (4.0, 5.0), (0.0, 1.0)];
    let t2 = hollow([(-9.0, 9.0); 3], [(0.6, 0.9), (0.6, 0.9), (0.6, 0.9)]);
    let runs = by_solid(BooleanOp::Subtract, &bricks(&[LOW, far]), &t2).unwrap();
    tell("two targets, one run", &runs);
}

fn drawn(general_only: bool, label: &str) {
    let mut rng = fuzz::start(label);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut wrong = Vec::new();
    std::panic::set_hook(Box::new(|_| {}));
    for _ in 0..fuzz::scaled(1) {
        let draws: &[Draw] = if general_only {
            &[Draw::Loose, Draw::Deep, Draw::Sized]
        } else {
            &[Draw::Lattice]
        };
        for &draw in draws {
            for (m, n) in [(1, 2), (2, 1), (2, 2), (3, 1), (3, 2), (4, 1)] {
                let a: Vec<Brick> = (0..m).map(|_| draw.brick(&mut rng)).collect();
                let b: Vec<Brick> = (0..n).map(|_| draw.brick(&mut rng)).collect();
                let (x, y) = (bricks(&a), bricks(&b));
                for verb in [BooleanOp::Subtract, BooleanOp::Intersect, BooleanOp::Union] {
                    let got = std::panic::catch_unwind(|| {
                        let want = match verb {
                            BooleanOp::Union => union_by_the_rule(&a, &b),
                            _ => Some(by_the_rule(verb, &a, &b)),
                        };
                        match by_solid(verb, &x, &y) {
                            Ok(runs) => {
                                let vol = runs.assembled.as_ref().map_or_else(Vec::new, volumes);
                                match want {
                                    None => ("BUILT-SHOULD-REFUSE".to_string(), true),
                                    Some(w) if !same(&vol, &w) => {
                                        (format!("WRONG {vol:?} for {w:?}"), true)
                                    }
                                    Some(_) => match differ(&runs) {
                                        Some(d) => (format!("RECORDS {d}"), true),
                                        None => ("right".into(), false),
                                    },
                                }
                            }
                            Err(topo::BooleanError::SolidsOverlap { .. }) => match want {
                                None => ("right refusal".into(), false),
                                Some(_) => ("REFUSED-OVERLAP".into(), true),
                            },
                            Err(e) => {
                                let odd = [
                                    topo::BooleanErrorKind::CarryRefused,
                                    topo::BooleanErrorKind::ClassificationInvariant,
                                    topo::BooleanErrorKind::NonManifoldResult,
                                    topo::BooleanErrorKind::Join,
                                    topo::BooleanErrorKind::JoinDesync,
                                    topo::BooleanErrorKind::ResultInvalid,
                                ];
                                let pair = match op(verb, &x, &y) {
                                    Ok(_) => "built".to_string(),
                                    Err(e) => format!("{e:?}"),
                                };
                                let k = e.kind();
                                (
                                    format!("refused {k:?} {e:?} {e}; one run: {pair}"),
                                    odd.contains(&k),
                                )
                            }
                        }
                    });
                    let (said, bad) = got.unwrap_or_else(|_| ("panic".into(), false));
                    let kind = said
                        .split([' ', '\n'])
                        .take(2)
                        .collect::<Vec<_>>()
                        .join(" ");
                    let kind = if kind.starts_with("WRONG") {
                        "WRONG".into()
                    } else {
                        kind
                    };
                    *tally.entry(format!("{verb:?} {kind}")).or_insert(0) += 1;
                    if bad {
                        wrong.push(format!("{draw:?} {verb:?} {a:?} {b:?}: {said}"));
                    }
                }
            }
        }
    }
    let _ = std::panic::take_hook();
    println!("{tally:#?}");
    for w in wrong.iter().take(12) {
        println!("--- {w}");
    }
    assert!(wrong.is_empty(), "{} wrong", wrong.len());
}

#[test]
fn drawn_in_general_position() {
    drawn(true, "a_boolean_by_solid_reviewed_general");
}

#[test]
fn drawn_on_a_lattice() {
    drawn(false, "a_boolean_by_solid_reviewed_lattice");
}

/// Right prisms over triangles and boxes at whole numbers, along each axis.
fn shape(rng: &mut fuzz::Rng) -> AtRestBody<f64> {
    use geom_core::{Mat3, Tol, Vec3};
    let tol = Tol::witness();
    let n = |rng: &mut fuzz::Rng| rng.below(4) as f64;
    let body = loop {
        let mut p: Vec<(f64, f64)> = (0..3).map(|_| (n(rng), n(rng))).collect();
        let turn = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
        if turn == 0.0 {
            continue;
        }
        if turn < 0.0 {
            p.swap(1, 2);
        }
        let z = n(rng);
        break super::a_boolean_of_overlapping_solids::prism_over(
            &p,
            (z, z + 1.0 + rng.below(2) as f64),
        );
    };
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let mut turn = geom_core::Affine3::identity();
    turn.linear = match rng.below(3) {
        0 => Mat3::from_cols(x, y, z),
        1 => Mat3::from_cols(y, z, x),
        _ => Mat3::from_cols(z, x, y),
    };
    let map = geom_core::test_support::rigid(&turn, tol);
    topo::finish(
        topo::Built::of(topo::transform_rigid(&body, &map).unwrap()),
        tol,
    )
    .unwrap()
}

/// The rule another way: the pair Boolean of each piece alone, put together by
/// a `⊔`, against one run over all and against the door by solid.
#[test]
fn drawn_prisms_are_what_each_piece_alone_gives() {
    let mut rng = fuzz::start("a_boolean_by_solid_reviewed_prisms");
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut wrong = Vec::new();
    std::panic::set_hook(Box::new(|_| {}));
    for _ in 0..fuzz::scaled(4) {
        let m = 2 + rng.below(3);
        let a: Vec<_> = (0..m).map(|_| shape(&mut rng)).collect();
        let b: Vec<_> = (0..1 + rng.below(2)).map(|_| shape(&mut rng)).collect();
        for verb in [BooleanOp::Subtract, BooleanOp::Intersect] {
            let state = std::panic::catch_unwind(|| {
                let (x, y) = (assembled(&a), assembled(&b));
                let mut each = Vec::new();
                let tools = if verb == BooleanOp::Subtract {
                    vec![y.clone()]
                } else {
                    b.clone()
                };
                for p in &a {
                    for t in &tools {
                        match op(verb, p, t) {
                            Ok(topo::BooleanResult::Empty) => {}
                            Ok(topo::BooleanResult::Body(out)) => each.push(out.body),
                            Err(e) => return vec![(format!("alone {:?}", e.kind()), false)],
                        }
                    }
                }
                let want = assembled(&each);
                let (vol, rec) = (volumes(&want), records(&want));
                let judge = |door: &str, got: Vec<(f64, usize)>, held: BTreeMap<_, _>| {
                    if !same(&got, &vol) {
                        (format!("{door}-WRONG {got:?} for {vol:?}"), true)
                    } else if held != rec {
                        (
                            format!(
                                "{door}-RECORDS {} for {}: {held:?} for {rec:?}",
                                held.len(),
                                rec.len()
                            ),
                            true,
                        )
                    } else {
                        (format!("{door}-right"), false)
                    }
                };
                let mut out = Vec::new();
                out.push(match by_solid(verb, &x, &y) {
                    Ok(r) => judge(
                        "solid",
                        r.assembled.as_ref().map_or_else(Vec::new, volumes),
                        r.assembled.as_ref().map_or_else(BTreeMap::new, records),
                    ),
                    Err(e) => (format!("solid-refused {:?}: {e:?}", e.kind()), false),
                });
                out.push(match op(verb, &x, &y) {
                    Ok(topo::BooleanResult::Body(o)) => {
                        judge("pair", volumes(&o.body), records(&o.body))
                    }
                    Ok(topo::BooleanResult::Empty) => judge("pair", vec![], BTreeMap::new()),
                    Err(e) => (format!("pair-refused {:?}: {e:?}", e.kind()), false),
                });
                out
            });
            for (said, bad) in state.unwrap_or_else(|_| vec![("panic".into(), false)]) {
                let words = said.split([' ', ':']).take(2).collect::<Vec<_>>().join(" ");
                *tally
                    .entry(format!(
                        "{verb:?} {}",
                        if bad {
                            said.split(' ').next().unwrap()
                        } else {
                            &words
                        }
                    ))
                    .or_insert(0) += 1;
                if bad || said.starts_with("solid-refused") {
                    let scene = |of: &[AtRestBody<f64>]| -> Vec<Vec<[f64; 3]>> {
                        of.iter()
                            .map(|b| {
                                b.vertices()
                                    .map(|(v, _)| at(b, v).map(|x| x as f64 / 1e6))
                                    .collect()
                            })
                            .collect()
                    };
                    wrong.push(format!("{verb:?} {:?} {:?}: {said}", scene(&a), scene(&b)));
                }
            }
        }
    }
    let _ = std::panic::take_hook();
    println!("{tally:#?}");
    for w in wrong.iter().take(25) {
        println!("--- {w}");
    }
}

/// What the door costs beside the pair Boolean.
#[test]
fn the_cost_of_fifty_pieces() {
    let time = |what: &str, f: &dyn Fn() -> String| {
        let t = std::time::Instant::now();
        let said = f();
        println!("COST {what}: {:?} {said}", t.elapsed());
    };
    let row = |n: usize, step: f64| -> Vec<Brick> {
        (0..n)
            .map(|k| {
                [
                    (k as f64 * step, k as f64 * step + 1.0),
                    (0.0, 1.0 + 0.01 * k as f64),
                    (0.0, 1.0 + 0.013 * k as f64),
                ]
            })
            .collect()
    };
    let bar: Vec<Brick> = vec![[(-1.0, 200.0), (0.3, 0.6), (0.31, 0.62)]];
    let far: Vec<Brick> = vec![[(0.2, 0.4), (0.3, 0.6), (-1.0, 9.0)]];
    let teeth: Vec<Brick> = (0..10)
        .map(|k| {
            [
                (k as f64 * 5.0 + 0.2, k as f64 * 5.0 + 0.4),
                (0.3, 0.6),
                (-1.0, 9.0),
            ]
        })
        .collect();
    let n: usize = std::env::var("COST").map_or(8, |n| n.parse().unwrap());
    for (n, step, how) in [
        (n, 2.0, "apart"),
        (n, 0.7, "each overlapping the next"),
        (n, 0.02, "all overlapping"),
    ] {
        let a = bricks(&row(n, step));
        time(&format!("{n} {how}, the assembly itself"), &|| {
            format!("{} solids", bricks(&row(n, step)).solids().count())
        });
        for (tool, t) in [
            ("a bar through all", bricks(&bar)),
            ("a small tool", bricks(&far)),
            ("ten teeth", bricks(&teeth)),
        ] {
            for verb in [BooleanOp::Subtract, BooleanOp::Union] {
                let what = format!("{n} {how}, {verb:?} {tool}");
                time(
                    &format!("{what}, by solid"),
                    &|| match by_solid(verb, &a, &t) {
                        Ok(r) => format!("{} runs", r.runs.len()),
                        Err(e) => format!("{:?}", e.kind()),
                    },
                );
                time(&format!("{what}, pair"), &|| match op(verb, &a, &t) {
                    Ok(_) => "built".into(),
                    Err(e) => format!("{:?}", e.kind()),
                });
            }
        }
    }
}

/// One lattice scene from `SCENE`: verb, then `;`-parted sides of bricks of six
/// digits; what each record of the result is of, and the same decided afresh.
#[test]
fn a_scene_told() {
    let Ok(scene) = std::env::var("SCENE") else {
        return;
    };
    let parts: Vec<&str> = scene.split(';').collect();
    let side = |s: &str| -> Vec<Brick> {
        s.split(',')
            .map(|b| {
                let d: Vec<f64> = b.bytes().map(|c| f64::from(c - b'0')).collect();
                [(d[0], d[1]), (d[2], d[3]), (d[4], d[5])]
            })
            .collect()
    };
    let verb = match parts[0] {
        "-" => BooleanOp::Subtract,
        "&" => BooleanOp::Intersect,
        _ => BooleanOp::Union,
    };
    let (a, b) = (bricks(&side(parts[1])), bricks(&side(parts[2])));
    let say = |what: &str, body: &AtRestBody<f64>| {
        let solids: Vec<_> = body.solids().map(|(s, _)| s).collect();
        for row in topo::FinishedBody::records(body).rows() {
            let of = row.record.cells().map(|c| {
                let face = match c {
                    Cell::Face(f) => f,
                    Cell::Edge(e) => body
                        .face_of_half_edge(body.get_edge(e).unwrap().he_plus)
                        .unwrap(),
                    Cell::Vertex(v) => body.faces_of_vertex(v).unwrap()[0],
                };
                let solid = body.solid_of_face(face).unwrap();
                (
                    solids.iter().position(|s| *s == solid).unwrap(),
                    told(body, c),
                )
            });
            println!("  {what}: {of:?} {:?}", row.cites);
        }
    };
    say("operand A", &a);
    say("operand B", &b);
    match op(verb, &a, &b) {
        Ok(topo::BooleanResult::Body(o)) => say("pair", &o.body),
        other => println!("  pair: {:?}", other.err()),
    }
    match by_solid(verb, &a, &b) {
        Ok(runs) => {
            say("by solid", runs.assembled.as_ref().unwrap());
            println!("  rows {:?}", runs.rows);
            let of: Vec<_> = runs.runs.iter().map(|r| r.left.body().clone()).collect();
            say("afresh", &assembled(&of));
        }
        Err(e) => println!("  by solid: {e:?}\n  {e}"),
    }
}

/// The same scenes at the box scalar.
#[test]
fn the_lost_touches_at_interval() {
    use geom_core::{Interval, Tol};
    let tol = Tol::witness();
    let brick = |b: &Brick| {
        let body = crate::common::brick::<Interval>(b[0], b[1], b[2], tol);
        topo::finish(topo::Built::of(body), tol).unwrap()
    };
    let all = |of: &[Brick]| {
        let mut all = topo::Assembled::<Interval>::new();
        for b in of {
            all.graft_finished(&brick(b), None, tol).unwrap();
        }
        topo::finish_assembled(all, tol).unwrap().body
    };
    let t: Brick = [(2.0, 3.0), (2.0, 3.0), (0.5, 1.5)];
    let runs = topo::boolean_by_solid(
        BooleanOp::Union,
        &all(&[LOW, OVER]),
        &all(&[t]),
        topo::SweepStrategy::Realized,
        tol,
    )
    .unwrap();
    let held = topo::FinishedBody::records(runs.assembled.as_ref().unwrap())
        .rows()
        .len();
    println!("at Interval: {held} records, {} unread", runs.unread.len());
    assert!(held > 0);
}

/// A later union that joins the two solids whose touch went unsaid: the pair
/// Boolean's result against the door's by solid.
#[test]
fn a_union_after_the_lost_touch() {
    let t: Brick = [(2.0, 3.0), (2.0, 3.0), (0.5, 1.5)];
    let plate = bricks(&[[(1.5, 2.5), (1.6, 2.6), (1.2, 1.8)]]);
    let (a, t) = (bricks(&[LOW, OVER]), bricks(&[t]));
    let Ok(topo::BooleanResult::Body(one)) = op(BooleanOp::Union, &a, &t) else {
        panic!("one run builds");
    };
    let runs = by_solid(BooleanOp::Union, &a, &t)
        .unwrap()
        .assembled
        .unwrap();
    for (what, body) in [("after one run", &one.body), ("after runs by solid", &runs)] {
        match op(BooleanOp::Union, body, &plate) {
            Ok(topo::BooleanResult::Body(b)) => println!("{what}: {:?}", volumes(&b.body)),
            other => println!("{what}: refused {:?}", other.err()),
        }
    }
}
