//! Review harness: reads faces as hex words, prints what is stored and what
//! every reader answers. One face a line; see `review/gen.py`.
#![allow(warnings, clippy::all, clippy::pedantic)]
use geom::{Curve3, Ellipse, Frame, SpheroidRadii, Surface};
use geom_brep::FaceSense;
use geom_brep::props::quad::RoundWindow;
use geom_brep::props::{
    LoopEdge, PropsError, curved_face_holding, reads_by_quadrature, spheroid_face_rounds,
    state_vertex_points,
};
use geom_core::interval::Interval;
use geom_core::scalar_map::Reads as _;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Point3, Real as _, Size, Tol, Vec3};
use std::io::BufRead;

struct W<'a>(std::str::SplitWhitespace<'a>);
impl W<'_> {
    fn f(&mut self) -> f64 {
        f64::from_bits(u64::from_str_radix(self.0.next().unwrap(), 16).unwrap())
    }
    fn n(&mut self) -> usize {
        self.0.next().unwrap().parse().unwrap()
    }
    fn v(&mut self) -> Vec3<f64> {
        Vec3::new(self.f(), self.f(), self.f())
    }
    fn p(&mut self) -> Point3<f64> {
        Point3::new(self.f(), self.f(), self.f())
    }
}
fn h(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}
fn h3(x: f64, y: f64, z: f64) -> String {
    format!("{} {} {}", h(x), h(y), h(z))
}
fn err(e: &PropsError) -> String {
    let s = format!("{e:?}").replace(char::is_whitespace, "_");
    s.chars().take(420).collect()
}
fn main() {
    let eps: f64 = std::env::var("EPS").ok().and_then(|x| x.parse().ok()).unwrap_or(1e-9);
    let band = Band::linear_at(Tol::witness(), eps).unwrap();
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let mut w = W(line.split_whitespace());
        let id = w.0.next().unwrap();
        let (o, x, k, a, c) = (w.p(), w.v(), w.v(), w.f(), w.f());
        let frame = Frame::new(o, k, x);
        let surface = Surface::Spheroid {
            frame,
            radii: SpheroidRadii::fixture(a, c, Tol::witness()),
        };
        let surface = if std::env::var_os("SPHERE").is_some() { Surface::Sphere { frame, radius: geom::Radius::fixture(a, Tol::witness()) } } else { surface };
        let sense = if w.n() == 1 { FaceSense::ALONG } else { FaceSense::AGAINST };
        let (ax, ux) = (frame.axis(), frame.u_ref());
        println!("F {id} {} {} {} {} {}", h3(o.x, o.y, o.z), h3(ax.x, ax.y, ax.z), h3(ux.x, ux.y, ux.z), h(a), h(c));
        let nl = w.n();
        let mut loops = Vec::new();
        for _ in 0..nl {
            let ne = w.n();
            let mut edges = Vec::new();
            let mut pts = Vec::new();
            let (mut raw, mut tags) = (Vec::new(), Vec::new());
            for i in 0..ne {
                let kind = w.n();
                let (cc, n, u) = (w.p(), w.v(), w.v());
                let (r1, r2, t0, t1) = (w.f(), w.f(), w.f(), w.f());
                let fwd = w.n() == 1;
                let v = w.p();
                let fr = Frame::new(cc, n, u);
                let carrier = if kind == 0 {
                    Curve3::circle(cc, n, Size::fixture(r1), u)
                } else {
                    Curve3::Ellipse(Ellipse::new(fr, Size::fixture(r1), Size::fixture(r2)))
                };
                let (n, u) = (fr.axis(), fr.u_ref());
                println!("E {} {} {} {} {} {} {} {} {}", h3(cc.x, cc.y, cc.z), h3(n.x, n.y, n.z), h3(u.x, u.y, u.z), h(r1), h(r2), h(t0), h(t1), i32::from(fwd), h3(v.x, v.y, v.z));
                raw.push((carrier, t0, t1, fwd));
                // One tag a vertex, as a body's flattening gives: a point stated again is the same one.
                let same = pts.iter().position(|w: &Point3<f64>| (w.x, w.y, w.z) == (v.x, v.y, v.z));
                tags.push(same.unwrap_or(pts.len()) as u32);
                if same.is_none() { pts.push(v); }
                let _ = i;
            }
            for (i, (carrier, t0, t1, fwd)) in raw.into_iter().enumerate() {
                edges.push(LoopEdge::hand_built(carrier, t0, t1, fwd, tags[i], tags[(i + 1) % ne]));
            }
            println!("L");
            loops.push(state_vertex_points(edges, pts).unwrap());
        }
        let nh = w.n();
        let held: Vec<_> = (0..nh).map(|_| w.p()).collect();
        let slices: Vec<&[LoopEdge<f64>]> = loops.iter().map(Vec::as_slice).collect();
        let boxed: Vec<Vec<LoopEdge<Interval>>> = loops.iter().map(|l| l.iter().map(LoopEdge::read_brackets).collect()).collect();
        let bs: Vec<&[LoopEdge<Interval>]> = boxed.iter().map(Vec::as_slice).collect();
        let bsurf = surface.read_brackets();
        let iv = |p: &Point3<f64>| Point3::new(Interval::from_f64(p.x), Interval::from_f64(p.y), Interval::from_f64(p.z));
        let bheld: Vec<_> = held.iter().map(iv).collect();
        println!("R {} {}", i32::from(reads_by_quadrature(&surface, loops.iter().flatten(), band)), i32::from(reads_by_quadrature(&bsurf, boxed.iter().flatten(), band)));
        let guard = |f: &dyn Fn() -> String| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f())).unwrap_or_else(|_| "ERR PANIC".into());
        println!("f64 {}", guard(&|| match curved_face_holding(&surface, &slices, &held, sense, band) {
            Ok(m) => format!("OK {} {}", h(m.area), h(m.flux)),
            Err(e) => format!("ERR {}", err(&e)),
        }));
        println!("clo {}", guard(&|| match curved_face_holding(&bsurf, &bs, &bheld, sense, band) {
            Ok(m) => format!("OK {} {} {} {}", h(m.area.lo()), h(m.area.hi()), h(m.flux.lo()), h(m.flux.hi())),
            Err(e) => format!("ERR {}", err(&e)),
        }));
        println!("qua {}", guard(&|| match spheroid_face_rounds::<f64>(&bsurf, &bs, &bheld, sense, Point3::new(Interval::from_f64(0.0), Interval::from_f64(0.0), Interval::from_f64(0.0)), band, RoundWindow::at(0), &mut |_, _| Ok(true)) {
            Ok(m) => format!("OK {} {} {} {} {}", h(m.bounds.area.lo()), h(m.bounds.area.hi()), h(m.bounds.flux.lo()), h(m.bounds.flux.hi()), m.spent),
            Err(e) => format!("ERR {}", err(&e)),
        }));
        println!("END");
    }
}
