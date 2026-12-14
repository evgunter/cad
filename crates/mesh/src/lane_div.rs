//! LANE SCRATCH PROBE — fork 12 "one division at the source": each run of
//! coaxial analytic faces (joined through shared coordinate-line rims)
//! divides its u axis once from the chart origin into n equal parts, n the
//! largest turn-equivalent count of its rims; each rim takes the division
//! points inside its arc plus its own ends; the columns are the division.
use std::collections::{HashMap, HashSet};
use std::io::Write as _;
use std::sync::Mutex;

use geom::Surface;
use geom_brep::{Channel, ChartAxis, Pcurve};
use geom_core::{Band, Point3};
use topo::{Body, EdgeKey, FaceKey};

use crate::chords::ChordPass;

const TAU: f64 = std::f64::consts::TAU;

/// Each face's division count, for the columns.
pub(crate) static FACE_N: Mutex<Option<HashMap<FaceKey, usize>>> = Mutex::new(None);
/// Each face's extra lines (rim ends), in its own chart u.
pub(crate) static FACE_EXTRA: Mutex<Option<HashMap<FaceKey, Vec<f64>>>> = Mutex::new(None);

pub(crate) fn face_extra(fk: FaceKey) -> Vec<f64> {
    FACE_EXTRA.lock().unwrap().as_ref().and_then(|m| m.get(&fk).cloned()).unwrap_or_default()
}

pub(crate) fn face_n(fk: FaceKey) -> Option<usize> {
    FACE_N.lock().unwrap().as_ref().and_then(|m| m.get(&fk).copied())
}
/// Each run face's chart phase against its run's origin face: a division
/// point at physical angle 2πk/n of the run reads u = 2πk/n + offset here.
pub(crate) static FACE_OFF: Mutex<Option<HashMap<FaceKey, f64>>> = Mutex::new(None);
pub(crate) fn face_off(fk: FaceKey) -> f64 {
    if std::env::var_os("LANE_DIV_PHASE").is_none() { return 0.0; }
    FACE_OFF.lock().unwrap().as_ref().and_then(|m| m.get(&fk).copied()).unwrap_or(0.0)
}

fn log(line: &str) {
    let Some(p) = std::env::var_os("LANE_CUT_LOG") else { return };
    let test = std::env::var("NEXTEST_TEST_NAME").unwrap_or_else(|_| "?".into());
    let label = crate::lane_probe::label();
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap();
    f.write_all(format!("{test}\t{label}\t{line}\n").as_bytes()).unwrap();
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

/// u = phase + w·t on an Angle channel: (phase, w).
fn affine_u(p: &Pcurve<f64>) -> Option<(f64, f64)> {
    match p {
        Pcurve::Harmonic { u: Channel::Angle { phase, winding }, .. } if *winding != 0 => {
            Some((*phase, f64::from(*winding)))
        }
        _ => None,
    }
}

struct Rim {
    fk: FaceKey,
    ek: EdgeKey,
    pcurve: Pcurve<f64>,
    /// The u held by the u-holding edges joined at the rim's start and end
    /// on this face (loop order), if any.
    joined: [Option<f64>; 2],
}

pub(crate) fn divide(
    body: &Body<f64>,
    band: Band,
    eps: f64,
    delta: f64,
    chords: &mut ChordPass,
    positions: &mut Vec<Point3<f64>>,
) -> Result<(), crate::types::TessellateError> {
    let mut rims: Vec<Rim> = Vec::new();
    let mut kinds: HashMap<FaceKey, &'static str> = HashMap::new();
    for (fk, _) in body.faces() {
        let Ok(surface) = body.face_surface(fk) else { continue };
        let k = kind(&surface);
        if k == "other" || surface.spline_chart().is_some() {
            continue;
        }
        kinds.insert(fk, k);
        let Ok(lift) = crate::trimmed::face_domain(body, fk, band) else { continue };
        for l in crate::trimmed::every_loop(&lift) {
            let rows = l.rows();
            let n = rows.len();
            for (i, row) in rows.iter().enumerate() {
                let Some(held) = row.pcurve.coordinate_line() else { continue };
                if held.line.axis != ChartAxis::V {
                    continue;
                }
                let Some(he) = body.get_half_edge(row.half_edge) else { continue };
                let ts = &chords.params[&he.edge];
                // Nonzero length: its u span is not nothing.
                if row.pcurve.eval(ts[0]).x == row.pcurve.eval(ts[ts.len() - 1]).x {
                    continue;
                }
                let holds_u = |r: &topo::pcurves::LiftedRow<f64>| {
                    r.pcurve.coordinate_line().filter(|h| h.line.axis == ChartAxis::U).map(|h| h.line.value)
                };
                let prev = holds_u(&rows[(i + n - 1) % n]);
                let next = holds_u(&rows[(i + 1) % n]);
                rims.push(Rim { fk, ek: he.edge, pcurve: row.pcurve.clone(), joined: [prev, next] });
            }
        }
    }
    // Runs: faces joined by a shared rim edge.
    let faces: Vec<FaceKey> = rims.iter().map(|r| r.fk).collect::<HashSet<_>>().into_iter().collect();
    let mut parent: HashMap<FaceKey, FaceKey> = faces.iter().map(|&f| (f, f)).collect();
    fn find(p: &mut HashMap<FaceKey, FaceKey>, x: FaceKey) -> FaceKey {
        let mut r = x;
        while p[&r] != r { r = p[&r]; }
        p.insert(x, r);
        r
    }
    let mut by_edge: HashMap<EdgeKey, Vec<usize>> = HashMap::new();
    for (i, r) in rims.iter().enumerate() {
        by_edge.entry(r.ek).or_default().push(i);
    }
    for idx in by_edge.values() {
        for w in idx.windows(2) {
            let (a, b) = (find(&mut parent, rims[w[0]].fk), find(&mut parent, rims[w[1]].fk));
            if a != b { parent.insert(a, b); }
        }
    }
    // Each run face's lattice count over a full turn on u, at its own step
    // after the angular cap (the step its sizing asks).
    let mut lattice_turn: HashMap<FaceKey, usize> = HashMap::new();
    for &f in &faces {
        let Ok(surface) = body.face_surface(f) else { continue };
        let Ok(row) = crate::chart_table::AnalyticRow::of(body, f, &surface) else { continue };
        let (hu, _) = crate::trimmed::arm_steps(&row, delta);
        if let Ok(n) = row.axis_count(ChartAxis::U, TAU, hu) { lattice_turn.insert(f, n); }
    }
    let by_step = std::env::var_os("LANE_DIV_SPANCOUNT").is_none();
    let mut run_src: HashMap<FaceKey, String> = HashMap::new();
    // Each run's n.
    let mut run_n: HashMap<FaceKey, usize> = HashMap::new();
    if by_step {
        for &f in &faces {
            let root = find(&mut parent, f);
            let Some(&n) = lattice_turn.get(&f) else { continue };
            let e = run_n.entry(root).or_insert(0);
            if n > *e { *e = n; run_src.insert(root, format!("lattice step of {f:?} ({})", kinds[&f])); }
        }
    }
    for r in rims.iter().filter(|_| !by_step) {
        let ts = &chords.params[&r.ek];
        let (t0, t1) = (ts[0], ts[ts.len() - 1]);
        let span = (r.pcurve.eval(t1).x - r.pcurve.eval(t0).x).abs();
        if span == 0.0 { continue; }
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let n = ((ts.len() - 1) as f64 * TAU / span).ceil() as usize;
        let root = find(&mut parent, r.fk);
        let e = run_n.entry(root).or_insert(0);
        *e = (*e).max(n);
    }
    let mut face_n: HashMap<FaceKey, usize> = HashMap::new();
    for &f in &faces {
        let root = find(&mut parent, f);
        if let Some(&n) = run_n.get(&root) { face_n.insert(f, n); }
    }
    // Phase offsets by BFS over shared rim edges from each run's root.
    let mut off: HashMap<FaceKey, f64> = HashMap::new();
    for &f in &faces {
        let root = find(&mut parent, f);
        if off.contains_key(&root) { continue; }
        off.insert(root, 0.0);
        let mut queue = vec![root];
        while let Some(g) = queue.pop() {
            for idx in by_edge.values() {
                let Some(&ia) = idx.iter().find(|&&i| rims[i].fk == g) else { continue };
                for &ib in idx {
                    let h = rims[ib].fk;
                    if off.contains_key(&h) { continue; }
                    let t = chords.params[&rims[ia].ek][0];
                    let d = rims[ib].pcurve.eval(t).x - rims[ia].pcurve.eval(t).x;
                    off.insert(h, off[&g] + d);
                    queue.push(h);
                }
            }
        }
    }
    let phase_on = std::env::var_os("LANE_DIV_PHASE").is_some();
    let offset = |f: FaceKey| if phase_on { off.get(&f).copied().unwrap_or(0.0) } else { 0.0 };
    // The ends-shared variants: a rim's ends as extra lines and chord points.
    let ends_mode = std::env::var("LANE_DIV_ENDS").unwrap_or_default();
    let mut extra: HashMap<FaceKey, Vec<f64>> = HashMap::new();
    if ends_mode == "face" || ends_mode == "run" {
        for r in &rims {
            let ts = &chords.params[&r.ek];
            let ends = [r.pcurve.eval(ts[0]).x, r.pcurve.eval(ts[ts.len() - 1]).x];
            let targets: Vec<FaceKey> = if ends_mode == "face" { vec![r.fk] } else {
                let root = find(&mut parent, r.fk);
                faces.iter().copied().filter(|&f| find(&mut parent, f) == root).collect()
            };
            for f in targets { extra.entry(f).or_default().extend(ends); }
        }
        for v in extra.values_mut() { v.sort_by(f64::total_cmp); v.dedup_by(|a, b| a.to_bits() == b.to_bits()); }
    }
    // Lay each rim edge once, from the first face that holds it.
    let mut done: HashSet<EdgeKey> = HashSet::new();
    let (mut eps_cmp, mut eps_dropped, mut nonaffine, mut origin_mismatch, mut joined_near) = (0usize, 0usize, 0usize, 0usize, 0usize);
    for r in &rims {
        // Origin check: every face holding this edge reads the same u at t.
        for &j in &by_edge[&r.ek] {
            let o = &rims[j];
            let t = chords.params[&r.ek][0];
            let d = (r.pcurve.eval(t).x - o.pcurve.eval(t).x).rem_euclid(TAU);
            let dd = ((r.pcurve.eval(t).x - offset(r.fk)) - (o.pcurve.eval(t).x - offset(o.fk))).rem_euclid(TAU);
            if dd != 0.0 && (TAU - dd) != 0.0 && d.min(TAU - d) > 0.0 {
                origin_mismatch += 1;
                let t1 = chords.params[&r.ek][chords.params[&r.ek].len() - 1];
                let d1 = (r.pcurve.eval(t1).x - o.pcurve.eval(t1).x).rem_euclid(TAU);
                let pc = |p: &Pcurve<f64>| { let x = format!("{:?}", p); x.chars().take(160).collect::<String>() };
                log(&format!("ORIGIN\t{:?}({})~{:?}({})\t{:?}\td_at_t0={d:e}\td_at_t1={d1:e}\tA {}\tB {}", r.fk, kinds[&r.fk], o.fk, kinds[&o.fk], r.ek, pc(&r.pcurve), pc(&o.pcurve)));
            }
        }
        if !done.insert(r.ek) { continue; }
        let Some(&n) = face_n.get(&r.fk) else { continue };
        let Some((phase, w)) = affine_u(&r.pcurve) else { nonaffine += 1; continue };
        let ts = chords.params[&r.ek].clone();
        let ids = chords.ids[&r.ek].clone();
        let (t0, t1) = (ts[0], ts[ts.len() - 1]);
        let (ua, ub) = (phase + w * t0, phase + w * t1);
        // The ends' u as the face reads them: a joined u-holding edge's, else the rim's own.
        let end_u = [r.joined[0].unwrap_or(ua), r.joined[1].unwrap_or(ub)];
        let joined = [r.joined[0].is_some(), r.joined[1].is_some()];
        let (lo, hi) = (ua.min(ub), ua.max(ub));
        let step = TAU / n as f64;
        let mut interior: Vec<f64> = Vec::new();
        let kmin = ((lo - offset(r.fk)) / step).floor() as i64 - 1;
        let kmax = ((hi - offset(r.fk)) / step).ceil() as i64 + 1;
        for k in kmin..=kmax {
            #[allow(clippy::cast_precision_loss)]
            let u = TAU * ((k as f64) / n as f64) + offset(r.fk);
            if !(u > lo && u < hi) { continue; }
            // A division point at an end vertex is that vertex.
            let mut drop = false;
            let all = std::env::var_os("LANE_DIV_EPS_ALL").is_some();
            let mode = std::env::var("LANE_DIV_END").unwrap_or_else(|_| "eps".into());
            if mode == "res" || mode == "all" {
                let curve = crate::boundary::edge_curve(body, r.ek)?;
                let p = curve.carrier().eval((u - phase) / w);
                for e in 0..2 {
                    let ev = positions[[ids[0], ids[ids.len() - 1]][e] as usize];
                    let dist = (p - ev).norm();
                    let allow = crate::cert::rounding_allowance(crate::cert::coordinate_scale([p, ev, ev]));
                    let eu = [ua, ub][e];
                    let du = ((u - eu + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0).abs();
                    if du == 0.0 { drop = true; }
                    else if mode == "res" && dist <= allow { drop = true; eps_cmp += 1; eps_dropped += 1; log(&format!("ERES\t{:?}\t{:?}\tdist={dist:e}\tallow={allow:e}\tdu={du:e}", r.fk, r.ek)); }
                    if du < step / 16.0 && du > 0.0 { log(&format!("ENDNEAR\t{:?}\t{:?}\tdu_steps={:e}\tdist={dist:e}\tallow={allow:e}\tmode={mode}\tdropped={}", r.fk, r.ek, du / step, drop)); }
                }
                if drop { continue; }
                interior.push(u);
                continue;
            }
            for e in 0..2 {
                for (eu, own) in [(end_u[e], false), ([ua, ub][e], true)] {
                    let d = ((u - eu + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0).abs();
                    if d == 0.0 { drop = true; }
                    else if (!joined[e] || all) && d <= eps * eu.abs().max(1.0) {
                        eps_cmp += 1; eps_dropped += 1; drop = true;
                        if joined[e] { joined_near += 1; log(&format!("JOINEDNEAR\t{:?}\t{:?}\tdiv_u={u:e}\theld_u={:e}\town_end_u={:e}\tvs_own={own}", r.fk, r.ek, end_u[e], [ua, ub][e])); }
                    }
                }
            }
            if drop { continue; }
            interior.push(u);
        }
        let mut extra_laid = 0usize;
        for &u0 in extra.get(&r.fk).map(Vec::as_slice).unwrap_or(&[]) {
            for m in -2..=2 {
                let u = u0 + f64::from(m) * TAU;
                if u > lo && u < hi && u != ua && u != ub && !interior.iter().any(|&x| x == u) {
                    if std::env::var("LANE_DIV_END").as_deref() == Ok("res") {
                        let curve = crate::boundary::edge_curve(body, r.ek)?;
                        let p = curve.carrier().eval((u - phase) / w);
                        let mut others: Vec<Point3<f64>> = vec![positions[ids[0] as usize], positions[ids[ids.len() - 1] as usize]];
                        others.extend(interior.iter().map(|&x| curve.carrier().eval((x - phase) / w)));
                        if let Some(q) = others.iter().find(|q| (p - **q).norm() <= crate::cert::rounding_allowance(crate::cert::coordinate_scale([p, **q, **q]))) {
                            log(&format!("ERES_END\t{:?}\t{:?}\timported u={u:e}\tdist={:e}", r.fk, r.ek, (p - *q).norm()));
                            continue;
                        }
                    }
                    interior.push(u);
                    extra_laid += 1;
                }
            }
        }
        let t_of = |u: f64| (u - phase) / w;
        let mut new_ts: Vec<f64> = interior.iter().map(|&u| t_of(u)).collect();
        let asc = t1 > t0;
        new_ts.sort_by(|a, b| if asc { a.total_cmp(b) } else { b.total_cmp(a) });
        let shortest = {
            let all: Vec<f64> = std::iter::once(ua).chain(interior.iter().copied()).chain(std::iter::once(ub)).collect::<Vec<_>>();
            let mut s: Vec<f64> = all.clone(); s.sort_by(f64::total_cmp);
            s.windows(2).map(|x| x[1] - x[0]).fold(f64::INFINITY, f64::min) / step
        };
        let curve = crate::boundary::edge_curve(body, r.ek)?;
        let bits = |p: Point3<f64>| (p.x.to_bits(), p.y.to_bits(), p.z.to_bits());
        let existing: HashMap<(u64, u64, u64), usize> = positions.iter().enumerate().map(|(i, p)| (bits(*p), i)).collect();
        let mut out_ts = vec![t0];
        let mut out_ids = vec![ids[0]];
        let old_ids: HashMap<u64, u32> = ts.iter().zip(ids.iter()).map(|(t, &i)| (t.to_bits(), i)).collect();
        let mut reused = 0usize;
        for t in new_ts {
            if let Some(&id) = old_ids.get(&t.to_bits()) {
                reused += 1;
                out_ts.push(t);
                out_ids.push(id);
                continue;
            }
            #[allow(clippy::cast_possible_truncation)]
            let id = positions.len() as u32;
            let p = curve.carrier().eval(t);
            if let Some(&j) = existing.get(&bits(p)) {
                log(&format!("DUP\t{:?}\t{:?}\tnew id {id} at t={t:e} u={:e}\tsame bits as existing id {j}\tpos=({:e},{:e},{:e})\trim ends u {ua:e} {ub:e} ids {} {}", r.fk, r.ek, phase + w * t, p.x, p.y, p.z, ids[0], ids[ids.len() - 1]));
            }
            positions.push(p);
            out_ts.push(t);
            out_ids.push(id);
        }
        out_ts.push(t1);
        out_ids.push(ids[ids.len() - 1]);
        let rim_turn = { let span = (ub - ua).abs(); ((ts.len() - 1) as f64 * TAU / span).ceil() as usize };
        let root = find(&mut parent, r.fk);
        log(&format!("DIVRIM\t{:?}\t{:?}\t{}\tn={n}\tbefore={}\tafter={}\tshortest_end_piece={:.4}\tjoined={:?}\tspan_deg={:.3}\trim_step_deg={:.3}\trim_turn_count={rim_turn}\tface_lattice_turn={:?}\tn_set_by={}\textra_laid={extra_laid}\tids_reused={reused}", r.fk, r.ek, kinds[&r.fk], ts.len() - 1, out_ts.len() - 1, shortest, joined, (ub - ua).abs().to_degrees(), ((ub - ua).abs() / (ts.len() - 1) as f64).to_degrees(), lattice_turn.get(&r.fk), run_src.get(&root).cloned().unwrap_or_default()));
        chords.params.insert(r.ek, out_ts);
        chords.ids.insert(r.ek, out_ids);
    }
    log(&format!("DIVBODY\truns={}\trims={}\teps_compared={eps_cmp}\teps_dropped={eps_dropped}\tnonaffine={nonaffine}\torigin_mismatch={origin_mismatch}\tjoined_near={joined_near}", run_n.len(), rims.len()));
    *FACE_N.lock().unwrap() = Some(face_n);
    *FACE_OFF.lock().unwrap() = Some(off);
    *FACE_EXTRA.lock().unwrap() = Some(extra);
    Ok(())
}
