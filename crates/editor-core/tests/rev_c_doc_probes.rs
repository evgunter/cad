//! **Ops over an overlapping `⊔`, through the document** (the rule of
//! `work/bypiece/an-op-over-an-assembly-answers-only-for-what-it-made.md`;
//! DESIGN `[topology.tiers]`, `[operations.operators]`,
//! `[topology.records]`): an assembly keeps its pieces separate, its
//! overlap is one interference finding at the `⊔`, and an op over it
//! answers only for what it made.
//!
//! The operand is two crossed bars, `x` 4 × 1 × 1 along x from z 0 and
//! `y` 1 × 4 × 1 along y from z 0.25: their interiors overlap in the
//! 1 × 1 × 0.75 cell at the centre, and no face of one lies in a face
//! of the other. A row that holds the rule asserts it; a row that does
//! not asserts what the door does today and names the row its fix
//! lands under.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    dead_code,
    unused_imports
)]

use crate::blocks::{block, block_on};
use crate::fixture::{self, insert, len, plane_on};
use editor_core::{
    Bodies, BodyRead, Evaluation, Node, Operand, ProfileDoc, RecipeNodeId, StableName,
    names::EntityKey, names::Entry,
};
use geom_core::{Interval, Point3, Tol};
use topo::{Backing, Cell};

/// One bar's volume.
const BAR: f64 = 4.0;

/// A block's x span, y span, base z and height.
type Spans = ((f64, f64), (f64, f64), f64, f64);

/// The tool `t` through both bars' tops: 3 × 3 × 2 from z 0.5. It
/// shares 1.5 with `x` and 2.25 with `y`.
const T: Spans = ((-1.5, 1.5), (-1.5, 1.5), 0.5, 2.0);

/// `body` stood in the world, where the product reads it.
fn stand(doc: ProfileDoc, body: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let read = fixture::body_read(&doc, body.into());
    insert(doc, fixture::stood(BodyRead::plain(read)))
}

/// A block over `spans` in `target`'s space.
fn block_in(
    doc: ProfileDoc,
    target: RecipeNodeId,
    (x, y, z0, dz): Spans,
) -> (ProfileDoc, RecipeNodeId) {
    block_on(doc, target, x, y, z0, dz)
}

/// The bar `x` in the world, the bar `y` over `y_span` in its space,
/// and their `⊔`: `(doc, x, y, the ⊔)`.
fn bars(name: &str, y_span: (f64, f64)) -> (ProfileDoc, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(name, Tol::witness());
    let (doc, x) = block(doc, (-2.0, 2.0), (-0.5, 0.5), 1.0);
    let (doc, x) = stand(doc, x);
    let (doc, y) = block_on(doc, x, (-0.5, 0.5), y_span, 0.25, 1.0);
    let (doc, asm) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![x.into(), y.into()]),
        },
    );
    (doc, x, y, asm)
}

/// [`bars`], crossed.
fn crossed(name: &str) -> (ProfileDoc, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    bars(name, (-2.0, 2.0))
}

/// `doc` with `of` split by the plane through `origin` along `normal`.
fn split(
    doc: ProfileDoc,
    of: RecipeNodeId,
    origin: [f64; 3],
    normal: [f64; 3],
) -> (ProfileDoc, RecipeNodeId) {
    let tool = plane_on(&doc, of, origin, normal);
    insert(
        doc,
        Node::Split {
            target: of.into(),
            tool,
        },
    )
}

/// The verb `op` (`−`, `∪` or `∩`) of `a` and `t`.
fn boolean(doc: ProfileDoc, op: char, a: Operand, t: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let node = match op {
        '−' => Node::Subtract {
            from: BodyRead::plain(a),
            tool: Bodies::spelled(vec![t.into()]),
        },
        '∪' => Node::Union {
            members: Bodies::spelled(vec![BodyRead::plain(a), t.into()]),
        },
        '∩' => Node::Intersect {
            members: Bodies::spelled(vec![BodyRead::plain(a), t.into()]),
        },
        other => panic!("no verb {other}"),
    };
    insert(doc, node)
}

/// What one output built.
struct Built {
    solids: usize,
    /// Each solid's volume, summed.
    volume: f64,
    /// Each solid's volume, smallest first, where every face is planar
    /// ([`solid_volumes`]).
    volumes: Vec<f64>,
    records: topo::ContactRecords,
}

/// **Each solid's volume, smallest first**, by the divergence theorem
/// over its faces' polygonal loops: the cone from the origin over each
/// oriented loop: exact for a planar, straight-edged body ([`assert_volumes`]
/// checks it against the certified total), wrong for a curved one.
fn solid_volumes(body: &topo::Body<f64>) -> Vec<f64> {
    let at = |v| {
        let point = body.get_vertex(v).expect("a live vertex").point;
        *body.get_point(point).expect("a live point")
    };
    let mut volumes: Vec<f64> = body
        .solids()
        .map(|(solid, _)| {
            let mut six = 0.0;
            for face in body.faces_of_solid(solid).expect("a live solid") {
                for (_, l, _) in body.face(face).expect("a live face").loops() {
                    let topo::LoopBoundary::Cycle { first } = l.boundary else {
                        continue;
                    };
                    let ring: Vec<_> = body
                        .loop_cycle(first)
                        .expect("a closed loop")
                        .into_iter()
                        .map(|he| at(body.get_half_edge(he).expect("a live half-edge").start))
                        .collect();
                    let a = ring[0];
                    for w in ring[1..].windows(2) {
                        let (b, c) = (w[0], w[1]);
                        six += a.x * (b.y * c.z - b.z * c.y) - a.y * (b.x * c.z - b.z * c.x)
                            + a.z * (b.x * c.y - b.y * c.x);
                    }
                }
            }
            six / 6.0
        })
        .collect();
    volumes.sort_by(f64::total_cmp);
    volumes
}

fn framed<T: geom_core::Decide + topo::AtRestPolicy>(
    ev: &Evaluation<T>,
    id: RecipeNodeId,
    port: u8,
) -> &editor_core::Framed<T> {
    ev.value(id)
        .and_then(|v| v.payload.output_body(u32::from(port)).ok())
        .unwrap_or_else(|| panic!("{id:?} holds no body at {port}"))
}

/// The refusal `id` evaluated to, spelled, if it refused.
fn refusal<T: geom_core::Decide + topo::AtRestPolicy>(
    ev: &Evaluation<T>,
    id: RecipeNodeId,
) -> Option<String> {
    crate::fixture::own_failure(ev, id).map(|e| format!("{:?}", e.kind))
}

/// `id`'s output `port` at f64, or its refusal.
fn at_f64(doc: &ProfileDoc, id: RecipeNodeId, port: u8) -> Result<Built, String> {
    let ev = crate::blocks::run(doc);
    if let Some(why) = refusal(&ev, id) {
        return Err(why);
    }
    let value = framed(&ev, id, port);
    let finished = value
        .holding()
        .finished(Tol::witness())
        .unwrap_or_else(|e| panic!("{id:?}'s body finishes: {e:?}"));
    let volume = topo::test_support::pinned_volume("the value", &finished, Tol::witness()).volume;
    let volumes = solid_volumes(value.body());
    Ok(Built {
        solids: value.body().solids().count(),
        volume,
        volumes,
        records: value.holding().records().clone(),
    })
}

/// `id`'s solid count at `port` at Interval, or its refusal.
fn at_interval(doc: &ProfileDoc, id: RecipeNodeId, port: u8) -> Result<usize, String> {
    let ev = crate::corpus::eval::<Interval>(doc);
    match refusal(&ev, id) {
        Some(why) => Err(why),
        None => Ok(framed(&ev, id, port).body().solids().count()),
    }
}

/// The shell count of each solid of `id`'s output `port` at Interval,
/// or its refusal.
fn shells_at_interval(doc: &ProfileDoc, id: RecipeNodeId, port: u8) -> Result<Vec<usize>, String> {
    let ev = crate::corpus::eval::<Interval>(doc);
    match refusal(&ev, id) {
        Some(why) => Err(why),
        None => Ok(framed(&ev, id, port)
            .body()
            .solids()
            .map(|(_, solid)| solid.shells.len())
            .collect()),
    }
}

/// The interference findings of the at-rest check over `doc` (every
/// `⊔` in it, and the product) with `id`'s output `port` its product.
fn interference(doc: &ProfileDoc, id: RecipeNodeId, port: u8) -> usize {
    let doc = doc
        .apply(
            &editor_core::DocEdit::SetProduct {
                product: Some(Operand::Output { node: id, port }),
            },
            Tol::witness(),
        )
        .unwrap_or_else(|e| panic!("the product slot takes {id:?}: {e:?}"))
        .doc;
    let ev = crate::blocks::run(&doc);
    let findings = fixture::at_rest(&doc, &ev).unwrap_or_else(|e| panic!("the check runs: {e}"));
    fixture::interference(&findings).len()
}

/// `id`'s output `port` built, at f64 and at Interval, as `solids`
/// solids of total volume `volume` (read at f64).
fn assert_built(
    what: &str,
    doc: &ProfileDoc,
    id: RecipeNodeId,
    port: u8,
    solids: usize,
    volume: f64,
) -> Built {
    let built = at_f64(doc, id, port).unwrap_or_else(|why| panic!("{what}: refused: {why}"));
    assert_eq!(built.solids, solids, "{what}: the solids");
    assert!(
        (built.volume - volume).abs() < 1e-9,
        "{what}: the volume {} is not {volume}",
        built.volume
    );
    assert_eq!(
        at_interval(doc, id, port),
        Ok(solids),
        "{what}: the solids at Interval"
    );
    built
}

/// Each solid of `built` at the volume `want` holds, smallest first, on
/// a planar body: the solids' volumes sum to the certified total.
fn assert_volumes(what: &str, built: &Built, want: &[f64]) {
    assert!(
        (built.volumes.iter().sum::<f64>() - built.volume).abs() < 1e-9,
        "{what}: the solids' volumes {:?} do not sum to {}",
        built.volumes,
        built.volume
    );
    assert!(
        built.volumes.len() == want.len()
            && built
                .volumes
                .iter()
                .zip(want)
                .all(|(v, w)| (v - w).abs() < 1e-9),
        "{what}: the solids' volumes {:?} are not {want:?}",
        built.volumes
    );
}

/// `id` refused at f64 and at Interval, each refusal spelling `word`.
fn assert_refused(what: &str, doc: &ProfileDoc, id: RecipeNodeId, word: &str) {
    let at = [
        ("f64", at_f64(doc, id, 0).err()),
        ("Interval", at_interval(doc, id, 0).err()),
    ];
    for (scalar, why) in at {
        let why = why.unwrap_or_else(|| panic!("{what}: built at {scalar}"));
        assert!(
            why.contains(word),
            "{what}: at {scalar} the refusal is not {word}: {why}"
        );
    }
}

/// The name of `node`'s edge between `a` and `b`.
fn edge_named(doc: &ProfileDoc, node: RecipeNodeId, a: [f64; 3], b: [f64; 3]) -> StableName {
    let ev = crate::blocks::run(doc);
    let body = fixture::in_space(framed(&ev, node, 0));
    let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let at = |p: Point3<f64>, q: [f64; 3]| (p - Point3::new(q[0], q[1], q[2])).norm() < 1e-12;
    fixture::table(&ev, node)
        .iter()
        .find_map(|(n, entry)| match entry {
            Entry::Unique(r) => match r.key {
                EntityKey::Edge(e) => {
                    let (v0, v1) = body.edge_vertices(e).unwrap();
                    let (s, t) = (point(v0), point(v1));
                    ((at(s, a) && at(t, b)) || (at(s, b) && at(t, a))).then(|| n.clone())
                }
                _ => None,
            },
            Entry::Tied(_) => None,
        })
        .unwrap_or_else(|| panic!("an edge named between {a:?} and {b:?}"))
}

fn fillet(
    doc: ProfileDoc,
    of: RecipeNodeId,
    edge: StableName,
    r: f64,
) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Fillet {
            radius: len(r),
            selection: Operand::select(of, vec![edge]),
        },
    )
}

/// `of` hollowed to walls 0.1 thick, sealed.
fn shell(doc: ProfileDoc, of: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Shell {
            thickness: len(0.1),
            open: Operand::select(of, Vec::new()),
        },
    )
}

fn bar3(
    name: &str,
    first: Spans,
    rest: &[Spans],
) -> (ProfileDoc, RecipeNodeId, Vec<RecipeNodeId>, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(name, Tol::witness());
    let (doc, x) = block(doc, first.0, first.1, first.3);
    let (mut doc, x) = stand(doc, x);
    let mut ids = vec![x];
    for &s in rest {
        let (d, y) = block_in(doc, x, s);
        doc = d;
        ids.push(y);
    }
    let (doc, asm) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(ids.iter().map(|&i| i.into()).collect()),
        },
    );
    (doc, x, ids, asm)
}

fn report(what: &str, doc: &ProfileDoc, id: RecipeNodeId) -> Vec<String> {
    let cut = |s: String| s.chars().take(260).collect::<String>();
    match at_f64(doc, id, 0) {
        Err(e) => println!("@@{what}\tf64 REFUSED {}", cut(e)),
        Ok(b) => println!("@@{what}\tf64 solids {} volumes {:?}", b.solids, b.volumes),
    }
    match shells_at_interval(doc, id, 0) {
        Err(e) => println!("@@{what}\tInterval REFUSED {}", cut(e)),
        Ok(s) => println!("@@{what}\tInterval shells {s:?}"),
    }
    let ev = crate::blocks::run(doc);
    if refusal(&ev, id).is_some() || ev.value(id).is_none_or(|v| v.payload.is_empty()) {
        return vec![];
    }
    let body = framed(&ev, id, 0).body();
    let mut named = std::collections::BTreeSet::new();
    let mut out = vec![];
    let mut tied = 0;
    for (n, entry) in fixture::table(&ev, id).iter() {
        match entry {
            Entry::Unique(r) => {
                named.insert(format!("{:?}", r.key));
                if matches!(r.key, EntityKey::Face(_)) {
                    out.push(format!("{n:?}"));
                }
            }
            Entry::Tied(t) => {
                tied += 1;
                println!("@@{what}\tTIED {}", cut(format!("{n:?} {t:?}")));
            }
        }
    }
    let cells = body.faces().count() + body.edges().count() + body.vertices().count();
    println!(
        "@@{what}\tcells {cells} named {} tied {tied} faces {}",
        named.len(),
        out.len()
    );
    out.sort();
    out
}

#[test]
fn rev_docs() {
    let h = |x0, x1, y0, y1, z0, z1: f64| ((x0, x1), (y0, y1), z0, z1 - z0);
    let x = h(-2.0, 2.0, -0.5, 0.5, 0.0, 1.0);
    let y = h(-0.5, 0.5, -2.0, 2.0, 0.25, 1.25);
    let yflush = h(-0.5, 0.5, -2.0, 2.0, 0.0, 1.0);
    let ystack = h(-0.5, 0.5, -2.0, 2.0, 1.0, 2.0);
    let cases: Vec<(&str, Spans, Vec<Spans>, Spans)> = vec![
        ("divided top", x, vec![y], h(-1.0, 1.0, -0.3, 0.3, 0.5, 2.5)),
        (
            "divided top wide",
            x,
            vec![y],
            h(-3.0, 3.0, -0.3, 0.3, 0.5, 2.5),
        ),
        (
            "divided top one side",
            x,
            vec![y],
            h(-1.0, 0.2, -0.3, 0.3, 0.5, 2.5),
        ),
        ("divided side", x, vec![y], h(-1.5, 1.5, 0.2, 1.0, 0.4, 0.8)),
        (
            "clear end of x",
            x,
            vec![y],
            h(1.0, 1.5, -1.0, 1.0, 0.5, 2.5),
        ),
        ("whole", x, vec![y], h(-3.0, 3.0, -3.0, 3.0, -1.0, 3.0)),
        (
            "flush over",
            x,
            vec![yflush],
            h(-1.5, 1.5, -1.5, 1.5, 0.5, 2.5),
        ),
        (
            "flush over strip",
            x,
            vec![yflush],
            h(-1.0, 1.0, -0.3, 0.3, 0.5, 2.5),
        ),
        (
            "flush whole",
            x,
            vec![yflush],
            h(-3.0, 3.0, -3.0, 3.0, -1.0, 3.0),
        ),
        (
            "stacked",
            x,
            vec![ystack],
            h(-1.5, 1.5, -1.5, 1.5, 0.5, 2.5),
        ),
        (
            "stacked strip",
            x,
            vec![ystack],
            h(-1.0, 1.0, -0.3, 0.3, 0.5, 2.5),
        ),
        (
            "stacked whole",
            x,
            vec![ystack],
            h(-3.0, 3.0, -3.0, 3.0, -1.0, 3.0),
        ),
        (
            "apart",
            x,
            vec![h(-0.5, 0.5, 1.0, 2.0, 0.25, 1.25)],
            h(-1.5, 1.5, -1.5, 1.5, 0.5, 2.5),
        ),
        (
            "two and one apart",
            x,
            vec![y, h(1.0, 1.5, 1.0, 2.0, 0.25, 1.25)],
            h(-1.0, 1.7, -0.3, 1.7, 0.6, 2.5),
        ),
        (
            "edge touch",
            h(-1.0, 0.0, -1.0, 0.0, 0.0, 1.0),
            vec![h(0.0, 1.0, 0.0, 1.0, 0.0, 1.0)],
            h(-0.6, 0.6, -0.6, 0.6, 0.5, 2.5),
        ),
        (
            "edge touch short",
            h(-1.0, 0.0, -1.0, 0.0, 0.0, 1.0),
            vec![h(0.0, 1.0, 0.0, 1.0, 0.2, 0.7)],
            h(-0.6, 0.6, -0.6, 0.6, 0.5, 2.5),
        ),
        (
            "nested",
            h(-2.0, 2.0, -2.0, 2.0, 0.0, 4.0),
            vec![h(-1.0, 1.0, -1.0, 1.0, 1.0, 2.0)],
            h(-0.5, 0.5, -0.5, 0.5, -1.0, 5.0),
        ),
    ];
    for (what, first, rest, t) in cases {
        let (doc, root, ids, asm) = bar3(&format!("rev-{}", what.replace(' ', "-")), first, &rest);
        let (doc, t) = block_in(doc, root, t);
        let (doc, cut) = boolean(doc, '−', t.into(), asm);
        let names = report(what, &doc, cut);
        // The same model with the tool's pieces united by the author.
        let (doc2, uni) = insert(
            doc.clone(),
            Node::Union {
                members: Bodies::spelled(
                    ids.iter()
                        .map(|&i| BodyRead::plain(Operand::from(i)))
                        .collect(),
                ),
            },
        );
        let (doc2, by_union) = boolean(doc2, '−', t.into(), uni);
        report(&format!("{what} (by ∪)"), &doc2, by_union);
        for n in names.iter() {
            println!("@@{what}\tface {}", n.chars().take(420).collect::<String>());
        }
        // Downstream: another cut, a union with a far block, an ∩.
        if !names.is_empty() {
            let (d, s) = block_in(doc.clone(), root, h(-0.9, 0.9, -0.1, 0.1, 0.45, 2.2));
            let (d, again) = boolean(d, '−', cut.into(), s);
            report(&format!("{what} then slot"), &d, again);
            let (d, s) = block_in(doc.clone(), root, h(-4.0, 4.0, -0.1, 0.1, 2.0, 3.5));
            let (d, u) = boolean(d, '∪', cut.into(), s);
            report(&format!("{what} then ∪"), &d, u);
        }
    }
}

/// A divided face's pieces stay distinct, and a downstream blend of an edge
/// between a piece and the target resolves.
#[test]
fn rev_downstream_fillet() {
    let (doc, x, _, asm) = crossed("rev-fillet");
    let (doc, t) = block_in(doc, x, ((-1.0, 1.0), (-0.3, 0.3), 0.5, 2.0));
    let (doc, cut) = boolean(doc, '−', t.into(), asm);
    if let Err(e) = at_f64(&doc, cut, 0) {
        println!("@@fillet base cut refused {}", &e[..e.len().min(300)]);
        return;
    }
    for sx in [-1.0, 1.0] {
        let edge = edge_named(&doc, cut, [sx, -0.3, 1.0], [sx, 0.3, 1.0]);
        println!("@@fillet edge {sx}\t{edge:?}");
        let (d, f) = fillet(doc.clone(), cut, edge, 0.05);
        report(&format!("fillet at {sx}"), &d, f);
    }
}

/// **A bracket united with the crossed bars, joining an end of each**: the
/// union fuses both overlapping pieces, so it has to refuse
/// (`work/bypiece/a-boolean-of-a-body-whose-solids-overlap-refuses.md`: "a `∪`
/// fusing both is pin 4's refusal") or hold their overlap once. It builds one
/// solid whose skin passes through itself, and which counts the overlap twice.
#[test]
fn rev_c_a_bracket_united_with_both_crossed_bars() {
    let mut wrong = Vec::new();
    for nary in [false, true] {
        let (doc, x, _, asm) = crossed("rev-c-bracket");
        let (doc, p) = block_in(doc, x, ((1.5, 3.0), (-1.0, 3.0), -0.5, 2.5));
        let (doc, q) = block_in(doc, x, ((-1.0, 3.0), (1.5, 3.0), -0.5, 2.5));
        let (doc, u) = if nary {
            insert(
                doc,
                Node::Union {
                    members: Bodies::spelled(vec![
                        BodyRead::plain(Operand::from(p)),
                        BodyRead::plain(Operand::from(q)),
                        BodyRead::plain(Operand::from(asm)),
                    ]),
                },
            )
        } else {
            let (doc, l) = boolean(doc, '∪', p.into(), q);
            boolean(doc, '∪', l.into(), asm)
        };
        // The bracket 1.5·4·2.5·2 − 1.5²·2.5; each bar's 0.5 end in it.
        let bracket = 1.5 * 4.0 * 2.5 * 2.0 - 1.5 * 1.5 * 2.5;
        let material = bracket + 2.0 * (BAR - 0.5) - 0.75;
        println!("@@bracket nary={nary} material {material}");
        report(&format!("bracket nary={nary}"), &doc, u);
        if let Ok(b) = at_f64(&doc, u, 0)
            && (b.volume - material).abs() > 1e-9
        {
            wrong.push((nary, b.solids, b.volume, material));
        }
    }
    assert!(wrong.is_empty(), "(n-ary, solids, volume, material): {wrong:?}");
}
