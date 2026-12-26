//! Review probe of PR 11356: the names of many notch, wedge and block
//! scenes in every order of their members, one line per name, written to
//! `$REVIEW_OUT` so that two builds can be compared.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code, unused)]
use crate::blocks::{block, failure, run};
use crate::fixture::{against, axes_at, face_vertices, insert, len, on_frame, table};
use editor_core::{Bodies, Node, ProfileDoc, RecipeNodeId, names::{EntityKey, Entry}};
use geom_core::Tol;
use std::io::Write;

type V3 = [f64; 3];
#[derive(Clone, Copy, PartialEq, Debug)]
enum Op { Meet, Join, Cut }
#[derive(Clone, Debug)]
struct Prism { at: V3, u: V3, v: V3, poly: Vec<(f64, f64)>, h: f64 }
type Turn = [V3; 3];

fn turn(m: &Turn, p: V3) -> V3 {
    core::array::from_fn(|i| m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2])
}
fn about(axis: usize, a: f64) -> Turn {
    let (c, s) = (libm_cos(a), a.sin());
    let (i, j) = ((axis + 1) % 3, (axis + 2) % 3);
    let mut m = [[0.0; 3]; 3];
    m[axis][axis] = 1.0;
    m[i][i] = c; m[j][j] = c; m[i][j] = -s; m[j][i] = s;
    m
}
fn libm_cos(a: f64) -> f64 { a.cos() }
fn mul(a: &Turn, b: &Turn) -> Turn {
    core::array::from_fn(|i| core::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
}
const ID: Turn = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// `p`, the same solid, drawn turned by `a` in its own profile's plane.
fn redrawn(p: &Prism, a: f64) -> Prism {
    let (c, s) = (a.cos(), a.sin());
    let u: V3 = core::array::from_fn(|i| c * p.u[i] + s * p.v[i]);
    let v: V3 = core::array::from_fn(|i| c * p.v[i] - s * p.u[i]);
    Prism { at: p.at, u, v, poly: p.poly.iter().map(|&(x, y)| (c * x + s * y, c * y - s * x)).collect(), h: p.h }
}

fn bx(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Prism {
    Prism { at: [0.0, 0.0, z.0], u: [1.0, 0.0, 0.0], v: [0.0, 1.0, 0.0],
        poly: vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)], h: z.1 - z.0 }
}
/// A profile in x and z over y.
fn xz(poly: &[(f64, f64)], y: (f64, f64)) -> Prism {
    Prism { at: [0.0, y.1, 0.0], u: [1.0, 0.0, 0.0], v: [0.0, 0.0, 1.0], poly: poly.to_vec(), h: y.1 - y.0 }
}
/// A profile in y and z over x.
fn yz(poly: &[(f64, f64)], x: (f64, f64)) -> Prism {
    Prism { at: [x.0, 0.0, 0.0], u: [0.0, 1.0, 0.0], v: [0.0, 0.0, 1.0], poly: poly.to_vec(), h: x.1 - x.0 }
}
/// `p` turned by `m` about `c`.
fn turned(p: &Prism, m: &Turn, c: V3) -> Prism {
    let d = [p.at[0] - c[0], p.at[1] - c[1], p.at[2] - c[2]];
    let r = turn(m, d);
    Prism { at: [r[0] + c[0], r[1] + c[1], r[2] + c[2]], u: turn(m, p.u), v: turn(m, p.v), ..p.clone() }
}
/// A block with a notch from below, tip at `(tx, tz)`.
fn under(tx: f64, tz: f64, feet: (f64, f64), y: (f64, f64), x: (f64, f64)) -> Prism {
    xz(&[(x.0, -1.0), (feet.0, -1.0), (tx, tz), (feet.1, -1.0), (x.1, -1.0), (x.1, 5.0), (x.0, 5.0)], y)
}
/// A block with a notch from above, tip at `(tx, tz)`.
fn over(tx: f64, tz: f64, feet: (f64, f64), y: (f64, f64), x: (f64, f64)) -> Prism {
    xz(&[(x.0, -1.0), (x.1, -1.0), (x.1, 5.0), (feet.1, 5.0), (tx, tz), (feet.0, 5.0), (x.0, 5.0)], y)
}
/// Notches along x.
fn under_x(ty: f64, tz: f64, feet: (f64, f64), x: (f64, f64)) -> Prism {
    yz(&[(-2.0, -1.0), (feet.0, -1.0), (ty, tz), (feet.1, -1.0), (8.0, -1.0), (8.0, 5.0), (-2.0, 5.0)], x)
}
fn wedge_up(tx: f64, tz: f64, feet: (f64, f64), y: (f64, f64)) -> Prism {
    xz(&[(feet.0, tz - 3.0), (feet.1, tz - 3.0), (tx, tz)], y)
}
fn wedge_down(tx: f64, tz: f64, feet: (f64, f64), y: (f64, f64)) -> Prism {
    xz(&[(feet.0, tz + 2.0), (tx, tz), (feet.1, tz + 2.0)], y)
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn of(&mut self, xs: &[f64]) -> f64 { xs[(self.next() % xs.len() as u64) as usize] }
}

fn permutations(n: usize) -> Vec<Vec<usize>> {
    if n == 0 { return vec![vec![]]; }
    let mut out = Vec::new();
    for p in permutations(n - 1) {
        for i in 0..n { let mut q = p.clone(); q.insert(i, n - 1); out.push(q); }
    }
    out.sort();
    out
}

fn scene(out: &mut impl Write, label: &str, op: Op, parts: &[Prism], pose: &Turn) {
    let mut doc = ProfileDoc::empty_derived("review 11356", Tol::witness());
    let (d, root) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    doc = d;
    let mut members = Vec::new();
    for p in parts {
        let (d, prof) = on_frame(doc, [0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], vec![p.poly.clone()]);
        let (d, e) = insert(d, Node::Extrude { profile: prof.into(), distance: len(p.h), slide: editor_core::straight() });
        let at = axes_at(turn(pose, p.at), turn(pose, p.u), turn(pose, p.v));
        let (d, q) = against(d, root, e, &at);
        doc = d;
        members.push(q);
    }
    let mut nodes = Vec::new();
    let all = permutations(parts.len());
    for order in all {
        if op == Op::Cut && order[0] != 0 { continue; }
        let list: Vec<_> = order.iter().map(|&i| members[i].into()).collect();
        let node = match op {
            Op::Meet => Node::Intersect { members: Bodies::spelled(list) },
            Op::Join => Node::Union { members: Bodies::spelled(list) },
            Op::Cut => Node::Subtract { from: members[0].into(),
                tool: Bodies::spelled(list[1..].to_vec()) },
        };
        let (d, n) = insert(doc, node);
        doc = d;
        nodes.push((order, n));
    }
    let ev = run(&doc);
    for (order, n) in nodes {
        let o: String = order.iter().map(|i| i.to_string()).collect();
        if let Some(f) = failure(&ev, n) {
            let said: String = f.to_string().chars().take(260).collect();
            writeln!(out, "{label}\t{op:?}\t{o}\tFAIL\t{}", said.replace(['\n', '\t'], " ")).unwrap();
            continue;
        }
        let Some(value) = ev.value(n) else { writeln!(out, "{label}\t{op:?}\t{o}\tNOVALUE\t").unwrap(); continue };
        let body = match &value.payload {
            editor_core::ValuePayload::Boolean(editor_core::BooleanValue::Body { body, .. }) => body.body().clone(),
            other => { let s: String = format!("{other:?}").chars().take(60).collect();
                writeln!(out, "{label}\t{op:?}\t{o}\tOTHER\t{s}").unwrap(); continue }
        };
        // A result stands in its first member's own frame; read it in the scene's.
        let f = &parts[order[0]];
        let w = [f.u[1] * f.v[2] - f.u[2] * f.v[1], f.u[2] * f.v[0] - f.u[0] * f.v[2], f.u[0] * f.v[1] - f.u[1] * f.v[0]];
        let at = |v| {
            let p = topo::readback::vertex_point(&body, v).expect("live");
            let c: V3 = core::array::from_fn(|i| f.at[i] + f.u[i] * p.x + f.v[i] * p.y + w[i] * p.z);
            format!("{:?}", c.map(|c| (c * 1e5).round() / 1e5 + 0.0))
        };
        let tag = n.to_string();
        let mut lines = Vec::new();
        for (name, entry) in table(&ev, n).iter() {
            let (kind, es) = match entry { Entry::Unique(e) => ("U", std::slice::from_ref(e)), Entry::Tied(es) => ("T", &es[..]) };
            let mut stands = Vec::new();
            for e in es {
                let mut pts: Vec<String> = match e.key {
                    EntityKey::Vertex(v) => vec!["v".into(), at(v)],
                    EntityKey::Edge(k) => { let (s, t) = body.edge_vertices(k).expect("live"); vec!["e".into(), at(s), at(t)] }
                    EntityKey::Face(f) => std::iter::once("f".into()).chain(face_vertices(&body, f).into_iter().map(at)).collect(),
                    EntityKey::Body => vec!["body".into()],
                };
                pts[1..].sort();
                stands.push(pts.join(" "));
            }
            stands.sort();
            lines.push(format!("{label}\t{op:?}\t{o}\t{kind}\t{}\t{}", stands.join(" | "), name.to_string().replace(&tag, "NODE").replace(['\n', '\t'], " ")));
        }
        lines.sort();
        for l in lines { writeln!(out, "{l}").unwrap(); }
    }
    out.flush().unwrap();
}

fn hand() -> Vec<(String, Op, Vec<Prism>)> {
    let p = bx((0.0, 8.0), (0.0, 6.0), (0.0, 2.0));
    let mut s: Vec<(String, Op, Vec<Prism>)> = Vec::new();
    let x = (-1.0, 9.0);
    let ys = [(-1.0, 7.0), (1.0, 5.0), (-1.0, 5.0), (0.0, 6.0), (0.0, 7.0), (0.0, 5.0)];
    for y in ys {
        for (tx, feet) in [(3.0, (2.0, 4.0)), (3.0, (2.5, 5.0)), (0.0, (-0.5, 1.0)), (8.0, (6.0, 8.5))] {
            s.push((format!("notch tx{tx} f{feet:?} y{y:?}"), Op::Meet, vec![p.clone(), under(tx, 2.0, feet, y, x)]));
            s.push((format!("wedge tx{tx} f{feet:?} y{y:?}"), Op::Cut, vec![p.clone(), wedge_up(tx, 2.0, feet, y)]));
            s.push((format!("stand tx{tx} f{feet:?} y{y:?}"), Op::Join, vec![p.clone(), wedge_down(tx, 2.0, feet, y)]));
        }
    }
    // Turned about the upright through a point: the tip's line runs aslant, and through corners.
    for (deg, c, n) in [(30.0_f64, [3.0, 3.0, 2.0], "mid"), (45.0, [8.0, 6.0, 2.0], "corner"), (45.0, [0.0, 0.0, 2.0], "corner0"), (0.0, [3.0, 3.0, 2.0], "zero")] {
        let m = about(2, deg.to_radians());
        let q = turned(&under(c[0], 2.0, (c[0] - 1.0, c[0] + 1.0), (-12.0, 18.0), (-20.0, 28.0)), &m, c);
        s.push((format!("aslant {n}"), Op::Meet, vec![p.clone(), q]));
        let w = turned(&wedge_up(c[0], 2.0, (c[0] - 1.0, c[0] + 1.0), (-12.0, 18.0)), &m, c);
        s.push((format!("aslant {n}"), Op::Cut, vec![p.clone(), w.clone()]));
        let w = turned(&wedge_up(c[0], 2.0, (c[0] - 1.0, c[0] + 1.0), (c[1], 18.0)), &m, c);
        s.push((format!("aslant half {n}"), Op::Cut, vec![p.clone(), w.clone()]));
    }
    // The tip's line dips: it meets the top's rim at one point.
    for deg in [10.0_f64, -10.0] {
        let m = about(0, deg.to_radians());
        s.push((format!("dipping {deg}"), Op::Meet, vec![p.clone(), turned(&under(3.0, 2.0, (2.0, 4.0), (-9.0, 15.0), x), &m, [3.0, 0.0, 2.0])]));
        s.push((format!("dipping {deg}"), Op::Cut, vec![p.clone(), turned(&wedge_up(3.0, 2.0, (2.0, 4.0), (-9.0, 15.0)), &m, [3.0, 0.0, 2.0])]));
    }
    // Two notches.
    for y in [(-1.0, 7.0), (1.0, 5.0)] {
        for z in [1.0, 2.0] {
            s.push((format!("point to point z{z} y{y:?}"), Op::Meet, vec![p.clone(), under(3.0, z, (2.0, 4.0), y, x), over(3.0, z, (2.0, 4.0), y, x)]));
            s.push((format!("point to point z{z} y{y:?}"), Op::Cut, vec![p.clone(), wedge_up(3.0, z, (2.0, 4.0), y), wedge_down(3.0, z, (2.0, 4.0), y)]));
        }
        s.push((format!("two apart y{y:?}"), Op::Meet, vec![p.clone(), under(3.0, 2.0, (2.0, 4.0), y, x), under(5.0, 2.0, (4.5, 6.0), y, x)]));
        s.push((format!("two apart y{y:?}"), Op::Cut, vec![p.clone(), wedge_up(3.0, 2.0, (2.0, 4.0), y), wedge_up(5.0, 2.0, (4.5, 6.0), y)]));
        s.push((format!("two crossing y{y:?}"), Op::Meet, vec![p.clone(), under(3.0, 2.0, (2.0, 4.0), y, x), under_x(3.0, 2.0, (2.0, 4.0), (-1.0, 9.0))]));
        s.push((format!("two crossing half y{y:?}"), Op::Meet, vec![p.clone(), under(3.0, 2.0, (2.0, 4.0), y, x), under_x(3.0, 2.0, (2.0, 4.0), (-1.0, 5.0))]));
        s.push((format!("two on one tip y{y:?}"), Op::Meet, vec![p.clone(), under(3.0, 2.0, (2.0, 4.0), y, x), under(3.0, 2.0, (1.0, 3.5), (-1.0, 4.0), x)]));
        // Thirds.
        for (n, t) in [
            ("across", bx((-1.0, 6.0), (-1.0, 8.0), (-1.0, 4.0))),
            ("ends at the tip", bx((3.0, 9.0), (-1.0, 8.0), (-1.0, 4.0))),
            ("cuts the tip", bx((-1.0, 9.0), (2.0, 8.0), (-1.0, 4.0))),
            ("same rim", bx((-1.0, 9.0), (0.0, 8.0), (-1.0, 4.0))),
            ("same top", bx((-1.0, 9.0), (-1.0, 4.0), (-1.0, 2.0))),
            ("corner at the tip", bx((3.0, 9.0), (0.0, 8.0), (-1.0, 4.0))),
            ("corner on the tip", bx((3.0, 9.0), (2.0, 8.0), (-1.0, 2.0))),
        ] {
            s.push((format!("third {n} y{y:?}"), Op::Meet, vec![p.clone(), under(3.0, 2.0, (2.0, 4.0), y, x), t.clone()]));
            s.push((format!("third {n} y{y:?}"), Op::Cut, vec![p.clone(), wedge_up(3.0, 2.0, (2.0, 4.0), y), t.clone()]));
            s.push((format!("third {n} y{y:?}"), Op::Join, vec![p.clone(), wedge_down(3.0, 2.0, (2.0, 4.0), y), t.clone()]));
        }
    }
    // Four: every order of 24.
    let y = (-1.0, 7.0);
    s.push(("four a".into(), Op::Meet, vec![p.clone(), under(3.0, 2.0, (2.0, 4.0), y, x), bx((-1.0, 6.0), (-1.0, 8.0), (-1.0, 4.0)), bx((-1.0, 9.0), (2.0, 8.0), (-1.0, 4.0))]));
    s.push(("four b".into(), Op::Meet, vec![p.clone(), under(3.0, 2.0, (2.0, 4.0), y, x), under(5.0, 2.0, (4.5, 6.0), (1.0, 5.0), x), under_x(3.0, 2.0, (2.0, 4.0), (-1.0, 9.0))]));
    s.push(("four c".into(), Op::Meet, vec![p.clone(), under(3.0, 2.0, (2.0, 4.0), y, x), over(3.0, 2.0, (2.0, 4.0), y, x), bx((-1.0, 9.0), (2.0, 8.0), (-1.0, 4.0))]));
    s.push(("four d".into(), Op::Cut, vec![p.clone(), wedge_up(3.0, 2.0, (2.0, 4.0), y), wedge_up(5.0, 2.0, (4.5, 6.0), (1.0, 5.0)), bx((-1.0, 9.0), (4.0, 8.0), (1.0, 4.0))]));
    s.push(("four e".into(), Op::Join, vec![p.clone(), wedge_down(3.0, 2.0, (2.0, 4.0), y), wedge_down(3.0, 2.0, (4.0, 5.0), y), wedge_down(5.0, 2.0, (4.0, 6.0), (1.0, 5.0))]));
    s
}

fn drawn(seed: u64) -> (String, Op, Vec<Prism>) {
    let mut r = Rng(seed);
    let op = [Op::Meet, Op::Meet, Op::Cut, Op::Join][(r.next() % 4) as usize];
    let n = 2 + (r.next() % 2) as usize;
    let p = bx((0.0, 8.0), (0.0, 6.0), (0.0, 2.0));
    let mut parts = vec![p];
    for _ in 0..n - 1 + usize::from(r.next() % 3 == 0) {
        if parts.len() == 4 { break; }
        let y0 = r.of(&[-1.0, 0.0, 1.0, 2.0, 3.0]);
        let y = (y0, y0 + r.of(&[2.0, 3.0, 4.0, 5.0, 8.0]));
        let t = r.of(&[0.0, 2.0, 3.0, 3.0, 5.0, 8.0]);
        let feet = (t - r.of(&[0.5, 1.0, 2.0]), t + r.of(&[0.5, 1.0, 1.5]));
        let z = r.of(&[2.0, 2.0, 2.0, 1.0, 0.0]);
        let along_y = r.next() % 3 != 0;
        let part = match (op, r.next() % 5) {
            (_, 0) => { let x0 = r.of(&[-1.0, 0.0, 3.0]); bx((x0, x0 + r.of(&[3.0, 5.0, 9.0])), y, (r.of(&[-1.0, 0.0, 1.0]), r.of(&[2.0, 4.0]))) }
            (Op::Meet, 1..=3) => if along_y { under(t, z, feet, y, (-3.0, 11.0)) } else { under_x(t.min(6.0), z, (t.min(6.0) - 1.0, t.min(6.0) + 1.0), (y.0, y.1 + 2.0)) },
            (Op::Meet, _) => over(t, z, feet, y, (-3.0, 11.0)),
            (Op::Cut, 1..=3) => wedge_up(t, z, feet, y),
            (Op::Cut, _) => wedge_down(t, z, feet, y),
            (Op::Join, 1..=3) => wedge_down(t, z, feet, y),
            (Op::Join, _) => under(t, 2.0, feet, y, (-3.0, 11.0)),
        };
        parts.push(part);
    }
    (format!("drawn {seed}"), op, parts)
}

#[test]
fn dump() {
    let Ok(path) = std::env::var("REVIEW_OUT") else { return };
    let env = |k: &str, d: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (part, of) = (env("REVIEW_PART", 0), env("REVIEW_OF", 1));
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut all = hand();
    all.extend((0..env("REVIEW_DRAWN", 0)).map(drawn));
    let tilt = mul(&about(2, 0.7), &mul(&about(0, 0.4), &about(1, 1.1)));
    for (i, (label, op, parts)) in all.iter().enumerate() {
        if i as u64 % of != part { continue; }
        scene(&mut out, label, *op, parts, &ID);
        if !label.starts_with("four") { {
            let parts: Vec<Prism> = parts.iter().map(|p| redrawn(p, 0.7)).collect();
            scene(&mut out, &format!("turned {label}"), *op, &parts, &tilt);
        } }
    }
}
