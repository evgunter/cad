//! Review probe of PR 10930: openings of random convex polyhedra held to an
//! exact volume that this file works out from the half-spaces alone, and
//! single bodies held to closed forms. Shares no code with the shell.
//! `review_square_probe fuzz <seed> <n> <kind>`, `review_square_probe cases`.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::disallowed_methods,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

use geom_core::{Point2, Point3, Tol, Vec3, WorkAllowance};
use std::hash::{Hash, Hasher};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::blend::fillet_edges;
use sweep::test_support::{block, finished, prism, revolved_about_y};
use topo::test_support::meeting::{Pose, posed_box};
use topo::{AtRestBody, Body, EdgeKey, FaceKey, Opening, OpeningMode, ShellError, Shelled};

type V = [f64; 3];
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V, b: V, k: f64) -> V {
    [a[0] + k * b[0], a[1] + k * b[1], a[2] + k * b[2]]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: V) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: V) -> V {
    let l = norm(a);
    [a[0] / l, a[1] / l, a[2] / l]
}

/// `n·x <= d`.
#[derive(Clone, Copy, Debug)]
struct Half {
    n: V,
    d: f64,
}

/// A convex body as its faces' polygons.
#[derive(Clone)]
struct Poly {
    faces: Vec<(Half, Vec<V>)>,
}
impl Poly {
    fn cube(r: f64) -> Self {
        let mut faces = vec![];
        for i in 0..3 {
            for s in [1.0, -1.0] {
                let mut n = [0.0; 3];
                n[i] = s;
                let (u, v) = ((i + 1) % 3, (i + 2) % 3);
                let mut p = vec![];
                for (a, b) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
                    let mut q = [0.0; 3];
                    q[i] = s * r;
                    q[u] = a * r;
                    q[v] = b * r;
                    p.push(q);
                }
                if s < 0.0 {
                    p.reverse();
                }
                faces.push((Half { n, d: r }, p));
            }
        }
        Self { faces }
    }
    fn clip(&self, h: Half) -> Self {
        let mut faces = vec![];
        let mut cap: Vec<V> = vec![];
        for (g, p) in &self.faces {
            let mut q = vec![];
            for i in 0..p.len() {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                let (da, db) = (dot(h.n, a) - h.d, dot(h.n, b) - h.d);
                if da <= 0.0 {
                    q.push(a);
                }
                if (da < 0.0 && db > 0.0) || (da > 0.0 && db < 0.0) {
                    let x = add(a, sub(b, a), da / (da - db));
                    q.push(x);
                    cap.push(x);
                } else if da == 0.0 {
                    cap.push(a);
                }
            }
            if q.len() >= 3 {
                faces.push((*g, q));
            }
        }
        if cap.len() >= 3 {
            let c = cap
                .iter()
                .fold([0.0; 3], |s, p| add(s, *p, 1.0 / cap.len() as f64));
            let u = unit(cross(
                h.n,
                if h.n[0].abs() < 0.7 {
                    [1., 0., 0.]
                } else {
                    [0., 1., 0.]
                },
            ));
            let v = cross(h.n, u);
            let ang = |p: &V| {
                let e = sub(*p, c);
                dot(e, v).atan2(dot(e, u))
            };
            cap.sort_by(|a, b| ang(a).total_cmp(&ang(b)));
            faces.push((h, cap));
        }
        Self { faces }
    }
    fn volume(&self) -> f64 {
        let Some(o) = self.faces.first().map(|f| f.1[0]) else {
            return 0.0;
        };
        let mut v = 0.0;
        for (_, p) in &self.faces {
            for i in 1..p.len() - 1 {
                v += dot(sub(p[0], o), cross(sub(p[i], o), sub(p[i + 1], o))) / 6.0;
            }
        }
        v
    }
}

fn area(p: &[V]) -> f64 {
    let mut s = [0.0; 3];
    for i in 1..p.len().max(1) - 1 {
        s = add(s, cross(sub(p[i], p[0]), sub(p[i + 1], p[0])), 0.5);
    }
    norm(s)
}

/// The square ends' hollow, by the definition: what is `t` in from each kept
/// plane, or past the end that stands in from an edge with an opened one.
fn hollow(hs: &[Half], solid: &Poly, open: &[usize], t: f64, square: bool) -> f64 {
    // Each kept wall's ends, as half-spaces that hold the wall.
    let mut walls: Vec<(Half, Vec<Half>)> = vec![];
    for (i, h) in hs.iter().enumerate() {
        if open.contains(&i) {
            continue;
        }
        let mut ends = vec![];
        if square {
            for &o in open {
                let m = hs[o];
                let shares = shared(solid, *h, m);
                if shares && dot(h.n, m.n) > 1e-12 {
                    // Through the edge, along h.n, away from m's side: out = m.n - (m.n·h.n)h.n
                    let out = unit(add(m.n, h.n, -dot(m.n, h.n)));
                    let p = edge_point(*h, m);
                    ends.push(Half {
                        n: out,
                        d: dot(out, p),
                    });
                }
            }
        }
        walls.push((*h, ends));
    }
    fn go(p: &Poly, walls: &[(Half, Vec<Half>)], t: f64) -> f64 {
        if p.faces.len() < 4 {
            return 0.0;
        }
        let Some(((h, ends), rest)) = walls.split_first() else {
            return p.volume().max(0.0);
        };
        let mut v = go(&p.clip(Half { n: h.n, d: h.d - t }), rest, t);
        if !ends.is_empty() {
            let mut q = p.clip(Half {
                n: [-h.n[0], -h.n[1], -h.n[2]],
                d: -(h.d - t),
            });
            for e in ends {
                v += go(
                    &q.clip(Half {
                        n: [-e.n[0], -e.n[1], -e.n[2]],
                        d: -e.d,
                    }),
                    rest,
                    t,
                );
                q = q.clip(*e);
            }
        }
        v
    }
    go(solid, &walls, t)
}
/// The same, with a wall kept out of what is past a neighbour's end at an
/// opening that it has no edge with: it stops where the wall beside it does.
fn hollow_b(hs: &[Half], solid: &Poly, open: &[usize], t: f64) -> f64 {
    // Each kept wall, the openings that it is beside, and its end at each.
    let mut walls: Vec<(Half, u32, Vec<(u32, Half)>)> = vec![];
    for (i, h) in hs.iter().enumerate() {
        if open.contains(&i) {
            continue;
        }
        let (mut on, mut ends) = (0, vec![]);
        for (b, &o) in open.iter().enumerate() {
            let m = hs[o];
            if !shared(solid, *h, m) {
                continue;
            }
            on |= 1 << b;
            if dot(h.n, m.n) > 1e-12 {
                let out = unit(add(m.n, h.n, -dot(m.n, h.n)));
                ends.push((
                    1 << b,
                    Half {
                        n: out,
                        d: dot(out, edge_point(*h, m)),
                    },
                ));
            }
        }
        walls.push((*h, on, ends));
    }
    walls.sort_by_key(|w| w.2.is_empty());
    fn go(
        p: &Poly,
        walls: &[(Half, u32, Vec<(u32, Half)>)],
        t: f64,
        past: u32,
        held: &mut Vec<u32>,
    ) -> f64 {
        if p.faces.len() < 4 {
            return 0.0;
        }
        let Some(((h, on, ends), more)) = walls.split_first() else {
            return if held.iter().all(|on| past & !on != 0) {
                p.volume().max(0.0)
            } else {
                0.0
            };
        };
        let mut v = go(&p.clip(Half { n: h.n, d: h.d - t }), more, t, past, held);
        // Nothing past an end yet and none to come: the slab holds what is in it.
        if ends.is_empty() && past == 0 {
            return v;
        }
        let mut q = p.clip(Half {
            n: [-h.n[0], -h.n[1], -h.n[2]],
            d: -(h.d - t),
        });
        for (b, e) in ends {
            v += go(
                &q.clip(Half {
                    n: [-e.n[0], -e.n[1], -e.n[2]],
                    d: -e.d,
                }),
                more,
                t,
                past | b,
                held,
            );
            q = q.clip(*e);
        }
        held.push(*on);
        v += go(&q, more, t, past, held);
        held.pop();
        v
    }
    go(solid, &walls, t, 0, &mut vec![])
}
fn edge_point(a: Half, b: Half) -> V {
    let c = dot(a.n, b.n);
    let k = 1.0 - c * c;
    let (x, y) = ((a.d - c * b.d) / k, (b.d - c * a.d) / k);
    add([a.n[0] * x, a.n[1] * x, a.n[2] * x], b.n, y)
}
fn shared(solid: &Poly, a: Half, b: Half) -> bool {
    let Some((_, p)) = solid
        .faces
        .iter()
        .find(|(h, _)| norm(sub(h.n, a.n)) < 1e-12 && (h.d - a.d).abs() < 1e-12)
    else {
        return false;
    };
    let on: Vec<&V> = p
        .iter()
        .filter(|q| (dot(b.n, **q) - b.d).abs() < 1e-9)
        .collect();
    on.iter()
        .any(|x| on.iter().any(|y| norm(sub(**x, **y)) > 1e-7))
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    fn f(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn n(&mut self, k: usize) -> usize {
        (self.next() % k as u64) as usize
    }
}

/// The box below the plane `h`, 40 on a side.
fn under(h: Half, tol: Tol) -> AtRestBody<f64> {
    let a = [-h.n[1], h.n[0], 0.0];
    let ang = h.n[2].clamp(-1.0, 1.0).acos();
    let axis = if norm(a) < 1e-12 { [1.0, 0.0, 0.0] } else { a };
    let pose = Pose::turn(
        "half",
        axis,
        ang,
        [h.n[0] * h.d, h.n[1] * h.d, h.n[2] * h.d],
    );
    posed_box(
        "half",
        [(-40.0, 40.0), (-40.0, 40.0), (-40.0, 0.0)],
        &pose,
        tol,
    )
}
fn body_of(hs: &[Half], tol: Tol) -> Option<AtRestBody<f64>> {
    let mut b: Option<AtRestBody<f64>> = None;
    for h in hs {
        let u = under(*h, tol);
        b = Some(match b {
            None => u,
            Some(b) => {
                let met = topo::intersect(&b, &u, tol).ok()?;
                finished("cut", Body::clone(&met.body()?.body), tol)
            }
        });
    }
    b
}
fn face_on(body: &AtRestBody<f64>, h: Half) -> Option<FaceKey> {
    body.faces()
        .map(|f| f.0)
        .find(|&f| match body.face_surface(f) {
            Ok(geom::Surface::Plane { frame }) => {
                let n = body.get_face(f).unwrap().sense.signed(frame.axis());
                let o = frame.origin();
                norm(sub([n.x, n.y, n.z], h.n)) < 1e-8
                    && (dot(h.n, [o.x, o.y, o.z]) - h.d).abs() < 1e-7
            }
            _ => false,
        })
}
fn sh(
    body: &AtRestBody<f64>,
    faces: &[FaceKey],
    t: f64,
    mode: OpeningMode,
) -> Result<Shelled<f64>, String> {
    let opening = Opening::of_list(faces.to_vec(), mode).expect("faces");
    let r = catch_unwind(AssertUnwindSafe(|| {
        topo::shell_open(body, t, &opening, Tol::witness(), WorkAllowance::ONE)
    }));
    match r {
        Err(_) => Err("PANIC".into()),
        Ok(Ok(s)) => Ok(s),
        Ok(Err(e)) => {
            let d = format!("{e:?}");
            let head: String = d.chars().take_while(|c| !"{(".contains(*c)).collect();
            let why = d
                .find("why: ")
                .map(|i| d[i..].chars().take(18).collect::<String>())
                .unwrap_or_default();
            let offer = if d.contains("square: true") {
                " OFFERS-SQUARE"
            } else {
                ""
            };
            Err(format!("{}[{why}]{offer} {e}", head.trim()))
        }
    }
}
fn vol(b: &AtRestBody<f64>) -> Result<f64, String> {
    let tol = Tol::witness();
    topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol))
        .map(|m| m.enclosure.volume)
        .map_err(|e| format!("mass {e:?}"))
}
/// `ok`, or what is wrong with the made body against `want`.
fn judge(s: &Shelled<f64>, want: f64, rel: f64) -> String {
    let tol = Tol::witness();
    if let Err(e) = topo::validate_geometric(&s.body, tol) {
        return format!("BAD tier3 {:?}", e.first());
    }
    let got = match vol(&s.body) {
        Ok(v) => v,
        Err(e) => return format!("BAD {e}"),
    };
    if (got - want).abs() > rel * want.abs().max(1e-9) {
        return format!("BAD-VOLUME got {got:.9} want {want:.9}");
    }
    match mesh::tessellate(&s.body, 1e-2, tol) {
        Err(e) => format!("BAD mesh {e:?}").chars().take(200).collect(),
        Ok(m) => match mesh::validate::check_mesh(&m) {
            Ok(()) => "ok".into(),
            Err(e) => format!("BAD meshcheck {e:?}").chars().take(200).collect(),
        },
    }
}
fn digest(s: &Shelled<f64>) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    format!("{:?}", s.body).hash(&mut h);
    format!(
        "{:?}{:?}{:?}{:?}{:?}",
        s.naming.outer,
        s.naming.inner,
        s.naming.inner_edges,
        s.naming.inner_vertices,
        s.naming.rims.len()
    )
    .hash(&mut h);
    h.finish()
}

fn random_planes(r: &mut Rng, kind: &str) -> Vec<Half> {
    let mut hs = vec![];
    match kind {
        // A frustum of a polygon with k sides, each its own lean.
        "frustum" => {
            let k = 3 + r.n(6);
            let h = r.f(0.5, 3.0);
            hs.push(Half {
                n: [0., 0., 1.],
                d: h,
            });
            hs.push(Half {
                n: [0., 0., -1.],
                d: 0.,
            });
            let one = r.f(-0.5, 0.5);
            let even = r.n(3) == 0;
            for i in 0..k {
                let a = (i as f64 + r.f(-0.3, 0.3)) / k as f64 * std::f64::consts::TAU;
                let lean = if even {
                    one
                } else {
                    match r.n(6) {
                        0 => 0.0,
                        1 => r.f(-1e-3, 1e-3),
                        2 => one,
                        3 => one + r.f(-1e-4, 1e-4),
                        _ => r.f(-0.8, 0.8),
                    }
                };
                let n = unit([a.cos(), a.sin(), lean]);
                hs.push(Half {
                    n,
                    d: n[0] * a.cos() * r.f(0.6, 1.6) + n[1] * a.sin() * 1.0,
                });
            }
        }
        "many" => {
            let k = 16 + r.n(16);
            hs.push(Half {
                n: [0., 0., 1.],
                d: 1.5,
            });
            hs.push(Half {
                n: [0., 0., -1.],
                d: 0.,
            });
            for i in 0..k {
                let a = (i as f64 + r.f(-0.2, 0.2)) / k as f64 * std::f64::consts::TAU;
                let n = unit([a.cos(), a.sin(), r.f(-0.1, 0.3)]);
                hs.push(Half { n, d: 2.0 });
            }
        }
        _ => {
            let k = 5 + r.n(6);
            for i in 0..6 {
                let mut n = [0.0; 3];
                n[i / 2] = if i % 2 == 0 { 1. } else { -1. };
                let j = [r.f(-0.4, 0.4), r.f(-0.4, 0.4), r.f(-0.4, 0.4)];
                hs.push(Half {
                    n: unit(add(n, j, 1.0)),
                    d: r.f(0.7, 1.5),
                });
            }
            for _ in 0..k - 5 {
                let n = unit([r.f(-1., 1.), r.f(-1., 1.), r.f(-1., 1.)]);
                hs.push(Half {
                    n,
                    d: r.f(0.9, 1.5),
                });
            }
        }
    }
    hs
}

fn fuzz(seed: u64, n: usize, kind: &str) {
    let tol = Tol::witness();
    let mut tally: std::collections::BTreeMap<String, usize> = Default::default();
    for case in 0..n {
        let mut r = Rng(seed.wrapping_mul(1_000_003).wrapping_add(case as u64));
        let mut hs = random_planes(&mut r, kind);
        let mut solid = Poly::cube(30.0);
        for h in &hs {
            solid = solid.clip(*h);
        }
        let has = |h: &Half| {
            solid
                .faces
                .iter()
                .find(|(g, p)| norm(sub(g.n, h.n)) < 1e-12 && g.d == h.d && area(p) > 1e-4)
                .is_some()
        };
        hs.retain(has);
        if hs.len() < 4 || solid.volume() < 0.05 {
            continue;
        }
        let Some(body) = catch_unwind(AssertUnwindSafe(|| body_of(&hs, tol)))
            .ok()
            .flatten()
        else {
            *tally.entry("no body".into()).or_default() += 1;
            continue;
        };
        let keys: Vec<Option<FaceKey>> = hs.iter().map(|h| face_on(&body, *h)).collect();
        let whole = vol(&body).unwrap();
        if (whole - solid.volume()).abs() > 1e-7 {
            *tally.entry("body differs".into()).or_default() += 1;
            continue;
        }
        let tries = if kind == "sets" { 4 } else { 3 };
        for k in 0..tries {
            let t = [0.03, 0.08, 0.15, 0.25][r.n(4)] * r.f(0.8, 1.2);
            let mut open: Vec<usize> = if (kind == "frustum" || kind == "many") && k < 2 {
                vec![k]
            } else {
                vec![r.n(hs.len())]
            };
            let more = if kind == "sets" {
                r.n(3) + 1
            } else {
                usize::from(r.n(3) == 0)
            };
            for _ in 0..more {
                let o = r.n(hs.len());
                if open.contains(&o) {
                    continue;
                }
                if kind != "sets" && open.iter().any(|&p| shared(&solid, hs[p], hs[o])) {
                    continue;
                }
                open.push(o);
            }
            let Some(faces) = open.iter().map(|&o| keys[o]).collect::<Option<Vec<_>>>() else {
                *tally.entry("no key".into()).or_default() += 1;
                continue;
            };
            let sq = sh(&body, &faces, t, OpeningMode::Square);
            let fl = sh(&body, &faces, t, OpeningMode::Flat);
            let say = |m: &Result<Shelled<f64>, String>, square: bool| match m {
                Ok(s) => judge(s, whole - hollow(&hs, &solid, &open, t, square), 1e-7),
                Err(e) => format!(
                    "refuses {}",
                    e.split(' ').take(3).collect::<Vec<_>>().join(" ")
                ),
            };
            let (mut a, b) = (say(&sq, true), say(&fl, false));
            if a.contains("BAD-VOLUME") {
                let s = sq.as_ref().unwrap();
                let w = whole - hollow_b(&hs, &solid, &open, t);
                let j = judge(s, w, 1e-7);
                let off = a.clone();
                a = if j == "ok" {
                    let n: Vec<f64> = off.split(' ').filter_map(|x| x.parse().ok()).collect();
                    println!(
                        "SHORTFALL {seed}/{case}/{k} n={} {:.3e}",
                        hs.len(),
                        (n[1] - n[0]) / n[1]
                    );
                    "ok-stops-with-neighbour".into()
                } else {
                    format!("{off} AND {j}")
                };
            }
            let short = |s: &str| s.split(' ').take(4).collect::<Vec<_>>().join(" ");
            let dg = fl
                .as_ref()
                .map(|s| format!("{:016x}", digest(s)))
                .unwrap_or_else(|e| {
                    let mut h = std::collections::hash_map::DefaultHasher::new();
                    e.hash(&mut h);
                    format!("e{:016x}", h.finish())
                });
            println!("ROW {kind} {seed}/{case}/{k} open={open:?} t={t:.4} | FLAT {dg}");
            let adj = open
                .iter()
                .any(|&p| open.iter().any(|&o| o != p && shared(&solid, hs[p], hs[o])));
            let key = format!("adj={} sq={} fl={}", u8::from(adj), short(&a), short(&b));
            if a.contains("BAD")
                || b.contains("BAD")
                || a.contains("PANIC")
                || b.contains("PANIC")
                || (sq.is_err() && fl.is_ok() && !adj)
            {
                let keys: String = sq
                    .as_ref()
                    .err()
                    .map(|_| {
                        let o = Opening::of_list(faces.clone(), OpeningMode::Square).unwrap();
                        match topo::shell_open(&body, t, &o, tol, WorkAllowance::ONE) {
                            Err(ShellError::OffsetsCross { face, other, .. }) => format!(
                                " KEYS live in the operand: {} {}",
                                body.get_face(face).is_some(),
                                body.get_face(other).is_some()
                            ),
                            Err(ShellError::NoSquareEnd { wall, .. }) => {
                                format!(" wall live {}", body.get_face(wall).is_some())
                            }
                            _ => String::new(),
                        }
                    })
                    .unwrap_or_default();
                println!(
                    "LOOK {keys} {seed}/{case}/{k} open={open:?} n={} t={t} sq={a} fl={b} :: {}",
                    hs.len(),
                    sq.as_ref().err().cloned().unwrap_or_default()
                );
            }
            if std::env::var("AFTER").is_ok() {
                if let Ok(s) = &sq {
                    after(s, &format!("{seed}/{case}/{k}"));
                }
            }
            *tally.entry(key).or_default() += 1;
        }
    }
    for (k, n) in tally {
        println!("TALLY {n:6} {k}");
    }
}

/// One fuzz case again: where the made body lacks material that the
/// definition has. A point is asked about where it is past some wall's end
/// and yet in another wall's slab; `own` counts those that stand straight in
/// from the other wall's own face, less than its thickness deep.
fn diag(seed: u64, case: usize, k: usize, kind: &str) {
    let tol = Tol::witness();
    let mut r = Rng(seed.wrapping_mul(1_000_003).wrapping_add(case as u64));
    let mut hs = random_planes(&mut r, kind);
    let mut solid = Poly::cube(30.0);
    for h in &hs {
        solid = solid.clip(*h);
    }
    let has = |h: &Half| {
        solid
            .faces
            .iter()
            .any(|(g, p)| norm(sub(g.n, h.n)) < 1e-12 && g.d == h.d && area(p) > 1e-4)
    };
    hs.retain(has);
    let body = body_of(&hs, tol).unwrap();
    let mut open = vec![];
    let mut t = 0.0;
    for j in 0..=k {
        t = [0.03, 0.08, 0.15, 0.25][r.n(4)] * r.f(0.8, 1.2);
        open = if (kind == "frustum" || kind == "many") && j < 2 {
            vec![j]
        } else {
            vec![r.n(hs.len())]
        };
        if r.n(3) == 0 {
            let o = r.n(hs.len());
            if !open.contains(&o) && !open.iter().any(|&p| shared(&solid, hs[p], hs[o])) {
                open.push(o);
            }
        }
    }
    let faces: Vec<FaceKey> = open
        .iter()
        .map(|&o| face_on(&body, hs[o]).unwrap())
        .collect();
    let poly = |h: &Half| {
        solid
            .faces
            .iter()
            .find(|(g, _)| norm(sub(g.n, h.n)) < 1e-12)
            .unwrap()
            .1
            .clone()
    };
    let made = sh(&body, &faces, t, OpeningMode::Square).unwrap();
    println!(
        "DIAG {kind} {seed}/{case}/{k} open {open:?} t {t} judged {}",
        judge(
            &made,
            vol(&body).unwrap() - hollow(&hs, &solid, &open, t, true),
            1e-7
        )
    );
    for (i, h) in hs.iter().enumerate() {
        println!(
            "  plane {i} n [{:.17}, {:.17}, {:.17}] d {:.17}{}{}",
            h.n[0],
            h.n[1],
            h.n[2],
            h.d,
            if open.contains(&i) { " OPEN" } else { "" },
            open.iter()
                .filter(|&&o| o != i && shared(&solid, *h, hs[o]))
                .map(|&o| format!(" beside {o}, n.m = {:.4}", dot(h.n, hs[o].n)))
                .collect::<String>()
        );
    }
    let band = geom_core::Band::linear(tol).unwrap();
    let ends: Vec<Vec<Half>> = hs
        .iter()
        .map(|h| {
            open.iter()
                .filter(|&&o| {
                    hs[o].n != h.n && shared(&solid, *h, hs[o]) && dot(h.n, hs[o].n) > 0.0
                })
                .map(|&o| {
                    let m = hs[o];
                    let out = unit(add(m.n, h.n, -dot(m.n, h.n)));
                    Half {
                        n: out,
                        d: dot(out, edge_point(*h, m)),
                    }
                })
                .collect()
        })
        .collect();
    let all: Vec<V> = solid.faces.iter().flat_map(|f| f.1.clone()).collect();
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for p in &all {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    let (mut asked, mut out, mut own) = (0, 0, 0);
    let mut worst: Option<(f64, V, usize)> = None;
    let mut who = std::collections::BTreeMap::<(usize, usize), usize>::new();
    for _ in 0..4_000_000 {
        let p = [r.f(lo[0], hi[0]), r.f(lo[1], hi[1]), r.f(lo[2], hi[2])];
        if hs.iter().any(|h| dot(h.n, p) > h.d - 1e-6) {
            continue;
        }
        let kept: Vec<usize> = (0..hs.len()).filter(|i| !open.contains(i)).collect();
        let in_slab = |i: usize| hs[i].d - dot(hs[i].n, p) < t - 1e-6;
        let past = |i: usize| ends[i].iter().any(|e| dot(e.n, p) > e.d + 1e-6);
        let Some(&cut) = kept.iter().find(|&&i| in_slab(i) && past(i)) else {
            continue;
        };
        let holds: Vec<usize> = kept
            .iter()
            .copied()
            .filter(|&i| in_slab(i) && !past(i))
            .collect();
        if holds.is_empty() || asked > 1500 {
            continue;
        }
        asked += 1;
        let c = topo::point_in_solid(&made.body, Point3::new(p[0], p[1], p[2]), band, tol);
        if !matches!(c, Ok(topo::SolidContainment::Out)) {
            continue;
        }
        out += 1;
        *who.entry((cut, holds[0])).or_default() += 1;
        for &i in &holds {
            let q = poly(&hs[i]);
            let e = |a: V, b: V| dot(cross(sub(b, a), sub(p, a)), hs[i].n) / norm(sub(b, a));
            let inside = (0..q.len())
                .map(|a| e(q[a], q[(a + 1) % q.len()]))
                .fold(f64::MAX, f64::min);
            if inside > 0.0 {
                own += 1;
                let deep = t - (hs[i].d - dot(hs[i].n, p));
                let m = deep.min(inside);
                if worst.as_ref().is_none_or(|w| m > w.0) {
                    worst = Some((m, p, i));
                }
                break;
            }
        }
    }
    println!(
        "  asked {asked}, missing {out}, of them straight in from a kept face {own}; (cut wall, wall that holds it): {who:?}; deepest {worst:?}"
    );
}

fn simpson(f: impl Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    let n = 4000;
    let h = (b - a) / n as f64;
    (0..=n)
        .map(|i| {
            f(a + h * i as f64)
                * if i == 0 || i == n {
                    1.
                } else if i % 2 == 1 {
                    4.
                } else {
                    2.
                }
        })
        .sum::<f64>()
        * h
        / 3.
}

fn facing(body: &AtRestBody<f64>, n: V) -> FaceKey {
    let n = unit(n);
    body.faces()
        .filter_map(|(f, _)| match body.face_surface(f) {
            Ok(geom::Surface::Plane { frame }) => {
                let m = body.get_face(f).unwrap().sense.signed(frame.axis());
                let o = frame.origin();
                (dot([m.x, m.y, m.z], n) > 1.0 - 1e-9).then(|| (f, dot([o.x, o.y, o.z], n)))
            }
            _ => None,
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .expect("a face")
        .0
}
fn which(body: &AtRestBody<f64>, p: impl Fn(&geom::Surface<f64>) -> bool) -> Vec<FaceKey> {
    body.faces()
        .map(|f| f.0)
        .filter(|&f| body.face_surface(f).is_ok_and(&p))
        .collect()
}
fn turned(o: &[(f64, f64)]) -> AtRestBody<f64> {
    let t = Tol::witness();
    finished(
        "turned",
        revolved_about_y(
            o.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect(),
            sweep::Revolution::Full,
            t,
        ),
        t,
    )
}
fn minus(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    let t = Tol::witness();
    finished(
        "a-b",
        Body::clone(&topo::subtract(a, b, t).unwrap().body().unwrap().body),
        t,
    )
}
fn meet(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    let t = Tol::witness();
    finished(
        "a&b",
        Body::clone(&topo::intersect(a, b, t).unwrap().body().unwrap().body),
        t,
    )
}
fn rounded(
    body: &AtRestBody<f64>,
    r: f64,
    takes: impl Fn(Point3<f64>, Point3<f64>) -> bool,
) -> AtRestBody<f64> {
    let t = Tol::witness();
    let at = |v| body.vertex_points().find(|(k, _)| *k == v).unwrap().1;
    let e: Vec<EdgeKey> = body
        .edges()
        .map(|e| e.0)
        .filter(|&e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            takes(at(a), at(b))
        })
        .collect();
    finished(
        "rounded",
        Body::clone(&fillet_edges(body, &e, r, t).unwrap().body),
        t,
    )
}
/// The turned body `o` (about y), turned by `ang` about `axis`, then moved to `at`.
fn drill(o: &[(f64, f64)], axis: V, ang: f64, at: V) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let raw = revolved_about_y(
        o.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect(),
        sweep::Revolution::Full,
        tol,
    );
    let m = geom_core::Affine3::rotation_about_axis(
        Point3::new(0., 0., 0.),
        Vec3::new(axis[0], axis[1], axis[2]),
        ang,
    );
    let b = topo::transform_rigid(&raw, &geom_core::test_support::rigid(&m, tol)).unwrap();
    let b = topo::transform_rigid(
        &b,
        &geom_core::RigidMotion::translation(Vec3::new(at[0], at[1], at[2])).unwrap(),
    )
    .unwrap();
    finished("drill", b, tol)
}

fn report(
    name: &str,
    body: &AtRestBody<f64>,
    faces: &[FaceKey],
    t: f64,
    sq: Option<f64>,
    fl: Option<f64>,
) {
    let whole = vol(body).unwrap();
    for (mode, word, h) in [
        (OpeningMode::Flat, "flat", fl),
        (OpeningMode::Square, "square", sq),
    ] {
        let said = match sh(body, faces, t, mode) {
            Err(e) => format!("REFUSES {}", e.chars().take(420).collect::<String>()),
            Ok(s) => match h {
                Some(h) => judge(&s, whole - h, 1e-6),
                None => {
                    let v = vol(&s.body).unwrap_or(f64::NAN);
                    format!("opens, hollow {:.9}: {}", whole - v, judge(&s, v, 1.0))
                }
            },
        };
        println!("CASE {name} t={t} {word}: {said}");
    }
    let tol = Tol::witness();
    let c = catch_unwind(AssertUnwindSafe(|| {
        topo::shell(body, t, tol, WorkAllowance::ONE)
            .map(|_| ())
            .map_err(|e| e.to_string().chars().take(160).collect::<String>())
    }));
    println!("     {name} closed: {c:?}");
}

/// What can still be done with a made body: two cuts that add up, a union, a second shell.
fn after(s: &Shelled<f64>, name: &str) {
    let tol = Tol::witness();
    let whole = vol(&s.body).unwrap();
    let knife = under(
        Half {
            n: unit([0.31, 0.17, 1.0]),
            d: 0.77,
        },
        tol,
    );
    let part = |r: Result<topo::BooleanResult<f64>, _>| -> Result<f64, String> {
        let r: Result<_, topo::BooleanError> = r;
        let r = r.map_err(|e| e.to_string())?;
        match r.body() {
            None => Ok(0.0),
            Some(b) => vol(&finished("half", Body::clone(&b.body), tol)),
        }
    };
    let (a, b) = (
        part(topo::subtract(&s.body, &knife, tol)),
        part(topo::intersect(&s.body, &knife, tol)),
    );
    let cut = match (&a, &b) {
        (Ok(a), Ok(b)) if (a + b - whole).abs() < 1e-7 * whole => "adds up".to_string(),
        _ => format!("CUT {a:?} {b:?} of {whole}")
            .chars()
            .take(300)
            .collect(),
    };
    let lid = posed_box(
        "lid",
        [(-0.35, 0.35), (-0.33, 0.33), (-7.0, 7.0)],
        &Pose::turn("p", [0.2, 1., 0.1], 0.3, [0.01, 0.02, 0.]),
        tol,
    );
    let (u, i) = (
        part(topo::union(&s.body, &lid, tol)),
        part(topo::intersect(&s.body, &lid, tol)),
    );
    let l = vol(&lid).unwrap();
    let uni = match (&u, &i) {
        (Ok(u), Ok(i)) if (u + i - whole - l).abs() < 1e-7 * whole => "adds up".to_string(),
        _ => format!("UNION {u:?} {i:?}").chars().take(300).collect(),
    };
    let sec = catch_unwind(AssertUnwindSafe(|| {
        topo::shell(&s.body, 0.005, tol, WorkAllowance::ONE)
            .map(|x| vol(&x.body))
            .map_err(|e| e.to_string().chars().take(140).collect::<String>())
    }));
    println!("AFTER {name}: cut {cut}; union {uni}; second shell {sec:?}");
}

fn cases(only: Option<String>) {
    let tol = Tol::witness();
    let go = |name: &str, f: &dyn Fn(&str)| {
        if only.as_ref().is_some_and(|o| !name.starts_with(o.as_str())) {
            return;
        }
        if let Err(e) = catch_unwind(AssertUnwindSafe(|| f(name))) {
            println!(
                "CASE {name}: PROBE PANIC {:?}",
                e.downcast_ref::<String>()
                    .map(|s| s.chars().take(300).collect::<String>())
            );
        }
    };
    let segment = |r: f64, d: f64| {
        if d >= r {
            0.
        } else if d <= -r {
            std::f64::consts::PI * r * r
        } else {
            r * r * (d / r).acos() - d * (r * r - d * d).sqrt()
        }
    };
    // A: a hole through a leaning wall just under the narrow mouth, whose own
    // wall comes over the wall's end and not over the flat one.
    go("A-hole-under-mouth", &|name| {
        for gap in [0.12_f64, 0.15, 0.19, 0.25, 0.4] {
            let (t, lean, h) = (0.2, 0.5_f64, 3.0);
            let bar = finished(
                "bar",
                prism(
                    [(0., 0.), (6., 0.), (6. - lean * h, h), (0., h)]
                        .iter()
                        .map(|&(x, y)| (Point2::new(x, y), 0.))
                        .collect(),
                    4.0,
                    tol,
                ),
                tol,
            );
            // Down the wall from its upper edge.
            let slant = lean.hypot(1.0);
            let (r, down) = (0.3, gap + 0.3);
            let at = [6. - lean * h + lean / slant * down, h - down / slant, 2.0];
            // Its axis is the wall's normal (1, lean).
            let ang = -(std::f64::consts::FRAC_PI_2 - lean.atan());
            let tool = drill(
                &[(0., -9.), (r, -9.), (r, 9.), (0., 9.)],
                [0., 0., 1.],
                ang,
                at,
            );
            let body = minus(&bar, &tool);
            let top = facing(&body, [0., 1., 0.]);
            report(&format!("{name} gap {gap}"), &body, &[top], t, None, None);
        }
    });
    // B: a countersunk hole opened at its cone, near a side wall.
    go("B-countersink", &|name| {
        for gap in [0.13_f64, 0.16, 0.19, 0.3] {
            let t = 0.2;
            let slab = finished("slab", block::<f64>(4., 4., 1., tol), tol);
            let x = 4. - 1. - gap;
            let tool = drill(
                &[(0., -0.5), (0.4, -0.5), (1.2, 1.5), (0., 1.5)],
                [1., 0., 0.],
                std::f64::consts::FRAC_PI_2,
                [x, 2., 0.],
            );
            let body = minus(&slab, &tool);
            let cone = which(&body, |s| matches!(s, geom::Surface::Cone(_)));
            report(&format!("{name} gap {gap}"), &body, &cone, t, None, None);
        }
    });
    // C: a trapezium's narrow mouth: the moved walls meet under it, the ends do not.
    go("C-narrow-mouth", &|name| {
        for w in [0.6_f64, 0.5, 0.4, 0.3, 0.27, 0.2] {
            let (t, k, h, l) = (0.2, 1.0_f64, 2.0, 3.0);
            let bar = finished(
                "bar",
                prism(
                    [
                        (-w / 2. - k * h, 0.),
                        (w / 2. + k * h, 0.),
                        (w / 2., h),
                        (-w / 2., h),
                    ]
                    .iter()
                    .map(|&(x, y)| (Point2::new(x, y), 0.))
                    .collect(),
                    l,
                    tol,
                ),
                tol,
            );
            let s = k.hypot(1.0);
            let foot = h - t * k / s;
            let wide = |y: f64| {
                2. * ((w / 2. + k * (h - y) - t * s).max(if y >= foot {
                    w / 2. - (h - y) / k
                } else {
                    0.
                }))
                .max(0.)
            };
            let hol = (simpson(&wide, t, foot) + simpson(&wide, foot, h)) * (l - 2. * t);
            report(
                &format!("{name} w {w}"),
                &bar,
                &[facing(&bar, [0., 1., 0.])],
                t,
                Some(hol),
                None,
            );
        }
    });
    // D: a pocket from below that ends close under a mouth whose edges are round.
    go("D-pocket-under-mouth", &|name| {
        for gap in [0.25_f64, 0.35, 0.45] {
            let t = 0.2;
            let slab = finished("slab", block::<f64>(4., 4., 2., tol), tol);
            for round in [false, true] {
                let b = if round {
                    rounded(&slab, 0.4, |a, b| a.z.min(b.z) > 2. - 1e-9)
                } else {
                    slab.clone()
                };
                let pocket = posed_box(
                    "pocket",
                    [(1.5, 2.5), (1.5, 2.5), (-1., 2. - gap)],
                    &Pose::rest(),
                    tol,
                );
                let body = minus(&b, &pocket);
                let top = facing(&body, [0., 0., 1.]);
                report(
                    &format!("{name} rounded={round} box pocket gap {gap}"),
                    &body,
                    &[top],
                    t,
                    None,
                    None,
                );
                let ball = finished(
                    "ball",
                    sweep::test_support::ball_poled_z(0.6, Vec3::new(2., 2., 2. - gap - 0.6), tol),
                    tol,
                );
                let body = minus(&b, &ball);
                let top = facing(&body, [0., 0., 1.]);
                report(
                    &format!("{name} rounded={round} ball void gap {gap}"),
                    &body,
                    &[top],
                    t,
                    None,
                    None,
                );
            }
        }
    });
    // E: a box with round uprights opened at a side, and a hole in the floor near that side.
    go("E-hole-by-side", &|name| {
        for gap in [0.25_f64, 0.3, 0.39, 0.45] {
            let (t, r) = (0.2, 0.4);
            let b = rounded(
                &finished("b", block::<f64>(6., 4., 2., tol), tol),
                r,
                |a, b| (a.z - b.z).abs() > 1.0,
            );
            let tool = drill(
                &[(0., -1.), (0.5, -1.), (0.5, 3.), (0., 3.)],
                [1., 0., 0.],
                std::f64::consts::FRAC_PI_2,
                [3., gap + 0.5, 0.],
            );
            let body = minus(&b, &tool);
            let side = facing(&body, [0., -1., 0.]);
            let (iw, id, ir) = (6. - 2. * t, 4. - 2. * t, r - t);
            let pi = std::f64::consts::PI;
            let sec = iw * id - (4. - pi) * ir * ir + (6. - 2. * r) * t - pi * 0.49;
            report(
                &format!("{name} gap {gap}"),
                &body,
                &[side],
                t,
                Some(sec * (2. - 2. * t)),
                None,
            );
        }
    });
    // F: a round bar under a lid that is tilted along it: the moved round falls short on an ellipse.
    go("F-short-ellipse", &|name| {
        for tilt in [0.0_f64, 0.01, 0.05] {
            let (r, t) = (1.0, 0.2);
            let bar = finished(
                "bar",
                prism(
                    vec![(Point2::new(1., 0.), 1.), (Point2::new(-1., 0.), 1.)],
                    3.,
                    tol,
                ),
                tol,
            );
            let lid = under(
                Half {
                    n: unit([0., 1., tilt]),
                    d: r * (15_f64).to_radians().cos(),
                },
                tol,
            );
            let body = meet(&bar, &lid);
            report(
                &format!("{name} tilt {tilt}"),
                &body,
                &[facing(&body, [0., 1., tilt])],
                t,
                None,
                None,
            );
        }
    });
    // G: a cone cut by a leaning plane, opened at its narrow end: the two ends at different heights.
    go("G-cone-and-plane", &|name| {
        for k in [
            -0.5_f64, -0.2, -1e-4, 0., 1e-4, 0.05, 0.2499, 0.25, 0.3, 0.6,
        ] {
            for t in [0.05, 0.15] {
                // Radius 2 - z/4 for z in 0..2; the plane x = 0.7 at the top, leaning in going up by k.
                let cone = drill(
                    &[(0., 0.), (2., 0.), (1.5, 2.), (0., 2.)],
                    [1., 0., 0.],
                    std::f64::consts::FRAC_PI_2,
                    [0.; 3],
                );
                let n = unit([1., 0., k]);
                let body = meet(
                    &cone,
                    &under(
                        Half {
                            n,
                            d: n[0] * 0.7 + n[2] * 2.,
                        },
                        tol,
                    ),
                );
                let s = 0.25_f64.hypot(1.);
                let sp = k.hypot(1.);
                let foot = 2. - t * 0.25 / s;
                let foot2 = if k > 0. { 2. - t * k / sp } else { 2. };
                let rad = |z: f64| {
                    let i = 2. - z / 4. - t * s;
                    if z > foot {
                        i.max(1.5 - (2. - z) / 0.25)
                    } else {
                        i
                    }
                };
                let x = |z: f64| {
                    let i = 0.7 + k * (2. - z) - t * sp;
                    if k > 0. && z > foot2 {
                        i.max(0.7 - (2. - z) / k)
                    } else {
                        i
                    }
                };
                let sec = |z: f64| {
                    let (r, x) = (rad(z), x(z));
                    std::f64::consts::PI * r * r - segment(r, x)
                };
                let mut st = vec![t, foot, foot2, 2.];
                st.sort_by(f64::total_cmp);
                let h: f64 = st.windows(2).map(|w| simpson(&sec, w[0], w[1])).sum();
                report(
                    &format!("{name} k {k}"),
                    &body,
                    &[facing(&body, [0., 0., 1.])],
                    t,
                    Some(h),
                    None,
                );
            }
        }
    });
    // H: a void that is a frustum, opened at its floor.
    go("H-void", &|name| {
        for k in [-0.3_f64, 0., 0.3] {
            let t = 0.15;
            let h = 1.0;
            let mut v = posed_box("v", [(-9., 9.), (-9., 9.), (0., h)], &Pose::rest(), tol);
            for n in [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]] {
                let m = unit([n[0], n[1], -k]);
                v = meet(
                    &v,
                    &under(
                        Half {
                            n: m,
                            d: m[0] * n[0] + m[1] * n[1],
                        },
                        tol,
                    ),
                );
            }
            let body = minus(
                &posed_box("b", [(-3., 3.), (-3., 3.), (-2., 3.)], &Pose::rest(), tol),
                &v,
            );
            // The floor of the void looks up: material below.
            let floor = body
                .faces()
                .map(|f| f.0)
                .find(|&f| match body.face_surface(f) {
                    Ok(geom::Surface::Plane { frame }) => {
                        let m = body.get_face(f).unwrap().sense.signed(frame.axis());
                        m.z > 0.99 && frame.origin().z.abs() < 1e-9
                    }
                    _ => false,
                })
                .unwrap();
            let s = k.hypot(1.);
            // Half-width of the void with its walls at z.
            let foot = if k > 0. { -t * k / s } else { 0. };
            let half = |z: f64| {
                let o = 1. + k * z + t * s;
                if k > 0. {
                    if z < 0. {
                        o.min(f64::INFINITY).max(0.)
                    } else {
                        o
                    }
                } else {
                    o
                }
            };
            let hole = |z: f64| {
                if k > 0. && z < 0. {
                    // walls between the ends and their outer sides
                    let inn = 1. - z / k;
                    (4. * half(z).powi(2) - 4. * inn.powi(2)).max(0.)
                } else {
                    4. * half(z).powi(2)
                }
            };
            let shut = simpson(&hole, foot, 0.) + simpson(&hole, 0., h + t);
            let cav = (6. - 2. * t).powi(2) * (5. - 2. * t) - shut;
            report(
                &format!("{name} k {k}"),
                &body,
                &[floor],
                t,
                Some(cav),
                None,
            );
        }
    });
    // I: a drafted box with round uprights, the ordinary cup, narrowing and widening.
    go("I-drafted-round", &|name| {
        for k in [0.05_f64, -0.05] {
            let mut v = posed_box("v", [(-9., 9.), (-9., 9.), (0., 2.)], &Pose::rest(), tol);
            for n in [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]] {
                let m = unit([n[0], n[1], k]);
                v = meet(
                    &v,
                    &under(
                        Half {
                            n: m,
                            d: m[0] * n[0] * 1.5 + m[1] * n[1] * 1.5,
                        },
                        tol,
                    ),
                );
            }
            let body = rounded(&v, 0.4, |a, b| (a.z - b.z).abs() > 1.0);
            report(
                &format!("{name} k {k}"),
                &body,
                &[facing(&body, [0., 0., 1.])],
                0.1,
                None,
                None,
            );
        }
    });
    // J: opened at two faces of a thin post: both ends stand on one narrow wall.
    go("J-roof", &|name| {
        for w in [0.05_f64, 0.15, 0.6] {
            let (t, k, h, l) = (0.2, 1.0_f64, 2.0, 3.0);
            let bar = finished(
                "bar",
                prism(
                    [
                        (-w / 2. - k * h, 0.),
                        (w / 2. + k * h, 0.),
                        (w / 2., h),
                        (-w / 2., h),
                    ]
                    .iter()
                    .map(|&(x, y)| (Point2::new(x, y), 0.))
                    .collect(),
                    l,
                    tol,
                ),
                tol,
            );
            // The hollow: less the caps, the floor (flat ends), the top's wall, a strip w wide.
            let area = (2. * w + 2. * k * h) / 2. * h
                - (w + 2. * k * h + w + 2. * k * (h - t)) / 2. * t
                - w * t;
            report(
                &format!("{name} w {w}"),
                &bar,
                &[facing(&bar, [k, 1., 0.]), facing(&bar, [-k, 1., 0.])],
                t,
                Some(area * (l - 2. * t)),
                None,
            );
        }
    });
    // K: a mouth with an off-centre hole of a leaning wall, in a leaning body.
    go("K-inner-loop", &|name| {
        for k in [-0.3_f64, 0.3] {
            for gap in [0.25_f64, 0.42, 0.8] {
                let t = 0.2;
                let slab = finished("slab", block::<f64>(4., 4., 2., tol), tol);
                // Radius 0.8 at the top (z = 2), 0.8 + 2k at the foot.
                let tool = drill(
                    &[(0., -0.5), (0.8 + k * 2.5, -0.5), (0.8 - k, 3.), (0., 3.)],
                    [1., 0., 0.],
                    std::f64::consts::FRAC_PI_2,
                    [4. - 0.8 - gap, 2., 0.],
                );
                let body = minus(&slab, &tool);
                let s = k.hypot(1.);
                let foot = 2. - t * k.abs() / s;
                // The hole's wall stands from r0(z) out by t*s, or its end where the wall leans over.
                let out = |z: f64| {
                    let o = 0.8 + k * (2. - z) + t * s;
                    o
                };
                let end = |z: f64| {
                    if k < 0. {
                        0.8 + (2. - z) / -k
                    } else {
                        f64::INFINITY
                    }
                };
                let sec = |z: f64| {
                    let ro = if z > foot { out(z).min(end(z)) } else { out(z) };
                    let d = 0.8 + gap - t;
                    (4. - 2. * t).powi(2) - (std::f64::consts::PI * ro * ro - segment(ro, d))
                };
                let mut zc = vec![t, foot, 2.];
                let _ = &mut zc;
                let h: f64 = zc.windows(2).map(|w| simpson(&sec, w[0], w[1])).sum();
                report(
                    &format!("{name} k {k} gap {gap}"),
                    &body,
                    &[facing(&body, [0., 0., 1.])],
                    t,
                    Some(h),
                    None,
                );
            }
        }
    });
    // N: a tapered bar and a tapered bore, each opened at its round side.
    go("N-taper-side", &|name| {
        for k in [0.25_f64, 0.0, -0.25] {
            let body = turned(&[(0., 0.), (2., 0.), (2. - k * 2., 2.), (0., 2.)]);
            let side = which(&body, |s| {
                matches!(s, geom::Surface::Cone(_) | geom::Surface::Cylinder { .. })
            });
            println!("     {} side faces", side.len());
            report(&format!("{name} bar k {k}"), &body, &side, 0.2, None, None);
            let body = turned(&[(1., 0.), (3., 0.), (3., 2.), (1. + k * 2., 2.)]);
            let all = which(&body, |s| {
                matches!(s, geom::Surface::Cone(_) | geom::Surface::Cylinder { .. })
            });
            let near = |f: &FaceKey| {
                body.get_face(*f).is_some() && {
                    let e = body.edges().any(|(e, d)| {
                        let (a, b) = topo::readback::edge_sides(&body, e).unwrap().faces();
                        let _ = d;
                        (a == *f || b == *f) && {
                            let (v, _) = body.edge_vertices(e).unwrap();
                            let p = body.vertex_points().find(|(k, _)| *k == v).unwrap().1;
                            p.x.hypot(p.z) < 1.8
                        }
                    });
                    e
                }
            };
            let bore: Vec<FaceKey> = all.into_iter().filter(near).collect();
            println!("     {} bore faces", bore.len());
            report(&format!("{name} bore k {k}"), &body, &bore, 0.2, None, None);
        }
    });
    // O: an octagon whose sides stand upright but for one that leans in and is short.
    go("O-short-side", &|name| {
        for side in [0.9_f64, 0.5, 0.3] {
            let (t, h) = (0.2, 2.0);
            let mut hs = vec![
                Half {
                    n: [0., 0., 1.],
                    d: h,
                },
                Half {
                    n: [0., 0., -1.],
                    d: 0.,
                },
            ];
            for n in [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]] {
                hs.push(Half {
                    n: [n[0], n[1], 0.],
                    d: 2.,
                });
            }
            // A corner cut at 45 degrees, `side` long at the top, leaning in by 0.3.
            let u = std::f64::consts::FRAC_1_SQRT_2;
            let off = 2. * 2. * u - side / 2.;
            let m = unit([u, u, 0.3]);
            let on = [u * off, u * off, h];
            hs.push(Half {
                n: m,
                d: dot(m, on),
            });
            let mut solid = Poly::cube(30.);
            for q in &hs {
                solid = solid.clip(*q);
            }
            let body = body_of(&hs, tol).unwrap();
            report(
                &format!("{name} {side}"),
                &body,
                &[facing(&body, [0., 0., 1.])],
                t,
                Some(hollow(&hs, &solid, &[0], t, true)),
                Some(hollow(&hs, &solid, &[0], t, false)),
            );
        }
    });
    // P: an opened round that falls away from the edge faster than the wall's end goes in.
    go("P-falls-away", &|name| {
        for lean in [0.02_f64, 0.05, 0.3] {
            // A bar of radius 1 with a flat side near its edge: the round is opened, the flat kept.
            let t = 0.2;
            let r = 1.0;
            let bar = finished(
                "bar",
                prism(
                    vec![(Point2::new(r, 0.), 1.), (Point2::new(-r, 0.), 1.)],
                    3.,
                    tol,
                ),
                tol,
            );
            // The flat x*cos + y*sin <= d meets the round at angle phi from its normal; n.m = cos(phi) = lean.
            let body = meet(
                &bar,
                &under(
                    Half {
                        n: [1., 0., 0.],
                        d: r * lean,
                    },
                    tol,
                ),
            );
            let round = which(&body, |s| matches!(s, geom::Surface::Cylinder { .. }));
            // Section: inside the round, past t from the flat, or past the end (|y| > the edge's).
            let e = (r * r - lean * lean).sqrt();
            // Where the end would leave the round before the wall is `t` deep it ends on the round.
            let falls = t > 2. * lean;
            let seg = |x: f64| std::f64::consts::PI * r * r - segment(r, x);
            let half = 0.5 * seg(lean - t)
                + if falls {
                    0.
                } else {
                    0.5 * (seg(lean) - seg(lean - t)) - e * t
                };
            report(
                &format!("{name} n.m {lean}"),
                &body,
                &round,
                t,
                Some(2. * half * (3. - 2. * t)),
                None,
            );
        }
    });
    // L: a long thin wall, and short edges.
    go("L-thin", &|name| {
        for (w, l, t) in [(0.05_f64, 20., 0.002), (0.02, 20., 0.004)] {
            let k = 0.1_f64;
            let h = 0.05;
            let mut v = posed_box("v", [(-30., 30.), (-9., 9.), (0., h)], &Pose::rest(), tol);
            let mut hs = vec![
                Half {
                    n: [0., 0., 1.],
                    d: h,
                },
                Half {
                    n: [0., 0., -1.],
                    d: 0.,
                },
            ];
            for (n, o) in [
                ([1., 0.], l / 2.),
                ([-1., 0.], l / 2.),
                ([0., 1.], w / 2.),
                ([0., -1.], w / 2.),
            ] {
                let m = unit([n[0], n[1], k]);
                let q = Half {
                    n: m,
                    d: m[0] * n[0] * o + m[1] * n[1] * o,
                };
                hs.push(q);
                v = meet(&v, &under(q, tol));
            }
            let mut solid = Poly::cube(30.);
            for q in &hs {
                solid = solid.clip(*q);
            }
            report(
                &format!("{name} {w}x{l}"),
                &v,
                &[facing(&v, [0., 0., 1.])],
                t,
                Some(hollow(&hs, &solid, &[0], t, true)),
                Some(hollow(&hs, &solid, &[0], t, false)),
            );
        }
    });
    // M: a sphere's zone cut by a plane, opened at the top.
    go("M-zone-and-plane", &|name| {
        for t in [0.05_f64, 0.2] {
            let ball = finished(
                "ball",
                sweep::test_support::ball_poled_z(2.0, Vec3::new(0., 0., 0.), tol),
                tol,
            );
            let z1 = 1.2;
            let body = meet(
                &meet(
                    &ball,
                    &under(
                        Half {
                            n: [0., 0., 1.],
                            d: z1,
                        },
                        tol,
                    ),
                ),
                &meet(
                    &under(
                        Half {
                            n: [0., 0., -1.],
                            d: 0.5,
                        },
                        tol,
                    ),
                    &under(
                        Half {
                            n: [1., 0., 0.],
                            d: 0.7,
                        },
                        tol,
                    ),
                ),
            );
            let r1 = 1.6;
            let foot = z1 * (1. - t / 2.);
            let rad = |z: f64| {
                let i = ((2. - t).powi(2) - z * z).max(0.).sqrt();
                if z > foot { i.max(r1 * z / z1) } else { i }
            };
            let sec = |z: f64| {
                let r = rad(z);
                std::f64::consts::PI * r * r - segment(r, 0.7 - t)
            };
            let h = simpson(&sec, -0.5 + t, foot) + simpson(&sec, foot, z1);
            report(
                name,
                &body,
                &[facing(&body, [0., 0., 1.])],
                t,
                Some(h),
                None,
            );
        }
    });
}

fn main() {
    std::panic::set_hook(Box::new(|i| {
        let s = i.to_string();
        eprintln!("panic: {}", s.chars().take(400).collect::<String>());
    }));
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("fuzz") => fuzz(a[2].parse().unwrap(), a[3].parse().unwrap(), &a[4]),
        Some("diag") => diag(
            a[2].parse().unwrap(),
            a[3].parse().unwrap(),
            a[4].parse().unwrap(),
            &a[5],
        ),
        _ => cases(a.get(2).cloned()),
    }
}
