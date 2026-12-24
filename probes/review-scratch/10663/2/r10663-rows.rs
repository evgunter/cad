//! Scratch oracle.
#![allow(warnings, clippy::all, clippy::pedantic)]
use super::*;
use core::f64::consts::PI;

type V2 = [f64; 2];
type V = [f64; 3];

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn s(&mut self) -> f64 {
        2.0 * self.u() - 1.0
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.u() * n as f64) as usize % n
    }
    fn dir(&mut self) -> V {
        loop {
            let v = [self.s(), self.s(), self.s()];
            let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            if n > 0.1 && n < 1.0 {
                return v.map(|c| c / n);
            }
        }
    }
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn unit(a: V) -> V {
    let n = dot(a, a).sqrt();
    a.map(|c| c / n)
}
fn add(a: V, b: V, t: f64) -> V {
    core::array::from_fn(|k| a[k] + t * b[k])
}

/// A polygon face: loop of (vertex key, 3-point in reference frame), edge key per side, run flag.
struct Poly {
    pts: Vec<V>,
}
struct Pose {
    r: [V; 3],
    o: V,
}
impl Pose {
    fn at(&self, p: V) -> V {
        core::array::from_fn(|k| self.o[k] + p[0] * self.r[0][k] + p[1] * self.r[1][k] + p[2] * self.r[2][k])
    }
    fn dir(&self, p: V) -> V {
        core::array::from_fn(|k| p[0] * self.r[0][k] + p[1] * self.r[1][k] + p[2] * self.r[2][k])
    }
}

fn p3(p: V) -> Point3<Interval> {
    Point3::new(iv0(p[0]), iv0(p[1]), iv0(p[2]))
}

/// loop: vertex keys; sides: (edge key, plus, carrier start, carrier end)
struct Face {
    s: (Surface<Interval>, Boundary),
    o: V,
    u: V,
    w: V,
}
fn face_of(
    vs: &[(u64, V)],
    sides: &[(u64, bool, V, V)],
    (o, u, n): (V, V, V),
) -> Face {
    let k = vs.len();
    let edges: Vec<Rim> = (0..k)
        .map(|i| {
            let (key, plus, a, b) = sides[i];
            let (s, e) = (vs[i].0, vs[(i + 1) % k].0);
            Rim {
                key: edge(key),
                arc: Some(run_edge(chord_segment(p3(a), p3(b)))),
                ends: if plus { [vertex(s), vertex(e)] } else { [vertex(e), vertex(s)] },
                uses: vec![Use { plus, image: None, iso: None, curve: None }],
                ..Rim::bare()
            }
        })
        .collect();
    let v3 = |a: V| Vec3::new(iv0(a[0]), iv0(a[1]), iv0(a[2]));
    let mut b = Boundary::of_cells(edges, vs.iter().map(|&(k, p)| (vertex(k), p3(p))).collect());
    b.walk = Some(Walk::ringless((0..k).map(|i| (i, sides[i].1)).collect()));
    let all: Vec<VertexKey> = vs.iter().map(|&(k, _)| vertex(k)).collect();
    let b = b.with_runs().with_vertex_runs(&all);
    Face {
        s: (Surface::Plane { frame: geom::Frame::new(p3(o), v3(n), v3(u)) }, b),
        o,
        u,
        w: cross(n, u),
    }
}

fn inside(poly: &[V2], p: V2) -> bool {
    let mut c = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a[1] > p[1]) != (b[1] > p[1]) {
            let x = a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if p[0] < x {
                c = !c;
            }
        }
    }
    c
}
fn seg_dist(p: V2, a: V2, b: V2) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1])).clamp(0.0, 1.0);
    (p[0] - a[0] - t * d[0]).hypot(p[1] - a[1] - t * d[1])
}

/// Deepest common point on the line p + t d, in every polygon.
fn deepest_on(p: V2, d: V2, polys: &[&[V2]], depth: &dyn Fn(V2) -> f64) -> Option<f64> {
    let mut ts = Vec::new();
    for q in polys {
        for i in 0..q.len() {
            let (a, b) = (q[i], q[(i + 1) % q.len()]);
            let e = [b[0] - a[0], b[1] - a[1]];
            let det = d[0] * e[1] - d[1] * e[0];
            if det.abs() < 1e-300 {
                continue;
            }
            let t = ((a[0] - p[0]) * e[1] - (a[1] - p[1]) * e[0]) / det;
            if t.is_finite() && t.abs() < 100.0 {
                ts.push(t);
            }
        }
    }
    ts.sort_by(f64::total_cmp);
    let at = |t: f64| [p[0] + t * d[0], p[1] + t * d[1]];
    let mut best: Option<f64> = None;
    for w in ts.windows(2) {
        if w[1] - w[0] < 1e-15 {
            continue;
        }
        if polys.iter().all(|q| inside(q, at(0.5 * (w[0] + w[1])))) {
            for k in 0..=8 {
                let v = depth(at(w[0] + (w[1] - w[0]) * k as f64 / 8.0));
                best = Some(best.map_or(v, |b| b.max(v)));
            }
        }
    }
    best
}

fn cell_poly((lo, hi): ((f64, f64), (f64, f64)), f: &Face, o: V, u: V, w: V) -> Vec<V2> {
    // the cell's corners in reference xy
    [(lo.0, hi.0), (lo.1, hi.0), (lo.1, hi.1), (lo.0, hi.1)]
        .iter()
        .map(|&(a, b)| {
            let p = add(add(o, u, a), w, b);
            [p[0], p[1]]
        })
        .collect()
}

#[test]
fn r10663_oracle() {
    use core::sync::atomic::Ordering::Relaxed;
    let env = |k: &str, d: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let n = env("R_N", 200_000);
    let mode = env("R_MODE", 0); // 0 own carriers, 1 shared carriers with pins
    let mut g = Rng(env("R_SEED", 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let eps = Tol::witness().eps();
    let (mut asked, mut two, mut cert, mut fired, mut fired_over, mut cover_bad, mut cover_n) =
        (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let mut hist = std::collections::BTreeMap::<(bool, u64), u64>::new();
    let mut top: Vec<(f64, bool, String)> = Vec::new();
    let mut exact = (0u64, 0u64);
    let mut angles = std::collections::BTreeSet::new();
    for trial in 0..n {
        let theta = match g.pick(8) {
            0 => 180.0,
            1 => 90.0,
            2 => 180.0 + g.s() * 1e-6,
            _ => 8.0 + 344.0 * g.u(),
        };
        let th = theta.to_radians();
        let small = |g: &mut Rng| if g.pick(3) == 0 { 10f64.powf(-2.5 * g.u()) } else { 0.5 + 2.0 * g.u() };
        let (l1, l2) = (small(&mut g), small(&mut g));
        let far = [[l1, 0.0], [l2 * th.cos(), l2 * th.sin()]];
        let ring = |g: &mut Rng, a: f64, b: f64| -> Vec<V2> {
            let k = ((b - a) / 1.0).ceil().max(1.0) as usize + g.pick(2);
            (1..=k)
                .map(|i| {
                    let h = a + (b - a) * i as f64 / (k + 1) as f64;
                    let r = if g.pick(3) == 0 { 10f64.powf(-2.0 * g.u()) } else { 1.0 + 2.0 * g.u() };
                    [r * h.cos(), r * h.sin()]
                })
                .collect()
        };
        let tau = 2.0 * PI;
        let rx = ring(&mut g, th, tau);
        let ry = ring(&mut g, 0.0, th);
        // displacements of Y's three points
        let mags = [0.0, 0.5, 0.99, 0.99, 1.2, 2.0, 3.0, 10.0, 30.0, 1e3, 1e5];
        let kind = g.pick(6);
        let m0 = mags[g.pick(mags.len())] * eps;
        let one = g.dir();
        let mut d: [V; 3] = [[0.0; 3]; 3];
        match kind {
            0 => {}
            1 => d = [one.map(|c| c * m0); 3],
            2 => {
                // turned about an edge: one far end lifted / swung
                let k = 1 + g.pick(2);
                d[k] = g.dir().map(|c| c * m0);
            }
            3 => d[0] = one.map(|c| c * m0),
            _ => {
                for k in 0..3 {
                    let m = if g.pick(2) == 0 { m0 } else { mags[g.pick(5)] * eps };
                    d[k] = g.dir().map(|c| c * m);
                }
            }
        }
        if g.pick(3) == 0 {
            for k in 0..3 {
                d[k][2] = 0.0;
            }
        }
        // pins, mode 1
        let mut pinx = [[0.0; 3]; 3];
        let mut piny = [[0.0; 3]; 3];
        if mode == 1 {
            for k in 0..3 {
                pinx[k] = g.dir().map(|c| c * 0.99 * eps);
                piny[k] = g.dir().map(|c| c * 0.99 * eps);
                pinx[k][2] = 0.0;
            }
        }
        // X in z=0: carriers (true rims) at base points; X's stored vertices = base + pinx.
        let base: [V; 3] = [[0.0; 3], [far[0][0], far[0][1], 0.0], [far[1][0], far[1][1], 0.0]];
        let yv: [V; 3] = core::array::from_fn(|k| add(add(base[k], pinx[k], 1.0), d[k], 1.0));
        let yt: [V; 3] = core::array::from_fn(|k| add(yv[k], piny[k], 1.0)); // Y's true rim ends
        // Y plane z = c + a x + b y through yt
        let dz: [f64; 3] = core::array::from_fn(|k| d[k][2] + piny[k][2] + pinx[k][2]);
        // solve with displaced xy
        let (x0, x1, x2) = (yt[0], yt[1], yt[2]);
        let (ax, ay, bx, by) = (x1[0] - x0[0], x1[1] - x0[1], x2[0] - x0[0], x2[1] - x0[1]);
        let det = ax * by - ay * bx;
        // straight corners: choose the lean free
        let (za, zb);
        if det.abs() < 1e-3 * l1 * l2 {
            if dz.iter().any(|&z| z != 0.0) {
                // keep in a plane: a lift with the same rate along the line and a free tilt
                let along = (dz[1] - dz[0]) / l1;
                let t = g.s() * 1e-6 * g.u();
                za = along;
                zb = t;
                // far2 is then off the plane by up to eps-size; put it on it.
            } else {
                za = 0.0;
                zb = if g.pick(2) == 0 { 0.0 } else { g.s() * 10f64.powf(-9.0 * g.u()) };
            }
        } else {
            za = ((dz[1] - dz[0]) * by - (dz[2] - dz[0]) * ay) / det;
            zb = ((dz[2] - dz[0]) * ax - (dz[1] - dz[0]) * bx) / det;
        }
        let zc = dz[0] - za * x0[0] - zb * x0[1];
        let on = |p: V| [p[0], p[1], zc + za * p[0] + zb * p[1]];
        let mut yt3 = yt;
        let mut yv3 = yv;
        for k in 0..3 {
            let was = yt3[k][2];
            yt3[k] = on(yt3[k]);
            if mode == 0 {
                yv3[k] = yt3[k];
            } else {
                yv3[k][2] += yt3[k][2] - was;
            }
        }
        let (r0, tmp) = (g.dir(), g.dir());
        let r2 = unit(cross(r0, tmp));
        let r1 = cross(r2, r0);
        let pose = if g.pick(3) == 0 {
            Pose { r: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], o: [0.0; 3] }
        } else {
            Pose { r: [r0, r1, r2], o: g.dir().map(|c| c * 1.5) }
        };
        let xyz = |p: V2| [p[0], p[1], 0.0];
        // X loop: v, P2, rx.., P1
        let mut xl: Vec<(u64, V)> = vec![(1, add(base[0], pinx[0], 1.0)), (3, add(base[2], pinx[2], 1.0))];
        let mut xt: Vec<V> = vec![base[0], base[2]];
        for (i, &p) in rx.iter().enumerate() {
            xl.push((10 + i as u64, xyz(p)));
            xt.push(xyz(p));
        }
        xl.push((2, add(base[1], pinx[1], 1.0)));
        xt.push(base[1]);
        let mut yl: Vec<(u64, V)> = vec![(1, yv3[0]), (2, yv3[1])];
        let mut ytl: Vec<V> = vec![yt3[0], yt3[1]];
        for (i, &p) in ry.iter().enumerate() {
            yl.push((30 + i as u64, on(xyz(p))));
            ytl.push(on(xyz(p)));
        }
        yl.push((3, yv3[2]));
        ytl.push(yt3[2]);
        let sides = |l: &Vec<(u64, V)>, t: &Vec<V>, x: bool| -> Vec<(u64, bool, V, V)> {
            let k = l.len();
            (0..k)
                .map(|i| {
                    let j = (i + 1) % k;
                    let (first, last) = (i == 0, i == k - 1);
                    let shared = |e: usize| if mode == 1 { [base[0], base[e]] } else { [ytl[0], if e == 1 { ytl[1] } else { yt3[2] }] };
                    if first || last {
                        let e = if x { if first { 2 } else { 1 } } else if first { 1 } else { 2 };
                        let [a, b] = if x { [base[0], base[e]] } else { shared(e) };
                        (e as u64, first, pose.at(a), pose.at(b))
                    } else {
                        ((if x { 100 } else { 200 }) + i as u64, true, pose.at(t[i]), pose.at(t[j]))
                    }
                })
                .collect()
        };
        let posed = |l: &Vec<(u64, V)>| -> Vec<(u64, V)> { l.iter().map(|&(k, p)| (k, pose.at(p))).collect() };
        // charts
        let hu = g.u() * tau;
        let xu = if g.pick(2) == 0 { [1.0, 0.0, 0.0] } else { [hu.cos(), hu.sin(), 0.0] };
        let xo = [g.s() * 0.3 * g.pick(2) as f64, g.s() * 0.3 * g.pick(2) as f64, 0.0];
        let ny = unit([-za, -zb, 1.0]);
        let hv = g.u() * tau;
        let yu0 = if g.pick(2) == 0 { [1.0, 0.0, 0.0] } else { [hv.cos(), hv.sin(), 0.0] };
        let yu = unit(add(yu0, ny, -dot(yu0, ny)));
        let yo = on([g.s() * 0.3 * g.pick(2) as f64, g.s() * 0.3 * g.pick(2) as f64, 0.0]);
        let (xw, yw) = ([-xu[1], xu[0], 0.0], cross(ny, yu));
        let fx = face_of(&posed(&xl), &sides(&xl, &xt, true), (pose.at(xo), pose.dir(xu), pose.dir([0.0, 0.0, 1.0])));
        let fy = face_of(&posed(&yl), &sides(&yl, &ytl, false), (pose.at(yo), pose.dir(yu), pose.dir(ny)));
        let xp: Vec<V2> = xt.iter().map(|p| [p[0], p[1]]).collect();
        let yp: Vec<V2> = ytl.iter().map(|p| [p[0], p[1]]).collect();
        // the shared rims as X truly holds them
        let depth = |p: V2| {
            let s = |e: usize| seg_dist(p, [base[0][0], base[0][1]], [base[e][0], base[e][1]]);
            s(1).min(s(2))
        };
        for _ in 0..3 {
            // a cell pair about a point beside the corner
            let size = 10f64.powf(-0.3 - 7.0 * g.u() * g.u());
            let c = match g.pick(3) {
                0 => [0.0, 0.0],
                1 => {
                    let h = g.u() * tau;
                    let r = size * 1.5 * g.u();
                    [r * h.cos(), r * h.sin()]
                }
                _ => {
                    let e = 1 + g.pick(2);
                    let t = g.u() * size * 2.0;
                    let l = if e == 1 { l1 } else { l2 };
                    [base[e][0] / l * t, base[e][1] / l * t]
                }
            };
            let rect = |g: &mut Rng, o: V, u: V, w: V| {
                let q = add([c[0], c[1], 0.0], o, -1.0);
                let (a, b) = (dot(q, u), dot(q, w));
                let k = 0.3 + 1.4 * g.u();
                let (f, h) = (g.u(), g.u());
                let k2 = k * (0.3 + 1.4 * g.u());
                ((a - f * size * k, a + (1.0 - f) * size * k), (b - h * size * k2, b + (1.0 - h) * size * k2))
            };
            let (cx, cy) = (rect(&mut g, xo, xu, xw), rect(&mut g, yo, yu, yw));
            let piece = |f: &Face, r: ((f64, f64), (f64, f64))| {
                let ball = Ball::holding(
                    f.s.0.point_eval(0.5 * (r.0 .0 + r.0 .1), 0.5 * (r.1 .0 + r.1 .1)),
                    f.s.0.rect_enclosure(r.0, r.1),
                );
                (ball, Local::of(&f.s.1, ball, band()))
            };
            let ((bx, lx), (by_, ly)) = (piece(&fx, cx), piece(&fy, cy));
            let sh = Shared::of(&fx.s.1, &fy.s.1, false);
            let near = Near::of(&sh, &lx, &ly);
            asked += 1;
            if near.edges.len() < 2 {
                continue;
            }
            two += 1;
            let px = Piece { ball: bx, ..cell_keyed(1, &fx.s, &lx, cx.0, cx.1) };
            let py = Piece { ball: by_, ..cell_keyed(2, &fy.s, &ly, cy.0, cy.1) };
            // coverage of each single-edge and the whole presentation
            if mode == 0 {
                for (p, f, poly, r, (o, u, w), second) in
                    [(&px, &fx, &xp, cx, (xo, xu, xw), false), (&py, &fy, &yp, cy, (yo, yu, yw), true)]
                {
                    let shared = near.side(second);
                    for against in [vec![shared[0]], vec![shared[1]], shared.clone()] {
                        let Ok(q) = present_plane(p, &against, &near.vertices, band()) else { continue };
                        let qs = q.pieces();
                        for _ in 0..3 {
                            let (a, b) = (r.0 .0 + g.u() * (r.0 .1 - r.0 .0), r.1 .0 + g.u() * (r.1 .1 - r.1 .0));
                            let s = add(add(o, u, a), w, b);
                            if !inside(poly, [s[0], s[1]]) {
                                continue;
                            }
                            cover_n += 1;
                            let m = |i: Interval| 0.5 * (i.lo() + i.hi());
                            let held = qs.iter().any(|q| match q.map {
                                Map::Affine { o, a: aa, b: bb } => {
                                    let (a0, a1, b0, b1) = (m(aa[0]), m(aa[1]), m(bb[0]), m(bb[1]));
                                    let det = a0 * b1 - a1 * b0;
                                    let e = [a - m(o[0]), b - m(o[1])];
                                    let (x, y) = ((e[0] * b1 - e[1] * b0) / det, (a0 * e[1] - a1 * e[0]) / det);
                                    let (tx, ty) = (1e-11 / a0.hypot(a1), 1e-11 / b0.hypot(b1));
                                    q.x.0 - tx <= x && x <= q.x.1 + tx && q.y.0 - ty <= y && y <= q.y.1 + ty
                                }
                                _ => true,
                            });
                            if !held {
                                cover_bad += 1;
                                if cover_bad < 4 {
                                    println!("UNCOVERED trial {trial} theta {theta} against {against:?} {:?}", (a, b));
                                }
                            }
                        }
                    }
                }
            }
            let none = FacePoses::default();
            r10663::FIRED.store(0, Relaxed);
            let out = departure(&px, &py, &near, band(), true, (&none, &none));
            let ok = matches!(out, Outcome::Certified { .. });
            let f = r10663::FIRED.load(Relaxed) > 0;
            if kind == 0 || m0 == 0.0 {
                exact.0 += 1;
                exact.1 += u64::from(ok);
            }
            if !ok {
                continue;
            }
            cert += 1;
            if f {
                fired += 1;
                angles.insert((theta / 45.0) as u64);
            }
            // the true common points in both cells
            let (qx, qy) = (cell_poly(cx, &fx, xo, xu, xw), cell_poly(cy, &fy, yo, yu, yw));
            let polys: [&[V2]; 4] = [&xp, &yp, &qx, &qy];
            let slope = za.hypot(zb);
            let mut deep: Option<f64> = None;
            let mut take = |p: V2, d: V2| {
                if let Some(v) = deepest_on(p, d, &polys, &depth) {
                    deep = Some(deep.map_or(v, |b: f64| b.max(v)));
                }
            };
            if slope < 1e-15 {
                if zc.abs() < 1e-15 {
                    for q in [&xp, &yp] {
                        for i in 0..q.len() {
                            let (a, b) = (q[i], q[(i + 1) % q.len()]);
                            let l = (b[0] - a[0]).hypot(b[1] - a[1]);
                            let d = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
                            for s in [0.0, 1e-13, -1e-13] {
                                take([a[0] - s * d[1], a[1] + s * d[0]], d);
                            }
                        }
                    }
                }
            } else {
                let q = [-zc * za / (slope * slope), -zc * zb / (slope * slope)];
                take(q, [-zb / slope, za / slope]);
            }
            let Some(v) = deep else { continue };
            let k = v / eps;
            if f && k > 0.01 {
                fired_over += 1;
            }
            *hist.entry((f, (k * 4.0).min(4e9) as u64)).or_default() += 1;
            if k > 0.9 {
                top.push((k, f, format!("trial {trial} kind {kind} theta {theta:.4} m0/eps {:.2} d/eps {:?} size {size:.1e} l {l1:.2e} {l2:.2e} z {za:.1e} {zb:.1e} {zc:.1e}", m0 / eps, d.map(|v| v.map(|c| (c / eps * 100.0).round() / 100.0)))));
            }
        }
    }
    println!("mode {mode} mutant {} asked {asked} near-two {two} certified {cert} by-edge {fired} by-edge over an overlap>.01eps {fired_over}; exact {exact:?}; angles/45 {angles:?}; coverage {cover_bad}/{cover_n}", r10663::mutant());
    println!("depth quarter-eps hist (fired, bin): {hist:?}");
    top.sort_by(|a, b| b.0.total_cmp(&a.0));
    for which in [true, false] {
        for t in top.iter().filter(|t| t.1 == which).take(6) {
            println!("{:.3} eps fired {} {}", t.0, t.1, t.2);
        }
    }
}
