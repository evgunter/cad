//! Reviewer probe: an oracle that reads no name. It tracks each face,
//! edge and vertex by where it lies, edits the recipe upstream, and
//! compares what each selection resolves to.
#![allow(clippy::all, clippy::pedantic, dead_code, unused_imports)]

use super::*;

#[derive(Clone, Debug)]
enum Step {
    Hole(f64, f64),
    /// bar through, x range, y range
    Bar((f64, f64), (f64, f64)),
    /// bar from z=0.25 up
    Top((f64, f64), (f64, f64)),
    Fillet(usize),
    Chamfer(usize),
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[self.below(xs.len() as u64) as usize]
    }
}

fn cutting(rng: &mut Rng) -> Step {
    let xs = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0];
    let x0: f64 = rng.pick(&xs);
    let w = rng.pick(&[0.5, 1.0, 1.5, 3.0]);
    let x = (x0, x0 + w);
    match rng.below(9) {
        0 => Step::Hole(x0, rng.pick(&[1.0, 2.0, 3.0])),
        1 => Step::Bar(x, (-1.0, 1.0)),
        2 => Step::Bar(x, (3.0, 5.0)),
        3 => Step::Top(x, (-1.0, 5.0)),
        4 => Step::Top(x, (-1.0, 1.5)),
        5 => Step::Top(x, (1.0, 3.0)),
        6 => Step::Bar((-1.0, x0.min(4.0)), (-1.0, rng.pick(&[1.0, 2.0]))),
        7 => Step::Bar((x0.max(8.0), 13.0), (-1.0, 5.0)),
        _ => Step::Top((x0.max(7.0), 13.0), (-1.0, rng.pick(&[1.0, 5.0]))),
    }
}

fn any_step(rng: &mut Rng) -> Step {
    match rng.below(10) {
        0 | 1 => Step::Fillet(rng.below(64) as usize),
        2 => Step::Chamfer(rng.below(64) as usize),
        _ => cutting(rng),
    }
}

#[derive(Clone, Debug)]
struct Geo {
    kind: EntityKind,
    pts: Vec<P3>,
    straight: bool,
}

impl Geo {
    fn fixed(&self) -> [Option<i64>; 3] {
        let mut out = [None; 3];
        for (a, slot) in out.iter_mut().enumerate() {
            let c0 = self.pts[0][a];
            if self.pts.iter().all(|p| (p[a] - c0).abs() < 1e-7) {
                *slot = Some((c0 * 1e6).round() as i64);
            }
        }
        out
    }
    fn bbox(&self) -> ([f64; 3], [f64; 3]) {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for p in &self.pts {
            for a in 0..3 {
                lo[a] = lo[a].min(p[a]);
                hi[a] = hi[a].max(p[a]);
            }
        }
        (lo, hi)
    }
    /// Whether the two boxes share more than a boundary, in every axis
    /// where either has extent.
    fn overlaps(&self, other: &Geo) -> bool {
        let (a, b) = (self.bbox(), other.bbox());
        (0..3).all(|k| {
            let lo = a.0[k].max(b.0[k]);
            let hi = a.1[k].min(b.1[k]);
            let flat = (a.1[k] - a.0[k]).abs() < 1e-7 && (b.1[k] - b.0[k]).abs() < 1e-7;
            if flat {
                (lo - hi).abs() < 1e-7
            } else {
                hi - lo > 1e-7
            }
        })
    }
    fn within(&self, other: &Geo) -> bool {
        let (a, b) = (self.bbox(), other.bbox());
        (0..3).all(|k| a.0[k] >= b.0[k] - 1e-7 && a.1[k] <= b.1[k] + 1e-7)
    }
}

fn geo(ev: &Evaluation<f64>, node: RecipeNodeId, key: EntityKey) -> Option<Geo> {
    let body = fixture::in_space(ev.value(node)?.payload.one_body()??);
    let at = |v| {
        let p: Point3<f64> = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        [p.x, p.y, p.z]
    };
    match key {
        EntityKey::Edge(e) => {
            let curve = body.get_curve_geom(body.get_edge(e)?.curve)?;
            let straight = matches!(curve.certified()?.carrier(), topo::Curve3::Line(..));
            let (a, b) = body.edge_vertices(e)?;
            Some(Geo {
                kind: EntityKind::Edge,
                pts: vec![at(a), at(b)],
                straight,
            })
        }
        EntityKey::Face(f) => {
            let pts: Vec<P3> = fixture::face_vertices(&body, f)
                .into_iter()
                .map(at)
                .collect();
            if pts.is_empty() {
                return None;
            }
            Some(Geo {
                kind: EntityKind::Face,
                pts,
                straight: false,
            })
        }
        EntityKey::Vertex(v) => Some(Geo {
            kind: EntityKind::Vertex,
            pts: vec![at(v)],
            straight: true,
        }),
        _ => None,
    }
}

struct Chain {
    run: Run,
    /// the built ops, in order, each with its step
    ops: Vec<(RecipeNodeId, Step)>,
}

fn straight_edges(ev: &Evaluation<f64>, node: RecipeNodeId) -> Vec<StableName> {
    let Some(table) = ev.table_at(node) else {
        return Vec::new();
    };
    table
        .iter()
        .filter(|(n, _)| n.kind == EntityKind::Edge)
        .filter_map(|(n, e)| match e {
            Entry::Unique(r) => {
                let g = geo(ev, node, r.key)?;
                let d: f64 = (0..3).map(|a| (g.pts[0][a] - g.pts[1][a]).powi(2)).sum();
                (g.straight && d > 0.3).then(|| n.clone())
            }
            Entry::Tied(_) => None,
        })
        .collect()
}

impl Chain {
    /// Puts `step` on `from`; `None` where it does not build.
    fn put(run: &mut Run, from: RecipeNodeId, step: &Step) -> Option<RecipeNodeId> {
        let saved = run.clone();
        run.end = from;
        let id = match step {
            Step::Hole(x, y) => {
                let t = run.tool(*x, *y, 0.2);
                run.cut(&[t])
            }
            Step::Bar(x, y) => {
                let t = run.bar(*x, *y);
                run.cut(&[t])
            }
            Step::Top(x, y) => {
                let t = run.bar_from(*x, *y, 0.25);
                run.cut(&[t])
            }
            Step::Fillet(i) | Step::Chamfer(i) => {
                let ev = eval(&run.doc);
                let edges = straight_edges(&ev, from);
                if edges.is_empty() {
                    *run = saved;
                    return None;
                }
                let edge = edges[i % edges.len()].clone();
                let selection = Operand::select(from, vec![edge]);
                let node = if matches!(step, Step::Fillet(_)) {
                    Node::Fillet {
                        radius: len(R),
                        selection,
                    }
                } else {
                    Node::Chamfer {
                        distance: len(R),
                        selection,
                    }
                };
                run.end = run.insert(node);
                run.end
            }
        };
        let ev = eval(&run.doc);
        if ev.stand(id).is_ok() && ev.table_at(id).is_some() {
            Some(id)
        } else {
            *run = saved;
            None
        }
    }

    fn build(seed: u64, n: usize) -> Self {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut run = Run::plate();
        let mut ops = Vec::new();
        let mut tries = 0;
        while ops.len() < n && tries < 3 * n {
            tries += 1;
            let step = if ops.len() + 1 == n {
                cutting(&mut rng)
            } else {
                any_step(&mut rng)
            };
            let from = ops.last().map_or(run.plate, |(id, _)| *id);
            if let Some(id) = Self::put(&mut run, from, &step) {
                ops.push((id, step));
            }
        }
        Self { run, ops }
    }

    /// Re-points op `i` to read `from`.
    fn repoint(&mut self, i: usize, from: RecipeNodeId) {
        let (id, step) = self.ops[i].clone();
        match step {
            Step::Fillet(_) | Step::Chamfer(_) => {
                let names = match self.run.doc.node(id) {
                    Some(Node::Fillet { selection, .. } | Node::Chamfer { selection, .. }) => {
                        let sel = self.run.doc.selection(*selection).expect("a selection");
                        sel.names.clone()
                    }
                    other => panic!("{other:?}"),
                };
                self.run.apply(&DocEdit::SetParam {
                    node: id,
                    slot: SlotId::Operand(OperandSlot::Selection),
                    value: SlotValue::Read(Operand::select(from, names)),
                    fresh: Vec::new(),
                });
            }
            _ => self.run.repoint(id, from),
        }
    }

    fn below(&self, i: usize) -> RecipeNodeId {
        if i == 0 {
            self.run.plate
        } else {
            self.ops[i - 1].0
        }
    }
}

/// Every unique name of `node`'s table with where its entity lies.
fn census(ev: &Evaluation<f64>, node: RecipeNodeId) -> Vec<(StableName, Geo)> {
    let Some(table) = ev.table_at(node) else {
        return Vec::new();
    };
    table
        .iter()
        .filter_map(|(n, e)| match e {
            Entry::Unique(r) => Some((n.clone(), geo(ev, node, r.key)?)),
            Entry::Tied(_) => None,
        })
        .collect()
}

fn resolved(run: &Run, ev: &Evaluation<f64>, node: RecipeNodeId, name: &StableName) -> Option<Geo> {
    let ctx = RunCtx {
        doc: &run.doc,
        eval: ev,
    };
    match resolve(ctx, out(&run.doc, node), name) {
        Ok(Resolution::Resolved(at)) => geo(ev, node, at.entity.key),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Insert,
    Delete,
    Swap,
}

#[derive(Default, Debug)]
struct Tally {
    chains: usize,
    edits: usize,
    broke: usize,
    asked: usize,
    held: usize,
    refused: usize,
    flagged: usize,
    among: usize,
    chain_pairs: usize,
}

/// Along the chain: a name that two consecutive tables both hold lies on
/// one carrier in both and overlaps; and what `denotes` answers for a name
/// of the table below that is no row above overlaps it too.
fn along(what: &str, c: &Chain, ev: &Evaluation<f64>, tally: &mut Tally, out_: &mut Vec<String>) {
    for i in 0..c.ops.len() {
        let (lo, hi) = (c.below(i), c.ops[i].0);
        let Some(table) = ev.table_at(hi) else {
            continue;
        };
        let cut = !matches!(c.ops[i].1, Step::Fillet(_) | Step::Chamfer(_));
        for (name, was) in census(ev, lo) {
            if name.kind == EntityKind::Body {
                continue;
            }
            let Some(Entry::Unique(r)) = table.denotes(&name) else {
                continue;
            };
            let Some(now) = geo(ev, hi, r.key) else {
                continue;
            };
            tally.chain_pairs += 1;
            let same_carrier = was
                .fixed()
                .iter()
                .zip(now.fixed())
                .all(|(a, b)| a.is_none() || *a == b);
            let ok = if cut {
                same_carrier && now.overlaps(&was) && now.within(&was)
            } else {
                // a blend moves ends; the carrier of a straight edge or flat face stays
                (was.kind == EntityKind::Vertex || same_carrier)
                    && (was.kind == EntityKind::Vertex || now.overlaps(&was))
            };
            if !ok {
                out_.push(format!(
                    "ALONG {what} op {i} {:?}: {name}\n   was {:?}\n   now {:?}",
                    c.ops[i].1, was.pts, now.pts
                ));
            }
        }
    }
}

fn probe(seed: u64, n: usize, tally: &mut Tally, flags: &mut Vec<String>) {
    let chain = Chain::build(seed, n);
    if chain.ops.len() < 3 {
        return;
    }
    tally.chains += 1;
    let last = chain.ops.last().unwrap().0;
    let before = eval(&chain.run.doc);
    let picked = census(&before, last);
    let what = format!(
        "seed {seed}: {:?}",
        chain.ops.iter().map(|(_, s)| s.clone()).collect::<Vec<_>>()
    );
    along(&what, &chain, &before, tally, flags);
    let mut rng = Rng(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
    let m = chain.ops.len() - 1; // positions below the last
    for kind in [
        Kind::Insert,
        Kind::Insert,
        Kind::Delete,
        Kind::Delete,
        Kind::Swap,
    ] {
        let mut c = Chain {
            run: chain.run.clone(),
            ops: chain.ops.clone(),
        };
        let i = rng.below(m as u64) as usize;
        let said;
        match kind {
            Kind::Insert => {
                let step = cutting(&mut rng);
                let from = c.below(i);
                let Some(new) = Chain::put(&mut c.run, from, &step) else {
                    continue;
                };
                c.repoint(i, new);
                said = format!("insert {step:?} before op {i}");
            }
            Kind::Delete => {
                if matches!(c.ops[i].1, Step::Fillet(_) | Step::Chamfer(_)) {
                    continue;
                }
                let from = c.below(i);
                c.repoint(i + 1, from);
                said = format!("delete op {i}");
            }
            Kind::Swap => {
                if i + 1 >= m {
                    continue;
                }
                let (a, b) = (c.ops[i].0, c.ops[i + 1].0);
                let from = c.below(i);
                c.repoint(i + 1, from);
                c.repoint(i, b);
                c.repoint(i + 2, a);
                said = format!("swap ops {i} and {}", i + 1);
            }
        }
        tally.edits += 1;
        let ev = eval(&c.run.doc);
        if ev.table_at(last).is_none() {
            tally.broke += 1;
            continue;
        }
        let now_all = census(&ev, last);
        for (name, was) in &picked {
            if name.kind == EntityKind::Body {
                continue;
            }
            tally.asked += 1;
            let Some(now) = resolved(&c.run, &ev, last, name) else {
                tally.refused += 1;
                continue;
            };
            tally.held += 1;
            let same_carrier = was.fixed() == now.fixed()
                || (was.kind != EntityKind::Vertex
                    && was
                        .fixed()
                        .iter()
                        .zip(now.fixed())
                        .filter(|(a, _)| a.is_some())
                        .all(|(a, b)| *a == b)
                    && was.fixed().iter().any(Option::is_some));
            let fine = match (kind, was.kind) {
                (_, EntityKind::Vertex) => was.fixed() == now.fixed(),
                (Kind::Insert, _) => same_carrier && now.overlaps(was) && now.within(was),
                (Kind::Delete, _) => same_carrier && now.overlaps(was) && was.within(&now),
                (Kind::Swap, _) => same_carrier && now.overlaps(was),
            };
            // how many straight edges of the new end lie on the old one
            let among = if was.kind == EntityKind::Edge && was.straight {
                now_all
                    .iter()
                    .filter(|(_, g)| {
                        g.kind == EntityKind::Edge
                            && g.straight
                            && g.fixed() == was.fixed()
                            && g.overlaps(was)
                    })
                    .count()
            } else {
                1
            };
            if !fine {
                tally.flagged += 1;
                flags.push(format!(
                    "FLAG {what}\n  {said}: {name}\n   was {:?}\n   now {:?}",
                    was.pts, now.pts
                ));
            } else if among > 1 {
                tally.among += 1;
                flags.push(format!(
                    "AMONG({among}) {what}\n  {said}: {name}\n   was {:?}\n   now {:?}",
                    was.pts, now.pts
                ));
            }
        }
    }
}

#[test]
fn r2_oracle_over_random_chains() {
    let lo: u64 = std::env::var("R2_LO")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let hi: u64 = std::env::var("R2_HI")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(6);
    let n: usize = std::env::var("R2_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(5);
    let mut tally = Tally::default();
    let mut flags = Vec::new();
    for seed in lo..hi {
        let before = flags.len();
        probe(seed, n, &mut tally, &mut flags);
        for f in &flags[before..] {
            println!("{f}");
        }
        println!("-- seed {seed} done: {tally:?}");
    }
    println!("TALLY {tally:?}");
    assert!(flags.is_empty(), "{} flags", flags.len());
}

fn read(n: RecipeNodeId) -> BodyRead<editor_core::Formula> {
    BodyRead::plain(Operand::Node(n))
}

fn line_geo(
    ev: &Evaluation<f64>,
    var: editor_core::VarId,
    e: editor_core::names::EntityRef,
) -> String {
    let body = match ev.read_body(var, e.body) {
        Ok(Ok(body)) => body,
        _ => match ev.read_body(var, 0) {
            Ok(Ok(body)) => body,
            other => return format!("no body {:?} ({:?})", e.body, other.map(|r| r.map(|_| ()))),
        },
    };
    let body = fixture::in_space(body);
    let EntityKey::Edge(k) = e.key else {
        return "not an edge".into();
    };
    let Some((a, b)) = body.edge_vertices(k) else {
        return "no ends".into();
    };
    let at = |v| {
        let p: Point3<f64> = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        [p.x, p.y, p.z]
    };
    format!("{:?}..{:?}", at(a), at(b))
}

/// F1: past a union there is no record, and the line answers.
#[test]
fn r2_the_line_past_a_union() {
    for blend_first in [true, false] {
        let mut run = Run::plate();
        let edge = run.of_plate(EntityKind::Edge, FRONT_LEFT);
        if blend_first {
            run.fillet(&edge);
        }
        let corner = run.tool(L, 0.0, 0.3);
        run.cut(&[corner]);
        let across = run.tool(6.0, 0.0, 0.3);
        run.cut(&[across]);
        if !blend_first {
            run.fillet(&edge);
        }
        let far = run.tool(9.0, 0.0, 0.3);
        let near = run.tool(3.0, 0.0, 0.3);
        run.cut(&[far, near]);
        let end = run.end;
        let (doc, other) = block(run.doc.clone(), (20.0, 22.0), (0.0, 1.0), H);
        let (doc, other) = fixture::slid(doc, run.space, other, [0.0, 0.0, 0.0]);
        run.doc = doc;
        let u = run.insert(Node::Union {
            members: Bodies::spelled(vec![read(end), read(other)]),
        });
        let ev = eval(&run.doc);
        assert!(ev.stand(u).is_ok(), "{:?}", ev.node_error(u));
        let end_var = out(&run.doc, end);
        let u_var = out(&run.doc, u);
        let t_end = ev.table_at(end).unwrap();
        let t_u = ev.table_at(u).unwrap();
        for s in t_end.shortened() {
            let wrapped = editor_core::carried(u, end_var, s.name.clone());
            let at_u = t_u.denotes(&wrapped);
            let ctx = RunCtx {
                doc: &run.doc,
                eval: &ev,
            };
            let res = resolve(ctx, u_var, &wrapped);
            let res = match res {
                Ok(Resolution::Resolved(r)) => {
                    format!("RESOLVED {}", line_geo(&ev, u_var, r.entity))
                }
                Ok(Resolution::Failed(f)) => format!(
                    "failed {:?} offers {}",
                    std::mem::discriminant(&f.error),
                    f.offers.len()
                ),
                other => format!("{other:?}"),
            };
            println!(
                "blend_first {blend_first}: {}\n   record {:?} line {:?} on_line {} stretches {:?} longer {}\n   at the union: {} ({})",
                s.name,
                s.by_record.map(|e| line_geo(&ev, end_var, e)),
                s.by_line.map(|e| line_geo(&ev, end_var, e)),
                s.on_line,
                s.stretches
                    .iter()
                    .map(|e| line_geo(&ev, end_var, *e))
                    .collect::<Vec<_>>(),
                s.in_a_longer,
                res,
                at_u.is_some(),
            );
        }
    }
}

/// F2: a split through one of two stretches of an edge.
#[test]
fn r2_a_split_through_one_of_two_stretches() {
    let mut run = Run::plate();
    let edge = run.of_plate(EntityKind::Edge, TOP_FRONT);
    let notch = run.bar((5.0, 6.0), (-1.0, 1.0));
    let cut = run.cut(&[notch]);
    let ev = eval(&run.doc);
    assert_eq!(
        denotes(&run, &ev, cut, &edge),
        None,
        "divided: refuses at the cut"
    );
    for x in [9.0, 5.5, 3.0] {
        let tool = fixture::plane_on(&run.doc, cut, [x, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let mut r = run.clone();
        let split = r.insert(Node::Split {
            target: read(cut),
            tool,
        });
        let ev = eval(&r.doc);
        assert!(ev.stand(split).is_ok(), "{:?}", ev.node_error(split));
        for half in [editor_core::SplitHalf::Above, editor_core::SplitHalf::Below] {
            let var = r.doc.output(split, half.port()).unwrap();
            let table = ev.table(var).unwrap();
            let ctx = RunCtx {
                doc: &r.doc,
                eval: &ev,
            };
            let res = match resolve(ctx, var, &edge) {
                Ok(Resolution::Resolved(at)) => format!(
                    "RESOLVED {} named {:?}",
                    line_geo(&ev, var, at.entity),
                    table.name_of(&at.entity).map(|n| n.to_string())
                ),
                Ok(Resolution::Failed(f)) => format!("failed, {} offers", f.offers.len()),
                other => format!("{other:?}"),
            };
            let on: Vec<String> = table
                .iter()
                .filter(|(n, _)| n.kind == EntityKind::Edge)
                .filter_map(|(_, e)| match e {
                    Entry::Unique(r) => {
                        let g = line_geo(&ev, var, *r);
                        (g.contains(", 0.0, 0.5]..") && g.ends_with(", 0.0, 0.5]")).then_some(g)
                    }
                    _ => None,
                })
                .collect();
            println!("split at x={x} {half:?}: the top front edge -> {res}; on its line: {on:?}");
        }
    }
}

/// What a person is told when a selection refuses, after an edit upstream.
#[test]
fn r2_what_is_said_when_a_selection_refuses() {
    let (mut run, cuts) = Run::holes(4);
    let last = cuts[3];
    let before = eval(&run.doc);
    let front = one_on(&before, last, EntityKind::Edge, TOP_FRONT);
    let left = one_on(&before, last, EntityKind::Face, LEFT);
    let up = one_on(&before, last, EntityKind::Edge, FRONT_LEFT);
    let fillet = run.fillet(&front);
    let prior_run = run.clone();
    let prior = eval(&prior_run.doc);
    // A notch put in before the third cut divides the front edge; a bite
    // takes the left face and the upright edge.
    for (what, bar) in [
        ("notch", ((5.0, 6.0), (-1.0, 1.0))),
        ("bite", ((-1.0, 0.5), (-1.0, 5.0))),
    ] {
        let mut r = prior_run.clone();
        let tool = r.bar(bar.0, bar.1);
        let new = r.cut_of(cuts[1], &[tool]);
        r.repoint(cuts[2], new);
        let ev = eval(&r.doc);
        println!(
            "== {what}: the new cut is {new:?}, cuts {cuts:?}, fillet {fillet:?}: fillet stands {}",
            ev.stand(fillet).is_ok()
        );
        if let Some(e) = ev.node_error(fillet) {
            println!(
                "   fillet error: {}",
                editor_core::spoken_by(&e.kind, &r.doc)
            );
        }
        for (label, name) in [
            ("front edge", &front),
            ("left face", &left),
            ("upright", &up),
        ] {
            let new_ctx = RunCtx {
                doc: &r.doc,
                eval: &ev,
            };
            let prior_ctx = RunCtx {
                doc: &prior_run.doc,
                eval: &prior,
            };
            let res = editor_core::resolve::resolve_with_prior(
                new_ctx,
                prior_ctx,
                out(&r.doc, last),
                name,
            )
            .unwrap();
            match res {
                Resolution::Resolved(at) => println!(
                    "   {label}: resolved {:?}",
                    geo(&ev, last, at.entity.key).map(|g| g.pts)
                ),
                Resolution::Failed(f) => {
                    println!("   {label}: {}", editor_core::spoken_by(&f.error, &r.doc));
                    println!("      raw: {:?}", f.error);
                    for o in &f.offers {
                        let g = resolved(&r, &ev, last, o).map(|g| g.pts);
                        println!("      offer {o} -> {g:?}");
                    }
                }
                other => println!("   {label}: {other:?}"),
            }
        }
    }
}

/// A name as a document saved before this holds it: wrapped by the cut, or
/// by the fillet.
#[test]
fn r2_a_wrapped_name_of_an_older_document() {
    let (mut run, cuts) = Run::holes(2);
    let last = cuts[1];
    let ev = eval(&run.doc);
    let front = one_on(&ev, last, EntityKind::Edge, TOP_FRONT);
    let left = one_on(&ev, last, EntityKind::Face, LEFT);
    let fillet = run.fillet(&one_on(&ev, last, EntityKind::Edge, TOP_BACK));
    let ev = eval(&run.doc);
    for (what, name) in [("edge", &front), ("face", &left)] {
        // as the second cut wrapped the first's, which wrapped the plate's
        let once = editor_core::carried(cuts[0], out(&run.doc, run.plate), name.clone());
        let twice = editor_core::carried(cuts[1], out(&run.doc, cuts[0]), once.clone());
        let thrice = editor_core::carried(fillet, out(&run.doc, cuts[1]), twice.clone());
        for (at, old) in [
            (cuts[0], &once),
            (last, &twice),
            (fillet, &thrice),
            (fillet, &twice),
            (fillet, &once),
        ] {
            let ctx = RunCtx {
                doc: &run.doc,
                eval: &ev,
            };
            match resolve(ctx, out(&run.doc, at), old).unwrap() {
                Resolution::Resolved(r) => println!(
                    "OLD {what} at {at:?}: RESOLVED {:?}",
                    geo(&ev, at, r.entity.key).map(|g| g.pts)
                ),
                Resolution::Failed(f) => println!(
                    "old {what} at {at:?}: {} | offers {}",
                    editor_core::spoken_by(&f.error, &run.doc),
                    f.offers.len()
                ),
                other => println!("old {what} at {at:?}: {other:?}"),
            }
        }
    }
    // the fillet of an old document selects the wrapped name
    let mut old = run.clone();
    let wrapped = editor_core::carried(
        cuts[1],
        out(&run.doc, cuts[0]),
        editor_core::carried(cuts[0], out(&run.doc, run.plate), front.clone()),
    );
    old.end = last;
    let f = old.fillet(&wrapped);
    let ev = eval(&old.doc);
    println!(
        "a fillet of the wrapped name stands: {}; {}",
        ev.stand(f).is_ok(),
        ev.node_error(f)
            .map(|e| editor_core::spoken_by(&e.kind, &old.doc).to_string())
            .unwrap_or_default()
    );
}

fn all_unique(what: &str, ev: &Evaluation<f64>, node: RecipeNodeId) {
    match ev.table_at(node) {
        None => println!(
            "{what}: no table: {:?}",
            ev.node_error(node).map(|e| format!("{:?}", e.kind))
        ),
        Some(t) => {
            let tied: Vec<String> = t
                .iter()
                .filter(|(_, e)| !matches!(e, Entry::Unique(_)))
                .map(|(n, _)| n.to_string())
                .collect();
            println!(
                "{what}: {} rows, {} tied {:?}",
                t.iter().count(),
                tied.len(),
                tied.iter().take(3).collect::<Vec<_>>()
            );
        }
    }
}

/// Recipes that could put two entities under one name.
#[test]
fn r2_recipes_that_could_collide() {
    // one tool listed twice in one cut
    let mut run = Run::plate();
    let t = run.bar((5.0, 6.0), (-1.0, 1.0));
    let c = run.cut(&[t, t]);
    let ev = eval(&run.doc);
    all_unique("one tool twice in one list", &ev, c);
    // a body cut by a cut of its own copy, then cut by the copy again
    let mut run = Run::plate();
    let (doc, copy) = fixture::slid(run.doc.clone(), run.plate, run.plate, [3.0, 1.0, 0.25]);
    run.doc = doc;
    let hole = run.tool(5.0, 2.0, 0.2);
    let cut_copy = run.cut_of(copy, &[hole]);
    let d = run.cut_of(run.plate, &[cut_copy]);
    let e = run.cut_of(d, &[copy]);
    let f = run.cut_of(e, &[cut_copy, copy, hole]);
    let ev = eval(&run.doc);
    for (w, n) in [
        ("plate - (copy - hole)", d),
        ("... - copy", e),
        ("... - [cut, copy, hole]", f),
    ] {
        all_unique(w, &ev, n);
    }
    println!(
        "asked {}",
        every_name_is_its_makers("cuts of cuts", &run.doc, &ev)
    );
    // the cut is its own tool's body: plate - cut(plate)
    let mut run = Run::plate();
    let hole = run.tool(5.0, 2.0, 0.2);
    let holed = run.cut(&[hole]);
    let (doc, moved) = fixture::slid(run.doc.clone(), run.plate, holed, [0.5, 0.5, 0.25]);
    run.doc = doc;
    let g = run.cut_of(holed, &[moved]);
    let h = run.cut_of(g, &[moved]);
    let ev = eval(&run.doc);
    all_unique("holed - moved(holed)", &ev, g);
    all_unique("... - moved(holed) again", &ev, h);
    println!(
        "asked {}",
        every_name_is_its_makers("a cut by its own copy", &run.doc, &ev)
    );
    // two cuts of one plate, united and intersected
    let mut run = Run::plate();
    let a = run.bar((2.0, 3.0), (-1.0, 1.0));
    let b = run.bar((8.0, 9.0), (-1.0, 1.0));
    let ca = run.cut_of(run.plate, &[a]);
    let cb = run.cut_of(run.plate, &[b]);
    let u = run.insert(Node::Union {
        members: Bodies::spelled(vec![read(ca), read(cb)]),
    });
    let i = run.insert(Node::Intersect {
        members: Bodies::spelled(vec![read(ca), read(cb)]),
    });
    let again = run.cut_of(i, &[a]);
    let ev = eval(&run.doc);
    all_unique("union of two cuts of one plate", &ev, u);
    all_unique("intersect of two cuts of one plate", &ev, i);
    all_unique("the intersect cut again by the first tool", &ev, again);
}

fn said(
    run: &Run,
    ev: &Evaluation<f64>,
    prior: (&Run, &Evaluation<f64>),
    at: RecipeNodeId,
    name: &StableName,
) -> String {
    let new_ctx = RunCtx {
        doc: &run.doc,
        eval: ev,
    };
    let prior_ctx = RunCtx {
        doc: &prior.0.doc,
        eval: prior.1,
    };
    let var = out(&run.doc, at);
    match editor_core::resolve::resolve_with_prior(new_ctx, prior_ctx, var, name) {
        Ok(Resolution::Resolved(r)) => format!("RESOLVED {}", line_geo(ev, var, r.entity)),
        Ok(Resolution::Failed(f)) => format!(
            "refused: {} | offers {:?}",
            editor_core::spoken_by(&f.error, &run.doc),
            f.offers
                .iter()
                .map(|o| resolved(run, ev, at, o).map(|g| g.pts))
                .collect::<Vec<_>>()
        ),
        other => format!("{other:?}"),
    }
}

/// F1b: a whole edge's selection at a union; upstream, a notch divides the
/// edge and a fillet then takes one of its two stretches off its line.
#[test]
fn r2_a_selection_at_a_union_after_one_stretch_is_blended() {
    let mut run = Run::plate();
    let hole = run.tool(9.0, 2.0, 0.2);
    let c = run.cut(&[hole]);
    let (doc, other) = block(run.doc.clone(), (20.0, 22.0), (2.0, 3.0), 0.3);
    let (doc, other) = fixture::slid(doc, run.space, other, [0.0, 0.0, 0.0]);
    run.doc = doc;
    let u = run.insert(Node::Union {
        members: Bodies::spelled(vec![read(c), read(other)]),
    });
    let ev0 = eval(&run.doc);
    let picked = one_on(&ev0, u, EntityKind::Edge, TOP_FRONT);
    let at_cut = one_on(&ev0, c, EntityKind::Edge, TOP_FRONT);
    println!("picked at the union: {picked}");
    let run0 = run.clone();
    // edit 1: a notch before the cut divides the edge
    let notch = run.bar((5.0, 6.0), (-1.0, 1.0));
    let n = run.cut_of(run.plate, &[notch]);
    run.repoint(c, n);
    let ev1 = eval(&run.doc);
    println!(
        "after the notch, at the union: {}",
        said(&run, &ev1, (&run0, &ev0), u, &picked)
    );
    println!(
        "after the notch, at the cut:   {}",
        said(&run, &ev1, (&run0, &ev0), c, &at_cut)
    );
    let run1 = run.clone();
    // edit 2: a fillet of the notch's mouth takes the near stretch off the line
    for (what, on) in [
        ("mouth upright at x=5", On([Some(5.0), Some(0.0), None])),
        ("plate corner upright", FRONT_LEFT),
        ("left top edge", TOP_LEFT),
        ("the near stretch itself", TOP_FRONT),
    ] {
        let mut r = run1.clone();
        let Some(mouth) = named_on(&ev1, n, EntityKind::Edge, on)
            .into_iter()
            .find(|name| {
                let g = resolved(&run1, &ev1, n, name);
                g.is_some_and(|g| g.pts.iter().all(|p| p[0] < 5.5))
            })
        else {
            println!("{what}: no such edge");
            continue;
        };
        r.end = n;
        let f = r.fillet(&mouth);
        r.repoint(c, f);
        let ev2 = eval(&r.doc);
        println!(
            "{what}: fillet stands {} cut stands {} union stands {}",
            ev2.stand(f).is_ok(),
            ev2.stand(c).is_ok(),
            ev2.stand(u).is_ok()
        );
        println!(
            "   at the union: {}",
            said(&r, &ev2, (&run1, &ev1), u, &picked)
        );
        println!(
            "   at the cut:   {}",
            said(&r, &ev2, (&run1, &ev1), c, &at_cut)
        );
        println!(
            "   at the union from the first: {}",
            said(&r, &ev2, (&run0, &ev0), u, &picked)
        );
        if let Some(t) = ev2.table_at(u) {
            let on: Vec<String> = t
                .iter()
                .filter(|(n, _)| n.kind == EntityKind::Edge)
                .filter_map(|(_, e)| match e {
                    Entry::Unique(x) => {
                        let g = line_geo(&ev2, out(&r.doc, u), *x);
                        (g.contains(", 0.0, 0.5]..") && g.ends_with(", 0.0, 0.5]")).then_some(g)
                    }
                    _ => None,
                })
                .collect();
            println!("   on that line at the union: {on:?}");
        }
    }
}

/// Claim 5: two paints on one name, one on the plate and one on the cut;
/// and a paint on the cut under a fillet above it.
#[test]
fn r2_paint_on_two_bodies_under_one_name() {
    let mut run = Run::plate();
    let left = run.of_plate(EntityKind::Face, LEFT);
    let tool = run.tool(3.0, 2.0, 0.2);
    let cut = run.cut(&[tool]);
    let ev = eval(&run.doc);
    let edge = one_on(&ev, cut, EntityKind::Edge, TOP_BACK);
    let fillet = run.fillet(&edge);
    let more = run.tool(7.0, 2.0, 0.2);
    let last = run.cut(&[more]);
    run.apply(&DocEdit::SetAppearance {
        body: out(&run.doc, run.plate),
        name: left.clone(),
        attr: Attr::Color(Rgba8::opaque(1, 2, 3)),
    });
    run.apply(&DocEdit::SetAppearance {
        body: out(&run.doc, cut),
        name: left.clone(),
        attr: Attr::Color(Rgba8::opaque(9, 9, 9)),
    });
    let ev = eval(&run.doc);
    println!(
        "lossless {} losses {:?}",
        ev.appearance.is_lossless(),
        ev.appearance.losses
    );
    for (what, n) in [
        ("plate", run.plate),
        ("cut", cut),
        ("fillet", fillet),
        ("last", last),
    ] {
        println!(
            "  {what}: {:?}",
            ev.appearance
                .resolved
                .get(&n)
                .map(|m| m.values().map(|a| format!("{a:?}")).collect::<Vec<_>>())
        );
    }
    // the same on a placed part
    let (mut run, _own, opts, _) = placed();
    let ev = fixture::run(&run.doc, &opts);
    let left = one_on(&ev, run.plate, EntityKind::Face, LEFT);
    let tool = run.tool(3.0, 2.0, 0.2);
    let cut = run.cut(&[tool]);
    let ev = fixture::run(&run.doc, &opts);
    let left_at_cut = one_on(&ev, cut, EntityKind::Face, LEFT);
    println!("placed: the copy's {left}\n        the cut's  {left_at_cut}");
    run.apply(&DocEdit::SetAppearance {
        body: out(&run.doc, run.plate),
        name: left.clone(),
        attr: Attr::Color(Rgba8::opaque(1, 2, 3)),
    });
    let ev = fixture::run(&run.doc, &opts);
    println!(
        "placed lossless {} : copy {:?} cut {:?}",
        ev.appearance.is_lossless(),
        ev.appearance.resolved.get(&run.plate).map(|m| m.len()),
        ev.appearance.resolved.get(&cut).map(|m| m.len())
    );
    run.apply(&DocEdit::SetAppearance {
        body: out(&run.doc, cut),
        name: left_at_cut.clone(),
        attr: Attr::Color(Rgba8::opaque(9, 9, 9)),
    });
    let ev = fixture::run(&run.doc, &opts);
    println!(
        "placed, cut painted too: lossless {} : copy {:?} cut {:?}",
        ev.appearance.is_lossless(),
        ev.appearance
            .resolved
            .get(&run.plate)
            .map(|m| m.values().map(|a| format!("{a:?}")).collect::<Vec<_>>()),
        ev.appearance
            .resolved
            .get(&cut)
            .map(|m| m.values().map(|a| format!("{a:?}")).collect::<Vec<_>>())
    );
}

fn marks(v: &serde_json::Value, depth: usize, out_: &mut Vec<usize>) {
    match v {
        serde_json::Value::Object(m) => {
            for (k, x) in m {
                let d = if k == "Copy" {
                    out_.push(depth + 1);
                    depth + 1
                } else {
                    depth
                };
                marks(x, d, out_);
            }
        }
        serde_json::Value::Array(a) => a.iter().for_each(|x| marks(x, depth, out_)),
        _ => {}
    }
}

/// Claim 4: the mark where the first operation over a placed part is a
/// fillet, a chamfer or a shell, and a cut follows; and where the copy
/// is cut as one of a list's tools, and as the kept body of a list.
#[test]
fn r2_the_mark_under_a_blend_first() {
    for first in [
        "fillet",
        "chamfer",
        "shell",
        "cut by a list",
        "split then fillet",
    ] {
        let (mut run, own, opts, _) = placed();
        let copy = run.plate;
        let ev = fixture::run(&run.doc, &opts);
        let edge = one_on(&ev, copy, EntityKind::Edge, TOP_BACK);
        let top = one_on(&ev, copy, EntityKind::Face, On([None, None, Some(H)]));
        let a = match first {
            "fillet" => run.fillet(&edge),
            "chamfer" => {
                run.end = run.insert(Node::Chamfer {
                    distance: len(R),
                    selection: Operand::select(run.end, vec![edge.clone()]),
                });
                run.end
            }
            "shell" => {
                run.end = run.insert(Node::Shell {
                    thickness: len(0.1),
                    open: Operand::select(run.end, vec![top.clone()]),
                });
                run.end
            }
            "cut by a list" => {
                let t1 = run.tool(3.0, 2.0, 0.2);
                let t2 = run.tool(5.0, 2.0, 0.2);
                run.cut(&[t1, t2])
            }
            _ => {
                let tool = fixture::plane_on(&run.doc, run.space, [6.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
                let made = run.insert(Node::Split {
                    target: Operand::Node(copy).into(),
                    tool,
                });
                let var = run
                    .doc
                    .output(made, editor_core::SplitHalf::Below.port())
                    .unwrap();
                let ev = fixture::run(&run.doc, &opts);
                let t = ev.table(var).unwrap();
                let e = t
                    .iter()
                    .find(|(n, _)| n.kind == EntityKind::Edge && n.node == own && n.path.len() == 1)
                    .map(|(n, _)| n.clone())
                    .unwrap();
                run.end = run.insert(Node::Fillet {
                    radius: len(R),
                    selection: Operand::select(BodyRead::plain(Operand::Var(var)), vec![e]),
                });
                run.end
            }
        };
        let hole = run.tool(9.0, 2.0, 0.2);
        let b = run.cut(&[hole]);
        let ev = fixture::run(&run.doc, &opts);
        for (what, n) in [("first", a), ("then a cut", b)] {
            let Some(t) = ev.table_at(n) else {
                println!(
                    "{first} / {what}: no table {:?}",
                    ev.node_error(n)
                        .map(|e| editor_core::spoken_by(&e.kind, &run.doc).to_string())
                );
                continue;
            };
            let (mut bare, mut once, mut twice, mut tied, mut other) = (0, 0, 0, 0, 0);
            for (name, entry) in t.iter() {
                if !matches!(entry, Entry::Unique(_)) {
                    tied += 1;
                }
                let v = serde_json::to_value(name).unwrap();
                let mut m = Vec::new();
                marks(&v, 0, &mut m);
                let deepest = m.iter().copied().max().unwrap_or(0);
                if deepest >= 2 {
                    twice += 1;
                    println!("   TWICE {name}");
                } else if name.node == own && !matches!(name.path.first(), Some(RoleSeg::Copy(_))) {
                    bare += 1;
                    if bare < 3 {
                        println!("   BARE {name}");
                    }
                } else if matches!(name.path.first(), Some(RoleSeg::Copy(_))) {
                    if name.node == copy {
                        once += 1
                    } else {
                        other += 1;
                        println!("   OTHER {name}");
                    }
                }
            }
            println!(
                "{first} / {what}: {} rows: bare-of-the-part {bare}, marked once {once}, twice {twice}, by another {other}, tied {tied}",
                t.iter().count()
            );
        }
        println!(
            "{first}: asked {}",
            every_name_is_its_makers(first, &run.doc, &ev)
        );
    }
}

/// A split of the whole plate: what the whole edge's name denotes in each
/// half, and in a half cut again.
#[test]
fn r2_a_split_of_a_whole_edge() {
    let mut run = Run::plate();
    let edge = run.of_plate(EntityKind::Edge, TOP_FRONT);
    let tool = fixture::plane_on(&run.doc, run.plate, [9.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let split = run.insert(Node::Split {
        target: read(run.plate),
        tool,
    });
    let ev = eval(&run.doc);
    for half in [editor_core::SplitHalf::Above, editor_core::SplitHalf::Below] {
        let var = run.doc.output(split, half.port()).unwrap();
        let ctx = RunCtx {
            doc: &run.doc,
            eval: &ev,
        };
        let res = match resolve(ctx, var, &edge) {
            Ok(Resolution::Resolved(at)) => format!("RESOLVED {}", line_geo(&ev, var, at.entity)),
            Ok(Resolution::Failed(f)) => format!("refused, {} offers", f.offers.len()),
            other => format!("{other:?}"),
        };
        println!("whole plate split at x=9 {half:?}: the top front edge -> {res}");
    }
}

/// Claim 4 on a part with closed edges (a hole, so conventional vertices):
/// no name of the copy's table is in the first cut's table unmarked.
#[test]
fn r2_the_mark_on_a_part_with_closed_edges() {
    let pdoc = ProfileDoc::empty_derived("r2-part", Tol::witness());
    let (pdoc, pplate) = block(pdoc, (0.0, L), (0.0, W), H);
    let mut part = Run {
        doc: pdoc,
        plate: pplate,
        space: pplate,
        end: pplate,
    };
    let hole = part.tool(3.0, 2.0, 0.2);
    let holed = part.cut(&[hole]);
    let (doc, stood) = fixture::insert(part.doc.clone(), fixture::stood(holed));
    let doc = doc
        .apply(
            &DocEdit::SetProduct {
                product: Some(Operand::Node(stood)),
            },
            Tol::witness(),
        )
        .expect("applies")
        .doc;
    let mut store = PartStore::new();
    let part_ref = store.insert(doc, Tol::witness());
    let opts = with_resolver(store.clone());
    for between in ["nothing", "a placement", "a mirror"] {
        let host = Run::plate();
        let (doc, stood_host) = fixture::insert(host.doc.clone(), fixture::stood(host.plate));
        let (doc, copy) = fixture::insert(doc, fixture::mated_instance(part_ref.clone()));
        let mut run = Run {
            doc,
            plate: copy,
            space: stood_host,
            end: copy,
        };
        let from = match between {
            "nothing" => copy,
            "a placement" => run.insert(fixture::stood(copy)),
            _ => {
                let plane =
                    fixture::plane_on(&run.doc, run.space, [5.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
                run.insert(Node::Mirror {
                    body: Operand::Node(copy).into(),
                    plane,
                })
            }
        };
        let tool = run.tool(9.0, 2.0, 0.2);
        let cut = run.cut_of(from, &[tool]);
        let more = run.tool(7.0, 3.0, 0.2);
        let again = run.cut(&[more]);
        let ev = fixture::run(&run.doc, &opts);
        let Some(t0) = ev.table_at(from) else {
            println!(
                "{between}: no table below: {:?}",
                ev.node_error(from)
                    .map(|e| editor_core::spoken_by(&e.kind, &run.doc).to_string())
            );
            continue;
        };
        let theirs: BTreeSet<StableName> = t0
            .iter()
            .filter(|(n, _)| n.kind != EntityKind::Body)
            .map(|(n, _)| n.clone())
            .collect();
        for (what, n) in [("the first cut", cut), ("the next", again)] {
            let Some(t) = ev.table_at(n) else {
                println!(
                    "{between} / {what}: no table: {:?}",
                    ev.node_error(n)
                        .map(|e| editor_core::spoken_by(&e.kind, &run.doc).to_string())
                );
                continue;
            };
            let bare: Vec<&StableName> = t
                .iter()
                .map(|(n, _)| n)
                .filter(|n| theirs.contains(*n))
                .collect();
            let marked = t
                .iter()
                .filter(|(n, _)| matches!(n.path.first(), Some(RoleSeg::Copy(_))))
                .count();
            let tied = t
                .iter()
                .filter(|(_, e)| !matches!(e, Entry::Unique(_)))
                .count();
            println!(
                "{between} / {what}: {} rows, {} of the copy's {} names stand unmarked, {marked} marked, {tied} tied",
                t.iter().count(),
                bare.len(),
                theirs.len()
            );
            for b in bare.iter().take(3) {
                println!("    UNMARKED {b}");
            }
        }
    }
}
