//! Reviewer probes of PR 10999 after its fix pass: chains of splits,
//! placements, mirrors, shells and nested assemblies of three and more
//! pieces, held to the answer read off the pieces' own shapes.
//!
//! Expected red at 4851b311d: `a_rest_the_assembly_left_unread_is_not_said_
//! again_as_a_line`, `a_piece_cut_into_several_keeps_each_meeting_said_once`
//! (both by one finding), and `a_pin_on_a_plate_cut_and_hollowed_says_the_
//! rest_once`, a printer of the disclosed curved gap.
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
            out.push(format!(
                "decided again, the operand's touch of {d}: {row:?}"
            ));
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
        let mut joined = (doc.clone(), first);
        for _ in 0..1 + rng.below(5) {
            let what = rng.below(8);
            let (node, side) = match at {
                Operand::Output { node, port } => (node, port),
                _ => unreachable!(),
            };
            let so_far = crate::blocks::run(&doc);
            if refusal(&so_far, node).is_some() || read(&so_far, node, side).is_none() {
                break;
            }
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
                    let plane =
                        fixture::plane_on_frame(&doc, ids[0], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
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
                    joined = (doc.clone(), asm);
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
                faults.extend(
                    wrong_with(&ev, *id, side)
                        .into_iter()
                        .map(|f| format!("{id:?}/{side} {f}")),
                );
                if let Some(from) = from {
                    faults.extend(decided_again(&ev, *id, side, from.clone()));
                }
            }
        }
        let Operand::Output { node, port: side } = at else {
            unreachable!()
        };
        if read(&ev, node, side).is_none() {
            continue;
        }
        let told = said(&doc, node, side);
        // What the last `⊔` said, with nothing after it.
        let (joined, last) = &joined;
        let want = said(joined, *last, 0).interference;
        if told.interference != want {
            faults.push(format!(
                "{} interferences, {want} wanted",
                told.interference
            ));
        }
        for u in told.unread {
            faults.push(format!("unread {u}"));
        }
        for f in faults {
            println!("FAULT {log}: {f:.600}");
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
            let lift = if k == 0 {
                0.0
            } else {
                rng.below(3) as f64 * 0.25
            };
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
                            (
                                z.clone().fold(f64::MAX, f64::min),
                                z.fold(f64::MIN, f64::max),
                            ),
                        )
                    })
                    .collect();
                let mut kinds: BTreeMap<_, BTreeSet<String>> = BTreeMap::new();
                for row in framed.holding().records().rows() {
                    let [a, b] = row.record.cells();
                    let of = |c| topo::census_cell_solid(body, c).unwrap();
                    let (x, y) = (of(a), of(b));
                    kinds.entry((x.min(y), x.max(y))).or_default().insert(
                        [a, b]
                            .map(|c| match c {
                                Cell::Vertex(_) => 'V',
                                Cell::Edge(_) => 'E',
                                Cell::Face(_) => 'F',
                            })
                            .iter()
                            .collect(),
                    );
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
                        } else if !level && !["EE", "EF", "FE"].iter().any(|k| got.contains(*k)) {
                            fault("share the line");
                        } else if level && got.is_empty() {
                            fault("level");
                        }
                    }
                }
                let found =
                    topo::validate_pseudomanifold(body, framed.holding().records(), Tol::witness())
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

/// **A pinch the operand records is not decided again through a
/// document**: two blocks meeting along one line, cut along it.
#[test]
fn a_recorded_pinch_cut_along_itself_is_not_decided_again() {
    let boxes: [Box3; 2] = [([0.0; 3], [1.0; 3]), ([1.0, 1.0, 0.0], [2.0, 2.0, 1.0])];
    for n in [[1.0, -1.0, 0.0], [-1.0, 1.0, 0.0]] {
        let (doc, ids, asm) = assembled("pinch", &boxes);
        let (doc, cut) = split(doc, asm.into(), ids[0], [1.0, 1.0, 0.0], n);
        let ev = crate::blocks::run(&doc);
        assert_eq!(refusal(&ev, cut), None);
        let rows = &ev.value(cut).unwrap().coincidences;
        let again = rows
            .iter()
            .filter(|r| r.site == topo::DecisionSite::CensusAtRest)
            .count();
        assert_eq!(again, 0, "{rows:?}");
        for side in 0..2 {
            assert!(held(&ev, cut, side).says(Some(1)));
            let bare = said(&doc, asm, 0);
            let told = said(&doc, cut, side);
            assert_eq!(
                (told.touches, told.unread.len()),
                (bare.touches, 0),
                "{told:?}"
            );
        }
    }
}

/// **One piece cut into several**: a U, a block that fills the gap between
/// its legs and a third that runs through one leg, the base cut off, the
/// rest cut again across and mirrored.
#[test]
fn a_piece_cut_into_several_keeps_each_meeting_said_once() {
    let mut wrong = Vec::new();
    for (what, filler) in [
        ("fits", ([1.0, 0.0, 1.0], [2.0, 1.0, 3.0])),
        (
            "hangs clear of the base",
            ([1.0, 0.0, 1.5], [2.0, 1.0, 3.0]),
        ),
        ("runs into one leg", ([0.5, 0.25, 1.0], [2.0, 0.75, 3.0])),
    ] {
        let boxes: [Box3; 5] = [
            ([0.0; 3], [3.0, 1.0, 1.0]),
            ([0.0, 0.0, 0.5], [1.0, 1.0, 3.0]),
            ([2.0, 0.0, 0.5], [3.0, 1.0, 3.0]),
            filler,
            ([2.5, 0.5, 2.0], [4.0, 1.5, 2.5]),
        ];
        let (doc, ids) = crate::a_door_reads_what_it_made::stood("u", &boxes);
        let members = ids[..3].iter().map(|&i| BodyRead::plain(Operand::from(i)));
        let members = editor_core::Bodies::spelled(members.collect());
        let (doc, u) = insert(doc, Node::Union { members });
        let (doc, asm) = assemble(doc, vec![u.into(), ids[3].into(), ids[4].into()]);
        let old = said(&doc, asm, 0).interference;
        let (doc, cut) = split(doc, asm.into(), ids[0], [0.0, 0.0, 1.25], [0.0, 0.0, 1.0]);
        let (doc, again) = split(doc, port(cut, 0), ids[0], [0.0, 0.5, 0.0], [0.0, 1.0, 0.0]);
        let plane = fixture::plane_on_frame(&doc, ids[0], [5.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let body = BodyRead::plain(port(again, 0));
        let (doc, mirrored) = insert(doc, Node::Mirror { body, plane });
        let (doc, both) = assemble(doc, vec![port(again, 0), mirrored.into()]);
        let t = std::time::Instant::now();
        let ev = crate::blocks::run(&doc);
        println!("{what}: run {:?}", t.elapsed());
        for (id, sides) in [(cut, 2), (again, 2), (mirrored, 1), (both, 1)] {
            if let Some(why) = refusal(&ev, id) {
                wrong.push(format!("{what}: {id:?} {why}"));
                continue;
            }
            for side in 0..sides {
                if (id, side) != (cut, 1) {
                    for f in wrong_with(&ev, id, side) {
                        wrong.push(format!("{what}: {id:?}/{side} {f}"));
                    }
                }
                if id == cut || id == mirrored || (id == both && what != "fits") {
                    continue;
                }
                let told = said(&doc, id, side);
                println!("{what} {id:?}/{side} {:?} {told:?}", t.elapsed());
                if told.interference != old || !told.unread.is_empty() {
                    wrong.push(format!(
                        "{what}: {id:?}/{side} the ⊔ says {old}, here {told:?}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What the read costs over a dense assembly: `R10999_GRID` cubed blocks,
/// each resting on its neighbours, cut and hollowed. A printer.
#[test]
#[ignore = "a timing printer"]
fn the_cost_over_a_dense_assembly() {
    let n = env("R10999_GRID", 3);
    let mut boxes: Vec<Box3> = Vec::new();
    for i in 0..n * n * n {
        #[allow(clippy::cast_precision_loss)]
        let c: P = [(i % n) as f64, (i / n % n) as f64, (i / n / n) as f64];
        boxes.push((c, c.map(|x| x + 1.0)));
    }
    let time = |doc: &ProfileDoc| {
        let t = std::time::Instant::now();
        let ev = crate::blocks::run(doc);
        (t.elapsed(), ev)
    };
    let (doc, ids, asm) = assembled("dense", &boxes);
    let (whole, ev) = time(&doc);
    println!("assembled {whole:?} {:?}", held(&ev, asm, 0));
    let (cut_doc, cut) = split(
        doc.clone(),
        asm.into(),
        ids[0],
        [0.5, 0.0, 0.0],
        [1.0, 0.0, 0.0],
    );
    let (t, ev) = time(&cut_doc);
    println!(
        "split {t:?} {:?} {:?}",
        refusal(&ev, cut),
        held(&ev, cut, 0)
    );
    let (doc, s) = shell(doc, asm, 0.25);
    let (t, ev) = time(&doc);
    println!("shell {t:?} {:?}", refusal(&ev, s));
}

/// **A piece resting in a notch of another, cut across the rest**: what the
/// `⊔` says of the two, and what a split adds to it. The cut parts an area
/// touch and makes no line touch of its own.
#[test]
fn a_rest_the_assembly_left_unread_is_not_said_again_as_a_line() {
    let mut wrong = Vec::new();
    for (what, filler) in [
        ("fills the notch", ([1.0, 0.0, 1.0], [2.0, 1.0, 3.0])),
        ("hangs between the legs", ([1.0, 0.0, 1.5], [2.0, 1.0, 3.0])),
        (
            "rests in it, narrower",
            ([1.0, 0.25, 1.0], [1.75, 0.75, 2.5]),
        ),
        (
            "rests on one leg's side",
            ([1.0, 0.25, 1.5], [1.5, 0.75, 2.5]),
        ),
        (
            "rests on a leg's top",
            ([0.25, 0.25, 3.0], [0.75, 0.75, 4.0]),
        ),
    ] {
        let boxes: [Box3; 4] = [
            ([0.0; 3], [3.0, 1.0, 1.0]),
            ([0.0, 0.0, 0.5], [1.0, 1.0, 3.0]),
            ([2.0, 0.0, 0.5], [3.0, 1.0, 3.0]),
            filler,
        ];
        let (doc, ids) = crate::a_door_reads_what_it_made::stood("notch", &boxes);
        let members = ids[..3].iter().map(|&i| BodyRead::plain(Operand::from(i)));
        let members = editor_core::Bodies::spelled(members.collect());
        let (doc, u) = insert(doc, Node::Union { members });
        let (doc, asm) = assemble(doc, vec![u.into(), ids[3].into()]);
        let whole = said(&doc, asm, 0);
        let (doc, cut) = split(doc, asm.into(), ids[0], [0.0, 0.5, 0.0], [0.0, 1.0, 0.0]);
        let ev = crate::blocks::run(&doc);
        println!(
            "{what}: the ⊔ holds {:?}, says {} overlaps, {} touches, {} unread {:?}",
            held(&ev, asm, 0),
            whole.interference,
            whole.touches,
            whole.unread.len(),
            whole.unread
        );
        for u in &whole.unread {
            println!("   ⊔ unread {u:.420}");
        }
        for row in &ev.value(cut).unwrap().coincidences[..] {
            println!(
                "   split row {:?} {:?} {} cells",
                row.site,
                row.relation,
                row.cells.len()
            );
        }
        if let Some(why) = refusal(&ev, cut) {
            println!("{what}: split refused {why}");
            continue;
        }
        for side in 0..2 {
            let told = said(&doc, cut, side);
            let framed = ev.value(cut).unwrap().payload.output_body(u32::from(side));
            let finished = framed.unwrap().holding().finished(Tol::witness()).unwrap();
            let whole_census = topo::validate_pseudomanifold(
                &*finished,
                topo::FinishedBody::records(&*finished),
                Tol::witness(),
            );
            println!(
                "{what}: side {side} bar {:?}, a whole census of it finds {}",
                finished.bar(),
                whole_census.err().map_or(0, |e| e.len())
            );
            println!(
                "{what}: side {side} holds {:?}, says {} overlaps, {} touches, {} unread",
                held(&ev, cut, side),
                told.interference,
                told.touches,
                told.unread.len()
            );
            if told.touches != whole.touches || told.unread.len() != whole.unread.len() {
                wrong.push(format!("{what}: side {side} {told:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **Random blocks, hollowed with faces open**, through the kernel's own
/// door: held to the shapes the open boxes have.
#[test]
fn open_shells_of_random_blocks_record_what_their_shapes_say() {
    let tol = Tol::witness();
    let mut rng = Rng(env("R10999_SEED", 0xACE5) | 1);
    let mut wrong = Vec::new();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for case in 0..env("R10999_CASES", 10) {
        let n = 2 + rng.below(2);
        let mut boxes: Vec<Box3> = (0..n).map(|_| rnd(&mut rng)).collect();
        boxes[0].0[2] = 0.0;
        let (doc, _, asm) = assembled("open", &boxes);
        let ev = crate::blocks::run(&doc);
        if refusal(&ev, asm).is_some() {
            continue;
        }
        let framed = ev.value(asm).unwrap().payload.output_body(0).unwrap();
        let operand = framed.holding().finished(tol).unwrap();
        let solids: Vec<(SolidKey, Box3)> = operand
            .solids()
            .map(|(s, _)| (s, points(&operand, s).0))
            .collect();
        // The open sides of each solid, two bits an axis.
        let mut open = Vec::new();
        let mut sides: BTreeMap<SolidKey, BTreeSet<(usize, bool)>> = BTreeMap::new();
        for _ in 0..1 + rng.below(3) {
            let k = usize::try_from(rng.below(n)).unwrap();
            let (axis, high) = (usize::try_from(rng.below(3)).unwrap(), rng.below(2) == 0);
            let (s, b) = solids[k];
            let plane = if high { b.1[axis] } else { b.0[axis] };
            let face = operand.faces_of_solid(s).unwrap().into_iter().find(|&f| {
                operand
                    .vertex_points()
                    .filter(|(v, _)| operand.faces_of_vertex(*v).unwrap().contains(&f))
                    .all(|(_, p)| ([p.x, p.y, p.z][axis] - plane).abs() < 1e-9)
            });
            if sides.entry(s).or_default().insert((axis, high)) {
                open.push(face.unwrap());
            }
        }
        let log = format!("case {case} {boxes:?} open {:?}", sides.values());
        let got = topo::shell_open(&*operand, 0.25, &open, tol, geom_core::WorkAllowance::ONE);
        let got = match got {
            Ok(got) => got,
            Err(e) => {
                let e: String = format!("{e:?}").chars().take(80).collect();
                *tally.entry(e).or_default() += 1;
                continue;
            }
        };
        *tally.entry("built".into()).or_default() += 1;
        let body: &Body<f64> = &got.body;
        // Each solid of the result, by its descent, as lattice points.
        let shape = |s: SolidKey| -> BTreeSet<[i32; 3]> {
            let from: Vec<_> = got.made.descent[&s].iter().copied().collect();
            assert_eq!(from.len(), 1, "one operand solid");
            let b = solids.iter().find(|x| x.0 == from[0]).unwrap().1;
            let none = BTreeSet::new();
            let open = sides.get(&from[0]).unwrap_or(&none);
            #[allow(clippy::cast_possible_truncation)]
            let at = |x: f64| (x * 16.0).round() as i32;
            let mut out = BTreeSet::new();
            for x in at(b.0[0])..=at(b.1[0]) {
                for y in at(b.0[1])..=at(b.1[1]) {
                    for z in at(b.0[2])..=at(b.1[2]) {
                        let p = [x, y, z];
                        let hollow = (0..3).all(|i| {
                            (open.contains(&(i, false)) || p[i] > at(b.0[i]) + 4)
                                && (open.contains(&(i, true)) || p[i] < at(b.1[i]) - 4)
                        });
                        if !hollow {
                            out.insert(p);
                        }
                    }
                }
            }
            out
        };
        let shapes: Vec<_> = body.solids().map(|(s, _)| (s, shape(s))).collect();
        let mut pairs = BTreeMap::new();
        for (i, (s, a)) in shapes.iter().enumerate() {
            for (t, b) in &shapes[i + 1..] {
                pairs.insert((*s.min(t), *s.max(t)), meet(a, b));
            }
        }
        let mut dims: BTreeMap<_, usize> = BTreeMap::new();
        for row in topo::FinishedBody::records(&got.body).rows() {
            let [a, b] = row.record.cells();
            let of = |c| topo::census_cell_solid(body, c).unwrap();
            let (x, y) = (of(a), of(b));
            let dim = |c: Cell| match c {
                Cell::Vertex(_) => 0,
                Cell::Edge(_) => 1,
                Cell::Face(_) => 2,
            };
            let at = dims.entry((x.min(y), x.max(y))).or_default();
            *at = (*at).max(dim(a).min(dim(b)));
        }
        for (pair, meets) in &pairs {
            let has = dims.get(pair).copied();
            *counts
                .entry(format!("{meets:?} records {has:?}"))
                .or_default() += 1;
            let ok = match meets {
                None => has.is_none(),
                Some(3) => true,
                Some(d) => has == Some(*d) || (*d == 1 && has.is_some()),
            };
            if !ok {
                wrong.push(format!("{log}: meets {meets:?}, records say {has:?}"));
            }
        }
        for u in &got.made.unread {
            wrong.push(format!("{log}: unread {:.300}", format!("{u:?}")));
        }
        let records = topo::FinishedBody::records(&got.body);
        let found = topo::validate_pseudomanifold(body, records, tol).err();
        for e in found.unwrap_or_default() {
            let pair = topo::census_finding_solids(body, &e).map(|(a, b)| (a.min(b), a.max(b)));
            if pair.and_then(|p| pairs.get(&p).copied()) != Some(Some(3)) {
                wrong.push(format!("{log}: unrecorded {:.200}", format!("{e:?}")));
            }
        }
    }
    println!("TALLY {tally:#?} {counts:#?}");
    assert!(wrong.is_empty(), "{} {wrong:#?}", wrong.len());
}

/// **A round pin standing on a plate, cut and hollowed**: a printer of what
/// each door adds to what the `⊔` says.
#[test]
fn a_pin_on_a_plate_cut_and_hollowed_says_the_rest_once() {
    let mut wrong = Vec::new();
    for (what, z) in [("stands on", 1.0), ("runs into", 0.5), ("clear of", 1.5)] {
        let (doc, ids) =
            crate::a_door_reads_what_it_made::stood("pin", &[([-1.0, -1.0, 0.0], [1.0, 1.0, 1.0])]);
        let circle = editor_core::LoopProgram::circle_split(0.0, 0.0, 0.5, 2, 0.0);
        let circle = Node::Profile(editor_core::ProfileProgram {
            loops: vec![circle.expect("a circle")],
            ids: Vec::new(),
            on: None,
        });
        let (doc, circle) = insert(doc, circle);
        let rod = Node::Extrude {
            profile: circle.into(),
            distance: fixture::len(1.0),
            slide: editor_core::straight(),
        };
        let (doc, rod) = insert(doc, rod);
        let (doc, rod) = fixture::slid(doc, ids[0], rod, [0.0, 0.0, z]);
        let (doc, asm) = assemble(doc, vec![ids[0].into(), rod.into()]);
        let whole = said(&doc, asm, 0);
        let ev = crate::blocks::run(&doc);
        println!("{what}: ⊔ {:?} {whole:?}", held(&ev, asm, 0));
        for (cut_at, o, n) in [
            ("the axis", [0.0; 3], [0.0, 1.0, 0.0]),
            ("the seam", [0.0; 3], [1.0, 0.0, 0.0]),
            ("beside it", [0.0, 0.2, 0.0], [0.0, 1.0, 0.0]),
            ("above", [0.0, 0.0, 1.25], [0.0, 0.0, 1.0]),
            ("below", [0.0, 0.0, 0.25], [0.0, 0.0, 1.0]),
        ] {
            let (doc, cut) = split(doc.clone(), asm.into(), ids[0], o, n);
            let ev = crate::blocks::run(&doc);
            if let Some(why) = refusal(&ev, cut) {
                println!("{what} cut {cut_at}: refused {why}");
                continue;
            }
            for side in 0..2 {
                let told = said(&doc, cut, side);
                println!(
                    "{what} cut {cut_at} side {side}: {:?} touches {} unread {}",
                    held(&ev, cut, side),
                    told.touches,
                    told.unread.len()
                );
                if (told.touches, told.unread.len(), told.interference)
                    != (whole.touches, whole.unread.len(), whole.interference)
                {
                    wrong.push(format!("{what} cut {cut_at} side {side}: {told:?}"));
                }
            }
        }
        let (doc, hollow) = shell(doc.clone(), asm, 0.1);
        let ev = crate::blocks::run(&doc);
        if let Some(why) = refusal(&ev, hollow) {
            println!("{what} hollowed: refused {why}");
            continue;
        }
        let told = said(&doc, hollow, 0);
        println!("{what} hollowed: {:?} {told:?}", held(&ev, hollow, 0));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Case 56 of `a_split_of_two_random_blocks` at seed 31337: what record is it?
#[test]
fn an_overlapping_side_that_holds_a_record() {
    let (a, b) = (
        ([0.5, 0.5, 0.0], [1.5, 2.0, 2.5]),
        ([1.0, 1.0, 2.0], [2.0, 2.5, 2.5]),
    );
    let (doc, ids) = crate::a_door_reads_what_it_made::stood("two blocks", &[a, b]);
    let (doc, asm) = assemble(doc, vec![ids[0].into(), ids[1].into()]);
    println!("⊔ {:?}", said(&doc, asm, 0));
    let (doc, cut) = split(doc, asm.into(), ids[0], [1.0, 1.0, 2.0], [1.0, 2.0, -1.0]);
    let ev = crate::blocks::run(&doc);
    for (node, side) in [(asm, 0), (cut, 0), (cut, 1)] {
        let body = ev.value(node).unwrap().payload.output_body(u32::from(side));
        let body = body.unwrap().holding().finished(Tol::witness()).unwrap();
        println!("side {side}: {:?}", held(&ev, node, side));
        println!("{:#?}", topo::FinishedBody::records(&*body));
        for (k, v) in body.vertices() {
            println!("  {k:?} {v:?}");
        }
    }
}
