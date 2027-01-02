//! Review battery of PR 11515: shapes of the review's own.
#![allow(warnings, clippy::all)]
use geom_core::{Band, Point3, Tol, Vec3};
use std::collections::{BTreeMap, BTreeSet};
use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
use topo::{Body, EdgeKey, FaceKey, HalfEdgeKey, VertexKey, test_support as ts};
type P = [f64; 3];
/// A polyhedron by Euler ops from named corners and faces (each a CCW
/// cycle of corner names about its outward normal), every edge
/// `spec(from, to)` and every face on the seed's placeholder; with each
/// edge and its two corner names in the direction its spec was stated.
/// Greedy: struts along face cycles, a face closed by `mef` once one
/// edge of it is missing and its run is contiguous in the seed face's
/// loop.
fn topology(
    corners: &[(&'static str, P)],
    faces: &[(&'static str, Vec<&'static str>)],
    spec: &dyn Fn(&str, &str) -> geom_brep::EdgeCurveSpec<f64>,
) -> (Body<f64>, ()) {
    let pos: BTreeMap<&str, P> = corners.iter().copied().collect();
    let t = Tol::witness();
    let pt = |p: P| Point3::new((p[0]), (p[1]), (p[2]));
    let nxt = |body: &Body<f64>, he: HalfEdgeKey| body.get_half_edge(he).unwrap().next;
    let start = |body: &Body<f64>, he: HalfEdgeKey| body.get_half_edge(he).unwrap().start;
    let mut made: Vec<(EdgeKey, &'static str, &'static str)> = Vec::new();
    let mut body = Body::new();
    let f0 = &faces[0].1;
    let seed = body
        .mvfs(pt(pos[f0[0]]), geom_brep::FaceSense::ALONG)
        .unwrap();
    let big = seed.face;
    let mut verts: BTreeMap<&'static str, VertexKey> = BTreeMap::new();
    verts.insert(f0[0], seed.vertex);
    let m = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            pt(pos[f0[1]]),
            spec(f0[0], f0[1]),
            t,
        )
        .unwrap();
    made.push((m.edge, f0[0], f0[1]));
    verts.insert(f0[1], m.vertex);
    let mut edges: BTreeSet<(&str, &str)> = BTreeSet::new();
    let ek = |a: &'static str, b: &'static str| if a < b { (a, b) } else { (b, a) };
    edges.insert(ek(f0[0], f0[1]));
    let mut closed: BTreeMap<&'static str, FaceKey> = BTreeMap::new();
    let mut guard = 0;
    while closed.len() < faces.len() - 1 {
        guard += 1;
        assert!(guard < 1000, "builder stuck: closed {:?}", closed.keys());
        // A face with one edge missing and a contiguous run is closed.
        let mut progressed = false;
        for (name, cyc) in faces.iter().map(|(n, c)| (*n, c)) {
            if closed.contains_key(name) || !cyc.iter().all(|c| verts.contains_key(c)) {
                continue;
            }
            let k = cyc.len();
            let missing: Vec<usize> = (0..k)
                .filter(|&i| !edges.contains(&ek(cyc[i], cyc[(i + 1) % k])))
                .collect();
            if missing.len() != 1 {
                continue;
            }
            let r = (missing[0] + 1) % k;
            let rot: Vec<&'static str> = (0..k).map(|i| cyc[(r + i) % k]).collect();
            let Some(he1) = body.find_half_edge(big, verts[rot[0]], verts[rot[1]]) else {
                continue;
            };
            let mut he = he1;
            let mut ok = true;
            for corner in &rot[..k - 1] {
                if start(&body, he) != verts[corner] {
                    ok = false;
                    break;
                }
                he = nxt(&body, he);
            }
            if !ok || start(&body, he) != verts[rot[k - 1]] {
                continue;
            }
            let face = body
                .lifting_rechart_refusals_for_tests(|body| {
                    body.mef(
                        MefSite::Chords { he1, he2: he },
                        spec(rot[0], rot[k - 1]),
                        FaceSurface::Inherit,
                        t,
                    )
                })
                .unwrap();
            made.push((face.edge, rot[0], rot[k - 1]));
            edges.insert(ek(rot[0], rot[k - 1]));
            closed.insert(name, face.face);
            progressed = true;
            break;
        }
        if progressed {
            continue;
        }
        // Else a strut along some face: its last edge present, its next
        // corner new.
        'outer: for (name, cyc) in faces.iter().map(|(n, c)| (*n, c)) {
            if closed.contains_key(name) {
                continue;
            }
            let k = cyc.len();
            for i in 0..k {
                let (a, b, c) = (cyc[(i + k - 1) % k], cyc[i], cyc[(i + 1) % k]);
                if verts.contains_key(c) || !edges.contains(&ek(a, b)) {
                    continue;
                }
                let Some(inb) = body.find_half_edge(big, verts[a], verts[b]) else {
                    continue;
                };
                let h = nxt(&body, inb);
                let s = body
                    .mev(MevSite::Fan { he1: h, he2: h }, pt(pos[c]), spec(b, c), t)
                    .unwrap();
                made.push((s.edge, b, c));
                verts.insert(c, s.vertex);
                edges.insert(ek(b, c));
                progressed = true;
                break 'outer;
            }
        }
        assert!(progressed, "no move: closed {:?}", closed.keys());
    }
    let last = faces
        .iter()
        .find(|(n, _)| !closed.contains_key(n))
        .unwrap()
        .0;
    closed.insert(last, big);
    (body, ())
}

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: P, k: f64) -> P {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(a: P) -> P {
    mul(a, 1.0 / dot(a, a).sqrt())
}
/// A convex solid as its faces, each a cycle of points about its outward normal.
type Hull = Vec<Vec<P>>;
fn planes(h: &Hull) -> Vec<(P, f64)> {
    h.iter()
        .map(|f| {
            let mut n = [0.0; 3];
            for k in 1..f.len() - 1 {
                n = add(n, cross(sub(f[k], f[0]), sub(f[k + 1], f[0])));
            }
            let n = unit(n);
            (n, dot(n, f[0]))
        })
        .collect()
}
/// The part of `h` under the plane `n.x <= c`.
fn clip(h: &Hull, n: P, c: f64) -> Hull {
    let mut out = vec![];
    let mut cap: Vec<P> = vec![];
    let mut any = false;
    for f in h {
        let mut g = vec![];
        for i in 0..f.len() {
            let (q, r) = (f[i], f[(i + 1) % f.len()]);
            let (a, b) = (c - dot(n, q), c - dot(n, r));
            if a >= 0.0 {
                g.push(q);
            } else {
                any = true;
            }
            if (a > 0.0 && b < 0.0) || (a < 0.0 && b > 0.0) {
                let p = add(q, mul(sub(r, q), a / (a - b)));
                g.push(p);
                cap.push(p);
            }
            if a == 0.0 {
                cap.push(q);
            }
        }
        if g.len() >= 3 {
            out.push(g);
        }
    }
    if !any {
        return h.clone();
    }
    if out.is_empty() || cap.len() < 3 {
        return out;
    }
    let m = mul(
        cap.iter().fold([0.0; 3], |a, &b| add(a, b)),
        1.0 / cap.len() as f64,
    );
    let u = unit(cross(
        n,
        if n[0].abs() < 0.7 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        },
    ));
    let v = cross(n, u);
    cap.sort_by(|a, b| {
        let t = |p: &P| {
            let d = sub(*p, m);
            dot(d, v).atan2(dot(d, u))
        };
        t(a).total_cmp(&t(b))
    });
    out.push(cap);
    out
}
fn vol(h: &Hull) -> f64 {
    if h.is_empty() {
        return 0.0;
    }
    let o = h[0][0];
    h.iter()
        .map(|f| {
            (1..f.len() - 1)
                .map(|k| dot(sub(f[0], o), cross(sub(f[k], o), sub(f[k + 1], o))))
                .sum::<f64>()
                / 6.0
        })
        .sum()
}
fn meet(a: &Hull, b: &Hull) -> f64 {
    let mut h = a.clone();
    for (n, c) in planes(b) {
        h = clip(&h, n, c);
        if h.is_empty() {
            return 0.0;
        }
    }
    vol(&h)
}
/// A solid between two polygons corner for corner (a prism's or a frustum's),
/// or, with one point for the first, a cone.
fn between(lo: &[P], hi: &[P]) -> Hull {
    let n = hi.len();
    let mut f: Hull = vec![hi.to_vec()];
    if lo.len() > 1 {
        f.push(lo.iter().rev().copied().collect());
    }
    for i in 0..n {
        let j = (i + 1) % n;
        if lo.len() > 1 {
            f.push(vec![lo[i], lo[j], hi[j], hi[i]]);
        } else {
            f.push(vec![lo[0], hi[j], hi[i]]);
        }
    }
    // Outward: the side faces of a cone run apex, i, j where the prism's run lo i, lo j, hi j.
    if vol(&f) < 0.0 {
        for g in &mut f {
            g.reverse();
        }
    }
    f
}
static NAMES: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
fn names() -> &'static [&'static str] {
    NAMES.get_or_init(|| (0..64).map(|i| &*format!("v{i:02}").leak()).collect())
}
/// The body of a solid between two polygons, as [`between`].
fn body(lo: &[P], hi: &[P], tol: Tol) -> Body<f64> {
    let h = between(lo, hi);
    let n = names();
    let pts: Vec<P> = lo.iter().chain(hi).copied().collect();
    let name = |p: &P| n[pts.iter().position(|q| q == p).unwrap()];
    let faces: Vec<(&'static str, Vec<&'static str>)> = h
        .iter()
        .enumerate()
        .map(|(i, f)| (n[i + 30], f.iter().map(name).collect()))
        .collect();
    let corners: Vec<(&'static str, P)> = pts.iter().enumerate().map(|(i, &p)| (n[i], p)).collect();
    let pos: BTreeMap<&str, P> = corners.iter().copied().collect();
    let pt = |p: P| Point3::new(p[0], p[1], p[2]);
    let spec = |a: &str, b: &str| ts::line(pt(pos[a]), pt(pos[b]));
    let (mut b, _) = topology(&corners, &faces, &spec);
    ts::plane_every_face(&mut b, tol);
    ts::describe_as_intersections(&mut b, tol);
    b
}
/// A solid: its two polygons, and its convex pieces with signs.
struct S {
    lo: Vec<P>,
    hi: Vec<P>,
    pieces: Vec<(f64, Hull)>,
}
struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn f(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn s(&mut self) -> f64 {
        if self.u() < 0.5 { 1.0 } else { -1.0 }
    }
    fn n(&mut self, k: usize) -> usize {
        ((self.u() * k as f64) as usize).min(k - 1)
    }
}
fn at(t: f64, r: f64) -> [f64; 2] {
    [r * t.cos(), r * t.sin()]
}
fn area(p: &[[f64; 2]]) -> f64 {
    (0..p.len())
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            a[0] * b[1] - a[1] * b[0]
        })
        .sum::<f64>()
        / 2.0
}
fn convex(p: &[[f64; 2]]) -> bool {
    let n = p.len();
    (0..n).all(|i| {
        let (a, b, c) = (p[i], p[(i + 1) % n], p[(i + 2) % n]);
        (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]) > 1e-9
    })
}
/// (section, its convex pieces with signs), counterclockwise.
type Sec = (Vec<[f64; 2]>, Vec<(f64, Vec<[f64; 2]>)>);
fn ccw(mut p: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    if area(&p) < 0.0 {
        p.reverse();
    }
    p
}
/// The tool's section about its ridge at the origin.
fn section(kind: usize, z: f64, r: &mut R) -> Option<Sec> {
    let (s, w) = (r.f(-3.1, 3.1), r.f(0.25, 2.8));
    let (a, b) = (at(s, r.f(0.1, 0.25)), at(s + w, r.f(0.1, 0.25)));
    let o = [0.0, 0.0];
    let one = |p: Vec<[f64; 2]>| {
        let p = ccw(p);
        convex(&p).then(|| (p.clone(), vec![(1.0, p)]))
    };
    match kind {
        0 => one(vec![o, a, b]),
        // The ridge is a reflex edge: a triangle less the one that ends at it.
        1 => {
            let c = at(s + w / 2.0 + std::f64::consts::PI, r.f(0.1, 0.3));
            let big = ccw(vec![a, b, c]);
            let bite = ccw(vec![a, b, o]);
            if !convex(&big) || !convex(&bite) {
                return None;
            }
            Some((ccw(vec![o, a, c, b]), vec![(1.0, big), (-1.0, bite)]))
        }
        // Two ridges side by side, near.
        2 | 3 => {
            let d = if kind == 2 {
                r.f(20.0, 600.0) * z
            } else {
                10f64.powf(r.f(-4.0, -1.7))
            };
            let t = s + w / 2.0 + std::f64::consts::FRAC_PI_2 + r.f(-0.7, 0.7);
            let q = at(t, d);
            one(vec![o, a, b, q]).or_else(|| one(vec![o, b, a, q]))
        }
        // The same with a crease between them.
        _ => {
            let d = 10f64.powf(r.f(-4.0, -1.5));
            let m = s + w / 2.0;
            let t = m + std::f64::consts::FRAC_PI_2 + r.f(-0.5, 0.5);
            let q = at(t, d);
            let (a, b) = if (at(t, 1.0)[0] * (b[0] - a[0]) + at(t, 1.0)[1] * (b[1] - a[1])) > 0.0 {
                (a, b)
            } else {
                (b, a)
            };
            let e = r.f(0.1, 1.5) * d;
            let c = [q[0] * 0.5 + m.cos() * e, q[1] * 0.5 + m.sin() * e];
            let big = ccw(vec![o, a, b, q]);
            let bite = ccw(vec![o, c, q]);
            if !convex(&big) || !convex(&bite) {
                return None;
            }
            Some((ccw(vec![o, a, b, q, c]), vec![(1.0, big), (-1.0, bite)]))
        }
    }
}
/// The plate's outline about the origin, near which it has a corner or a rim.
fn outline(kind: usize, z: f64, r: &mut R) -> Option<Sec> {
    let sq = ccw(vec![[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]]);
    let turn = r.f(-3.1, 3.1);
    let rot = |p: [f64; 2]| {
        let (c, s) = (turn.cos(), turn.sin());
        [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
    };
    let shift = [r.f(-150.0, 150.0) * z, r.f(-60.0, 60.0) * z];
    match kind {
        // A wedge's corner.
        0 => {
            let w = r.f(0.2, 2.9);
            let sh = at(r.f(-3.1, 3.1), r.f(0.0, 200.0) * z);
            let p: Vec<_> = vec![[0.0, 0.0], at(0.0, 0.6), at(w, 0.6)]
                .into_iter()
                .map(|q| rot([q[0] + sh[0], q[1] + sh[1]]))
                .collect();
            convex(&p).then(|| (p.clone(), vec![(1.0, p)]))
        }
        // A notch from the right side, its walls at any lean, `w` wide at the ridge.
        1 | 2 => {
            let w = r.f(8.0, 200.0) * z;
            let x = if r.u() < 0.5 {
                0.5
            } else {
                r.f(3.0, 200.0) * z
            };
            let (l0, l1) = (r.f(-0.8, 0.8), r.f(-0.8, 0.8));
            let xi = -r.f(0.1, 0.35);
            let y = |l: f64, x: f64| l * x;
            let (b0, t0, b1, t1) = (
                y(l0, xi),
                w + y(if kind == 1 { l0 } else { l1 }, xi),
                y(l0, x),
                w + y(if kind == 1 { l0 } else { l1 }, x),
            );
            if t0 - b0 < 4.0 * z
                || t1 - b1 < 4.0 * z
                || t1 > 0.45
                || b1 < -0.45
                || t0 > 0.45
                || b0 < -0.45
            {
                return None;
            }
            let big = vec![[-0.5, -0.5], [x, -0.5], [x, 0.5], [-0.5, 0.5]];
            let p = vec![
                [-0.5, -0.5],
                [x, -0.5],
                [x, b1],
                [xi, b0],
                [xi, t0],
                [x, t1],
                [x, 0.5],
                [-0.5, 0.5],
            ];
            let bite = vec![[xi, b0], [x, b1], [x, t1], [xi, t0]];
            Some((
                p.into_iter().map(rot).collect(),
                vec![
                    (1.0, big.into_iter().map(rot).collect()),
                    (-1.0, bite.into_iter().map(rot).collect()),
                ],
            ))
        }
        // A notch with its tip near the ridge: a reflex corner.
        3 => {
            let (a, b) = (r.f(-0.7, 0.6), 0.0);
            let b = a + r.f(0.05, 0.9);
            let x = r.f(0.2, 0.45);
            let (p0, p1) = ([x, x * a + shift[1]], [x, x * b + shift[1]]);
            if p1[1] > 0.45 || p0[1] < -0.45 {
                return None;
            }
            let big = vec![[-0.5, -0.5], [x, -0.5], [x, 0.5], [-0.5, 0.5]];
            let p = vec![
                [-0.5, -0.5],
                [x, -0.5],
                p0,
                shift,
                p1,
                [x, 0.5],
                [-0.5, 0.5],
            ];
            Some((
                p.into_iter().map(rot).collect(),
                vec![
                    (1.0, big.into_iter().map(rot).collect()),
                    (-1.0, vec![shift, p0, p1].into_iter().map(rot).collect()),
                ],
            ))
        }
        // A notch with a short blunt end near the ridge: two reflex corners.
        4 => {
            let (a, b) = (r.f(-0.7, 0.3), r.f(0.31, 0.9));
            let s = r.f(6.0, 200.0) * z;
            let x = r.f(0.2, 0.45);
            let q0 = shift;
            let q1 = [shift[0] + r.f(-0.5, 0.5) * s, shift[1] + s];
            let (p0, p1) = ([x, x * a + q0[1]], [x, x * b + q1[1]]);
            if p1[1] > 0.45 || p0[1] < -0.45 {
                return None;
            }
            let bite = vec![q0, p0, p1, q1];
            if !convex(&bite) {
                let _ = 0;
            }
            let big = vec![[-0.5, -0.5], [x, -0.5], [x, 0.5], [-0.5, 0.5]];
            let p = vec![
                [-0.5, -0.5],
                [x, -0.5],
                p0,
                q0,
                q1,
                p1,
                [x, 0.5],
                [-0.5, 0.5],
            ];
            Some((
                p.into_iter().map(rot).collect(),
                vec![
                    (1.0, big.into_iter().map(rot).collect()),
                    (-1.0, bite.into_iter().map(rot).collect()),
                ],
            ))
        }
        // Two notches from one side.
        5 => {
            let w = r.f(8.0, 160.0) * z;
            let g = r.f(8.0, 160.0) * z;
            let x = if r.u() < 0.5 {
                0.4
            } else {
                r.f(3.0, 200.0) * z
            };
            let l = r.f(-0.7, 0.7);
            let xi = -0.3;
            let y = |c: f64, x: f64| c + l * x;
            let big = vec![[-0.5, -0.5], [x, -0.5], [x, 0.5], [-0.5, 0.5]];
            let cs = [0.0, w, w + g, 2.0 * w + g];
            let p = vec![
                [-0.5, -0.5],
                [x, -0.5],
                [x, y(cs[0], x)],
                [xi, y(cs[0], xi)],
                [xi, y(cs[1], xi)],
                [x, y(cs[1], x)],
                [x, y(cs[2], x)],
                [xi, y(cs[2], xi)],
                [xi, y(cs[3], xi)],
                [x, y(cs[3], x)],
                [x, 0.5],
                [-0.5, 0.5],
            ];
            let bite =
                |a: f64, b: f64| vec![[xi, y(a, xi)], [x, y(a, x)], [x, y(b, x)], [xi, y(b, xi)]];
            Some((
                p.into_iter().map(rot).collect(),
                vec![
                    (1.0, big.into_iter().map(rot).collect()),
                    (-1.0, bite(cs[0], cs[1]).into_iter().map(rot).collect()),
                    (-1.0, bite(cs[2], cs[3]).into_iter().map(rot).collect()),
                ],
            ))
        }
        // A plain straight rim, crossed near.
        _ => {
            let x = r.f(-100.0, 100.0) * z;
            let p: Vec<_> = vec![[-0.5, -0.5], [x, -0.5], [x, 0.5], [-0.5, 0.5]]
                .into_iter()
                .map(rot)
                .collect();
            Some((p.clone(), vec![(1.0, p)]))
        }
    }
}
fn pose(fam: usize, i: usize, seed: u64) -> Option<(String, S, S)> {
    let tol = Tol::witness();
    let z = Band::linear(tol).unwrap().zero();
    let mut r = R(seed.wrapping_mul(1_000_003)
        ^ ((fam as u64) << 40)
        ^ (i as u64).wrapping_mul(0xD1342543DE82EF95));
    let (tool, plate) = (fam % 10, fam / 10);
    // tool 0..4 prisms over the section kinds; 5..9 the same as pyramids.
    let cone = tool >= 5;
    let sec = section(tool % 5, z, &mut r)?;
    let out = outline(plate, z, &mut r)?;
    let (root, high) = (r.f(25.0, 450.0), r.f(0.1, 0.97) * r.s());
    // Heading: across the plate's rims mostly.
    let th = if r.u() < 0.7 {
        let t = r.s() * std::f64::consts::FRAC_PI_2 + r.f(-1.2, 1.2);
        t + 0.0
    } else {
        r.f(-3.1, 3.1)
    };
    // The outline is turned; head relative to it.
    let base = out.0[0];
    let _ = base;
    let edge = sub2(out.0[1], out.0[0]);
    let frame = edge[1].atan2(edge[0]);
    let th = if plate == 0 { th } else { th + frame };
    let th = if std::env::var("BIS").is_ok() || r.u() < 0.4 {
        let n = out.0.len();
        let (mut best, mut ang) = (f64::MAX, th);
        for k in 0..n {
            let (a, b, c) = (out.0[(k + n - 1) % n], out.0[k], out.0[(k + 1) % n]);
            let (u, w) = (sub2(c, b), sub2(a, b));
            let (t0, t1) = (u[1].atan2(u[0]), w[1].atan2(w[0]));
            let mut open = t1 - t0;
            if open < 0.0 {
                open += 2.0 * std::f64::consts::PI;
            }
            let d = b[0].hypot(b[1]) * 0.7;
            if d < best {
                best = d;
                ang = t0 + open / 2.0;
            }
            let l = u[0].hypot(u[1]);
            let (e, m) = ([u[0] / l, u[1] / l], [-u[1] / l, u[0] / l]);
            let s = -(b[0] * e[0] + b[1] * e[1]);
            if s > 0.0 && s < l {
                let h = (b[0] * m[0] + b[1] * m[1]).abs();
                if h < best {
                    best = h;
                    ang = m[1].atan2(m[0]);
                }
            }
        }
        ang + r.f(-1.0, 1.0) * 8e-3
            + if r.u() < 0.5 {
                0.0
            } else {
                std::f64::consts::PI
            }
    } else {
        th
    };
    let pass = r.f(-0.1, 1.5) * root;
    let off = if plate == 0 || plate >= 3 {
        r.f(-80.0, 80.0)
    } else if r.u() < 0.5 {
        0.0
    } else {
        r.f(-30.0, 30.0)
    };
    let rise = high / root;
    let ahead = [th.cos(), th.sin(), 0.0];
    let left = [-th.sin(), th.cos(), 0.0];
    let e = unit([ahead[0], ahead[1], -rise]);
    let aside = cross(e, left);
    let start = add(
        add(mul(ahead, -pass * z), mul(left, -off * z)),
        [0.0, 0.0, 0.5 + high * z],
    );
    let len = 0.31;
    let far = r.u() < 0.5 && !cone;
    let apex_far = cone && r.u() < 0.35;
    let on = |q: [f64; 2], t: f64, k: f64| {
        add(
            add(start, mul(e, t)),
            add(mul(left, q[0] * k), mul(aside, q[1] * k)),
        )
    };
    let mk = |p: &[[f64; 2]]| -> (Vec<P>, Vec<P>) {
        if cone {
            if apex_far {
                (
                    vec![on([0.0, 0.0], len, 1.0)],
                    p.iter().map(|&q| on(q, 0.0, 1.0)).collect(),
                )
            } else {
                (vec![start], p.iter().map(|&q| on(q, len, 1.0)).collect())
            }
        } else {
            (
                p.iter().map(|&q| on(q, 0.0, 1.0)).collect(),
                p.iter().map(|&q| on(q, len, 1.0)).collect(),
            )
        }
    };
    // A rigid motion over the whole, on some poses.
    let mv: Box<dyn Fn(P) -> P> = if r.u() < 0.5 {
        Box::new(|p| p)
    } else {
        let ax = unit([r.f(-1.0, 1.0), r.f(-1.0, 1.0), r.f(0.1, 1.0)]);
        let t = r.f(-3.0, 3.0);
        let d = [r.f(-0.5, 0.5), r.f(-0.5, 0.5), r.f(-0.5, 0.5)];
        Box::new(move |p| {
            let (c, s) = (t.cos(), t.sin());
            add(
                d,
                add(
                    add(mul(p, c), mul(cross(ax, p), s)),
                    mul(ax, dot(ax, p) * (1.0 - c)),
                ),
            )
        })
    };
    // Turned over: the ridge under the plate's bottom.
    let lift = |p: &[[f64; 2]], h: f64| p.iter().map(|q| [q[0], q[1], h]).collect::<Vec<P>>();
    let m = |v: Vec<P>| v.into_iter().map(|p| mv(p)).collect::<Vec<P>>();
    let _ = far;
    let (lo, hi) = mk(&sec.0);
    let t = S {
        lo: m(lo),
        hi: m(hi),
        pieces: sec
            .1
            .iter()
            .map(|(s, p)| {
                let (l, h) = mk(p);
                (*s, between(&m(l), &m(h)))
            })
            .collect(),
    };
    let pl = S {
        lo: m(lift(&out.0, -0.5)),
        hi: m(lift(&out.0, 0.5)),
        pieces: out
            .1
            .iter()
            .map(|(s, p)| (*s, between(&m(lift(p, -0.5)), &m(lift(p, 0.5)))))
            .collect(),
    };
    Some((format!("f{fam:02}p{i:05}"), t, pl))
}
/// The plane problem extruded: a tool's corner in band of a side of the plate's
/// outline, beside a corner of it.
fn pose2(fam: usize, i: usize, seed: u64) -> Option<(String, S, S)> {
    let tol = Tol::witness();
    let z = Band::linear(tol).unwrap().zero();
    let mut r = R(seed.wrapping_mul(1_000_003)
        ^ ((fam as u64) << 40)
        ^ (i as u64).wrapping_mul(0xD1342543DE82EF95));
    let (tool, plate) = (fam % 10, (fam - 100) / 10);
    let out = if plate == 7 {
        // a thin wall
        let w = r.f(4.0, 150.0) * z;
        let p = ccw(vec![[-0.5, 0.0], [0.5, 0.0], [0.5, w], [-0.5, w]]);
        (p.clone(), vec![(1.0, p)])
    } else {
        outline(plate, z, &mut r)?
    };
    let n = out.0.len();
    // Corners near the origin: one of them.
    let near: Vec<usize> = (0..n)
        .filter(|&k| plate == 7 || out.0[k][0].hypot(out.0[k][1]) < 1e-3)
        .collect();
    let k = if near.is_empty() {
        r.n(n)
    } else {
        near[r.n(near.len())]
    };
    let v = out.0[k];
    let q = if r.u() < 0.5 {
        out.0[(k + 1) % n]
    } else {
        out.0[(k + n - 1) % n]
    };
    let d = sub2(q, v);
    let l = d[0].hypot(d[1]);
    let d = [d[0] / l, d[1] / l];
    let nn = [-d[1], d[0]];
    let u = r.f(0.05, 0.97) * r.s();
    let sine = 10f64.powf(r.f(-3.3, -0.7));
    let run = (u / sine).abs() * z;
    let t = run * r.f(-0.3, 1.4) * if r.u() < 0.7 { 1.0 } else { -1.0 };
    let c = [
        v[0] + d[0] * t + nn[0] * u * z,
        v[1] + d[1] * t + nn[1] * u * z,
    ];
    // Its edge heads back over the corner or away, crossing the side or leaving it.
    let g = r.s();
    let h = r.s();
    let m = (1.0 - sine * sine).sqrt();
    let e = [
        g * d[0] * m + h * nn[0] * sine,
        g * d[1] * m + h * nn[1] * sine,
    ];
    let th = e[1].atan2(e[0]);
    let w = r.s() * r.f(0.25, 2.8);
    let (a, b) = (at(th, r.f(0.15, 0.3)), at(th + w, r.f(0.1, 0.25)));
    let o = [0.0, 0.0];
    let mut tip = None;
    let (sec, pieces) = match tool {
        0 => {
            let p = ccw(vec![o, a, b]);
            if !convex(&p) {
                return None;
            }
            (p.clone(), vec![(1.0, p)])
        }
        1 => {
            let f = at(th + w / 2.0 + std::f64::consts::PI, r.f(0.1, 0.3));
            let big = ccw(vec![a, b, f]);
            let bite = ccw(vec![a, b, o]);
            if !convex(&big) || !convex(&bite) {
                return None;
            }
            (ccw(vec![o, a, f, b]), vec![(1.0, big), (-1.0, bite)])
        }
        // A blunt tip flush in band, its short side over the plate's corner.
        3 => {
            let len = r.f(6.0, 200.0);
            let m0 = [
                v[0] - d[0] * len * z * r.f(0.05, 0.95),
                v[1] - d[1] * len * z * r.f(0.05, 0.95),
            ];
            let (u0, u1) = (r.f(-0.95, 0.95) * z, r.f(-0.95, 0.95) * z);
            let f = [
                d[0] * len * z + nn[0] * (u1 - u0),
                d[1] * len * z + nn[1] * (u1 - u0),
            ];
            tip = Some([m0[0] + nn[0] * u0, m0[1] + nn[1] * u0]);
            let side = r.s();
            let h = d[1].atan2(d[0]);
            let (x, y) = (
                at(h + side * r.f(1.6, 2.8), r.f(0.1, 0.3)),
                at(h + side * r.f(0.2, 1.5), r.f(0.1, 0.3)),
            );
            let p = ccw(vec![o, f, [f[0] + y[0], f[1] + y[1]], x]);
            if !convex(&p) {
                return None;
            }
            (p.clone(), vec![(1.0, p)])
        }
        // A blunt corner, its short side in the band's reach.
        _ => {
            let f = at(th + w * r.f(0.3, 0.9), r.f(5.0, 200.0) * z);
            let p = ccw(vec![o, a, b, f]);
            if !convex(&p) {
                return None;
            }
            (p.clone(), vec![(1.0, p)])
        }
    };
    let c = tip.unwrap_or(c);
    let lean = if r.u() < 0.5 {
        [0.0, 0.0]
    } else {
        [r.f(-0.4, 0.4), r.f(-0.4, 0.4)]
    };
    let (z0, z1) = if r.u() < 0.3 {
        (-0.7, 0.7)
    } else {
        (-0.3, 0.3)
    };
    let mv: Box<dyn Fn(P) -> P> = if r.u() < 0.5 {
        Box::new(|p| p)
    } else {
        let ax = unit([r.f(-1.0, 1.0), r.f(-1.0, 1.0), r.f(0.1, 1.0)]);
        let t = r.f(-3.0, 3.0);
        let d = [r.f(-0.5, 0.5), r.f(-0.5, 0.5), r.f(-0.5, 0.5)];
        Box::new(move |p| {
            let (c, s) = (t.cos(), t.sin());
            add(
                d,
                add(
                    add(mul(p, c), mul(cross(ax, p), s)),
                    mul(ax, dot(ax, p) * (1.0 - c)),
                ),
            )
        })
    };
    // The tool's corner is in band at the height `z0` alone where it leans.
    let lev = |p: &[[f64; 2]], h: f64| {
        p.iter()
            .map(|q| {
                mv([
                    q[0] + c[0] + lean[0] * (h - z0),
                    q[1] + c[1] + lean[1] * (h - z0),
                    h,
                ])
            })
            .collect::<Vec<P>>()
    };
    let pl = |p: &[[f64; 2]], h: f64| p.iter().map(|q| mv([q[0], q[1], h])).collect::<Vec<P>>();
    Some((
        format!("f{fam:02}p{i:05}"),
        S {
            lo: lev(&sec, z0),
            hi: lev(&sec, z1),
            pieces: pieces
                .iter()
                .map(|(s, p)| (*s, between(&lev(p, z0), &lev(p, z1))))
                .collect(),
        },
        S {
            lo: pl(&out.0, -0.5),
            hi: pl(&out.0, 0.5),
            pieces: out
                .1
                .iter()
                .map(|(s, p)| (*s, between(&pl(p, -0.5), &pl(p, 0.5))))
                .collect(),
        },
    ))
}
fn sub2(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}
fn main() {
    let var = |n: &str, o: usize| std::env::var(n).map_or(o, |s| s.parse().unwrap());
    let (n, seed, threads) = (var("N", 200), var("SEED", 1) as u64, var("THREADS", 3));
    let fams: Vec<usize> = std::env::var("FAMS").map_or(
        (0..70).chain((100..180).filter(|f| f % 10 < 3)).collect(),
        |s| s.split(',').map(|x| x.parse().unwrap()).collect(),
    );
    let only: Option<Vec<String>> = std::env::var("ONLY")
        .ok()
        .map(|s| s.split(',').map(String::from).collect());
    if std::env::var("LOUD").is_err() {
        std::panic::set_hook(Box::new(|_| {}));
    }
    let jobs: Vec<(usize, usize)> = fams
        .iter()
        .flat_map(|&f| (0..n).map(move |i| (f, i)))
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..threads {
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn_scoped(s, || {
                    loop {
                        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(&(f, i)) = jobs.get(k) else { break };
                        let id = format!("f{f:02}p{i:05}");
                        if only.as_ref().is_some_and(|o| !o.contains(&id)) {
                            continue;
                        }
                        if std::panic::catch_unwind(|| one(f, i, seed)).is_err() {
                            println!("{id} all: PANIC");
                        }
                    }
                })
                .unwrap();
        }
    });
}
fn one(f: usize, i: usize, seed: u64) {
    let tol = Tol::witness();
    let z = Band::linear(tol).unwrap().zero();
    let Some((id, t, p)) = (if f >= 100 {
        pose2(f, i, seed)
    } else {
        pose(f, i, seed)
    }) else {
        return;
    };
    let fin = |s: &S| {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            topo::finish(topo::Built::of(body(&s.lo, &s.hi, tol)), tol).ok()
        }))
        .ok()
        .flatten()
    };
    let (Some(x), Some(y)) = (fin(&t), fin(&p)) else {
        println!("{id} all: badbody");
        return;
    };
    let v = |s: &S| s.pieces.iter().map(|(g, h)| g * vol(h)).sum::<f64>();
    let (vx, vy) = (v(&t), v(&p));
    let mut c = 0.0;
    for (g, h) in &t.pieces {
        for (k, q) in &p.pieces {
            c += g * k * meet(h, q);
        }
    }
    if std::env::var("DUMP").is_ok() {
        println!(
            "DUMP {id} {z:e} {vx} {vy} {c} T {:?} {:?} P {:?} {:?}",
            t.lo, t.hi, p.lo, p.hi
        );
        return;
    }
    let flip = (i / 2) % 2 == 1;
    let (x, y, vx, vy) = if flip { (y, x, vy, vx) } else { (x, y, vx, vy) };
    let mut got = [f64::NAN; 4];
    for (k, (op, owed)) in [
        ("A+B", vx + vy - c),
        ("A-B", vx - c),
        ("B-A", vy - c),
        ("A.B", c),
    ]
    .into_iter()
    .enumerate()
    {
        let g = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match k {
            0 => topo::union(&x, &y, tol),
            1 => topo::subtract(&x, &y, tol),
            2 => topo::subtract(&y, &x, tol),
            _ => topo::intersect(&x, &y, tol),
        }));
        let said = match g {
            Err(_) => "PANIC".into(),
            Ok(Err(e)) => format!(
                "refused {}",
                format!("{e:?}").chars().take(230).collect::<String>()
            ),
            Ok(Ok(b)) => {
                let v = b.body().map_or(Ok(0.0), |g| {
                    topo::mass_properties(&g.body, tol, ts::resolution(1e-5))
                        .map_err(|e| format!("{e:?}"))
                        .and_then(|m| m.met().map(|m| m.volume).map_err(|_| "unmet".into()))
                });
                match v {
                    Err(e) => format!("UNMEASURED {e}"),
                    Ok(v) => {
                        got[k] = v;
                        let d = (v - owed).abs();
                        if d < 4.0 * z + 1e-12 {
                            format!("right {:.2}", d / z)
                        } else {
                            format!("WRONG {v:.12} owed {owed:.12} off {:.1} zeros", d / z)
                        }
                    }
                }
            }
        };
        println!("{id} {op}: {said}");
        if k == 0
            && said.contains("Escalated")
            && [
                "VertexOnFace",
                "Containment",
                "Crossing(OnEdge)",
                "SectorSide",
            ]
            .iter()
            .any(|w| said.contains(w))
        {
            break;
        }
    }
    if got[0].is_finite() && got[3].is_finite() {
        let d = (got[0] + got[3] - vx - vy).abs();
        if d > 4.0 * z {
            println!("{id} SUM: off {:.1} zeros", d / z);
        }
    }
}
