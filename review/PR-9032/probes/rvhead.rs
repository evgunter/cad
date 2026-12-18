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


fn brute(b: &Arc, q: Point3<f64>, n: usize) -> f64 {
    (0..=n)
        .map(|k| (b.at(b.t0 + (b.t1 - b.t0) * (k as f64) / (n as f64)) - q).norm())
        .fold(f64::INFINITY, f64::min)
}

fn curve(a: &Arc) -> Curve3<f64> {
    Curve3::circle(a.centre, a.a, geom_core::Size::fixture(a.rho), a.u)
}

fn c1() {
    let mut rng = Lcg(0xC1C1);
    let (mut n, mut over, mut worst_over, mut least_ratio) = (0usize, 0usize, 0.0_f64, f64::INFINITY);
    let mut under = Vec::new();
    let mut fmt_fail = 0usize;
    for case in 0..12000 {
        let r = [2.5e-4, 1e-2, 1.0, 100.0, 1000.0][case % 5];
        let off = [0.0, 1.0, 1000.0][(case / 5) % 3];
        let s = Sph { c: Point3::new(0.0, 0.0, 0.0) + rng.dir() * off, r };
        let esc = [1e-8, 1e-5, 1e-11][(case / 15) % 3];
        let kind = (case / 45) % 6;
        // b: a random circle arc.
        let nb = rng.dir();
        let hb = match kind { 0 => 0.0, _ => rng.range(-0.95, 0.95) };
        let pb = { let x = nb.cross(rng.dir()); let x = x / x.norm(); x * (1.0 - hb * hb).sqrt() + nb * hb };
        let thb = if rng.next() < 0.1 { TAU } else { rng.log(1e-6, TAU) };
        let qb = rot(pb, nb, thb);
        let (_, b) = edge(s, nb, pb, qb, thb == TAU, (0, 1), &mut rng);
        // a: by kind.
        let (na, pa, tha) = match kind {
            // sharing b's end at a random angle, random curvature
            0 | 1 => {
                let v = qb;
                let h = rng.range(-0.9, 0.9);
                let x = { let x = v.cross(rng.dir()); x / x.norm() };
                // a normal with v.n = h
                let nrm = x * (1.0 - h * h).sqrt() + v * h;
                (nrm, v, rng.log(1e-7, TAU))
            }
            // a thin lens partner: b's plane tilted slightly about the chord
            2 => {
                let chord = (qb - pb) / (qb - pb).norm();
                let nrm = rot(nb, chord, rng.log(1e-12, 1e-2) * if rng.next() < 0.5 { -1.0 } else { 1.0 });
                (nrm, pb, thb.min(TAU - 1e-3))
            }
            // through b's axis: a great circle through nb, its middle sample at the axis
            3 => {
                let x = { let x = nb.cross(rng.dir()); x / x.norm() };
                let th = rng.range(0.1, 3.0);
                (x, rot(nb, x, -th / 2.0), th)
            }
            // a tangent to b at its end (a horn)
            4 => {
                let v = qb;
                let t = nb.cross(v) / nb.cross(v).norm();
                let side = t.cross(v);
                let beta = rng.range(0.2, 1.3);
                let nrm = side * beta.cos() + v * beta.sin();
                let nrm = if nrm.dot(nb) < 0.0 { -nrm } else { nrm };
                (nrm, v, rng.log(1e-7, 3.0))
            }
            _ => {
                let nrm = rng.dir();
                let h = rng.range(-0.9, 0.9);
                let x = { let x = nrm.cross(rng.dir()); x / x.norm() };
                (nrm, x * (1.0 - h * h).sqrt() + nrm * h, rng.log(1e-6, TAU))
            }
        };
        let qa = rot(pa, na, tha);
        let (_, a) = edge(s, na, pa, qa, false, (0, 1), &mut rng);
        for (x, y) in [(&a, &b), (&b, &a)] {
            let got = geom_brep::span_gap_from_below(&curve(x), (x.t0, x.t1), &curve(y), (y.t0, y.t1), esc);
            // dense truth, same definition
            let (mut past, mut gap) = (0.0_f64, 0.0_f64);
            const D: usize = 4000;
            for k in 0..=D {
                let q = x.at(x.t0 + (x.t1 - x.t0) * (k as f64) / (D as f64));
                let e = y.to_ends(q);
                past = past.max(e);
                if e >= esc { gap = gap.max(y.dist(q)); }
            }
            n += 1;
            // rounding allowance for the comparison only: 64 ulp of the model's size
            let slack = 64.0 * f64::EPSILON * (r + off);
            if got.gap > gap + slack || got.past_ends > past + slack {
                over += 1;
                worst_over = worst_over.max((got.gap - gap).max(got.past_ends - past) / esc);
                if over <= 10 {
                    println!("OVER case {case} kind {kind} r {r:e} off {off:e} esc {esc:e}: gap {:e} dense {:e}; past {:e} dense {:e}", got.gap, gap, got.past_ends, past);
                }
            }
            if gap > esc && past > esc {
                let ratio = got.gap / gap;
                least_ratio = least_ratio.min(ratio);
                if ratio < 0.97 { println!("UNDER case {case} kind {kind} r {r:e} off {off:e} esc {esc:e} ratio {ratio:.4} read {:.4e} truth {:.4e} (in esc: {:.3e}) lenx {:.3e} leny {:.3e} spanx {:.4} spany {:.4}", got.gap, gap, gap/esc, x.len()/esc, y.len()/esc, x.t1-x.t0, y.t1-y.t0); }
                if got.gap <= esc { under.push((gap / esc, got.gap / esc, case, kind)); }
            }
            if !got.gap.is_finite() { fmt_fail += 1; }
        }
        // the oracle's own distance against brute force, a few
        if false {
            let q = a.at(a.t0 + (a.t1 - a.t0) * rng.next());
            let (d, bf) = (b.dist(q), brute(&b, q, 200_000));
            if (d - bf).abs() > 1e-6 * (b.rho + d) { println!("ORACLE MISMATCH case {case}: {d:e} vs {bf:e}"); }
        }
    }
    println!("C1: {n} directed readings; over the dense truth: {over} (worst {worst_over:e} esc); non-finite {fmt_fail}; least reading/truth where truth > esc: {least_ratio:.6}");
    under.sort_by(|p, q| q.0.partial_cmp(&p.0).unwrap());
    println!("C1: truth past esc read at or below it: {} ; the widest truths so read (truth/esc, read/esc, case, kind): {:?}", under.len(), &under[..under.len().min(8)]);
}

fn c8() {
    let s = Sph { c: Point3::new(0.0, 0.0, 0.0), r: 1.0 };
    let band = Band::new(1e-9, 1e-8).unwrap();
    let mut rng = Lcg(0xC8);
    let surface = Surface::Sphere {
        frame: geom::Frame::new(s.c, V::new(0.0, 0.0, 1.0), V::new(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(s.r, geom_core::Tol::witness()),
    };
    let show = |name: &str, lp: Vec<(LoopEdge<f64>, Arc)>| {
        let (edges, _): (Vec<_>, Vec<_>) = lp.into_iter().unzip();
        let corners = traversal_corners(&edges);
        let got = locate(
            &surface,
            &[FaceLoop { edges: &edges, corners: &corners }],
            &[edges.as_slice()],
            geom_brep::FaceSense::of_same_sense(true),
            band,
        );
        for l in &got {
            match &l.lies {
                Ok(x) => println!("{name}: {:?}: Ok {x:?}", l.singularity),
                Err(why) => {
                    let u = geom_brep::chart_singularity::Undecided::of(why);
                    let text = u.as_ref().map(|u| u.recourse(geom_brep::recourse::Reading::AtRest));
                    println!("{name}: {:?}: {why:?}\n    RECOURSE: {text:?}\n    cause: {:?}", l.singularity, u.as_ref().map(|u| u.cause().is_some()));
                }
            }
        }
        println!("{name}: props {:?}", geom_brep::props::boundary_material_sign(&surface, &edges, band));
    };
    // A horn: two arcs tangent at v on circles of different curvature, 0.3 rad long.
    let v = V::new(0.6, 0.0, 0.8);
    let t = V::new(0.0, 1.0, 0.0);
    let side = t.cross(v);
    let (b1, b2) = (0.5_f64, 0.7_f64);
    let n1 = side * b1.cos() + v * b1.sin();
    let n2 = side * b2.cos() + v * b2.sin();
    let a = rot(v, n1, 0.3);
    let b = rot(v, n2, 0.3);
    show("horn", vec![
        edge(s, n1, v, a, false, (0, 1), &mut rng),
        edge(s, normal(a, b, 0.0), a, b, false, (1, 2), &mut rng),
        edge(s, -n2, b, v, false, (2, 0), &mut rng),
    ]);
    show("crescent", vec![
        edge(s, n1, v, v, true, (0, 0), &mut rng),
        edge(s, -n2, v, v, true, (0, 0), &mut rng),
    ]);
    // Lenses: Zero and in band.
    for k in [0.03, 0.5] {
        let d = V::new(0.6, 0.0, 0.8);
        let tt = V::new(0.0, 1.0, 0.0);
        let half = 0.3_f64;
        let (p, q) = (rot(d, tt, -half), rot(d, tt, half));
        let phi = k * 1e-8 / (2.0 * (1.0 - half.cos()));
        show(&format!("lens k={k}"), vec![
            edge(s, normal(p, q, phi), p, q, false, (0, 1), &mut rng),
            edge(s, normal(q, p, phi), q, p, false, (1, 0), &mut rng),
        ]);
    }
}

/// Bodies that tell the surviving mutants apart.
fn pin() {
    let s = Sph { c: Point3::new(0.0, 0.0, 0.0), r: 1.0 };
    let band = Band::new(1e-9, 1e-8).unwrap();
    let esc = band.escalate();
    let mut rng = Lcg(0x9191);
    let surface = Surface::Sphere {
        frame: geom::Frame::new(s.c, V::new(0.0, 0.0, 1.0), V::new(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(s.r, geom_core::Tol::witness()),
    };
    let show = |name: &str, lp: Vec<(LoopEdge<f64>, Arc)>| {
        let (edges, _): (Vec<_>, Vec<_>) = lp.into_iter().unzip();
        let corners = traversal_corners(&edges);
        let got = locate(&surface, &[FaceLoop { edges: &edges, corners: &corners }], &[edges.as_slice()], geom_brep::FaceSense::of_same_sense(true), band);
        let loc: Vec<String> = got.iter().map(|l| format!("{:?}", l.lies).chars().take(60).collect()).collect();
        let props = format!("{:?}", geom_brep::props::boundary_material_sign(&surface, &edges, band));
        println!("{name}: props {} | locate {loc:?}", props.chars().take(150).collect::<String>());
    };
    // (1) A long great arc V..X, and a short arc V..W lying along it within the band:
    // W stands 0.5 esc off the long arc at 0.1 rad from V, the short arc bulging 0.5 esc more.
    let v = V::new(0.6, 0.0, 0.8);
    let t = V::new(0.0, 1.0, 0.0);
    let up = t.cross(v); // the side W stands on
    let along = |ang: f64| rot(v, up, -ang); // moves v toward +t
    let x = along(0.2);
    let w = { let p = along(0.1) + up * (0.5 * esc); p / p.norm() };
    let y = { let p = along(0.12) + up * 0.15; p / p.norm() };
    // b: v -> w, tilted so its middle bulges a further 0.5 esc toward `up`.
    let h = 1.0 - (0.05_f64).cos();
    let psi_b = 0.5 * esc / h;
    for (name, psi) in [("spur beside a long arc (bulging away)", psi_b), ("spur beside a long arc (bulging toward)", -psi_b)] {
        let lp = vec![
            edge(s, normal(v, w, psi), v, w, false, (0, 1), &mut rng),
            edge(s, normal(w, y, 0.0), w, y, false, (1, 2), &mut rng),
            edge(s, normal(y, x, 0.0), y, x, false, (2, 3), &mut rng),
            edge(s, normal(x, v, 0.0), x, v, false, (3, 0), &mut rng),
        ];
        show(name, lp);
    }
    // (2) A horn whose two arcs leave v nearly along one ray: the long one 0.3 rad, the short
    // one 0.03 rad on a circle of other curvature, turned 0.5 esc / 0.03 from the long one.
    let side = t.cross(v);
    let (b1, b2) = (0.5_f64, 0.9_f64);
    let n1 = side * b1.cos() + v * b1.sin();
    let n2 = rot(side * b2.cos() + v * b2.sin(), v, 0.5 * esc / 0.03);
    let a = rot(v, n1, 0.3 / (1.0 - v.dot(n1).powi(2)).sqrt());
    let b = rot(v, n2, 0.03 / (1.0 - v.dot(n2).powi(2)).sqrt());
    for (name, order) in [("near-tangent horn, long arc first", true), ("near-tangent horn, short arc first", false)] {
        let lp = if order {
            vec![
                edge(s, n2, v, b, false, (0, 1), &mut rng),
                edge(s, normal(b, a, 0.0), b, a, false, (1, 2), &mut rng),
                edge(s, -n1, a, v, false, (2, 0), &mut rng),
            ]
        } else {
            vec![
                edge(s, n1, v, a, false, (0, 1), &mut rng),
                edge(s, normal(a, b, 0.0), a, b, false, (1, 2), &mut rng),
                edge(s, -n2, b, v, false, (2, 0), &mut rng),
            ]
        };
        show(name, lp);
    }
}

fn main() {
    let which = std::env::args().nth(1).unwrap_or_default();
    let _ = PI;
    if which == "c1" { c1(); }
    if which == "c8" { c8(); }
    if which == "pin" { pin(); }
}
