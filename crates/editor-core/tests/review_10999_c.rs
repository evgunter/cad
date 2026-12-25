//! Reviewer probes of PR 10999 after its fix pass: chains of splits,
//! placements, mirrors, shells and nested assemblies of three and more
//! pieces, held to the answer read off the pieces' own shapes.
//!
//! `R10999_CASES` and `R10999_SEED` size the random rows.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_door_reads_what_it_made::{
    Box3, P, Rng, assemble, assembled, env, held, port, prism, refusal, said, shell, split, stand,
};
use crate::fixture::{self, insert};
use editor_core::{BodyRead, Evaluation, Node, Operand, ProfileDoc, RecipeNodeId};
use geom_core::Tol;
use std::collections::{BTreeMap, BTreeSet};
use topo::{Backing, Body, Cell, SolidKey};

/// Each solid as closed cells of the doubled 1/8 lattice, from its shells'
/// boxes: the largest less the open insides of the others.
fn points(body: &Body<f64>, s: SolidKey) -> (Box3, BTreeSet<[i32; 3]>) {
    let mut boxes: Vec<Box3> = Vec::new();
    for shell in body.shells_of_solid(s).unwrap() {
        let faces: BTreeSet<_> = body
            .faces()
            .filter(|(_, f)| f.shell == *shell)
            .map(|(k, _)| k)
            .collect();
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for (v, p) in body.vertex_points() {
            let of = body.faces_of_vertex(v).unwrap();
            if of.iter().any(|f| faces.contains(f)) {
                for (i, x) in [p.x, p.y, p.z].into_iter().enumerate() {
                    lo[i] = lo[i].min(x);
                    hi[i] = hi[i].max(x);
                }
            }
        }
        boxes.push((lo, hi));
    }
    let vol = |b: &Box3| (0..3).map(|i| b.1[i] - b.0[i]).product::<f64>();
    boxes.sort_by(|a, b| vol(b).total_cmp(&vol(a)));
    #[allow(clippy::cast_possible_truncation)]
    let at = |x: f64| {
        let k = x * 16.0;
        assert!((k - k.round()).abs() < 1e-6, "off the lattice: {x}");
        k.round() as i32
    };
    let inside = |b: &Box3, p: [i32; 3]| (0..3).all(|i| at(b.0[i]) < p[i] && p[i] < at(b.1[i]));
    let o = boxes[0];
    let mut out = BTreeSet::new();
    for x in at(o.0[0])..=at(o.1[0]) {
        for y in at(o.0[1])..=at(o.1[1]) {
            for z in at(o.0[2])..=at(o.1[2]) {
                if !boxes[1..].iter().any(|b| inside(b, [x, y, z])) {
                    out.insert([x, y, z]);
                }
            }
        }
    }
    (o, out)
}

/// The dimension of what two closed solids share; `Some(3)` an overlap.
fn meet(a: &BTreeSet<[i32; 3]>, b: &BTreeSet<[i32; 3]>) -> Option<usize> {
    a.intersection(b)
        .map(|p| p.iter().filter(|x| *x % 2 != 0).count())
        .max()
}

struct Read {
    solids: Vec<(SolidKey, Box3)>,
    pairs: BTreeMap<(SolidKey, SolidKey), Option<usize>>,
}

fn read(ev: &Evaluation<f64>, id: RecipeNodeId, side: u8) -> Option<Read> {
    let v = ev.value(id)?;
    let framed = v.payload.output_body(u32::from(side)).ok()?;
    let body = framed.body();
    let all: Vec<_> = body.solids().map(|(s, _)| (s, points(body, s))).collect();
    let mut pairs = BTreeMap::new();
    for (i, (s, (_, a))) in all.iter().enumerate() {
        for (t, (_, b)) in &all[i + 1..] {
            pairs.insert((*s.min(t), *s.max(t)), meet(a, b));
        }
    }
    let solids = all.iter().map(|(s, (b, _))| (*s, *b)).collect();
    Some(Read { solids, pairs })
}

/// What is wrong with `id`'s `side` as a body, read off its own shapes.
fn wrong_with(ev: &Evaluation<f64>, id: RecipeNodeId, side: u8) -> Vec<String> {
    let mut out = Vec::new();
    let Some(here) = read(ev, id, side) else {
        return out;
    };
    let framed = ev
        .value(id)
        .unwrap()
        .payload
        .output_body(u32::from(side))
        .unwrap();
    let body = framed.body();
    let mut dims: BTreeMap<_, usize> = BTreeMap::new();
    for row in framed.holding().records().rows() {
        let [a, b] = row.record.cells();
        let of = |c| topo::census_cell_solid(body, c).unwrap();
        let (x, y) = (of(a), of(b));
        let dim = |c: Cell| match c {
            Cell::Vertex(_) => 0,
            Cell::Edge(_) => 1,
            Cell::Face(_) => 2,
        };
        let d = dim(a).min(dim(b));
        let at = dims.entry((x.min(y), x.max(y))).or_default();
        *at = (*at).max(d);
        let decided = |b: Backing| matches!(b, Backing::Decided(_));
        if row.cites.iter().filter(|&b| decided(b)).count() > 1 {
            out.push(format!("recorded twice {row:?}"));
        }
    }
    for (pair, meets) in &here.pairs {
        let got = dims.get(pair).copied();
        let ok = match meets {
            None => got.is_none(),
            Some(3) => true,
            Some(d) => got == Some(*d) || (got.is_some() && *d == 1),
        };
        if !ok {
            out.push(format!("pair meets {meets:?}, records say {got:?}"));
        }
    }
    let found =
        topo::validate_pseudomanifold(body, framed.holding().records(), Tol::witness()).err();
    for e in found.unwrap_or_default() {
        let pair = topo::census_finding_solids(body, &e).map(|(a, b)| (a.min(b), a.max(b)));
        if pair.and_then(|p| here.pairs.get(&p).copied()) != Some(Some(3)) {
            out.push(format!("unrecorded {:.200}", format!("{e:?}")));
        }
    }
    out
}

fn overlaps(ev: &Evaluation<f64>, of: Operand) -> usize {
    let (id, side) = match of {
        Operand::Output { node, port } => (node, port),
        _ => unreachable!(),
    };
    read(ev, id, side).map_or(0, |r| r.pairs.values().filter(|d| **d == Some(3)).count())
}

fn rnd(rng: &mut Rng) -> Box3 {
    let mut span = || {
        #[allow(clippy::cast_precision_loss)]
        let a = rng.below(6) as f64 * 0.25;
        #[allow(clippy::cast_precision_loss)]
        let l = 0.75 + rng.below(5) as f64 * 0.25;
        (a, a + l)
    };
    let (x, y, z) = (span(), span(), span());
    ([x.0, y.0, z.0], [x.1, y.1, z.1])
}

/// The rows of `id`'s own that decided a touch between two solids whose
/// operand solids already touched and did not overlap: such a touch was
/// the operand's.
fn decided_again(ev: &Evaluation<f64>, id: RecipeNodeId, side: u8, from: Operand) -> Vec<String> {
    let mut out = Vec::new();
    let Operand::Output { node, port } = from else {
        unreachable!()
    };
    let (Some(here), Some(there)) = (read(ev, id, side), read(ev, node, port)) else {
        return out;
    };
    let value = ev.value(id).unwrap();
    let framed = value.payload.output_body(u32::from(side)).unwrap();
    let parent = |s: SolidKey| {
        let b = here.solids.iter().find(|x| x.0 == s).unwrap().1;
        let of: Vec<_> = there
            .solids
            .iter()
            .filter(|(_, o)| (0..3).all(|i| o.0[i] <= b.0[i] + 1e-9 && b.1[i] <= o.1[i] + 1e-9))
            .collect();
        (of.len() == 1).then(|| of[0].0)
    };
    for row in framed.holding().records().rows() {
        if !row.cites.iter().any(|b| matches!(b, Backing::Decided(_))) {
            continue;
        }
        let [a, b] = row
            .record
            .cells()
            .map(|c| topo::census_cell_solid(framed.body(), c).unwrap());
        if let (Some(a), Some(b)) = (parent(a), parent(b))
            && let Some(Some(d)) = there.pairs.get(&(a.min(b), a.max(b)))
            && *d < 3
        {
            out.push(format!("decided again, the operand's touch of {d}: {row:?}"));
        }
    }
    out
}

/// **Chains over three and more blocks.**
#[test]
fn chains_over_several_blocks_say_each_meeting_once() {
    let mut rng = Rng(env("R10999_SEED", 0xC0FF_EE11) | 1);
    let mut wrong = Vec::new();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for case in 0..env("R10999_CASES", 6) {
        let n = 2 + rng.below(3);
        let mut boxes: Vec<Box3> = (0..n).map(|_| rnd(&mut rng)).collect();
        boxes[0].0[2] = 0.0;
        let nested = rng.below(2) == 0 && n > 2;
        let mut log = format!("case {case} {boxes:?} nested {nested}");
        // ⊔ nodes, each with its arrivals.
        let mut joins: Vec<(RecipeNodeId, Vec<Operand>)> = Vec::new();
        let (mut doc, ids, first) = if nested {
            let (doc, ids) = crate::a_door_reads_what_it_made::stood("chain", &boxes);
            let (doc, inner) = assemble(doc, vec![ids[0].into(), ids[1].into()]);
            joins.push((inner, vec![ids[0].into(), ids[1].into()]));
            let mut of: Vec<Operand> = vec![inner.into()];
            of.extend(ids[2..].iter().map(|&i| Operand::from(i)));
            let (doc, asm) = assemble(doc, of.clone());
            joins.push((asm, of));
            (doc, ids, asm)
        } else {
            let (doc, ids, asm) = assembled("chain", &boxes);
            joins.push((asm, ids.iter().map(|&i| i.into()).collect()));
            (doc, ids, asm)
        };
        let as_port = |id| port(id, 0);
        let mut at: Operand = as_port(first);
        let mut steps: Vec<(RecipeNodeId, Option<Operand>)> = Vec::new();
        let mut hollow = false;
        for _ in 0..1 + rng.below(4) {
            let what = rng.below(8);
            match what {
                0..=3 if !hollow => {
                    let axis = usize::try_from(rng.below(3)).unwrap();
                    let mut o = [0.0; 3];
                    #[allow(clippy::cast_precision_loss)]
                    let c = 0.25 + rng.below(9) as f64 * 0.25;
                    o[axis] = c;
                    let mut nn = [0.0; 3];
                    nn[axis] = if rng.below(2) == 0 { 1.0 } else { -1.0 };
                    let side = u8::try_from(rng.below(2)).unwrap();
                    let (d, cut) = split(doc, at.clone(), ids[0], o, nn);
                    doc = d;
                    log += &format!(" split {axis}@{c} n{nn:?} side {side}");
                    steps.push((cut, Some(at.clone())));
                    at = port(cut, side);
                }
                4 => {
                    let by = [0.25, -0.5, 0.0];
                    let (d, id) = fixture::slid(doc, ids[0], at.clone(), by);
                    doc = d;
                    log += " slid";
                    steps.push((id, None));
                    at = as_port(id);
                }
                5 => {
                    let plane = fixture::plane_on_frame(&doc, ids[0], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
                    let body = BodyRead::plain(at.clone());
                    let (d, id) = insert(doc, Node::Mirror { body, plane });
                    doc = d;
                    log += " mirror";
                    steps.push((id, None));
                    at = as_port(id);
                }
                6 => {
                    let b = rnd(&mut rng);
                    let (d, id) = crate::blocks::block_on(
                        doc,
                        ids[0],
                        (b.0[0], b.1[0]),
                        (b.0[1], b.1[1]),
                        b.0[2],
                        b.1[2] - b.0[2],
                    );
                    let of = vec![at.clone(), id.into()];
                    let (d, asm) = assemble(d, of.clone());
                    doc = d;
                    log += &format!(" join {b:?}");
                    joins.push((asm, of));
                    steps.push((asm, None));
                    at = as_port(asm);
                }
                7 if !hollow => {
                    let Operand::Output { node, .. } = at else {
                        unreachable!()
                    };
                    if steps.last().is_some_and(|(_, s)| s.is_some()) {
                        let (d, id) = insert(
                            doc,
                            Node::Shell {
                                thickness: fixture::len(0.25),
                                open: Operand::select(at.clone(), Vec::new()),
                            },
                        );
                        doc = d;
                        steps.push((id, Some(at.clone())));
                        at = as_port(id);
                    } else {
                        let (d, id) = shell(doc, node, 0.25);
                        doc = d;
                        steps.push((id, Some(at.clone())));
                        at = as_port(id);
                    }
                    log += " shell";
                    hollow = true;
                }
                _ => {}
            }
        }
        let ev = crate::blocks::run(&doc);
        let refused = steps
            .iter()
            .map(|s| s.0)
            .chain(joins.iter().map(|j| j.0))
            .find_map(|id| refusal(&ev, id));
        if let Some(why) = refused {
            let short: String = why.chars().take(90).collect();
            *tally.entry(short).or_default() += 1;
            if !why.contains("ContactCarry") {
                println!("REFUSED {log}: {why}");
            }
            continue;
        }
        *tally.entry("built".into()).or_default() += 1;
        let mut faults = Vec::new();
        for (id, from) in &steps {
            for side in 0..2 {
                faults.extend(wrong_with(&ev, *id, side).into_iter().map(|f| format!("{id:?}/{side} {f}")));
                if let Some(from) = from {
                    faults.extend(decided_again(&ev, *id, side, from.clone()));
                }
            }
        }
        let Operand::Output { node, port: side } = at else {
            unreachable!()
        };
        let told = said(&doc, node, side);
        let want: usize = joins
            .iter()
            .map(|(id, of)| {
                overlaps(&ev, port(*id, 0))
                    - of.iter().map(|o| overlaps(&ev, match o {
                        Operand::Output { .. } => o.clone(),
                        _ => unreachable!(),
                    })).sum::<usize>()
            })
            .sum();
        if told.interference != want {
            faults.push(format!("{} interferences, {want} wanted", told.interference));
        }
        for u in told.unread {
            faults.push(format!("unread {u}"));
        }
        for f in faults {
            wrong.push(format!("{log}: {f}"));
        }
    }
    println!("TALLY {tally:#?}");
    assert!(wrong.is_empty(), "{} {wrong:#?}", wrong.len());
}

/// Wedges about the z axis, each a triangular prism with a corner on it,
/// cut by planes through the axis: which two share a sector, a wall or the
/// line alone is read off their angles.
#[test]
fn wedges_about_one_line_cut_through_it() {
    const RAYS: [(f64, f64); 12] = [
        (2.0, 0.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (0.0, 2.0),
        (-1.0, 1.0),
        (-2.0, 0.0),
        (-2.0, -1.0),
        (-1.0, -1.0),
        (0.0, -2.0),
        (1.0, -1.0),
        (2.0, -1.0),
    ];
    let mut rng = Rng(env("R10999_SEED", 0xBEEF_0101) | 1);
    let mut wrong = Vec::new();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for case in 0..env("R10999_CASES", 6) {
        let n = 2 + rng.below(3);
        let mut doc = ProfileDoc::empty_derived("wedges", Tol::witness());
        let mut ids: Vec<RecipeNodeId> = Vec::new();
        let mut log = format!("case {case}");
        for k in 0..n {
            let a = usize::try_from(rng.below(12)).unwrap();
            let b = (a + 1 + usize::try_from(rng.below(4)).unwrap()) % 12;
            #[allow(clippy::cast_precision_loss)]
            let r = 1.0 + rng.below(3) as f64 * 0.5;
            #[allow(clippy::cast_precision_loss)]
            let lift = if k == 0 { 0.0 } else { rng.below(3) as f64 * 0.25 };
            let mut ring = vec![
                (0.0, 0.0),
                (RAYS[a].0 * r, RAYS[a].1 * r),
                (RAYS[b].0 * r, RAYS[b].1 * r),
            ];
            ring.rotate_left(usize::try_from(rng.below(3)).unwrap());
            log += &format!(" [{:?}..{:?} r{r} z{lift}]", RAYS[a], RAYS[b]);
            let (d, p) = prism(doc, ring);
            let (d, p) = if k == 0 {
                stand(d, p)
            } else {
                fixture::slid(d, ids[0], p, [0.0, 0.0, lift])
            };
            doc = d;
            ids.push(p);
        }
        let (d, asm) = assemble(doc, ids.iter().map(|&i| i.into()).collect());
        doc = d;
        let ray = RAYS[usize::try_from(rng.below(12)).unwrap()];
        let (d, cut) = split(doc, asm.into(), ids[0], [0.0; 3], [-ray.1, ray.0, 0.0]);
        doc = d;
        log += &format!(" cut along {ray:?}");
        let mut nodes = vec![cut];
        if rng.below(2) == 0 {
            let (d, again) = split(doc, port(cut, 0), ids[0], [0.0, 0.0, 0.6], [0.0, 0.0, 1.0]);
            doc = d;
            nodes.push(again);
            log += " then across";
        }
        let ev = crate::blocks::run(&doc);
        if let Some(why) = nodes.iter().find_map(|&id| refusal(&ev, id)) {
            let short: String = why.chars().take(90).collect();
            *tally.entry(short).or_default() += 1;
            if !(why.contains("ContactCarry") && why.contains("Unread")) {
                println!("REFUSED {log}: {why}");
            }
            continue;
        }
        *tally.entry("built".into()).or_default() += 1;
        let overlapping = said(&doc, asm, 0).interference;
        for &id in &nodes {
            for side in 0..2u8 {
                let Ok(framed) = ev.value(id).unwrap().payload.output_body(u32::from(side)) else {
                    continue;
                };
                let body = framed.body();
                let sectors: Vec<(SolidKey, (f64, f64), (f64, f64))> = body
                    .solids()
                    .map(|(s, _)| {
                        let at: Vec<_> = body
                            .vertex_points()
                            .filter(|(v, _)| {
                                topo::census_cell_solid(body, Cell::Vertex(*v)) == Some(s)
                            })
                            .map(|(_, p)| p)
                            .collect();
                        let angles: Vec<f64> = at
                            .iter()
                            .filter(|p| p.x.hypot(p.y) > 1e-9)
                            .map(|p| p.y.atan2(p.x))
                            .collect();
                        let off = angles[0];
                        let rel = angles.iter().map(|a| {
                            let d = a - off;
                            let tau = std::f64::consts::TAU;
                            off + if d > std::f64::consts::PI {
                                d - tau
                            } else if d < -std::f64::consts::PI {
                                d + tau
                            } else {
                                d
                            }
                        });
                        let z = at.iter().map(|p| p.z);
                        (
                            s,
                            (
                                rel.clone().fold(f64::MAX, f64::min),
                                rel.fold(f64::MIN, f64::max),
                            ),
                            (z.clone().fold(f64::MAX, f64::min), z.fold(f64::MIN, f64::max)),
                        )
                    })
                    .collect();
                let mut kinds: BTreeMap<_, BTreeSet<String>> = BTreeMap::new();
                for row in framed.holding().records().rows() {
                    let [a, b] = row.record.cells();
                    let of = |c| topo::census_cell_solid(body, c).unwrap();
                    let (x, y) = (of(a), of(b));
                    kinds
                        .entry((x.min(y), x.max(y)))
                        .or_default()
                        .insert(format!("{a:?}{b:?}").chars().filter(|c| "VEF".contains(*c)).collect());
                }
                let mut over = BTreeSet::new();
                for (i, (s, (a0, a1), (z0, z1))) in sectors.iter().enumerate() {
                    for (t, (b0, b1), (w0, w1)) in &sectors[i + 1..] {
                        let pair = (*s.min(t), *s.max(t));
                        let apart = z1.min(*w1) - z0.max(*w0) < -1e-9;
                        let level = z1.min(*w1) - z0.max(*w0) < 1e-9;
                        let tau = std::f64::consts::TAU;
                        let shares = [-tau, 0.0, tau]
                            .iter()
                            .any(|d| (a1.min(b1 + d) - a0.max(b0 + d)) > 1e-6);
                        let wall = [-tau, 0.0, tau]
                            .iter()
                            .any(|d| (a1.min(b1 + d) - a0.max(b0 + d)).abs() < 1e-6);
                        let got = kinds.get(&pair).cloned().unwrap_or_default();
                        let mut fault = |why: &str| {
                            wrong.push(format!("{log}: {id:?}/{side} {why}: records {got:?}"));
                        };
                        if apart {
                            if !got.is_empty() {
                                fault("apart");
                            }
                        } else if shares && !level {
                            over.insert(pair);
                        } else if !level && wall {
                            if !got.contains("FF") {
                                fault("share a wall");
                            }
                        } else if !level && !got.contains("EE") {
                            fault("share the line");
                        } else if level && got.is_empty() {
                            fault("level");
                        }
                    }
                }
                let found = topo::validate_pseudomanifold(
                    body,
                    framed.holding().records(),
                    Tol::witness(),
                )
                .err();
                for e in found.unwrap_or_default() {
                    let pair =
                        topo::census_finding_solids(body, &e).map(|(a, b)| (a.min(b), a.max(b)));
                    if !pair.is_some_and(|p| over.contains(&p)) {
                        wrong.push(format!(
                            "{log}: {id:?}/{side} unrecorded {:.200}",
                            format!("{e:?}")
                        ));
                    }
                }
                let told = said(&doc, id, side);
                if told.interference != overlapping {
                    wrong.push(format!(
                        "{log}: {id:?}/{side} says {} overlaps, the ⊔ {overlapping}",
                        told.interference
                    ));
                }
                for u in told.unread {
                    wrong.push(format!("{log}: {id:?}/{side} unread {u}"));
                }
            }
        }
    }
    println!("TALLY {tally:#?}");
    assert!(wrong.is_empty(), "{} {wrong:#?}", wrong.len());
}

#[allow(dead_code)]
fn unused(_: P, ev: &Evaluation<f64>, id: RecipeNodeId) {
    let _ = held(ev, id, 0);
}
