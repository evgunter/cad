use super::*;
use crate::entity::LoopBoundary;
use crate::test_support_closed_wall::*;
use geom_core::{RigidMotion, Tol};
use geom_core::spline::KnotVector;
use geom::SurfaceKind;
use std::time::Instant;

fn tol() -> Tol { Tol::witness() }
fn band() -> Band { Band::linear(tol()).unwrap() }
const AX: [ChartAxis; 2] = [ChartAxis::U, ChartAxis::V];
const CORNERED: [(usize, (f64, f64)); 2] = [(1, (0.4, 0.35)), (16, (0.4, -0.35))];

fn split(b: &Body<f64>) -> (Vec<FaceKey>, Vec<FaceKey>) {
    b.faces().map(|(k, _)| k).partition(|&k| b.face_surface(k).unwrap().kind() == SurfaceKind::Nurbs)
}
fn ask_at(b: &Body<f64>, faces: Vec<FaceKey>, q: Band) -> String {
    let t = Instant::now();
    let of = match crate::geometric(b, tol()) { Ok(o) => o, Err(e) => return format!("TIER3 {:.200}", format!("{e:?}")) };
    let r = embedded(&of, faces, q, Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 });
    format!("{:.260} [{:?} {:.1?}]", format!("{:?}", r.verdict), r.receipt, t.elapsed())
}
fn ask(b: &Body<f64>, faces: Vec<FaceKey>) -> String { ask_at(b, faces, band()) }

fn win(b: &Body<f64>, f: FaceKey, q: Band) -> String {
    let l = boundary_alone(b, f).map(|(_, x)| (x.loops, x.closes));
    match window_of(b, f, Which::First, None, q) {
        Ok(w) => format!("loops {l:?} window {:?} {:?} {:?}", w.u, w.v, w.region),
        Err(e) => format!("loops {l:?} REF {:.200}", format!("{e:?}")),
    }
}
fn cycle(b: &Body<f64>, l: crate::LoopKey) -> Vec<HalfEdgeKey> {
    let LoopBoundary::Cycle { first } = b.loops[l].boundary else { panic!() };
    let mut v = vec![first];
    let mut h = b.half_edges[first].next;
    while h != first { v.push(h); h = b.half_edges[h].next; }
    v
}

#[test]
fn r_rotated_starts() {
    for axis in AX {
        for (n, w, cuts) in [
            ("cornered", barrel_moved(1.0, &CORNERED), (0.0, 0.5)),
            ("plain", barrel(1.0, 0.0), (0.0, 0.5)),
            ("plain-across", barrel(1.0, 0.0), (0.3, 0.7)),
        ] {
            let body = barrel_solid_closed_in(&w, axis, cuts, tol());
            for f in split(&body).0 {
                let l = body.faces[f].outer;
                for h in cycle(&body, l) {
                    let mut b = body.clone();
                    let LoopBoundary::Cycle { first } = &mut b.loops[l].boundary else { panic!() };
                    *first = h;
                    let win = win(&b, f, band());
                    let a = if axis == ChartAxis::U && n != "plain-across" { ask(&b, vec![f]) } else { String::new() };
                    println!("{n} {axis:?} {f:?} start {h:?}: {win} => {a}");
                }
            }
        }
    }
}

/// The barrel with the generator at `b` killed: one face, cut at `a`. With
/// `both`, neither: a seamless band.
fn single(w: &NurbsSurface<f64>, axis: ChartAxis, cuts: (f64, f64), both: bool) -> Body<f64> {
    if !both { R_WRAP.with(|x| x.set(cuts.0)); }
    let wd = walled(w, axis, cuts, tol());
    R_WRAP.with(|x| x.set(f64::NAN));
    let (mut body, ends) = (wd.body, wd.ends);
    let gen_at = |body: &Body<f64>, u: f64| {
        let foot = at(w, u, 0.0);
        let near = |v| { let p = body.point_of(v, &body.vertices[v]); (p.x - foot.x).abs() + (p.y - foot.y).abs() < 1e-9 };
        body.edges().map(|(k, _)| k).find(|&k| { let e = crate::query::edge_ends(body, k); near(e.0) && near(e.1) && e.0 != e.1 }).unwrap()
    };
    let e = gen_at(&body, cuts.1);
    let he = body.edges[e].he_plus;
    body.kef(he).unwrap();
    if both {
        let e = gen_at(&body, cuts.0);
        let (p, m) = (body.edges[e].he_plus, body.edges[e].he_minus);
        body.kemr(p, m).unwrap();
    }
    capped(body, ends, Vec::new(), tol())
}

#[test]
fn r_single_face() {
    for axis in AX {
        for (n, w, cuts) in [
            ("p1 .3", barrel(1.0, 0.0), (0.3, 0.7)),
            ("p1.1 .33", barrel(1.1, 0.0), (0.33, 0.8)),
            ("p1 0", barrel(1.0, 0.0), (0.0, 0.5)),
            ("curled .3", barrel_moved(1.0, &[(1, (2.0, -2.0)), (16, (2.0, 2.0))]), (0.3, 0.7)),
        ] {
            let b = single(&w, axis, cuts, false);
            let (wall, caps) = split(&b);
            println!("SINGLE {n} {axis:?} n={} {}", wall.len(), win(&b, wall[0], band()));
            println!("   alone {}", ask(&b, wall.clone()));
            println!("   raw   {}", raw(&b, wall.clone()));
            println!("   all   {}", ask(&b, [caps.clone(), wall.clone()].concat()));
            if axis == ChartAxis::U {
                let bd = band();
                let stored = b.face_surface(wall[0]).unwrap();
                let stops = crate::cell_region::lift_boundary(&b, wall[0], bd);
                for u in [0.6, 1.1, 1.2] {
                    println!("   witness {u}: {:?}", crate::cell_region::witness(&b, wall[0], (stored, &stops), (u, 0.4), bd));
                }
            }
        }
    }
}

#[test]
fn r_seamless_band() {
    for axis in AX {
        let r = std::panic::catch_unwind(|| {
            let b = single(&barrel(1.0, 0.0), axis, (0.3, 0.7), true);
            let (wall, _) = split(&b);
            println!("BAND {axis:?} rings {} {}", b.faces[wall[0]].rings.len(), win(&b, wall[0], band()));
            println!("   alone {}", ask(&b, wall.clone()));
        });
        println!("BAND {axis:?} ok={}", r.is_ok());
    }
}

/// The barrel with its middle row's columns at given points.
fn moved3(cols: &[(usize, (f64, f64, f64))]) -> NurbsSurface<f64> {
    let w = barrel(1.0, 0.0);
    let mut c = w.control().to_vec();
    for &(k, (x, y, z)) in cols { c[3 * k + 1] = Point3::new(x, y, z); }
    NurbsSurface::new(w.knot_values_u().clone(), w.knot_values_v().clone(), c, w.weights().to_vec()).unwrap()
}

#[test]
fn r_crossing_walls() {
    // Each really crosses itself, within the face(s) asked.
    let pinch: Vec<(usize, (f64, f64, f64))> = vec![
        (3, (0.5, -0.6, 0.5)), (4, (0.2, -0.8, 0.5)), (5, (-0.2, -0.8, 0.5)), (6, (-0.5, -0.6, 0.5)),
        (14, (0.5, 0.6, 0.5)), (13, (0.2, 0.8, 0.5)), (12, (-0.2, 0.8, 0.5)), (11, (-0.5, 0.6, 0.5)),
    ];
    // Lies through the wall just beside the cut at the window's two ends.
    let ends: Vec<(usize, (f64, f64, f64))> = vec![
        (7, (-1.0, -0.8, 0.5)), (8, (-1.5, -0.9, 0.5)), (6, (-0.6, -0.3, 0.5)),
        (10, (-1.0, 0.8, 0.5)), (9, (-1.5, 0.9, 0.5)), (11, (-0.6, 0.3, 0.5)),
    ];
    let one_side: Vec<(usize, (f64, f64, f64))> = vec![(1, (1.4, -1.6, 0.5)), (2, (1.4, -1.6, 0.5))];
    let far: Vec<(usize, (f64, f64, f64))> = vec![(15, (-3.0, 0.3, 0.5)), (16, (-3.0, 0.3, 0.5))];
    for axis in AX {
        for (n, cols, cuts) in [
            ("pinch", &pinch, (0.4, 0.6)),
            ("pinch", &pinch, (0.45, 0.55)),
            ("ends", &ends, (0.49, 0.51)),
            ("ends", &ends, (0.0, 0.03)),
            ("one_side", &one_side, (0.3, 0.7)),
            ("one_side", &one_side, (0.3, 0.8)),
            ("far", &far, (0.6, 0.7)),
            ("far", &far, (0.0, 0.2)),
        ] {
            let w = moved3(cols);
            // brute force: closest approach of non-neighbours on the mid isoline
            let mut best = (f64::MAX, 0.0, 0.0);
            let n_ = 1600;
            let p: Vec<_> = (0..n_).map(|i| w.eval(i as f64 / n_ as f64, 0.5)).collect();
            for i in 0..n_ { for j in i + 60..n_ { if j - i < n_ - 60 {
                let d = p[i].distance(p[j]); if d < best.0 { best = (d, i as f64 / n_ as f64, j as f64 / n_ as f64); } } } }
            let r = std::panic::catch_unwind(|| {
                let b = barrel_solid_closed_in(&w, axis, cuts, tol());
                for f in split(&b).0 { println!("CROSS {n} {axis:?} {cuts:?} mid-iso {best:?} {} => {}", win(&b, f, band()), ask(&b, vec![f])); }
            });
            if r.is_err() { println!("CROSS {n} {axis:?} {cuts:?} BUILD FAILED"); }
        }
    }
}

#[test]
fn r_caps_crossed_at_the_seam() {
    for axis in AX {
        for (n, cols) in [
            ("floor", vec![(1, (0.4, 0.15, -1.5)), (16, (0.4, -0.15, -1.5))]),
            ("floor right", vec![(1, (0.4, 0.15, -1.5)), (2, (0.4, 0.4, -1.5))]),
            ("floor left", vec![(16, (0.4, -0.15, -1.5)), (15, (0.4, -0.4, -1.5))]),
        ] {
            let w = moved3(&cols);
            for cuts in [(0.3, 0.7), (0.0, 0.5), (0.02, 0.5)] {
                let r = std::panic::catch_unwind(|| {
                    let b = barrel_solid_closed_in(&w, axis, cuts, tol());
                    let (walls, caps) = split(&b);
                    for f in walls { println!("CAP {n} {axis:?} {cuts:?} => {}", ask(&b, [caps.clone(), vec![f]].concat())); }
                });
                if r.is_err() { println!("CAP {n} {axis:?} {cuts:?} BUILD FAILED"); }
            }
        }
    }
}

#[test]
fn r_through_a_motion() {
    let m = RigidMotion::translation(Vec3::new(0.3, -0.7, 5.0)).unwrap();
    for axis in AX { for p in [1.0, 1.1] {
        let w = barrel(p, 0.0);
        let b = barrel_solid_closed_in(&w, axis, (0.3 * p, 0.7 * p), tol());
        for f in split(&b).0 {
            match window_of(&b, f, Which::First, Some(&m), band()) {
                Err(e) => println!("MOTION {axis:?} {p} REF {e:?}"),
                Ok(win) => {
                    let mut worst = 0.0f64;
                    for i in 0..=20 { for j in 0..=4 {
                        let u = win.u.0 + (win.u.1 - win.u.0) * i as f64 / 20.0;
                        let v = win.v.0 + (win.v.1 - win.v.0) * j as f64 / 4.0;
                        let q = win.surface.eval_at(u, v);
                        let want = geom_brep::eval_at_in_cover(b.face_surface(f).unwrap(), (u, v), band());
                        for (a, c) in [(q.x, want.x + 0.3), (q.y, want.y - 0.7), (q.z, want.z + 5.0)] {
                            worst = worst.max((certified_hi(a) - c).abs()).max((certified_lo(a) - c).abs());
                        }
                    } }
                    println!("MOTION {axis:?} {p} window {:?} {:?} worst {worst:e}", win.u, win.v);
                }
            }
        }
    } }
}

#[test]
fn r_bands() {
    let eps = tol().eps();
    for gap in [0.25, 0.9, -0.9] {
        let w = barrel(1.0, gap * eps);
        for cuts in [(0.3, 0.95), (0.0, 0.5)] {
            let r = std::panic::catch_unwind(|| {
                let b = barrel_solid_closed_in(&w, ChartAxis::U, cuts, tol());
                for f in split(&b).0 {
                    for (n, q) in [("same", band()), ("fine", Band::new(0.1 * eps, eps).unwrap()), ("finer", Band::new(0.01 * eps, 0.1 * eps).unwrap()), ("coarse", Band::new(10.0 * eps, 100.0 * eps).unwrap())] {
                        println!("BANDS gap {gap} {cuts:?} {n}: {} => {}", win(&b, f, q), ask_at(&b, vec![f], q));
                    }
                }
            });
            if r.is_err() { println!("BANDS gap {gap} {cuts:?} BUILD FAILED"); }
        }
    }
}

/// A torus net closed both ways, over `[0,p]x[-1,-1+q]`.
fn torus(p: f64, q: f64) -> NurbsSurface<f64> {
    let square = [(1.0, 0.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0), (1.0, 0.0)];
    let k = |lo: f64, hi: f64| KnotVector::clamped([vec![lo; 3], [0.25, 0.5, 0.75].map(|k| lo + k * (hi - lo)).to_vec(), vec![hi; 3]].concat(), 2).unwrap();
    NurbsSurface::new(k(0.0, p), k(-1.0, -1.0 + q), square.iter().flat_map(|&(x, y)| square.map(|(r, z)| Point3::new(x * (3.0 + r), y * (3.0 + r), z))).collect(), vec![1.0; 36]).unwrap()
}

#[test]
fn r_direct() {
    for (p, q) in [(1.0, 1.0), (1.1, 1.7), (0.3, 0.7), (1.1, 1.0)] {
        let c = torus(p, q);
        let s = Surface::Nurbs(std::sync::Arc::new(c.clone()));
        let (v0, v1) = (-1.0, -1.0 + q);
        for l in [
            [(0.8 * p, 1.2 * p), (v0 + 0.8 * q, v0 + 1.3 * q)],
            [(-0.4 * p, 0.2 * p), (v0 - 0.4 * q, v0 + 0.2 * q)],
            [(0.8 * p, 1.2 * p), (v0, v0 + 0.5 * q)],
            [(p, 1.5 * p), (v0 + 0.1, v0 + 0.5 * q)],
            [(0.3 * p, 0.3 * p + p), (v0 + 0.8 * q, v0 + 1.2 * q)],
            [(2.0 * p, 2.5 * p), (v0 - 2.5 * q, v0 - 2.0 * q)],
        ] {
            match face_in_cover(&c, l, band()) {
                Err(e) => println!("DIRECT {p} {q} {l:?} ERR {e}"),
                Ok(None) => println!("DIRECT {p} {q} {l:?} own"),
                Ok(Some(r)) => {
                    let holds = (0..2).all(|k| r.window[k].0 <= l[k].0 && l[k].1 <= r.window[k].1);
                    let (mut miss, mut wide, mut dmiss) = (0.0f64, 0.0f64, 0.0f64);
                    if let Some(net) = &r.net {
                        let n = Surface::Nurbs(std::sync::Arc::new(net.clone()));
                        for i in 0..=57 { for j in 0..=57 {
                            let at = |(a, b): (f64, f64), k: i32| a + (b - a) * k as f64 / 57.0;
                            let (u, v) = (at(r.window[0], i), at(r.window[1], j));
                            let g = n.eval_at(u, v);
                            let w = geom_brep::eval_at_in_cover(&s, (u, v), band());
                            for (g, w) in [(g.x, w.x), (g.y, w.y), (g.z, w.z)] {
                                miss = miss.max(certified_lo(g) - w).max(w - certified_hi(g));
                                wide = wide.max(certified_hi(g) - certified_lo(g));
                            }
                        } }
                    }
                    println!("DIRECT {p} {q} {l:?} window {:?} net {:?} holds {holds} miss {miss:e} wide {wide:e}", r.window, r.net.as_ref().map(|n| n.control_counts()));
                }
            }
        }
    }
}

/// [`embedded`] with no tier-3 facts.
fn raw(b: &Body<f64>, faces: Vec<FaceKey>) -> String {
    let t = Instant::now();
    let side = Side { body: b, faces };
    let w = match side.windows(Which::First, band()) { Ok(w) => w, Err(e) => return format!("RAW REF {e:?}") };
    let sweep = Sweep { bound: ClearanceBound::StrictlyPositive, band: band(), budgets: Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 } };
    let r = sweep.run(&w, &w, true, |c| {
        let (faces, ask, over) = (c.faces(), c.ask(), c.enclosure());
        let (la, lb) = c.on_face_stations();
        let mut ps: Vec<_> = la.iter().flat_map(|&a| lb.iter().map(move |&b| (a, b))).map(|(a, b)| (certified_hi(over.separation(a, b)), over.separation(a, b), a, b)).collect();
        ps.sort_by(|p, q| p.0.total_cmp(&q.0));
        for (_, d, x, y) in ps { ask.confirms(d, band())?; if !over.joins(x, y, band()) { return Ok((faces, x, y)); } }
        Err("none".into())
    });
    format!("{:.300} [{:.1?}]", format!("{:?}", r.verdict), t.elapsed())
}

#[test]
fn r3_ends() {
    let ends: Vec<(usize, (f64, f64, f64))> = vec![
        (7, (-1.0, -0.8, 0.5)), (8, (-1.5, -0.9, 0.5)), (6, (-0.6, -0.3, 0.5)),
        (10, (-1.0, 0.8, 0.5)), (9, (-1.5, 0.9, 0.5)), (11, (-0.6, 0.3, 0.5)),
    ];
    let w = moved3(&ends);
    for axis in AX { for cuts in [(0.4, 0.6)] {
        let r = std::panic::catch_unwind(|| {
            let b = barrel_solid_closed_in(&w, axis, cuts, tol());
            for f in split(&b).0 { if win(&b, f, band()).contains("(0.0, 1.0) (0.0, 1.0)") { continue; } println!("ENDS {axis:?} {cuts:?} {} => {}", win(&b, f, band()), ask(&b, vec![f])); }
        });
        if r.is_err() { println!("ENDS {axis:?} {cuts:?} BUILD FAILED"); }
    } }
}
#[test]
fn r3_caps() {
    for axis in AX { for (n, cols) in [
        ("floor", vec![(1, (0.4, 0.15, -1.5)), (16, (0.4, -0.15, -1.5))]),
        ("floor right", vec![(1, (0.4, 0.15, -1.5)), (2, (0.4, 0.4, -1.5))]),
        ("floor left", vec![(16, (0.4, -0.15, -1.5)), (15, (0.4, -0.4, -1.5))]),
    ] {
        let w = moved3(&cols);
        for cuts in [(0.3, 0.7), (0.0, 0.5)] {
            let r = std::panic::catch_unwind(|| {
                let b = barrel_solid_closed_in(&w, axis, cuts, tol());
                let (walls, caps) = split(&b);
                for f in walls { println!("CAP2 {n} {axis:?} {cuts:?} {} => {}", win(&b, f, band()), raw(&b, [caps.clone(), vec![f]].concat())); }
            });
            if r.is_err() { println!("CAP2 {n} {axis:?} {cuts:?} BUILD FAILED"); }
        }
    } }
}

/// The barrel built from the generator at `a` first, by the public doors alone.
#[test]
fn r2_public_anchor() {
    use crate::construction::{FaceSurface, MefSite, MevSite};
    use geom_brep::FaceSense;
    for (n, w) in [("cornered", barrel_moved(1.0, &CORNERED)), ("plain", barrel(1.0, 0.0))] {
        for (a, b, up) in [(0.0, 0.5, 0), (0.0, 0.5, 1), (0.0, 0.5, 2), (0.0, 0.5, 3)] {
            let r = std::panic::catch_unwind(|| {
                let axis = ChartAxis::U;
                let (net, sense) = laid(&w, axis);
                let mut body = Body::<f64>::new();
                // up: which corner the seed stands at.
                let (sa, sz) = [(a, 0.0), (a, 1.0), (b, 0.0), (b, 1.0)][up];
                let seed = body.mvfs(at(&w, sa, sz), sense).unwrap();
                let key = body.set_face_surface(seed.face, FaceSurface::New { surface: Surface::Nurbs(std::sync::Arc::new(net)), sense }).unwrap();
                let on = (key, axis);
                let _ = on;
                let flip = |mut e: geom_brep::EdgeCurveSpec<f64>| e;
                let fan = |h| MevSite::Fan { he1: h, he2: h };
                // Only the corner (a, 0) is built: the generator, then the rims.
                assert_eq!(up, 0);
                let ga = body.mev(MevSite::Lone { r#loop: seed.r#loop }, at(&w, a, 1.0), generator(&w, on, a), tol()).unwrap();
                let r0 = body.mev(fan(ga.he_plus), at(&w, b, 0.0), rim(&w, on, (a, b), 0.0), tol()).unwrap();
                let gb = body.mev(fan(r0.he_minus), at(&w, b, 1.0), generator(&w, on, b), tol()).unwrap();
                let _t = body.mef(MefSite::Chords { he1: ga.he_minus, he2: gb.he_minus }, rim(&w, on, (a, b), 1.0), FaceSurface::Inherit, tol()).unwrap();
                let lp = body.half_edges[r0.he_minus].parent_loop;
                let starts = |body: &Body<f64>, l, p: Point3<f64>| cycle(body, l).into_iter().find(|&h| { let v = body.half_edges[h].start; body.point_of(v, &body.vertices[v]).distance(p) < 1e-9 });
                let (h1, h2) = (starts(&body, lp, at(&w, b, 0.0)).unwrap(), starts(&body, lp, at(&w, a, 0.0)).unwrap());
                body.mef(MefSite::Chords { he1: h1, he2: h2 }, rim(&w, on, (b, a + 1.0), 0.0), FaceSurface::Inherit, tol()).unwrap();
                let mut done = false;
                for l in body.loops.keys().collect::<Vec<_>>() {
                    if done || l == body.half_edges[r0.he_plus].parent_loop { continue; }
                    if let (Some(h1), Some(h2)) = (starts(&body, l, at(&w, b, 1.0)), starts(&body, l, at(&w, a, 1.0))) {
                        body.mef(MefSite::Chords { he1: h1, he2: h2 }, rim(&w, on, (b, a + 1.0), 1.0), FaceSurface::Inherit, tol()).unwrap();
                        done = true;
                    }
                }
                let flat = |z: f64| body.faces().map(|(k, _)| k).find(|&k| cycle(&body, body.faces[k].outer).iter().all(|&h| { let v = body.half_edges[h].start; (body.point_of(v, &body.vertices[v]).z - z).abs() < 1e-9 })).unwrap();
                let ends = [flat(0.0), flat(1.0)];
                let body = capped(body, ends, Vec::new(), tol());
                for f in split(&body).0 { println!("PUBLIC {n} {f:?} {} => {}", win(&body, f, band()), ask(&body, vec![f])); }
            });
            if r.is_err() { println!("PUBLIC {n} {up} BUILD FAILED"); }
        }
    }
}

/// Public doors alone, the generator at `a` cut last.
#[test]
fn r3_last_cut() {
    use crate::construction::{FaceSurface, MefSite, MevSite};
    for axis in AX { for (n, w, a, b) in [("cornered", barrel_moved(1.0, &CORNERED), 0.0, 0.5), ("plain", barrel(1.0, 0.0), 0.0, 0.5)] {
        let (net, sense) = laid(&w, axis);
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(at(&w, a, 0.0), sense).unwrap();
        let key = body.set_face_surface(seed.face, FaceSurface::New { surface: Surface::Nurbs(std::sync::Arc::new(net)), sense }).unwrap();
        let on = (key, axis);
        let fan = |h| MevSite::Fan { he1: h, he2: h };
        let r0 = body.mev(MevSite::Lone { r#loop: seed.r#loop }, at(&w, b, 0.0), rim(&w, on, (a, b), 0.0), tol()).unwrap();
        let floor = body.mef(MefSite::Chords { he1: r0.he_minus, he2: r0.he_plus }, rim(&w, on, (b, a + 1.0), 0.0), FaceSurface::Inherit, tol()).unwrap();
        let gb = body.mev(fan(floor.he_plus), at(&w, b, 1.0), generator(&w, on, b), tol()).unwrap();
        let rt = body.mev(fan(gb.he_minus), at(&w, a, 1.0), rim(&w, on, (b, a + 1.0), 1.0), tol()).unwrap();
        body.mef(MefSite::Chords { he1: rt.he_minus, he2: rt.he_plus }, rim(&w, on, (a, b), 1.0), FaceSurface::Inherit, tol()).unwrap();
        let lp = body.half_edges[gb.he_plus].parent_loop;
        assert_eq!(lp, body.half_edges[gb.he_minus].parent_loop);
        let start = |body: &Body<f64>, p: Point3<f64>| cycle(body, lp).into_iter().find(|&h| { let v = body.half_edges[h].start; body.point_of(v, &body.vertices[v]).distance(p) < 1e-9 }).unwrap();
        let (h1, h2) = (start(&body, at(&w, a, 0.0)), start(&body, at(&w, a, 1.0)));
        body.mef(MefSite::Chords { he1: h1, he2: h2 }, generator(&w, on, a), FaceSurface::Inherit, tol()).unwrap();
        let flat = |z: f64| body.faces().map(|(k, _)| k).find(|&k| cycle(&body, body.faces[k].outer).iter().all(|&h| { let v = body.half_edges[h].start; (body.point_of(v, &body.vertices[v]).z - z).abs() < 1e-9 })).unwrap();
        let ends = [flat(0.0), flat(1.0)];
        let body = capped(body, ends, Vec::new(), tol());
        for f in split(&body).0 { println!("LAST {n} {axis:?} {f:?} {} => {}", win(&body, f, band()), ask(&body, vec![f])); }
    } }
}
