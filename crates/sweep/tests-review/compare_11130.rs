//! Reviewer's comparison of two heads of PR 11130: what `boolean_by_solid`
//! says over plain scenes, flat and curved, in no key. One line a scene.
//! `F64` lines carry the volume. `OK` or a fault by an oracle: the `⊔` of the
//! runs' own bodies, whose census decides every touch between two afresh.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};

use geom_core::{Affine3, Interval, Point2, Point3, Real, Tol, Vec3};
use profile::{Profile, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, BooleanOp, BooleanResult, Built, Cell, SolidKey, SweepStrategy};

const VERBS: [(BooleanOp, &str); 3] =
    [(BooleanOp::Subtract, "-"), (BooleanOp::Intersect, "&"), (BooleanOp::Union, "|")];

/// A part by its numbers.
#[derive(Clone, Debug)]
enum Part {
    Box([f64; 6]),
    /// Radius, centre in xy, z span.
    Rod(f64, [f64; 2], [f64; 2]),
    /// A rod along x: radius, centre in yz, x span.
    RodX(f64, [f64; 2], [f64; 2]),
    Ball(f64, [f64; 3]),
    /// The first less the others.
    Less(Vec<Part>),
}
use Part::*;

fn words<T: core::fmt::Debug>(e: &T) -> String {
    let s = format!("{e:?}");
    s.split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap().to_string()
}

macro_rules! at {
    ($m:ident, $t:ty, $vol:expr) => {
        mod $m {
            use super::*;
            type B = AtRestBody<$t>;
            fn n(x: f64) -> $t { <$t as Real>::from_f64(x) }
            fn v(p: [f64; 3]) -> Vec3<$t> { Vec3::new(n(p[0]), n(p[1]), n(p[2])) }
            fn fin(b: topo::Body<$t>) -> B {
                topo::finish(Built::of(b), Tol::witness()).expect("a part finishes")
            }
            fn rod(r: f64, z: [f64; 2]) -> topo::Body<$t> {
                let tol = Tol::witness();
                let lp = profile::circle(Point2::new(n(0.0), n(0.0)), n(r), tol).unwrap();
                let plane = SketchPlane::xy_at(Point3::new(n(0.0), n(0.0), n(z[0])));
                let p = Profile::new(plane, vec![lp.into()]).validate(tol).unwrap();
                extrude(&p, Extrusion::straight(n(z[1] - z[0]), ExtrudeSide::Along), tol)
                    .unwrap().body.into_body()
            }
            fn moved(b: &topo::Body<$t>, m: Affine3<$t>) -> topo::Body<$t> {
                topo::transform_rigid(b, &geom_core::test_support::rigid(&m, Tol::witness())).unwrap()
            }
            pub fn part(p: &Part) -> B {
                let tol = Tol::witness();
                match p {
                    Box(b) => fin(sweep::test_support::brick(
                        (b[0], b[1]), (b[2], b[3]), (b[4], b[5]), tol)),
                    Rod(r, c, z) => fin(moved(&rod(*r, *z), Affine3::translation(v([c[0], c[1], 0.0])))),
                    RodX(r, c, x) => {
                        let (ex, ey, ez) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
                        let mut turn = Affine3::<$t>::identity();
                        turn.linear = geom_core::Mat3::from_cols(ey, ez, ex);
                        let up = moved(&rod(*r, *x), turn);
                        fin(moved(&up, Affine3::translation(v([0.0, c[0], c[1]]))))
                    }
                    Ball(r, c) => fin(sweep::test_support::ball_poled_z_at(n(*r), v(*c), tol)),
                    Less(of) => {
                        let mut left = part(&of[0]);
                        for t in &of[1..] {
                            let Ok(BooleanResult::Body(out)) = topo::boolean_op_with(
                                BooleanOp::Subtract, &left, &part(t), SweepStrategy::Realized, tol)
                            else { panic!("a fixture's cut") };
                            left = out.body;
                        }
                        left
                    }
                }
            }
            fn all(of: &[B]) -> Result<topo::Censused<$t>, String> {
                let tol = Tol::witness();
                let mut all = topo::Assembled::<$t>::new();
                for p in of { all.graft_finished(p, None, tol).map_err(|e| format!("graft {}", words(&e)))?; }
                topo::finish_assembled(all, tol).map_err(|e| format!("finish {}", words(&e.as_slice()[0])))
            }
            fn solid(b: &topo::Body<$t>, c: Cell) -> Option<SolidKey> {
                let f = match c {
                    Cell::Vertex(v) => *b.faces_of_vertex(v)?.iter().next()?,
                    Cell::Edge(e) => b.face_of_half_edge(b.get_edge(e)?.he_plus)?,
                    Cell::Face(f) => f,
                };
                b.solid_of_face(f)
            }
            /// How many records each two solids have, by their places; a
            /// record of one pair of cells twice.
            fn between(b: &B) -> (BTreeMap<[usize; 2], usize>, usize) {
                let place: BTreeMap<_, _> = b.solids().map(|(k, _)| k).zip(0..).collect();
                let (mut out, mut seen, mut twice) = (BTreeMap::new(), BTreeSet::new(), 0);
                for row in topo::FinishedBody::records(b).rows() {
                    let mut cells = row.record.cells();
                    cells.sort();
                    if !seen.insert(cells) { twice += 1; }
                    let [Some(x), Some(y)] = cells.map(|c| solid(b, c)) else { twice += 100; continue };
                    let mut p = [place[&x], place[&y]];
                    p.sort();
                    if p[0] != p[1] { *out.entry(p).or_insert(0) += 1; }
                }
                (out, twice)
            }
            pub fn say(op: BooleanOp, a: &[Part], b: &[Part]) -> String {
                let tol = Tol::witness();
                let side = |of: &[Part]| all(&of.iter().map(part).collect::<Vec<_>>()).map(|c| c.body);
                let (a, b) = match (side(a), side(b)) {
                    (Ok(a), Ok(b)) => (a, b),
                    (a, b) => return format!("OPERAND {:?} {:?}", a.err(), b.err()),
                };
                let t0 = std::time::Instant::now();
                let runs = match topo::boolean_by_solid(op, &a, &b, SweepStrategy::Realized, tol) {
                    Ok(r) => r,
                    Err(e) => { let s = format!("{e:?}"); return format!("refused {:?} {}", e.kind(), &s[..s.len().min(260)]) }
                };
                let took = t0.elapsed();
                let Some(got) = &runs.assembled else { return "built nothing".into() };
                let shells: Vec<_> = got.solids().map(|(_, s)| s.shells.len()).collect();
                let vol: fn(&B) -> f64 = $vol;
                let bodies: Vec<_> = runs.runs.iter().map(|r| r.left.body().clone()).collect();
                let (held, twice) = between(got);
                let mut unread: BTreeMap<String, usize> = BTreeMap::new();
                for u in &runs.unread { *unread.entry(words(u)).or_insert(0) += 1; }
                let mut fault = String::new();
                if twice > 0 { fault += &format!(" TWICE{twice}"); }
                let mut fresh_said = String::new();
                match all(&bodies) {
                    Err(e) => fault += &format!(" AFRESH-REFUSED {e}"),
                    Ok(c) => {
                        let (want, _) = between(&c.body);
                        for (p, k) in &want {
                            let h = held.get(p).copied().unwrap_or(0);
                            if h == 0 && runs.unread.is_empty() { fault += &format!(" SILENT{p:?}x{k}"); }
                            else if h == 0 { fault += &format!(" unrecorded{p:?}x{k}"); }
                            else if h < *k { fault += &format!(" fewer{p:?}:{h}<{k}"); }
                        }
                        let mut f: BTreeMap<String, usize> = BTreeMap::new();
                        for u in &c.findings { *f.entry(words(u)).or_insert(0) += 1; }
                        fresh_said = format!("{f:?}");
                    }
                }
                let pair = match catch_unwind(AssertUnwindSafe(|| topo::boolean_op_with(op, &a, &b, SweepStrategy::Realized, tol))) {
                    Ok(Ok(BooleanResult::Body(o))) => format!("built {:?}", between(&o.body).0),
                    Ok(Ok(_)) => "empty".into(),
                    Ok(Err(e)) => format!("{:?}", e.kind()),
                    Err(_) => "PANIC".into(),
                };
                format!("built vol {:.4} shells {shells:?} runs {} between {held:?} rows {} unread {unread:?} @@{fault} afresh {fresh_said} pair {pair} FROM {:?} took {took:.1?}",
                    vol(got), runs.runs.len(), runs.rows.len(), runs.from)
            }
        }
    };
}
at!(f, f64, |b| topo::test_support::volume_at("a result", b, Tol::witness(), 1e-3).volume);
at!(iv, Interval, |_| 0.0);

fn scenes() -> Vec<(&'static str, Vec<Part>, Vec<Part>)> {
    let bx = |a, b, c, d, e, f| Box([a, b, c, d, e, f]);
    let pair = || vec![bx(20.0, 22.0, 0.0, 2.0, 0.0, 2.0), bx(21.0, 23.0, 0.5, 1.5, 0.5, 1.5)];
    let plate = || bx(-2.0, 2.0, -1.0, 1.0, 0.0, 0.5);
    let bored = |r| Less(vec![bx(-1.0, 1.0, -1.0, 1.0, 0.0, 1.0), Rod(r, [0.0, 0.0], [-1.0, 2.0])]);
    let ring = || Less(vec![Rod(0.8, [0.0, 0.0], [0.0, 0.4]), Rod(0.3, [0.0, 0.0], [-1.0, 2.0])]);
    let tray = || Less(vec![bx(-1.0, 1.0, -1.0, 1.0, 0.0, 1.0), bx(-0.8, 0.8, -0.8, 0.8, 0.2, 2.0)]);
    let cup = || Less(vec![bx(-1.0, 1.0, -1.0, 1.0, -1.0, 0.0), Ball(0.5, [0.0, 0.0, 0.0])]);
    let assemblies: Vec<(&'static str, Vec<Part>)> = vec![
        ("plate on posts", vec![plate(), bx(-1.8, -1.4, -0.3, 0.3, -2.0, 0.0), bx(1.4, 1.8, -0.3, 0.3, -2.0, 0.0)]),
        ("plate on round posts", vec![plate(), Rod(0.2, [-1.5, 0.0], [-2.0, 0.0]), Rod(0.2, [1.5, 0.0], [-2.0, 0.0])]),
        ("stack", vec![bx(-1.0, 1.0, -1.0, 1.0, 0.0, 0.5), bx(-0.8, 0.8, -0.8, 0.8, 0.5, 1.0), bx(-0.6, 0.6, -0.6, 0.6, 1.0, 1.5)]),
        ("stack flush", vec![bx(-1.0, 1.0, -1.0, 1.0, 0.0, 0.5), bx(-1.0, 1.0, -1.0, 1.0, 0.5, 1.0), bx(-1.0, 1.0, -1.0, 1.0, 1.0, 1.5)]),
        ("lid on tray", vec![tray(), bx(-1.0, 1.0, -1.0, 1.0, 1.0, 1.2)]),
        ("block in tray", vec![tray(), bx(-0.8, 0.0, -0.8, 0.0, 0.2, 0.6)]),
        ("pin in hole, clear", vec![bored(0.4), Rod(0.3, [0.0, 0.0], [-0.5, 1.5])]),
        ("pin in hole, fits", vec![bored(0.4), Rod(0.4, [0.0, 0.0], [-0.5, 1.5])]),
        ("ring on rod, clear", vec![ring(), Rod(0.25, [0.0, 0.0], [-1.0, 1.5])]),
        ("ring on plate", vec![ring(), bx(-1.0, 1.0, -1.0, 1.0, -0.5, 0.0)]),
        ("ball on plate", vec![plate(), Ball(0.4, [0.3, 0.1, 0.9])]),
        ("ball in cup", vec![cup(), Ball(0.5, [0.0, 0.0, 0.0])]),
        ("drum lying on plate", vec![plate(), RodX(0.3, [0.1, 0.8], [-0.7, 0.9])]),
        ("two drums kiss", vec![Rod(0.4, [0.0, 0.0], [0.0, 1.0]), Rod(0.4, [0.8, 0.0], [0.2, 1.3])]),
        ("bolt sunk in plate", vec![plate(), Rod(0.2, [0.3, 0.2], [0.2, 1.5])]),
        ("crossed drums", vec![Rod(0.4, [0.0, 0.0], [-1.0, 1.0]), RodX(0.3, [0.05, 0.02], [-1.0, 1.0])]),
        ("overlap beside a rest", vec![plate(), bx(-1.0, 0.0, -0.5, 0.5, 0.3, 1.0), bx(0.2, 1.0, -0.5, 0.5, 0.5, 1.0)]),
        ("ball sunk, drum resting", vec![plate(), Ball(0.4, [-0.8, 0.1, 0.6]), Rod(0.3, [0.6, 0.1], [0.5, 1.2])]),
    ];
    let tools: Vec<(&'static str, Vec<Part>)> = vec![
        ("square post", vec![bx(-0.11, 0.13, -0.12, 0.1, -3.0, 3.0)]),
        ("round post", vec![Rod(0.1, [0.02, 0.01], [-3.0, 3.0])]),
        ("half space", vec![bx(0.07, 5.0, -5.0, 5.0, -5.0, 5.0)]),
        ("slab", vec![bx(-5.0, 5.0, -5.0, 5.0, 0.33, 0.44)]),
        ("ball", vec![Ball(0.35, [0.41, 0.13, 0.52])]),
        ("touches an edge", vec![bx(2.0, 3.0, 1.0, 2.0, 0.1, 0.4)]),
        ("small on top", vec![bx(-0.31, -0.07, -0.21, 0.09, 0.5, 0.8)]),
        ("far", vec![bx(9.0, 10.0, 9.0, 10.0, 9.0, 10.0)]),
    ];
    let mut out = Vec::new();
    for (s, a) in &assemblies {
        for (t, b) in &tools {
            out.push((format!("{s} / {t}"), a.clone(), b.clone()));
            let mut with = a.clone();
            with.extend(pair());
            out.push((format!("{s} + pair / {t}"), with, b.clone()));
        }
        // Its first piece against the rest of it, as the two operands.
        let (x, y) = a.split_at(1);
        out.push((format!("{s} parted"), x.to_vec(), y.to_vec()));
        let mut with = x.to_vec();
        with.extend(pair());
        out.push((format!("{s} parted, a pair beside"), with, y.to_vec()));
        let mut with = y.to_vec();
        with.extend(pair());
        out.push((format!("{s} parted, a pair beside the rest"), x.to_vec(), with));
    }
    // Meets of two pairs that overlap, a piece of each touching across.
    let wide = |a: f64, b: f64| bx(a, b, -1.5, 1.5, -1.5, 1.5);
    let across: Vec<(&'static str, Part, Part)> = vec![
        ("rods end to end", RodX(0.4, [0.0, 0.0], [-2.0, 0.0]), RodX(0.4, [0.0, 0.0], [0.0, 2.0])),
        ("a ball against a wall", Ball(0.5, [-0.5, 0.0, 0.0]), bx(0.0, 2.0, -1.0, 1.0, -1.0, 1.0)),
        ("a rod against a wall", Rod(0.5, [-0.5, 0.0], [-1.0, 1.0]), bx(0.0, 2.0, -0.7, 0.9, -0.8, 0.6)),
        ("two balls kiss", Ball(0.5, [-0.5, 0.0, 0.0]), Ball(0.6, [0.6, 0.0, 0.0])),
        ("two rods cross and kiss", Rod(0.5, [-0.5, 0.0], [-1.0, 1.0]), RodX(0.5, [0.0, 0.0], [0.0, 2.0])),
        ("a pin in a bore", Rod(0.4, [0.0, 0.0], [-0.5, 0.9]), bored(0.4)),
        ("a pin over a bore", Rod(0.6, [0.0, 0.0], [1.0, 1.4]), bored(0.4)),
        ("a corner on a face", bx(-1.0, 0.0, 0.0, 1.0, 0.0, 1.0), bx(0.0, 1.0, 1.0, 1.4, 1.0, 1.4)),
        ("an edge on a face", bx(-1.0, 0.0, 0.0, 1.0, -1.0, 1.0), bx(0.0, 1.0, 1.0, 1.4, -0.4, 0.4)),
    ];
    for (what, p, t) in across {
        out.push((format!("meet across: {what}"), vec![p.clone(), wide(-1.4, 1.45)], vec![wide(-1.3, 1.35), t.clone()]));
        out.push((format!("union across: {what}"), vec![p, bx(30.0, 31.0, 0.0, 1.0, 0.0, 1.0), bx(30.5, 31.5, 0.2, 0.8, 0.2, 0.8)], vec![t]));
    }
    out.into_iter().map(|(s, a, b)| (&*String::leak(s), a, b)).collect()
}

fn run(tag: &str, say: fn(BooleanOp, &[Part], &[Part]) -> String) {
    std::panic::set_hook(std::boxed::Box::new(|_| {}));
    let part: usize = std::env::var("C_PART").map_or(0, |x| x.parse().unwrap());
    let of: usize = std::env::var("C_OF").map_or(1, |x| x.parse().unwrap());
    let only = std::env::var("C_ONLY").unwrap_or_default();
    for (k, (what, a, b)) in scenes().into_iter().enumerate() {
        if k % of != part || !what.contains(&only) { continue; }
        for (op, sign) in VERBS {
            for (way, x, y) in [("", &a, &b), ("~", &b, &a)] {
                if way == "~" && op != BooleanOp::Subtract && !what.contains("across") { continue; }
                let said = catch_unwind(AssertUnwindSafe(|| say(op, x, y)));
                println!("{tag} [{what}] {sign}{way}: {}", said.unwrap_or_else(|_| "PANIC".into()));
            }
        }
    }
}

#[test]
fn compare_f64() { run("F64", f::say); }

#[test]
fn compare_interval() { run("IV", iv::say); }
