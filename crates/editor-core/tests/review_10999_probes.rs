//! Probes of the made-cell read of a split and a shell, over random
//! assemblies of blocks against the answer read off the blocks
//! themselves. `REVIEW_CASES` and `REVIEW_SEED` size a longer run.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]

use crate::blocks::{block, block_on};
use crate::fixture::{self, insert, len};
use editor_core::{Bodies, BodyRead, Evaluation, Node, Operand, ProfileDoc, RecipeNodeId};
use geom_core::{Interval, Tol};
use std::panic::{AssertUnwindSafe, catch_unwind};
use topo::Cell;

type P = [f64; 3];
/// A block's low and high corners.
type Box3 = (P, P);

/// What one body holds: solids, and its records between two solids by the
/// kinds of their cells.
#[derive(Debug, Default, PartialEq, Clone)]
struct Held {
    solids: usize,
    records: std::collections::BTreeMap<String, usize>,
    bar: bool,
}

fn held<T: geom_core::Decide + topo::AtRestPolicy>(
    ev: &Evaluation<T>,
    id: RecipeNodeId,
    port: u8,
) -> Result<Held, String> {
    if let Some(e) = fixture::own_failure(ev, id) {
        return Err(format!("{:?}", e.kind));
    }
    let Some(f) = ev
        .value(id)
        .and_then(|v| v.payload.output_body(u32::from(port)).ok())
    else {
        return Ok(Held::default());
    };
    let body = f.body();
    let mut out = Held {
        solids: body.solids().count(),
        ..Held::default()
    };
    for r in f.holding().records().rows() {
        let c = r.record.cells();
        let kind = |c: &Cell| match c {
            Cell::Vertex(_) => 'v',
            Cell::Edge(_) => 'e',
            Cell::Face(_) => 'f',
        };
        let mut k = [kind(&c[0]), kind(&c[1])];
        k.sort_unstable();
        *out.records.entry(k.iter().collect()).or_default() += 1;
    }
    Ok(out)
}

/// Each record `id`'s `port` holds: its cells, whether they are of two
/// solids, and what it cites.
fn records_of(ev: &Evaluation<f64>, id: RecipeNodeId, port: u8) -> Vec<String> {
    let Some(f) = ev
        .value(id)
        .and_then(|v| v.payload.output_body(u32::from(port)).ok())
    else {
        return Vec::new();
    };
    f.holding()
        .records()
        .rows()
        .iter()
        .map(|r| {
            let [a, b] = r.record.cells();
            let of = |c| topo::census_cell_solid(f.body(), c);
            format!(
                "{a:?} {b:?} two solids: {} cites {:?}",
                of(a) != of(b),
                r.cites
            )
        })
        .collect()
}

/// What the whole tier-3′ census says of `id`'s `port` over the records it
/// holds, by the kind of finding: nothing where every meeting is recorded.
fn unrecorded(ev: &Evaluation<f64>, id: RecipeNodeId, port: u8) -> Vec<String> {
    let Some(f) = ev
        .value(id)
        .and_then(|v| v.payload.output_body(u32::from(port)).ok())
    else {
        return Vec::new();
    };
    topo::validate_pseudomanifold(f.body(), f.holding().records(), Tol::witness())
        .err()
        .unwrap_or_default()
        .iter()
        .map(|e| format!("{e:?}").chars().take(110).collect())
        .collect()
}

/// What the checks say with `id`'s `port` the product, a line each.
fn said(doc: &ProfileDoc, id: RecipeNodeId, port: u8) -> Vec<String> {
    let doc = doc
        .apply(
            &editor_core::DocEdit::SetProduct {
                product: Some(Operand::Output { node: id, port }),
            },
            Tol::witness(),
        )
        .unwrap_or_else(|e| panic!("product: {e:?}"))
        .doc;
    let ev = crate::blocks::run(&doc);
    let report = editor_core::run_checks(
        &doc,
        &ev,
        &editor_core::ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("checks: {e}"));
    let mut out: Vec<String> = report
        .findings
        .iter()
        .filter_map(|f| {
            let e = format!("{:?}", f.evidence);
            let kind = e.split([' ', '{']).next().unwrap().to_owned();
            let detail: String = match kind.as_str() {
                "Unused" | "UnusedVariable" => return None,
                "AtRest" => e.chars().take(300).collect(),
                "UnprovenCoincidence" => {
                    if e.contains("CensusAtRest") {
                        "at-rest".into()
                    } else {
                        "decided".into()
                    }
                }
                _ => String::new(),
            };
            Some(format!("{:?} {kind} {detail}", f.subject))
        })
        .collect();
    out.sort();
    out
}

fn tally(lines: &[String]) -> std::collections::BTreeMap<String, usize> {
    let mut m = std::collections::BTreeMap::new();
    for l in lines {
        let short: String = l.chars().take(230).collect();
        *m.entry(short).or_default() += 1;
    }
    m
}

/// `boxes` stood in the world, and their `⊔`.
fn assembled(name: &str, boxes: &[Box3]) -> (ProfileDoc, Vec<RecipeNodeId>, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(name, Tol::witness());
    let (a, b) = boxes[0];
    assert_eq!(a[2], 0.0);
    let (doc, x) = block(doc, (a[0], b[0]), (a[1], b[1]), b[2]);
    let read = fixture::body_read(&doc, x.into());
    let (mut doc, x) = insert(doc, fixture::stood(BodyRead::plain(read)));
    let mut ids = vec![x];
    for (a, b) in &boxes[1..] {
        let (d, y) = block_on(doc, x, (a[0], b[0]), (a[1], b[1]), a[2], b[2] - a[2]);
        doc = d;
        ids.push(y);
    }
    let (doc, asm) = assemble(doc, &ids);
    (doc, ids, asm)
}

fn assemble(doc: ProfileDoc, ids: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(ids.iter().map(|&i| i.into()).collect()),
        },
    )
}

fn split_at(
    doc: ProfileDoc,
    of: impl Into<Operand>,
    frame: RecipeNodeId,
    o: P,
    n: P,
) -> (ProfileDoc, RecipeNodeId) {
    let of = of.into();
    let _ = frame;
    let tool = fixture::plane_on_frame(&doc, frame, o, n);
    insert(
        doc,
        Node::Split {
            target: BodyRead::plain(of),
            tool,
        },
    )
}

fn shell_of(doc: ProfileDoc, of: impl Into<Operand>, t: f64) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Shell {
            thickness: len(t),
            open: Operand::select(of.into(), Vec::new()),
        },
    )
}

/// How the closures of two blocks meet on the side `s·(n·p − n·o) ≥ 0`:
/// `None` apart, `Some(3)` overlapping, else the dimension of the touch.
fn meets(a: Box3, b: Box3, o: P, n: P, s: f64) -> Option<usize> {
    let lo: P = std::array::from_fn(|i| a.0[i].max(b.0[i]));
    let hi: P = std::array::from_fn(|i| a.1[i].min(b.1[i]));
    if (0..3).any(|i| lo[i] > hi[i]) {
        return None;
    }
    let dim = (0..3).filter(|&i| lo[i] < hi[i]).count();
    let at: Vec<(P, f64)> = (0..8)
        .map(|k| {
            let p: P = std::array::from_fn(|i| if k >> i & 1 == 1 { hi[i] } else { lo[i] });
            (p, s * (0..3).map(|i| n[i] * (p[i] - o[i])).sum::<f64>())
        })
        .collect();
    let max = at.iter().map(|&(_, d)| d).fold(f64::MIN, f64::max);
    if max > 1e-12 {
        return Some(dim);
    }
    if max < -1e-12 {
        return None;
    }
    // The corners on the plane span what is left of the meeting.
    let on: Vec<P> = at
        .iter()
        .filter(|(_, d)| d.abs() < 1e-12)
        .map(|&(p, _)| p)
        .collect();
    let mut span: Vec<P> = Vec::new();
    for p in &on {
        let mut v: P = std::array::from_fn(|i| p[i] - on[0][i]);
        for b in &span {
            let bb: f64 = b.iter().map(|x| x * x).sum();
            let vb: f64 = v.iter().zip(b).map(|(x, y)| x * y).sum();
            v = std::array::from_fn(|i| v[i] - b[i] * vb / bb);
        }
        if v.iter().map(|x| x * x).sum::<f64>() > 1e-12 {
            span.push(v);
        }
    }
    Some(span.len())
}

/// Whether anything of `a` lies strictly on the side.
fn on_side(a: Box3, o: P, n: P, s: f64) -> bool {
    meets(a, a, o, n, s) == Some(3)
}

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) % n
    }
    fn span(&mut self) -> (f64, f64) {
        let a = self.below(5);
        let b = a + 1 + self.below(5 - a);
        #[allow(clippy::cast_precision_loss)]
        (a as f64 * 0.5, b as f64 * 0.5)
    }
}

fn caught<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|e| {
        let s = e
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_owned()))
            .unwrap_or_default();
        format!("PANIC {}", s.chars().take(400).collect::<String>())
    })
}

fn env(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

/// Two blocks on a half lattice, assembled and split by a plane through a
/// lattice point: a side whose two pieces touch holds a record of that
/// touch, of the touch's own dimension, at f64 and at Interval alike.
#[test]
fn a_split_of_two_random_blocks_records_what_their_shapes_say() {
    let mut rng = Rng(env("REVIEW_SEED", 0x9E37_79B9) | 1);
    let normals: [P; 9] = [
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 1.0, 0.0],
        [1.0, -1.0, 0.0],
        [1.0, 0.0, 1.0],
        [0.0, 1.0, -1.0],
        [1.0, 1.0, 1.0],
        [1.0, 2.0, -1.0],
    ];
    let (mut bad, mut seen) = (Vec::new(), std::collections::BTreeMap::new());
    let interval = env("REVIEW_INTERVAL", 1) == 1;
    for case in 0..env("REVIEW_CASES", 12) {
        let boxes: Vec<Box3> = (0..2)
            .map(|k| {
                let (x, y, mut z) = (rng.span(), rng.span(), rng.span());
                if k == 0 {
                    z = (0.0, z.1);
                }
                ([x.0, y.0, z.0], [x.1, y.1, z.1])
            })
            .collect();
        #[allow(clippy::cast_precision_loss)]
        let o: P = std::array::from_fn(|_| rng.below(6) as f64 * 0.5);
        let n = normals[usize::try_from(rng.below(9)).unwrap()];
        let what = format!("case {case} {boxes:?} o {o:?} n {n:?}");
        let r = caught(|| {
            let (doc, ids, asm) = assembled("fuzz", &boxes);
            let (doc, cut) = split_at(doc, asm, ids[0], o, n);
            let ev = crate::blocks::run(&doc);
            let whole = [0, 1].map(|p| held(&ev, cut, p));
            let certified = interval.then(|| {
                let ev = crate::corpus::eval::<Interval>(&doc);
                [0, 1].map(|p| held(&ev, cut, p))
            });
            let gate = [0, 1].map(|p| unrecorded(&ev, cut, p));
            let ok = whole.iter().all(Result::is_ok);
            let said = [0, 1].map(|p| if ok { said(&doc, cut, p) } else { Vec::new() });
            (whole, certified, said, gate)
        });
        let (whole, certified, said, gate) = match r {
            Ok(r) => r,
            Err(e) => {
                bad.push(format!("{what}: {e}"));
                continue;
            }
        };
        for (p, s) in [(0, 1.0), (1, -1.0)] {
            let before = meets(boxes[0], boxes[1], [0.0; 3], [1.0, 0.0, 0.0], 0.0).and(meets(
                boxes[0],
                boxes[1],
                [-9.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                1.0,
            ));
            let both = on_side(boxes[0], o, n, s) && on_side(boxes[1], o, n, s);
            let now = both.then(|| meets(boxes[0], boxes[1], o, n, s)).flatten();
            *seen.entry((before, both, now)).or_insert(0usize) += 1;
            let h = match &whole[p] {
                Ok(h) => h,
                Err(e) => {
                    bad.push(format!(
                        "{what} side {p}: refused {}",
                        &e[..e.len().min(300)]
                    ));
                    continue;
                }
            };
            if let Some(c) = &certified
                && c[p].as_ref().ok() != Some(h)
            {
                bad.push(format!("{what} side {p}: f64 {h:?} interval {:?}", c[p]));
            }
            let want = match now {
                Some(0) => {
                    h.records.contains_key("vv")
                        || h.records.contains_key("ev")
                        || h.records.contains_key("fv")
                        || h.records.contains_key("ee")
                }
                Some(1) => h.records.contains_key("ee") || h.records.contains_key("ef"),
                Some(2) => h.records.contains_key("ff"),
                _ => h.records.is_empty(),
            };
            if !want {
                bad.push(format!(
                    "{what} side {p}: {before:?} -> {now:?}, holds {h:?}"
                ));
            }
            if now != Some(3) && !gate[p].is_empty() {
                bad.push(format!(
                    "{what} side {p}: {before:?} -> {now:?} the gate finds {:?}",
                    gate[p]
                ));
            }
            let t = tally(&said[p]);
            let lost = said[p].iter().any(|l| {
                l.contains("AtRest") && !l.contains("Interference") && !l.contains("at-rest")
            });
            if lost {
                bad.push(format!(
                    "{what} side {p}: {before:?} -> {now:?} says {t:#?}"
                ));
            }
        }
    }
    println!("SEEN {seen:?}");
    for b in &bad {
        println!("BAD {b}");
    }
    assert!(
        bad.is_empty(),
        "{} disagreements, first {}",
        bad.len(),
        bad[0]
    );
}

fn show(what: &str, doc: &ProfileDoc, id: RecipeNodeId, ports: &[u8]) {
    let r = caught(|| {
        let ev = crate::blocks::run(doc);
        let iv = crate::corpus::eval::<Interval>(doc);
        for &p in ports {
            println!(
                "== {what} port {p}\n  f64      {:?}\n  interval {:?}",
                held(&ev, id, p),
                held(&iv, id, p)
            );
            for r in records_of(&ev, id, p) {
                println!("  record: {r}");
            }
            for g in caught(|| unrecorded(&ev, id, p)).unwrap_or_else(|e| vec![e]) {
                println!("  gate: {g}");
            }
            let s = caught(|| said(doc, id, p));
            match s {
                Ok(s) => {
                    for (l, n) in tally(&s) {
                        println!("  {n} × {l}");
                    }
                }
                Err(e) => println!("  {e}"),
            }
        }
    });
    if let Err(e) = r {
        println!("== {what} {e}");
    }
}

fn union(doc: ProfileDoc, ids: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Union {
            members: Bodies::spelled(ids.iter().map(|&i| i.into()).collect()),
        },
    )
}

/// The scenes printed, for a reading of one tree against another.
#[test]
fn scenes() {
    let on = |doc: ProfileDoc, x, (a, b): Box3| {
        block_on(doc, x, (a[0], b[0]), (a[1], b[1]), a[2], b[2] - a[2])
    };
    // A slab, and a lid resting on it whose peg runs into it at one end:
    // the pair overlaps at the peg and touches over the rest.
    let pegged = |name: &str| {
        let (doc, ids, _) = assembled(
            name,
            &[
                ([0.0; 3], [4.0, 1.0, 1.0]),
                ([0.0, 0.0, 1.0], [4.0, 1.0, 2.0]),
                ([0.25, 0.25, 0.5], [0.75, 0.75, 1.5]),
            ],
        );
        let (doc, lid) = union(doc, &ids[1..]);
        let (doc, asm) = assemble(doc, &[ids[0], lid]);
        (doc, ids[0], asm)
    };
    let (doc, x, asm) = pegged("pegged");
    show("pegged ⊔", &doc, asm, &[0]);
    let (doc, cut) = split_at(doc, asm, x, [2.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    show("pegged split x=2", &doc, cut, &[0, 1]);
    let (doc, again) = split_at(
        doc,
        Operand::Output { node: cut, port: 0 },
        x,
        [3.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
    );
    show("  split again x=3", &doc, again, &[0, 1]);
    let (doc, sh) = shell_of(doc, Operand::Output { node: cut, port: 0 }, 0.1);
    show("  side shelled", &doc, sh, &[0]);

    // The same, with the lid's foot apart from its peg: a bridge.
    let (doc, ids, _) = assembled(
        "bridge",
        &[
            ([0.0; 3], [4.0, 1.0, 1.0]),
            ([0.0, 0.0, 2.0], [4.0, 1.0, 3.0]),
            ([0.0, 0.25, 0.5], [0.5, 0.75, 2.5]),
            ([3.0, 0.25, 1.0], [3.5, 0.75, 2.5]),
        ],
    );
    let (doc, br) = union(doc, &ids[1..]);
    let (doc, asm) = assemble(doc, &[ids[0], br]);
    show(
        "bridge ⊔ (overlaps at one foot, rests on the other)",
        &doc,
        asm,
        &[0],
    );
    let (doc, cut) = split_at(doc, asm, ids[0], [2.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    show(
        "bridge split x=2: the resting foot alone is on side 0",
        &doc,
        cut,
        &[0, 1],
    );
    let (doc, sh) = shell_of(doc, Operand::Output { node: cut, port: 0 }, 0.1);
    show("  the resting side shelled", &doc, sh, &[0]);

    // Crossed bars through the corner line, each way round.
    let bars = [
        ([-2.0, -0.5, 0.0], [2.0, 0.5, 1.0]),
        ([-0.5, -2.0, 0.25], [0.5, 2.0, 1.25]),
    ];
    for (s, name) in [(1.0, "corner"), (-1.0, "corner flipped")] {
        let (doc, ids, asm) = assembled(name, &bars);
        let (doc, cut) = split_at(doc, asm, ids[0], [0.5, 0.5, 0.5], [s, s, 0.0]);
        show(name, &doc, cut, &[0, 1]);
        if fixture::own_failure(&crate::blocks::run(&doc), cut).is_some() {
            continue;
        }
        let port = u8::from(s < 0.0);
        let side = Operand::Output { node: cut, port };
        let (d2, m) = split_at(
            doc.clone(),
            side.clone(),
            ids[0],
            [0.0, 0.0, 0.625],
            [0.0, 0.0, 1.0],
        );
        show("  its touching side split across the line", &d2, m, &[0, 1]);
        let (d2, m) = shell_of(doc.clone(), side.clone(), 0.1);
        show("  its touching side shelled", &d2, m, &[0]);
        let (d2, t) = on(doc.clone(), ids[0], ([0.0, 0.0, 0.5], [1.0, 1.0, 2.0]));
        let (d2, m) = insert(
            d2,
            Node::Subtract {
                from: BodyRead::plain(side.clone()),
                tool: Bodies::spelled(vec![t.into()]),
            },
        );
        show("  its touching side cut at the line's top", &d2, m, &[0]);
        let (d2, m) = fixture::slid(doc.clone(), ids[0], side, [5.0, 0.0, 0.0]);
        let (d2, a) = assemble(d2, &[m]);
        show("  its touching side placed", &d2, a, &[0]);
        let (d2, a) = assemble(d2, &[m, ids[1]]);
        show("  its touching side placed beside y", &d2, a, &[0]);
    }

    // One solid whose split parts it, and one part used twice.
    let (doc, ids, _) = assembled(
        "u",
        &[
            ([0.0; 3], [3.0, 1.0, 1.0]),
            ([0.0, 0.0, 0.5], [1.0, 1.0, 3.0]),
            ([2.0, 0.0, 0.5], [3.0, 1.0, 3.0]),
            ([-1.0, 0.25, 2.0], [4.0, 0.75, 2.5]),
        ],
    );
    let (doc, u) = union(doc, &ids[..3]);
    let (d2, cut) = split_at(doc.clone(), u, ids[0], [0.0, 0.0, 1.5], [0.0, 0.0, 1.0]);
    show("u alone split", &d2, cut, &[0, 1]);
    let (d2, asm) = assemble(doc, &[u, ids[3]]);
    show("u ⊔ bar", &d2, asm, &[0]);
    let (d2, cut) = split_at(d2, asm, ids[0], [0.0, 0.0, 1.5], [0.0, 0.0, 1.0]);
    show("u ⊔ bar split over the base", &d2, cut, &[0, 1]);
    let (d2, cut) = split_at(
        d2,
        Operand::Output { node: cut, port: 0 },
        ids[0],
        [0.0, 0.0, 2.25],
        [0.0, 0.0, 1.0],
    );
    show("  split again through the bar", &d2, cut, &[0, 1]);

    // Nested assemblies.
    let (doc, ids, asm) = assembled("nested", &bars);
    let (doc, z) = on(doc, ids[0], ([0.0, 0.0, 0.5], [1.0, 1.0, 3.0]));
    let (doc, nest) = assemble(doc, &[asm, z]);
    show("(x ⊔ y) ⊔ z", &doc, nest, &[0]);
    let (doc, cut) = split_at(doc, nest, ids[0], [0.5, 0.5, 0.5], [1.0, 1.0, 0.0]);
    show("  split", &doc, cut, &[0, 1]);
    let (doc, sh) = shell_of(doc, nest, 0.1);
    show("  shelled", &doc, sh, &[0]);
    let halves: Vec<Operand> = (0..2)
        .map(|port| Operand::Output { node: cut, port })
        .collect();
    let (doc, back) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(halves.iter().cloned().map(BodyRead::plain).collect()),
        },
    );
    show("  its halves assembled", &doc, back, &[0]);
    // The mirror image and a whole Boolean result.
    let tool = fixture::plane_on_frame(&doc, ids[0], [5.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    if let Ok((doc, m)) = caught(|| {
        insert(
            doc.clone(),
            Node::Mirror {
                body: BodyRead::plain(halves[0].clone()),
                plane: tool,
            },
        )
    }) {
        show("  a half mirrored", &doc, m, &[0]);
    }
}

/// A prism over `pts`, 1 tall from `z0` in `at`'s space.
fn prism_on(
    doc: ProfileDoc,
    at: Option<RecipeNodeId>,
    pts: &[(f64, f64)],
    z0: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = insert(doc, Node::Profile(fixture::desc(vec![pts.to_vec()])));
    let (doc, e) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    match at {
        None => {
            let read = fixture::body_read(&doc, e.into());
            insert(doc, fixture::stood(BodyRead::plain(read)))
        }
        Some(at) => fixture::slid(doc, at, e, [0.0, 0.0, z0]),
    }
}

/// `r` out at `deg` degrees.
fn ray(deg: f64, r: f64) -> (f64, f64) {
    let (s, c) = deg.to_radians().sin_cos();
    (r * c, r * s)
}

/// Two prisms with one corner line between them, their wedges there
/// overlapping by 20 degrees, assembled, and split by the plane through
/// the line that leaves the overlap below.
fn shared_corner(name: &str, z0: f64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(name, Tol::witness());
    let a = [
        (0.0, 0.0),
        ray(170.0, 1.0),
        ray(235.0, 1.5),
        ray(300.0, 1.0),
    ];
    let b = [(0.0, 0.0), ray(60.0, 1.0), ray(125.0, 1.5), ray(190.0, 1.0)];
    let (doc, a) = prism_on(doc, None, &a, 0.0);
    let (doc, b) = prism_on(doc, Some(a), &b, z0);
    let (doc, asm) = assemble(doc, &[a, b]);
    // The plane's line runs at 100 degrees; its normal looks to 10.
    let (nx, ny) = ray(10.0, 1.0);
    let (doc, cut) = split_at(doc, asm, a, [0.0, 0.0, 0.5], [nx, ny, 0.0]);
    (doc, asm, cut)
}

#[test]
fn carried_corner_scenes() {
    for (name, z0) in [("shared corner", 0.0), ("shared corner, staggered", 0.25)] {
        let (doc, asm, cut) = shared_corner(name, z0);
        show(&format!("{name} ⊔"), &doc, asm, &[0]);
        show(name, &doc, cut, &[0, 1]);
    }
    let (doc, ids, asm) = assembled(
        "case 10",
        &[
            ([0.5, 0.0, 0.0], [2.0, 2.0, 2.5]),
            ([0.5, 1.5, 0.0], [1.0, 2.0, 1.0]),
        ],
    );
    let (doc, cut) = split_at(doc, asm, ids[0], [2.0, 1.5, 1.0], [0.0, 0.0, 1.0]);
    show("case 10", &doc, cut, &[1]);
    let (doc, a, _, asm) = contained("nested wholly");
    let (doc, cut) = split_at(doc, asm, a, [2.0, 1.5, 1.0], [0.0, 0.0, 1.0]);
    show(
        "a block wholly inside, its top on the plane",
        &doc,
        cut,
        &[1],
    );
}

fn contained(name: &str) -> (ProfileDoc, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    let (doc, ids, asm) = assembled(
        name,
        &[
            ([0.0, 0.0, 0.0], [2.0, 2.0, 2.5]),
            ([0.5, 0.5, 0.5], [1.5, 1.5, 1.0]),
        ],
    );
    (doc, ids[0], ids[1], asm)
}

/// How two bodies, each a union of blocks, meet on a side ([`meets`]).
fn unions_meet(a: &[Box3], b: &[Box3], o: P, n: P, s: f64) -> Option<usize> {
    a.iter()
        .filter(|&&x| on_side(x, o, n, s))
        .flat_map(|x| {
            b.iter()
                .filter(|&&y| on_side(y, o, n, s))
                .map(move |y| meets(*x, *y, o, n, s))
        })
        .max()
        .flatten()
}

/// What is wrong with a body whose two pieces are to meet as `now`: a
/// touch without its record, a meeting the whole census finds unrecorded, a
/// row said twice, or a pair said unread between straight-edged blocks.
fn faults(doc: &ProfileDoc, id: RecipeNodeId, port: u8, now: Option<usize>) -> Vec<String> {
    let ev = crate::blocks::run(doc);
    let h = match held(&ev, id, port) {
        Ok(h) => h,
        Err(e) => {
            return vec![format!(
                "REFUSED {}",
                e.chars().take(200).collect::<String>()
            )];
        }
    };
    let mut out = Vec::new();
    let has = |k: &[&str]| k.iter().any(|k| h.records.contains_key(*k));
    let recorded = match now {
        Some(0) => !h.records.is_empty(),
        Some(1) => has(&["ee", "ef"]),
        Some(2) => has(&["ff"]),
        _ => h.records.is_empty(),
    };
    if !recorded {
        out.push(format!("RECORDS {:?}", h.records));
    }
    if now != Some(3) {
        out.extend(
            unrecorded(&ev, id, port)
                .into_iter()
                .map(|g| format!("UNRECORDED {g}")),
        );
    }
    let f = ev
        .value(id)
        .unwrap()
        .payload
        .output_body(u32::from(port))
        .unwrap();
    for r in f.holding().records().rows() {
        if r.cites.iter().count() > 1
            && !r
                .cites
                .iter()
                .any(|b| matches!(b, topo::Backing::Carried { .. }))
        {
            out.push(format!("CITES {:?}", r.cites));
        }
    }
    out.extend(
        said(doc, id, port)
            .into_iter()
            .filter(|l| l.contains("NoLane") || l.contains("InsideArrival"))
            .map(|l| format!("SAID {}", l.chars().skip(80).take(160).collect::<String>())),
    );
    out
}

/// Two bodies of one or two blocks each, assembled and split.
#[test]
fn a_split_of_two_random_unions_records_what_their_shapes_say() {
    let mut rng = Rng(env("REVIEW_SEED", 0x51_7CC1) | 1);
    let normals: [P; 6] = [
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, -1.0],
        [1.0, 1.0, 0.0],
        [-1.0, 0.0, 1.0],
        [1.0, 1.0, 1.0],
    ];
    let mut bad = Vec::new();
    let mut seen = std::collections::BTreeMap::new();
    for case in 0..env("REVIEW_CASES", 8) {
        let mut bodies: Vec<Vec<Box3>> = Vec::new();
        for k in 0..2 {
            let mut b: Vec<Box3> = Vec::new();
            while b.len() < 2 {
                let (x, y, mut z) = (rng.span(), rng.span(), rng.span());
                if k == 0 && b.is_empty() {
                    z = (0.0, z.1);
                }
                let c = ([x.0, y.0, z.0], [x.1, y.1, z.1]);
                // A union is one piece where its two blocks share an area.
                if b.is_empty() || meets(b[0], c, [-9.0; 3], [1.0; 3], 1.0) >= Some(2) {
                    b.push(c);
                }
            }
            bodies.push(b);
        }
        #[allow(clippy::cast_precision_loss)]
        let o: P = std::array::from_fn(|_| rng.below(6) as f64 * 0.5);
        let n = normals[usize::try_from(rng.below(6)).unwrap()];
        let what = format!("case {case} {bodies:?} o {o:?} n {n:?}");
        let flat: Vec<Box3> = bodies.concat();
        let r = caught(|| {
            let (doc, ids, _) = assembled("unions", &flat);
            let (doc, a) = union(doc, &ids[..2]);
            let (doc, b) = union(doc, &ids[2..]);
            let (doc, asm) = assemble(doc, &[a, b]);
            let (doc, cut) = split_at(doc, asm, ids[0], o, n);
            let ev = crate::blocks::run(&doc);
            if [a, b, asm].iter().any(|&i| held(&ev, i, 0).is_err()) {
                return None;
            }
            let before = unions_meet(&bodies[0], &bodies[1], [-9.0; 3], [1.0; 3], 1.0);
            Some([(0u8, 1.0), (1, -1.0)].map(|(p, s)| {
                let there = |b: &[Box3]| b.iter().any(|&x| on_side(x, o, n, s));
                let now = (there(&bodies[0]) && there(&bodies[1]))
                    .then(|| unions_meet(&bodies[0], &bodies[1], o, n, s))
                    .flatten();
                (
                    (before, now),
                    if now.is_some() {
                        faults(&doc, cut, p, now)
                    } else {
                        Vec::new()
                    },
                )
            }))
        });
        match r {
            Err(e) => bad.push(format!("{what}: {e}")),
            Ok(None) => *seen.entry((None, None)).or_insert(0usize) += 1,
            Ok(Some(sides)) => {
                for (p, (k, f)) in sides.into_iter().enumerate() {
                    *seen.entry((Some(k), Some(f.is_empty()))).or_insert(0) += 1;
                    if !f.is_empty() {
                        println!("CASE {case} side {p} {k:?} {n:?}: {f:#?}");
                        bad.push(format!("{what} side {p} {k:?}: {f:#?}"));
                    }
                }
            }
        }
    }
    println!("SEEN {seen:?}");
    for b in &bad {
        println!("BAD {b}");
    }
    assert!(bad.is_empty(), "{} disagreements", bad.len());
}

/// A block of side 4 shelled at 0.5 with a second block inside its cavity
/// or through its wall: the pieces touch where the second's faces lie on
/// the cavity, which only the shell made.
#[test]
fn a_shell_records_what_its_cavity_comes_to_touch() {
    let mut bad = Vec::new();
    let big: Box3 = ([0.0; 3], [4.0; 3]);
    let cavity: Box3 = ([0.5; 3], [3.5; 3]);
    for (what, b, want) in [
        ("on one wall", ([0.5, 1.0, 1.0], [2.5, 3.0, 3.0]), Some(2)),
        ("in a corner", ([0.5; 3], [2.5; 3]), Some(2)),
        ("clear", ([1.0; 3], [3.0; 3]), None),
        ("filling the cavity", cavity, Some(2)),
        (
            "through a wall",
            ([1.0, 1.0, 1.0], [5.0, 3.0, 3.0]),
            Some(3),
        ),
        (
            "outside, on it",
            ([4.0, 1.0, 1.0], [6.0, 3.0, 3.0]),
            Some(2),
        ),
        (
            "on one wall and through another",
            ([0.5, 1.0, 1.0], [5.0, 3.0, 3.0]),
            Some(3),
        ),
    ] {
        let (doc, _, asm) = assembled("cavity", &[big, b]);
        let (doc, s) = shell_of(doc, asm, 0.5);
        show(what, &doc, s, &[0]);
        let f = caught(|| faults(&doc, s, 0, want)).unwrap_or_else(|e| vec![e]);
        if !f.is_empty() {
            bad.push(format!("{what}: {f:#?}"));
        }
    }
    for b in &bad {
        println!("BAD {b}");
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// How long a split of `n` blocks set apart takes over their assembly, and
/// of one block of the same faces.
#[test]
fn cost_of_a_split_of_many_blocks() {
    for n in [1u32, 10, 40] {
        let boxes: Vec<Box3> = (0..n)
            .map(|k| {
                let x = f64::from(k % 8) * 2.0;
                let y = f64::from(k / 8) * 2.0;
                ([x, y, 0.0], [x + 1.0, y + 1.0, 1.0])
            })
            .collect();
        let (doc, ids, asm) = assembled("cost", &boxes);
        let (cut_doc, cut) = split_at(doc.clone(), asm, ids[0], [0.0, 0.0, 0.5], [0.0, 0.0, 1.0]);
        let (shell_doc, _) = shell_of(doc.clone(), asm, 0.1);
        let time = |d: &ProfileDoc| {
            let t = std::time::Instant::now();
            let ev = crate::blocks::run(d);
            (t.elapsed().as_millis(), ev)
        };
        let (none, _) = time(&doc);
        let (with, ev) = time(&cut_doc);
        let (hollow, _) = time(&shell_doc);
        println!(
            "COST n {n}: assembled {none} ms, split {with} ms, shelled {hollow} ms, {:?}",
            held(&ev, cut, 0)
        );
    }
}

/// The least scenes of what goes wrong.
#[test]
fn a_touch_on_the_side_below_builds() {
    let bars = [
        ([-2.0, -0.5, 0.0], [2.0, 0.5, 1.0]),
        ([-0.5, -2.0, 0.25], [0.5, 2.0, 1.25]),
    ];
    let (doc, ids, asm) = assembled("below", &bars);
    let (doc, cut) = split_at(doc, asm, ids[0], [0.5, 0.5, 0.5], [-1.0, -1.0, 0.0]);
    let ev = crate::blocks::run(&doc);
    let below = held(&ev, cut, 1);
    assert_eq!(
        below.map(|h| h.solids),
        Ok(2),
        "the corner-line split, its plane faced the other way"
    );
}

/// A slab, and a bridge over it whose one foot runs into the slab and
/// whose other rests on it; the split between the feet leaves the resting
/// foot alone with the slab.
#[test]
fn a_rest_beside_an_overlap_is_said_once_the_overlap_is_split_away() {
    let (doc, ids, _) = assembled(
        "bridge",
        &[
            ([0.0; 3], [4.0, 1.0, 1.0]),
            ([0.0, 0.0, 2.0], [4.0, 1.0, 3.0]),
            ([0.0, 0.25, 0.5], [0.5, 0.75, 2.5]),
            ([3.0, 0.25, 1.0], [3.5, 0.75, 2.5]),
        ],
    );
    let (doc, br) = union(doc, &ids[1..]);
    let (doc, asm) = assemble(doc, &[ids[0], br]);
    let (doc, cut) = split_at(doc, asm, ids[0], [2.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let ev = crate::blocks::run(&doc);
    let h = held(&ev, cut, 0).unwrap();
    let missing = unrecorded(&ev, cut, 0);
    let of_the_side = format!("{:?}", doc.output(cut, 0).unwrap());
    let told = said(&doc, cut, 0)
        .iter()
        .any(|l| l.contains("AtRest") && l.contains(&of_the_side));
    assert!(
        !h.records.is_empty() || told,
        "the foot rests on the slab over an area: no record, no finding over the side; the census finds {missing:?}"
    );
}

/// The corner line two prisms share, their overlap split away: one touch
/// is one row, and the record of it stands at the whole census.
#[test]
fn a_shared_corner_line_is_recorded_once() {
    let (doc, _, cut) = shared_corner("shared", 0.0);
    let f = faults(&doc, cut, 0, Some(1));
    assert!(f.is_empty(), "{f:#?}");
}

/// The parts of [`in_a_part_and_in_a_family`], by document.
#[derive(Debug, Default)]
struct Parts(std::collections::BTreeMap<editor_core::DocumentId, ProfileDoc>);
impl editor_core::PartResolver for Parts {
    fn resolve(
        &self,
        doc_ref: &editor_core::DocRef,
        _tol: Tol,
    ) -> Result<ProfileDoc, editor_core::ResolveFailure> {
        Ok(self.0[&doc_ref.id].clone())
    }
}

/// The sentences a person reads of the touches, and what the proof door
/// answers of each.
fn sentences(what: &str, doc: &ProfileDoc, opts: &editor_core::EvalOptions) {
    let ev = fixture::run(doc, opts);
    for id in doc.ids() {
        if let Some(e) = fixture::own_failure(&ev, id) {
            println!("== {what} FAILED {id:?} {:?}", e.kind);
        }
    }
    let report = editor_core::run_checks(
        doc,
        &ev,
        &editor_core::ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap();
    println!("== {what}: {} findings", report.findings.len());
    for f in &report.findings {
        println!("  [{:?}] {f}", f.subject);
        if let editor_core::CheckEvidence::UnprovenCoincidence { row, .. } = &f.evidence
            && let editor_core::FindingSubject::Node(node) = f.subject
        {
            let row = [(**row).clone()];
            let r = caught(|| {
                format!(
                    "{:?}",
                    editor_core::coincide::prove(
                        doc,
                        &[(node, &row[..])],
                        opts.resolver.as_ref(),
                        Tol::witness(),
                        &editor_core::Stop::default(),
                    )
                )
            });
            println!(
                "    proof: {}",
                r.unwrap_or_else(|e| e)
                    .chars()
                    .take(400)
                    .collect::<String>()
            );
        }
    }
}

#[test]
fn in_a_part_and_in_a_family() {
    let product = |doc: ProfileDoc, id, port| {
        doc.apply(
            &editor_core::DocEdit::SetProduct {
                product: Some(Operand::Output { node: id, port }),
            },
            Tol::witness(),
        )
        .unwrap()
        .doc
    };
    let plain = editor_core::EvalOptions::default();
    let (doc, _, asm) = assembled(
        "cavity",
        &[([0.0; 3], [4.0; 3]), ([0.5, 1.0, 1.0], [2.5, 3.0, 3.0])],
    );
    let (doc, s) = shell_of(doc, asm, 0.5);
    sentences("a shell's area touch", &product(doc, s, 0), &plain);

    let bars = [
        ([-2.0, -0.5, 0.0], [2.0, 0.5, 1.0]),
        ([-0.5, -2.0, 0.25], [0.5, 2.0, 1.25]),
    ];
    let (doc, ids, asm) = assembled("a part with a split inside", &bars);
    let (doc, cut) = split_at(doc, asm, ids[0], [0.5, 0.5, 0.5], [1.0, 1.0, 0.0]);
    let part = product(doc.clone(), cut, 0);
    sentences("a split's line touch", &part, &plain);
    let doc_ref = editor_core::DocRef {
        id: part.id(),
        pin: editor_core::content_pin(&part, Tol::witness()).unwrap(),
    };
    let opts = editor_core::EvalOptions {
        resolver: Some(std::sync::Arc::new(Parts([(part.id(), part)].into()))),
        ..Default::default()
    };
    let host = ProfileDoc::empty_derived("host", Tol::witness());
    let (host, _) = insert(host, fixture::mated_instance(doc_ref));
    sentences("a part holding the split, instanced", &host, &opts);

    // Each member of a row of the crossed bars split along its own line.
    let (doc, ids, asm) = assembled("a family split", &bars);
    let (doc, _, row) = fixture::row(doc, asm, ("k", 2), editor_core::TargetAxis::X, 6.0);
    let tool = fixture::plane_on_frame(&doc, ids[0], [0.5, 0.5, 0.5], [1.0, 1.0, 0.0]);
    let target = fixture::member_here(&doc, row.into());
    let r = caught(|| {
        let (doc, cut) = insert(doc.clone(), Node::Split { target, tool });
        let doc = fixture::yielded(doc, cut);
        let above = doc.output(cut, 0).unwrap();
        let (doc, all) = insert(
            doc,
            Node::Assemble {
                members: Bodies::Spelled(vec![editor_core::Spell::all(BodyRead::plain(
                    Operand::Var(above),
                ))]),
            },
        );
        sentences("each member split", &product(doc, all, 0), &plain);
    });
    println!("{r:?}");
}

/// Pieces with cavities, split and shelled beside a bar through them: the
/// solids built, what the checks say, and nothing said of a pair the `⊔`
/// decided.
#[test]
fn hollow_pieces_trace_to_their_own_solids() {
    let (doc, ids, _) = assembled(
        "hollow",
        &[
            ([0.0; 3], [4.0; 3]),
            ([1.0; 3], [3.0; 3]),
            ([-1.0, 1.5, 1.5], [5.0, 2.5, 2.5]),
        ],
    );
    let (doc, hollow) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Output {
                node: ids[0],
                port: 0,
            }),
            tool: Bodies::spelled(vec![ids[1].into()]),
        },
    );
    let (alone, s) = shell_of(doc.clone(), hollow, 0.25);
    show("a hollow block shelled alone", &alone, s, &[0]);
    let (doc, asm) = assemble(doc, &[hollow, ids[2]]);
    show("hollow ⊔ bar", &doc, asm, &[0]);
    let mut bad = Vec::new();
    for (o, n) in [
        ([2.0, 2.0, 2.0], [0.0, 0.0, 1.0]),
        ([0.5, 2.0, 2.0], [1.0, 0.0, 0.0]),
        ([2.0, 2.0, 1.0], [0.0, 0.0, 1.0]),
        ([2.0, 1.5, 1.5], [0.0, 1.0, 1.0]),
    ] {
        let (d, cut) = split_at(doc.clone(), asm, ids[0], o, n);
        show(&format!("hollow ⊔ bar split {o:?} {n:?}"), &d, cut, &[0, 1]);
        for port in 0..2 {
            let inside: Vec<_> = caught(|| said(&d, cut, port))
                .unwrap_or_else(|e| vec![format!("InsideArrival {e}")])
                .into_iter()
                .filter(|l| l.contains("InsideArrival") || l.contains("NoLane"))
                .collect();
            if !inside.is_empty() {
                bad.push(format!("{o:?} {n:?} port {port}: {inside:#?}"));
            }
        }
    }
    let (d, s) = shell_of(doc, asm, 0.25);
    show("hollow ⊔ bar shelled", &d, s, &[0]);
    assert!(bad.is_empty(), "{bad:#?}");
}
