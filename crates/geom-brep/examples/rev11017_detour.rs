//! Review probe, PR 11017: a loop through one singular point at a half-turn tie, the tie's copy
//! forced either way by a mutant of `sum_walk` (REV_BIAS), against the closed answer beside the tie.
#![allow(clippy::all, clippy::pedantic, missing_docs)]
use geom::{Curve3, Surface};
use geom_brep::chart_singularity::{Singularity as S, holds, loop_holds_on_left, singular_points, walk_loop};
use geom_brep::props::LoopEdge;
use geom_core::{Band, Decide, Interval, Point3, Size, Tol, Vec3};

#[derive(Clone, Copy, Debug)]
struct Pose { r: f64, sphere: bool, v0: f64, up: bool, rev: bool, twice: bool }

type Got = (Option<i8>, Option<bool>, [Option<bool>; 2]);

fn read<T: Decide>(p: Pose, phi: T, bias: &str) -> Got {
    geom_brep::chart_singularity::REV_BIAS.store((bias.parse::<f64>().unwrap() * 10.0).round() as i32, std::sync::atomic::Ordering::Relaxed);
    let f = T::from_f64;
    let (o, z, x, y) = (Point3::origin(), Vec3::unit_z(), Vec3::unit_x(), Vec3::unit_y());
    let frame = geom::Frame::new(o, z, x);
    let surface = if p.sphere {
        Surface::Sphere { frame, radius: geom::Radius::fixture(T::one(), Tol::witness()) }
    } else {
        Surface::Spindle { frame, sheet: geom::SpindleSheet::fixture(f(p.r), T::one(), Tol::witness()) }
    };
    let apex = f(-p.r).acos();
    let dir = |u: T| x * u.cos() + y * u.sin();
    let mer = |u: T| { let d = dir(u); Curve3::circle(o + d * f(p.r), d.cross(z), Size::fixture(T::one()), d) };
    // to the apex along the meridian `u` (`to`), or from it
    let leg = |u: T, to: bool, a: u32, b: u32| {
        let (t0, t1) = if p.up { (f(p.v0), apex) } else { (-apex, f(p.v0)) };
        LoopEdge::hand_built(mer(u), t0, t1, to == p.up, a, b)
    };
    let rim = |u0: T, u1: T, fwd: bool, a: u32, b: u32| LoopEdge::hand_built(
        Curve3::circle(o + z * f(p.v0.sin()), z, Size::fixture(f(p.r + p.v0.cos())), x), u0, u1, fwd, a, b);
    let zero = T::zero();
    let mut edges = if p.twice {
        // petals [0, 1] and [1 + phi, 2 + phi], pinched at the apex
        let (a, b, c) = (T::one(), T::one() + phi, f(2.0) + phi);
        vec![rim(zero, a, true, 0, 1), leg(a, true, 1, 2), leg(b, false, 2, 3), rim(b, c, true, 3, 4), leg(c, true, 4, 2), leg(zero, false, 2, 0)]
    } else {
        vec![leg(zero, true, 0, 1), leg(phi, false, 1, 2), rim(zero, phi, false, 2, 0)]
    };
    if p.rev {
        edges.reverse();
        for e in &mut edges { e.forward = !e.forward; core::mem::swap(&mut e.start, &mut e.end); }
    }
    let band = Band::linear(Tol::witness()).unwrap();
    let chart = geom::ChartInverse::of(&surface).unwrap();
    let walk = walk_loop(&chart, &singular_points(&surface), &edges, band);
    let far = match (p.sphere, p.up) { (true, true) => S::South, (true, false) => S::North, (false, true) => S::SheetApexDown, (false, false) => S::SheetApexUp };
    let left = walk.and_then(|w| loop_holds_on_left(&w, far).ok());
    let h = [geom_brep::FaceSense::ALONG, geom_brep::FaceSense::AGAINST].map(|s| holds(&surface, &[&edges], s, far, band).ok());
    (walk.map(|w| w.winding()), left, h)
}

fn main() {
    let pi = core::f64::consts::PI;
    let (mut n, mut wrong, mut refused, mut wind) = (0, 0, 0, 0);
    let mut lines = 0;
    for (r, sphere) in [(-0.5, false), (0.5, false), (-0.1, false), (0.0, true)] {
        for v0 in [-0.6, 0.0, 0.6] { for up in [true, false] { for rev in [false, true] { for twice in [false, true] {
            let p = Pose { r, sphere, v0, up, rev, twice };
            let truth = [-0.05, 0.05].map(|d| read::<f64>(p, pi + d, "0"));
            if truth[0].1 != truth[1].1 || truth[0].1.is_none() { println!("TRUTH UNSURE {p:?} {truth:?}"); }
            let want = truth[0];
            let mut tie: Vec<(String, Got)> = Vec::new();
            for bias in ["0", "0.1", "-0.1"] {
                for (name, d) in [("f64 pi", 0.0), ("member -", -5e-4), ("member +", 5e-4)] {
                    tie.push((format!("{name} bias {bias}"), read::<f64>(p, pi + d, bias)));
                }
                for w in [0.0, 1e-9, 1e-3] {
                    let phi = if w == 0.0 { <Interval as geom_core::Real>::pi() } else { Interval::from_bounds(pi - w, pi + w) };
                    tie.push((format!("box +-{w} bias {bias}"), read::<Interval>(p, phi, bias)));
                }
            }
            let w0 = tie[0].1.0;
            for (name, got) in &tie {
                n += 1;
                let bad = got.1.is_some_and(|l| Some(l) != want.1) || (0..2).any(|i| got.2[i].is_some_and(|h| Some(h) != want.2[i]));
                let none = got.1.is_none() || got.2.iter().any(Option::is_none);
                if bad { wrong += 1; } if none { refused += 1; }
                if got.0 != w0 { wind += 1; }
                if (bad || none) && lines < 400 { lines += 1; println!("{} {p:?} {name}: {got:?} want {want:?}", if bad { "WRONG" } else { "refused" }); }
            }
            if v0 == 0.0 && up && !rev { for i in [0, 1, 2, 5, 6, 12, 17] { println!("  {p:?} {}: {:?}", tie[i].0, tie[i].1); } }
        }}}}
    }
    println!("read {n}: wrong {wrong}, refused {refused}, winding other than the nominal's {wind}");
}
