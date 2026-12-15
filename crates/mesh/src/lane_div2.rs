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

use crate::chords::{edge_ends, ChordPass};

const TAU: f64 = std::f64::consts::TAU;

/// Each run face's laid columns, in its own chart u.
pub(crate) static FACE_COLS: Mutex<Option<HashMap<FaceKey, Vec<f64>>>> = Mutex::new(None);

thread_local! {
    static DROPPED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static FRAC_SERVED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static OWNED_SKIP: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static DECLINED_C2: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// LANE_C2 (case 2): pass 1 records each unlaid node and its displacing
/// edges; pass 2 declines the division points those records trigger.
#[derive(Clone, Debug)]
pub(crate) struct Unlaid {
    pub(crate) fk: FaceKey,
    pub(crate) u: f64,
    pub(crate) v: f64,
    pub(crate) rows: Vec<f64>,
    pub(crate) edge: EdgeKey,
    pub(crate) edge_u: (f64, f64),
    pub(crate) du: f64,
    /// The clearance met this node's box with a side of the edge only, no point of it inside.
    pub(crate) side_only: bool,
    /// The displacing side's two polygon point ids.
    pub(crate) ids: [u32; 2],
}
/// A folded triangle of a face's first attempt: (boundary?, id, u, v) per corner.
#[derive(Clone, Debug)]
pub(crate) struct FoldRec { pub(crate) fk: FaceKey, pub(crate) corners: Vec<(bool, u32, f64, f64)> }
thread_local! {
    static FOLDS: std::cell::RefCell<Option<Vec<FoldRec>>> = const { std::cell::RefCell::new(None) };
    static FOLDS_FROM: std::cell::RefCell<Option<Vec<FoldRec>>> = const { std::cell::RefCell::new(None) };
}
pub(crate) fn record_fold(fk: FaceKey, corners: Vec<(bool, u32, f64, f64)>) { FOLDS.with(|r| if let Some(v) = r.borrow_mut().as_mut() { v.push(FoldRec { fk, corners }); }); }
thread_local! { static NO_CULPRIT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
pub(crate) fn note_no_culprit() { NO_CULPRIT.with(|c| c.set(c.get() + 1)); }
thread_local! {
    static RECORD: std::cell::RefCell<Option<Vec<Unlaid>>> = const { std::cell::RefCell::new(None) };
    static DECLINE_FROM: std::cell::RefCell<Option<Vec<Unlaid>>> = const { std::cell::RefCell::new(None) };
}
pub(crate) fn recording() -> bool { RECORD.with(|r| r.borrow().is_some()) }
pub(crate) fn record(u: Unlaid) { RECORD.with(|r| if let Some(v) = r.borrow_mut().as_mut() { v.push(u); }); }
pub(crate) fn start_recording() { RECORD.with(|r| *r.borrow_mut() = Some(Vec::new())); FOLDS.with(|r| *r.borrow_mut() = Some(Vec::new())); }
pub(crate) fn finish_recording() {
    let v = RECORD.with(|r| r.borrow_mut().take()); DECLINE_FROM.with(|d| *d.borrow_mut() = v);
    let f = FOLDS.with(|r| r.borrow_mut().take()); FOLDS_FROM.with(|d| *d.borrow_mut() = f);
}
thread_local! { static PASS: std::cell::Cell<u8> = const { std::cell::Cell::new(1) }; }
pub(crate) fn set_pass(p: u8) { PASS.with(|c| c.set(p)); }
/// Record during a pass that still declines from the previous record.
pub(crate) fn start_recording_keep() { RECORD.with(|r| *r.borrow_mut() = Some(Vec::new())); FOLDS.with(|r| *r.borrow_mut() = Some(Vec::new())); }
pub(crate) fn clear_decline() { DECLINE_FROM.with(|d| *d.borrow_mut() = None); }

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

/// LANE_TAU: the fraction of the division's step within which a division
/// point beside an undroppable line is not laid ("2^-20", "1/16", "1/8").
fn tau_frac() -> Option<f64> {
    let s = std::env::var("LANE_TAU").ok()?;
    if s == "R2" { return Some(f64::NAN); }
    Some(if let Some(e) = s.strip_prefix("2^-") { 2f64.powi(-e.parse::<i32>().unwrap()) }
         else if let Some((a, b)) = s.split_once('/') { a.parse::<f64>().unwrap() / b.parse::<f64>().unwrap() }
         else { s.parse().unwrap() })
}

/// LANE_R2: two undroppable lines within this (in u) are one. `one` is one
/// rounding allowance in u at the face's scale and least rim radius.
fn r2_tol_u(one: f64, step: f64) -> f64 {
    match std::env::var("LANE_R2").ok().as_deref() {
        None | Some("K1") => one,
        Some("K16") => 16.0 * one,
        Some("K1024") => 1024.0 * one,
        Some("FRAC" | "F1") => one.max(2f64.powi(-20) * step),
        Some("F16") => (16.0 * one).max(2f64.powi(-20) * step),
        Some("F1024") => (1024.0 * one).max(2f64.powi(-20) * step),
        Some(x) if x.starts_with('U') => x[1..].parse::<f64>().unwrap(),
        Some(x) => panic!("LANE_R2={x}"),
    }
}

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
    if std::env::var_os("LANE_REV").is_some() { rims.reverse(); }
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
    let mut extra: HashMap<FaceKey, Vec<(f64, bool, u8, bool)>> = HashMap::new(); // (u, identity-held, kind: 1 end, 2 floor, own)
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
                extra.entry(f).or_default().extend(us.iter().map(|&u| (u + shift, false, 2u8, f == r.fk)));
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
                extra.entry(f).or_default().extend(ends.iter().map(|&(u, h)| (u + shift, h, 1u8, f == r.fk)));
            }
        }
    }
    // LANE_C2 pass 2: classify each node pass 1 left unlaid on a division
    // line, and decline the division points of case 2 (the displacing edge
    // meets a rim carrying the point, without crossing the line).
    let mut declined: Vec<(FaceKey, f64)> = Vec::new(); // (run root, theta)
    if let Some(recs) = DECLINE_FROM.with(|d| d.borrow().clone()) {
        let mut seen: HashSet<(FaceKey, u64, u64, EdgeKey)> = HashSet::new();
        for rec in &recs {
            let Some(&o) = off.get(&rec.fk) else { continue };
            let root = run_of[&rec.fk];
            let n = run_n[&root].0;
            #[allow(clippy::cast_precision_loss)]
            let step = TAU / n as f64;
            // Is rec.u a division line of this face?
            #[allow(clippy::cast_possible_truncation)]
            let k = ((rec.u - o) / step).round() as i64;
            #[allow(clippy::cast_precision_loss)]
            let ud = TAU * (k as f64 / n as f64) + o;
            if (ud - rec.u).abs() > 1e-12 { continue; }
            if !seen.insert((rec.fk, rec.u.to_bits(), rec.v.to_bits(), rec.edge)) { continue; }
            // Rims of this face carrying the point (u inside the span).
            let carriers: Vec<usize> = by_face[&rec.fk].iter().copied().filter(|&i| {
                let ts = &chords.params[&rims[i].ek];
                let (a, b) = (rims[i].pcurve.eval(ts[0]).x, rims[i].pcurve.eval(ts[ts.len() - 1]).x);
                rec.u > a.min(b) && rec.u < a.max(b) && rims[i].ek != rec.edge
            }).collect();
            if carriers.is_empty() { continue; }
            let crosses = rec.u > rec.edge_u.0 && rec.u < rec.edge_u.1;
            let ends_e = edge_ends(body, rec.edge).ok();
            let meets: Vec<usize> = carriers.iter().copied().filter(|&i| {
                match (ends_e, edge_ends(body, rims[i].ek).ok()) {
                    (Some((a, b)), Some((c, d))) => a == c || a == d || b == c || b == d,
                    _ => false,
                }
            }).collect();
            let case = if crosses { 1 } else if !meets.is_empty() { 2 } else { 3 };
            // LANE_C3 (a): a first-attempt fold on this face with a corner at
            // the displacing side's point and a corner on the line.
            let folds = FOLDS_FROM.with(|d| d.borrow().clone()).unwrap_or_default();
            let on_line = |u: f64| (u - rec.u).abs() <= 1e-12 * rec.u.abs().max(1.0);
            let fold_here: Vec<String> = folds.iter().filter(|f| f.fk == rec.fk && f.corners.iter().any(|c| on_line(c.2))).map(|f| f.corners.iter().map(|c| format!("{}{}({:.4},{:.3})", if c.0 { "B" } else { "N" }, if c.0 { c.1.to_string() } else { String::new() }, c.2.to_degrees(), c.3.to_degrees())).collect::<Vec<_>>().join(" ")).collect();
            let cond_a = folds.iter().any(|f| f.fk == rec.fk && f.corners.iter().any(|c| c.0 && rec.ids.contains(&c.1)) && f.corners.iter().any(|c| on_line(c.2) && !(c.0 && rec.ids.contains(&c.1))));
            // (c): the piece left (one step plus the end's distance) within
            // sizing::turn_step(sizing::sagitta_step(delta, rim radius)).
            let (piece, bound) = meets.iter().map(|&i| {
                let ts = &chords.params[&rims[i].ek];
                let (a, b) = (rims[i].pcurve.eval(ts[0]).x, rims[i].pcurve.eval(ts[ts.len() - 1]).x);
                let ed = (rec.u - a).abs().min((rec.u - b).abs());
                let rad = crate::boundary::edge_curve(body, rims[i].ek).ok().map(|c| crate::chords::circle_radius(c.carrier())).unwrap_or(f64::NAN);
                (step + ed, crate::sizing::turn_step(crate::sizing::sagitta_step(delta, rad)))
            }).fold((0.0f64, f64::INFINITY), |(p, bd), (q, c)| (p.max(q), bd.min(c)));
            let cond_c = piece <= bound;
            let bucket = if case != 2 { "kept" } else if !cond_a { "no_fold" } else if cond_c { "decline" } else { "ab_not_c" };
            log(&format!("DIV2C3\tpass={}\t{:?}\tline_deg={:.4}\tv_deg={:.3}\tcase={case}\tbucket={bucket}\tpiece_steps={:.4}\tbound_steps={:.4}\tsag_step_steps={:.4}\tfolds_at_line={}\t{}", PASS.with(std::cell::Cell::get), rec.fk, rec.u.to_degrees(), rec.v.to_degrees(), piece / step, bound / step,
                meets.first().map(|&i| crate::boundary::edge_curve(body, rims[i].ek).ok().map(|c| crate::sizing::sagitta_step(delta, crate::chords::circle_radius(c.carrier())) / step).unwrap_or(f64::NAN)).unwrap_or(f64::NAN),
                fold_here.len(), fold_here.join(" | ")));
            // The row's index from the nearest rim (0 = beside it).
            let ri = rec.rows.iter().position(|&v| v == rec.v).unwrap_or(0);
            let row_idx = ri.min(rec.rows.len().saturating_sub(1) - ri);
            let gap = if rec.rows.len() > 1 { (rec.rows[1] - rec.rows[0]).abs() } else { f64::NAN };
            // The carrying rim's end distance to the point, in steps.
            let end_d = carriers.iter().map(|&i| {
                let ts = &chords.params[&rims[i].ek];
                let (a, b) = (rims[i].pcurve.eval(ts[0]).x, rims[i].pcurve.eval(ts[ts.len() - 1]).x);
                (rec.u - a).abs().min((rec.u - b).abs()) / step
            }).fold(f64::INFINITY, f64::min);
            let minor = match body.face_surface(rec.fk) { Ok(Surface::Torus { ring, .. }) => ring.minor_radius(), _ => f64::NAN };
            log(&format!("DIV2C2\tpass={}\tcase={case}\t{:?}\tline_deg={:.4}\tv_deg={:.3}\trow_from_rim={row_idx}\trow_gap_deg={:.3}\tedge={:?}\toffset_deg={:.4}\toffset_over_minor={:.4e}\tend_dist_steps={end_d:.4}\tminor={minor:e}\tside_only={}",
                PASS.with(std::cell::Cell::get), rec.fk, rec.u.to_degrees(), rec.v.to_degrees(), gap.to_degrees(), rec.edge, rec.du.to_degrees(), rec.du.abs() / minor, rec.side_only));
            if case == 2 && (!std::env::var_os("LANE_C3").is_some() || (cond_a && cond_c)) {
                let th = (rec.u - o).rem_euclid(TAU);
                if !declined.iter().any(|&(r, t)| r == root && ((t - th).abs() < 1e-12 || ((t - th).abs() - TAU).abs() < 1e-12)) { declined.push((root, th)); }
            }
        }
        log(&format!("DIV2C2BODY\tpass={}\tno_culprit_unlaid={}\tdeclined={}\tthetas={:?}", PASS.with(std::cell::Cell::get), NO_CULPRIT.with(|c| c.replace(0)), declined.len(), declined.iter().map(|d| format!("{:.6}", d.1.to_degrees())).collect::<Vec<_>>()));
    }
    // Each face's columns: the division and its extras, laid once.
    let mut cols: HashMap<FaceKey, Vec<f64>> = HashMap::new();
    let mut merged_cols = 0usize;
    // LANE_R2C: the corrected clause. Undroppable lines (rim ends, floor
    // points) are clustered ONCE per run, in the run's angle theta = u - off;
    // each cluster is one line, at its least member (ties by rim index), on
    // every face of the run.
    let r2c = std::env::var_os("LANE_R2C").is_some();
    // Per face tol_u (allowance / least rim radius), for the run threshold.
    let mut face_tol: HashMap<FaceKey, f64> = HashMap::new();
    for &f in &faces {
        let (mut rho, mut scale) = (f64::INFINITY, 0.0f64);
        for &i in &by_face[&f] {
            let ids = &chords.ids[&rims[i].ek];
            for &id in [ids[0], ids[ids.len() - 1]].iter() { scale = scale.max((positions[id as usize] - Point3::origin()).norm()); }
            let curve = crate::boundary::edge_curve(body, rims[i].ek)?;
            if let Curve3::Circle(..) = curve.carrier() { rho = rho.min(crate::chords::circle_radius(curve.carrier())); }
        }
        face_tol.insert(f, crate::cert::rounding_allowance(scale) / rho);
    }
    // (theta, u in the source chart incl. turn, source face, source rim index, edge)
    type Member = (f64, f64, FaceKey, usize, EdgeKey);
    let mut run_clusters: HashMap<FaceKey, Vec<Vec<Member>>> = HashMap::new();
    let mut run_r2: HashMap<FaceKey, f64> = HashMap::new();
    if r2c {
        let mut members: HashMap<FaceKey, Vec<Member>> = HashMap::new();
        for (ri, r) in rims.iter().enumerate() {
            let ts = &chords.params[&r.ek];
            let mut us = vec![r.joined[0].unwrap_or(r.pcurve.eval(ts[0]).x), r.joined[1].unwrap_or(r.pcurve.eval(ts[ts.len() - 1]).x)];
            if let Some(fp) = floor_pts.get(&r.ek) && by_edge[&r.ek][0] == ri { us.extend(fp.iter().copied()); }
            for u in us {
                // One copy per member, its angle taken into [0, 2π).
                let th = u - off[&r.fk];
                let k = (th / TAU).floor();
                let uu = u - k * TAU;
                members.entry(run_of[&r.fk]).or_default().push((th - k * TAU, uu, r.fk, ri, r.ek));
            }
        }
        for (root, mut ms) in members {
            ms.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.3.cmp(&b.3)));
            ms.dedup_by(|a, b| a.0.to_bits() == b.0.to_bits() && a.4 == b.4);
            // Start just after the widest gap round the turn (the least
            // angle breaks a tie), and read the turn from there.
            if ms.len() > 1 {
                let nm = ms.len();
                let mut best = (f64::NEG_INFINITY, 0usize);
                for k in 0..nm {
                    let next = (k + 1) % nm;
                    let gap = if next == 0 { ms[0].0 + TAU - ms[nm - 1].0 } else { ms[next].0 - ms[k].0 };
                    if gap > best.0 { best = (gap, next); }
                }
                let start = best.1;
                let mut rot: Vec<Member> = ms[start..].to_vec();
                rot.extend(ms[..start].iter().map(|c| (c.0 + TAU, c.1 + TAU, c.2, c.3, c.4)));
                ms = rot;
            }
            #[allow(clippy::cast_precision_loss)]
            let step = TAU / run_n[&root].0 as f64;
            let tol = faces.iter().filter(|f| run_of[*f] == root).map(|f| face_tol[f]).fold(0.0f64, f64::max);
            let r2 = r2_tol_u(tol, step);
            run_r2.insert(root, r2);
            let mut cls: Vec<Vec<Member>> = Vec::new();
            let mut i = 0;
            let chained = std::env::var_os("LANE_R2C_CHAIN").is_some();
            while i < ms.len() {
                let mut j = i;
                // Anchored: every later line within r2 of the FIRST (chained only under LANE_R2C_CHAIN).
                while j + 1 < ms.len() && ms[j + 1].0 - if chained { ms[j].0 } else { ms[i].0 } <= r2 { j += 1; }
                let cl = ms[i..=j].to_vec();
                if cl.iter().any(|c| c.0 != cl[0].0 || c.3 != cl[0].3) && cl[0].0.abs() < TAU {
                    log(&format!("DIV2CLUSTER\trun={root:?}\tline_theta={:e}\tline_src={:?}/{:?}\twidth_theta={:e}\tmembers={}", cl[0].0, cl[0].2, cl[0].4, cl[cl.len() - 1].0 - cl[0].0,
                        cl.iter().map(|c| format!("{:e}@{:?}/{:?}", c.0, c.2, c.4)).collect::<Vec<_>>().join(",")));
                }
                for m in -2..=2 {
                    let sh = f64::from(m) * TAU;
                    cls.push(cl.iter().map(|c| (c.0 + sh, c.1 + sh, c.2, c.3, c.4)).collect());
                }
                i = j + 1;
            }
            run_clusters.insert(root, cls);
        }
    }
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
        #[allow(clippy::cast_precision_loss)]
        let step = TAU / n as f64;
        let tau = tau_frac();
        let r2 = r2_tol_u(tol_u, step);
        // The undroppable lines (ends, floor points), each turn copy, with ownership.
        let mut und: Vec<(f64, bool, bool)> = Vec::new(); // (u, identity-held, own)
        for &(u, h, _kd, own) in extra.get(&f).map(Vec::as_slice).unwrap_or(&[]) {
            for m in -2..=2 { und.push((u + f64::from(m) * TAU, h, own)); }
        }
        und.sort_by(|a, b| a.0.total_cmp(&b.0));
        // R2: undroppable lines within r2 of each other are one line: this
        // face's own if it owns one, else the lesser coordinate.
        let mut lines: Vec<f64> = Vec::new();
        let r2 = if r2c { run_r2.get(&run_of[&f]).copied().unwrap_or(r2) } else { r2 };
        if r2c {
            und.clear();
            for cl in run_clusters.get(&run_of[&f]).map(Vec::as_slice).unwrap_or(&[]) {
                let rep_m = &cl[0];
                let line = rep_m.1 + (off[&f] - off[&rep_m.2]);
                if cl.len() > 1 { merged_cols += 1; }
                lines.push(line);
                for c in cl { und.push((c.1 + (off[&f] - off[&c.2]), false, false)); }
            }
        }
        let mut i = if r2c { und.len() } else { 0 };
        while i < und.len() {
            let mut j = i;
            while j + 1 < und.len() && und[j + 1].0 - und[j].0 <= r2 { j += 1; }
            let cl = &und[i..=j];
            let best = cl.iter().find(|c| c.2).map(|c| c.0).unwrap_or(cl[0].0);
            if cl.iter().any(|c| c.0 != cl[0].0) {
                merged_cols += 1;
                if best.abs() < 2.0 * TAU {
                    log(&format!("DIV2MERGE\t{f:?}\tline={best:e}\town={}\tmembers={}", cl.iter().any(|c| c.2 && c.0 == best), cl.iter().map(|c| format!("{:e}{}", c.0, if c.2 { "(own)" } else { "" })).collect::<Vec<_>>().join(",")));
                }
            }
            lines.push(best);
            i = j + 1;
        }
        let spans: Vec<(f64, f64)> = by_face[&f].iter().map(|&i| {
            let ts = &chords.params[&rims[i].ek];
            let (a, b) = (rims[i].pcurve.eval(ts[0]).x, rims[i].pcurve.eval(ts[ts.len() - 1]).x);
            (a.min(b), a.max(b))
        }).collect();
        // TAU: a division point closer than tau·step to an undroppable line is not laid.
        let mut cand: Vec<(f64, u8)> = lines.iter().map(|&u| (u, 0u8)).collect();
        #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
        for k in -(n as i64) * 3..=(n as i64) * 3 {
            let u = TAU * (k as f64 / n as f64) + o;
            let th = (u - o).rem_euclid(TAU);
            if declined.iter().any(|&(r, t)| r == run_of[&f] && ((t - th).abs() < 1e-12 || ((t - th).abs() - TAU).abs() < 1e-12)) {
                if spans.iter().any(|&(a, b)| u > a && u < b) { DECLINED_C2.with(|d| d.set(d.get() + 1)); }
                continue;
            }
            let thr = match tau { Some(t) if t.is_nan() => Some(r2), Some(t) => Some(t * step), None => None };
            if let Some(th) = thr && und.iter().any(|&(e, _, _)| (u - e).abs() < th) {
                if spans.iter().any(|&(a, b)| u > a && u < b) { DROPPED.with(|d| d.set(d.get() + 1)); }
                continue;
            }
            cand.push((u, 2));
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
        // Lines of clusters this rim owns a member of, in this rim's chart.
        let owned_lines: Vec<f64> = if r2c {
            run_clusters.get(&run_of[&r.fk]).map(Vec::as_slice).unwrap_or(&[]).iter()
                .filter(|cl| cl.iter().any(|c| c.4 == r.ek))
                .map(|cl| cl[0].1 + (off[&r.fk] - off[&cl[0].2])).collect()
        } else { Vec::new() };
        let rr2 = run_r2.get(&run_of[&r.fk]).copied().unwrap_or(0.0);
        for &j in &by_edge[&r.ek] {
            let f = rims[j].fk;
            let shift = off[&r.fk] - off[&f];
            for &c in &cols[&f] {
                let u = c + shift;
                if r2c && owned_lines.iter().any(|&l| (u - l).abs() <= rr2) { OWNED_SKIP.with(|d| d.set(d.get() + 1)); continue; }
                if u > lo && u < hi { us.push(u); }
            }
        }
        // LANE_SPLIT: "col" = the face keeps its columns but the rim takes no
        // point within a sixteenth of the step of its own ends; "rim" = the
        // rim takes every division point in its span (columns as the rule).
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
        match std::env::var("LANE_SPLIT").ok().as_deref() {
            Some("col") => {
                let st = TAU / run_n[&run_of[&r.fk]].0 as f64;
                us.retain(|&u| (u - ua).abs() >= crate::trimmed::BOUNDARY_CLEARANCE * st && (u - ub).abs() >= crate::trimmed::BOUNDARY_CLEARANCE * st);
            }
            Some("rim") => {
                let nn = run_n[&run_of[&r.fk]].0;
                let o = off[&r.fk];
                for k in -(nn as i64) * 3..=(nn as i64) * 3 {
                    let u = TAU * (k as f64 / nn as f64) + o;
                    if u > lo && u < hi { us.push(u); }
                }
            }
            _ => {}
        }
        us.sort_by(f64::total_cmp);
        us.dedup_by(|a, b| a.to_bits() == b.to_bits());
        let mut laid: Vec<(f64, Point3<f64>)> = Vec::new();
        for u in us {
            let t = (u - phase) / w;
            let p = curve.carrier().eval(t);
            if (p - e0).norm() <= allow(p, e0) || (p - e1).norm() <= allow(p, e1) { end_served += 1; continue; }
            if std::env::var_os("LANE_R2").is_some() {
                #[allow(clippy::cast_precision_loss)]
                let st = TAU / run_n[&run_of[&r.fk]].0 as f64;
                let rad = crate::chords::circle_radius(curve.carrier());
                let tu = r2_tol_u(allow(e0, e1) / rad, st);
                if (u - ua).abs() <= tu || (u - ub).abs() <= tu { end_served += 1; FRAC_SERVED.with(|d| d.set(d.get() + 1)); continue; }
            }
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
        let longest = su.windows(2).map(|x| x[1] - x[0]).fold(0.0, f64::max) / step;
        log(&format!("DIV2LONG\t{:?}\t{:?}\tlongest_piece_steps={longest:.4}\tpieces={}", r.fk, r.ek, su.len() - 1));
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
    log(&format!("DIV2RULE\tdropped={}\tfrac_served={}\towned_skip={}\tc2_declined_in_span={}", DROPPED.with(|d| d.replace(0)), FRAC_SERVED.with(|d| d.replace(0)), OWNED_SKIP.with(|d| d.replace(0)), DECLINED_C2.with(|d| d.replace(0))));
    *FACE_STEP.lock().unwrap() = Some(steps);
    *FACE_COLS.lock().unwrap() = Some(cols);
    Ok(())
}
