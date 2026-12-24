//! scratch
#![allow(clippy::all, warnings)]
use super::across_rows::*;
use super::*;
use crate::clearance::{Asked, Embedding};
use crate::test_support_fixtures::seamless_drum;
use geom_core::interval::Interval;
use geom_core::{Affine3, Point3, Tol, Vec3};
use std::time::Instant;

trait S: Decide + geom_core::Certifies + geom_core::CertifiedBounds + crate::AtRestPolicy + geom_brep::ScalarLanes {}
impl<T: Decide + geom_core::Certifies + geom_core::CertifiedBounds + crate::AtRestPolicy + geom_brep::ScalarLanes> S for T {}

/// drum B radius r, its rim vertex at touch, disc direction angle `d` (xz plane, degrees), axis direction d+90*way.
fn tilted<T: S>(r: f64, d: f64, way: f64) -> Body<T> {
    let c = T::from_f64;
    let base = seamless_drum::<T>(r, 1.0, tol());
    // base bottom rim vertex at (r,0,0), disc direction -x (180), axis +z (90): axis = d - 90.
    // want way=-1: axis = d-90 ; way=+1: flip about x axis first: axis = d+90.
    let base = if way > 0.0 {
        placed(&base, &Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), c(core::f64::consts::PI)))
    } else { base };
    let to0 = Affine3::translation(Vec3::new(c(-r), c(0.0), c(0.0)));
    let b = placed(&base, &to0);
    // rotation about y by theta takes x->z negative: angle in xz decreases.
    let turn = (180.0 - d).to_radians();
    let b = placed(&b, &Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), c(turn)));
    placed(&b, &Affine3::translation(Vec3::new(c(1.0), c(0.0), c(1.0))))
}

fn with_part<T: S>(d: f64, way: f64, r: f64) -> (Body<T>, [VertexKey; 2]) {
    let body = joined(seamless_drum::<T>(1.0, 1.0, tol()), &tilted::<T>(r, d, way));
    let at = at_touch(&body, [1.0, 0.0, 1.0]);
    let mut body = body;
    body.vertices[at[1]].point = body.vertices[at[0]].point;
    (body, at)
}

fn ask<T: S>(body: &Body<T>, read: bool) -> (usize, usize, Embedding) {
    let got = crate::census::self_ties(body, &Default::default(), false, band());
    let sides = got.sides.len();
    let mut ties = got.ties;
    if !read { ties.across = Default::default(); }
    let n: usize = ties.across.values().map(Vec::len).sum();
    let mut facts = crate::Geometric::fixture(body).facts().clone();
    facts.keep_record_ties(body, ties, band());
    let of = crate::Geometric::new(body, std::sync::Arc::new(facts));
    let solid = body.solids().map(|(s, _)| s).next().unwrap();
    let faces = body.faces_of_solid(solid).unwrap();
    let v = crate::clearance::embedded_at_rest(&of, faces, Asked::Every, band(), CONTROL).verdict;
    (n, sides, v)
}

fn sweep<T: S>(what: &str, step: usize) {
    let mut bad = vec![];
    for k in (0..24).step_by(step) {
        let d: f64 = 7.0 + 15.0 * k as f64;
        for way in [-1.0f64, 1.0] {
            let lo = if way > 0.0 { d } else { d - 90.0 }.rem_euclid(360.0);
            let apart = lo >= 270.0 || lo <= 90.0;
            let (body, _) = with_part::<T>(d, way, 0.5);
            let (n, sides, on) = ask(&body, true);
            let (_, _, off) = ask(&body, false);
            let e = |v: &Embedding| matches!(v, Embedding::Embedded);
            println!("{what} d={d} way={way} lo={lo} apart={apart} ties={n} sides={sides} on={} off={}",
                short(&on), short(&off));
            if e(&on) && !apart { bad.push((d, way)); }
        }
    }
    assert!(bad.is_empty(), "{what}: embedded though overlapping: {bad:?}");
}
fn short(v: &Embedding) -> String { format!("{v:?}").chars().take(70).collect() }

#[test]
fn r10500_tilt_f64() { sweep::<f64>("f64", 1); }
#[test]
fn r10500_tilt_interval() { sweep::<Interval>("ival", 3); }

/// two cavities in a block at the real gate, one key, no record
fn cavities<T: S>(d: f64, way: f64, one_key: bool) -> Body<T> {
    let mut b = crate::test_support_fixtures::brick::<T>((-4.0, 5.0), (-4.0, 4.0), (-4.0, 5.0), tol());
    b = joined(b, &seamless_drum::<T>(1.0, 1.0, tol()).revert().unwrap());
    b = joined(b, &tilted::<T>(0.5, d, way).revert().unwrap());
    let at = at_touch(&b, [1.0, 0.0, 1.0]);
    if one_key {
        let old = b.vertices[at[1]].point;
        b.vertices[at[1]].point = b.vertices[at[0]].point;
        b.points.remove(old);
    }
    b
}
#[test]
fn r10500_gate_f64() {
    for (d, way) in [(0.0f64, 1.0f64), (7.0, 1.0), (22.0, 1.0), (52.0, -1.0), (82.0, -1.0), (97.0, 1.0), (142.0, 1.0), (180.0, -1.0), (195.0, 1.0), (240.0, 1.0)] {
        let lo = if way > 0.0 { d } else { d - 90.0 }.rem_euclid(360.0);
        let b = cavities::<f64>(d, way, true);
        let t = Instant::now();
        let got = crate::finish(crate::Built::of(b), tol());
        let s = match &got { Ok(_) => "FINISHED".into(), Err(e) => format!("{:?}", e.as_slice()).chars().take(260).collect::<String>() };
        println!("gate d={d} way={way} lo={lo} {:.1}s {s}", t.elapsed().as_secs_f64());
        assert!(got.is_err() || lo >= 270.0 || lo <= 90.0);
    }
}

#[test]
fn r10500_cost() {
    for n in [25usize, 50, 100, 200] {
        let mut b = seamless_drum::<f64>(1.0, 1.0, tol());
        let mut at = vec![];
        for k in 0..n {
            let r = 0.2 + 0.6 * k as f64 / n as f64;
            let p = tilted::<f64>(r, 1.0 + 80.0 * k as f64 / n as f64, 1.0);
            b = joined(b, &p);
        }
        let on: Vec<VertexKey> = b.vertex_points().filter(|(_, p)| (*p - Point3::new(1.0, 0.0, 1.0)).norm() < 1e-9).map(|(v, _)| v).collect();
        for &v in &on { b.vertices[v].point = b.vertices[on[0]].point; }
        at.extend(on);
        let t = Instant::now();
        let kept = ties_across(&b, &[], band());
        println!("one class n={} ties={} {:.3}s", at.len(), kept.values().map(Vec::len).sum::<usize>(), t.elapsed().as_secs_f64());
        let t = Instant::now();
        let r = crate::census::self_ties(&b, &Default::default(), false, band());
        println!("   self_ties whole {:.3}s sides={}", t.elapsed().as_secs_f64(), r.sides.len());
    }
    for m in [50usize, 200, 400] {
        let mut b = seamless_drum::<f64>(1.0, 1.0, tol());
        for k in 0..m {
            let up = Affine3::translation(Vec3::new(5.0 * (k + 1) as f64, 0.0, 0.0));
            b = joined(b, &placed(&seamless_drum::<f64>(1.0, 1.0, tol()), &up));
            b = joined(b, &placed(&tilted::<f64>(0.5, 20.0, 1.0), &up));
        }
        let mut seen: Vec<(Point3<f64>, VertexKey)> = vec![];
        let all: Vec<_> = b.vertex_points().collect();
        for (v, p) in all {
            if let Some(&(_, w)) = seen.iter().find(|(q, _)| (*q - p).norm() < 1e-9) { b.vertices[v].point = b.vertices[w].point; } else { seen.push((p, v)); }
        }
        let t = Instant::now();
        let kept = ties_across(&b, &[], band());
        println!("classes m={m} ties={} {:.3}s", kept.values().map(Vec::len).sum::<usize>(), t.elapsed().as_secs_f64());
        let t = Instant::now();
        let r = crate::census::self_ties(&b, &Default::default(), false, band());
        println!("   self_ties whole {:.3}s", t.elapsed().as_secs_f64());
    }
}

#[test]
fn r10500_sides_of_rows() {
    for (r, outside) in [(1.0, false), (0.5, false), (0.5, true)] {
        let (body, [v, w]) = drums::<f64>(r, outside, [0.0; 3]);
        let mut body = body;
        body.vertices[w].point = body.vertices[v].point;
        let got = crate::census::self_ties(&body, &Default::default(), false, band());
        println!("r={r} outside={outside}: across={} sides={:?}", got.ties.across.values().map(Vec::len).sum::<usize>(), got.sides);
    }
}
