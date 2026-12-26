//! Review probe for PR 11081: the same bodies, read by whichever topo it is built against.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::panic,
    clippy::expect_used,
    missing_docs
)]
use geom_core::test_support::RawEnds as _;
use geom_core::{Point2, Point3, RigidMotion, Tol, Vec3};
use profile::{ProfileLoop, RawLoop as _, SketchPlane};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support::{ball_poled, brick, corners, extruded, prism_on, sketch_from_axes};
use topo::{AtRestBody, Body, BooleanResult, ValidationError};

type A = AtRestBody<f64>;
fn tol() -> Tol {
    Tol::witness()
}
fn eps() -> f64 {
    tol().eps()
}
fn fin(b: Body<f64>) -> Result<A, String> {
    topo::finish(topo::Built::of(b), tol()).map_err(|e| format!("NF{}", kinds(e.as_slice())))
}
fn kinds(v: &[ValidationError]) -> String {
    if std::env::var_os("VERB").is_some() {
        for e in v {
            eprintln!(
                "   {}",
                format!("{e:?}").chars().take(700).collect::<String>()
            );
        }
    }
    let mut k: Vec<String> = v
        .iter()
        .map(|e| {
            let s = format!("{e:?}");
            let head: String = s.chars().take_while(|c| c.is_alphanumeric()).collect();
            let extra = match e {
                ValidationError::UnrecordedContact { contact, .. } => {
                    format!(
                        ":{}",
                        format!("{contact:?}")
                            .chars()
                            .take_while(|c| c.is_alphanumeric())
                            .collect::<String>()
                    )
                }
                ValidationError::BoundaryCrossesItselfUndecided { why, .. } => format!(":{why:?}"),
                _ => String::new(),
            };
            format!("{head}{extra}")
        })
        .collect();
    k.sort();
    let mut out: Vec<(String, usize)> = vec![];
    for x in k {
        match out.last_mut() {
            Some(l) if l.0 == x => l.1 += 1,
            _ => out.push((x, 1)),
        }
    }
    format!("{out:?}")
}
fn op(r: Result<BooleanResult<f64>, topo::BooleanError>) -> Result<A, String> {
    match r {
        Ok(BooleanResult::Body(b)) => Ok(b.body),
        Ok(BooleanResult::Empty) => Err("EMPTY".into()),
        Err(e) => {
            let s = format!("{e:?}");
            Err(format!("OPERR {}", s.chars().take(150).collect::<String>()))
        }
    }
}
fn uni(a: &A, b: &A) -> Result<A, String> {
    op(topo::union(a, b, tol()))
}
fn sub(a: &A, b: &A) -> Result<A, String> {
    op(topo::subtract(a, b, tol()))
}
fn int(a: &A, b: &A) -> Result<A, String> {
    op(topo::intersect(a, b, tol()))
}
/// The finished body under the census with its own records.
fn census(a: &A) -> String {
    match a.validate_pseudomanifold(a.records(), tol()) {
        Ok(()) => "ok".into(),
        Err(e) => kinds(&e),
    }
}
fn recs(a: &A) -> String {
    let mut v: Vec<String> = a
        .records()
        .rows()
        .iter()
        .map(|r| {
            let c = r.record.cells();
            c.iter()
                .map(|c| match c {
                    topo::Cell::Vertex(_) => 'V',
                    topo::Cell::Edge(_) => 'E',
                    topo::Cell::Face(_) => 'F',
                })
                .collect()
        })
        .collect();
    v.sort();
    v.join(",")
}
fn assembled(parts: &[&A]) -> String {
    let mut j = topo::Assembled::<f64>::new();
    for p in parts {
        if let Err(e) = j.graft_finished(p, None, tol()) {
            return format!("GRAFT {e:?}");
        }
    }
    match topo::finish_assembled(j, tol()) {
        Ok(c) => format!("ASM findings {} recs {}", kinds(&c.findings), recs(&c.body)),
        Err(e) => format!("ASM-NF{}", kinds(e.as_slice())),
    }
}
fn say(tag: &str, f: impl FnOnce() -> String) {
    let r = catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|p| {
        let s = p
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default();
        format!("PANIC {}", s.chars().take(160).collect::<String>())
    });
    println!("{tag} :: {}", r.replace('\n', " "));
}
fn show(r: Result<A, String>) -> String {
    match r {
        Ok(a) => format!(
            "OK solids {} recs {} census {}",
            a.solids().count(),
            recs(&a),
            census(&a)
        ),
        Err(e) => e,
    }
}
fn poly(pts: &[(f64, f64)], z: (f64, f64)) -> A {
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z.0));
    let o = ProfileLoop::polygon(pts.iter().map(|&(x, y)| Point2::new(x, y)));
    fin(extruded(plane, vec![o], z.1 - z.0, tol())).unwrap()
}
/// Polygon in (z,y), extruded along x.
fn poly_x(pts: &[(f64, f64)], x: (f64, f64)) -> A {
    // sketch u = z axis... keep right-handed: u=y, v=z, normal=x
    let plane = sketch_from_axes(
        Point3::new(x.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        tol(),
    );
    let mut p: Vec<(f64, f64)> = pts.iter().map(|&(z, y)| (y, z)).collect();
    p.reverse();
    fin(prism_on(plane, corners::<f64>(&p), x.1 - x.0, tol())).unwrap()
}
fn bx(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> A {
    fin(brick(x, y, z, tol())).unwrap()
}

/// Claim 5: a web through a slab whose every meeting reads in band.
fn thorn(d: f64) -> (A, A) {
    let (w, t) = (0.2, 1.3);
    let web = int(
        &poly(&[(-w, -t), (w, -t), (1.5, 0.0), (-1.5, 0.0)], (-4.0, 4.0)),
        &poly_x(&[(-1.5, -t), (1.5, -t), (w, 0.0), (-w, 0.0)], (-4.0, 4.0)),
    )
    .expect("web");
    let head = bx((-2.0, 2.0), (0.0, 1.0), (-2.0, 2.0));
    let foot = bx((-2.0, 2.0), (-t - 1.0, -t), (-2.0, 2.0));
    let x = uni(&uni(&web, &head).expect("web+head"), &foot).expect("+foot");
    let s = 1.5 + d;
    let slab = int(
        &poly(
            &[(-s - t, -t), (s + t, -t), (s, 0.0), (-s, 0.0)],
            (-8.0, 8.0),
        ),
        &poly_x(
            &[(-s, -t), (s, -t), (s + t, 0.0), (-s - t, 0.0)],
            (-8.0, 8.0),
        ),
    )
    .expect("slab");
    (x, slab)
}
struct Rng(u64);
impl Rng {
    fn n(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.n() % n as u64) as usize
    }
    fn u(&mut self) -> f64 {
        (self.n() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn jit(&mut self) -> f64 {
        const K: [f64; 14] = [
            0.0, 0.0, 0.0, 0.0, 0.5, 0.9, 1.2, 2.0, 3.0, 6.0, 9.0, 12.0, 25.0, 60.0,
        ];
        let s = if self.n() & 1 == 0 { 1.0 } else { -1.0 };
        s * K[self.below(14)] * eps()
    }
}
/// A profile with a flat underside at y=0 from x0..x1, and random things above; optionally a tongue below.
fn seat_prof(r: &mut Rng, x0: f64, up: f64) -> Vec<(f64, f64)> {
    let w = 1.0 + r.below(3) as f64 * 0.5;
    let mut p = vec![(x0 + r.jit(), 0.0), (x0 + w + r.jit(), 0.0)];
    match r.below(5) {
        0 => {
            p.push((x0 + w, up));
            p.push((x0, up));
        }
        1 => {
            p.push((x0 + w + 0.4, up * 0.5));
            p.push((x0, up));
        }
        2 => {
            let q = r.jit();
            p.push((x0 + w + 0.6, q));
            p.push((x0 + w + 0.6, up));
            p.push((x0, up));
        } // neighbour in band of coplanar
        3 => {
            let q = 8.0 * r.jit();
            p.push((x0 + w + 0.6, up * 0.02 + q));
            p.push((x0 + w, up));
            p.push((x0, up));
        }
        _ => {
            p.push((x0 + w, up));
            p.push((x0 + w * 0.5, up * 0.4));
            p.push((x0, up));
        }
    }
    p
}
fn flip(p: Vec<(f64, f64)>, y: f64) -> Vec<(f64, f64)> {
    let mut q: Vec<_> = p.into_iter().map(|(x, v)| (x, y - v)).collect();
    q.reverse();
    q
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let args: Vec<String> = std::env::args().collect();
    let what = args.get(1).cloned().unwrap_or_default();
    let n: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(50);
    let from: u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let e = eps();
    println!("# eps {e}");
    if what == "thorn" {
        for k in [
            -1e8, -100.0, -5.0, -1.3, -1.2, -1.1, -0.5, 0.0, 0.5, 1.05, 1.1, 1.2, 1.3, 1.4, 1.6,
            2.0, 3.0, 5.0, 30.0, 1e6,
        ] {
            say(&format!("thorn d={k}e"), || {
                let (x, s) = thorn(k * e);
                assembled(&[&x, &s])
            });
        }
    }
    if what == "efgate" {
        efgate();
    }
    if what == "cells" {
        cells(n, from);
    }
    if what == "near" {
        near();
    }
    if what == "tip" {
        tip();
    }
    if what == "staple" {
        staple();
    }
    if what == "web" {
        web();
    }
    if what == "cost" {
        cost(n as usize);
    }
    if what == "hook" {
        hook();
    }
    if what == "ball" {
        ball_cases();
    }
    if what == "seats" {
        for seed in from..from + n {
            say(&format!("seats {seed}"), || {
                let mut r = Rng(seed);
                let a = poly(
                    &seat_prof(&mut r, 0.0, 1.0),
                    (0.0 + r.jit(), 1.0 + r.below(2) as f64 + r.jit()),
                );
                let x0 = [-0.5, 0.0, 0.5, 1.0][r.below(4)];
                let z0 = [-0.5, 0.0, 0.25][r.below(3)];
                let b = poly(
                    &flip(seat_prof(&mut r, x0, 1.0), 0.0),
                    (z0 + r.jit(), z0 + 1.0 + r.jit()),
                );
                let c = r.below(3);
                if c == 0 {
                    format!("asm {}", assembled(&[&a, &b]))
                } else if c == 1 {
                    format!("uni {}", show(uni(&a, &b)))
                } else {
                    let host = bx((-6.0, 6.0), (-6.0, 6.0), (-6.0, 6.0));
                    match sub(&host, &a) {
                        Ok(h) => format!("voids {}", show(sub(&h, &b))),
                        Err(x) => format!("void1 {x}"),
                    }
                }
            });
        }
    }
    if what == "tets" {
        tets(n, from);
    }
    if what == "grid" {
        grid(n, from);
    }
    if what == "arcs" {
        arcs(n, from);
    }
}

fn ball(r: f64, c: [f64; 3], pole: [f64; 3]) -> A {
    fin(ball_poled(
        r,
        Vec3::new(c[0], c[1], c[2]),
        Vec3::new(pole[0], pole[1], pole[2]).normalize(),
        tol(),
    ))
    .unwrap()
}
fn ball_cases() {
    let poles = [
        ("generic", [1.0, 2.0, 3.0]),
        ("x", [1.0, 0.0, 0.0]),
        ("y", [0.0, 1.0, 0.0]),
        ("z", [0.0, 0.0, 1.0]),
        ("yz", [0.0, 1.0, 1.0]),
    ];
    let hosts: Vec<(String, Box<dyn Fn() -> A>)> = {
        let mut v: Vec<(String, Box<dyn Fn() -> A>)> = vec![];
        v.push((
            "block".into(),
            Box::new(|| bx((-5.0, 1.0), (-5.0, 5.0), (-5.0, 5.0))),
        ));
        v.push((
            "split-side block".into(),
            Box::new(|| {
                poly(
                    &[
                        (-5.0, -5.0),
                        (1.0, -5.0),
                        (1.0, 0.0),
                        (1.0, 5.0),
                        (-5.0, 5.0),
                    ],
                    (-5.0, 5.0),
                )
            }),
        ));
        for (n, p) in poles {
            v.push((
                format!("ball-{n}"),
                Box::new(move || ball(3.0, [-2.0, 0.0, 0.0], p)),
            ));
        }
        v
    };
    for (hn, h) in &hosts {
        for (vn, vp) in poles {
            let hollow = |d: f64| sub(&h(), &ball(1.0, [0.0 + d, 0.0, 0.0], vp));
            for k in [0.0, 0.5, -0.5, -3.0, -20.0, 3.0] {
                say(&format!("hollow {hn} void-{vn} {k}e"), || {
                    show(hollow(k * eps()))
                });
            }
            for (yn, yp) in poles.iter().take(3) {
                for k in [0.0, 0.7] {
                    say(&format!("past {hn} void-{vn} out-{yn} {k}e"), || {
                        let x = match hollow(0.0) {
                            Ok(x) => x,
                            Err(e) => return format!("no hollow {e}"),
                        };
                        let y = ball(1.0, [2.0 + k * eps(), 0.0, 0.0], *yp);
                        let mut s =
                            format!("uni {} || asm {}", show(uni(&x, &y)), assembled(&[&x, &y]));
                        let p = bx((1.0, 4.0), (-1.0, 1.0), (-1.0, 1.0));
                        s += &format!(
                            " || plate uni {} asm {}",
                            show(uni(&x, &p)),
                            assembled(&[&x, &p])
                        );
                        s
                    });
                }
            }
        }
    }
    // two voids touching in a host
    for (vn, vp) in poles {
        for k in [0.0, 0.5, -0.5, 3.0, -3.0, 30.0] {
            say(&format!("twovoids {vn} {k}e"), || {
                let h = bx((-6.0, 6.0), (-6.0, 6.0), (-6.0, 6.0));
                let one = match sub(&h, &ball(1.0, [0.0; 3], [1.0, 2.0, 3.0])) {
                    Ok(x) => x,
                    Err(e) => return e,
                };
                show(sub(&one, &ball(2.0, [3.0 + k * eps(), 0.0, 0.0], vp)))
            });
            // ball in a hollow of near-equal radius
            for g in [1e-9, 5e-9, 2e-8, 1e-6, 1e-3, 0.1] {
                say(&format!("nested {vn} gap {g} {k}e"), || {
                    let h = bx((-6.0, 6.0), (-6.0, 6.0), (-6.0, 6.0));
                    let one = match sub(&h, &ball(1.0 + g, [0.0; 3], [1.0, 2.0, 3.0])) {
                        Ok(x) => x,
                        Err(e) => return e,
                    };
                    let b = ball(1.0, [g + k * eps(), 0.0, 0.0], vp);
                    format!(
                        "asm {} || uni {}",
                        assembled(&[&one, &b]),
                        show(uni(&one, &b))
                    )
                });
            }
        }
    }
}

/// Sound seats: a part astride a plate, its end edge a few eps from a shallow reflex corner of the plate.
/// `legs`: an end cap that goes on down past the plate's sides, clear of it; `arch`: its top is an arc; else a plain block.
fn hook() {
    for shape in ["plain", "legs", "arch"] {
        for slope in [0.1, 0.3, 1.0] {
            for k in [-20.0, -5.0, -3.0, -1.5, -0.5, 0.0, 0.5, 1.5, 3.0, 5.0, 20.0] {
                say(&format!("hook {shape} slope {slope} k {k}"), || {
                    (|| {
                        // The plate's plan in (x, z), its reflex corner at (0, 1): extruded down in y.
                        let up = 1.0 + 2.0 * slope;
                        let plane = sketch_from_axes(
                            Point3::new(0.0, 0.0, 0.0),
                            Vec3::new(1.0, 0.0, 0.0),
                            Vec3::new(0.0, 0.0, 1.0),
                            tol(),
                        );
                        // u × v = x × z = −y, so it extrudes down.
                        let plate = fin(prism_on(
                            plane,
                            corners::<f64>(&[
                                (-2.0, -3.0),
                                (2.0, -3.0),
                                (2.0, up),
                                (0.0, 1.0),
                                (-2.0, up),
                            ]),
                            1.0,
                            tol(),
                        ))?;
                        let z = (-1.0, 1.0 + k * eps());
                        let part = match shape {
                            "plain" => poly(&[(-3.0, 0.0), (3.0, 0.0), (3.0, 1.0), (-3.0, 1.0)], z),
                            "legs" => poly(
                                &[
                                    (-3.0, -0.5),
                                    (-2.5, -0.5),
                                    (-2.5, 0.0),
                                    (2.5, 0.0),
                                    (2.5, -0.5),
                                    (3.0, -0.5),
                                    (3.0, 1.0),
                                    (-3.0, 1.0),
                                ],
                                z,
                            ),
                            _ => {
                                let v = [
                                    ((-3.0, 0.0), 0.0),
                                    ((3.0, 0.0), 0.0),
                                    ((3.0, 1.0), 0.3),
                                    ((-3.0, 1.0), 0.0),
                                ];
                                let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z.0));
                                fin(prism_on(
                                    plane,
                                    v.iter()
                                        .map(|&((x, y), b)| (Point2::new(x, y), b))
                                        .collect(),
                                    z.1 - z.0,
                                    tol(),
                                ))?
                            }
                        };
                        Ok::<_, String>(assembled(&[&plate, &part]))
                    })()
                    .unwrap_or_else(|e: String| e)
                });
            }
        }
    }
}

/// `n` parts on one plate, and one block with `n` pairs of voids touching corner to corner.
fn cost(n: usize) {
    let t = |tag: &str, f: &dyn Fn() -> String| {
        let s = std::time::Instant::now();
        let r = f();
        eprintln!("time {tag} n={n} {:.2}s", s.elapsed().as_secs_f64());
        println!("{tag} n={n} :: {r}");
    };
    let q = (n as f64).sqrt().ceil() as usize;
    for arch in [false, true] {
        let plate = bx((-1.0, 2.0 * q as f64), (-1.0, 0.0), (-1.0, 2.0 * q as f64));
        let parts: Vec<A> = (0..n)
            .map(|i| {
                let (x, z) = (2.0 * (i % q) as f64, 2.0 * (i / q) as f64);
                let v = [
                    ((x, 0.0), 0.0),
                    ((x + 1.0, 0.0), 0.0),
                    ((x + 1.0, 1.0), if arch { 0.3 } else { 0.0 }),
                    ((x, 1.0), 0.0),
                ];
                fin(prism_on(
                    SketchPlane::xy_at(Point3::new(0.0, 0.0, z)),
                    v.iter()
                        .map(|&((x, y), b)| (Point2::new(x, y), b))
                        .collect(),
                    1.0,
                    tol(),
                ))
                .unwrap()
            })
            .collect();
        let mut all = vec![&plate];
        all.extend(parts.iter());
        t(if arch { "arched seats" } else { "block seats" }, &|| {
            assembled(&all)
        });
    }
    let mut host = Body::clone(&bx(
        (-5.0, 5.0 * q as f64),
        (-5.0, 5.0 * q as f64),
        (-5.0, 5.0),
    ));
    for i in 0..n {
        let (x, y) = (5.0 * (i % q) as f64, 5.0 * (i / q) as f64);
        for (a, b) in [(-1.0, 0.0), (0.0, 1.0)] {
            let s = host.solids().next().unwrap().0;
            host = topo::test_support::grafted_reverted_unrefused(
                &host,
                s,
                &bx((x + a, x + b), (y + a, y + b), (a, b)),
            );
        }
    }
    let mut at = std::collections::BTreeMap::<(i64, i64, i64), Vec<topo::VertexKey>>::new();
    for (v, _) in host.vertices() {
        let p = topo::readback::vertex_point(&host, v).unwrap();
        at.entry((p.x.round() as i64, p.y.round() as i64, p.z.round() as i64))
            .or_default()
            .push(v);
    }
    let r = topo::test_support::records(
        &host,
        at.values()
            .filter(|v| v.len() == 2)
            .map(|v| (topo::Cell::Vertex(v[0]), topo::Cell::Vertex(v[1]))),
    );
    t("corner voids, gate", &|| {
        topo::finish(topo::Built::of(host.clone()).recording(r.clone()), tol())
            .err()
            .map_or("ok".into(), |e| kinds(e.as_slice()))
    });
    t("corner voids, census", &|| {
        topo::validate_pseudomanifold(&host, &r, tol())
            .err()
            .map_or("ok".into(), |e| kinds(&e))
    });
}

/// An I-profile through a slab: the slab wider than the web's length, shorter, round, and with a tongue-shaped plan.
fn web() {
    let prof = [
        (0.0, -1.0),
        (2.0, -1.0),
        (2.0, 0.0),
        (1.5, 0.0),
        (1.5, 1.0),
        (2.0, 1.0),
        (2.0, 2.0),
        (0.0, 2.0),
        (0.0, 1.0),
        (0.5, 1.0),
        (0.5, 0.0),
        (0.0, 0.0),
    ];
    // plans in (x, z), the slab between y = 0 and y = 1
    let plans: Vec<(&str, Vec<((f64, f64), f64)>)> = vec![
        (
            "wide",
            vec![
                ((-5.0, -1.0), 0.0),
                ((5.0, -1.0), 0.0),
                ((5.0, 3.0), 0.0),
                ((-5.0, 3.0), 0.0),
            ],
        ),
        (
            "short",
            vec![
                ((-5.0, 0.5), 0.0),
                ((5.0, 0.5), 0.0),
                ((5.0, 1.5), 0.0),
                ((-5.0, 1.5), 0.0),
            ],
        ),
        (
            "flush",
            vec![
                ((-5.0, 0.0), 0.0),
                ((5.0, 0.0), 0.0),
                ((5.0, 2.0), 0.0),
                ((-5.0, 2.0), 0.0),
            ],
        ),
        ("round", vec![((0.1, 1.0), 1.0), ((1.9, 1.0), 1.0)]),
        (
            "round ends",
            vec![
                ((-5.0, 0.5), 0.05),
                ((5.0, 0.5), 0.0),
                ((5.0, 1.5), 0.05),
                ((-5.0, 1.5), 0.0),
            ],
        ),
        (
            "thin in x",
            vec![
                ((0.2, 0.5), 0.0),
                ((1.8, 0.5), 0.0),
                ((1.8, 1.5), 0.0),
                ((0.2, 1.5), 0.0),
            ],
        ),
    ];
    for (n, plan) in plans {
        say(&format!("web {n}"), || {
            let plane = sketch_from_axes(
                Point3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                tol(),
            );
            let slab = fin(prism_on(
                plane,
                plan.iter()
                    .map(|&((x, z), b)| (Point2::new(x, z), b))
                    .collect(),
                1.0,
                tol(),
            ))
            .unwrap();
            assembled(&[&slab, &poly(&prof, (0.0, 2.0))])
        });
    }
}

/// A pyramid standing on its tip on a block's top, united by the kernel, and a pair of them cut out of a host.
fn tip() {
    let pose = topo::test_support::meeting::Pose::rest();
    let block = bx((0.0, 2.0), (0.0, 2.0), (-1.0, 0.0));
    let host = bx((-9.0, 9.0), (-9.0, 9.0), (-9.0, 9.0));
    for (n, at) in [
        ("centre", (1.0, 1.0)),
        ("diagonal", (0.5, 0.5)),
        ("midline", (0.5, 1.0)),
        ("elsewhere", (0.7, 0.4)),
    ] {
        for k in [0.0, 0.5, 1.5, 3.0, 12.0, 25.0, 60.0, 200.0, 1e3, 1e4, 1e6] {
            say(&format!("tip {n} {k}e"), || {
                let (x, y) = (at.0 + k * eps(), at.1);
                let t = tet(
                    [
                        [x, y, 0.0],
                        [x + 0.3, y + 0.1, 1.0],
                        [x - 0.2, y + 0.35, 1.0],
                        [x - 0.15, y - 0.3, 1.0],
                    ],
                    &pose,
                );
                let v = match sub(&host, &block) {
                    Ok(h) => show(sub(&h, &t)),
                    Err(e) => e,
                };
                format!(
                    "uni {} | asm {} | voids {v}",
                    show(uni(&block, &t)),
                    assembled(&[&block, &t])
                )
            });
        }
    }
}
/// A staple across a bar, both plain: legs clear of the bar's sides. `h` the staple's crown above the bar, `z` where its end lies on it.
fn staple() {
    for h in [1.0, 6.0, 5.0] {
        for dh in [0.0, 0.5, 3.0, 9.0, 20.0, 1e3] {
            for z in [0.5, 1.0, 1.5] {
                for dz in [0.0, 3.0, 20.0, 1e3] {
                    say(&format!("staple h={h}+{dh}e z={z}+{dz}e"), || {
                        let bar = bx((-2.0, 2.0), (-1.0, 0.0), (-4.0, 4.0));
                        let h = h + dh * eps();
                        let st = poly(
                            &[
                                (-3.0, -0.5),
                                (-2.5, -0.5),
                                (-2.5, 0.0),
                                (2.5, 0.0),
                                (2.5, -0.5),
                                (3.0, -0.5),
                                (3.0, h),
                                (-3.0, h),
                            ],
                            (-z, z + dz * eps()),
                        );
                        assembled(&[&bar, &st])
                    });
                }
            }
        }
    }
}

/// Two spheres touching from inside at (1, 0, 0), radii 1 and 1 + g, by hand records, in every pair of senses.
fn near() {
    let turned = |r: f64, x: f64| ball(r, [x, 0.0, 0.0], [1.0, 2.0, 3.0]);
    let host = || bx((-9.0, 9.0), (-9.0, 9.0), (-9.0, 9.0));
    let hol = |b: &A| {
        let h = host();
        let s = h.solids().next().unwrap().0;
        fin(topo::test_support::grafted_reverted_unrefused(&h, s, b)).unwrap()
    };
    for g in [2e-9, 5e-9, 1.1e-8, 2e-8, 4e-8, 1e-7, 1e-6, 1e-3, 1.0] {
        for k in [0.0, 0.9, -0.9] {
            for (n, sound, flip) in [
                ("ball in hollow", true, (false, true)),
                ("ball in ball", false, (false, false)),
                ("ball round hollow", false, (true, false)),
                ("hollow in hollow", false, (true, true)),
            ] {
                say(&format!("near g={g:e} {k}e {n} sound={sound}"), || {
                    let small = turned(1.0, k * eps());
                    let big = turned(1.0 + g, -g);
                    let a = if flip.0 { hol(&small) } else { small };
                    let b = if flip.1 { hol(&big) } else { big };
                    let mut m = Body::clone(&a);
                    topo::graft_disjoint(&mut m, &b).unwrap();
                    let round: Vec<_> = m
                        .faces()
                        .map(|(f, _)| f)
                        .filter(|&f| matches!(m.face_surface(f), Ok(geom::Surface::Sphere { .. })))
                        .collect();
                    let mut out = String::new();
                    for (i, &x) in round.iter().enumerate() {
                        for &y in &round[i + 1..] {
                            if m.solid_of_face(x) == m.solid_of_face(y) {
                                continue;
                            }
                            let r = topo::test_support::records(
                                &m,
                                [(topo::Cell::Face(x), topo::Cell::Face(y))],
                            );
                            out += &format!(
                                "{}; ",
                                topo::finish(topo::Built::of(m.clone()).recording(r), tol())
                                    .err()
                                    .map_or("ok".into(), |e| kinds(e.as_slice()))
                            );
                        }
                    }
                    out
                });
            }
        }
    }
}

/// Two solids, each a union of lattice bricks, against an oracle that counts the unit cells both hold.
fn cells(n: u64, from: u64) {
    let (mut pass_over, mut named_sound, mut und_sound, mut over, mut sound, mut skipped) =
        (0, 0, 0, 0, 0, 0);
    for seed in from..from + n {
        let r = catch_unwind(AssertUnwindSafe(|| {
            let mut r = Rng(seed);
            let jit = r.below(2) == 1;
            let mut make = |r: &mut Rng| -> Result<(A, Vec<[i32; 6]>), String> {
                let mut acc: Option<A> = None;
                let mut held = vec![];
                for _ in 0..1 + r.below(3) {
                    let lo = [r.below(4) as i32, r.below(4) as i32, r.below(3) as i32];
                    let d = [
                        1 + r.below(3) as i32,
                        1 + r.below(2) as i32,
                        1 + r.below(3) as i32,
                    ];
                    let hi = [lo[0] + d[0], lo[1] + d[1], lo[2] + d[2]];
                    let b = bx(
                        (lo[0] as f64, hi[0] as f64),
                        (lo[1] as f64, hi[1] as f64),
                        (lo[2] as f64, hi[2] as f64),
                    );
                    match acc.take() {
                        None => {
                            acc = Some(b);
                        }
                        Some(x) => {
                            acc = Some(uni(&x, &b)?);
                        }
                    }
                    held.push([lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]]);
                }
                Ok((acc.unwrap(), held))
            };
            let (a, ha) = make(&mut r)?;
            let (b, hb) = make(&mut r)?;
            if a.solids().count() != 1 || b.solids().count() != 1 {
                return Err("not one".to_string());
            }
            let has = |h: &Vec<[i32; 6]>, c: [i32; 3]| {
                h.iter()
                    .any(|b| (0..3).all(|i| b[i] <= c[i] && c[i] < b[i + 3]))
            };
            let mut both = 0;
            for x in 0..8 {
                for y in 0..8 {
                    for z in 0..8 {
                        if has(&ha, [x, y, z]) && has(&hb, [x, y, z]) {
                            both += 1;
                        }
                    }
                }
            }
            let b = if jit {
                let q = r.jit();
                let ax = r.below(3);
                let mut v = [0.0; 3];
                v[ax] = q;
                finmoved(&b, v)
            } else {
                b
            };
            let u = if both == 0 {
                show(uni(&a, &b))
            } else {
                String::new()
            };
            Ok((both, jit, assembled(&[&a, &b]), u))
        }));
        match r {
            Ok(Ok((both, jit, f, u))) => {
                let named = f.contains("Interference") || f.contains("Pierce");
                if both > 0 {
                    over += 1;
                    if f.contains("findings []") {
                        pass_over += 1;
                        println!("PASSES-OVERLAP {seed} cells {both} jit {jit} {f}");
                    } else if !named {
                        println!("overlap-unnamed {seed} {both} {jit} {f}");
                    }
                } else {
                    sound += 1;
                    if named {
                        named_sound += 1;
                        println!("SOUND-NAMED {seed} jit {jit} {f}");
                    } else if !f.contains("findings []") {
                        und_sound += 1;
                        if !jit {
                            println!("sound-undecided {seed} {f}");
                        }
                    }
                    if !jit && u.contains("OK") && !u.contains("census ok") {
                        println!("sound-union-census {seed} {u}");
                    }
                }
            }
            _ => skipped += 1,
        }
    }
    println!(
        "cells: overlap {over} (passed {pass_over}); sound {sound} (named {named_sound}, undecided {und_sound}); skipped {skipped}"
    );
}
fn finmoved(b: &A, v: [f64; 3]) -> A {
    fin(topo::transform_rigid(
        b,
        &RigidMotion::translation(Vec3::new(v[0], v[1], v[2])).unwrap(),
    )
    .unwrap())
    .unwrap()
}

/// An edge touching a ball inside both, recorded by hand: at rest, and a ball inside the prism.
fn efgate() {
    let rest = [(1.0, 0.0), (2.0, -1.0), (3.0, 0.0), (2.0, 1.0)];
    let over = [
        (-5.0, -5.0),
        (5.0, -5.0),
        (1.0, 0.0),
        (5.0, 5.0),
        (-5.0, 5.0),
    ];
    for (n, o) in [("rest", &rest[..]), ("ball inside the prism", &over[..])] {
        say(&format!("efgate {n}"), || {
            let b = ball(1.0, [0.0; 3], [1.0, 2.0, 3.0]);
            let p = poly(o, (-3.0, 3.0));
            let mut m = Body::clone(&b);
            topo::graft_disjoint(&mut m, &p).unwrap();
            let near = |v| {
                let p = topo::readback::vertex_point(&m, v).unwrap();
                (p.x - 1.0).abs() + p.y.abs() < 1e-9
            };
            let (edge, _) = m
                .edges()
                .find(|&(e, _)| m.edge_vertices(e).is_some_and(|(a, b)| near(a) && near(b)))
                .unwrap();
            let faces: Vec<_> = m
                .faces()
                .map(|(f, _)| f)
                .filter(|&f| matches!(m.face_surface(f), Ok(geom::Surface::Sphere { .. })))
                .collect();
            faces
                .into_iter()
                .map(|f| {
                    let r = topo::test_support::records(
                        &m,
                        [(topo::Cell::Edge(edge), topo::Cell::Face(f))],
                    );
                    let c = topo::validate_pseudomanifold(&m, &r, tol())
                        .err()
                        .map_or("ok".into(), |e| kinds(&e));
                    let g = topo::finish(topo::Built::of(m.clone()).recording(r), tol())
                        .err()
                        .map_or("ok".into(), |e| kinds(e.as_slice()));
                    format!("gate {g} census {c}; ")
                })
                .collect()
        });
    }
}

type V = [f64; 3];
fn tet(mut v: [V; 4], pose: &topo::test_support::meeting::Pose) -> A {
    let d = |a: V, b: V| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let [a, b, c] = [d(v[1], v[0]), d(v[2], v[0]), d(v[3], v[0])];
    let det = a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
        + a[2] * (b[0] * c[1] - b[1] * c[0]);
    if det < 0.0 {
        v.swap(0, 1);
    }
    topo::test_support::meeting::posed_pyramid_at::<f64>(&v[..3], v[3], pose, tol())
}
/// Tetrahedra resting at points, random shapes, both solids and voids, k eps off.
fn tets(n: u64, from: u64) {
    let poses = topo::test_support::meeting::poses();
    for seed in from..from + n {
        say(&format!("tets {seed}"), || {
            let mut r = Rng(seed);
            let pose = &poses[r.below(poses.len())];
            let rnd = |r: &mut Rng, up: f64| -> V {
                [2.0 * r.u() - 1.0, 2.0 * r.u() - 1.0, up * (0.3 + r.u())]
            };
            // a: below z=0 touching plane at a vertex/edge/face; b above
            let lie = r.below(4);
            let flat = |r: &mut Rng, up: f64, kind: usize| -> [V; 4] {
                let mut v = [rnd(r, up), rnd(r, up), rnd(r, up), rnd(r, up)];
                match kind {
                    0 => v[0] = [0.0; 3],
                    1 => {
                        let t = 6.28 * r.u();
                        v[0] = [t.cos(), t.sin(), 0.0];
                        v[1] = [-t.cos(), -t.sin(), 0.0];
                    }
                    _ => {
                        let t = 6.28 * r.u();
                        for i in 0..3 {
                            let q = t + 2.09 * i as f64;
                            v[i] = [2.0 * q.cos(), 2.0 * q.sin(), 0.0];
                        }
                    }
                }
                v
            };
            let (ka, kb) = [(0, 0), (0, 1), (0, 2), (1, 1)][lie];
            let a = flat(&mut r, -1.0, ka);
            let mut b = flat(&mut r, 1.0, kb);
            let (dx, dy, dz) = (
                r.jit(),
                r.jit(),
                if r.below(3) == 0 { r.jit() } else { 0.0 },
            );
            for v in &mut b {
                v[0] += dx;
                v[1] += dy;
                v[2] += dz;
            }
            // sometimes an extra void/solid at same point, sideways
            let (a, b) = (tet(a, pose), tet(b, pose));
            let q = 60.0;
            let host = tet([[q, q, q], [q, -q, -q], [-q, q, -q], [-q, -q, q]], pose);
            let voids = match sub(&host, &a) {
                Ok(h) => show(sub(&h, &b)),
                Err(x) => x,
            };
            format!(
                "lie {lie} d=({:.1},{:.1},{:.1})e {} | uni {} | {} | voids {}",
                dx / eps(),
                dy / eps(),
                dz / eps(),
                pose.label,
                show(uni(&a, &b)),
                assembled(&[&a, &b]),
                voids
            )
        });
    }
}
/// Boxes of a 3-d lattice joined by unions and cuts: touches at edges, corners and faces.
fn grid(n: u64, from: u64) {
    for seed in from..from + n {
        say(&format!("grid {seed}"), || {
            let mut r = Rng(seed);
            let mut boxes = vec![];
            for _ in 0..3 + r.below(3) {
                let c = [r.below(3) as f64, r.below(3) as f64, r.below(2) as f64];
                let s = [1.0 + r.below(2) as f64, 1.0 + r.below(2) as f64, 1.0];
                let j: Vec<f64> = (0..6)
                    .map(|_| if r.below(4) == 0 { r.jit() } else { 0.0 })
                    .collect();
                boxes.push(bx(
                    (c[0] + j[0], c[0] + s[0] + j[1]),
                    (c[1] + j[2], c[1] + s[1] + j[3]),
                    (c[2] + j[4], c[2] + s[2] + j[5]),
                ));
            }
            let mode = r.below(2);
            let mut acc = if mode == 0 {
                boxes[0].clone()
            } else {
                bx((-3.0, 8.0), (-3.0, 8.0), (-3.0, 8.0))
            };
            let mut log = String::new();
            for b in boxes.iter().skip(1 - mode) {
                let next = if mode == 0 {
                    if r.below(4) == 0 {
                        sub(&acc, b)
                    } else {
                        uni(&acc, b)
                    }
                } else {
                    sub(&acc, b)
                };
                match next {
                    Ok(x) => {
                        log += &format!("[{} {}]", x.solids().count(), recs(&x));
                        acc = x;
                    }
                    Err(e) => {
                        log += &format!("[{e}]");
                    }
                }
            }
            format!(
                "mode {mode} {log} census {} | with last {}",
                census(&acc),
                assembled(&[&acc, boxes.last().unwrap()])
            )
        });
    }
}
/// D-sections and discs seated on polygons and on each other.
fn arcs(n: u64, from: u64) {
    for seed in from..from + n {
        say(&format!("arcs {seed}"), || {
            (|| {
                let mut r = Rng(seed);
                let w = 1.0 + r.u();
                let sec: Vec<(Point2<f64>, f64)> = match r.below(4) {
                    0 => vec![
                        (Point2::new(0.0 + r.jit(), 0.0), 0.0),
                        (Point2::new(w, 0.0), 0.3 + 0.7 * r.u()),
                        (Point2::new(w * 0.9, 1.0), 0.0),
                        (Point2::new(0.0, 1.0), 0.0),
                    ],
                    1 => vec![(Point2::new(0.0, 0.0), 0.0), (Point2::new(w, 0.0), 1.0)],
                    2 => vec![
                        (Point2::new(0.0, 0.0), 0.0),
                        (Point2::new(w, 0.0), -0.3),
                        (Point2::new(w, 1.0), 0.0),
                        (Point2::new(0.0, 1.0), 0.2),
                    ],
                    _ => vec![
                        (Point2::new(0.0, 1.0), 1.0),
                        (Point2::new(1.0, 1.0 + r.jit()), 1.0),
                    ],
                };
                let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, 0.0));
                let a = fin(prism_on(plane, sec, 1.0, tol()))?;
                let x0 = [-0.5, 0.0, 0.3, 0.5][r.below(4)];
                let z0 = [-0.5, 0.0, 0.25, 1.0][r.below(4)];
                let base = if r.below(3) == 0 && z0 < 0.9 {
                    poly(
                        &flip(seat_prof(&mut r, x0, 1.0), 0.0),
                        (z0 + r.jit(), z0 + 1.5 + r.jit()),
                    )
                } else {
                    bx(
                        (x0 + r.jit(), x0 + 0.5 + r.u()),
                        (
                            -1.0 + r.below(2) as f64 * 1.5,
                            if z0 > 0.9 { 0.7 } else { 0.0 },
                        ),
                        (z0 + if z0 > 0.9 { 0.0 } else { r.jit() }, z0 + 1.0),
                    )
                };
                Ok::<_, String>(format!(
                    "asm {} | uni {} | {}",
                    assembled(&[&a, &base]),
                    show(uni(&a, &base)),
                    {
                        let host = bx((-6.0, 6.0), (-6.0, 6.0), (-6.0, 6.0));
                        match sub(&host, &a) {
                            Ok(h) => show(sub(&h, &base)),
                            Err(x) => x,
                        }
                    }
                ))
            })()
            .unwrap_or_else(|e: String| e)
        });
    }
}
