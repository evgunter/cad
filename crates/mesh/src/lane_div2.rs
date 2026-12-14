//! LANE SCRATCH PROBE — fork 12, the consolidated one-division arm:
//! n from every lattice and every rim side of the run; floors per rim;
//! points the fold read cannot tell apart laid once, in space.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Write as _;
use std::sync::Mutex;

use geom::{Curve3, Surface};
use geom_brep::{Channel, ChartAxis, Pcurve};
use geom_core::{Band, Point3};
use topo::{Body, EdgeKey, FaceKey};

use crate::chords::ChordPass;

const TAU: f64 = std::f64::consts::TAU;

/// Each run face's laid columns, in its own chart u.
pub(crate) static FACE_COLS: Mutex<Option<HashMap<FaceKey, Vec<f64>>>> = Mutex::new(None);

pub(crate) static FACE_STEP: Mutex<Option<HashMap<FaceKey, f64>>> = Mutex::new(None);
pub(crate) fn face_step(fk: FaceKey) -> Option<f64> {
    FACE_STEP.lock().unwrap().as_ref().and_then(|m| m.get(&fk).copied())
}

pub(crate) fn face_cols(fk: FaceKey) -> Option<Vec<f64>> {
    FACE_COLS.lock().unwrap().as_ref().and_then(|m| m.get(&fk).cloned())
}

fn log(line: &str) {
    let Some(p) = std::env::var_os("LANE_CUT_LOG") else { return };
    let test = std::env::var("NEXTEST_TEST_NAME").unwrap_or_else(|_| "?".into());
    let label = crate::lane_probe::label();
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap();
    f.write_all(format!("{test}\t{label}\t{line}\n").as_bytes()).unwrap();
}

pub(crate) fn kind_pub(s: &Surface<f64>) -> &'static str { kind(s) }

fn kind(s: &Surface<f64>) -> &'static str {
    match s {
        Surface::Torus { .. } => "torus",
        Surface::Cylinder { .. } => "cylinder",
        Surface::Cone { .. } => "cone",
        Surface::Sphere { .. } => "sphere",
        Surface::Spindle { .. } if std::env::var_os("LANE_DIV2_SPINDLE").is_some() => "spindle",
        _ => "other",
    }
}

fn affine_u(p: &Pcurve<f64>) -> Option<(f64, f64)> {
    match p {
        Pcurve::Harmonic { u: Channel::Angle { phase, winding }, .. } if *winding != 0 => Some((*phase, f64::from(*winding))),
        _ => None,
    }
}

#[derive(Clone)]
struct Rim {
    fk: FaceKey,
    ek: EdgeKey,
    pcurve: Pcurve<f64>,
    /// u held by the u-holding edge joined at each end on this face.
    joined: [Option<f64>; 2],
}

fn allow(p: Point3<f64>, q: Point3<f64>) -> f64 {
    crate::cert::rounding_allowance(crate::cert::coordinate_scale([p, q, q]))
}

#[allow(clippy::too_many_lines)]
pub(crate) fn divide(
    body: &Body<f64>,
    band: Band,
    delta: f64,
    chords: &mut ChordPass,
    positions: &mut Vec<Point3<f64>>,
) -> Result<(), crate::types::TessellateError> {
    let ends_mode = std::env::var("LANE_DIV_ENDS").unwrap_or_default();
    let mut rims: Vec<Rim> = Vec::new();
    let mut kinds: HashMap<FaceKey, &'static str> = HashMap::new();
    for (fk, _) in body.faces() {
        let Ok(surface) = body.face_surface(fk) else { continue };
        let k = kind(&surface);
        log(&format!("DIV2FACE\t{fk:?}\t{k}\tspline={}\t{:?}", surface.spline_chart().is_some(), std::mem::discriminant(surface)));
        if k == "other" || surface.spline_chart().is_some() { continue; }
        kinds.insert(fk, k);
        let Ok(lift) = crate::trimmed::face_domain(body, fk, band) else { continue };
        for l in crate::trimmed::every_loop(&lift) {
            let rows = l.rows();
            let n = rows.len();
            for (i, row) in rows.iter().enumerate() {
                let Some(held) = row.pcurve.coordinate_line() else { continue };
                if held.line.axis != ChartAxis::V { continue; }
                let Some(he) = body.get_half_edge(row.half_edge) else { continue };
                let ts = &chords.params[&he.edge];
                // A rim: a boundary edge of nonzero length.
                let ids = &chords.ids[&he.edge];
                let (p0, p1) = (positions[ids[0] as usize], positions[ids[ids.len() - 1] as usize]);
                let len_zero = ts.len() <= 2 && (p0 - p1).norm() == 0.0 && row.pcurve.eval(ts[0]).x == row.pcurve.eval(ts[ts.len() - 1]).x;
                if len_zero || row.pcurve.eval(ts[0]).x == row.pcurve.eval(ts[ts.len() - 1]).x { continue; }
                let holds_u = |r: &topo::pcurves::LiftedRow<f64>| r.pcurve.coordinate_line().filter(|h| h.line.axis == ChartAxis::U).map(|h| h.line.value);
                let forward = body.get_edge(he.edge).is_some_and(|e| e.he_plus == row.half_edge);
                // Loop-order prev/next mapped onto the edge's t0/t1 ends.
                let (prev, next) = (holds_u(&rows[(i + n - 1) % n]), holds_u(&rows[(i + 1) % n]));
                let joined = if forward { [prev, next] } else { [next, prev] };
                rims.push(Rim { fk, ek: he.edge, pcurve: row.pcurve.clone(), joined });
            }
        }
    }
    // Runs over shared rim edges; root = least key.
    let mut faces: Vec<FaceKey> = rims.iter().map(|r| r.fk).collect::<HashSet<_>>().into_iter().collect();
    faces.sort();
    let mut by_edge: BTreeMap<EdgeKey, Vec<usize>> = BTreeMap::new();
    for (i, r) in rims.iter().enumerate() { by_edge.entry(r.ek).or_default().push(i); }
    let mut by_face: HashMap<FaceKey, Vec<usize>> = HashMap::new();
    for (i, r) in rims.iter().enumerate() { by_face.entry(r.fk).or_default().push(i); }
    let mut run_of: HashMap<FaceKey, FaceKey> = HashMap::new();
    let mut off: HashMap<FaceKey, f64> = HashMap::new();
    let mut disagree = 0usize;
    for &f in &faces {
        if run_of.contains_key(&f) { continue; }
        run_of.insert(f, f);
        off.insert(f, 0.0);
        let mut stack = vec![f];
        while let Some(g) = stack.pop() {
            for &ia in &by_face[&g] {
                for &ib in &by_edge[&rims[ia].ek] {
                    let h = rims[ib].fk;
                    if h == g { continue; }
                    let t = chords.params[&rims[ia].ek][0];
                    let d = off[&g] + rims[ib].pcurve.eval(t).x - rims[ia].pcurve.eval(t).x;
                    match off.get(&h) {
                        Some(&o) => {
                            let p = positions[chords.ids[&rims[ia].ek][0] as usize];
                            let rho = (p - Point3::origin()).norm().max(1e-300);
                            let dd = ((o - d + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0).abs();
                            if dd * rho > allow(p, p) { disagree += 1; }
                        }
                        None => { off.insert(h, d); run_of.insert(h, f); stack.push(h); }
                    }
                }
            }
        }
    }
    // n: every lattice of the run and every side of every rim (its carrier's
    // own sagitta step; each analytic face on the edge is a lattice above).
    let mut lattice_turn: HashMap<FaceKey, usize> = HashMap::new();
    for &f in &faces {
        let Ok(surface) = body.face_surface(f) else { continue };
        let Ok(row) = crate::chart_table::AnalyticRow::of(body, f, &surface) else { continue };
        let (hu, _) = crate::trimmed::arm_steps(&row, delta);
        if let Ok(n) = row.axis_count(ChartAxis::U, TAU, hu) { lattice_turn.insert(f, n); }
    }
    let mut run_n: HashMap<FaceKey, (usize, String)> = HashMap::new();
    let mut bump = |root: FaceKey, n: usize, why: String| {
        let e = run_n.entry(root).or_insert((0, String::new()));
        if n > e.0 { *e = (n, why); }
    };
    for &f in &faces {
        if let Some(&n) = lattice_turn.get(&f) { bump(run_of[&f], n, format!("lattice of {f:?} ({})", kinds[&f])); }
    }
    for r in &rims {
        let curve = crate::boundary::edge_curve(body, r.ek)?;
        if let Curve3::Circle(..) = curve.carrier() {
            let rad = crate::chords::circle_radius(curve.carrier());
            if let Ok(n) = crate::sizing::turn_count(TAU, crate::sizing::sagitta_step(delta, rad)) {
                bump(run_of[&r.fk], n, format!("carrier of {:?}", r.ek));
            }
        }
    }
    // Floors: a rim whose own count is more than its step asks (carrier
    // share and each face's lattice over its span) and more than the
    // division gives it keeps its own points, as ends.
    let mut extra: HashMap<FaceKey, Vec<(f64, bool)>> = HashMap::new(); // (u, identity-held)
    let mut floor_pts: HashMap<EdgeKey, Vec<f64>> = HashMap::new(); // edge -> u (laying face chart of rims[first])
    let mut done_floor: HashSet<EdgeKey> = HashSet::new();
    for r in &rims {
        if !done_floor.insert(r.ek) { continue; }
        let ts = &chords.params[&r.ek];
        let (t0, t1) = (ts[0], ts[ts.len() - 1]);
        let (ua, ub) = (r.pcurve.eval(t0).x, r.pcurve.eval(t1).x);
        let span = (ub - ua).abs();
        let before = ts.len() - 1;
        let n = run_n[&run_of[&r.fk]].0;
        let curve = crate::boundary::edge_curve(body, r.ek)?;
        let mut ask = 1usize;
        if let Curve3::Circle(..) = curve.carrier() {
            let rad = crate::chords::circle_radius(curve.carrier());
            ask = ask.max(crate::sizing::turn_count(span, crate::sizing::sagitta_step(delta, rad)).unwrap_or(1));
        }
        for &j in &by_edge[&r.ek] {
            let f = rims[j].fk;
            if let Ok(surface) = body.face_surface(f) && let Ok(row) = crate::chart_table::AnalyticRow::of(body, f, &surface) {
                let (hu, _) = crate::trimmed::arm_steps(&row, delta);
                ask = ask.max(row.axis_count(ChartAxis::U, span, hu).unwrap_or(1));
            }
        }
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]
        let gives = {
            let o = off[&r.fk];
            let (lo, hi) = (ua.min(ub), ua.max(ub));
            let k0 = ((lo - o) / TAU * n as f64).floor() as i64;
            let k1 = ((hi - o) / TAU * n as f64).ceil() as i64;
            (k0..=k1).filter(|&k| { let u = TAU * (k as f64 / n as f64) + o; u > lo && u < hi }).count() + 1
        };
        let kind_short = if before > gives { if before > ask { "floor" } else { "step" } } else { "" };
        if !kind_short.is_empty() {
            log(&format!("SHORT\t{:?}\t{:?}\t{}\t{kind_short}\tbefore={before}\tstep_ask={ask}\tdivision_gives={gives}\tspan_deg={:.3}", r.fk, r.ek, kinds[&r.fk], span.to_degrees()));
        }
        if kind_short == "floor" {
            let us: Vec<f64> = ts[1..ts.len() - 1].iter().map(|&t| r.pcurve.eval(t).x).collect();
            floor_pts.insert(r.ek, us.clone());
            let targets: Vec<FaceKey> = if std::env::var_os("LANE_DIV2_FLOORRUN").is_some() {
                faces.iter().copied().filter(|f| run_of[f] == run_of[&r.fk]).collect()
            } else { by_edge[&r.ek].iter().map(|&j| rims[j].fk).collect() };
            for f in targets {
                let shift = off[&f] - off[&r.fk];
                extra.entry(f).or_default().extend(us.iter().map(|&u| (u + shift, false)));
            }
        }
    }
    // Ends as lines (c: own face; b: the run).
    if ends_mode == "face" || ends_mode == "run" {
        for r in &rims {
            let ts = &chords.params[&r.ek];
            let ends = [(r.joined[0].unwrap_or(r.pcurve.eval(ts[0]).x), r.joined[0].is_some()), (r.joined[1].unwrap_or(r.pcurve.eval(ts[ts.len() - 1]).x), r.joined[1].is_some())];
            let targets: Vec<FaceKey> = if ends_mode == "face" { vec![r.fk] } else { faces.iter().copied().filter(|f| run_of[f] == run_of[&r.fk]).collect() };
            for f in targets {
                let shift = off[&f] - off[&r.fk];
                extra.entry(f).or_default().extend(ends.iter().map(|&(u, h)| (u + shift, h)));
            }
        }
    }
    // Each face's columns: the division and its extras, laid once.
    let mut cols: HashMap<FaceKey, Vec<f64>> = HashMap::new();
    let mut merged_cols = 0usize;
    for &f in &faces {
        let n = run_n[&run_of[&f]].0;
        let o = off[&f];
        // The face's smallest rim radius and largest coordinate, for the fold read's bound.
        let mut rho = f64::INFINITY;
        let mut scale = 0.0f64;
        for &i in &by_face[&f] {
            let ids = &chords.ids[&rims[i].ek];
            for &id in [ids[0], ids[ids.len() - 1]].iter() {
                let p = positions[id as usize];
                scale = scale.max((p - Point3::origin()).norm());
            }
            let curve = crate::boundary::edge_curve(body, rims[i].ek)?;
            if let Curve3::Circle(..) = curve.carrier() { rho = rho.min(crate::chords::circle_radius(curve.carrier())); }
        }
        let tol_u = crate::cert::rounding_allowance(scale) / rho;
        let mut cand: Vec<(f64, u8)> = Vec::new(); // (u, priority: 0 identity, 1 end/floor, 2 division)
        #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
        for k in -(n as i64) * 3..=(n as i64) * 3 { cand.push((TAU * (k as f64 / n as f64) + o, 2)); }
        for &(u, h) in extra.get(&f).map(Vec::as_slice).unwrap_or(&[]) {
            for m in -2..=2 { cand.push((u + f64::from(m) * TAU, if h { 0 } else { 2 })); }
        }
        cand.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut out: Vec<f64> = Vec::new();
        let mut i = 0;
        while i < cand.len() {
            let mut j = i;
            while j + 1 < cand.len() && cand[j + 1].0 - cand[j].0 <= tol_u { j += 1; }
            let cluster = &cand[i..=j];
            if cluster.len() > 1 && cluster.iter().any(|c| c.0 != cluster[0].0) { merged_cols += 1; }
            let best = cluster.iter().min_by(|a, b| a.1.cmp(&b.1).then(a.0.total_cmp(&b.0))).unwrap().0;
            out.push(best);
            i = j + 1;
        }
        cols.insert(f, out);
    }
    // Each rim edge: the columns of every face holding it, in the laying
    // face's chart; its own ends serve; points within the fold read's
    // bound in space of an end or of each other are laid once.
    let (mut nonaffine, mut end_served, mut once) = (0usize, 0usize, 0usize);
    let mut done: HashSet<EdgeKey> = HashSet::new();
    for (ri, r) in rims.iter().enumerate() {
        let _ = ri;
        if !done.insert(r.ek) { continue; }
        let Some((phase, w)) = affine_u(&r.pcurve) else { nonaffine += 1; continue };
        let ts = chords.params[&r.ek].clone();
        let ids = chords.ids[&r.ek].clone();
        let (t0, t1) = (ts[0], ts[ts.len() - 1]);
        let (ua, ub) = (phase + w * t0, phase + w * t1);
        let (lo, hi) = (ua.min(ub), ua.max(ub));
        let curve = crate::boundary::edge_curve(body, r.ek)?;
        let e0 = positions[ids[0] as usize];
        let e1 = positions[ids[ids.len() - 1] as usize];
        let mut us: Vec<f64> = Vec::new();
        for &j in &by_edge[&r.ek] {
            let f = rims[j].fk;
            let shift = off[&r.fk] - off[&f];
            for &c in &cols[&f] {
                let u = c + shift;
                if u > lo && u < hi { us.push(u); }
            }
        }
        us.sort_by(f64::total_cmp);
        us.dedup_by(|a, b| a.to_bits() == b.to_bits());
        let mut laid: Vec<(f64, Point3<f64>)> = Vec::new();
        for u in us {
            let t = (u - phase) / w;
            let p = curve.carrier().eval(t);
            if (p - e0).norm() <= allow(p, e0) || (p - e1).norm() <= allow(p, e1) { end_served += 1; continue; }
            if let Some(&(_, q)) = laid.last() && (p - q).norm() <= allow(p, q) { once += 1; continue; }
            laid.push((u, p));
        }
        let asc = t1 > t0;
        let mut new: Vec<(f64, Point3<f64>)> = laid.into_iter().map(|(u, p)| ((u - phase) / w, p)).collect();
        new.sort_by(|a, b| if asc { a.0.total_cmp(&b.0) } else { b.0.total_cmp(&a.0) });
        let old_ids: HashMap<u64, u32> = ts.iter().zip(ids.iter()).map(|(t, &i)| (t.to_bits(), i)).collect();
        let mut out_ts = vec![t0];
        let mut out_ids = vec![ids[0]];
        for (t, p) in new {
            let id = if let Some(&id) = old_ids.get(&t.to_bits()) { id } else {
                #[allow(clippy::cast_possible_truncation)]
                let id = positions.len() as u32;
                positions.push(p);
                id
            };
            out_ts.push(t);
            out_ids.push(id);
        }
        out_ts.push(t1);
        out_ids.push(ids[ids.len() - 1]);
        let step = TAU / run_n[&run_of[&r.fk]].0 as f64;
        let mut su: Vec<f64> = out_ts.iter().map(|&t| phase + w * t).collect();
        su.sort_by(f64::total_cmp);
        let shortest = su.windows(2).map(|x| x[1] - x[0]).fold(f64::INFINITY, f64::min) / step;
        log(&format!("DIV2RIM\t{:?}\t{:?}\t{}\tn={}\tn_set_by={}\tbefore={}\tafter={}\tshortest_piece_steps={shortest:.3e}\tjoined={:?}", r.fk, r.ek, kinds[&r.fk], run_n[&run_of[&r.fk]].0, run_n[&run_of[&r.fk]].1, ts.len() - 1, out_ts.len() - 1, [r.joined[0].is_some(), r.joined[1].is_some()]));
        chords.params.insert(r.ek, out_ts);
        chords.ids.insert(r.ek, out_ids);
    }
    let mut offs: Vec<String> = faces.iter().map(|f| format!("{f:?}:{:e}", off[f])).collect();
    offs.sort();
    log(&format!("DIV2OFF\t{}", offs.join(" ")));
    log(&format!("DIV2BODY\truns={}\trims={}\tfaces={}\troute_disagree={disagree}\tnonaffine={nonaffine}\tend_served={end_served}\tlaid_once={once}\tcols_merged={merged_cols}", faces.iter().filter(|f| run_of[f] == **f).count(), rims.len(), faces.len()));
    #[allow(clippy::cast_precision_loss)]
    let steps: HashMap<FaceKey, f64> = faces.iter().map(|f| (*f, TAU / run_n[&run_of[f]].0 as f64)).collect();
    *FACE_STEP.lock().unwrap() = Some(steps);
    *FACE_COLS.lock().unwrap() = Some(cols);
    Ok(())
}
