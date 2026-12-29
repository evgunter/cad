//! An edge on a face over a box of heights, against its members: does the box answer, or stop as a sliver, where a member goes another way?
use super::*;
use crate::test_support_fixtures as fx;
use crate::{EdgeKey, VertexKey};
use geom_core::{Interval, Tol, Vec3, k_stats};
use std::collections::BTreeMap;
type Said = (&'static str, Vec<(String, bool, bool)>);
fn logged<R>(work: impl FnOnce() -> R) -> (R, Vec<(String, bool, bool)>) {
    let frame = k_stats::Bracket::open();
    let out = work();
    let left = frame.finish().escalations.iter().map(|e| (format!("{:?}", e.source.predicate), e.source.terminal_sliver, e.source.in_band())).collect();
    (out, left)
}
fn ask<T: crate::props::AtRestPolicy>(body: &Body<T>, geo: &Geo<T>, top: FaceKey, (a, b): ((f64, f64), (f64, f64)), h: [T; 2], band: Band) -> Said {
    let c = geom_core::test_support::fixture::<T>;
    let p0 = Point3::new(c(a.0), c(a.1), c(1.0) + h[0]);
    let p1 = Point3::new(c(b.0), c(b.1), c(1.0) + h[1]);
    let e = EdgeGeo { key: EdgeKey::default(), v0: VertexKey::default(), v1: VertexKey::default(), p0, p1, points: [None; 2], dir: geom_core::UnitVec3::squared((p1 - p0).normalize()), len: (p1 - p0).norm(), f_plus: FaceKey::default(), f_minus: FaceKey::default() };
    let f = planar_face(geo, top).unwrap();
    logged(|| match on_plane(&e, f, band) {
        OnPlane::Whole => "whole", OnPlane::Nowhere => "stale",
        OnPlane::Parted => match rests_in_planar_face(body, &e, f, geo, band, &PairFindings::of(EntityId::Edge(e.key), EntityId::Face(top))) { Ok(Some(_)) => "held", Ok(None) => "stale", Err(_) => "refused" },
    })
}
fn both<T: crate::props::AtRestPolicy>(h: [T; 2], band: Band) -> Said {
    let c = geom_core::test_support::fixture::<T>;
    let e = EdgeGeo { key: EdgeKey::default(), v0: VertexKey::default(), v1: VertexKey::default(), p0: Point3::new(c(0.0), c(0.0), h[0]), p1: Point3::new(c(1.0), c(0.0), h[1]), points: [None; 2], dir: geom_core::UnitVec3::squared((Point3::new(c(1.0), c(0.0), h[1]) - Point3::new(c(0.0), c(0.0), h[0]))), len: c(1.0), f_plus: FaceKey::default(), f_minus: FaceKey::default() };
    let f = FaceGeo { key: FaceKey::default(), origin: Point3::origin(), normal: Vec3::unit_z().map(c), boundary: std::collections::BTreeSet::new(), loops: Vec::new(), polygon: true, walked: Ok(()) };
    logged(|| match on_plane_at_both(&e, &f, [c(0.0), c(1.0)], band) { Ok(true) => "on", Ok(false) => "off", Err(_) => "refused" })
}
fn tally(name: &str, at: String, said: &Said, members: &[&'static str], out: &mut BTreeMap<String, (usize, String)>) {
    let first = said.1.first().map_or("none".to_owned(), |(p, t, b)| format!("{p} terminal={t} in_band={b}"));
    let mut kinds: Vec<_> = members.to_vec(); kinds.sort_unstable(); kinds.dedup();
    let kind = if said.0 != "refused" && said.1.is_empty() && kinds.iter().any(|&m| m != said.0) { "PARTS-SILENT" }
        else if said.1.first().is_some_and(|l| l.1) && kinds.iter().any(|&m| m != "refused") { "SLIVER-BUT-A-MEMBER-ANSWERS" } else { "fine" };
    let entry = out.entry(format!("{name} {kind} box={} first={first} members={kinds:?}", said.0)).or_insert((0, at));
    entry.0 += 1;
}
#[test]
fn rv13_box() {
    let tol = Tol::witness(); let band = Band::linear(tol).unwrap(); let z = band.zero();
    let limits = [-20.0, -9.0, -0.5, 0.0, 0.5, 5.0, 9.0, 20.0].map(|k| k * z);
    let boxes: Vec<(f64, f64)> = (0..8).flat_map(|i| (i..8).map(move |j| (limits[i], limits[j]))).collect();
    let within = |(lo, hi): (f64, f64)| -> Vec<f64> { limits.into_iter().filter(|&x| lo <= x && x <= hi).collect() };
    let iv = |(lo, hi): (f64, f64)| Interval::from_bounds(lo, hi);
    let mut out = BTreeMap::new();
    for &a in &boxes { for &b in &boxes {
        let mut members = vec![]; for x in within(a) { for y in within(b) { members.push(both([x, y], band).0); } }
        tally("on_plane_at_both", format!("{:?} {:?}", (a.0 / z, a.1 / z), (b.0 / z, b.1 / z)), &both([iv(a), iv(b)], band), &members, &mut out);
    } }
    let brick_i = fx::brick::<Interval>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol); let brick_f = fx::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let (gi, gf) = (snapshot(&brick_i), snapshot(&brick_f));
    let tf = fx::face_facing(&brick_f, 1.0); let ti = tf; // built alike, so keyed alike
    // Feet well in, on a side, beside it in band; ends in, out over a side, along the side.
    for (what, from, to) in [("in-in", (0.3, 0.5), (0.7, 0.5)), ("on-in", (0.0, 0.5), (0.4, 0.5)), ("beside-in", (5.0 * z, 0.5), (0.4, 0.5)), ("outside-in", (-5.0 * z, 0.5), (0.4, 0.5)), ("in-out", (0.7, 0.5), (1.1, 0.5)), ("beside-along", (-5.0 * z, 0.3), (0.04, 0.7)), ("short in-out", (1.0 - 30.0 * z, 0.5), (1.0 + 30.0 * z, 0.5)), ("near-corner", (1.0 - 5.0 * z, 0.3), (1.0 - 5.0 * z, 0.7))] {
        let len = f64::hypot(to.0 - from.0, to.1 - from.1);
        // The far end's height: near the plane, or at the slopes where the longest stretch turns (0.2, and 2).
        let far: Vec<(f64, f64)> = boxes.iter().copied().chain([(0.12, 0.3), (0.12, 0.16), (0.21, 0.3), (0.19, 0.21), (1.0, 3.0), (0.15, 2.5), (-0.3, -0.12), (-0.21, -0.19)].map(|(l, h)| (l * len, h * len))).collect();
        for &a in &boxes { for &b in &far {
            let ends = |c: (f64, f64)| { let mut v = within(c); if c.0.abs() > 21.0 * z || c.1.abs() > 21.0 * z || v.is_empty() { v = (0..=8).map(|k| c.0 + (c.1 - c.0) * f64::from(k) / 8.0).collect(); } v };
            let mut members = vec![]; for x in ends(a) { for y in ends(b) { members.push(ask(&brick_f, &gf, tf, (from, to), [x, y], band).0); } }
            tally(what, format!("{:?}z {:?} (over len {:?})", (a.0 / z, a.1 / z), (b.0 / z, b.1 / z), (b.0 / len, b.1 / len)), &ask(&brick_i, &gi, ti, (from, to), [iv(a), iv(b)], band), &members, &mut out);
        } }
    }
    for (k, (n, at)) in out { println!("BOX {n:5} {k} e.g. {at}"); }
}

/// Upright and steep edges that stand well inside the top, on it: the answer and what it leaves, at a point and over a narrow box.
#[test]
fn rv13_upright() {
    let tol = Tol::witness(); let band = Band::linear(tol).unwrap(); let z = band.zero();
    let bi = fx::brick::<Interval>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol); let bf = fx::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let (gi, gf, top) = (snapshot(&bi), snapshot(&bf), fx::face_facing(&bf, 1.0));
    for sine in [1.0_f64, 0.9, 0.7, 0.5, 0.3, 0.25, 0.21, 0.19, 0.1] {
        let (x, h) = (0.4 * (1.0 - sine * sine).max(0.0).sqrt(), 0.4 * sine);
        let at = ((0.3, 0.5), (0.3 + x, 0.5));
        println!("UP sine {sine}: f64 {:?} | point {:?} | box {:?}", ask(&bf, &gf, top, at, [0.0, h], band), ask(&bi, &gi, top, at, [0.0, h].map(|v| Interval::from_bounds(v, v)), band), ask(&bi, &gi, top, at, [(-0.01 * z, 0.01 * z), (h - 1e-4 * h, h + 1e-4 * h)].map(|(a, b)| Interval::from_bounds(a, b)), band));
    }
}
