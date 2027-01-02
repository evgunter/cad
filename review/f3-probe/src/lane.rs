//! Booleans from a stack language. A line is `label | tokens`.
//! Bodies: `egg a c`, `ball r`, `brick x0 x1 y0 y1 z0 z1`,
//! `wbrick x0 x1 y0 y1 z0 z1 w` (a box brick, each side within `w`),
//! `rev n x y b ..` (about y), `prism z h n x y b ..`.
//! `mv m00 m10 m20 m01 .. t0 t1 t2` (columns), `split ox oy oz nx ny nz
//! above|below`, `uni sub rsub int`, `ops` (reports every op on the top
//! two, leaving them), `mc n x0 x1 y0 y1 z0 z1` (sets the points asked).
use crate::Rng;
use geom_core::test_support::RawEnds as _;
use geom_core::{Affine3, Band, Decide, Interval, Mat3, Point2, Point3, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support as fx;
use topo::{AtRestBody, BooleanError, BooleanResult};

pub trait Lane: Decide + geom_core::Bounds + topo::AtRestPolicy<Finished = AtRestBody<Self>> {
    fn volume(b: &AtRestBody<Self>, t: Tol) -> String;
    fn check(r: &topo::BooleanBody<Self>, t: Tol) -> String;
    fn points(p: &Pts, a: &AtRestBody<Self>, b: &AtRestBody<Self>, r: Option<&AtRestBody<Self>>, op: usize, t: Tol) -> String;
    fn wide(x: f64, w: f64) -> Self;
}
pub type Pts = Option<(u32, [f64; 6])>;

impl Lane for f64 {
    fn volume(b: &AtRestBody<f64>, t: Tol) -> String {
        match topo::mass_properties(b, t, topo::test_support::pinned_resolution(t)) {
            Ok(m) => format!("{:.17e} {:.2e}", m.enclosure.volume, m.enclosure.volume_pad),
            Err(e) => format!("MASS {}", short(&e)),
        }
    }
    fn check(r: &topo::BooleanBody<f64>, t: Tol) -> String {
        let c = r.contacts();
        match topo::validate_pseudomanifold(&r.body, c, t) {
            Ok(()) => format!("valid:{}", if c.is_empty() { "0" } else { "touch" }),
            Err(e) => format!("INVALID {}", short(&e)),
        }
    }
    fn points(p: &Pts, a: &AtRestBody<f64>, b: &AtRestBody<f64>, r: Option<&AtRestBody<f64>>, op: usize, t: Tol) -> String {
        let Some((n, x)) = p else { return String::new() };
        let band = Band::linear(t).unwrap();
        let mut rng = Rng(7);
        let (mut bad, mut asked) = (0, 0);
        for _ in 0..*n {
            let q = Point3::new(rng.r(x[0], x[1]), rng.r(x[2], x[3]), rng.r(x[4], x[5]));
            let at = |b: &AtRestBody<f64>| {
                match catch_unwind(AssertUnwindSafe(|| topo::point_in_solid(b, q, band, t))) {
                    Ok(Ok(topo::SolidContainment::In)) => Some(true),
                    Ok(Ok(topo::SolidContainment::Out)) => Some(false),
                    _ => None,
                }
            };
            let (Some(ia), Some(ib)) = (at(a), at(b)) else { continue };
            let Some(ir) = r.map_or(Some(false), at) else { continue };
            asked += 1;
            let want = match op { 0 => ia || ib, 1 => ia && !ib, 2 => ib && !ia, _ => ia && ib };
            bad += u32::from(want != ir);
        }
        format!(" mc:{bad}/{asked}")
    }
    fn wide(x: f64, _: f64) -> f64 { x }
}
impl Lane for Interval {
    fn volume(b: &AtRestBody<Interval>, t: Tol) -> String {
        match topo::mass_properties(b, t, topo::test_support::pinned_resolution(t)) {
            Ok(m) => format!("{:.17e} {:.17e}", m.enclosure.volume.lo(), m.enclosure.volume.hi()),
            Err(e) => format!("MASS {}", short(&e)),
        }
    }
    fn check(r: &topo::BooleanBody<Interval>, _: Tol) -> String {
        format!("valid:{}", if r.contacts().is_empty() { "0" } else { "touch" })
    }
    fn points(_: &Pts, _: &AtRestBody<Interval>, _: &AtRestBody<Interval>, _: Option<&AtRestBody<Interval>>, _: usize, _: Tol) -> String { String::new() }
    fn wide(x: f64, w: f64) -> Interval { Interval::from_bounds(x - w, x + w) }
}

pub fn short<E: core::fmt::Debug>(e: &E) -> String {
    let s = format!("{e:?}").replace(['\n', '|'], " ");
    s.chars().take(260).collect()
}

fn op<T: Lane>(k: usize, a: &AtRestBody<T>, b: &AtRestBody<T>, t: Tol) -> Result<BooleanResult<T>, BooleanError> {
    match k {
        0 => topo::union(a, b, t),
        1 => topo::subtract(a, b, t),
        2 => topo::subtract(b, a, t),
        _ => topo::intersect(a, b, t),
    }
}
fn caught<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|p| {
        let s = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_string())).unwrap_or_default();
        format!("PANIC {}", s.replace(['\n', '|'], " ").chars().take(260).collect::<String>())
    })
}

pub fn run<T: Lane>() {
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        let Some((label, prog)) = line.split_once('|') else { continue };
        let label = label.trim();
        if let Err(e) = caught(|| exec::<T>(label, prog)) {
            println!("{label}|SETUP|{e}");
        }
    }
}

fn exec<T: Lane>(label: &str, prog: &str) {
    let t = Tol::witness();
    let eps = t.eps();
    let mut it = prog.split_whitespace();
    let mut st: Vec<AtRestBody<T>> = Vec::new();
    let mut pts: Pts = None;
    let f = T::from_f64;
    while let Some(w) = it.next() {
        // A number may be `x+ke`, k times the tolerance over.
        let mut n = || -> f64 {
            let s = it.next().unwrap();
            s.split_once('~').map_or_else(|| s.parse().unwrap(), |(x, k)| x.parse::<f64>().unwrap() + k.parse::<f64>().unwrap() * eps)
        };
        match w {
            "egg" => {
                let (a, c) = (n(), n());
                let h = core::f64::consts::FRAC_PI_2;
                let e = fx::spheroid_zone::<T>((a, c), (-h, h), sweep::Revolution::Full, t);
                st.push(topo::test_support::finished("egg", e, t));
            }
            "ball" => {
                let r = n();
                st.push(topo::test_support::finished("ball", fx::ball_poled_y::<T>(f(r), Vec3::zero(), t), t));
            }
            "brick" => {
                let x: Vec<f64> = (0..6).map(|_| n()).collect();
                st.push(topo::test_support::finished("brick", fx::brick::<T>((x[0], x[1]), (x[2], x[3]), (x[4], x[5]), t), t));
            }
            "wbrick" => {
                let x: Vec<f64> = (0..7).map(|_| n()).collect();
                let g = |v: f64| T::wide(v, x[6]);
                let v = [(x[0], x[2]), (x[1], x[2]), (x[1], x[3]), (x[0], x[3])];
                let b = fx::prism_at::<T>(v.iter().map(|&(a, b)| (Point2::new(f(a), f(b)), T::zero())).collect(), g(x[4]), g(x[5]) - g(x[4]), t);
                st.push(topo::test_support::finished("wbrick", b, t));
            }
            "rev" => {
                let k = n() as usize;
                let v = (0..k).map(|_| { let (x, y, b) = (n(), n(), n()); (Point2::new(f(x), f(y)), f(b)) }).collect();
                st.push(topo::test_support::finished("rev", fx::revolved_about_y_at::<T>(v, sweep::Revolution::Full, t), t));
            }
            "prism" => {
                let (z, h) = (n(), n());
                let k = n() as usize;
                let v = (0..k).map(|_| { let (x, y, b) = (n(), n(), n()); (Point2::new(f(x), f(y)), f(b)) }).collect();
                st.push(topo::test_support::finished("prism", fx::prism_at::<T>(v, f(z), f(h), t), t));
            }
            "mv" => {
                let m: Vec<T> = (0..12).map(|_| f(n())).collect();
                let c = |i: usize| Vec3::new(m[i], m[i + 1], m[i + 2]);
                let a = Affine3::from_parts(Mat3::from_cols(c(0), c(3), c(6)), c(9));
                let r = geom_core::test_support::rigid(&a, t);
                let b = st.pop().unwrap();
                st.push(topo::test_support::finished("mv", topo::transform_rigid(&b, &r).unwrap(), t));
            }
            "split" => {
                let m: Vec<T> = (0..6).map(|_| f(n())).collect();
                let plane = topo::test_support::split_plane(Point3::new(m[0], m[1], m[2]), Vec3::new(m[3], m[4], m[5]), t);
                let which = it.next().unwrap();
                let b = st.pop().unwrap();
                let r = match topo::splitting::split(&b, &plane, t) {
                    Ok(r) => r,
                    Err(e) => { println!("{label}|SPLIT|ERR {}", short(&e)); return; }
                };
                let p = if which == "above" { r.above } else { r.below };
                match p.body() { Some(b) => st.push(b.clone()), None => { println!("{label}|SPLIT|EMPTY"); return; } }
            }
            "uni" | "sub" | "rsub" | "int" => {
                let k = ["uni", "sub", "rsub", "int"].iter().position(|x| *x == w).unwrap();
                let (b, a) = (st.pop().unwrap(), st.pop().unwrap());
                match op(k, &a, &b, t) {
                    Ok(r) => match r.body() { Some(b) => st.push(b.body.clone()), None => { println!("{label}|SETUP|EMPTY {w}"); return; } },
                    Err(e) => { println!("{label}|SETUP|ERR {w} {}", short(&e)); return; }
                }
            }
            "mc" => { let k = n() as u32; let mut x = [0.0; 6]; for v in &mut x { *v = n(); } pts = Some((k, x)); }
            "vol" => println!("{label}|vol|{}", T::volume(st.last().unwrap(), t)),
            "ops" => {
                let (a, b) = (&st[st.len() - 2], &st[st.len() - 1]);
                for (k, name) in ["uni", "sub", "rsub", "int"].iter().enumerate() {
                    let said = match caught(|| op(k, a, b, t)) {
                        Err(p) => p,
                        Ok(Err(e)) => format!("ERR {}", short(&e)),
                        Ok(Ok(r)) => caught(|| match r.body() {
                            None => format!("EMPTY{}", T::points(&pts, a, b, None, k, t)),
                            Some(x) => format!("OK {} f{} e{} {:?} {}{}", T::volume(&x.body, t), x.body.faces().count(), x.body.edges().count(), x.kind, T::check(x, t), T::points(&pts, a, b, Some(&x.body), k, t)),
                        }).unwrap_or_else(|p| p),
                    };
                    println!("{label}|{name}|{said}");
                }
            }
            other => panic!("no token {other}"),
        }
    }
}
