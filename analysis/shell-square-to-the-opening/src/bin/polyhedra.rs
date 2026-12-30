//! `polyhedra <seed> <bodies> <general|frustum|many>`: every face of random
//! convex polyhedra opened alone at four thicknesses, counted by which hollow
//! the kernel builds and by whether the mouth of the straight-sided one keeps
//! its sides over the last `t`, worked out by clipping polygons.
use geom_core::{Tol, WorkAllowance};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support::finished;
use topo::test_support::meeting::{Pose, posed_box};
use topo::{AtRestBody, Body, FaceKey, Opening, OpeningMode};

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

/// Counts the openings of one face, or of several apart, under "square to the opening".
fn count(seed: u64, n: usize, kind: &str) {
    let tol = Tol::witness();
    let mut tally: std::collections::BTreeMap<String, usize> = Default::default();
    for case in 0..n {
        let mut r = Rng(seed.wrapping_mul(1_000_003).wrapping_add(case as u64));
        let mut hs = random_planes(&mut r, kind);
        let mut solid = Poly::cube(30.0);
        for h in &hs {
            solid = solid.clip(*h);
        }
        hs.retain(|h| {
            solid
                .faces
                .iter()
                .any(|(g, p)| norm(sub(g.n, h.n)) < 1e-12 && g.d == h.d && area(p) > 1e-4)
        });
        if hs.len() < 4 || solid.volume() < 0.05 {
            continue;
        }
        let Some(body) = catch_unwind(AssertUnwindSafe(|| body_of(&hs, tol)))
            .ok()
            .flatten()
        else {
            continue;
        };
        for (o, m) in hs.iter().enumerate() {
            let Some(face) = face_on(&body, *m) else {
                continue;
            };
            for t in [0.03, 0.08, 0.15, 0.25] {
                let t = t * r.f(0.8, 1.2);
                let is = |mode| {
                    let opening = Opening::of_list(vec![face], mode).unwrap();
                    topo::shell_open(&body, t, &opening, tol, WorkAllowance::ONE).is_ok()
                };
                let (sq, fl) = (is(OpeningMode::Square), is(OpeningMode::Flat));
                let closed = topo::shell(&body, t, tol, WorkAllowance::ONE).is_ok();
                let rev = Half {
                    n: [-m.n[0], -m.n[1], -m.n[2]],
                    d: -(m.d - t),
                };
                // The walls' planes in the last `t`: a side through where the moved face lies `t` down, or the moved face.
                let mut h_all = Poly::cube(30.0);
                let mut slab = Poly::cube(30.0).clip(*m).clip(rev);
                let mut low = Poly::cube(30.0).clip(Half { n: m.n, d: m.d - t });
                h_all = h_all.clip(*m);
                let mut leans_in = 0;
                for (i, h) in hs.iter().enumerate() {
                    if i == o {
                        continue;
                    }
                    let moved = Half { n: h.n, d: h.d - t };
                    h_all = h_all.clip(moved);
                    low = low.clip(moved);
                    let c = dot(h.n, m.n);
                    let side = if c > 1e-12 {
                        // Along m.n, through moved ∩ {m.n·x = m.d - t}.
                        let flat = add(h.n, m.n, -c);
                        let l = norm(flat);
                        leans_in += usize::from(shared(&solid, *h, *m));
                        Half {
                            n: unit(flat),
                            d: (moved.d - c * (m.d - t)) / l,
                        }
                    } else {
                        moved
                    };
                    slab = slab.clip(side);
                }
                let edges = |p: &Poly, at: f64| -> Option<std::collections::BTreeSet<usize>> {
                    // Which walls bound the section at the height `at`: the walls whose faces have an edge there.
                    let mut set = std::collections::BTreeSet::new();
                    let top = p.faces.iter().find(|(g, q)| {
                        dot(g.n, m.n).abs() > 1.0 - 1e-12
                            && (dot(m.n, q[0]) - at).abs() < 1e-9
                            && area(q) > 1e-10
                    })?;
                    let q = &top.1;
                    for i in 0..q.len() {
                        let (a, b) = (q[i], q[(i + 1) % q.len()]);
                        if norm(sub(a, b)) < 1e-9 {
                            continue;
                        }
                        let mid = add(a, sub(b, a), 0.5);
                        for (j, (g, w)) in p.faces.iter().enumerate() {
                            let _ = (j, w);
                            if dot(g.n, m.n).abs() < 1.0 - 1e-12
                                && (dot(g.n, mid) - g.d).abs() < 1e-9
                            {
                                // Name the wall by its own plane's direction across the opened face.
                                let d = unit(add(g.n, m.n, -dot(g.n, m.n)));
                                if let Some(k) = hs.iter().position(|h| {
                                    let e = add(h.n, m.n, -dot(h.n, m.n));
                                    norm(e) > 1e-12 && norm(sub(unit(e), d)) < 1e-9
                                }) {
                                    set.insert(k);
                                }
                            }
                        }
                    }
                    Some(set)
                };
                let bottom = edges(&slab, m.d - t);
                let top = edges(&slab, m.d);
                let flat_top = edges(&h_all, m.d);
                let exists = top.is_some() && slab.volume() > 1e-9;
                let way2 = closed && exists && bottom == top;
                let way1 = fl && exists && bottom == top && flat_top == top;
                let key = format!(
                    "leans_in={} new={} (second {} first {}) today={} flat={} closed={} hollow_there={}",
                    u8::from(leans_in > 0),
                    u8::from(way1 || way2),
                    u8::from(way2),
                    u8::from(way1),
                    u8::from(sq),
                    u8::from(fl),
                    u8::from(closed),
                    u8::from(exists)
                );
                *tally.entry(key).or_default() += 1;
            }
        }
    }
    for (k, n) in tally {
        println!("TALLY {n:6} {k}");
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    std::panic::set_hook(Box::new(|_| {}));
    count(a[1].parse().unwrap(), a[2].parse().unwrap(), &a[3]);
}
