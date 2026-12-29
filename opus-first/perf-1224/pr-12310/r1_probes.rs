use crate::blocks::block;
use crate::fixture::resolver::{PartStore, with_resolver};
use crate::fixture::{self, len};
use editor_core::appearance::{Attr, Rgba8};
use editor_core::names::EntityKey;
use editor_core::names::Entry;
use editor_core::*;
use geom_core::Tol;
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};

type Id = RecipeNodeId;
type Rd = BodyRead<Formula>;
fn t() -> Tol {
    Tol::witness()
}
fn read(n: Id) -> Rd {
    BodyRead::plain(Operand::Node(n))
}
fn mem(n: Id, i: u32) -> Rd {
    BodyRead::member(Operand::Node(n), &[i])
}
fn up(doc: ProfileDoc, of: Id, by: f64) -> (ProfileDoc, Id) {
    fixture::copy_of(doc, of, vec![(Coord::slide(TargetAxis::Z), len(by))])
}
fn empty(id: &str) -> ProfileDoc {
    ProfileDoc::empty_derived(id, t())
}
fn producing(doc: &ProfileDoc, at: Id) -> ProfileDoc {
    doc.apply(
        &DocEdit::SetProduct {
            product: Some(Operand::Node(at)),
        },
        t(),
    )
    .expect("product")
    .doc
}
fn asm(doc: ProfileDoc, m: Vec<Rd>) -> (ProfileDoc, Id) {
    fixture::insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(m),
        },
    )
}
fn cut(doc: ProfileDoc, from: Rd, tools: Vec<Rd>) -> (ProfileDoc, Id) {
    fixture::insert(
        doc,
        Node::Subtract {
            from,
            tool: Bodies::spelled(tools),
        },
    )
}
fn meet(doc: ProfileDoc, m: Vec<Rd>) -> (ProfileDoc, Id) {
    fixture::insert(
        doc,
        Node::Intersect {
            members: Bodies::spelled(m),
        },
    )
}
fn bar(doc: ProfileDoc, x: (f64, f64), y: (f64, f64), z0: f64, dz: f64) -> (ProfileDoc, Id) {
    let (doc, b) = block(doc, x, y, dz);
    let (doc, b) = fixture::insert(doc, fixture::stood(b));
    up(doc, b, z0)
}
fn plate(doc: ProfileDoc) -> (ProfileDoc, Id) {
    let (doc, p) = block(doc, (0.0, 12.0), (0.0, 4.0), 0.5);
    fixture::insert(doc, fixture::stood(p))
}

type Geo = (EntityKind, [(f64, f64); 3]);
fn bbox(pts: Vec<[f64; 3]>) -> [(f64, f64); 3] {
    let mut o = [(f64::INFINITY, f64::NEG_INFINITY); 3];
    for p in pts {
        for i in 0..3 {
            o[i].0 = o[i].0.min(p[i]);
            o[i].1 = o[i].1.max(p[i]);
        }
    }
    o
}
/// (unique name -> geometry, ties)
fn table(ev: &Evaluation<f64>, at: Id) -> Option<(BTreeMap<StableName, Geo>, usize)> {
    if ev.stand(at).is_err() {
        return None;
    }
    match &ev.value(at)?.payload {
        ValuePayload::Boolean(BooleanValue::Empty) => return None,
        ValuePayload::Body(_) | ValuePayload::Boolean(_) => {}
        _ => return None,
    }
    let body = catch_unwind(AssertUnwindSafe(|| crate::corpus::body_of(ev, at))).ok()?;
    let p = |v| {
        let q = fixture::point(&body, v);
        [q.x, q.y, q.z]
    };
    let mut out = BTreeMap::new();
    let mut ties = 0;
    for (n, e) in ev.table_at(at)?.iter() {
        if n.kind == EntityKind::Body {
            continue;
        }
        let Entry::Unique(r) = e else {
            ties += 1;
            continue;
        };
        let b = match r.key {
            EntityKey::Face(f) => bbox(
                fixture::face_vertices(&body, f)
                    .into_iter()
                    .map(p)
                    .collect(),
            ),
            EntityKey::Edge(e) => bbox(fixture::ends(&body, e).into_iter().map(p).collect()),
            EntityKey::Vertex(v) => bbox(vec![p(v)]),
            EntityKey::Body => continue,
        };
        out.insert(n.clone(), (n.kind, b));
    }
    Some((out, ties))
}
const E: f64 = 1e-6;
/// Whether two boxes can be one entity, trimmed: flat axes equal, long axes overlap.
fn same(a: &Geo, b: &Geo) -> bool {
    a.0 == b.0
        && (0..3).all(|i| {
            let ((a0, a1), (b0, b1)) = (a.1[i], b.1[i]);
            let (fa, fb) = (a1 - a0 < E, b1 - b0 < E);
            if fa != fb {
                return false;
            }
            if fa {
                (a0 - b0).abs() < E
            } else {
                a1.min(b1) - a0.max(b0) > E
            }
        })
}
fn product_of(doc: &ProfileDoc, at: Id, opts: &EvalOptions) -> String {
    let r = catch_unwind(AssertUnwindSafe(|| {
        let doc = producing(doc, at);
        let ev = fixture::run(&doc, opts);
        match product(&doc, &ev, t()) {
            Ok(_) => "ok".to_owned(),
            Err(e) => format!("refused {}", cutoff(&format!("{e:?}"), 160)),
        }
    }));
    r.unwrap_or_else(|p| {
        format!(
            "PANIC {}",
            p.downcast_ref::<String>()
                .map_or("?".into(), |s| cutoff(s, 200))
        )
    })
}
fn cutoff(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}
fn report(what: &str, doc: &ProfileDoc, at: Id, opts: &EvalOptions) {
    let ev = catch_unwind(AssertUnwindSafe(|| fixture::run(doc, opts)));
    let Ok(ev) = ev else {
        println!("PROBE {what}: EVAL PANIC");
        return;
    };
    let said = match table(&ev, at) {
        Some((n, ties)) => format!("{} names, {ties} ties", n.len()),
        None => format!(
            "no table: {}",
            cutoff(&format!("{:?}", ev.node_error(at)), 300)
        ),
    };
    println!(
        "PROBE {what}: {said}; product {}",
        product_of(doc, at, opts)
    );
    if let Some(tab) = ev.table_at(at) {
        for (n, _) in tab
            .iter()
            .filter(|(n, e)| n.kind == EntityKind::Face && matches!(e, Entry::Tied(_)))
            .take(2)
        {
            println!("   tie: {}", cutoff(&format!("{n}"), 300));
        }
    }
}

/// L = U-shape and a tongue; a family of L shifted so a meets b' and b meets a'.
fn interlocked(doc: ProfileDoc) -> (ProfileDoc, Id) {
    let (doc, p) = fixture::insert(
        doc,
        Node::Profile(fixture::desc(vec![vec![
            (0.0, 0.0),
            (5.0, 0.0),
            (5.0, 3.0),
            (4.0, 3.0),
            (4.0, 1.0),
            (1.0, 1.0),
            (1.0, 3.0),
            (0.0, 3.0),
        ]])),
    );
    let (doc, u) = fixture::insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
            slide: straight(),
        },
    );
    let (doc, u) = fixture::insert(doc, fixture::stood(u));
    let (doc, b) = bar(doc, (2.0, 3.0), (1.5, 2.8), 0.0, 1.0);
    asm(doc, vec![read(u), read(b)])
}

#[test]
fn p1_two_members_of_a_family_of_lists_met() {
    let (doc, l) = interlocked(empty("p1"));
    let (doc, _, fam) = fixture::linear(doc, l, [2.1, 0.05, 0.1], 1.0, 2);
    let (doc, tool) = bar(doc, (-1.0, 10.0), (1.7, 2.7), 0.3, 0.3);
    let o = EvalOptions::default();
    let (d, at) = meet(doc.clone(), vec![mem(fam, 0), mem(fam, 1), read(tool)]);
    report("p1 xs[0]∩xs[1]∩t", &d, at, &o);
    let (d, at) = meet(doc.clone(), vec![mem(fam, 0), mem(fam, 1)]);
    report("p1 xs[0]∩xs[1]", &d, at, &o);
    let (d, at2) = cut(d, read(at), vec![read(tool)]);
    report("p1 (xs[0]∩xs[1])−t", &d, at2, &o);
    let members = Bodies::Spelled(vec![Spell::all(read(fam)), Spell::One(read(tool))]);
    let (d, at) = fixture::insert(doc.clone(), Node::Intersect { members });
    report("p1 ∩(…xs, t)", &d, at, &o);
    // the same by two copies with reads of their own
    let (d, m0) = fixture::member(doc.clone(), fam, 0);
    let (d, m1) = fixture::member(d, fam, 1);
    let (d, at) = meet(d, vec![read(m0), read(m1), read(tool)]);
    report("p1 m0∩m1∩t (own reads)", &d, at, &o);
}

#[test]
fn p2_a_list_of_two_members_by_index() {
    let (doc, p) = plate(empty("p2"));
    let (doc, _, fam) = fixture::linear(doc, p, [0.0, 0.0, 1.0], 5.0, 3);
    let (doc, tool) = bar(doc, (1.0, 2.0), (1.0, 2.0), -9.0, 60.0);
    let (doc, t2) = bar(doc, (3.0, 4.0), (1.0, 2.0), -9.0, 60.0);
    let o = EvalOptions::default();
    for op in 0..2 {
        let (d, l) = asm(doc.clone(), vec![mem(fam, 0), mem(fam, 1)]);
        report("p2 list", &d, l, &o);
        let (d, c) = if op == 0 {
            cut(d, read(l), vec![read(tool)])
        } else {
            meet(d, vec![read(l), read(tool)])
        };
        report(&format!("p2 op{op} ⊔(xs[0],xs[1]) by t"), &d, c, &o);
        let (d, c) = cut(d, read(c), vec![read(t2)]);
        report(&format!("p2 op{op} again"), &d, c, &o);
        let (d, c2) = up(d, c, 50.0);
        let (d, ll) = asm(d, vec![read(c), read(c2)]);
        let (d, t3) = bar(d, (5.0, 6.0), (1.0, 2.0), -9.0, 100.0);
        let (d, c) = cut(d, read(ll), vec![read(t3)]);
        report(&format!("p2 op{op} list of it, cut"), &d, c, &o);
    }
    // a member listed twice through one read
    let (d, l) = asm(doc.clone(), vec![read(p), read(p)]);
    let (d, c) = cut(d, read(l), vec![read(tool)]);
    report("p2 ⊔(p,p)−t", &d, c, &o);
    // xs[0] re-pointed to xs[1], below a list and bare
    for listed in [false, true] {
        let (d, y) = up(doc.clone(), p, 100.0);
        let (d, node, slot) = if listed {
            let (d, l) = asm(d, vec![mem(fam, 0), read(y)]);
            (d, l, SlotId::Operand(OperandSlot::Member(0)))
        } else {
            (d, y, SlotId::Operand(OperandSlot::From))
        };
        let (d, c) = cut(
            d,
            if listed { read(node) } else { mem(fam, 0) },
            vec![read(tool)],
        );
        let before = table(&fixture::run(&d, &o), c).expect("t").0;
        let at = if listed { node } else { c };
        let e = DocEdit::SetParam {
            node: at,
            slot,
            value: SlotValue::Read(SeatRead::Body(mem(fam, 1))),
            fresh: vec![],
        };
        match d.apply(&e, t()) {
            Ok(a) => {
                let after = table(&fixture::run(&a.doc, &o), c).expect("t").0;
                let wrong = before
                    .iter()
                    .filter(|(n, g)| after.get(*n).is_some_and(|h| !same(g, h)))
                    .count();
                let on_piece = before
                    .iter()
                    .filter(|(n, g)| {
                        format!("{n:?}").contains("OnPiece")
                            && after.get(*n).is_some_and(|h| !same(g, h))
                    })
                    .count();
                println!(
                    "PROBE p2 xs[0]→xs[1] listed {listed}: {wrong} of {} names go to the other member ({on_piece} say a piece)",
                    before.len()
                );
            }
            Err(e) => println!("PROBE p2 repoint refused {e:?}"),
        }
    }
}

#[test]
fn p3_one_list_twice() {
    let (doc, p) = plate(empty("p3"));
    let (doc, q) = up(doc, p, 5.0);
    let (doc, l) = asm(doc, vec![read(p), read(q)]);
    let (doc, over) = up(doc, p, 0.25);
    let (doc, lo) = asm(doc, vec![read(p), read(over)]);
    let (doc, tool) = bar(doc, (1.0, 2.0), (1.0, 2.0), -9.0, 60.0);
    let o = EvalOptions::default();
    for (what, l) in [("apart", l), ("overlapping", lo)] {
        for (w, ms) in [
            ("L∩L∩t", vec![read(l), read(l), read(tool)]),
            ("L∩L", vec![read(l), read(l)]),
        ] {
            match catch_unwind(AssertUnwindSafe(|| meet(doc.clone(), ms))) {
                Ok((d, at)) => report(&format!("p3 {what} {w}"), &d, at, &o),
                Err(_) => println!("PROBE p3 {what} {w}: the door refuses"),
            }
        }
        let (d, l2) = up(doc.clone(), l, 0.0);
        let (d, at) = meet(d, vec![read(l), read(l2), read(tool)]);
        report(&format!("p3 {what} L∩copy(L)∩t"), &d, at, &o);
        let (d, at) = cut(d, read(at), vec![read(tool)]);
        report(&format!("p3 {what} L∩copy(L)∩t − t"), &d, at, &o);
    }
    // cut a list by itself's other
    let (d, l2) = up(doc.clone(), l, 0.2);
    let (d, at) = cut(d, read(l), vec![read(l2)]);
    report("p3 L − copy(L)", &d, at, &o);
    let (d, at) = cut(d, read(at), vec![read(tool)]);
    report("p3 L − copy(L) − t", &d, at, &o);
    // unions
    let (d, u) = fixture::insert(
        doc.clone(),
        Node::Union {
            members: Bodies::spelled(vec![read(l)]),
        },
    );
    let (d, at) = cut(d, read(u), vec![read(tool)]);
    report("p3 ∪(L) − t", &d, at, &o);
    let (d, far) = up(doc.clone(), p, 100.0);
    let (d, u) = fixture::insert(
        d,
        Node::Union {
            members: Bodies::spelled(vec![read(l), read(far)]),
        },
    );
    report("p3 L ∪ far", &d, u, &o);
    let (d, at) = cut(d, read(u), vec![read(tool)]);
    report("p3 (L ∪ far) − t", &d, at, &o);
    let (d, at) = meet(d, vec![read(u), read(tool)]);
    report("p3 (L ∪ far) ∩ t", &d, at, &o);
}

/// What the doors say of a way whose step an edit takes away.
#[test]
fn p4_the_doors() {
    let (doc, p) = plate(empty("p4"));
    let (doc, q) = up(doc, p, 5.0);
    let (doc, r) = up(doc, p, 10.0);
    let (doc, l) = asm(doc, vec![read(p), read(q)]);
    let (doc, l2) = asm(doc, vec![read(p), read(r)]);
    let (doc, tool) = bar(doc, (1.0, 2.0), (1.0, 2.0), -9.0, 60.0);
    let (doc, c) = cut(doc, read(l), vec![read(tool)]);
    let o = EvalOptions::default();
    let (tab, _) = table(&fixture::run(&doc, &o), c).expect("t");
    let pick = |f: &dyn Fn(&str) -> bool| {
        tab.iter()
            .find(|(n, g)| {
                g.0 == EntityKind::Edge
                    && g.1[0].0 >= 1.0
                    && g.1[0].1 <= 2.0
                    && g.1[2].0 >= 5.0
                    && g.1[2].1 - g.1[2].0 > 0.4
                    && f(&format!("{n:?}"))
            })
            .map(|(n, _)| n.clone())
    };
    let wall = pick(&|_| true).expect("a tool's edge on q");
    let own = tab
        .iter()
        .find(|(n, g)| {
            g.0 == EntityKind::Edge
                && !format!("{n:?}").contains("OnPiece")
                && g.1[2].0 >= 5.0
                && g.1[0].1 < 0.5
        })
        .map(|(n, _)| n.clone())
        .expect("an edge of q");
    for (what, name) in [("tool's", wall), ("piece's own", own)] {
        let (d, f) = fixture::insert(
            doc.clone(),
            Node::Fillet {
                radius: len(0.05),
                selection: Operand::select(c, vec![name.clone()]),
            },
        );
        println!("PROBE p4 {what}: {name}");
        let ev = fixture::run(&d, &o);
        println!("   stands {:?}", ev.stand(f).is_ok());
        let edits = [
            ("delete ⊔", DocEdit::DeleteNode { id: l }),
            ("delete q", DocEdit::DeleteNode { id: q }),
            (
                "cut re-pointed ⊔→⊔2",
                DocEdit::SetParam {
                    node: c,
                    slot: SlotId::Operand(OperandSlot::From),
                    value: SlotValue::from(Operand::Node(l2)),
                    fresh: vec![],
                },
            ),
            (
                "q out of the list",
                DocEdit::SetMembers {
                    node: l,
                    members: Bodies::spelled(vec![read(p), read(r)]),
                },
            ),
        ];
        for (w, e) in edits {
            match d.apply(&e, t()) {
                Ok(a) => {
                    let ev = fixture::run(&a.doc, &o);
                    println!(
                        "   {w}: maintenance {}",
                        cutoff(&format!("{:?}", a.maintenance), 260)
                    );
                    println!(
                        "      then stands {:?}; saves {}",
                        ev.stand(f).is_ok(),
                        save(&a.doc, t()).is_ok()
                    );
                }
                Err(e) => println!("   {w}: refused {}", cutoff(&format!("{e:?}"), 200)),
            }
        }
    }
}

// ------------------------------------------------------------ random

struct R(u64);
impl R {
    fn n(&mut self, k: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0.wrapping_mul(0x2545F4914F6CDD1D) >> 33) as usize) % k
    }
    fn p(&mut self, pct: usize) -> bool {
        self.n(100) < pct
    }
}
#[derive(Clone, Debug)]
struct B {
    id: Rd,
    node: Id,
    zs: Vec<f64>,
    root: String,
    how: String,
}
struct G {
    doc: ProfileDoc,
    stacks: Vec<B>,
    bars: Vec<Rd>,
    wide: Vec<Rd>,
    next: f64,
    last: Vec<Id>,
    blist: Vec<Rd>,
}
fn apart(a: &[f64], b: &[f64]) -> bool {
    a.iter().all(|x| b.iter().all(|y| (x - y).abs() > 1.0))
}
impl G {
    fn new(id: &str) -> Self {
        let (doc, p) = plate(empty(id));
        G {
            doc,
            stacks: vec![B {
                id: read(p),
                node: p,
                zs: vec![0.0],
                root: "P".into(),
                how: "P".into(),
            }],
            bars: vec![],
            wide: vec![],
            next: 7.0,
            last: vec![],
            blist: vec![],
        }
    }
    fn tools(&mut self, r: &mut R) {
        for i in 0..4 {
            let x = 0.5 + 2.5 * i as f64;
            let y = if r.p(30) {
                (-1.0, 5.0)
            } else {
                (1.0 + 0.2 * i as f64, 2.0 + 0.2 * i as f64)
            };
            let (d, b) = bar(
                self.doc.clone(),
                (x, x + 1.0 + 0.1 * i as f64),
                y,
                -5.0,
                900.0,
            );
            self.doc = d;
            self.bars.push(read(b));
        }
        for i in 0..2 {
            let (d, b) = bar(
                self.doc.clone(),
                (-1.0 + 5.7 * i as f64, 5.3 + 7.0 * i as f64),
                (0.5, 3.0 + i as f64 * 3.0),
                -5.0,
                900.0,
            );
            self.doc = d;
            self.wide.push(read(b));
        }
        let (d, l) = asm(
            self.doc.clone(),
            vec![self.bars[0].clone(), self.bars[2].clone()],
        );
        self.doc = d;
        self.blist.push(read(l));
        let (d, l) = asm(
            self.doc.clone(),
            vec![self.wide[0].clone(), self.wide[1].clone()],
        );
        self.doc = d;
        self.blist.push(read(l));
    }
    fn some(&mut self, r: &mut R) -> B {
        let n = self.stacks.len();
        // the later ones more often
        let i = if r.p(60) {
            n - 1 - r.n(n.min(3))
        } else {
            r.n(n)
        };
        self.stacks[i].clone()
    }
    fn lift(&mut self, r: &mut R, b: &B) -> B {
        let by = self.next;
        let span = b.zs.iter().cloned().fold(0.0, f64::max)
            - b.zs.iter().cloned().fold(f64::INFINITY, f64::min);
        self.next += span + 2.0 + r.n(3) as f64;
        let base = b.zs.iter().cloned().fold(f64::INFINITY, f64::min);
        let (d, c) = fixture::insert(
            self.doc.clone(),
            Node::place(
                b.id.clone(),
                Operand::Var(fixture::space(&self.doc, b.node)),
                Placed::of(
                    &self.doc,
                    vec![],
                    vec![(Coord::slide(TargetAxis::Z), len(by - base))],
                )
                .bundle(),
            ),
        );
        self.doc = d;
        B {
            id: read(c),
            node: c,
            zs: b.zs.iter().map(|z| z + by - base).collect(),
            root: b.root.clone(),
            how: format!("up({})", b.how),
        }
    }
    fn push(&mut self, b: B) {
        self.last.push(b.node);
        self.stacks.push(b);
    }
    fn step(&mut self, r: &mut R, parts: &[(DocRef, Vec<f64>, String)]) {
        if self.next > 600.0 {
            return;
        }
        match r.n(12) {
            0 => {
                let b = self.some(r);
                let c = self.lift(r, &b);
                self.push(c);
            }
            1 | 2 | 3 => {
                let k = 2 + r.n(2);
                let mut ms: Vec<B> = vec![];
                for _ in 0..k {
                    let b = self.some(r);
                    let b = if ms.iter().any(|m| !apart(&m.zs, &b.zs)) || r.p(30) {
                        self.lift(r, &b)
                    } else {
                        b
                    };
                    ms.push(b);
                }
                if ms.iter().map(|m| m.zs.len()).sum::<usize>() > 9 {
                    return;
                }
                let (d, l) = asm(self.doc.clone(), ms.iter().map(|m| m.id.clone()).collect());
                self.doc = d;
                self.push(B {
                    id: read(l),
                    node: l,
                    zs: ms.iter().flat_map(|m| m.zs.clone()).collect(),
                    root: format!("L{l:?}"),
                    how: format!(
                        "⊔({})",
                        ms.iter()
                            .map(|m| m.how.clone())
                            .collect::<Vec<_>>()
                            .join(",")
                    ),
                });
            }
            4 | 5 if !parts.is_empty() => {
                let (dr, zs, how) = parts[r.n(parts.len())].clone();
                let (d, i) = fixture::insert(self.doc.clone(), fixture::mated_instance(dr));
                self.doc = d;
                let b = B {
                    id: read(i),
                    node: i,
                    zs,
                    root: format!("I{i:?}"),
                    how: format!("inst[{how}]"),
                };
                let b = self.lift(r, &b);
                self.push(b);
            }
            6 => {
                // a family, listed whole or by a member
                let b = self.some(r);
                if b.zs.len() > 3 {
                    return;
                }
                let (lo, hi) = (
                    b.zs.iter().cloned().fold(f64::INFINITY, f64::min),
                    b.zs.iter().cloned().fold(0.0, f64::max),
                );
                let sp = hi - lo + 2.0;
                let b = self.lift(r, &b);
                self.next += 3.0 * sp;
                let (d, _, fam) = fixture::linear(self.doc.clone(), b.node, [0.0, 0.0, 1.0], sp, 3);
                self.doc = d;
                if r.p(60) {
                    let (d, l) = fixture::insert(
                        self.doc.clone(),
                        Node::Assemble {
                            members: Bodies::Spelled(vec![Spell::all(read(fam))]),
                        },
                    );
                    self.doc = d;
                    self.push(B {
                        id: read(l),
                        node: l,
                        zs: (0..3)
                            .flat_map(|k| b.zs.iter().map(move |z| z + k as f64 * sp))
                            .collect(),
                        root: format!("L{l:?}"),
                        how: format!("⊔(…fam({}))", b.how),
                    });
                } else {
                    for k in [0u32, 1] {
                        self.push(B {
                            id: mem(fam, k),
                            node: fam,
                            zs: b.zs.iter().map(|z| z + k as f64 * sp).collect(),
                            root: b.root.clone(),
                            how: format!("fam({})[{k}]", b.how),
                        });
                    }
                }
            }
            7 => {
                let b = self.some(r);
                let w = if r.p(40) {
                    self.blist[1].clone()
                } else {
                    self.wide[r.n(2)].clone()
                };
                let mut ms = vec![b.id.clone(), w];
                if r.p(30) {
                    ms.swap(0, 1);
                }
                let (d, l) = meet(self.doc.clone(), ms);
                self.doc = d;
                self.push(B {
                    id: read(l),
                    node: l,
                    zs: b.zs,
                    root: format!("M{l:?}"),
                    how: format!("∩({})", b.how),
                });
            }
            8 => {
                let b = self.some(r);
                let (d, l) = fixture::insert(
                    self.doc.clone(),
                    Node::Union {
                        members: Bodies::spelled(vec![b.id.clone()]),
                    },
                );
                self.doc = d;
                self.push(B {
                    id: read(l),
                    node: l,
                    zs: b.zs,
                    root: format!("U{l:?}"),
                    how: format!("∪({})", b.how),
                });
            }
            _ => {
                let b = self.some(r);
                let tools = match r.n(4) {
                    0 => vec![self.blist[0].clone()],
                    1 => vec![self.bars[1].clone(), self.bars[3].clone()],
                    _ => vec![self.bars[r.n(4)].clone()],
                };
                let (d, l) = cut(self.doc.clone(), b.id.clone(), tools);
                self.doc = d;
                self.push(B {
                    id: read(l),
                    node: l,
                    zs: b.zs,
                    root: b.root,
                    how: format!("−({})", b.how),
                });
            }
        }
    }
}

fn build(seed: u64) -> (G, PartStore) {
    let mut r = R(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..5 {
        r.n(2);
    }
    let mut store = PartStore::new();
    let mut parts = vec![];
    let shared = r.p(50);
    for k in 0..2 {
        let mut g = G::new(&format!("part{k}"));
        let mut rr = R(if shared {
            seed * 7919 + 13
        } else {
            seed * 104729 + k + 1
        });
        g.tools(&mut rr);
        for _ in 0..3 + k {
            g.step(&mut rr, &parts);
        }
        let b = g.stacks.last().unwrap().clone();
        let plain = matches!(b.id.written_member(&g.doc).as_deref(), Some([]));
        let b = if plain { b } else { g.lift(&mut rr, &b) };
        let dr = store.insert(producing(&g.doc, b.node), t());
        parts.push((dr, b.zs.clone(), b.how.clone()));
    }
    let mut g = G::new("host");
    let mut rr = R(if shared {
        seed * 7919 + 13
    } else {
        seed * 31337 + 5
    });
    g.tools(&mut rr);
    if shared {
        for _ in 0..3 {
            g.step(&mut rr, &[]);
        }
    }
    let host: usize = std::env::var("HOST")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);
    for _ in 0..host {
        g.step(&mut r, &parts);
    }
    (g, store)
}

#[test]
fn oracle() {
    let from: u64 = std::env::var("FROM")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let to: u64 = std::env::var("TO")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(10);
    let mut tot = BTreeMap::<String, usize>::new();
    let mut shown = BTreeMap::<String, usize>::new();
    let mut add = |k: &str, n: usize| {
        *tot.entry(k.into()).or_default() += n;
    };
    for seed in from..to {
        let Ok((g, store)) = catch_unwind(AssertUnwindSafe(|| build(seed))) else {
            add("build panicked/refused", 1);
            println!("SEED {seed} build panicked");
            continue;
        };
        let opts = with_resolver(store.clone());
        let Ok(ev) = catch_unwind(AssertUnwindSafe(|| fixture::run(&g.doc, &opts))) else {
            add("EVAL PANIC", 1);
            println!("SEED {seed} EVAL PANIC");
            continue;
        };
        add("recipes", 1);
        eprintln!("AT {seed}");
        let gdoc = g.doc.clone();
        let nodes: Vec<Id> = g
            .doc
            .ids()
            .into_iter()
            .filter(|&i| {
                matches!(
                    g.doc.node(i),
                    Some(
                        Node::Subtract { .. }
                            | Node::Intersect { .. }
                            | Node::Assemble { .. }
                            | Node::Union { .. }
                            | Node::Place { .. }
                    )
                )
            })
            .collect();
        let how = |i: Id| {
            g.stacks
                .iter()
                .find(|b| b.node == i)
                .map_or("-".to_owned(), |b| b.how.clone())
        };
        let mut before = BTreeMap::new();
        for &n in &nodes {
            let Some((tab, ties)) = table(&ev, n) else {
                if ev.stand(n).is_err() && ev.node_error(n).is_some() {
                    add("refused nodes", 1);
                    let k = "refused";
                    let c = shown.entry(k.into()).or_default();
                    *c += 1;
                    if *c < 6 {
                        println!(
                            "SEED {seed} refused {} : {}",
                            how(n),
                            cutoff(&format!("{:?}", ev.node_error(n)), 250)
                        );
                    }
                }
                continue;
            };
            add("names", tab.len());
            add(
                "names that say a piece",
                tab.keys()
                    .filter(|n| format!("{n:?}").contains("OnPiece"))
                    .count(),
            );
            if ties > 0 {
                add("tables with ties", 1);
                add("ties", ties);
                let c = shown.entry("tie".into()).or_default();
                *c += 1;
                if *c < 12 {
                    println!("SEED {seed} {ties} ties in {}", how(n));
                }
            }
            before.insert(n, tab);
        }
        if let Ok(dir) = std::env::var("DUMP_TO") {
            let all: Vec<(String, Vec<(StableName, Vec<(f64, f64)>)>)> = before
                .iter()
                .map(|(n, t)| {
                    (
                        format!("{n:?}"),
                        t.iter().map(|(k, g)| (k.clone(), g.1.to_vec())).collect(),
                    )
                })
                .collect();
            std::fs::write(
                format!("{dir}/{seed}.json"),
                serde_json::to_string(&all).unwrap(),
            )
            .unwrap();
        }
        if let Ok(dir) = std::env::var("DUMP_FROM") {
            if let Ok(text) = std::fs::read_to_string(format!("{dir}/{seed}.json")) {
                let all: Vec<(String, Vec<(StableName, Vec<(f64, f64)>)>)> =
                    serde_json::from_str(&text).expect("old names read");
                let mut asked = 0;
                for (n, old) in all {
                    let Some((&id, tab)) = before.iter().find(|(k, _)| format!("{k:?}") == n)
                    else {
                        add("old: node has no table now", 1);
                        continue;
                    };
                    for (name, g) in old {
                        add("old names", 1);
                        let g: Geo = (name.kind, [g[0], g[1], g[2]]);
                        match tab.get(&name) {
                            Some(h) if same(&g, h) => add("old names that hold", 1),
                            Some(_) => {
                                add("OLD NAME ON ANOTHER ENTITY", 1);
                                println!("SEED {seed} OLD WRONG {name}");
                            }
                            None => {
                                add("old names not in the table", 1);
                                asked += 1;
                                if asked % 40 == 0 {
                                    let r = resolve(
                                        RunCtx {
                                            doc: &gdoc,
                                            eval: &ev,
                                        },
                                        gdoc.output(id, 0).unwrap(),
                                        &name,
                                    );
                                    let v = format!("{r:?}");
                                    add(&format!("old resolve: {}", cutoff(&v, 24)), 1);
                                }
                            }
                        }
                    }
                }
            }
        }
        if std::env::var("NAMES_ONLY").is_ok() {
            continue;
        }
        // the products of the last three made
        for &at in g.last.iter().rev().take(3) {
            if !before.contains_key(&at) {
                continue;
            }
            let p = product_of(&g.doc, at, &opts);
            let k = p.split_whitespace().next().unwrap().to_owned();
            add(&format!("product {k}"), 1);
            if p != "ok" {
                let c = shown.entry(p[..12.min(p.len())].into()).or_default();
                *c += 1;
                if *c < 8 {
                    println!("SEED {seed} product {p} of {}", how(at));
                }
            }
        }
        // edits: re-point one operand at another body
        let mut r = R(seed * 977 + 3);
        for _ in 0..4 {
            let ops: Vec<Id> = nodes
                .iter()
                .copied()
                .filter(|n| before.contains_key(n) && g.last.contains(n))
                .collect();
            if ops.is_empty() {
                break;
            }
            let at = ops[r.n(ops.len())];
            let to = g.stacks[r.n(g.stacks.len())].clone();
            let (slot, was): (SlotId, Option<B>) = {
                let find = |v: &BodyRead<VarId>| {
                    g.stacks
                        .iter()
                        .find(|b| {
                            g.doc.output(b.node, 0) == Some(v.read)
                                && b.id.written_member(&g.doc).map(|m| m.len()) == Some(v.at.len())
                        })
                        .cloned()
                };
                match g.doc.node(at) {
                    Some(Node::Subtract { from, .. }) => {
                        (SlotId::Operand(OperandSlot::From), find(from))
                    }
                    Some(
                        Node::Intersect { members }
                        | Node::Assemble { members }
                        | Node::Union { members },
                    ) => {
                        let m = members.seated();
                        let i = r.n(m.len());
                        (SlotId::Operand(OperandSlot::Member(i)), find(m[i].1))
                    }
                    Some(Node::Place { source, .. }) => {
                        (SlotId::Operand(OperandSlot::Source), find(source))
                    }
                    _ => continue,
                }
            };
            let Some(was) = was else { continue };
            // A placement marks nothing and a member read alone does not say itself (N1, Not yet).
            let excused = was.root == to.root && was.zs != to.zs;
            let e = DocEdit::SetParam {
                node: at,
                slot,
                value: if to.id.at.is_empty() {
                    SlotValue::from(to.id.read.clone())
                } else {
                    SlotValue::Read(SeatRead::Body(to.id.clone()))
                },
                fresh: vec![],
            };
            let Ok(a) = g.doc.apply(&e, t()) else {
                add("edits refused", 1);
                continue;
            };
            let Ok(ev2) = catch_unwind(AssertUnwindSafe(|| {
                fixture::run_after(&a.doc, Some(&ev), &opts)
            })) else {
                add("EVAL PANIC after edit", 1);
                println!("SEED {seed} EVAL PANIC after {} → {}", was.how, to.how);
                continue;
            };
            for (n, tab) in &before {
                let Some((now, _)) = table(&ev2, *n) else {
                    continue;
                };
                add("selections asked again", tab.len());
                let bad: Vec<_> = tab
                    .iter()
                    .filter(|(k, g)| now.get(*k).is_some_and(|h| !same(g, h)))
                    .collect();
                if bad.is_empty() {
                    continue;
                }
                // A placement whose source moves moves its copy.
                let k = if excused {
                    "wrong, excused (same root, placed elsewhere)"
                } else {
                    "WRONG"
                };
                add(k, bad.len());
                if !excused {
                    let c = shown.entry("WRONG".into()).or_default();
                    *c += 1;
                    if *c < 15 {
                        println!(
                            "SEED {seed} WRONG {} of {} in [{}] after {:?} {} : {} → {}\n     {}\n     {:?} → {:?}",
                            bad.len(),
                            tab.len(),
                            how(*n),
                            at,
                            how(at),
                            was.how,
                            to.how,
                            cutoff(&format!("{}", bad[0].0), 300),
                            bad[0].1.1,
                            now[bad[0].0].1
                        );
                    }
                }
            }
        }
        // a split and its inline, with paint on every face of the last ones
        for _ in 0..2 {
            let place: Vec<Id> = nodes
                .iter()
                .copied()
                .filter(|&n| {
                    matches!(g.doc.node(n), Some(Node::Place { .. })) && g.last.contains(&n)
                        || matches!(g.doc.node(n), Some(Node::Assemble { .. }))
                })
                .collect();
            if place.is_empty() {
                break;
            }
            let top = place[r.n(place.len())];
            let mut cutset = BTreeSet::from([top]);
            let mut above: Vec<Id> = g.doc.upstream(top).into_iter().collect();
            while let Some(i) = above.pop() {
                if i != Id::WORLD && cutset.insert(i) {
                    above.extend(g.doc.upstream(i));
                }
            }
            if r.p(50) {
                let t2 = place[r.n(place.len())];
                if cutset.insert(t2) {
                    let mut above: Vec<Id> = g.doc.upstream(t2).into_iter().collect();
                    while let Some(i) = above.pop() {
                        if i != Id::WORLD && cutset.insert(i) {
                            above.extend(g.doc.upstream(i));
                        }
                    }
                }
            }
            let mut doc = g.doc.clone();
            let mut want: BTreeMap<[u8; 3], Geo> = BTreeMap::new();
            let mut k = 0u32;
            for n in nodes
                .iter()
                .filter(|n| !cutset.contains(n) && g.last.contains(n))
                .rev()
                .take(3)
            {
                let Some(tab) = before.get(n) else { continue };
                for (name, geo) in tab
                    .iter()
                    .filter(|(_, g)| g.0 == EntityKind::Face)
                    .step_by(1 + tab.len() / 150)
                {
                    k += 1;
                    let c = [(k >> 16) as u8, (k >> 8) as u8, k as u8];
                    let e = DocEdit::SetAppearance {
                        body: doc.output(*n, 0).unwrap(),
                        name: name.clone(),
                        attr: Attr::Color(Rgba8::opaque(c[0], c[1], c[2])),
                    };
                    if let Ok(a) = doc.apply(&e, t()) {
                        doc = a.doc;
                        want.insert(c, *geo);
                    }
                }
            }
            if want.is_empty() {
                continue;
            }
            let s = catch_unwind(AssertUnwindSafe(|| {
                split(
                    &doc,
                    &cutset,
                    DocumentId::derive(&format!("cut{seed}")),
                    t(),
                    Some(&(std::sync::Arc::new(store.clone()) as _)),
                    &Stop::default(),
                )
            }));
            let s = match s {
                Ok(Ok(s)) => s,
                Ok(Err(e)) => {
                    let v = format!("{e:?}");
                    let v = v
                        .split(|c: char| !c.is_alphanumeric())
                        .next()
                        .unwrap()
                        .to_owned();
                    add(&format!("split refused {v}"), 1);
                    if v == "PartEdit" {
                        println!("SEED {seed} split {}", cutoff(&format!("{e:?}"), 300));
                    }
                    continue;
                }
                Err(_) => {
                    add("SPLIT PANIC", 1);
                    println!("SEED {seed} SPLIT PANIC");
                    continue;
                }
            };
            add("splits", 1);
            let mut st2 = store.clone();
            st2.insert(s.part.clone(), t());
            let o2 = with_resolver(st2.clone());
            let mut check = |what: &str, d: &ProfileDoc, o: &EvalOptions| {
                let ev = fixture::run(d, o);
                let (mut ok, mut gone, mut wrong) = (0, 0, 0);
                let mut tabs = BTreeMap::new();
                let mut left = want.clone();
                for (key, rec) in d.appearance() {
                    let c = rec
                        .attrs
                        .iter()
                        .find_map(|(_, a)| match a {
                            Attr::Color(c) => Some([c.r, c.g, c.b]),
                            _ => None,
                        })
                        .unwrap();
                    let geo = left.remove(&c).unwrap();
                    let at = d.operation_of(key.at).unwrap();
                    let tab = tabs.entry(at).or_insert_with(|| table(&ev, at));
                    match tab.as_ref().and_then(|t| t.0.get(&key.name)) {
                        None => {
                            gone += 1;
                            if gone == 1 {
                                println!(
                                    "SEED {seed} {what} GONE {}",
                                    cutoff(&format!("{}", key.name), 300)
                                );
                            }
                        }
                        Some(h) if same(&geo, h) => ok += 1,
                        Some(_) => {
                            wrong += 1;
                            if wrong == 1 {
                                println!("SEED {seed} {what} WRONG {}", key.name)
                            }
                        }
                    }
                }
                (ok, gone + left.len(), wrong)
            };
            let (a, b, c) = check("split", &s.remainder, &o2);
            add("paint kept over split", a);
            add("PAINT LOST over split", b);
            add("PAINT WRONG over split", c);
            let res = std::sync::Arc::new(st2) as std::sync::Arc<dyn PartResolver>;
            match catch_unwind(AssertUnwindSafe(|| {
                inline(&s.remainder, s.instance, &res, t())
            })) {
                Ok(Ok(back)) => {
                    let (a, b, c) = check("inline", &back.doc, &opts);
                    add("paint kept over inline", a);
                    add("PAINT LOST over inline", b);
                    add("PAINT WRONG over inline", c);
                }
                Ok(Err(e)) => {
                    add("inline refused", 1);
                    println!(
                        "SEED {seed} inline refused {}",
                        cutoff(&format!("{e:?}"), 300)
                    );
                }
                Err(_) => {
                    add("INLINE PANIC", 1);
                    println!("SEED {seed} INLINE PANIC");
                }
            }
        }
        // instances inlined, with paint
        for inst in g
            .doc
            .ids()
            .into_iter()
            .filter(|&i| matches!(g.doc.node(i), Some(Node::InstantiatePart { .. })))
            .take(1)
        {
            let mut doc = g.doc.clone();
            let mut want = BTreeMap::new();
            let mut k = 0u32;
            for n in g.last.iter().rev().take(2) {
                let Some(tab) = before.get(n) else { continue };
                for (name, geo) in tab.iter().filter(|(_, g)| g.0 == EntityKind::Face) {
                    k += 1;
                    let c = [(k >> 16) as u8, (k >> 8) as u8, k as u8];
                    let e = DocEdit::SetAppearance {
                        body: doc.output(*n, 0).unwrap(),
                        name: name.clone(),
                        attr: Attr::Color(Rgba8::opaque(c[0], c[1], c[2])),
                    };
                    if let Ok(a) = doc.apply(&e, t()) {
                        doc = a.doc;
                        want.insert(c, *geo);
                    }
                }
            }
            let res = std::sync::Arc::new(store.clone()) as std::sync::Arc<dyn PartResolver>;
            match catch_unwind(AssertUnwindSafe(|| inline(&doc, inst, &res, t()))) {
                Ok(Ok(back)) => {
                    let ev = fixture::run(&back.doc, &opts);
                    let mut tabs = BTreeMap::new();
                    let (mut ok, mut gone, mut wrong) = (0, 0, 0);
                    for (key, rec) in back.doc.appearance() {
                        let c = rec
                            .attrs
                            .iter()
                            .find_map(|(_, a)| match a {
                                Attr::Color(c) => Some([c.r, c.g, c.b]),
                                _ => None,
                            })
                            .unwrap();
                        let geo = want.remove(&c).unwrap();
                        let at = back.doc.operation_of(key.at).unwrap();
                        let tab = tabs.entry(at).or_insert_with(|| table(&ev, at));
                        match tab.as_ref().and_then(|t| t.0.get(&key.name)) {
                            None => {
                                gone += 1;
                                if gone == 1 {
                                    println!(
                                        "SEED {seed} instance inline GONE {}",
                                        cutoff(&format!("{}", key.name), 300)
                                    );
                                }
                            }
                            Some(h) if same(&geo, h) => ok += 1,
                            Some(_) => {
                                wrong += 1;
                                if wrong == 1 {
                                    println!("SEED {seed} instance inline WRONG {}", key.name)
                                }
                            }
                        }
                    }
                    add("inst paint kept", ok);
                    add("INST PAINT LOST", gone + want.len());
                    add("INST PAINT WRONG", wrong);
                }
                Ok(Err(e)) => {
                    let v = format!("{e:?}");
                    let v = v
                        .split(|c: char| !c.is_alphanumeric())
                        .next()
                        .unwrap()
                        .to_owned();
                    add(&format!("instance inline refused {v}"), 1);
                }
                Err(_) => {
                    add("INLINE PANIC", 1);
                    println!("SEED {seed} INLINE PANIC");
                }
            }
        }
        // save and load, with an edge selection of each
        if let Ok(text) = save(&g.doc, t()) {
            if load(&text, t()).is_err() {
                add("LOAD REFUSED", 1);
            }
        } else {
            add("SAVE REFUSED", 1);
        }
    }
    for (k, n) in &tot {
        println!("TOTAL {k}: {n}");
    }
}

/// A pick of a piece that is a list itself, cut, split below and inlined.
#[test]
fn p5_a_pick_cut_split_and_inlined() {
    let (doc, p) = plate(empty("p5"));
    let (doc, q) = up(doc, p, 5.0);
    let (doc, u) = asm(doc, vec![read(p), read(q)]);
    let (doc, one) = up(doc, u, 0.0);
    let (doc, two) = up(doc, u, 11.0);
    let (doc, v) = asm(doc, vec![read(one), read(two)]);
    let (doc, w) = up(doc, v, 0.0);
    let o = EvalOptions::default();
    let mut store = PartStore::new();
    let part = store.insert(producing(&doc, w), t());
    let (host, inst) = fixture::insert(empty("p5host"), fixture::mated_instance(part));
    let o2 = with_resolver(store.clone());
    for (what, d, at, o) in [("own", doc.clone(), w, o), ("instance", host, inst, o2)] {
        let steps = [doc.output(two, 0).unwrap()];
        let pick = Operand::Pick {
            placement: Box::new(Operand::Node(at)),
            of: steps.iter().map(|&s| s.into()).collect(),
        };
        let (d, tool) = bar(d, (1.0, 2.0), (1.0, 2.0), -9.0, 60.0);
        let (d, c) = cut(d, BodyRead::plain(pick), vec![read(tool)]);
        report(&format!("p5 {what} pick − t"), &d, c, &o);
        let ev = fixture::run(&d, &o);
        let Some((tab, _)) = table(&ev, c) else {
            continue;
        };
        let ways: BTreeSet<String> = tab
            .keys()
            .filter(|n| n.kind == EntityKind::Face)
            .filter_map(|n| {
                let s = format!("{:?}", n.path.last());
                s.contains("OnPiece").then_some(s)
            })
            .collect();
        for w in &ways {
            println!("   way {w}");
        }
        if what == "own" {
            let mut dd = d.clone();
            let mut k = 0u8;
            let mut want = BTreeMap::new();
            for (n, g) in tab.iter().filter(|(n, _)| n.kind == EntityKind::Face) {
                k += 1;
                dd = dd
                    .apply(
                        &DocEdit::SetAppearance {
                            body: dd.output(c, 0).unwrap(),
                            name: n.clone(),
                            attr: Attr::Color(Rgba8::opaque(k, 0, 0)),
                        },
                        t(),
                    )
                    .unwrap()
                    .doc;
                want.insert(k, *g);
            }
            for top in [w, v, u] {
                let mut cs = BTreeSet::from([top]);
                let mut ab: Vec<Id> = dd.upstream(top).into_iter().collect();
                while let Some(i) = ab.pop() {
                    if i != Id::WORLD && cs.insert(i) {
                        ab.extend(dd.upstream(i));
                    }
                }
                match split(
                    &dd,
                    &cs,
                    DocumentId::derive("p5cut"),
                    t(),
                    None,
                    &Stop::default(),
                ) {
                    Ok(s) => {
                        let mut st = PartStore::new();
                        st.insert(s.part.clone(), t());
                        let ev = fixture::run(&s.remainder, &with_resolver(st));
                        let tab = table(&ev, c).map(|t| t.0).unwrap_or_default();
                        let (mut ok, mut bad, mut gone) = (0, 0, 0);
                        for (key, rec) in s.remainder.appearance() {
                            let k = rec
                                .attrs
                                .iter()
                                .find_map(|(_, a)| match a {
                                    Attr::Color(c) => Some(c.r),
                                    _ => None,
                                })
                                .unwrap();
                            match tab.get(&key.name) {
                                None => gone += 1,
                                Some(h) if same(h, &want[&k]) => ok += 1,
                                _ => bad += 1,
                            }
                        }
                        println!("PROBE p5 split: {ok} kept, {gone} gone, {bad} wrong");
                    }
                    Err(e) => println!("PROBE p5 split refused {}", cutoff(&format!("{e:?}"), 200)),
                }
            }
        }
    }
}

/// Faces that glue: a tool flush with a side of every piece.
#[test]
fn p7_flush_tools() {
    let o = EvalOptions::default();
    let (doc, p) = plate(empty("p7"));
    let (doc, q) = up(doc, p, 5.0);
    let (doc, u) = asm(doc, vec![read(p), read(q)]);
    let (doc, u2) = up(doc, u, 11.0);
    let (doc, v) = asm(doc, vec![read(u), read(u2)]);
    let (doc, flush) = bar(doc, (0.0, 7.0), (0.0, 3.0), -9.0, 60.0);
    let (doc, f2) = bar(doc, (5.0, 12.0), (0.0, 4.0), -9.0, 60.0);
    let (doc, notch) = bar(doc, (0.0, 1.0), (0.0, 1.0), -9.0, 60.0);
    let (doc, notch2) = bar(doc, (1.0, 2.0), (0.0, 1.0), -9.0, 60.0);
    let (doc, bars) = asm(doc, vec![read(notch), read(f2)]);
    let (d, m) = meet(doc.clone(), vec![read(v), read(flush)]);
    report("p7 v∩flush", &d, m, &o);
    let (d, m2) = meet(d, vec![read(m), read(f2)]);
    report("p7 again", &d, m2, &o);
    let (d, c) = cut(d, read(m), vec![read(notch), read(notch2)]);
    report("p7 − notches", &d, c, &o);
    let (d, c) = cut(d, read(c), vec![read(notch2)]);
    report("p7 − notch2 again", &d, c, &o);
    let (d, m) = meet(doc.clone(), vec![read(v), read(bars)]);
    report("p7 v∩bars", &d, m, &o);
    let (d, m) = cut(d, read(m), vec![read(flush)]);
    report("p7 v∩bars−flush", &d, m, &o);
    let (d, w) = up(doc.clone(), v, 0.0);
    let (d, m) = meet(d, vec![read(v), read(w), read(flush)]);
    report("p7 v∩w∩flush", &d, m, &o);
    let (d, m) = meet(d, vec![read(m), read(bars)]);
    report("p7 ∩bars", &d, m, &o);
    let (d, m) = cut(d, read(m), vec![read(notch2)]);
    report("p7 −notch2", &d, m, &o);
}

#[test]
fn p8_the_names_of_members_by_index() {
    let (doc, p) = plate(empty("p2"));
    let (doc, _, fam) = fixture::linear(doc, p, [0.0, 0.0, 1.0], 5.0, 3);
    let (doc, tool) = bar(doc, (1.0, 2.0), (1.0, 2.0), -9.0, 60.0);
    let o = EvalOptions::default();
    let (d, l) = asm(doc.clone(), vec![mem(fam, 0), mem(fam, 1)]);
    let (d, c) = cut(d, read(l), vec![read(tool)]);
    let ev = fixture::run(&d, &o);
    for (n, _) in ev
        .table_at(l)
        .unwrap()
        .iter()
        .filter(|(n, _)| n.kind == EntityKind::Face)
        .take(3)
    {
        println!("P8 list {n:?}");
    }
    for (n, e) in ev
        .table_at(c)
        .unwrap()
        .iter()
        .filter(|(n, e)| n.kind == EntityKind::Face && matches!(e, Entry::Tied(_)))
        .take(2)
    {
        println!("P8 cut {n:?} {e:?}");
    }
    // a selection on the tool's wall at xs[0], and the list re-spelled to xs[1]
    let (d, y) = up(doc, p, 100.0);
    let (d, l) = asm(d, vec![mem(fam, 0), read(y)]);
    let (d, c) = cut(d, read(l), vec![read(tool)]);
    let tab = table(&fixture::run(&d, &o), c).unwrap().0;
    let (wall, was) = tab
        .iter()
        .find(|(n, g)| g.0 == EntityKind::Face && g.1[0].1 - g.1[0].0 < 1.1 && g.1[2].1 < 50.0)
        .unwrap();
    let d = d
        .apply(
            &DocEdit::SetAppearance {
                body: d.output(c, 0).unwrap(),
                name: wall.clone(),
                attr: Attr::Color(Rgba8::opaque(1, 2, 3)),
            },
            t(),
        )
        .unwrap()
        .doc;
    let a = d
        .apply(
            &DocEdit::SetParam {
                node: l,
                slot: SlotId::Operand(OperandSlot::Member(0)),
                value: SlotValue::Read(SeatRead::Body(mem(fam, 1))),
                fresh: vec![],
            },
            t(),
        )
        .unwrap();
    let ev = fixture::run(&a.doc, &o);
    let now = table(&ev, c).unwrap().0.get(wall).cloned();
    println!(
        "P8 wall {wall}\n   maintenance {:?}\n   outcome {:?}",
        cutoff(&format!("{:?}", a.maintenance), 500),
        cutoff(&format!("{:?}", ev.appearance), 700)
    );
    let after = table(&ev, c).unwrap().0;
    for (n, g) in tab.iter().filter(|(n, _)| n.kind == EntityKind::Face) {
        println!(
            "P8  {n} z{:?} -> {:?}",
            g.1[2],
            after.get(n).map(|g| g.1[2])
        );
    }
    println!(
        "P8 painted wall z {:?} -> {:?}; paint lossless {}; maintenance {}",
        was.1[2],
        now.map(|g| g.1[2]),
        ev.appearance.is_lossless(),
        a.maintenance.len()
    );
}
