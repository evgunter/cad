//! PROBE (lathe/loft-probe): throwaway. A loft's walls in another form,
//! run through every reader.
//!
//! `loft_probe <case> <form> [step,step...]`; ε from `CAD_TOLERANCE_EPS`.
#![allow(warnings, clippy::all, clippy::pedantic, clippy::disallowed_methods)]

use core::f64::consts::{PI, TAU};
use geom::{NurbsSurface, Surface};
use geom_core::{Arc2, Band, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, Segment, SketchPlane};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Instant;
use sweep::test_support::{brick, finished, rigid_places, stacked_at, turn_about};
use sweep::{Section, loft_body};
use topo::{AtRestBody, Body};

type P2 = (f64, f64);
/// One segment as a map of u, per section: the oracle's own arcs.
enum Seg {
    Line(P2, P2),
    /// centre, radius, start angle, sweep
    Arc(P2, f64, f64, f64),
}
impl Seg {
    fn at(&self, u: f64) -> P2 {
        match *self {
            Seg::Line(a, b) => (a.0 + u * (b.0 - a.0), a.1 + u * (b.1 - a.1)),
            Seg::Arc(c, r, t0, sweep) => {
                let m = ((sweep.abs() / (PI / 2.0 * 1.0625)).ceil()).max(1.0);
                let k = (u * m).floor().min(m - 1.0);
                let h = sweep / m;
                let phi = 2.0 * ((2.0 * (u * m - k) - 1.0) * (h / 4.0).tan()).atan();
                let t = t0 + (k + 0.5) * h + phi;
                (c.0 + r * t.cos(), c.1 + r * t.sin())
            }
        }
    }
}
fn bulged(a: P2, b: P2, sweep: f64) -> Seg {
    // counterclockwise arc from a to b through `sweep`
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let c = dx.hypot(dy);
    let r = c / (2.0 * (sweep / 2.0).sin());
    let h = r * (sweep / 2.0).cos();
    let (nx, ny) = (-dy / c, dx / c);
    let o = ((a.0 + b.0) / 2.0 + nx * h, (a.1 + b.1) / 2.0 + ny * h);
    Seg::Arc(o, r.abs(), (a.1 - o.1).atan2(a.0 - o.0), sweep)
}

struct Case {
    sections: Vec<Section>,
    places: Vec<SketchPlane<f64>>,
    degree: usize,
    oracle: Option<(Vec<Vec<Seg>>, Vec<f64>)>,
    /// the segment whose seams the crease is read on
    arc: usize,
    pocket: [P2; 3],
    notch: [P2; 3],
}

fn case(name: &str, tol: Tol) -> Case {
    let p = Point2::new;
    let zs = vec![0.0, 1.0, 2.0];
    let rs = [1.0, 1.3, 0.9];
    let boxes = (
        [(0.5, 3.0), (-0.21, 0.17), (0.71, 1.27)],
        [(0.5, 3.0), (-0.21, 0.17), (1.6, 2.5)],
    );
    let mk = |sections, oracle, arc| Case {
        sections,
        places: stacked_at(&zs),
        degree: 2,
        oracle: Some((oracle, zs.clone())),
        arc,
        pocket: boxes.0,
        notch: boxes.1,
    };
    let square = |degs: [f64; 3]| {
        let q = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let sections = degs
            .iter()
            .map(|d| {
                vec![bulge_loop(
                    (0..4)
                        .map(|i| {
                            (
                                p(q[i].0, q[i].1),
                                if i == 1 {
                                    (d.to_radians() / 4.0).tan()
                                } else {
                                    0.0
                                },
                            )
                        })
                        .collect(),
                )]
            })
            .collect();
        let oracle = degs
            .iter()
            .map(|d| {
                (0..4)
                    .map(|i| {
                        let (a, b) = (q[i], q[(i + 1) % 4]);
                        if i == 1 {
                            bulged(a, b, d.to_radians())
                        } else {
                            Seg::Line(a, b)
                        }
                    })
                    .collect()
            })
            .collect();
        mk(sections, oracle, 1)
    };
    match name {
        "circ2" => mk(
            rs.iter()
                .map(|&r| vec![bulge_loop(vec![(p(r, 0.0), 1.0), (p(-r, 0.0), 1.0)])])
                .collect(),
            rs.iter()
                .map(|&r| {
                    vec![
                        Seg::Arc((0.0, 0.0), r, 0.0, PI),
                        Seg::Arc((0.0, 0.0), r, PI, PI),
                    ]
                })
                .collect(),
            0,
        ),
        // the same circles, equal radii: a cylinder
        "cyl2" => mk(
            (0..3)
                .map(|_| vec![bulge_loop(vec![(p(1.0, 0.0), 1.0), (p(-1.0, 0.0), 1.0)])])
                .collect(),
            (0..3)
                .map(|_| {
                    vec![
                        Seg::Arc((0.0, 0.0), 1.0, 0.0, PI),
                        Seg::Arc((0.0, 0.0), 1.0, PI, PI),
                    ]
                })
                .collect(),
            0,
        ),
        // one segment, seam at angle 1 so the boxes miss it
        "full" => {
            let mut c = mk(
                rs.iter()
                    .map(|&r| {
                        vec![RawLoop::new([(
                            p(r * 1f64.cos(), r * 1f64.sin()),
                            Segment::Arc(Arc2 {
                                centre: p(0.0, 0.0),
                                radius: r,
                                sweep: TAU,
                            }),
                        )])]
                    })
                    .collect(),
                rs.iter()
                    .map(|&r| vec![Seg::Arc((0.0, 0.0), r, 1.0, TAU)])
                    .collect(),
                0,
            );
            c
        }
        "arc200" | "arc340" => {
            let s: f64 = if name == "arc200" { 200.0 } else { 340.0 };
            let half = s.to_radians() / 2.0;
            mk(
                rs.iter()
                    .map(|&r| {
                        vec![bulge_loop(vec![
                            (p(r * half.cos(), -r * half.sin()), (half / 2.0).tan()),
                            (p(r * half.cos(), r * half.sin()), 0.0),
                        ])]
                    })
                    .collect(),
                rs.iter()
                    .map(|&r| {
                        let (a, b) = (
                            (r * half.cos(), -r * half.sin()),
                            (r * half.cos(), r * half.sin()),
                        );
                        vec![Seg::Arc((0.0, 0.0), r, -half, 2.0 * half), Seg::Line(b, a)]
                    })
                    .collect(),
                0,
            )
        }
        "row" => square([60.0, 170.0, 110.0]),
        // as many distinct angles as the name says, one section each
        "rows4" | "rows5" | "rows6" => {
            let n = name[4..].parse::<usize>().unwrap();
            let all = [60.0f64, 170.0, 110.0, 80.0, 140.0, 125.0];
            let q = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
            let sections = all[..n]
                .iter()
                .map(|d| {
                    vec![bulge_loop(
                        (0..4)
                            .map(|i| {
                                (
                                    p(q[i].0, q[i].1),
                                    if i == 1 {
                                        (d.to_radians() / 4.0).tan()
                                    } else {
                                        0.0
                                    },
                                )
                            })
                            .collect(),
                    )]
                })
                .collect();
            Case {
                sections,
                places: stacked_at(&(0..n).map(|i| i as f64).collect::<Vec<_>>()),
                degree: 2,
                oracle: None,
                arc: 1,
                pocket: boxes.0,
                notch: boxes.1,
            }
        }
        "row90" => square([90.0, 200.0, 120.0]),
        "row100" => square([100.0, 160.0, 130.0]),
        "row300" => square([300.0, 200.0, 340.0]),
        // the one-segment circle turned about the tangent at its vertex
        "pin" => {
            let c = || {
                vec![<ProfileLoop<f64> as RawLoop<f64>>::new([(
                    p(1.0, 0.0),
                    Segment::Arc(Arc2 {
                        centre: p(0.0, 0.0),
                        radius: 1.0,
                        sweep: TAU,
                    }),
                )])]
            };
            let ms = [
                geom_core::Affine3::identity(),
                turn_about([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.5),
            ];
            Case {
                sections: vec![c(), c()],
                places: rigid_places(&ms, tol),
                degree: 1,
                oracle: None,
                arc: 0,
                pocket: [(-3.0, -0.5), (-0.21, 0.17), (0.2, 0.4)],
                notch: [(-3.0, -0.5), (-0.21, 0.17), (0.5, 2.0)],
            }
        }
        _ => panic!("no case {name}"),
    }
}

/// Gauss-Legendre, 8 points on [0, 1].
fn gauss() -> Vec<(f64, f64)> {
    [
        (0.1834346424956498, 0.3626837833783620),
        (0.5255324099163290, 0.3137066458778873),
        (0.7966664774136267, 0.2223810344533745),
        (0.9602898564975363, 0.1012285362903763),
    ]
    .iter()
    .flat_map(|&(x, w)| [(0.5 - 0.5 * x, 0.5 * w), (0.5 + 0.5 * x, 0.5 * w)])
    .collect()
}

/// Volume and wall area of the point skin, from the sections alone.
fn oracle(o: &(Vec<Vec<Seg>>, Vec<f64>), vs: &[f64]) -> (f64, f64) {
    let (secs, zs) = o;
    let l = |k: usize, v: f64| {
        (0..3)
            .filter(|&j| j != k)
            .map(|j| (v - vs[j]) / (vs[k] - vs[j]))
            .product::<f64>()
    };
    let at = |s: usize, u: f64, v: f64| {
        (0..3).fold((0.0, 0.0, 0.0), |a, k| {
            let (p, w) = (secs[k][s].at(u), l(k, v));
            (a.0 + w * p.0, a.1 + w * p.1, a.2 + w * zs[k])
        })
    };
    let h = 1e-5;
    let (mut vol, mut area) = (0.0, 0.0);
    let (nu, nv) = (48, 8);
    for s in 0..secs[0].len() {
        for i in 0..nu {
            for j in 0..nv {
                for (gu, wu) in gauss() {
                    for (gv, wv) in gauss() {
                        let (u, v) = ((i as f64 + gu) / nu as f64, (j as f64 + gv) / nv as f64);
                        let w = wu * wv / (nu * nv) as f64;
                        let d = |a: (f64, f64, f64), b: (f64, f64, f64)| {
                            Vec3::new(b.0 - a.0, b.1 - a.1, b.2 - a.2) * (0.5 / h)
                        };
                        let (su, sv) = (
                            d(at(s, u - h, v), at(s, u + h, v)),
                            d(at(s, u, v - h), at(s, u, v + h)),
                        );
                        let p = at(s, u, v);
                        vol += w * 0.5 * (p.0 * su.y - p.1 * su.x) * sv.z;
                        area += w * su.cross(sv).norm();
                    }
                }
            }
        }
    }
    for k in [0, 2] {
        for s in &secs[k] {
            for i in 0..nu {
                for (g, w) in gauss() {
                    let u = (i as f64 + g) / nu as f64;
                    let (a, b, p) = (s.at(u - h), s.at(u + h), s.at(u));
                    area += w / nu as f64 * 0.5 * (p.0 * (b.1 - a.1) - p.1 * (b.0 - a.0)) * 0.5 / h;
                }
            }
        }
    }
    (vol, area)
}

fn normal(s: &NurbsSurface<f64>, u: f64, v: f64, side: f64) -> Vec3<f64> {
    let h = 1e-6;
    let p = s.eval(u, v);
    let su = (s.eval(u + side * h, v) - p) * side;
    let sv = if v + h <= 1.0 {
        s.eval(u, v + h) - p
    } else {
        p - s.eval(u, v - h)
    };
    let n = su.cross(sv);
    n * (1.0 / n.norm())
}

/// Worst crease over the joints of one segment's pieces, degrees.
fn crease(pieces: &[Arc<NurbsSurface<f64>>]) -> (f64, usize) {
    let (mut worst, mut joints) = (0.0f64, 0);
    let mut read = |a: &NurbsSurface<f64>, ua: f64, b: &NurbsSurface<f64>, ub: f64| {
        joints += 1;
        for i in 0..=64 {
            let v = i as f64 / 64.0;
            let (x, y) = (normal(a, ua, v, -1.0), normal(b, ub, v, 1.0));
            worst = worst.max(x.cross(y).norm().atan2(x.dot(y)).to_degrees());
        }
    };
    for w in pieces.windows(2) {
        read(&w[0], 1.0, &w[1], 0.0);
    }
    for s in pieces {
        let runs: Vec<(f64, usize)> = s.knot_values_u().runs().collect();
        for r in &runs[1..runs.len() - 1] {
            read(s, r.0, s, r.0);
        }
    }
    (worst, joints)
}

fn cut_short(s: String) -> String {
    let n = s.chars().count();
    if n > 1500 {
        s.chars().take(1500).collect::<String>() + " ..."
    } else {
        s
    }
}

fn step<R>(name: &str, f: impl FnOnce() -> Result<R, String>) -> Option<R> {
    let t = Instant::now();
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    let ms = t.elapsed().as_secs_f64() * 1e3;
    match out {
        Ok(Ok(r)) => {
            println!("  {name:<16} ok      {ms:>10.1} ms");
            Some(r)
        }
        Ok(Err(e)) => {
            println!("  {name:<16} REFUSED {ms:>10.1} ms  {}", cut_short(e));
            None
        }
        Err(e) => {
            let e = e
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            println!("  {name:<16} PANIC   {ms:>10.1} ms  {}", cut_short(e));
            None
        }
    }
}

fn measure(what: &str, b: &AtRestBody<f64>, tol: Tol) {
    step(&format!("{what}mass"), || {
        let m = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol))
            .map_err(|e| format!("{e:?}"))?;
        println!(
            "    volume {:.12} +- {:.2e}  area {:.10} +- {:.2e}  stop {:?}",
            m.enclosure.volume,
            m.enclosure.volume_pad,
            m.enclosure.surface_area,
            m.enclosure.area_pad,
            m.stop
        );
        Ok(())
    });
}

fn mesh_at(what: &str, b: &AtRestBody<f64>, delta: f64, tol: Tol) {
    step(&format!("{what}mesh {delta:e}"), || {
        let m = mesh::tessellate(b, delta, tol).map_err(|e| format!("{e:?}"))?;
        mesh::validate::check_mesh(&m).map_err(|e| format!("check_mesh {e:?}"))?;
        println!("    mesh volume {:.9}", mesh::validate::signed_volume(&m));
        Ok(())
    });
}

fn walls(l: &sweep::Lofted<f64, Body<f64>>, seg: usize) -> Vec<Arc<NurbsSurface<f64>>> {
    l.side_faces[0][seg]
        .iter()
        .map(|slabs| match l.body.face_surface(slabs[0].unwrap()) {
            Ok(Surface::Nurbs(n)) => Arc::clone(n),
            other => panic!("a wall is a spline: {other:?}"),
        })
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (name, form) = (args[1].as_str(), args[2].parse::<usize>().unwrap());
    let want = args
        .get(3)
        .cloned()
        .unwrap_or_else(|| "geo,finish,embed,mass,mesh,step,pocket,notch".into());
    let on = |s: &str| want.split(',').any(|w| w == s);
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    std::panic::set_hook(Box::new(|i| {
        if let Some(l) = i.location() {
            println!("    panic at {}:{}", l.file(), l.line());
        }
    }));
    let c = case(name, tol);
    println!("== {name} form {form} eps {:e}", tol.eps());
    let set = |f: usize| sweep::skin::LOFT_PROBE_FORM.store(f, Ordering::Relaxed);
    let build = |f: usize| {
        set(f);
        sweep::test_support::loft_body_construction::<f64>(&c.sections, &c.places, c.degree, tol)
            .map_err(|e| format!("{e:?}"))
    };
    let mut params = vec![];
    if on("geo") {
        if let Some(l) = step("construct", || build(form)) {
            params = l.section_params.clone();
            let w = walls(&l, c.arc);
            let ws: Vec<f64> = w.iter().flat_map(|s| s.weights().to_vec()).collect();
            println!(
                "    arc walls {} u-degree {} v-params {:?} weights {:.4}..{:.4} faces {}",
                w.len(),
                w[0].knot_values_u().degree(),
                params,
                ws.iter().cloned().fold(f64::MAX, f64::min),
                ws.iter().cloned().fold(0.0, f64::max),
                l.body.faces().count()
            );
            let (worst, joints) = crease(&w);
            println!("    crease {worst:.5} deg over {joints} joints");
            step("patch_cells", || {
                for s in &w {
                    geom_brep::patch_bound::patch_cells(s.as_ref())
                        .map_err(|e| format!("{e:?}"))?;
                }
                Ok(())
            });
            for other in [0usize, 1, 2] {
                if other == form {
                    continue;
                }
                if let Ok(o) = build(other) {
                    let x = walls(&o, c.arc);
                    let at = |ps: &[Arc<NurbsSurface<f64>>], cuts: &[f64], u: f64, v: f64| {
                        let i = (0..ps.len()).rev().find(|&i| u >= cuts[i]).unwrap();
                        ps[i].eval((u - cuts[i]) / (cuts[i + 1] - cuts[i]), v)
                    };
                    // the cuts, from whichever body has them inside one wall
                    let cuts_of = |ps: &[Arc<NurbsSurface<f64>>]| -> Vec<f64> {
                        if ps.len() == 1 {
                            return vec![0.0, 1.0];
                        }
                        let one = if w.len() == 1 {
                            &w[0]
                        } else {
                            return (0..=ps.len()).map(|i| i as f64 / ps.len() as f64).collect();
                        };
                        one.knot_values_u().runs().map(|r| r.0).collect()
                    };
                    if w.len() > 1 && x.len() == 1 {
                        continue;
                    }
                    let (cw, cx) = (cuts_of(&w), cuts_of(&x));
                    let mut far = 0.0f64;
                    let mut near = 0.0f64;
                    for i in 0..=100 {
                        for j in 0..=100 {
                            let (u, v) = (i as f64 / 100.0, j as f64 / 100.0);
                            let a = at(&w, &cw, u, v);
                            let d = a.distance(at(&x, &cx, u, v));
                            if d > far {
                                far = d;
                            }
                            if i % 10 == 5 && j % 5 == 0 {
                                // nearest point of the other wall, by a grid then descent
                                let mut best = (f64::MAX, u, v);
                                let mut r = 0.1;
                                while r > 1e-6 {
                                    let (cu, cv) = (best.1, best.2);
                                    for di in -5..=5 {
                                        for dj in -5..=5 {
                                            let uu = (cu + r * di as f64 / 5.0).clamp(0.0, 1.0);
                                            let vv = (cv + r * dj as f64 / 5.0).clamp(0.0, 1.0);
                                            let e = a.distance(at(&x, &cx, uu, vv));
                                            if e < best.0 {
                                                best = (e, uu, vv);
                                            }
                                        }
                                    }
                                    r *= 0.4;
                                }
                                near = near.max(best.0);
                            }
                        }
                    }
                    println!(
                        "    against form {other}: {far:.5} at matching parameters, {near:.5} to the nearest point"
                    );
                }
            }
        }
        if let (Some(o), false) = (&c.oracle, params.is_empty()) {
            let (v, a) = oracle(o, &params);
            println!("    point skin from the sections alone: volume {v:.9} area {a:.7}");
        }
    }
    if on("finish") {
        set(form);
        let Some(l) = step("construct+finish", || {
            loft_body::<f64>(&c.sections, &c.places, c.degree, tol).map_err(|e| format!("{e:?}"))
        }) else {
            return;
        };
        let body = &l.body;
        step("tiers 1-3'", || {
            topo::validate(body).map_err(|e| format!("1: {e:?}"))?;
            topo::validate_closed(body).map_err(|e| format!("2: {e:?}"))?;
            topo::validate_geometric(body, tol).map_err(|e| format!("3: {e:?}"))?;
            topo::validate_pseudomanifold(body, &topo::ContactRecords::default(), tol)
                .map_err(|e| format!("3': {e:?}"))
        });
        let embed = |what: &str, b: &AtRestBody<f64>| {
            step(what, || {
                for (s, _) in b.solids() {
                    let r = topo::clearance::embedded(
                        &b.geometric(),
                        b.faces_of_solid(s).unwrap(),
                        band,
                        topo::clearance::Budgets {
                            max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
                            max_cell_pairs: 65_536,
                        },
                    );
                    if !matches!(r.verdict, topo::clearance::Embedding::Embedded) {
                        return Err(format!("{:?} {:?}", r.verdict, r.receipt));
                    }
                    println!("    {:?}", r.receipt);
                }
                Ok(())
            });
        };
        if on("embed") {
            embed("embedded", body);
        }
        if on("mass") {
            measure("", body, tol);
        }
        if on("mesh") {
            mesh_at("", body, 1e-2, tol);
            mesh_at("", body, 2e-3, tol);
        }
        if on("step") {
            if let Some(text) = step("STEP write", || {
                step_export::step_string(body, &step_export::StepOptions::default(), tol)
                    .map_err(|e| format!("{e:?}"))
            }) {
                step("STEP read", || {
                    match step_import::import_step(
                        &text,
                        &step_import::ImportOptions::default(),
                        tol,
                    ) {
                        Ok(step_import::StepImport::Solid { body, .. }) => {
                            println!("    solid, {} faces", body.faces().count());
                            measure("import ", &body, tol);
                            Ok(())
                        }
                        Ok(_) => Err("not a solid".into()),
                        Err(e) => Err(format!("{e:?}")),
                    }
                });
            }
        }
        for (what, b) in [("pocket", c.pocket), ("notch", c.notch)] {
            if !on(what) {
                continue;
            }
            let tool = finished("the box", brick::<f64>(b[0], b[1], b[2], tol), tol);
            if let Some(r) = step(what, || {
                topo::boolean::subtract(body, &tool, tol).map_err(|e| format!("{e:?}"))
            }) {
                if let Some(b) = r.body() {
                    println!("    {} faces", b.body.faces().count());
                    measure(what, &b.body, tol);
                    mesh_at(what, &b.body, 1e-2, tol);
                }
            }
        }
    }
}
