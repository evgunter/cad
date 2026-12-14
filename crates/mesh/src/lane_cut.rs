//! LANE SCRATCH PROBE — the fork-12 cut: each rim of an analytic face is
//! cut at the chord points of the face's other rims along the same axis,
//! repeated over the body until no rim gains a point (8 passes at most).
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::io::Write as _;

use geom::Surface;
use geom_core::{Band, Point3};
use topo::{Body, EdgeKey, FaceKey};

use crate::chords::ChordPass;

const TAU: f64 = std::f64::consts::TAU;

struct Rim {
    ek: EdgeKey,
    v: f64,
    pcurve: geom_brep::Pcurve<f64>,
    joined: [Option<f64>; 2],
}

fn kind(s: &Surface<f64>) -> &'static str {
    match s {
        Surface::Torus { .. } => "torus",
        Surface::Cylinder { .. } => "cylinder",
        Surface::Cone { .. } => "cone",
        Surface::Sphere { .. } => "sphere",
        _ => "other",
    }
}

fn log(line: &str) {
    let Some(p) = std::env::var_os("LANE_CUT_LOG") else { return };
    let test = std::env::var("NEXTEST_TEST_NAME").unwrap_or_else(|_| "?".into());
    let label = crate::lane_probe::label();
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap();
    f.write_all(format!("{test}\t{label}\t{line}\n").as_bytes()).unwrap();
}

/// u of `pcurve` at `t`.
fn u_at(p: &geom_brep::Pcurve<f64>, t: f64) -> f64 {
    p.eval(t).x
}

/// The t in (t0, t1) where the rim reads chart u ≡ `u` (mod 2π), by
/// bisection on its monotone u(t); None if u is not strictly inside.
fn t_for(p: &geom_brep::Pcurve<f64>, t0: f64, t1: f64, u: f64) -> Option<f64> {
    let (a, b) = (u_at(p, t0), u_at(p, t1));
    let (lo, hi) = (a.min(b), a.max(b));
    let mut target = None;
    for k in -3..=3 {
        let x = u + f64::from(k) * TAU;
        if x > lo && x < hi {
            target = Some(x);
        }
    }
    let x = target?;
    let (mut ta, mut tb) = (t0, t1);
    let up = b > a;
    for _ in 0..200 {
        let m = 0.5 * (ta + tb);
        if m == ta || m == tb {
            break;
        }
        if (u_at(p, m) < x) == up {
            ta = m;
        } else {
            tb = m;
        }
    }
    Some(0.5 * (ta + tb))
}

fn monotone(p: &geom_brep::Pcurve<f64>, t0: f64, t1: f64) -> bool {
    let us: Vec<f64> = (0..=32).map(|i| u_at(p, t0 + (t1 - t0) * f64::from(i) / 32.0)).collect();
    us.windows(2).all(|w| w[1] > w[0]) || us.windows(2).all(|w| w[1] < w[0])
}

pub(crate) fn cut(
    body: &Body<f64>,
    band: Band,
    chords: &mut ChordPass,
    positions: &mut Vec<Point3<f64>>,
) -> Result<(), crate::types::TessellateError> {
    // Every analytic face's rims.
    let mut faces: Vec<(FaceKey, &'static str, Vec<Rim>)> = Vec::new();
    for (fk, _) in body.faces() {
        let Ok(surface) = body.face_surface(fk) else { continue };
        let k = kind(&surface);
        if k == "other" || surface.spline_chart().is_some() {
            continue;
        }
        let Ok(lift) = crate::trimmed::face_domain(body, fk, band) else { continue };
        let mut rims = Vec::new();
        for l in crate::trimmed::every_loop(&lift) {
            let rows_all = l.rows();
            let nrows = rows_all.len();
            for (ri, row) in rows_all.iter().enumerate() {
                let holds_u = |r: &topo::pcurves::LiftedRow<f64>| r.pcurve.coordinate_line().filter(|h| h.line.axis == geom_brep::ChartAxis::U).map(|h| h.line.value);
                let joined = [holds_u(&rows_all[(ri + nrows - 1) % nrows]), holds_u(&rows_all[(ri + 1) % nrows])];
                let Some(held) = row.pcurve.coordinate_line() else { continue };
                if held.line.axis != geom_brep::ChartAxis::V {
                    continue;
                }
                let Some(he) = body.get_half_edge(row.half_edge) else { continue };
                let ts = &chords.params[&he.edge];
                rims.push(Rim { ek: he.edge, v: row.pcurve.eval(ts[0]).y, pcurve: row.pcurve.clone(), joined });
            }
        }
        if rims.len() >= 2 {
            faces.push((fk, k, rims));
        }
    }
    let before: HashMap<EdgeKey, usize> = faces
        .iter()
        .flat_map(|f| f.2.iter().map(|r| (r.ek, chords.params[&r.ek].len() - 1)))
        .collect();
    // (1): faces with two or more rims of differing v whose chord u's differ.
    for (fk, k, rims) in &faces {
        let us = |r: &Rim| -> Vec<u64> {
            let mut v: Vec<u64> = chords.params[&r.ek].iter().map(|&t| (u_at(&r.pcurve, t).rem_euclid(TAU) + 0.0).to_bits()).collect();
            v.sort_unstable();
            v
        };
        let vs: HashSet<u64> = rims.iter().map(|r| r.v.to_bits()).collect();
        if vs.len() < 2 {
            continue;
        }
        let differ = rims.iter().any(|a| rims.iter().any(|b| a.v != b.v && us(a) != us(b)));
        log(&format!("FACE\t{fk:?}\t{k}\trims={}\tdiffer={differ}", rims.len()));
    }
    let (mut reused, mut bisected, mut nonmono, mut near) = (0usize, 0usize, 0usize, 0usize);
    let original: HashMap<EdgeKey, Vec<u64>> = chords.params.iter().map(|(k, v)| (*k, v.iter().map(|t| t.to_bits()).collect())).collect();
    let mut passes = 0;
    for pass in 1..=8 {
        let mut gained = 0usize;
        for (fk, k, rims) in &faces {
            for a in rims {
                let ts_a = chords.params[&a.ek].clone();
                let (t0, t1) = (ts_a[0], ts_a[ts_a.len() - 1]);
                if !monotone(&a.pcurve, t0, t1) {
                    nonmono += 1;
                    continue;
                }
                let mut us_a: Vec<f64> = ts_a.iter().map(|&t| u_at(&a.pcurve, t)).collect();
                let mut add: Vec<f64> = Vec::new();
                for b in rims {
                    if b.v == a.v || b.ek == a.ek {
                        continue;
                    }
                    for &tb in &chords.params[&b.ek] {
                        let ub = u_at(&b.pcurve, tb);
                        let tb_orig = original[&b.ek].contains(&tb.to_bits());
                        // Already there, bitwise (mod 2π)?
                        if us_a.iter().any(|&x| (x - ub).rem_euclid(TAU) == 0.0) {
                            continue;
                        }
                        if let Some((&x, _)) = us_a.iter().map(|x| (x, ((x - ub + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0).abs())).find(|(_, d)| *d < 1e-9) {
                            near += 1;
                            let (va, ve) = crate::chords::edge_ends(body, a.ek)?;
                            let (vb, vf) = crate::chords::edge_ends(body, b.ek)?;
                            let shared = [va, ve].iter().filter(|z| [vb, vf].contains(z)).count();
                            if std::env::var_os("LANE_NEAR_DETAIL").is_some() {
                                let surface = body.face_surface(*fk).ok();
                                let frame = match &surface { Some(Surface::Cylinder { frame, .. } | Surface::Torus { frame, .. } | Surface::Cone { frame, .. } | Surface::Sphere { frame, .. }) => Some(*frame), _ => None };
                                let describe = |r: &Rim, u: f64| -> String {
                                    let ts = &chords.params[&r.ek];
                                    let ids = &chords.ids[&r.ek];
                                    let k = ts.iter().position(|&t| ((u_at(&r.pcurve, t) - u + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0).abs() < 1e-9).unwrap_or(usize::MAX);
                                    let n = ts.len() - 1;
                                    let (t0, t1) = (ts[0], ts[n]);
                                    let (t, p) = if k < ts.len() { (ts[k], positions[ids[k] as usize]) } else { (f64::NAN, Point3::new(f64::NAN, f64::NAN, f64::NAN)) };
                                    let az = frame.map(|f| { let (x, y, _) = f.local(p); y.atan2(x) }).unwrap_or(f64::NAN);
                                    let pc = format!("{:?}", r.pcurve); let pc: String = pc.chars().take(260).collect();
                                    format!("{:?} chords {n} pts {} t0 {:e} t1 {:e} u0 {:e} u1 {:e} | k {k} t {:e} (t-t0)/(t1-t0) {:e} k/n {:e} u {:e} az3d {:e} | {pc}", r.ek, n + 1, t0, t1, u_at(&r.pcurve, t0), u_at(&r.pcurve, t1), t, (t - t0) / (t1 - t0), k as f64 / n as f64, u_at(&r.pcurve, t), az)
                                };
                                log(&format!("DETAIL\t{fk:?}\t{k}\tA {}\tB {}", describe(a, x), describe(b, ub)));
                            }
                            if std::env::var_os("LANE_NEAR_GHI").is_some() {
                                let ends = |r: &Rim| -> String {
                                    let ts = &chords.params[&r.ek];
                                    let (t0, t1) = (ts[0], ts[ts.len() - 1]);
                                    let eu = [u_at(&r.pcurve, t0), u_at(&r.pcurve, t1)];
                                    (0..2).map(|e| match r.joined[e] {
                                        Some(h) => format!("end{e}: joined u={h:e} own={:e} bitequal={}", eu[e], (eu[e] - h).rem_euclid(TAU) == 0.0 || (h - eu[e]).rem_euclid(TAU) == 0.0),
                                        None => format!("end{e}: not joined own={:e}", eu[e]),
                                    }).collect::<Vec<_>>().join("; ")
                                };
                                let xa_orig = ts_a.iter().any(|&t| u_at(&a.pcurve, t) == x && original[&a.ek].contains(&t.to_bits()));
                                log(&format!("GHI\t{fk:?}\t{k}\tpass={pass}\t{:?}[{}]~{:?}[{}]\tbefore={}/{}\tsource={}\tA {}\tB {}", a.ek, original[&a.ek].len() - 1, b.ek, original[&b.ek].len() - 1, original[&a.ek].len() - 1, original[&b.ek].len() - 1, xa_orig && tb_orig, ends(a), ends(b)));
                            }
                            log(&format!("NEAR\t{fk:?}\t{k}\t{:?}~{:?}\tua={x:e}\tub={ub:e}\tdiff={:e}\tshared_ends={shared}\tcounts={}/{}\tskipped", a.ek, b.ek, x - ub, ts_a.len() - 1, chords.params[&b.ek].len() - 1));
                            continue;
                        }
                        let reuse = tb > t0.min(t1) && tb < t0.max(t1) && (u_at(&a.pcurve, tb) - ub).rem_euclid(TAU) == 0.0;
                        let t = if reuse { Some(tb) } else { t_for(&a.pcurve, t0, t1, ub) };
                        let Some(t) = t else { continue };
                        if ts_a.contains(&t) || add.contains(&t) {
                            continue;
                        }
                        if reuse { reused += 1 } else { bisected += 1 }
                        add.push(t);
                        us_a.push(u_at(&a.pcurve, t));
                    }
                }
                if add.is_empty() {
                    continue;
                }
                gained += add.len();
                let curve = crate::boundary::edge_curve(body, a.ek)?;
                let ids = &chords.ids[&a.ek];
                let mut merged: Vec<(f64, u32)> = ts_a.iter().copied().zip(ids.iter().copied()).collect();
                for t in add {
                    #[allow(clippy::cast_possible_truncation)]
                    let id = positions.len() as u32;
                    positions.push(curve.carrier().eval(t));
                    merged.push((t, id));
                }
                let asc = t1 > t0;
                merged.sort_by(|x, y| if asc { x.0.total_cmp(&y.0) } else { y.0.total_cmp(&x.0) });
                chords.params.insert(a.ek, merged.iter().map(|m| m.0).collect());
                chords.ids.insert(a.ek, merged.iter().map(|m| m.1).collect());
            }
        }
        passes = pass;
        if gained == 0 {
            break;
        }
        if pass == 8 {
            log("CAP\tnot closed after 8 passes");
        }
    }
    let mut s = String::new();
    for (ek, n) in &before {
        let after = chords.params[ek].len() - 1;
        if after != *n {
            let _ = write!(s, "{ek:?}:{n}->{after} ");
        }
    }
    log(&format!("BODY\tpasses={passes}\treused={reused}\tbisected={bisected}\tnonmonotone={nonmono}\tnear={near}\trims_cut={}", s.trim()));
    Ok(())
}
