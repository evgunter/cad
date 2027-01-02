//! Probe helpers: drawn plane-faced solids as unions of interior-disjoint
//! convex prisms, their exact overlap volumes by clipping, and the six ops.
pub mod cases;
pub mod round;
use geom_core::{Point3, Tol};
use topo::test_support::{self as fx, finished};
use topo::{AtRestBody, Body, BooleanResult};

pub type V = [f64; 3];
pub fn sub(a: V, b: V) -> V { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn add(a: V, b: V) -> V { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn mul(a: V, k: f64) -> V { [a[0]*k, a[1]*k, a[2]*k] }
pub fn dot(a: V, b: V) -> f64 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a: V, b: V) -> V { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn norm(a: V) -> f64 { dot(a, a).sqrt() }

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: u64) -> u64 { self.next() % n }
    pub fn int(&mut self, lo: i64, hi: i64) -> f64 { (lo + self.below((hi-lo+1) as u64) as i64) as f64 }
}

/// A convex prism, in quarters: a convex counterclockwise profile over (u, v), swept along w.
#[derive(Clone, Debug)]
pub struct Piece { pub profile: Vec<(f64, f64)>, pub o: V, pub e: [V; 3] }

impl Piece {
    pub fn at(&self, u: f64, v: f64, w: f64) -> V {
        add(self.o, add(mul(self.e[0], u), add(mul(self.e[1], v), mul(self.e[2], w))))
    }
    pub fn along_x(p: &[(f64, f64)], x: (f64, f64)) -> Self {
        Piece { profile: p.to_vec(), o: [x.0, 0., 0.], e: [[0.,1.,0.],[0.,0.,1.],[x.1-x.0,0.,0.]] }
    }
    pub fn boxed(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Self {
        Self::along_x(&[(y.0,z.0),(y.1,z.0),(y.1,z.1),(y.0,z.1)], x)
    }
    /// Under the linear map of columns `m` about `p`, then shifted by `d`.
    pub fn mapped(&self, m: [V; 3], p: V, d: V) -> Self {
        let l = |v: V| add(mul(m[0], v[0]), add(mul(m[1], v[1]), mul(m[2], v[2])));
        let mut q = Piece { profile: self.profile.clone(), o: add(add(l(sub(self.o, p)), p), d), e: self.e.map(l) };
        if dot(cross(q.e[0], q.e[1]), q.e[2]) < 0. {
            q.e.swap(0, 1);
            q.profile = q.profile.iter().rev().map(|&(u, v)| (v, u)).collect();
        }
        q
    }
    pub fn planes(&self) -> Vec<(V, f64)> {
        let n = self.profile.len();
        let mut out = Vec::new();
        let c = mul((0..n).fold([0.;3], |s, k| { let (u,v)=self.profile[k]; add(s, self.at(u,v,0.5)) }), 1./n as f64);
        let mut push = |a: V, b: V, d: V| {
            let mut m = cross(sub(b, a), sub(d, a));
            m = mul(m, 1./norm(m));
            if dot(m, sub(c, a)) > 0. { m = mul(m, -1.); }
            out.push((m, dot(m, a)));
        };
        for k in 0..n {
            let ((u,v),(s,t)) = (self.profile[k], self.profile[(k+1)%n]);
            push(self.at(u,v,0.), self.at(s,t,0.), self.at(u,v,1.));
        }
        let q = &self.profile;
        for w in [0., 1.] { push(self.at(q[0].0,q[0].1,w), self.at(q[1].0,q[1].1,w), self.at(q[2].0,q[2].1,w)); }
        out
    }
    pub fn body(&self) -> AtRestBody<f64> {
        let mut body = Body::<f64>::new();
        let at = |u, v, w| { let p = self.at(u, v, w); Point3::new(0.25*p[0], 0.25*p[1], 0.25*p[2]) };
        fx::prism_ops(&mut body, &self.profile, (0., 1.), at, fx::FaceGeometry::Certified, tol());
        fx::describe_as_intersections(&mut body, tol());
        finished("a piece", body, tol())
    }
}

pub fn tol() -> Tol { Tol::witness() }

/// The volume of the intersection of half-spaces, by its faces' areas.
pub fn volume(planes: &[(V, f64)]) -> f64 {
    let mut own: Vec<(V, f64)> = Vec::new();
    for &(n, d) in planes {
        if !own.iter().any(|&(m, e)| norm(sub(m, n)) < 1e-9 && (e-d).abs() < 1e-9) { own.push((n, d)); }
    }
    let mut six = 0.;
    for (i, &(n, d)) in own.iter().enumerate() {
        let t = if n[0].abs() < 0.6 { [1.,0.,0.] } else { [0.,1.,0.] };
        let u = { let c = cross(n, t); mul(c, 1./norm(c)) };
        let v = cross(n, u);
        let o = mul(n, d);
        let r = 1e3;
        let mut poly: Vec<V> = [(-r,-r),(r,-r),(r,r),(-r,r)].iter().map(|&(a,b)| add(o, add(mul(u,a), mul(v,b)))).collect();
        for (j, &(m, e)) in own.iter().enumerate() {
            if i == j { continue; }
            let mut next = Vec::new();
            for k in 0..poly.len() {
                let (a, b) = (poly[k], poly[(k+1)%poly.len()]);
                let snap = |s: f64| if s.abs() < 1e-9 { 0. } else { s };
                let (sa, sb) = (snap(dot(m,a)-e), snap(dot(m,b)-e));
                if sa <= 0. { next.push(a); }
                if sa * sb < 0. { next.push(add(a, mul(sub(b,a), sa/(sa-sb)))); }
            }
            poly = next;
            if poly.len() < 3 { poly.clear(); break; }
        }
        let mut area = [0.;3];
        for k in 1..poly.len().max(1)-usize::from(!poly.is_empty()) { area = add(area, cross(sub(poly[k],poly[0]), sub(poly[k+1],poly[0]))); }
        six += dot(area, n) * d;
    }
    six / 6.
}

/// A solid: interior-disjoint pieces, united in order.
#[derive(Clone, Debug)]
pub struct Solid(pub Vec<Piece>);
impl Solid {
    pub fn vol(&self) -> f64 { self.0.iter().map(|p| volume(&p.planes())).sum::<f64>() / 64. }
    pub fn meet(&self, o: &Self) -> f64 {
        self.0.iter().flat_map(|p| o.0.iter().map(move |q| { let mut v = p.planes(); v.extend(q.planes()); volume(&v) })).sum::<f64>() / 64.
    }
    pub fn disjoint(&self) -> bool {
        (0..self.0.len()).all(|i| (0..i).all(|j| { let mut v = self.0[i].planes(); v.extend(self.0[j].planes()); volume(&v).abs() < 1e-7 }))
    }
    pub fn body(&self) -> Option<AtRestBody<f64>> {
        let mut it = self.0.iter();
        let mut a = it.next()?.body();
        for p in it {
            match topo::union(&a, &p.body(), tol()) { Ok(BooleanResult::Body(r)) => a = r.body, _ => return None }
        }
        Some(a)
    }
    pub fn mapped(&self, m: [V;3], p: V, d: V) -> Self { Solid(self.0.iter().map(|q| q.mapped(m, p, d)).collect()) }
}

pub const P: V = [4., 5., 3.];
/// The PR's touching body, its pieces.
pub fn touching(top: f64, foot: f64) -> Solid {
    Solid(vec![
        Piece::boxed((4.,5.), (4.,top), (3.,4.)),
        Piece::along_x(&[(foot,2.),(5.,2.),(5.,3.)], (4.,5.)),
        Piece::along_x(&[(1.,0.),(6.,0.),(6.,4.)], (3.,4.)),
    ])
}

std::thread_local! {
    /// What the probe build of topo said, by op.
    pub static LOG: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}
/// The log lines since the last call, each a line of output.
pub fn logged(what: &str) -> String {
    LOG.with(|l| l.borrow_mut().drain(..).map(|t| format!("\nLOG {what} {t}")).collect())
}
pub const NAMES: [&str; 6] = ["aUb","bUa","aIb","bIa","a-b","b-a"];
/// Each op's word: `ok`, `ok!names`, `WRONG got want`, or the refusal.
pub fn six(a: &AtRestBody<f64>, b: &AtRestBody<f64>, (va, vb, vi): (f64, f64, f64)) -> [String; 6] {
    let want = [va+vb-vi, va+vb-vi, vi, vi, va-vi, vb-vi];
    std::array::from_fn(|k| {
        let (x, y) = if k % 2 == 1 { (b, a) } else { (a, b) };
        #[cfg(feature = "probe")]
        drop(topo::boolean::probe::take());
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match k / 2 {
            0 => topo::union(x, y, tol()), 1 => topo::intersect(x, y, tol()), _ => topo::subtract(x, y, tol()),
        }));
        #[cfg(feature = "probe")]
        LOG.with(|l| l.borrow_mut().extend(topo::boolean::probe::take().into_iter().map(|t| format!("{} {t}", NAMES[k]))));
        let judge = |got: f64, named: bool| {
            if want[k].is_nan() { format!("unheld {got:.9}") } else if (got - want[k]).abs() > round::NEAR.with(std::cell::Cell::get) { format!("WRONG {got:.9} want {:.9}", want[k]) }
            else if named { "ok".into() } else { "ok!names".into() }
        };
        match run {
            Err(_) => "PANIC".into(),
            Ok(Err(why)) => { let t = format!("{:?}", why.kind()); if t == "VertexReadTwice" || t == "Join" || t == "ClassificationInvariant" { let s=format!("{why:?}"); s.chars().filter(|c| !c.is_whitespace()).take(420).collect() } else { t } }
            Ok(Ok(BooleanResult::Empty)) => judge(0., true),
            Ok(Ok(BooleanResult::Body(r))) => {
                if !r.naming.unread_partners.is_empty() { eprintln!("UNREAD {} {:?}", NAMES[k], r.naming.unread_partners); }
                let named = r.holdings.faces().all(|(_, h)| h.faces().is_some());
                judge(round::measured(&r.body), named)
            }
        }
    })
}

/// A drawn convex prism beside `P`: a lattice cone at P, an edge through P,
/// a face over P, or a shifted one, edges along small lattice vectors.
pub fn drawn(r: &mut Rng, m: i64) -> Piece {
    loop {
        let e: [V;3] = std::array::from_fn(|_| [r.int(-m,m), r.int(-m,m), r.int(-m,m)]);
        let det = dot(cross(e[0], e[1]), e[2]);
        if det.abs() < 0.5 || det.abs() > 14. { continue; }
        let e = if det > 0. { e } else { [e[1], e[0], e[2]] };
        let profile = match r.below(3) { 0 => vec![(0.,0.),(1.,0.),(0.,1.)], 1 => vec![(0.,0.),(1.,0.),(1.,1.),(0.,1.)], _ => vec![(0.,0.),(1.,0.),(1.,1.)] };
        let o = match r.below(6) { 0 => mul(e[2], -0.5), 1 => mul(e[0], -0.5), 2 => add(mul(e[0],-0.5), mul(e[2],-0.5)), _ => [0.;3] };
        return Piece { profile, o: add(P, o), e };
    }
}

/// How many rays from `P` the boundaries of `a` and `b` cross along, each a
/// ray strictly inside a face of both, read by sampling the solids; `None`
/// where two faces share a plane, or a crossing stands at an edge.
pub fn crossings_at_p(a: &Solid, b: &Solid) -> Option<usize> {
    let cone = |s: &Solid| -> Vec<Vec<V>> {
        s.0.iter().filter(|p| p.planes().iter().all(|&(m, d)| dot(m, P) < d + 1e-9))
            .map(|p| p.planes().iter().filter(|&&(m, d)| (dot(m, P) - d).abs() < 1e-9).map(|c| c.0).collect()).collect()
    };
    let (ca, cb) = (cone(a), cone(b));
    let inside = |c: &Vec<Vec<V>>, d: V| c.iter().any(|k| k.iter().all(|&m| dot(m, d) < 0.));
    let mut planes: Vec<V> = Vec::new();
    for &m in ca.iter().flatten() { if !planes.iter().any(|&n| norm(cross(m, n)) < 1e-9) { planes.push(m); } }
    if cb.iter().flatten().any(|&m| planes.iter().any(|&n| norm(cross(m, n)) < 1e-9)) { return None; }
    let mut count = 0;
    const N: usize = 7200;
    for &m in &planes {
        let t = if m[0].abs() < 0.6 { [1.,0.,0.] } else { [0.,1.,0.] };
        let u = { let c = cross(m, t); mul(c, 1. / norm(c)) };
        let v = cross(m, u);
        let read: Vec<(bool, bool)> = (0..N).map(|k| {
            let x = (k as f64 + 0.413) * std::f64::consts::TAU / N as f64;
            let d = add(mul(u, x.cos()), mul(v, x.sin()));
            let e = 1e-6;
            (inside(&ca, add(d, mul(m, e))) != inside(&ca, sub(d, mul(m, e))), inside(&cb, d))
        }).collect();
        let on = |k: usize| read[k % N].0;
        for k in 0..N {
            if read[k].1 == read[(k + 1) % N].1 { continue; }
            let near: Vec<bool> = (0..6).map(|j| on(k + N + j - 2)).collect();
            if near.iter().all(|&x| x) { count += 1; } else if near.iter().any(|&x| x) { return None; }
        }
    }
    Some(count)
}

/// Each edge that the reduction classes beside a vertex, in the six orders and
/// operations: its class, where the other solid holds a point just along it,
/// and whether the other solid has several vertices at the point.
pub fn classes(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Vec<String> {
    use topo::BooleanOp::{Intersect, Subtract, Union};
    let mut out = Vec::new();
    let band = geom_core::Band::linear(tol()).unwrap();
    for k in 0..6 {
        let (x, y) = if k % 2 == 1 { (b, a) } else { (a, b) };
        let Ok(Ok(red)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::boolean_reduce([Union, Intersect, Subtract][k / 2], x, y, tol()))) else { out.push(format!("C {} REFUSED", NAMES[k])); continue };
        let point = |body: &Body<f64>, v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        for row in &red.edge_classes {
            let (own, clone, other, theirs) = match row.operand { topo::Operand::A => (x, &red.a, y, &red.b), topo::Operand::B => (y, &red.b, x, &red.a) };
            let p = point(clone, row.vertex);
            // The row's edge is its crate's own; its `Debug` names the key.
            let said = format!("{row:?}");
            let (key, _) = own.edges().find(|(k, _)| said.contains(&format!("edge: {k:?}"))).unwrap();
            let curve = own.edge(key).unwrap().certified().unwrap();
            let (t0, t1) = curve.params();
            let at = |t: f64| curve.carrier().eval(t);
            // The parameter of the point: an end, or the nearest of a sweep.
            let near = (0..=4000).map(|k| t0 + (t1 - t0) * k as f64 / 4000.).min_by(|&x, &y| (at(x) - p).norm().total_cmp(&(at(y) - p).norm())).unwrap();
            let mut near = near; let mut w = (t1 - t0) / 4000.;
            for _ in 0..60 { for t in [near - w, near + w] { if t >= t0 && t <= t1 && (at(t) - p).norm() < (at(near) - p).norm() { near = t; } } w *= 0.6; }
            let speed = (at(near + 1e-6) - at(near)).norm() / 1e-6;
            // The word that two steps agree on: an edge that bends off a face
            // is off it by the square of the step.
            let held = [1e-3, 1e-4].map(|by| {
                let q = at(near + if row.starts { by } else { -by } / speed);
                topo::solid_contain::point_in_solid(other, q, band, tol()).map_or("unread".into(), |h| format!("{h:?}"))
            });
            let several = theirs.vertices().filter(|(_, v)| (*theirs.get_point(v.point).unwrap() - p).norm() < 1e-8).count() > 1;
            out.push(format!("C {:?} {} several={several} {}", row.class, if held[0] == held[1] { held[0].clone() } else { format!("{}/{}", held[0], held[1]) }, NAMES[k]));
        }
    }
    out
}
