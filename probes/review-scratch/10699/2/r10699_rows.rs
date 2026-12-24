#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic, warnings)]
use super::across_rows::*;
use super::*;
use crate::rest_facts::{MeetingPart, MeetingTie, RecordTies, SpanTie};
use crate::test_support_fixtures::{arc_cap, seamless_drum};
use geom_core::Affine3;

type B = Body<f64>;

fn curve_of(b: &B, e: EdgeKey) -> (geom::Curve3<f64>, (f64, f64)) {
    let c = b.edge(e).unwrap().certified().unwrap();
    (c.carrier().clone(), c.params())
}
fn foot(b: &B, v: VertexKey, e: EdgeKey) -> f64 {
    let (c, (t0, t1)) = curve_of(b, e);
    c.param_near(b.points[b.vertices[v].point], 0.5 * (t0 + t1)).unwrap()
}
fn meeting(b: &B, e: EdgeKey, t: f64, other: EdgeKey, u: f64) -> MeetingTie<f64> {
    MeetingTie { edges: [e, other], at: curve_of(b, e).0.eval(t), params: [t, u], part: MeetingPart::Crossing }
}
fn full(b: &B, mut t: RecordTies<f64>) -> RecordTies<f64> {
    t.across = ties_across(b, &t.vertices, band());
    t.feet = ties_at_feet(b, &t, band());
    t
}
/// every tie side a face holds: its named piece leaves the tie's point along the ray
fn oracle(what: &str, b: &B, ties: RecordTies<f64>) -> (usize, usize, Vec<String>) {
    let mut facts = crate::Geometric::fixture(b).facts().clone();
    facts.keep_record_ties(b, ties, band());
    let of = crate::Geometric::new(b, std::sync::Arc::new(facts));
    let (mut n, mut bad) = (0, 0);
    let mut out = vec![];
    for (f, bd) in crate::clearance::gate_boundaries(&of).expect("lifts") {
        for s in bd.tie_sides() {
            n += 1;
            let ok = s.leaves.is_some_and(|c| (c - 1.0).abs() < 1e-6);
            if !ok { bad += 1; }
            out.push(format!("{f:?} straight={} leaves={:?} ray=({:.2},{:.2},{:.2}) part=({:.2},{:.2},{:.2}) arm={:.4}", s.straight, s.leaves, s.ray.x, s.ray.y, s.ray.z, s.parting.x, s.parting.y, s.parting.z, s.arm));
        }
    }
    println!("ORACLE {what}: sides {n} bad {bad}");
    for l in &out { println!("   {l}"); }
    (n, bad, out)
}
fn embedded(e: &crate::clearance::Embedding) -> bool { matches!(e, crate::clearance::Embedding::Embedded) }
fn other_edge(b: &B, not: &[EdgeKey]) -> EdgeKey { b.edges.keys().find(|e| !not.contains(e)).unwrap() }

#[test]
fn r10699_oracle_drums() {
    let mut bad = 0;
    for outside in [false, true] {
        let (b, v, rim) = resting::<f64>(0.5, outside, HERE, 2.0);
        let own = side(&b, v).edge;
        let t = foot(&b, v, rim);
        let (n, x, _) = oracle("plain", &b, full(&b, RecordTies { on_edges: vec![(v, rim)], ..Default::default() }));
        assert_eq!(n, 8); bad += x;
        let o = other_edge(&b, &[rim, own]);
        // the rim met on one side, the vertex's own rim cut too, once and twice
        for own_at in [vec![], vec![1.0], vec![1.0, 4.0]] {
            let mut ms = vec![meeting(&b, rim, t + 0.4, o, 1.0)];
            for u in &own_at { ms.push(meeting(&b, own, *u, o, 2.0 + u / 3.0)); }
            let ties = full(&b, RecordTies { on_edges: vec![(v, rim)], meetings: ms, ..Default::default() });
            let (n, x, _) = oracle(&format!("out={outside} own cut {own_at:?}"), &b, ties.clone());
            assert_eq!(n, 8); bad += x;
            // the pairs the ties hold
            let s = b.half_edges[b.edge(rim).unwrap().record().he_plus].start;
            for (p, q) in [(1usize, 0usize), (1, 1)] {
                let pair = (beside(&b, s)[p], beside(&b, v)[q]);
                let got = asked_on(&b, ties.clone(), true, pair);
                println!("ASK out={outside} own {own_at:?} {p}{q}: {}", if embedded(&got) { "Embedded".into() } else { format!("{got:?}").chars().take(200).collect::<String>() });
            }
        }
    }
    assert_eq!(bad, 0);
}

fn prism(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> B {
    crate::test_support::prism_z::<f64>(&[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)], z.0, z.1, tol()).body
}
fn at(b: &B, p: [f64; 3]) -> Vec<VertexKey> {
    b.vertex_points().filter(|&(_, q)| (q - Point3::new(p[0], p[1], p[2])).norm() < 1e-7).map(|(v, _)| v).collect()
}
fn edge_with(b: &B, p: [f64; 3], q: [f64; 3]) -> EdgeKey {
    let (vp, vq) = (at(b, p), at(b, q));
    b.edges.keys().find(|&e| {
        let (x, y) = b.edge_vertices(e).unwrap();
        straight(b, e) && (vp.contains(&x) && vq.contains(&y) || vp.contains(&y) && vq.contains(&x))
    }).unwrap()
}

#[test]
fn r10699_oracle_span() {
    let mut bad = 0;
    let mut turned_seen = vec![];
    for a_first in [true, false] {
        for back in [false, true] {
            let a = prism((0.0, 4.0), (-1.0, 0.0), (0.0, 1.0));
            let bb = prism((1.0, 2.0), (0.0, 1.0), (1.0, 2.0));
            let bb = if back { placed(&bb, &Affine3::rotation_about_axis(Point3::new(1.5, 0.0, 0.0), Vec3::unit_z(), core::f64::consts::PI)) } else { bb };
            let q = core::f64::consts::FRAC_PI_2;
            let cap = placed(&seamless_drum::<f64>(1.5, 1.0, tol()), &Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), q));
            let cap = placed(&cap, &Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), q));
            let cap = placed(&cap, &Affine3::translation(Vec3::new(1.0, 0.0, 2.5)));
            let body = if a_first { joined(joined(a, &bb), &cap) } else { joined(joined(bb, &a), &cap) };
            let ea = edge_with(&body, [0.0, 0.0, 1.0], [4.0, 0.0, 1.0]);
            let eb = edge_with(&body, [1.0, 0.0, 1.0], [2.0, 0.0, 1.0]);
            let touch = at(&body, [1.0, 0.0, 1.0]);
            assert_eq!(touch.len(), 2, "{touch:?}");
            let (eb0, eb1) = body.edge_vertices(eb).unwrap();
            let v = *touch.iter().find(|v| [eb0, eb1].contains(v)).unwrap();
            let far = if v == eb0 { eb1 } else { eb0 };
            let cv = *touch.iter().find(|&&w| w != v).unwrap();
            let same = { let (ca, sa) = curve_of(&body, ea); let (cb, sb) = curve_of(&body, eb);
                (ca.eval(sa.1).x - ca.eval(sa.0).x) * (cb.eval(sb.1).x - cb.eval(sb.0).x) > 0.0 };
            turned_seen.push((ea < eb, same));
            for (how, ties) in [
                ("pair", RecordTies { vertices: vec![[v, cv]], on_edges: vec![(v, ea), (far, ea)], spans: vec![SpanTie { edges: [ea, eb], ends: [v, far] }], ..Default::default() }),
                ("both rest", RecordTies { vertices: vec![[v, cv]], on_edges: vec![(v, ea), (cv, ea), (far, ea)], spans: vec![SpanTie { edges: [ea, eb], ends: [v, far] }], ..Default::default() }),
            ] {
                let ties = full(&body, ties);
                println!("feet {:?}", ties.feet.iter().map(|f| (f.tie.edges(), f.inside, f.tie.from_start(), f.tie.arm().length())).collect::<Vec<_>>());
                let (n, x, _) = oracle(&format!("span a_first={a_first} back={back} {how}"), &body, ties);
                assert!(n > 0); bad += x;
            }
        }
    }
    println!("(ea<eb, same way): {turned_seen:?}");
    assert_eq!(bad, 0);
}
#[allow(non_snake_case)]
fn Curve3Circle() -> geom::Curve3<f64> {
    // leaves (1,0,1) along +x, bending down-and-out in y=0 (into z<1)
    geom::Curve3::circle(Point3::new(1.0, 0.0, 2.5), Vec3::new(0.0, -1.0, 0.0), geom_core::Size::fixture(1.5), Vec3::new(0.0, 0.0, -1.0))
}

#[test]
fn r10699_mirror() {
    let (body, v, rim) = resting::<f64>(0.5, false, [0.0; 3], 2.0);
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 2.0);
    let to = Affine3::translation(Vec3::new(-1.0, 0.0, 1.0));
    let wide = seamless_drum::<f64>(2.0, 1.0, tol());
    let before: Vec<VertexKey> = body.vertices.keys().collect();
    let body = joined(body, &placed(&placed(&wide, &turn), &to));
    let s = body.vertex_points().find(|&(w, p)| !before.contains(&w) && about(p.z, 1.0)).unwrap().0;
    let on = [(v, rim), (v, side(&body, s).edge)];
    let mut held = crate::Geometric::fixture(&body).facts().clone();
    held.keep_record_ties(&body, at_rest_on(&body, &on, true), band());
    let mirror = crate::Reflection::across(Point3::new(0.1, 0.2, 0.3), Vec3::new(2.0, -1.0, 0.5), tol()).unwrap();
    let m1 = crate::mirror_body(&body, &mirror, tol()).unwrap();
    let h1 = held.moved(&body, &mirror.to_affine(), true).unwrap();
    let m2 = crate::mirror_body(&m1, &mirror, tol()).unwrap();
    let h2 = h1.moved(&m1, &mirror.to_affine(), true).unwrap();
    for (what, b, h) in [("0", &body, &held), ("1", &m1, &h1), ("2", &m2, &h2)] {
        let read = feet(b, &on);
        let moved = &h.record_ties().feet;
        println!("mirror {what}: {:?}", moved.iter().map(|f| f.inside).collect::<Vec<_>>());
        assert_eq!((read.len(), moved.len()), (6, 6));
        for f in moved {
            assert!(read.iter().any(|t| {
                let (o, w) = if t.tie.edges() == f.tie.edges() { ([0, 1], 1.0) } else { ([1, 0], -1.0) };
                o.map(|k| t.tie.edges()[k]) == f.tie.edges() && o.map(|k| t.inside[k]) == f.inside
                    && o.map(|k| t.tie.from_start()[k]) == f.tie.from_start() && o.map(|k| t.tie.sides()[k]) == f.tie.sides()
                    && (t.tie.ray() - f.tie.ray()).norm() < 1e-9 && (t.tie.parting() * w - f.tie.parting()).norm() < 1e-9
                    && (t.tie.parting_dir() * w - f.tie.parting_dir()).norm() < 1e-9
            }), "{what} {f:?}");
        }
        for (which, ties) in [("no feet", at_rest_on(b, &on, false)), ("read feet", at_rest_on(b, &on, true)), ("moved feet", h.record_ties().clone())] {
            lift(&format!("mirror {what}: {which}"), b, ties);
        }
    }
}

/// How far a certified pair may cross: the unit wall and the floor of the drum within it.
#[test]
fn r10699_concession() {
    let (z, k) = (band().zero(), band().escalate());
    println!("zero {z:e} escalate {k:e}");
    let mut most = 0.0f64;
    for g in [0.02, 0.05, 0.1, 0.2] {
        for off_x in [0.9, 0.99] {
        for short in [true] {
            // along the rim by d, and across by off_x of what the band leaves
            let d = (2.0 * g * z).sqrt();
            let x = off_x * z * (1.0 - g).max(0.0);
            let (b, v, rim) = resting::<f64>(0.5, false, [x, d, -0.0], 2.0);
            let own = side(&b, v).edge;
            let t = foot(&b, v, rim);
            let o = other_edge(&b, &[rim, own]);
            let lo = (2.0 * (k + z)).sqrt();
            let hi = if d > 0.0 { k / d } else { 0.3 };
            let l = if d > 0.0 { 0.5 * (lo + hi.min(1.0)) } else { 0.1 };
            let ms = if short { vec![meeting(&b, rim, t + l, o, 1.0), meeting(&b, rim, t - l, o, 2.0)] } else { vec![] };
            let ties = full(&b, RecordTies { on_edges: vec![(v, rim)], meetings: ms, ..Default::default() });
            let n = ties.feet.len();
            let s = b.half_edges[b.edge(rim).unwrap().record().he_plus].start;
            let pair = (beside(&b, s)[1], beside(&b, v)[0]);
            let got = asked_on(&b, ties, n > 0, pair);
            let cx = 0.5 + x;
            let cross = ((cx * cx + d * d).sqrt() - 0.5) / z; // = |c| + r - 1
            let e = embedded(&got);
            if e { most = most.max(cross); }
            println!("g={g} x={off_x} short={short} l={l:.3e} (lo {lo:.3e} hi {hi:.3e}) ties {n} cross {cross:.3} eps embedded {e} {}", if e { String::new() } else { format!("{got:?}").chars().take(160).collect() });
        }}
    }
    println!("MOST certified crossing {most:.3} eps");
}

/// pairs that really overlap, a foot tie kept: none certified
#[test]
fn r10699_overlaps() {
    for (what, r, outside, p, q) in [
        ("top and floor", 0.5, false, 0usize, 0usize),
        ("wall and wider floor", 1.5, false, 1, 0),
        ("top and wider floor", 1.5, false, 0, 0),
    ] {
        let (b, v, rim) = resting::<f64>(r, outside, HERE, 2.0);
        let ties = at_rest_on(&b, &[(v, rim)], true);
        let n = ties.feet.len();
        let s = b.half_edges[b.edge(rim).unwrap().record().he_plus].start;
        let got = asked_on(&b, ties, false, (beside(&b, s)[p], beside(&b, v)[q]));
        println!("OVERLAP {what}: ties {n} embedded {}", embedded(&got));
        assert!(!embedded(&got));
    }
}

/// whether every face lifts, and its ties' ends
fn lift(what: &str, b: &B, ties: RecordTies<f64>) {
    let mut facts = crate::Geometric::fixture(b).facts().clone();
    facts.keep_record_ties(b, ties, band());
    let of = crate::Geometric::new(b, std::sync::Arc::new(facts));
    match crate::clearance::gate_boundaries(&of) {
        Err(e) => println!("LIFT {what}: {e:?}"),
        Ok(all) => {
            let sides: Vec<_> = all.iter().flat_map(|(_, b)| b.tie_sides()).collect();
            let bad = sides.iter().filter(|s| !s.leaves.is_some_and(|c| (c - 1.0).abs() < 1e-6)).count();
            println!("LIFT {what}: lifts, sides {} bad {bad}", sides.len());
        }
    }
}
#[test]
fn r10699_mirror_one_rim() {
    for (what, skew) in [("skew", Vec3::new(2.0, -1.0, 0.5)), ("x", Vec3::unit_x()), ("z", Vec3::unit_z())] {
        let (body, v, rim) = resting::<f64>(0.5, false, HERE, 2.0);
        let m = crate::Reflection::across(Point3::new(0.1, 0.2, 0.3), skew, tol()).unwrap();
        let image = crate::mirror_body(&body, &m, tol()).unwrap();
        let mut held = crate::Geometric::fixture(&body).facts().clone();
        held.keep_record_ties(&body, at_rest_on(&body, &[(v, rim)], true), band());
        let moved = held.moved(&body, &m.to_affine(), true).unwrap().record_ties().clone();
        lift(&format!("one {what} no feet"), &image, at_rest_on(&image, &[(v, rim)], false));
        lift(&format!("one {what} moved"), &image, moved.clone());
        let s = image.half_edges[image.edge(rim).unwrap().record().he_plus].start;
        let got = asked_on(&image, moved, false, (beside(&image, s)[1], beside(&image, v)[0]));
        println!("ASK mirrored {what}: {}", format!("{got:?}").chars().take(200).collect::<String>());
    }
}
