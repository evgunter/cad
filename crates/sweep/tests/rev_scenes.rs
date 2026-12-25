//! Scene runner of a review of PR 11074: reads `REV_SCENES` (a file of
//! `name<TAB>expr`), builds each expression and prints what it is.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use geom_core::{Affine3, Bounds, Decide, Interval, Point3, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};
use topo::{AtRestPolicy, Body, BooleanOp, BooleanResult, Built, Operand, SweepStrategy};

#[derive(Debug, Clone)]
enum S {
    A(String),
    L(Vec<S>),
}
fn parse(t: &mut std::iter::Peekable<std::vec::IntoIter<String>>) -> S {
    let x = t.next().unwrap();
    if x == "(" {
        let mut v = vec![];
        while t.peek().unwrap() != ")" {
            v.push(parse(t));
        }
        t.next();
        S::L(v)
    } else {
        S::A(x)
    }
}
fn num(s: &S) -> f64 {
    match s {
        S::A(a) => a.parse().unwrap(),
        S::L(_) => panic!("number"),
    }
}
enum V<T: AtRestPolicy> {
    Empty,
    Body(T::Finished, String),
}
trait Lane: Decide + Bounds + AtRestPolicy {
    fn cyl(_r: f64, _h: f64) -> Body<Self> {
        panic!("no cylinder at this lane")
    }
    fn say(b: &Self::Finished) -> String;
}
impl Lane for f64 {
    fn cyl(r: f64, h: f64) -> Body<f64> {
        use profile::{Profile, SketchPlane};
        let tol = Tol::witness();
        let lp = profile::circle(geom_core::Point2::new(0.0, 0.0), r, tol).unwrap();
        let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, -h));
        let p = Profile::new(plane, vec![lp.into()]).validate(tol).unwrap();
        sweep::extrude(
            &p,
            sweep::Extrusion::straight(2.0 * h, sweep::ExtrudeSide::Along),
            tol,
        )
        .unwrap()
        .body
        .into_body()
    }
    fn say(b: &Self::Finished) -> String {
        let m = topo::test_support::volume_at("result", b, Tol::witness(), 1e-6);
        format!("v={:.7} a={:.6}", m.volume, m.surface_area)
    }
}
impl Lane for Interval {
    fn say(_: &Self::Finished) -> String {
        "v=nan a=nan".into()
    }
}
fn fin<T: Lane>(b: Body<T>) -> Result<V<T>, String> {
    T::finish(Built::of(b), Tol::witness())
        .map(|b| V::Body(b, String::new()))
        .map_err(|e| format!("FINISH {e:?}"))
}
fn eval<T: Lane>(s: &S) -> Result<V<T>, String> {
    let tol = Tol::witness();
    let S::L(v) = s else { panic!("expr") };
    let S::A(h) = &v[0] else { panic!("head") };
    let n = |i: usize| num(&v[i]);
    let f = |x: f64| T::from_f64(x);
    match h.as_str() {
        "b" => fin(sweep::test_support::brick::<T>(
            (n(1), n(2)),
            (n(3), n(4)),
            (n(5), n(6)),
            tol,
        )),
        "p" => {
            let pts: Vec<(f64, f64)> = v[3..].chunks(2).map(|c| (num(&c[0]), num(&c[1]))).collect();
            fin(topo::test_support::prism_z::<T>(&pts, n(1), n(2), tol).body)
        }
        "s" => fin(sweep::test_support::ball_poled_z_at::<T>(
            f(n(1)),
            Vec3::new(f(n(2)), f(n(3)), f(n(4))),
            tol,
        )),
        // (c r half cx cy cz ax ay az angle)
        "c" => {
            let b = T::cyl(n(1), n(2));
            let o = Point3::new(f(0.0), f(0.0), f(0.0));
            let b = if v.len() > 6 && n(9) != 0.0 {
                topo::transform_rigid(
                    &b,
                    &geom_core::test_support::rigid(
                        &Affine3::rotation_about_axis(
                            o,
                            Vec3::new(f(n(6)), f(n(7)), f(n(8))),
                            f(n(9)),
                        ),
                        tol,
                    ),
                )
                .unwrap()
            } else {
                b
            };
            let t = Affine3::translation(Vec3::new(f(n(3)), f(n(4)), f(n(5))));
            fin(topo::transform_rigid(&b, &geom_core::test_support::rigid(&t, tol)).unwrap())
        }
        "+" => {
            let mut all = topo::Assembled::<T>::new();
            for e in &v[1..] {
                match eval::<T>(e)? {
                    V::Empty => {}
                    V::Body(b, _) => {
                        all.graft_finished(&b, None, tol)
                            .map_err(|e| format!("GRAFT {e:?}"))?;
                    }
                }
            }
            topo::finish_assembled(all, tol)
                .map(|a| V::Body(a.body, String::new()))
                .map_err(|e| format!("ASSEMBLE {:?}", e.as_slice()))
        }
        "-" | "&" | "u" => {
            let op = match h.as_str() {
                "-" => BooleanOp::Subtract,
                "&" => BooleanOp::Intersect,
                _ => BooleanOp::Union,
            };
            let (V::Body(a, _), V::Body(b, _)) = (eval::<T>(&v[1])?, eval::<T>(&v[2])?) else {
                return Err("empty operand".into());
            };
            match topo::boolean_op_with(op, &a, &b, SweepStrategy::Realized, tol) {
                Ok(BooleanResult::Empty) => Ok(V::Empty),
                Ok(BooleanResult::Body(out)) => {
                    let mut why = String::new();
                    let nm = &out.naming;
                    let bad = nm
                        .edge_classes
                        .iter()
                        .filter(|r| r.operand == Operand::B && b.get_edge(r.edge).is_none())
                        .count();
                    if bad > 0 {
                        why += &format!(" BADCLASS{bad}");
                    }
                    let div: std::collections::BTreeMap<_, _> =
                        nm.face_fragments_b.rows().iter().copied().collect();
                    for r in nm.discards.iter().filter(|r| r.operand == Operand::B) {
                        let mut x = r.face;
                        while let Some(&y) = div.get(&x) {
                            x = y;
                        }
                        if b.get_face(x).is_none() {
                            why += " BADDISCARD";
                        }
                        let _ = out.lost.of(r);
                    }
                    if nm.discards.len() != out.holdings.lost_rows().len() {
                        why += " BADHOLD";
                    }
                    Ok(V::Body(out.body, why))
                }
                Err(e) => Err(format!(
                    "{:?}|{e}|{}",
                    e.kind(),
                    format!("{e:?}").chars().take(500).collect::<String>()
                )),
            }
        }
        other => panic!("head {other}"),
    }
}
fn run<T: Lane>(expr: &S) -> String {
    let t = std::time::Instant::now();
    let r = catch_unwind(AssertUnwindSafe(|| match eval::<T>(expr) {
        Ok(V::Empty) => "OK n=0 sh=[] v=0 a=0".to_string(),
        Ok(V::Body(b, why)) => {
            let sh: Vec<usize> = b.solids().map(|(_, s)| s.shells.len()).collect();
            let built = t.elapsed().as_millis();
            format!(
                "OK n={} sh={sh:?} {}{why} build_ms={built}",
                sh.len(),
                T::say(&b)
            )
            .replace(", ", ",")
        }
        Err(e) => format!("ERR {}", e.replace('\n', " ")),
    }))
    .unwrap_or_else(|p| {
        format!(
            "PANIC {}",
            p.downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_string()))
                .unwrap_or_default()
                .replace('\n', " ")
        )
    });
    format!("{r}\t{}", t.elapsed().as_millis())
}

#[test]
fn scenes() {
    let Ok(path) = std::env::var("REV_SCENES") else {
        return;
    };
    let interval = std::env::var("REV_LANE").is_ok_and(|l| l == "interval");
    let lines: Vec<String> = std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    let threads: usize = std::env::var("REV_THREADS").map_or(2, |t| t.parse().unwrap());
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..threads {
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn_scoped(s, || {
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(line) = lines.get(i) else { break };
                        let Some((name, e)) = line.split_once('\t') else {
                            continue;
                        };
                        let toks: Vec<String> = e
                            .replace('(', " ( ")
                            .replace(')', " ) ")
                            .split_whitespace()
                            .map(String::from)
                            .collect();
                        let expr = parse(&mut toks.into_iter().peekable());
                        let r = if interval {
                            run::<Interval>(&expr)
                        } else {
                            run::<f64>(&expr)
                        };
                        println!("@@{name}\t{r}");
                    }
                })
                .unwrap();
        }
    });
}

/// The review's findings as rows: what each expression has to build, by the
/// per-piece rule or by the closed form. Red at the commit under review.
const FINDINGS: &[(&str, &str, usize, f64)] = &[
    // A wrong body: `q` (the second piece) loses its pocket, 31 for 30.
    (
        "cut of overlapping pieces: both",
        "(- (+ (b 1 2 0 3 1 5) (b 0 3 0 3 0 4)) (+ (b 0 3 2 3 0 5) (b 1 2 1 3 2 3)))",
        2,
        30.0,
    ),
    (
        "the same cut, first piece alone",
        "(- (b 1 2 0 3 1 5) (+ (b 0 3 2 3 0 5) (b 1 2 1 3 2 3)))",
        1,
        7.0,
    ),
    (
        "the same cut, second piece alone",
        "(- (b 0 3 0 3 0 4) (+ (b 0 3 2 3 0 5) (b 1 2 1 3 2 3)))",
        1,
        23.0,
    ),
    (
        "the same, no shared coordinate, the tool one solid",
        "(- (+ (b 1.36 3.65 0.95 3.66 0.58 3.58) (b 0.17 3.94 1.04 3.93 0.42 3.57)) (u (b 0.46 3.66 1.7 3.44 0.1 3.83) (b 0.92 3.53 1.6 2.3 0.96 3.12)))",
        3,
        22.412_415,
    ),
    // Right at the merge base, refused here.
    (
        "two balls that touch at a point",
        "(- (b -1 2 -1 1 -1 1) (+ (s .5 0 0 0) (s .5 1 0 0)))",
        1,
        12.0 - std::f64::consts::PI / 3.0,
    ),
    (
        "an overlap outside the target beside a seat",
        "(- (b 2 4 1 4 0 1) (+ (b 1 2 2 3 0 2) (b 0 2 0 3 0 1) (b 2 3 3 5 0 1)))",
        1,
        5.0,
    ),
    (
        "a meet that one piece alone holds",
        "(& (+ (b 0 2 1 2 0 1) (b 0 1 0 2 0 1)) (b 0 2 0 1 0 1))",
        1,
        1.0,
    ),
    // The tool's pieces in another order: `p, k, q` builds, `q, k, p` refuses.
    (
        "a seat and an overlap, p k q",
        "(- (b 0 10 0 10 0 10) (+ (b 0 4 -3 -1 1 3) (b 1 3 -1 2 1 3) (b 2 3.5 -2 1 1 3)))",
        1,
        991.0,
    ),
    (
        "a seat and an overlap, q k p",
        "(- (b 0 10 0 10 0 10) (+ (b 2 3.5 -2 1 1 3) (b 1 3 -1 2 1 3) (b 0 4 -3 -1 1 3)))",
        1,
        991.0,
    ),
];

#[test]
fn findings() {
    let mut red = vec![];
    for (name, e, solids, volume) in FINDINGS {
        let toks: Vec<String> = e
            .replace('(', " ( ")
            .replace(')', " ) ")
            .split_whitespace()
            .map(String::from)
            .collect();
        let got = run::<f64>(&parse(&mut toks.into_iter().peekable()));
        let read = got
            .strip_prefix(&format!("OK n={solids} "))
            .and_then(|r| r.split("v=").nth(1)?.split(' ').next()?.parse::<f64>().ok());
        let ok = read.is_some_and(|v| (v - volume).abs() < 1e-5);
        println!(
            "{} {name}: want {volume}, got {got}",
            if ok { "ok " } else { "RED" }
        );
        if !ok {
            red.push(*name);
        }
    }
    assert!(red.is_empty(), "{red:?}");
}
