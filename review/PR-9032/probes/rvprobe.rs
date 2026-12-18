//! Reviewer probe: sphere loops of circle arcs, read through props and `locate`,
//! one line per case, with a dense oracle of each junction's numbers.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::disallowed_methods)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
#![allow(missing_docs)]

use core::f64::consts::{PI, TAU};

use geom::{Curve3, Surface};
use geom_brep::chart_singularity::{FaceLoop, locate, traversal_corners};
use geom_brep::props::LoopEdge;
use geom_core::{Band, Point3, Vec3};

type V = Vec3<f64>;

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        (a.ln() + (b.ln() - a.ln()) * self.next()).exp()
    }
    fn dir(&mut self) -> V {
        loop {
            let v = V::new(
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
            );
            let n = v.norm();
            if n > 0.1 && n < 1.0 {
                return v / n;
            }
        }
    }
}

fn rot(v: V, k: V, ang: f64) -> V {
    v * ang.cos() + k.cross(v) * ang.sin() + k * (k.dot(v) * (1.0 - ang.cos()))
}

#[derive(Clone, Copy)]
struct Sph {
    c: Point3<f64>,
    r: f64,
}

/// The oracle's own record of an arc, in traversal terms.
#[derive(Clone, Copy)]
struct Arc {
    centre: Point3<f64>,
    a: V,
    u: V,
    rho: f64,
    t0: f64,
    t1: f64,
    fwd: bool,
}
impl Arc {
    fn at(&self, t: f64) -> Point3<f64> {
        self.centre + (self.u * t.cos() + self.a.cross(self.u) * t.sin()) * self.rho
    }
    fn start(&self) -> f64 {
        if self.fwd { self.t0 } else { self.t1 }
    }
    fn end(&self) -> f64 {
        if self.fwd { self.t1 } else { self.t0 }
    }
    fn tan(&self, t: f64) -> V {
        let d = self.a.cross(self.u) * t.cos() - self.u * t.sin();
        if self.fwd { d } else { -d }
    }
    fn dist(&self, q: Point3<f64>) -> f64 {
        let w = q - self.centre;
        let (x, y) = (w.dot(self.u), w.dot(self.a.cross(self.u)));
        let ends = (q - self.at(self.t0)).norm().min((q - self.at(self.t1)).norm());
        if x == 0.0 && y == 0.0 {
            return ends;
        }
        let mut ang = y.atan2(x);
        while ang < self.t0 {
            ang += TAU;
        }
        while ang >= self.t0 + TAU {
            ang -= TAU;
        }
        if ang <= self.t1 {
            (q - self.at(ang)).norm().min(ends)
        } else {
            ends
        }
    }
    fn to_ends(&self, q: Point3<f64>) -> f64 {
        (q - self.at(self.t0)).norm().min((q - self.at(self.t1)).norm())
    }
    fn len(&self) -> f64 {
        self.rho * (self.t1 - self.t0)
    }
}

/// An arc of the sphere's section by the plane normal to `n` through the
/// direction `p`, counter-clockwise about `n` from `p` to `q` (a whole
/// circle where `full`), stored with a random reference and orientation.
fn edge(s: Sph, n: V, p: V, q: V, full: bool, tags: (u32, u32), rng: &mut Lcg) -> (LoopEdge<f64>, Arc) {
    let h = p.dot(n);
    let centre = s.c + n * (s.r * h);
    let rho = s.r * (1.0 - h * h).sqrt();
    let flip = rng.next() < 0.5;
    let a = if flip { -n } else { n };
    let u0 = (p - n * h) / (1.0 - h * h).sqrt();
    let u = rot(u0, n, rng.range(0.0, TAU));
    let u = (u - a * u.dot(a)) / (u - a * u.dot(a)).norm();
    let ang = |x: V| {
        let w = (s.c + x * s.r) - centre;
        w.dot(a.cross(u)).atan2(w.dot(u)).rem_euclid(TAU)
    };
    let (from, to) = if flip { (q, p) } else { (p, q) };
    let t0 = ang(from);
    let mut t1 = if full { t0 + TAU } else { ang(to) };
    while t1 <= t0 {
        t1 += TAU;
    }
    let curve = Curve3::circle(centre, a, geom_core::Size::fixture(rho), u);
    (
        LoopEdge::hand_built(curve, t0, t1, !flip, tags.0, tags.1),
        Arc {
            centre,
            a,
            u,
            rho,
            t0,
            t1,
            fwd: !flip,
        },
    )
}

/// The plane normal through `p` and `q` tilted `psi` from the great
/// circle's, so the arc counter-clockwise about it runs `p` to `q`.
fn normal(p: V, q: V, psi: f64) -> V {
    let g = p.cross(q);
    let g = g / g.norm();
    let m = (p + q) / (p + q).norm();
    g * psi.cos() + m * psi.sin()
}

fn short(dbg: &str) -> String {
    let pred = |s: &str| {
        s.find("predicate: Some(\"")
            .map(|i| {
                let r = &s[i + 17..];
                r[..r.find('"').unwrap()].to_string()
            })
            .unwrap_or_default()
    };
    if dbg.starts_with("Ok(Outside") {
        "Out".into()
    } else if dbg.starts_with("Ok(Interior") {
        "In".into()
    } else if dbg.starts_with("Ok(Encoded(Positive") {
        "E+".into()
    } else if dbg.starts_with("Ok(Encoded(Negative") {
        "E-".into()
    } else if dbg.starts_with("Ok(") {
        dbg.chars().take(28).collect()
    } else if dbg.contains("Cusp(") {
        "U:Cusp".into()
    } else if dbg.contains("Banded(") {
        format!("U:Banded:{}", pred(dbg))
    } else if dbg.contains("Straddle") {
        "U:Straddle".into()
    } else if dbg.contains("Escalated") {
        format!("X:esc:{}", pred(dbg))
    } else if dbg.contains("SphereLoop") {
        let i = dbg.find("what: \"").unwrap();
        let r = &dbg[i + 7..];
        format!("X:sl:{}", &r[..r.find('"').unwrap()])
    } else {
        format!("?{}", dbg.chars().take(60).collect::<String>())
    }
}

fn hand_image(edges: &[LoopEdge<f64>]) -> Vec<LoopEdge<f64>> {
    let back = |e: &LoopEdge<f64>, f: &LoopEdge<f64>| {
        e.start == f.end
            && e.end == f.start
            && e.forward != f.forward
            && e.t0 == f.t0
            && e.t1 == f.t1
            && format!("{:?}", e.carrier) == format!("{:?}", f.carrier)
    };
    geom_brep::chart_image::without_reversals(edges, back)
}

const DENSE: usize = 1500;

/// The oracle: over the loop's junctions, the least census number as the
/// PR defines it (dense, beyond `esc` of the other's ends; NaN-free: a
/// junction whose reach gate is not past `esc` contributes nothing), the
/// least plain Hausdorff-from-shorter number, the least turn lever, and the
/// shortest edge.
fn oracle(arcs: &[Arc], esc: f64) -> (f64, f64, f64, f64) {
    let n = arcs.len();
    let (mut least_gap, mut least_plain, mut least_turn, mut least_len) =
        (f64::INFINITY, f64::INFINITY, f64::INFINITY, f64::INFINITY);
    for a in arcs {
        least_len = least_len.min(a.len());
    }
    if n < 2 {
        return (least_gap, least_plain, least_turn, least_len);
    }
    for i in 0..n {
        let (a, b) = (&arcs[i], &arcs[(i + 1) % n]);
        let dir = |a: &Arc, b: &Arc| {
            let (mut past, mut gap, mut plain) = (0.0_f64, 0.0_f64, 0.0_f64);
            for k in 0..=DENSE {
                let q = a.at(a.t0 + (a.t1 - a.t0) * (k as f64) / (DENSE as f64));
                let e = b.to_ends(q);
                let d = b.dist(q);
                past = past.max(e);
                plain = plain.max(d);
                if e >= esc {
                    gap = gap.max(d);
                }
            }
            (past, gap, plain)
        };
        let (ab, ba) = (dir(a, b), dir(b, a));
        if ab.0.min(ba.0) > esc {
            least_gap = least_gap.min(ab.1.min(ba.1));
        }
        least_plain = least_plain.min(ab.2.min(ba.2));
        let v = a.at(a.end());
        let reach = |x: &Arc| {
            (0..=DENSE)
                .map(|k| (x.at(x.t0 + (x.t1 - x.t0) * (k as f64) / (DENSE as f64)) - v).norm())
                .fold(0.0_f64, f64::max)
        };
        let (arr, dep) = (a.tan(a.end()), b.tan(b.start()));
        least_turn = least_turn.min((arr + dep).norm() * reach(a).min(reach(b)));
    }
    (least_gap, least_plain, least_turn, least_len)
}

fn report(id: &str, s: Sph, lp: Vec<(LoopEdge<f64>, Arc)>, band: Band) {
    let (edges, arcs): (Vec<_>, Vec<_>) = lp.into_iter().unzip();
    let surface = Surface::Sphere {
        frame: geom::Frame::new(s.c, V::new(0.0, 0.0, 1.0), V::new(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(s.r, geom_core::Tol::witness()),
    };
    let props = short(&format!(
        "{:?}",
        geom_brep::props::boundary_material_sign(&surface, &edges, band)
    ));
    let corners = traversal_corners(&edges);
    let image = hand_image(&edges);
    let mut loc = Vec::new();
    for sense in [true, false] {
        let got = locate(
            &surface,
            &[FaceLoop {
                edges: &edges,
                corners: &corners,
            }],
            &[image.as_slice()],
            geom_brep::FaceSense::of_same_sense(sense),
            band,
        );
        loc.push(
            got.iter()
                .map(|l| short(&format!("{:?}", l.lies)))
                .collect::<Vec<_>>()
                .join(","),
        );
    }
    let esc = band.escalate();
    let (gap, plain, turn, len) = oracle(&arcs, esc);
    println!(
        "{id}\tprops={props}\tloc+={}\tloc-={}\tgap={:.4e}\tplain={:.4e}\tturn={:.4e}\tlen={:.4e}",
        loc[0],
        loc[1],
        gap / esc,
        plain / esc,
        turn / esc,
        len / esc
    );
}

fn bands() -> [(Band, &'static str); 3] {
    [
        (Band::new(1e-9, 1e-8).unwrap(), "e9"),
        (Band::new(1e-6, 1e-5).unwrap(), "e6"),
        (Band::new(1e-12, 1e-11).unwrap(), "e12"),
    ]
}

fn spheres(rng: &mut Lcg) -> Vec<(Sph, String)> {
    let mut out = Vec::new();
    for r in [2.5e-4, 1e-2, 1.0, 100.0, 1000.0] {
        for off in [0.0, 1.0, 1000.0] {
            let d = rng.dir();
            out.push((
                Sph {
                    c: Point3::new(0.0, 0.0, 0.0) + d * off,
                    r,
                },
                format!("R{r:e}o{off:e}"),
            ));
        }
    }
    out
}

/// A direction away from both poles and from the equator.
fn off_poles(rng: &mut Lcg) -> V {
    loop {
        let d = rng.dir();
        if d.z.abs() < 0.85 && d.z.abs() > 0.1 {
            return d;
        }
    }
}

fn lenses(rng: &mut Lcg) {
    for (s, sname) in spheres(rng) {
        for (band, bname) in bands() {
            let esc = band.escalate();
            for shape in 0..3 {
                for k in [0.02, 0.1, 0.3, 0.7, 0.9, 0.97, 1.03, 1.1, 1.3, 2.0, 5.0, 30.0, 300.0] {
                    let w = k * esc;
                    let d = off_poles(rng);
                    let t = {
                        let x = d.cross(rng.dir());
                        x / x.norm()
                    };
                    let half = rng.range(0.05, 0.35);
                    let (p, q) = (rot(d, t, -half), rot(d, t, half));
                    let psi1 = match shape {
                        0 => 0.0,
                        1 => rng.range(-0.4, 0.4),
                        _ => rng.range(-1.0, 1.0),
                    };
                    let mid = |n: V, p: V| {
                        // The arc's middle: the point of the circle on the bisector's side.
                        let m = (p + (if p.dot(q) > 0.9999999 { p } else { q })) * 0.5;
                        let _ = m;
                        let h = p.dot(n);
                        let c = n * h;
                        let b = (rot(d, t, -half) + rot(d, t, half)) * 0.5;
                        let o = b - n * b.dot(n);
                        c + o / o.norm() * (1.0 - h * h).sqrt()
                    };
                    let width = |delta: f64| {
                        let m1 = mid(normal(p, q, psi1), p);
                        let m2 = mid(normal(q, p, -psi1 + delta), q);
                        (m1 - m2).norm() * s.r
                    };
                    if width(0.3) < w {
                        continue;
                    }
                    let (mut lo, mut hi) = (0.0_f64, 0.3_f64);
                    for _ in 0..200 {
                        let m = 0.5 * (lo + hi);
                        if width(m) < w {
                            lo = m;
                        } else {
                            hi = m;
                        }
                    }
                    let delta = 0.5 * (lo + hi);
                    let lp = vec![
                        edge(s, normal(p, q, psi1), p, q, false, (0, 1), rng),
                        edge(s, normal(q, p, -psi1 + delta), q, p, false, (1, 0), rng),
                    ];
                    report(&format!("lens/{sname}/{bname}/s{shape}/k{k}"), s, lp, band);
                }
            }
        }
    }
}

fn wedges(rng: &mut Lcg) {
    for (s, sname) in spheres(rng) {
        for (band, bname) in bands() {
            let esc = band.escalate();
            for k in [0.05, 0.3, 0.9, 1.1, 2.0, 5.0, 9.0, 11.0, 100.0] {
                let theta = k * esc / s.r;
                if theta > 1.0 {
                    continue;
                }
                let p = off_poles(rng);
                let x = {
                    let x = p.cross(rng.dir());
                    x / x.norm()
                };
                let n1 = x;
                let n2 = -rot(x, p, theta);
                let lp = vec![
                    edge(s, n1, p, -p, false, (0, 1), rng),
                    edge(s, n2, -p, p, false, (1, 0), rng),
                ];
                report(&format!("wedge/{sname}/{bname}/k{k}"), s, lp, band);
            }
        }
    }
}

/// Two circles tangent at a vertex (a crescent), whole, and a horn: two
/// arcs leaving one vertex along one ray on circles of different
/// curvature, closed by a third arc.
fn horns(rng: &mut Lcg) {
    for (s, sname) in spheres(rng) {
        for (band, bname) in bands() {
            let esc = band.escalate();
            for case in 0..12 {
                let v = off_poles(rng);
                let t = {
                    let x = v.cross(rng.dir());
                    x / x.norm()
                };
                // Planes through the tangent line at v: normals in the plane of (v, t x v).
                let side = t.cross(v);
                let b1 = rng.range(0.3, 1.2);
                let b2 = b1 + rng.range(0.1, 0.25);
                let n1 = side * b1.cos() + v * b1.sin();
                let n2 = side * b2.cos() + v * b2.sin();
                // Crescent of whole circles.
                if case < 2 {
                    let lp = vec![
                        edge(s, n1, v, v, true, (0, 0), rng),
                        edge(s, -n2, v, v, true, (0, 0), rng),
                    ];
                    report(&format!("crescent/{sname}/{bname}/c{case}"), s, lp, band);
                    continue;
                }
                // Horn: arcs of angle th along each circle, their far ends `g` apart.
                let g = [0.3, 0.9, 1.5, 3.0, 10.0, 100.0, 1e4, 1e6, 1e8, 3e8][case - 2] * esc;
                // The far ends' gap is about (cot b1 - cot b2)... solve th by bisection.
                let ends = |th: f64| {
                    let a = rot(v, n1, th / (1.0 - v.dot(n1).powi(2)).sqrt());
                    let b = rot(v, n2, th / (1.0 - v.dot(n2).powi(2)).sqrt());
                    (a, b)
                };
                let gap = |th: f64| {
                    let (a, b) = ends(th);
                    (a - b).norm() * s.r
                };
                if gap(0.5) < g {
                    continue;
                }
                let (mut lo, mut hi) = (0.0_f64, 0.5_f64);
                for _ in 0..200 {
                    let m = 0.5 * (lo + hi);
                    if gap(m) < g {
                        lo = m;
                    } else {
                        hi = m;
                    }
                }
                let (a, b) = ends(0.5 * (lo + hi));
                // v -> a on circle 1, a -> b closing, b -> v on circle 2 backwards.
                let close = normal(a, b, rng.range(-0.2, 0.2));
                let lp = vec![
                    edge(s, n1, v, a, false, (0, 1), rng),
                    edge(s, close, a, b, false, (1, 2), rng),
                    edge(s, -n2, b, v, false, (2, 0), rng),
                ];
                report(&format!("horn/{sname}/{bname}/g{case}"), s, lp, band);
            }
        }
    }
}

/// Star-shaped polygons of small-circle arcs about a random direction,
/// some with a short edge, some with a spike.
fn polygons(rng: &mut Lcg, count: usize) {
    let all = spheres(rng);
    for case in 0..count {
        let (s, sname) = &all[case % all.len()];
        let s = *s;
        let (band, bname) = bands()[(case / all.len()) % 3];
        let esc = band.escalate();
        let d = rng.dir();
        let x = {
            let x = d.cross(rng.dir());
            x / x.norm()
        };
        let n = 3 + (rng.next() * 4.0) as usize;
        let alpha = rng.log(0.02, 1.3);
        let mut verts: Vec<V> = (0..n)
            .map(|i| {
                let phi = TAU * (i as f64 + rng.range(0.1, 0.9)) / n as f64;
                let rad = alpha * rng.range(0.5, 1.0);
                rot(rot(d, x, rad), d, phi)
            })
            .collect();
        let kind = (rng.next() * 4.0) as usize;
        let k = rng.log(0.05, 300.0);
        match kind {
            1 => {
                // A short edge: the second vertex k·esc from the first.
                let a = verts[0];
                let side = {
                    let y = a.cross(rng.dir());
                    y / y.norm()
                };
                verts.insert(1, rot(a, side, k * esc / s.r));
            }
            2 => {
                // A spike: a far tip over a base k·esc wide.
                let a = verts[0];
                let out = rot(a, d.cross(a) / d.cross(a).norm(), rng.range(0.05, 0.4));
                let base = rot(a, d, k * esc / s.r / (1.0 - a.dot(d).powi(2)).sqrt().max(1e-3));
                verts.splice(0..1, [a, out, base]);
            }
            _ => {}
        }
        let m = verts.len();
        let bend = if kind == 3 { 0.0 } else { 0.25 };
        let lp: Vec<_> = (0..m)
            .map(|i| {
                let (p, q) = (verts[i], verts[(i + 1) % m]);
                edge(
                    s,
                    normal(p, q, rng.range(-bend, bend)),
                    p,
                    q,
                    false,
                    (i as u32, ((i + 1) % m) as u32),
                    rng,
                )
            })
            .collect();
        report(&format!("poly/{sname}/{bname}/t{kind}/c{case}/k{k:.3e}"), s, lp, band);
    }
}

/// C4: a lens the band holds whose loop closes only within the band (its
/// second arc starts a fraction of the escalation from where the first
/// ends), and the same with a horn's tangent vertex.
fn c4(rng: &mut Lcg) {
    let s = Sph { c: Point3::new(0.0, 0.0, 0.0), r: 1.0 };
    let band = Band::new(1e-9, 1e-8).unwrap();
    let esc = band.escalate();
    for seed in 0..12 {
        for k in [0.03, 0.3, 0.7, 3.0] {
            for miss in [0.0, 0.3, 0.6, 0.9] {
                let d = off_poles(rng);
                let t = { let x = d.cross(rng.dir()); x / x.norm() };
                let half = rng.range(0.05, 0.35);
                let (p, q) = (rot(d, t, -half), rot(d, t, half));
                // Symmetric lens: tilts of +-phi about the chord give a width of about 2 phi (1 - cos half).
                let phi = k * esc / (2.0 * (1.0 - half.cos()));
                // The second arc starts `miss` of the escalation along the chord's direction from q.
                let q2 = rot(q, t, miss * esc);
                let lp = vec![
                    edge(s, normal(p, q, phi), p, q, false, (0, 1), rng),
                    edge(s, normal(q2, p, phi), q2, p, false, (1, 0), rng),
                ];
                report(&format!("c4/s{seed}/k{k}/miss{miss}"), s, lp, band);
            }
        }
    }
}

/// The filed row's body (star-polygon case 58), rebuilt from its table.
fn case58() {
    let rows: [([f64; 3], [f64; 3], [f64; 3], f64, f64); 7] = [
        ([0.008033992369203793, -0.005929252765329384, 9.971148155903677e-5], [0.8045626141902203, -0.5937838730534888, 0.009985587063218627], [-0.007420989902096558, 0.0067607643594603355, 0.999949609217459], 0.9999501432500907, 1.28335945560191446e-3),
        ([-0.0327819791042857, 0.024190462925557793, 0.0016625983735424296], [0.8039724476247547, -0.5932669783470766, -0.04077494160866859], [0.03266047144377983, -0.02441213056927663, 0.9991683249013344], 0.9991683537403002, 6.83574219629573261e-4),
        ([0.05256397156854997, -0.03879687990955643, 0.0042865438270204255], [-0.8028502672952418, 0.5925748088686144, -0.06547170532591956], [-0.053232410439998816, 0.03812775548776658, 0.997853989689981], 0.9978544265293626, 1.19724404240832390e-3),
        ([0.03770383356441455, -0.027823850654656195, 0.002200587516355629], [-0.8037409729456415, 0.5931271884611302, -0.04691041160114377], [-0.03759000584263169, 0.028065040366344423, 0.9988990664576609], 0.9988990998513699, 8.88848592960098338e-5),
        ([0.03537833518572536, -0.02610682442311985, 0.0019369436190858089], [-0.8038569833345149, 0.5931922182047888, -0.0440107101239629], [-0.0352045146946687, 0.02641415074373278, 0.9990309979102752], 0.9990310582596736, 3.25506453596745759e-4),
        ([0.07939252420016808, -0.05857868344413435, 0.009831284021798016], [-0.8007083810595976, 0.5907916804219228, -0.09915280553347507], [-0.07938267967455177, 0.059414855933385795, 0.9950719898892253], 0.9950722138626725, 1.05641735793000964e-4),
        ([0.02588034015538083, -0.019094137697926564, 0.001035447077166252], [-0.804276466334427, 0.5933834525818027, -0.03217831416819449], [-0.025430065578252583, 0.019732328725294956, 0.999481839238594], 0.9994821407850991, 2.52657556417667953e-4),
    ];
    let v = |a: [f64; 3]| V::new(a[0], a[1], a[2]);
    let s = Sph { c: Point3::new(0.0, 0.0, 0.0), r: 1.0 };
    for (zero, esc) in [(1e-9, 1e-8), (1e-10, 1e-9), (1e-11, 1e-10)] {
        let lp: Vec<_> = rows
            .iter()
            .enumerate()
            .map(|(i, (c, a, u, rho, span))| {
                let centre = Point3::new(0.0, 0.0, 0.0) + v(*c);
                let (a, u) = (v(*a), v(*u));
                (
                    LoopEdge::hand_built(
                        Curve3::circle(centre, a, geom_core::Size::fixture(*rho), u),
                        0.0,
                        *span,
                        true,
                        i as u32,
                        ((i + 1) % 7) as u32,
                    ),
                    Arc { centre, a, u, rho: *rho, t0: 0.0, t1: *span, fwd: true },
                )
            })
            .collect();
        report(&format!("case58/band{zero:e}"), s, lp, Band::new(zero, esc).unwrap());
    }
}

/// The minor arc from `from` to `to` on the small circle of radius `rho`
/// (metres) about the direction `n`.
fn tiny_edge(s: Sph, n: V, rho: f64, from: V, to: V, tags: (u32, u32)) -> (LoopEdge<f64>, Arc) {
    let centre = s.c + n * (s.r * s.r - rho * rho).sqrt();
    let u = { let x = n.cross(V::new(0.3, -0.5, 0.8)); x / x.norm() };
    let ang = |x: V| {
        let w = (s.c + x * s.r) - centre;
        w.dot(n.cross(u)).atan2(w.dot(u)).rem_euclid(TAU)
    };
    let (af, at) = (ang(from), ang(to));
    let delta = (at - af).rem_euclid(TAU);
    let (t0, t1, fwd) = if delta < PI { (af, af + delta, true) } else { (at, at + (TAU - delta), false) };
    (
        LoopEdge::hand_built(Curve3::circle(centre, n, geom_core::Size::fixture(rho), u), t0, t1, fwd, tags.0, tags.1),
        Arc { centre, a: n, u, rho, t0, t1, fwd },
    )
}

/// C2: a lens whose arcs lie wholly within the escalation of each other's
/// ends, so the reach gate leaves the junction to its turn.
fn tiny(rng: &mut Lcg) {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let esc = band.escalate();
    for r in [1.0, 0.01, 100.0] {
        let s = Sph { c: Point3::new(0.0, 0.0, 0.0), r };
        for kc in [1.2, 1.5, 1.8, 1.95, 3.0, 6.0] {
            for krho in [0.61, 0.8, 1.0, 1.5, 3.0, 10.0, 100.0] {
                if krho * 2.0 <= kc { continue; }
                let d = off_poles(rng);
                let t = { let x = d.cross(rng.dir()); x / x.norm() };
                let g = d.cross(t);
                let (c, rho) = (kc * esc, krho * esc);
                // The centres stand `dd` either side of the chord, along t.
                let dd = (rho * rho - c * c / 4.0).sqrt();
                let (n1, n2) = (rot(d, g, dd / r), rot(d, g, -dd / r));
                let mid = (n1 + n2) / (n1 + n2).norm();
                let (p, q) = {
                    let (x, y) = (mid + g * (c / (2.0 * r)), mid - g * (c / (2.0 * r)));
                    (x / x.norm(), y / y.norm())
                };
                let lp = vec![tiny_edge(s, n1, rho, p, q, (0, 1)), tiny_edge(s, n2, rho, q, p, (1, 0))];
                report(&format!("tiny/R{r}/c{kc}/rho{krho}"), s, lp, band);
            }
        }
    }
}

fn main() {
    let which = std::env::args().nth(1).unwrap_or_else(|| "all".into());
    let mut rng = Lcg(0x5EED_0001);
    let _ = PI;
    if which == "all" || which == "lens" {
        lenses(&mut rng);
    }
    if which == "all" || which == "wedge" {
        wedges(&mut rng);
    }
    if which == "all" || which == "horn" {
        horns(&mut rng);
    }
    if which == "case58" {
        case58();
    }
    if which == "tiny" {
        tiny(&mut Lcg(0x5EED_0007));
    }
    if which == "c4" {
        c4(&mut Lcg(0x5EED_0004));
    }
    if which == "all" || which == "poly" {
        let n = std::env::args().nth(2).and_then(|x| x.parse().ok()).unwrap_or(4000);
        polygons(&mut Lcg(0x5EED_0002), n);
    }
}
