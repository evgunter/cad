//! Review probe, never merged: an oracle for [`super::pinch`]'s arcs that uses
//! neither `arcs` nor `first_back`, a trace of each vertex pair's crossings,
//! and mutants that `PINCH_MUTANT` switches on.
#![allow(missing_docs, clippy::all, clippy::pedantic)]
use crate::body::Body;
use crate::entity::{EntityId, FaceKey, LoopBoundary, VertexKey};
use geom_core::{Decide, Point3, Vec3};
use std::cell::RefCell;

pub fn mutant() -> u32 {
    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::var("PINCH_MUTANT").ok().and_then(|v| v.parse().ok()).unwrap_or(0))
}
std::thread_local! {
    pub static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}
pub fn say(s: String) {
    LOG.with(|l| l.borrow_mut().push(s));
}
pub fn take() -> Vec<String> {
    LOG.with(|l| std::mem::take(&mut *l.borrow_mut()))
}

pub(super) fn v<T: Decide>(x: Vec3<T>) -> [f64; 3] {
    x.to_array().map(|c| c.middle().unwrap_or(f64::NAN))
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub(super) fn pair<T: Decide>(
    (a, b): (VertexKey, VertexKey),
    at: Point3<T>,
    surviving: usize,
    between: usize,
    kept: usize,
    ends: [Option<[VertexKey; 2]>; 2],
) {
    let at = at.to_array().map(|c| format!("{:.4}", c.middle().unwrap_or(f64::NAN))).join(",");
    say(format!("PAIR {a:?} {b:?} at={at} n={surviving} between={between}/{kept} pinched={}{}", u8::from(ends[0].is_some()), u8::from(ends[1].is_some())));
}

/// The face's directions by its loops as a whole, against `read`'s arcs, or
/// against the corners each by itself where `read` gave none.
pub(super) fn face<T: Decide>(
    body: &Body<T>,
    key: FaceKey,
    (p, m): (Point3<T>, Vec3<T>),
    corners: &[[Vec3<T>; 2]],
    vertices: &[VertexKey],
    read: Result<Option<Vec<([usize; 2], Option<bool>)>>, String>,
    missing: usize,
) {
    use core::f64::consts::TAU;
    let o = p.to_array().map(|c| c.middle().unwrap_or(f64::NAN));
    let m = v(m);
    let t = if m[0].abs() < 0.6 { [1., 0., 0.] } else { [0., 1., 0.] };
    let u = cross(m, t);
    let l = dot(u, u).sqrt();
    let u = u.map(|c| c / l);
    let w = cross(m, u);
    // The face's boundary about the point: each edge as a fine chain, near
    // the point at a stretch far under the circle's radius.
    let mut chains: Vec<Vec<[f64; 2]>> = Vec::new();
    let Some(face) = body.faces.get(key) else { return };
    let mut flat = true;
    for l in core::iter::once(face.outer).chain(face.rings.iter().copied()) {
        let LoopBoundary::Cycle { first } = body.loops[l].boundary else { continue };
        for he in body.loop_walk(first).closed("loop", first) {
            let e = body.linked_edge(body.half_edges[he].edge, EntityId::HalfEdge(he), "edge");
            let Some(g) = e.certified() else { continue };
            let (t0, t1) = g.params();
            let line = matches!(g.carrier(), geom::Curve3::Line(_));
            let n = if line { 1 } else { 20_000 };
            chains.push(
                (0..=n)
                    .map(|k| {
                        let s = f64::from(k) / f64::from(n);
                        let q = g.carrier().eval(t0 + (t1 - t0) * T::from_f64(s)).to_array().map(|c| c.middle().unwrap_or(f64::NAN));
                        let d = [q[0] - o[0], q[1] - o[1], q[2] - o[2]];
                        flat &= dot(d, m).abs() < 1e-7;
                        [dot(d, u), dot(d, w)]
                    })
                    .collect(),
            );
        }
    }
    let angle = |d: Vec3<T>| {
        let d = v(d);
        dot(d, w).atan2(dot(d, u))
    };
    let horns = match &read {
        Ok(Some(arcs)) => arcs.iter().filter(|a| a.1 == Some(true)).count(),
        _ => 0,
    };
    let held: Vec<[f64; 2]> = match &read {
        Ok(Some(arcs)) => arcs.iter().filter(|a| a.1 != Some(true)).map(|&([out, back], _)| [angle(corners[out][0]), angle(corners[back][1])]).collect(),
        _ => corners.iter().map(|c| [angle(c[0]), angle(c[1])]).collect(),
    };
    let what = match &read {
        Ok(Some(_)) => "ARCS".to_string(),
        Ok(None) => "OWN".to_string(),
        Err(why) => format!("UNREAD {why}"),
    };
    let distinct: std::collections::BTreeSet<_> = vertices.iter().collect();
    let head = format!("{what} horns={horns} passes={} vertices={} missing={missing}", corners.len(), distinct.len());
    if !flat {
        say(format!("{head} oracle=curved-face"));
        return;
    }
    let r = 1e-3;
    let ends: Vec<f64> = corners.iter().flatten().map(|&d| angle(d)).collect();
    let (mut off, mut asked, mut twice) = (0, 0, 0);
    for k in 0..720 {
        let a = (f64::from(k) + 0.37) * TAU / 720.;
        let near = |x: f64| { let d = (a - x).rem_euclid(TAU); d.min(TAU - d) < 0.01 };
        if ends.iter().any(|&e| near(e)) { continue; }
        let q = [r * a.cos(), r * a.sin()];
        let mut odd = false;
        for c in &chains {
            for s in c.windows(2) {
                let ([x0, y0], [x1, y1]) = (s[0], s[1]);
                if (y0 > q[1]) != (y1 > q[1]) && q[0] < x0 + (q[1] - y0) * (x1 - x0) / (y1 - y0) { odd = !odd; }
            }
        }
        asked += 1;
        let covers = held.iter().filter(|[s, e]| {
            let width = (e - s).rem_euclid(TAU);
            let width = if width < 1e-9 || TAU - width < 1e-9 { TAU } else { width };
            (a - s).rem_euclid(TAU) < width
        }).count();
        off += u32::from((covers > 0) != odd);
        twice += u32::from(covers > 1);
    }
    say(format!("{head} oracle={} off={off}/{asked} covered_twice={twice}", if off == 0 && twice == 0 { "agrees" } else { "DIFFERS" }));
}
