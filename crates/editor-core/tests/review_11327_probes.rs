//! Probes of PR 11327: `blend(p ⊔ q)` beside `blend(p) ⊔ blend(q)`, scene by
//! scene. The rows named `review_red_` assert, and are red at `c9febfc92a`; the
//! others print what differs. Run with `--ignored --nocapture`.

use super::*;

type V3 = [f64; 3];
type Doc = ProfileDoc;
type Id = RecipeNodeId;

/// Every unique edge of `node` that `pred` holds for, by its ends and midpoint
/// of its ends.
fn picked(doc: &Doc, node: Id, pred: &dyn Fn(V3, V3) -> bool) -> Vec<StableName> {
    let ev = crate::blocks::run(doc);
    let body = fixture::in_space(framed(&ev, node, 0));
    let point = |v| {
        let p: Point3<f64> = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        [p.x, p.y, p.z]
    };
    fixture::table(&ev, node)
        .iter()
        .filter_map(|(n, entry)| match entry {
            Entry::Unique(r) => match r.key {
                EntityKey::Edge(e) => {
                    let (a, b) = body.edge_vertices(e).unwrap();
                    let (a, b) = (point(a), point(b));
                    (pred(a, b) || pred(b, a)).then(|| n.clone())
                }
                _ => None,
            },
            Entry::Tied(_) => None,
        })
        .collect()
}

fn same(a: V3, b: V3) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9)
}

/// What to blend: an edge by its ends, or a rim by centre, height and radius.
#[derive(Clone, Copy, Debug)]
enum Pick {
    E(V3, V3),
    Rim([f64; 2], f64, f64),
}

impl Pick {
    fn holds(self, a: V3, b: V3) -> bool {
        match self {
            Pick::E(p, q) => same(a, p) && same(b, q),
            Pick::Rim(c, z, r) => [a, b].iter().all(|p| {
                (p[2] - z).abs() < 1e-9 && ((p[0] - c[0]).hypot(p[1] - c[1]) - r).abs() < 1e-9
            }),
        }
    }
}

fn picks(doc: &Doc, node: Id, of: &[Pick]) -> Vec<StableName> {
    picked(doc, node, &|a, b| of.iter().any(|p| p.holds(a, b)))
}

/// Each record of `node`, its two cells by kind and the mean of their corners.
fn placed<T>(ev: &Evaluation<T>, node: Id, at: &dyn Fn(&Point3<T>) -> V3) -> Vec<String>
where
    T: geom_core::Decide + topo::AtRestPolicy,
{
    let value = framed(ev, node, 0);
    let body = value.body();
    let v = |v| at(body.get_point(body.get_vertex(v).unwrap().point).unwrap());
    let mean = |ps: Vec<V3>| {
        let n = ps.len().max(1) as f64;
        let m = [0, 1, 2].map(|i| ps.iter().map(|p| p[i]).sum::<f64>() / n + 0.0);
        format!("({:.3},{:.3},{:.3})", m[0], m[1], m[2]).replace("-0.000", "0.000")
    };
    let cell = |c: Cell| match c {
        Cell::Vertex(k) => format!("V{}", mean(vec![v(k)])),
        Cell::Edge(k) => {
            let (a, b) = body.edge_vertices(k).unwrap();
            format!("E{}", mean(vec![v(a), v(b)]))
        }
        Cell::Face(k) => {
            let mut ps = Vec::new();
            for (_, l, _) in body.face(k).unwrap().loops() {
                if let topo::LoopBoundary::Cycle { first } = l.boundary {
                    for he in body.loop_cycle(first).unwrap() {
                        ps.push(v(body.get_half_edge(he).unwrap().start));
                    }
                }
            }
            format!("F{}", mean(ps))
        }
    };
    let finished = value
        .holding()
        .finished(Tol::witness())
        .unwrap_or_else(|e| panic!("{node:?}'s body finishes: {e:?}"));
    let mut out: Vec<String> = topo::FinishedBody::records(&*finished)
        .rows()
        .iter()
        .map(|r| {
            let mut c = r.record.cells().map(cell);
            c.sort_unstable();
            c.join("~")
        })
        .collect();
    out.sort_unstable();
    out
}

/// How many overlaps the checks say over every subject of `doc`, and how many
/// pairs they leave undecided, by the kind of what they could not read.
type Told = (usize, std::collections::BTreeMap<String, usize>);

fn all_told<T>(doc: &Doc, ev: &Evaluation<T>) -> Told
where
    T: topo::CertifiedPolicy
        + editor_core::checks::at_rest::LocalizeLane
        + geom_core::CertifiedBounds,
{
    let checks = fixture::at_rest(doc, ev).unwrap_or_else(|e| panic!("the checks run: {e}"));
    let mut told = Told::default();
    for check in &checks {
        match &check.evidence {
            editor_core::CheckEvidence::Interference { .. } => told.0 += 1,
            editor_core::CheckEvidence::AtRest { evidence } => {
                let text = format!("{evidence:?}");
                let words: String = text
                    .chars()
                    .take_while(|c| *c != '{')
                    .chain(
                        text.match_indices("Undeclared")
                            .take(1)
                            .flat_map(|_| "!undeclared".chars()),
                    )
                    .collect();
                if std::env::var("REVIEW_SAY").is_ok() {
                    println!(
                        "      evidence: {}",
                        text.chars().take(400).collect::<String>()
                    );
                }
                *told.1.entry(words.trim().to_owned()).or_default() += 1;
            }
            _ => {}
        }
    }
    told
}

/// What a node is, as text to compare.
#[derive(PartialEq, Debug, Clone)]
struct Said {
    built: Result<(usize, usize, String), String>,
    told: Told,
    records: Vec<String>,
    interval: Result<(usize, Vec<String>, Told), String>,
}

fn short(why: String) -> String {
    why.chars().take(230).collect()
}

fn said(doc: &Doc, node: Id) -> Said {
    let mut out = Said {
        built: Err(String::new()),
        told: Told::default(),
        records: Vec::new(),
        interval: Err(String::new()),
    };
    let ev = crate::blocks::run(doc);
    if let Some(why) = refusal(&ev, node) {
        out.built = Err(short(why));
    } else if ev.value(node).is_none() {
        out.built = Err("a part of it refused".to_owned());
    } else {
        let value = framed(&ev, node, 0);
        let body = value.body();
        let shells = body.solids().map(|(_, s)| s.shells.len()).sum();
        let volume = value.holding().finished(Tol::witness()).map_or_else(
            |e| format!("unfinished {e:?}"),
            |f| {
                let v = topo::test_support::pinned_volume("v", &f, Tol::witness()).volume;
                format!("{v:.9}")
            },
        );
        out.built = Ok((body.solids().count(), shells, volume));
        out.records = placed(&ev, node, &|p| [p.x, p.y, p.z]);
        out.told = all_told(doc, &ev);
    }
    let ev = crate::corpus::eval::<Interval>(doc);
    out.interval = match refusal(&ev, node) {
        Some(why) => Err(short(why)),
        None if ev.value(node).is_none() => Err("a part of it refused".to_owned()),
        None => {
            let mid = |i: &Interval| {
                use geom_core::test_support::RawEnds as _;
                0.5 * (i.lo() + i.hi())
            };
            let at = |p: &Point3<Interval>| [mid(&p.x), mid(&p.y), mid(&p.z)];
            Ok((
                framed(&ev, node, 0).body().solids().count(),
                placed(&ev, node, &at),
                all_told(doc, &ev),
            ))
        }
    };
    out
}

/// A piece of a scene.
#[derive(Clone, Debug)]
enum Piece {
    /// A prism over rings between two heights.
    Prism(Vec<Vec<(f64, f64)>>, (f64, f64)),
    /// A rod: centre, radius, heights.
    Rod([f64; 2], f64, (f64, f64)),
    /// The union of pieces, in order.
    Joined(Vec<Piece>),
    /// The first less the second.
    Less(Box<Piece>, Box<Piece>),
}

fn made(doc: Doc, on: Id, piece: &Piece) -> (Doc, Id) {
    match piece {
        Piece::Prism(rings, z) => piece_on(doc, on, rings.clone(), *z),
        Piece::Rod(c, r, z) => {
            let circle = editor_core::LoopProgram::circle_split(c[0], c[1], *r, 2, 0.0);
            let (doc, circle) = insert(
                doc,
                Node::Profile(editor_core::ProfileProgram {
                    loops: vec![circle.expect("a circle")],
                    ids: Vec::new(),
                    on: None,
                }),
            );
            let (doc, rod) = insert(
                doc,
                Node::Extrude {
                    profile: circle.into(),
                    distance: len(z.1 - z.0),
                    slide: editor_core::straight(),
                },
            );
            fixture::slid(doc, on, rod, [0.0, 0.0, z.0])
        }
        Piece::Joined(pieces) => {
            let mut doc = doc;
            let mut ids = Vec::new();
            for p in pieces {
                let (d, id) = made(doc, on, p);
                doc = d;
                ids.push(BodyRead::plain(id));
            }
            insert(
                doc,
                Node::Union {
                    members: Bodies::spelled(ids),
                },
            )
        }
        Piece::Less(a, b) => {
            let (doc, a) = made(doc, on, a);
            let (doc, b) = made(doc, on, b);
            boolean(doc, '−', a.into(), b)
        }
    }
}

/// A scene: pieces, what to blend, the size.
#[derive(Clone, Debug)]
struct Scene {
    pieces: Vec<Piece>,
    edges: Vec<Pick>,
    size: f64,
}

/// `(blend(⊔), ⊔ of the blends)`.
fn both_sides(s: &Scene, round: bool) -> (Said, Said) {
    // A datum off to the side, whose space every piece is read in.
    let doc = ProfileDoc::empty_derived("review", Tol::witness());
    let (doc, datum) = block(doc, (-90.0, -89.0), (-90.0, -89.0), 1.0);
    let (mut doc, datum) = stand(doc, datum);
    let mut ids: Vec<Id> = Vec::new();
    for p in &s.pieces {
        let (d, id) = made(doc, datum, p);
        doc = d;
        ids.push(id);
    }
    let members = Bodies::spelled(ids.iter().map(|&i| i.into()).collect());
    let (lhs, asm) = insert(doc.clone(), Node::Assemble { members });
    let names = picks(&lhs, asm, &s.edges);
    assert!(!names.is_empty(), "the scene blends an edge");
    let (lhs, f) = blended(lhs, asm, names, s.size, round);
    let mut parts = Vec::new();
    for &id in &ids {
        let names = picks(&doc, id, &s.edges);
        if names.is_empty() {
            parts.push(id);
        } else {
            let (d, b) = blended(doc, id, names, s.size, round);
            doc = d;
            parts.push(b);
        }
    }
    let members = Bodies::spelled(parts.iter().map(|&i| i.into()).collect());
    let (rhs, direct) = insert(doc, Node::Assemble { members });
    (said(&lhs, f), said(&rhs, direct))
}

/// Prints what differs, and says whether anything does.
fn compare(what: &str, s: &Scene, verbs: &[bool]) -> bool {
    let mut differs = false;
    for &round in verbs {
        let s2 = s.clone();
        let got = std::panic::catch_unwind(move || both_sides(&s2, round));
        let verb = if round { "fillet" } else { "chamfer" };
        match got {
            Err(why) => {
                differs = true;
                let why = why
                    .downcast_ref::<String>()
                    .cloned()
                    .unwrap_or_else(|| "?".into());
                println!("PANIC  {what} [{verb}]: {}", short(why));
            }
            Ok((l, r)) if l == r => {
                println!(
                    "same   {what} [{verb}]: {:?} told {:?} records {} interval-same {}",
                    l.built,
                    l.told,
                    l.records.len(),
                    l.interval
                        == Ok((
                            l.built.clone().map_or(0, |b| b.0),
                            l.records.clone(),
                            l.told.clone()
                        ))
                );
            }
            Ok((l, r)) => {
                differs = true;
                println!("DIFFER {what} [{verb}]");
                println!(
                    "    blend(⊔): {:?} told {:?} {:?}",
                    l.built, l.told, l.records
                );
                println!(
                    "    ⊔(blend): {:?} told {:?} {:?}",
                    r.built, r.told, r.records
                );
                println!("    blend(⊔) at Interval: {:?}", l.interval);
                println!("    ⊔(blend) at Interval: {:?}", r.interval);
            }
        }
    }
    differs
}

fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Piece {
    let ring = vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
    Piece::Prism(vec![ring], z)
}

fn an_ell() -> Piece {
    let ring = vec![
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (0.0, 2.0),
    ];
    Piece::Prism(vec![ring], (0.0, 1.0))
}

const FILLED: Pick = Pick::E([1.0, 1.0, 0.0], [1.0, 1.0, 1.0]);
const BOTH: [bool; 2] = [true, false];

fn scene(pieces: Vec<Piece>, edges: Vec<Pick>, size: f64) -> Scene {
    Scene {
        pieces,
        edges,
        size,
    }
}

/// The resting piece's own edge goes by the same request, so that what rested
/// on the covered strip is gone before the fill is there.
#[test]
#[ignore = "prints both sides of each scene, and asserts nothing"]
fn review_the_resting_piece_is_blended_too() {
    let q = |y: f64| slab((1.0, 1.9), (y, 2.0), (0.2, 0.8));
    for y in [1.3, 1.4, 1.45] {
        let own = Pick::E([1.0, y, 0.2], [1.0, y, 0.8]);
        for (what, edges) in [("both", vec![FILLED, own]), ("the fill", vec![FILLED])] {
            let s = scene(vec![an_ell(), q(y)], edges, 0.5);
            compare(&format!("q from y={y}, {what}"), &s, &BOTH);
        }
    }
}

/// Corners, mixed corners, pockets, stairs.
#[test]
#[ignore = "prints both sides of each scene, and asserts nothing"]
fn review_corners_and_stairs() {
    let pocket = || {
        Piece::Less(
            Box::new(slab((0.0, 3.0), (0.0, 3.0), (0.0, 2.0))),
            Box::new(slab((1.0, 2.0), (1.0, 2.0), (1.0, 3.0))),
        )
    };
    let up = |x: f64, y: f64| Pick::E([x, y, 1.0], [x, y, 2.0]);
    let floor = |a: (f64, f64), b: (f64, f64)| Pick::E([a.0, a.1, 1.0], [b.0, b.1, 1.0]);
    let (a, b, c, d) = ((1.0, 1.0), (2.0, 1.0), (2.0, 2.0), (1.0, 2.0));
    let all = || vec![floor(a, b), floor(b, c), floor(c, d), floor(d, a)];
    let every = || {
        let mut e = all();
        e.extend([up(1.0, 1.0), up(2.0, 1.0), up(2.0, 2.0), up(1.0, 2.0)]);
        e
    };
    let inside = |lo: f64, hi: f64, z: (f64, f64)| slab((lo, hi), (lo, hi), z);
    for (what, q) in [
        ("in the corner", inside(1.0, 1.05, (1.0, 1.05))),
        ("on the floor in a corner", inside(1.05, 1.12, (1.0, 1.05))),
        ("on the floor's middle", inside(1.4, 1.6, (1.0, 1.5))),
        ("over the floor", inside(1.1, 1.9, (1.0, 1.5))),
        ("filling it", inside(1.0, 2.0, (1.0, 1.5))),
        (
            "from wall to wall",
            slab((1.0, 2.0), (1.4, 1.6), (1.3, 1.5)),
        ),
        (
            "from wall to wall on the floor",
            slab((1.0, 2.0), (1.4, 1.6), (1.0, 1.5)),
        ),
        ("a lid", inside(0.5, 2.5, (2.0, 2.2))),
        (
            "a plug of the mouth",
            slab((1.0, 1.5), (1.0, 1.5), (1.8, 2.0)),
        ),
    ] {
        for (which, edges) in [
            (
                "one corner's three",
                vec![floor(a, b), floor(d, a), up(1.0, 1.0)],
            ),
            ("the floor all round", all()),
            ("all eight", every()),
        ] {
            let s = scene(vec![pocket(), q.clone()], edges, 0.2);
            compare(&format!("pocket, {which}, {what}"), &s, &[false]);
        }
        let s = scene(vec![pocket(), q.clone()], every(), 0.2);
        compare(&format!("pocket, all eight, {what}"), &s, &[true]);
    }
}

/// A stair whose tread has a convex edge on one side and a concave one on the
/// other, both blended, with pieces on the tread, the wall and the end.
#[test]
#[ignore = "prints both sides of each scene, and asserts nothing"]
fn review_a_stair() {
    let ring = vec![
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (0.0, 2.0),
    ];
    let stair = || Piece::Prism(vec![ring.clone()], (0.0, 1.0));
    let out = Pick::E([3.0, 1.0, 0.0], [3.0, 1.0, 1.0]);
    let up = Pick::E([1.0, 2.0, 0.0], [1.0, 2.0, 1.0]);
    let on = |x: (f64, f64), z: (f64, f64)| slab(x, (1.0, 1.4), z);
    for (what, q) in [
        ("the whole tread", on((1.0, 3.0), (0.2, 0.8))),
        ("past both ends", on((1.0, 3.5), (-0.5, 1.5))),
        ("on the convex strip", on((2.85, 2.95), (0.2, 0.8))),
        ("on the concave strip", on((1.05, 1.1), (0.2, 0.8))),
        (
            "on the end at the convex",
            slab((2.9, 2.98), (0.92, 0.98), (1.0, 1.3)),
        ),
        (
            "on the end at the concave",
            slab((0.9, 1.0), (0.9, 1.0), (1.0, 1.3)),
        ),
        (
            "on the end over all",
            slab((-0.5, 3.5), (-0.5, 2.5), (1.0, 1.3)),
        ),
        (
            "an edge up the wall",
            Piece::Prism(vec![vec![(1.0, 1.1), (1.3, 1.05), (1.3, 1.6)]], (0.0, 1.0)),
        ),
    ] {
        let s = scene(vec![stair(), q], vec![FILLED, out, up], 0.3);
        compare(&format!("stair, {what}"), &s, &BOTH);
    }
}

/// Feet, holes and rims.
#[test]
#[ignore = "prints both sides of each scene, and asserts nothing"]
fn review_rims() {
    let plate = || slab((-2.0, 4.0), (-2.0, 2.0), (0.0, 1.0));
    let posts = || {
        Piece::Joined(vec![
            plate(),
            Piece::Rod([0.0, 0.0], 0.5, (0.5, 2.0)),
            Piece::Rod([2.0, 0.0], 0.5, (0.5, 2.0)),
        ])
    };
    let feet = || {
        vec![
            Pick::Rim([0.0, 0.0], 1.0, 0.5),
            Pick::Rim([2.0, 0.0], 1.0, 0.5),
        ]
    };
    let tops = || {
        vec![
            Pick::Rim([0.0, 0.0], 2.0, 0.5),
            Pick::Rim([2.0, 0.0], 2.0, 0.5),
        ]
    };
    let washer = Piece::Less(
        Box::new(slab((-1.0, 1.0), (-1.0, 1.0), (1.0, 1.3))),
        Box::new(Piece::Rod([0.0, 0.0], 0.7, (0.5, 1.5))),
    );
    let wide = Piece::Less(
        Box::new(slab((-1.2, 1.2), (-1.2, 1.2), (1.0, 1.3))),
        Box::new(Piece::Rod([0.0, 0.0], 0.9, (0.5, 1.5))),
    );
    for (what, q, edges) in [
        (
            "between two feet",
            slab((0.6, 1.4), (-0.1, 0.1), (1.0, 1.3)),
            feet(),
        ),
        (
            "under one of two",
            slab((0.55, 0.7), (-0.1, 0.1), (1.0, 1.3)),
            feet(),
        ),
        (
            "under the second",
            slab((1.3, 1.45), (-0.1, 0.1), (1.0, 1.3)),
            feet(),
        ),
        ("a washer in the fill", washer, feet()),
        ("a washer past it", wide, feet()),
        (
            "a slab on the posts' tops",
            slab((-1.0, 3.0), (-1.0, 1.0), (2.0, 2.2)),
            tops(),
        ),
        (
            "a button on a top's strip",
            slab((0.3, 0.38), (-0.02, 0.02), (2.0, 2.2)),
            tops(),
        ),
        (
            "a button on a top's middle",
            slab((-0.1, 0.1), (-0.1, 0.1), (2.0, 2.2)),
            tops(),
        ),
    ] {
        compare(
            &format!("posts, {what}"),
            &scene(vec![posts(), q], edges, 0.3),
            &BOTH,
        );
    }
    let bored = || {
        Piece::Less(
            Box::new(plate()),
            Box::new(Piece::Rod([0.0, 0.0], 0.5, (-1.0, 2.0))),
        )
    };
    let mouth = || vec![Pick::Rim([0.0, 0.0], 1.0, 0.5)];
    for (what, q) in [
        ("a lid", slab((-1.0, 1.0), (-1.0, 1.0), (1.0, 1.2))),
        ("a small lid", slab((-0.6, 0.6), (-0.6, 0.6), (1.0, 1.2))),
        ("a bridge", slab((-0.6, 0.6), (-0.1, 0.1), (1.0, 1.2))),
        ("a pin through", Piece::Rod([0.0, 0.0], 0.5, (-0.5, 1.5))),
        ("a pin level", Piece::Rod([0.0, 0.0], 0.5, (0.0, 1.0))),
        ("a short pin", Piece::Rod([0.0, 0.0], 0.5, (0.9, 1.2))),
    ] {
        compare(
            &format!("bore, {what}"),
            &scene(vec![bored(), q], mouth(), 0.2),
            &BOTH,
        );
    }
}

/// Touches along lines and at points, on side edges and trimlines.
#[test]
#[ignore = "prints both sides of each scene, and asserts nothing"]
fn review_lines_and_points() {
    let bar = || slab((-2.0, 2.0), (-0.5, 0.5), (0.0, 1.0));
    let top = Pick::E([-2.0, 0.5, 1.0], [2.0, 0.5, 1.0]);
    let wedge = |x: f64, y: f64, z: (f64, f64)| {
        Piece::Prism(
            vec![vec![(x, y), (x + 0.5, y - 0.2), (x + 0.5, y + 0.2)]],
            z,
        )
    };
    for (what, q) in [
        (
            "an edge up the end, in the corner and below",
            wedge(2.0, 0.4, (0.2, 1.5)),
        ),
        (
            "an edge up the end, in the corner alone",
            wedge(2.0, 0.45, (0.9, 1.5)),
        ),
        (
            "an edge on the corner's trim end",
            wedge(2.0, 0.3, (0.2, 1.5)),
        ),
        (
            "two bars end to end, kissing up an edge",
            slab((2.0, 3.0), (0.5, 1.5), (0.0, 1.0)),
        ),
        (
            "the same, half as high",
            slab((2.0, 3.0), (0.5, 1.5), (0.0, 0.9)),
        ),
        (
            "the same, on the cut alone",
            slab((2.0, 3.0), (0.5, 1.5), (0.85, 1.5)),
        ),
        (
            "a side block on the strip",
            slab((-1.0, 1.0), (0.5, 1.0), (0.85, 1.0)),
        ),
        (
            "a side block over the strip",
            slab((-1.0, 1.0), (0.5, 1.0), (0.5, 1.5)),
        ),
        (
            "a side block below",
            slab((-1.0, 1.0), (0.5, 1.0), (0.0, 0.8)),
        ),
        (
            "on the side's edge below",
            slab((-1.0, 1.0), (0.5, 1.0), (-1.0, 0.0)),
        ),
        (
            "on the end, all of it",
            slab((2.0, 3.0), (-1.0, 1.0), (-0.5, 1.5)),
        ),
        (
            "a kiss along the blended edge",
            slab((-1.0, 1.0), (0.5, 1.0), (1.0, 1.5)),
        ),
        (
            "a kiss along it past the ends",
            slab((-3.0, 3.0), (0.5, 1.0), (1.0, 1.5)),
        ),
        (
            "a rod lying across the strip",
            Piece::Prism(vec![vec![(0.0, 0.0), (0.4, 0.2), (0.4, 0.8)]], (1.0, 1.4)),
        ),
        (
            "a corner to the blended edge's end",
            slab((2.0, 3.0), (0.5, 1.0), (1.0, 1.5)),
        ),
    ] {
        compare(
            &format!("bar, {what}"),
            &scene(vec![bar(), q], vec![top], 0.2),
            &BOTH,
        );
    }
    for (what, q) in [
        (
            "a corner line on the trimline",
            Piece::Prism(vec![vec![(1.0, 1.5), (1.3, 1.4), (1.3, 1.7)]], (0.0, 1.0)),
        ),
        (
            "half along the blended edge",
            slab((1.0, 1.4), (1.0, 1.4), (0.5, 1.0)),
        ),
        (
            "on top at the arc",
            slab((1.1, 1.4), (1.1, 1.4), (1.0, 1.3)),
        ),
        (
            "over the top, wide",
            slab((-1.0, 3.0), (-1.0, 3.0), (1.0, 1.3)),
        ),
        (
            "filling the corner past",
            slab((1.0, 2.0), (1.0, 2.0), (0.0, 1.0)),
        ),
        (
            "filling it and past the ends",
            slab((1.0, 2.0), (1.0, 2.0), (-1.0, 2.0)),
        ),
        (
            "under the corner",
            slab((1.0, 2.0), (1.0, 2.0), (-1.0, 0.0)),
        ),
    ] {
        compare(
            &format!("ell, {what}"),
            &scene(vec![an_ell(), q], vec![FILLED], 0.5),
            &BOTH,
        );
    }
}

/// Several pieces on one strip.
#[test]
#[ignore = "prints both sides of each scene, and asserts nothing"]
fn review_several() {
    let a = || slab((1.0, 1.2), (1.1, 1.3), (0.1, 0.3));
    let b = || slab((1.0, 1.2), (1.1, 1.8), (0.3, 0.5));
    let c = || slab((1.0, 1.6), (1.0, 1.2), (0.6, 0.9));
    let s = scene(vec![an_ell(), a(), b(), c()], vec![FILLED], 0.5);
    compare("three on the walls", &s, &BOTH);
    let s = scene(vec![a(), b(), an_ell(), c()], vec![FILLED], 0.5);
    compare("three on the walls, the ell third", &s, &BOTH);
    let own = Pick::E([1.0, 1.8, 0.3], [1.0, 1.8, 0.5]);
    let s = scene(vec![an_ell(), a(), b(), c()], vec![FILLED, own], 0.5);
    compare("three on the walls, one blended", &s, &[false]);
}

/// The other operations over a rest, whose answers are read beside the base's:
/// a cut, a meet and a split that divide the resting faces, and a shell.
#[test]
#[ignore = "prints both sides of each scene, and asserts nothing"]
fn review_other_operations() {
    let p = || slab((0.0, 2.0), (0.0, 2.0), (0.0, 1.0));
    let q = |x: (f64, f64), y: (f64, f64)| slab(x, y, (1.0, 2.0));
    let seat = |r: f64| {
        Piece::Less(
            Box::new(p()),
            Box::new(Piece::Rod([1.0, 1.0], r, (-1.0, 2.0))),
        )
    };
    let pairs = [
        ("inside", p(), q((0.5, 1.5), (0.5, 1.5))),
        ("over a side", p(), q((0.5, 2.5), (0.5, 1.5))),
        ("flush", p(), q((0.0, 2.0), (0.0, 2.0))),
        ("a round one", p(), Piece::Rod([1.0, 1.0], 0.5, (1.0, 2.0))),
        ("over a hole", seat(0.25), q((0.5, 1.5), (0.5, 1.5))),
        (
            "a pin in its bore",
            seat(0.5),
            Piece::Rod([1.0, 1.0], 0.5, (-0.5, 1.5)),
        ),
    ];
    let tools = [
        (
            "a pocket up to the rest",
            slab((0.7, 0.9), (0.7, 0.9), (-1.0, 1.0)),
        ),
        (
            "a pocket through both",
            slab((0.7, 0.9), (0.7, 0.9), (-1.0, 3.0)),
        ),
        (
            "a pocket down to the rest",
            slab((0.7, 0.9), (0.7, 0.9), (1.0, 3.0)),
        ),
        (
            "a notch at the bound, from below",
            slab((0.4, 0.8), (0.7, 0.9), (-1.0, 1.0)),
        ),
        (
            "a notch from the bound on",
            slab((-1.0, 0.5), (-1.0, 3.0), (0.5, 3.0)),
        ),
        (
            "a half away below",
            slab((1.0, 3.0), (-1.0, 3.0), (-1.0, 1.0)),
        ),
        ("a drill", Piece::Rod([1.0, 1.0], 0.3, (-1.0, 3.0))),
        (
            "a drill from below",
            Piece::Rod([1.0, 1.0], 0.3, (-1.0, 1.0)),
        ),
    ];
    let show = |what: &str, make: &dyn Fn() -> (Doc, Id)| {
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (doc, id) = make();
            said(&doc, id)
        }));
        match got {
            Ok(s) => println!("OP {what}: {s:?}"),
            Err(e) => println!(
                "OP {what}: PANIC {:?}",
                e.downcast_ref::<String>().cloned().map(short)
            ),
        }
    };
    for (which, p, q) in &pairs {
        let assembled = || {
            let doc = ProfileDoc::empty_derived("review", Tol::witness());
            let (doc, datum) = block(doc, (-90.0, -89.0), (-90.0, -89.0), 1.0);
            let (doc, datum) = stand(doc, datum);
            let (doc, a) = made(doc, datum, p);
            let (doc, b) = made(doc, datum, q);
            let members = Bodies::spelled(vec![a.into(), b.into()]);
            let (doc, asm) = insert(doc, Node::Assemble { members });
            (doc, datum, asm)
        };
        for (how, t) in &tools {
            for op in ['−', '∩'] {
                show(&format!("{which}, {op} {how}"), &|| {
                    let (doc, datum, asm) = assembled();
                    let (doc, t) = made(doc, datum, t);
                    boolean(doc, op, asm.into(), t)
                });
            }
        }
        for (how, at, n) in [
            ("across", [0.8, 0.0, 0.0], [1.0, 0.0, 0.0]),
            ("along the bound", [0.5, 0.0, 0.0], [1.0, 0.0, 0.0]),
            ("askew", [0.8, 0.9, 0.0], [0.6, 0.8, 0.0]),
        ] {
            show(&format!("{which}, split {how}"), &|| {
                let (doc, _, asm) = assembled();
                split(doc, asm, at, n)
            });
        }
        show(&format!("{which}, shell"), &|| {
            let (doc, _, asm) = assembled();
            shell(doc, asm)
        });
    }
}

/// Random boxes on one grid with the ell, so that walls lie on walls, on the
/// trimlines and across them, with random upright edges blended beside the
/// filled one. `REVIEW_SEED` and `REVIEW_COUNT` say which scenes.
#[test]
#[ignore = "prints both sides of each scene, and asserts nothing"]
fn review_random_boxes_round_the_fill() {
    let env = |k: &str, d: u64| {
        std::env::var(k)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(d)
    };
    let (seed, count) = (env("REVIEW_SEED", 1), env("REVIEW_COUNT", 4));
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut roll = move |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        usize::try_from((state >> 20) % n as u64).unwrap()
    };
    let across = [1.0, 1.1, 1.2, 1.3, 1.5, 1.7, 2.0, 2.3];
    let up = [-0.5, 0.0, 0.25, 0.75, 1.0, 1.5];
    let mut odd = 0;
    for k in 0..count {
        let mut span = |of: &[f64], first: Option<usize>| {
            let i = first.unwrap_or_else(|| roll(of.len() - 1));
            let j = i + 1 + roll(of.len() - 1 - i);
            (of[i], of[j])
        };
        let mut pieces = vec![an_ell()];
        let mut edges = vec![FILLED];
        let n = 1 + usize::from(k % 3 == 0);
        for m in 0..n {
            // Each stands on one wall at least; the second past the first.
            let x = span(&across, (m == 0).then_some(0));
            let y = span(&across, (m == 1).then_some(0));
            let z = span(&up, None);
            pieces.push(slab(x, y, z));
            for (i, c) in [(x.0, y.0), (x.1, y.0), (x.0, y.1), (x.1, y.1)]
                .into_iter()
                .enumerate()
            {
                if (k as usize + i + m) % 3 == 0 && x.1 - x.0 > 0.45 && y.1 - y.0 > 0.45 {
                    edges.push(Pick::E([c.0, c.1, z.0], [c.0, c.1, z.1]));
                }
            }
        }
        for c in [(2.0, 1.0), (1.0, 2.0)] {
            if k % 4 == 1 {
                edges.push(Pick::E([c.0, c.1, 0.0], [c.0, c.1, 1.0]));
            }
        }
        let s = scene(pieces, edges, 0.2);
        let what = format!("random {seed}.{k}");
        if compare(&what, &s, &[k % 2 == 0]) {
            odd += 1;
            println!("    scene: {s:?}");
        }
    }
    println!("{odd} of {count} differ at seed {seed}");
}

/// Touches that end on what the blend cuts, at its ends and off them.
#[test]
#[ignore = "prints both sides of each scene, and asserts nothing"]
fn review_touches_on_the_trimline() {
    let wedge = |y: f64, z: (f64, f64)| {
        Piece::Prism(vec![vec![(1.0, y), (1.3, y - 0.1), (1.3, y + 0.2)]], z)
    };
    for (what, q) in [
        ("inside its ends", wedge(1.5, (0.25, 0.75))),
        ("end to end", wedge(1.5, (0.0, 1.0))),
        ("level at one end", wedge(1.5, (0.5, 1.0))),
        ("past both ends", wedge(1.5, (-0.5, 1.5))),
        (
            "a face up to it, end to end",
            slab((1.0, 1.2), (1.5, 1.8), (0.0, 1.0)),
        ),
        (
            "a face up to it, level at one end",
            slab((1.0, 1.2), (1.5, 1.8), (0.5, 1.0)),
        ),
        (
            "a face up to it, past both ends",
            slab((1.0, 1.2), (1.5, 1.8), (-0.5, 1.5)),
        ),
        (
            "a kiss at the wall's top, to the trimline",
            slab((1.0, 1.2), (1.5, 1.8), (1.0, 1.5)),
        ),
        (
            "a kiss at the wall's top, from the crease",
            slab((1.0, 1.2), (1.0, 1.8), (1.0, 1.5)),
        ),
    ] {
        compare(
            &format!("trimline, {what}"),
            &scene(vec![an_ell(), q], vec![FILLED], 0.5),
            &BOTH,
        );
    }
    let bar = || slab((-2.0, 2.0), (-0.5, 0.5), (0.0, 1.0));
    let top = Pick::E([-2.0, 0.5, 1.0], [2.0, 0.5, 1.0]);
    for (what, q) in [
        ("up to it", slab((-1.0, 1.0), (0.0, 0.3), (1.0, 1.4))),
        (
            "up to it, end to end",
            slab((-2.0, 2.0), (0.0, 0.3), (1.0, 1.4)),
        ),
        ("from it on", slab((-1.0, 1.0), (0.3, 0.8), (1.0, 1.4))),
        (
            "from it on, end to end",
            slab((-2.0, 2.0), (0.3, 0.8), (1.0, 1.4)),
        ),
        (
            "a kiss along it",
            Piece::Prism(vec![vec![(0.0, 0.3), (0.5, 0.0), (0.5, 0.3)]], (1.0, 1.4)),
        ),
    ] {
        compare(
            &format!("convex trimline, {what}"),
            &scene(vec![bar(), q], vec![top], 0.2),
            &BOTH,
        );
    }
}

/// The resting piece's own blend beside a fill round a foot, in each order of
/// the pieces: a block on the plate, its lower edge rounded clear of the fill.
#[test]
#[ignore = "prints both sides of each scene, and asserts nothing"]
fn review_the_resting_piece_is_blended_too_round_a_foot() {
    let post = || {
        Piece::Joined(vec![
            slab((-2.0, 4.0), (-2.0, 2.0), (0.0, 1.0)),
            Piece::Rod([0.0, 0.0], 0.5, (0.5, 2.0)),
        ])
    };
    let q = || slab((0.7, 1.5), (-0.1, 0.1), (1.0, 1.5));
    let own = Pick::E([0.7, -0.1, 1.0], [0.7, 0.1, 1.0]);
    let foot = Pick::Rim([0.0, 0.0], 1.0, 0.5);
    for (what, pieces) in [
        ("post first", vec![post(), q()]),
        ("block first", vec![q(), post()]),
    ] {
        let s = scene(pieces, vec![foot, own], 0.3);
        compare(&format!("foot and block, {what}"), &s, &[false]);
    }
    // A second post's foot: a rod standing on the plate, its lower rim cut.
    let rod = || Piece::Rod([1.2, 0.0], 0.5, (1.0, 2.0));
    for (what, pieces) in [
        ("post first", vec![post(), rod()]),
        ("rod first", vec![rod(), post()]),
    ] {
        let s = scene(pieces, vec![foot, Pick::Rim([1.2, 0.0], 1.0, 0.5)], 0.3);
        compare(&format!("foot and rod, {what}"), &s, &[false]);
    }
}

/// **What the request takes off the resting piece is off it before the fill is
/// read against it.** An L's crease chamfered at 0.5, and a block resting on
/// its wall from `y = 1.3`, whose edge there the same request chamfers by as
/// much: the fill ends at `x + y = 2.5` and the block starts at `x + y = 2.8`.
/// Nothing overlaps, and `blend(p) ⊔ blend(q)` says nothing.
#[test]
#[ignore = "red at c9febfc92a: one overlap is said for certain; green at the base"]
fn review_red_a_rest_that_its_own_chamfer_takes_out_of_the_fill() {
    let own = Pick::E([1.0, 1.3, 0.2], [1.0, 1.3, 0.8]);
    let q = slab((1.0, 1.9), (1.3, 2.0), (0.2, 0.8));
    let (l, r) = both_sides(&scene(vec![an_ell(), q], vec![FILLED, own], 0.5), false);
    assert_eq!((l.told.0, r.told.0), (0, 0));
}

/// **The order of the pieces decides no overlap**: a post's foot chamfered out
/// to 0.8 from its axis, and a rod standing on the plate beside it, its lower
/// rim chamfered back to 1.0. Neither order overlaps.
#[test]
#[ignore = "red at c9febfc92a: one overlap where the post is first, none where the rod is; green at the base"]
fn review_red_the_order_of_the_pieces_decides_no_overlap() {
    let post = Piece::Joined(vec![
        slab((-2.0, 4.0), (-2.0, 2.0), (0.0, 1.0)),
        Piece::Rod([0.0, 0.0], 0.5, (0.5, 2.0)),
    ]);
    let rod = Piece::Rod([1.2, 0.0], 0.5, (1.0, 2.0));
    let rims = vec![
        Pick::Rim([0.0, 0.0], 1.0, 0.5),
        Pick::Rim([1.2, 0.0], 1.0, 0.5),
    ];
    let told = [vec![post.clone(), rod.clone()], vec![rod, post]].map(|pieces| {
        let (l, r) = both_sides(&scene(pieces, rims.clone(), 0.3), false);
        assert_eq!(r.told.0, 0, "each blended alone");
        l.told.0
    });
    assert_eq!(told, [0, 0]);
}

/// **A touch that ends on the trimline builds**: an edge up the wall along the
/// trimline, as tall as the wall; a block that kisses the wall's top edge from
/// the trimline on; and a block that rests on a bar's top from the trimline
/// on, over the strip that the chamfer takes.
#[test]
#[ignore = "red at c9febfc92a: Stale, Stale and Unread; the same at the base"]
fn review_red_a_touch_that_ends_on_the_trimline_builds() {
    let up = Piece::Prism(vec![vec![(1.0, 1.5), (1.3, 1.4), (1.3, 1.7)]], (0.0, 1.0));
    let kiss = slab((1.0, 1.2), (1.5, 1.8), (1.0, 1.5));
    let bar = slab((-2.0, 2.0), (-0.5, 0.5), (0.0, 1.0));
    let past = slab((-1.0, 1.0), (0.3, 0.8), (1.0, 1.4));
    let top = Pick::E([-2.0, 0.5, 1.0], [2.0, 0.5, 1.0]);
    let refused: Vec<_> = [
        ("up the wall", scene(vec![an_ell(), up], vec![FILLED], 0.5)),
        ("a kiss", scene(vec![an_ell(), kiss], vec![FILLED], 0.5)),
        ("over the strip", scene(vec![bar, past], vec![top], 0.2)),
    ]
    .into_iter()
    .filter_map(|(what, s)| {
        let (l, r) = both_sides(&s, false);
        assert!(r.built.is_ok(), "{what}, blended alone: {:?}", r.built);
        l.built.err().map(|why| (what, why))
    })
    .collect();
    assert!(refused.is_empty(), "{refused:?}");
}

/// A block on the top of the L over the fill's own end and past it on both
/// sides, kissing the L's top edges, by which uprights go too.
#[test]
#[ignore = "prints both sides of each scene, and asserts nothing"]
fn review_a_block_over_the_fills_end_and_past_it() {
    let q = || slab((1.0, 2.0), (1.0, 2.0), (1.0, 1.5));
    let of_p = [
        Pick::E([2.0, 1.0, 0.0], [2.0, 1.0, 1.0]),
        Pick::E([1.0, 2.0, 0.0], [1.0, 2.0, 1.0]),
    ];
    let of_q = Pick::E([2.0, 1.0, 1.0], [2.0, 1.0, 1.5]);
    for (what, edges) in [
        ("the fill alone", vec![FILLED]),
        ("the L's uprights too", vec![FILLED, of_p[0], of_p[1]]),
        ("the block's upright too", vec![FILLED, of_q]),
        ("all", vec![FILLED, of_p[0], of_p[1], of_q]),
    ] {
        compare(
            &format!("over the fill's end, {what}"),
            &scene(vec![an_ell(), q()], edges, 0.2),
            &[false],
        );
    }
    let small = slab((1.0, 1.5), (1.0, 1.5), (1.0, 1.5));
    compare(
        "over the fill's end, within the L",
        &scene(vec![an_ell(), small], vec![FILLED], 0.2),
        &[false],
    );
}

/// What rests on the L's top over the end of its fill, on nothing that was
/// there before: `(what the blend of the ⊔ holds and says, the ⊔ of the
/// blends)`, the fill's request holding `also` too. With `another`, a third
/// block rests on the L's underside, far from all that is blended, so that the
/// operand has a record to carry.
fn over_the_fills_end(also: Pick, another: bool) -> (Said, Said) {
    let q = slab((1.02, 1.08), (1.02, 1.08), (1.0, 1.5));
    let mut pieces = vec![an_ell(), q];
    if another {
        pieces.push(slab((0.4, 0.6), (0.4, 0.6), (-0.5, 0.0)));
    }
    both_sides(&scene(pieces, vec![FILLED, also], 0.2), false)
}

/// **A cap that one band cuts and another fills is read where it grew**: the
/// L's crease and one of its outer uprights chamfered at 0.2, and a block that
/// stands on the top over the end of the fill, touching nothing before. The
/// touch is on record, whether or not the operand had a record elsewhere. Red
/// where the cap, named as a divided face for the corner cut off it, passes
/// for a face the blend left alone.
#[test]
#[ignore = "red at c9febfc92a: with a record elsewhere, no record here and nothing said; green at the base"]
fn review_red_a_rest_on_a_cap_that_one_band_cuts_and_another_fills() {
    let upright = Pick::E([2.0, 1.0, 0.0], [2.0, 1.0, 1.0]);
    for (another, records) in [(false, 1), (true, 2)] {
        let (l, r) = over_the_fills_end(upright, another);
        assert_eq!(r.records.len(), records, "{r:?}");
        assert_eq!(
            (l.records, l.told),
            (r.records, r.told),
            "a record elsewhere: {another}"
        );
    }
}

/// The same with an edge of the top itself in the request, so that the top is
/// a support of one band and the cap of the other.
#[test]
#[ignore = "red at c9febfc92a: no record, and nothing said; the same at the base"]
fn review_red_a_rest_on_a_support_that_another_band_fills() {
    let (l, r) = over_the_fills_end(Pick::E([0.0, 0.0, 1.0], [2.0, 0.0, 1.0]), false);
    assert_eq!(r.records.len(), 1, "{r:?}");
    assert_eq!((l.records, l.told), (r.records, r.told));
}
