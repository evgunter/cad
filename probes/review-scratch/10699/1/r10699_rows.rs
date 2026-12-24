use super::*;
use crate::rest_facts::{RecordTies, SpanTie};
use core::f64::consts::PI;

fn z(a: f64) -> Affine3<f64> {
    Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), a)
}
fn mv(x: f64, y: f64, h: f64) -> Affine3<f64> {
    Affine3::translation(Vec3::new(x, y, h))
}
/// A drum of radius r, its bottom rim's centre at c, its vertex at angle `a`.
fn drum(r: f64, h: f64, c: [f64; 3], a: f64) -> Body<f64> {
    placed(&placed(&seamless_drum::<f64>(r, h, tol()), &z(a)), &mv(c[0], c[1], c[2]))
}
/// parts joined, with each part's own vertices.
fn stack(parts: Vec<Body<f64>>) -> (Body<f64>, Vec<Vec<VertexKey>>) {
    let mut it = parts.into_iter();
    let mut body = it.next().unwrap();
    let mut own = vec![body.vertices.keys().collect::<Vec<_>>()];
    for p in it {
        let seen: Vec<VertexKey> = body.vertices.keys().collect();
        body = joined(body, &p);
        own.push(body.vertices.keys().filter(|v| !seen.contains(v)).collect());
    }
    (body, own)
}
fn v_at(body: &Body<f64>, own: &[VertexKey], p: [f64; 3]) -> VertexKey {
    let mut got = body.vertex_points().filter(|(v, q)| own.contains(v) && (*q - Point3::from_array(p)).norm() < 1e-4);
    let v = got.next().unwrap_or_else(|| panic!("none at {p:?}")).0;
    assert!(got.next().is_none());
    v
}
fn with(body: &Body<f64>, mut t: RecordTies<f64>) -> RecordTies<f64> {
    t.across = ties_across(body, &t.vertices, band());
    t.feet = ties_at_feet(body, &t, band());
    t
}
fn oracle(what: &str, body: &Body<f64>, t: &RecordTies<f64>) {
    let run = |what: &str, body: &Body<f64>, f: crate::Tier3Facts<f64>| {
        let of = crate::Geometric::new(body, std::sync::Arc::new(f));
        let all = crate::clearance::gate_boundaries(&of).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let got = crate::injective::r10699_oracle(&all);
        println!("ORACLE {what}: feet {} -> {got:?}", t.feet.len());
        got
    };
    let mut f = crate::Geometric::fixture(body).facts().clone();
    f.keep_record_ties(body, t.clone(), band());
    let mut bad = vec![run(what, body, f.clone())];
    let turn = Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.5), Vec3::new(1.0, 2.0, 3.0).normalize(), 0.7);
    bad.push(run(&format!("{what} turned"), &placed(body, &turn), f.turned(&turn)));
    let m = crate::Reflection::across(Point3::new(0.1, 0.2, 0.3), Vec3::new(2.0, -1.0, 0.5), tol()).unwrap();
    let mut img = crate::mirror_body(body, &m, tol()).unwrap();
    assert!(crate::finish::complete_in_place(&mut img, tol()).unwrap().is_empty());
    let g = f.moved(body, &m.to_affine(), true).unwrap();
    bad.push(run(&format!("{what} mirrored"), &img, g.clone()));
    let mut back = crate::mirror_body(&img, &m, tol()).unwrap();
    assert!(crate::finish::complete_in_place(&mut back, tol()).unwrap().is_empty());
    bad.push(run(&format!("{what} mirrored twice"), &back, g.moved(&img, &m.to_affine(), true).unwrap()));
    for b in bad { b.unwrap_or_else(|e| panic!("{what}: {e}")); }
}
fn emb(e: &crate::clearance::Embedding) -> bool { matches!(e, crate::clearance::Embedding::Embedded) }
fn short(e: &crate::clearance::Embedding) -> String { format!("{e:?}").chars().take(230).collect() }

/// Both rims cut: the resting drum's own rim holds a third drum's vertex.
fn both_cut(phi: f64, turn: f64) -> (Body<f64>, [VertexKey; 3], RecordTies<f64>) {
    let (body, own) = stack(vec![
        drum(1.0, 1.0, [0.0; 3], turn),
        drum(0.5, 1.0, [0.5, 0.0, 1.0], 0.0),
        drum(0.2, 1.0, [0.5 + 0.3 * phi.cos(), 0.3 * phi.sin(), 1.0], phi),
    ]);
    let u = v_at(&body, &own[0], [turn.cos(), turn.sin(), 1.0]);
    let v = v_at(&body, &own[1], [1.0, 0.0, 1.0]);
    let w = v_at(&body, &own[2], [0.5 + 0.5 * phi.cos(), 0.5 * phi.sin(), 1.0]);
    let t = with(&body, RecordTies { on_edges: vec![(v, side(&body, u).edge), (w, side(&body, v).edge)], ..Default::default() });
    (body, [u, v, w], t)
}

#[test]
fn r10699_oracle_both_cut() {
    for (phi, turn) in [(2.0, 2.0), (-0.7, -2.5), (3.0, 0.4)] {
        let (b, _, t) = both_cut(phi, turn);
        assert!(!t.feet.is_empty());
        oracle(&format!("both cut {phi} {turn}"), &b, &t);
    }
}

#[test]
fn r10699_ask_both_cut() {
    let (b, [u, v, _], t) = both_cut(2.0, 2.0);
    let pair = (beside(&b, u)[1], beside(&b, v)[0]);
    let got = asked_on(&b, t, true, pair);
    println!("ASK both cut: {}", short(&got));
    assert!(emb(&got));
}

/// Three rims at one point, the vertex the small one's: A under, B in, C out.
fn three() -> (Body<f64>, [VertexKey; 3], RecordTies<f64>) {
    let (body, own) = stack(vec![
        drum(1.0, 1.0, [0.0; 3], 2.0),
        drum(0.5, 1.0, [0.5, 0.0, 1.0], 0.0),
        drum(2.0, 1.0, [3.0, 0.0, 1.0], 1.0),
    ]);
    let u = v_at(&body, &own[0], [2f64.cos(), 2f64.sin(), 1.0]);
    let v = v_at(&body, &own[1], [1.0, 0.0, 1.0]);
    let w = v_at(&body, &own[2], [3.0 + 2.0 * 1f64.cos(), 2.0 * 1f64.sin(), 1.0]);
    let t = with(&body, RecordTies { on_edges: vec![(v, side(&body, u).edge), (v, side(&body, w).edge)], ..Default::default() });
    (body, [u, v, w], t)
}
#[test]
fn r10699_oracle_three() { let (b, _, t) = three(); oracle("three", &b, &t); }
#[test]
fn r10699_ask_three() {
    let (b, [u, _, w], t) = three();
    let (a, c) = (beside(&b, u), beside(&b, w));
    let mut ok = true;
    for (what, p) in [("wall floor", (a[1], c[0])), ("wall wall", (a[1], c[1])), ("top wall", (a[0], c[1]))] {
        let got = asked_on(&b, t.clone(), true, p);
        println!("ASK three {what}: {}", short(&got));
        ok &= emb(&got);
    }
    assert!(ok);
}

/// A class of two vertices, one resting inside the rim, the other tied to it.
#[test]
fn r10699_oracle_class() {
    let (body, own) = stack(vec![
        drum(1.0, 1.0, [0.0; 3], 2.0),
        drum(0.5, 1.0, [0.5, 0.0, 1.0], 0.0),
        drum(0.25, 1.0, [0.75, 0.0, 1.0], 0.0),
    ]);
    let u = v_at(&body, &own[0], [2f64.cos(), 2f64.sin(), 1.0]);
    let v = v_at(&body, &own[1], [1.0, 0.0, 1.0]);
    let w = v_at(&body, &own[2], [1.0, 0.0, 1.0]);
    let rim = side(&body, u).edge;
    for on in [vec![(v, rim)], vec![(w, rim)], vec![(v, rim), (w, rim)]] {
        let t = with(&body, RecordTies { vertices: vec![[v, w]], on_edges: on.clone(), ..Default::default() });
        assert_eq!(t.feet.len(), 4);
        oracle(&format!("class {on:?}"), &body, &t);
        for (x, y) in [(u, v), (u, w)] {
            let got = asked_on(&body, t.clone(), true, (beside(&body, x)[1], beside(&body, y)[0]));
            println!("ASK class: {}", short(&got));
            assert!(emb(&got));
        }
    }
}

/// Two bricks tied along a span, a drum's rim tangent at each end of it.
#[test]
fn r10699_oracle_span() {
    for (flip, dup) in [(false, false), (true, false), (false, true), (true, true)] {
        let a = crate::test_support_fixtures::brick::<f64>((0.0, 3.0), (0.0, 1.0), (0.0, 1.0), tol());
        let b = crate::test_support_fixtures::brick::<f64>((0.0, 3.0), (0.0, 1.0), (0.0, 1.0), tol());
        // B: x in [1, 4], y in [1, 2], z in [1, 2]; or the same box turned half about x+... so its edge runs back.
        let b = if flip {
            let half = Affine3::rotation_about_axis(Point3::new(1.5, 0.5, 0.0), Vec3::unit_z(), PI);
            placed(&placed(&b, &half), &mv(1.0, 1.0, 1.0))
        } else { placed(&b, &mv(1.0, 1.0, 1.0)) };
        let (first, second) = if dup { (b, a) } else { (a, b) };
        let (body, own) = stack(vec![first, second,
            drum(0.25, 1.0, [1.0, 0.75, 1.0], PI / 2.0),
            drum(0.25, 1.0, [3.0, 0.75, 1.0], PI / 2.0)]);
        let (oa, ob) = if dup { (&own[1], &own[0]) } else { (&own[0], &own[1]) };
        let (a0, a1) = (v_at(&body, oa, [0.0, 1.0, 1.0]), v_at(&body, oa, [3.0, 1.0, 1.0]));
        let (b0, b1) = (v_at(&body, ob, [1.0, 1.0, 1.0]), v_at(&body, ob, [4.0, 1.0, 1.0]));
        let edge = |x: VertexKey, y: VertexKey| body.edges.keys().find(|&e| {
            let (p, q) = body.edge_vertices(e).unwrap(); (p, q) == (x, y) || (p, q) == (y, x) }).unwrap();
        let (ea, eb) = (edge(a0, a1), edge(b0, b1));
        let (d, e) = (v_at(&body, &own[2], [1.0, 1.0, 1.0]), v_at(&body, &own[3], [3.0, 1.0, 1.0]));
        let t = with(&body, RecordTies {
            vertices: vec![[d, b0], [e, a1]],
            on_edges: vec![(b0, ea), (a1, eb)],
            spans: vec![SpanTie { edges: [ea, eb], ends: [b0, a1] }],
            ..Default::default() });
        println!("SPAN flip {flip} dup {dup}: starts {:?}", (body.edge_vertices(ea).unwrap().0 == a0, body.edge_vertices(eb).unwrap().0 == b0));
        for f in &t.feet { println!("  foot at {:?} edges {:?} inside {:?} from {:?} arm {:?}", f.at, f.tie.edges(), f.inside, f.tie.from_start(), f.tie.arm().length()); }
        oracle(&format!("span {flip} {dup}"), &body, &t);
    }
}

/// The unit rim's own vertex tied to one drum's, another resting elsewhere on it.
#[test]
fn r10699_a_tie_at_a_cut_rims_own_vertex() {
    let (body, own) = stack(vec![
        drum(1.0, 1.0, [0.0; 3], 0.0),
        drum(0.4, 1.0, [0.6, 0.0, 1.0], 0.0),
        drum(0.4, 1.0, [-0.6, 0.0, 1.0], PI),
    ]);
    let u = v_at(&body, &own[0], [1.0, 0.0, 1.0]);
    let v = v_at(&body, &own[1], [1.0, 0.0, 1.0]);
    let w = v_at(&body, &own[2], [-1.0, 0.0, 1.0]);
    let pair = (beside(&body, u)[1], beside(&body, v)[0]);
    let other = (beside(&body, u)[1], beside(&body, w)[0]);
    for on in [vec![], vec![(w, side(&body, u).edge)]] {
        let t = with(&body, RecordTies { vertices: vec![[u, v]], on_edges: on.clone(), ..Default::default() });
        let got = asked_on(&body, t.clone(), false, pair);
        println!("CUTRIM cuts {}: at own vertex: {}", on.len(), short(&got));
        if !on.is_empty() {
            println!("CUTRIM at the foot: {}", short(&asked_on(&body, t.clone(), true, other)));
            let mut f = crate::Geometric::fixture(&body).facts().clone();
            f.keep_record_ties(&body, t, band());
            let of = crate::Geometric::new(&body, std::sync::Arc::new(f));
            println!("CUTRIM oracle {:?}", crate::injective::r10699_oracle(&crate::clearance::gate_boundaries(&of).unwrap()));
        }
    }
}

/// How far a drum's floor goes through the unit wall: over its floor's points,
/// the most of min(past the wall, below the top rim); and past the wall alone.
fn depth(r: f64, map: &Affine3<f64>) -> (f64, f64) {
    let e = band().zero();
    let (mut both, mut out) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for i in -4000..=4000i32 {
        let s = f64::from(i) / 4000.0 * 40.0 * e.sqrt();
        let a = s / r;
        // exact chord forms near the touch
        for k in 0..=0 {
            let _ = k;
            let p = map.transform_point(Point3::new(1.0 - 2.0 * r * (a / 2.0).sin().powi(2), r * a.sin(), 1.0));
            // rho-1 stably
            let rho = ((p.x - 1.0) * (p.x + 1.0) + p.y * p.y) / 2.0;
            both = both.max(rho.min(1.0 - p.z));
            out = out.max(rho);
        }
    }
    (both / e, out / e)
}

#[test]
fn r10699_conceded() {
    let e = band().zero();
    println!("BAND zero {:e} escalate {:e}", e, band().escalate());
    let touch = Point3::new(1.0, 0.0, 1.0);
    for r in [0.5, 0.9] {
        let kr = 1.0 / r - 1.0;
        for (gx, gz) in [(0.0, 0.0), (0.9, 0.0), (-0.9, 0.0), (0.0, -0.9), (0.0, 0.9), (0.63, -0.63), (0.63, 0.0)] {
            for d in [0.0, 0.5, 0.95, 1.05] {
                // turned in the plane about the touch: depth theta^2 / (2 kr) = d eps
                let th = (2.0 * kr * d * e).sqrt();
                let lean = Affine3::rotation_about_axis(touch, Vec3::unit_z(), th);
                let map = Affine3::translation(Vec3::new(gx * e, 0.0, gz * e)) * lean;
                let part = placed(&drum(r, 1.0, [1.0 - r, 0.0, 1.0], 0.0), &map);
                let mut verdicts = vec![];
                for turn in [2.0, 0.0] {
                    let (body, own) = stack(vec![drum(1.0, 1.0, [0.0; 3], turn), part.clone()]);
                    let u = v_at(&body, &own[0], [f64::cos(turn), f64::sin(turn), 1.0]);
                    let v = v_at(&body, &own[1], [1.0, 0.0, 1.0]);
                    let t = if turn == 0.0 { RecordTies { vertices: vec![[u, v]], ..Default::default() } }
                        else { RecordTies { on_edges: vec![(v, side(&body, u).edge)], ..Default::default() } };
                    let t = with(&body, t);
                    let kept = t.feet.len() + t.across.values().map(Vec::len).sum::<usize>();
                    let got = asked_on(&body, t, false, (beside(&body, u)[1], beside(&body, v)[0]));
                    verdicts.push((if turn == 0.0 { "across" } else { "foot" }, kept, emb(&got)));
                }
                println!("CONCEDED r {r} off ({gx},{gz}) lean depth {d}: {verdicts:?} floor past the wall below its top, past it: {:.3?} eps", depth(r, &map));
            }
        }
    }
}

/// Leans of every kind: is anything embedded that goes through past the two distances?
#[test]
fn r10699_fuzz() {
    let e = band().zero();
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut rnd = |lo: f64, hi: f64| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; lo + (hi - lo) * (x >> 11) as f64 / (1u64 << 53) as f64 };
    let touch = Point3::new(1.0, 0.0, 1.0);
    let (mut emb_n, mut worst) = (0, 0.0f64);
    for n in 0..90 {
        let r = rnd(0.3, 0.7);
        let alpha = if n % 3 == 0 { 0.0 } else { rnd(-0.8, 0.8) };
        let th = rnd(-1.0, 1.0) * band().escalate();
        let roll = if n % 2 == 0 { 0.0 } else { rnd(-1.0, 1.0) * band().escalate() };
        let rot = |a: Vec3<f64>, t: f64| Affine3::rotation_about_axis(touch, a, t);
        let off = Vec3::new(rnd(-0.7, 0.7) * e, rnd(-2.0, 2.0) * e, rnd(-0.7, 0.7) * e);
        let map = Affine3::translation(off) * rot(Vec3::unit_z(), th) * rot(Vec3::unit_x(), roll) * rot(Vec3::unit_y(), alpha);
        let turn = rnd(0.5, 5.5);
        let (body, own) = stack(vec![drum(1.0, 1.0, [0.0; 3], turn), placed(&drum(r, 1.0, [1.0 - r, 0.0, 1.0], 0.0), &map)]);
        let u = v_at(&body, &own[0], [turn.cos(), turn.sin(), 1.0]);
        let v = v_at(&body, &own[1], [1.0, 0.0, 1.0]);
        let t = with(&body, RecordTies { on_edges: vec![(v, side(&body, u).edge)], ..Default::default() });
        let kept = t.feet.len();
        let got = asked_on(&body, t, false, (beside(&body, u)[1], beside(&body, v)[0]));
        let d = depth(r, &map);
        if emb(&got) { emb_n += 1; worst = worst.max(d.0); }
        println!("FUZZ {n} r {r:.2} alpha {alpha:.2} th {th:.1e} roll {roll:.1e}: kept {kept} embedded {} depth {:.2?}", emb(&got), d);
    }
    println!("FUZZ embedded {emb_n}, worst depth {worst:.3} eps");
}

/// A cut edge's ways through the question where a second foot, or the edge's own end, is near.
#[test]
fn r10699_ask_twice_cut() {
    for a in [0.05, 0.4] {
        let (body, own) = stack(vec![
            drum(1.0, 1.0, [0.0; 3], 2.0),
            drum(0.5, 1.0, [0.5, 0.0, 1.0], 0.0),
            drum(0.25, 1.0, [0.75 * f64::cos(a), 0.75 * f64::sin(a), 1.0], a),
        ]);
        let u = v_at(&body, &own[0], [2f64.cos(), 2f64.sin(), 1.0]);
        let v = v_at(&body, &own[1], [1.0, 0.0, 1.0]);
        let w = v_at(&body, &own[2], [a.cos(), a.sin(), 1.0]);
        let rim = side(&body, u).edge;
        let t = with(&body, RecordTies { on_edges: vec![(v, rim), (w, rim)], ..Default::default() });
        assert_eq!(t.feet.len(), 4);
        oracle(&format!("twice cut {a}"), &body, &t);
        for x in [v, w] {
            let got = asked_on(&body, t.clone(), true, (beside(&body, u)[1], beside(&body, x)[0]));
            println!("ASK twice cut {a}: {}", short(&got));
            assert!(emb(&got));
        }
    }
}

/// The foot reading against the reading at a vertex: one body, the rim's own vertex at the
/// touch or away from it, the answers beside each other.
#[test]
fn r10699_foot_as_vertex() {
    for (r, outside) in [(0.5, false), (0.35, true), (0.6, false)] {
        for a in [0.0, 0.6, -0.6] {
            let lean = Affine3::rotation_about_axis(Point3::new(1.0, 0.0, 1.0), Vec3::unit_y(), a);
            let c = if outside { 1.0 + r } else { 1.0 - r };
            let part = placed(&drum(r, 1.0, [c, 0.0, 1.0], if outside { PI } else { 0.0 }), &lean);
            let ask = |turn: f64| {
                let (body, own) = stack(vec![drum(1.0, 1.0, [0.0; 3], turn), part.clone()]);
                let u = v_at(&body, &own[0], [turn.cos(), turn.sin(), 1.0]);
                let v = v_at(&body, &own[1], [1.0, 0.0, 1.0]);
                let t = if turn == 0.0 { RecordTies { vertices: vec![[u, v]], ..Default::default() } }
                    else { RecordTies { on_edges: vec![(v, side(&body, u).edge)], ..Default::default() } };
                let t = with(&body, t);
                let mut out = vec![];
                for (i, j) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                    let got = asked_on(&body, t.clone(), false, (beside(&body, u)[i], beside(&body, v)[j]));
                    out.push(short(&got).chars().take(20).collect::<String>());
                }
                out
            };
            println!("SAME r {r} outside {outside} lean {a}: at a vertex {:?} at a foot {:?}", ask(0.0), ask(2.0));
        }
    }
}

/// A lean the short arms of near cuts admit, with the foot off as well: the two concessions summed.
#[test]
fn r10699_sum() {
    let e = band().zero();
    let touch = Point3::new(1.0, 0.0, 1.0);
    let r = 0.5;
    for a in [1.6e-4, 2.0e-4, 3.0e-4] {
        for both in [false, true] {
            for (gx, d) in [(0.0, 0.0), (0.9, 0.0), (0.0, 0.9), (0.0, 1.1), (0.9, 0.5), (0.9, 0.9), (1.1, 0.0)] {
                for sign in [1.0, -1.0] {
                    if d == 0.0 && sign < 0.0 { continue; }
                    let th = sign * (2.0 * d * e).sqrt();
                    let map = Affine3::translation(Vec3::new(gx * e, 0.0, 0.0)) * Affine3::rotation_about_axis(touch, Vec3::unit_z(), th);
                    let mut parts = vec![drum(1.0, 1.0, [0.0; 3], a), placed(&drum(r, 1.0, [1.0 - r, 0.0, 1.0], 0.0), &map)];
                    if both { parts.push(drum(0.25, 1.0, [0.75 * f64::cos(a), -0.75 * f64::sin(a), 1.0], -a)); }
                    let (body, own) = stack(parts);
                    let near = |own: &[VertexKey], h: f64| *own.iter().find(|&&v| about(body.points[body.vertices[v].point].z, h)).unwrap();
                    let u = near(&own[0], 1.0);
                    let v = near(&own[1], 1.0);
                    let rim = side(&body, u).edge;
                    let mut on = vec![(v, rim)];
                    if both { on.push((near(&own[2], 1.0), rim)); }
                    let t = with(&body, RecordTies { on_edges: on, ..Default::default() });
                    let kept = t.feet.iter().filter(|f| f.at == v).count();
                    let got = asked_on(&body, t, false, (beside(&body, u)[1], beside(&body, v)[0]));
                    println!("SUM a {a:e} both {both} off {gx} lean {d} sign {sign}: kept {kept} {} past the wall {:.2} eps", short(&got).chars().take(60).collect::<String>(), depth(r, &map).1);
                }
            }
        }
    }
}
