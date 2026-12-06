//! **A measurement seam, not a mesh rule** (`tesslane/rectangle-measure`).
//!
//! Two pieces, both inert unless an environment variable or the shadow
//! run below sets them:
//!
//! - **The switch** ([`rectangle_to_chart_lane`]): every face the route
//!   hands the curved lane (`Route::Curved`) is handed to the chart lane
//!   (`Route::Trimmed(Trim::Structural)`) instead, so its domain is read
//!   from its stored lift and the chord pass reads its stored rows. On
//!   with `CAD_MESH_RECTANGLES_ON_CHART_LANE=1`, or per thread by the
//!   shadow run, which can also keep named faces on the curved lane.
//! - **The shadow run** ([`shadow`]): with `CAD_RECT_MEASURE_OUT=<dir>`,
//!   every `tessellate` call that routes a face to the curved lane is
//!   re-meshed at δ, 2δ and δ/2 on both lanes before the real call runs,
//!   and one JSON line per face (and one per body) is appended to
//!   `<dir>/<pid>.jsonl`. The real call is untouched.
#![allow(
    clippy::disallowed_methods,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    missing_docs
)]

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::fmt::Write as _;
use std::io::Write as _;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use geom::Surface;
use geom_core::Tol;
use topo::{Body, FaceKey};

use crate::types::{Mesh, TessellateError};

thread_local! {
    /// The shadow run's switch on this thread: `None` reads the
    /// environment.
    static FORCE: Cell<Option<bool>> = const { Cell::new(None) };
    /// The walk arm on this thread: `None` reads the environment.
    static WALK: Cell<Option<bool>> = const { Cell::new(None) };
    /// Why `trimmed::walkable` declined each face it was asked about.
    static DECLINES: RefCell<Vec<(FaceKey, &'static str)>> = const { RefCell::new(Vec::new()) };
    /// Faces the switch leaves on the curved lane (a chart-lane refusal
    /// being measured around).
    static KEEP: RefCell<Vec<FaceKey>> = const { RefCell::new(Vec::new()) };
    /// The recording session of a `tessellate` call on this thread.
    static SESSION: Cell<Option<u64>> = const { Cell::new(None) };
    /// The notes of the face whose lane runs on this thread.
    static NOTES: RefCell<Vec<(&'static str, f64)>> = const { RefCell::new(Vec::new()) };
    /// A shadow run is under way on this thread (no recursion).
    static IN_SHADOW: Cell<bool> = const { Cell::new(false) };
}

fn env_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("CAD_MESH_RECTANGLES_ON_CHART_LANE").is_ok_and(|v| v == "1")
    })
}

/// **The switch**: whether face `fk`, which the route hands the curved
/// lane, goes to the chart lane instead.
pub(crate) fn rectangle_to_chart_lane(fk: FaceKey) -> bool {
    FORCE.with(Cell::get).unwrap_or_else(env_on) && !KEEP.with(|k| k.borrow().contains(&fk))
}

/// **The walk arm**: whether a cylinder or cone rectangle the switch sends
/// to the chart lane goes to its ruled walk (`Trim::Walked`) where
/// `trimmed::walkable` admits it. `CAD_MESH_RECTANGLES_WALK=1`.
pub(crate) fn walk_arm() -> bool {
    WALK.with(Cell::get).unwrap_or_else(|| {
        static ON: OnceLock<bool> = OnceLock::new();
        *ON.get_or_init(|| std::env::var("CAD_MESH_RECTANGLES_WALK").is_ok_and(|v| v == "1"))
    })
}

/// Records why `walkable` declined face `fk`.
pub(crate) fn walk_decline(fk: FaceKey, cause: &'static str) {
    DECLINES.with(|d| d.borrow_mut().push((fk, cause)));
}

/// The cone-rows switch as the shadow run sets it: `(off, keep)`, rows
/// off on every cone face but `keep`. Process-wide, since the lane reads
/// it on a worker thread; the shadow run holds [`SHADOW`] while it is set.
static ROWS: Mutex<Option<(bool, Vec<FaceKey>)>> = Mutex::new(None);
static SHADOW: Mutex<()> = Mutex::new(());

fn env_rows_off() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("CAD_MESH_CONE_ROWS_OFF").is_ok_and(|v| v == "1"))
}

/// **The second switch**: whether the chart lane's cone arm lays no
/// lattice rows on face `fk` (the certificate and the correction decide).
pub(crate) fn cone_rows_off(fk: FaceKey) -> bool {
    match &*ROWS.lock().unwrap() {
        Some((off, keep)) => *off && !keep.contains(&fk),
        None => env_rows_off(),
    }
}

static EMITS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Counts the chart lane's emit passes (the fold probe's attempt marker).
pub(crate) fn emit_started() {
    EMITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// The emit passes counted so far.
pub(crate) fn emit_count() -> usize {
    EMITS.load(std::sync::atomic::Ordering::Relaxed)
}

/// A labelled number the running lane reports about its face.
pub(crate) fn note(key: &'static str, value: f64) {
    NOTES.with(|n| n.borrow_mut().push((key, value)));
}

/// The calling thread's recording session, captured before the per-face
/// map so that its workers record into it.
pub(crate) fn session() -> Option<u64> {
    SESSION.with(Cell::get)
}

#[derive(Clone, Debug)]
struct FaceRecord {
    face: FaceKey,
    lane: &'static str,
    nanos: u128,
    ok: bool,
    notes: Vec<(&'static str, f64)>,
}

static RECORDS: Mutex<Vec<(u64, FaceRecord)>> = Mutex::new(Vec::new());

/// Runs one face's lane, timing it and keeping its notes where a
/// session records.
pub(crate) fn timed<T, E>(
    session: Option<u64>,
    face: FaceKey,
    lane: &'static str,
    run: impl FnOnce() -> Result<T, E>,
) -> Result<T, E> {
    let Some(session) = session else {
        return run();
    };
    let outer = NOTES.with(|n| std::mem::take(&mut *n.borrow_mut()));
    let start = Instant::now();
    let out = run();
    let nanos = start.elapsed().as_nanos();
    let notes = NOTES.with(|n| std::mem::replace(&mut *n.borrow_mut(), outer));
    RECORDS.lock().unwrap().push((
        session,
        FaceRecord {
            face,
            lane,
            nanos,
            ok: out.is_ok(),
            notes,
        },
    ));
    out
}

fn out_dir() -> Option<&'static str> {
    static OUT: OnceLock<Option<String>> = OnceLock::new();
    OUT.get_or_init(|| std::env::var("CAD_RECT_MEASURE_OUT").ok())
        .as_deref()
}

fn reps() -> usize {
    std::env::var("CAD_RECT_MEASURE_REPS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1)
        .max(1)
}

fn next_session() -> u64 {
    static NEXT: Mutex<u64> = Mutex::new(1);
    let mut n = NEXT.lock().unwrap();
    *n += 1;
    *n
}

enum Outcome {
    Mesh(Mesh),
    Refused(TessellateError),
    Panicked(String),
}

struct Run {
    outcome: Outcome,
    faces: Vec<FaceRecord>,
}

/// One meshing of `body` with the switch at `on`, keeping `keep` on the
/// curved lane, `reps` times; each face's time is the median.
fn run_once(
    body: &Body<f64>,
    delta: f64,
    tol: Tol,
    on: bool,
    keep: &[FaceKey],
    rows_off: Option<&[FaceKey]>,
    reps: usize,
) -> Run {
    *ROWS.lock().unwrap() = Some(match rows_off {
        Some(keep_rows) => (true, keep_rows.to_vec()),
        None => (false, Vec::new()),
    });
    let run = run_reps(body, delta, tol, on, keep, reps);
    *ROWS.lock().unwrap() = None;
    run
}

fn run_reps(body: &Body<f64>, delta: f64, tol: Tol, on: bool, keep: &[FaceKey], reps: usize) -> Run {
    let mut times: Vec<Vec<u128>> = Vec::new();
    let mut last = None;
    for _ in 0..reps {
        let session = next_session();
        FORCE.with(|f| f.set(Some(on)));
        KEEP.with(|k| *k.borrow_mut() = keep.to_vec());
        SESSION.with(|s| s.set(Some(session)));
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            crate::tessellate::tessellate_impl(body, delta, tol, None)
        }));
        SESSION.with(|s| s.set(None));
        FORCE.with(|f| f.set(None));
        KEEP.with(|k| k.borrow_mut().clear());
        let outcome = match outcome {
            Ok(Ok((mesh, _))) => Outcome::Mesh(mesh),
            Ok(Err(e)) => Outcome::Refused(e),
            Err(p) => Outcome::Panicked(
                p.downcast_ref::<String>()
                    .cloned()
                    .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_string()))
                    .unwrap_or_else(|| "<non-string panic>".into()),
            ),
        };
        let mut faces: Vec<FaceRecord> = {
            let mut all = RECORDS.lock().unwrap();
            let (mine, rest): (Vec<_>, Vec<_>) = all.drain(..).partition(|(s, _)| *s == session);
            *all = rest;
            mine.into_iter().map(|(_, r)| r).collect()
        };
        faces.sort_by_key(|r| format!("{:?}", r.face));
        if times.is_empty() {
            times = faces.iter().map(|r| vec![r.nanos]).collect();
        } else if times.len() == faces.len() {
            for (t, r) in times.iter_mut().zip(&faces) {
                t.push(r.nanos);
            }
        }
        let stop = !matches!(outcome, Outcome::Mesh(_));
        last = Some(Run { outcome, faces });
        if stop {
            break;
        }
    }
    let mut run = last.unwrap();
    if times.len() == run.faces.len() {
        for (r, mut t) in run.faces.iter_mut().zip(times) {
            t.sort_unstable();
            r.nanos = t[t.len() / 2];
        }
    }
    run
}

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o
}

fn num(x: f64) -> String {
    if x.is_finite() { format!("{x:e}") } else { "null".into() }
}

/// The face key an error names, read off its payload's `face` field.
fn error_face(body: &Body<f64>, e: &TessellateError) -> Option<FaceKey> {
    let s = format!("{e:?}");
    let at = s.find("face: ")? + "face: ".len();
    let rest = &s[at..];
    body.faces()
        .map(|(fk, _)| fk)
        .find(|fk| rest.starts_with(&format!("{fk:?}")))
}

fn variant(s: &str) -> &str {
    s.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or("")
}

/// Distance from `p` to the face's surface, in closed form per kind.
fn surface_distance(surface: &Surface<f64>, p: geom_core::Point3<f64>) -> Option<f64> {
    let hyp = |a: f64, b: f64| a.hypot(b);
    Some(match surface {
        Surface::Cylinder { frame, radius } => {
            let (x, y, _) = frame.local(p);
            (hyp(x, y) - radius.get()).abs()
        }
        Surface::Sphere { frame, radius } => {
            let (x, y, h) = frame.local(p);
            (hyp(hyp(x, y), h) - radius.get()).abs()
        }
        Surface::Cone { frame, half_angle } => {
            let (x, y, h) = frame.local(p);
            let (s, c) = half_angle.sin_cos();
            let rho = hyp(x, y);
            // The nearer nappe's generator line in the (ρ, h) half plane;
            // a point behind the apex reads its distance to the apex.
            let along = rho * s + h.abs() * c;
            if along < 0.0 {
                hyp(rho, h)
            } else {
                (rho * c - h.abs() * s).abs()
            }
        }
        Surface::Torus { frame, ring } => {
            let (x, y, h) = frame.local(p);
            (hyp(hyp(x, y) - ring.major_radius(), h) - ring.minor_radius()).abs()
        }
        Surface::Spindle { frame, sheet } => {
            let (x, y, h) = frame.local(p);
            (hyp(hyp(x, y) - sheet.major_radius(), h) - sheet.minor().get()).abs()
        }
        _ => return None,
    })
}

const SAMPLES: [[f64; 3]; 7] = [
    [1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0],
    [0.5, 0.5, 0.0],
    [0.0, 0.5, 0.5],
    [0.5, 0.0, 0.5],
    [2.0 / 3.0, 1.0 / 6.0, 1.0 / 6.0],
    [1.0 / 6.0, 2.0 / 3.0, 1.0 / 6.0],
    [1.0 / 6.0, 1.0 / 6.0, 2.0 / 3.0],
];

struct PatchFacts {
    tris: usize,
    verts: usize,
    boundary_verts: usize,
    deviation: Option<f64>,
    pole_gap: Option<f64>,
}

fn patch_facts(body: &Body<f64>, mesh: &Mesh, fk: FaceKey, boundary: &HashSet<u32>) -> Option<PatchFacts> {
    let patch = mesh.patches.iter().find(|p| p.face == fk)?;
    let surface = crate::tessellate::face_surface(body, fk).ok()?;
    let verts: HashSet<u32> = patch.triangles.iter().flatten().copied().collect();
    let mut deviation: Option<f64> = None;
    for t in &patch.triangles {
        let [a, b, c] = t.map(|i| mesh.positions[i as usize]);
        for w in SAMPLES {
            let p = geom_core::Point3::new(
                w[0] * a.x + w[1] * b.x + w[2] * c.x,
                w[0] * a.y + w[1] * b.y + w[2] * c.y,
                w[0] * a.z + w[1] * b.z + w[2] * c.z,
            );
            if let Some(d) = surface_distance(surface, p) {
                deviation = Some(deviation.map_or(d, |m: f64| m.max(d)));
            }
        }
    }
    let pole_gap = match surface {
        Surface::Sphere { frame, .. } => verts
            .iter()
            .filter(|i| boundary.contains(i))
            .map(|&i| {
                let (x, y, h) = frame.local(mesh.positions[i as usize]);
                core::f64::consts::FRAC_PI_2 - h.atan2(x.hypot(y)).abs()
            })
            .reduce(f64::min),
        _ => None,
    };
    Some(PatchFacts {
        tris: patch.triangles.len(),
        verts: verts.len(),
        boundary_verts: verts.iter().filter(|i| boundary.contains(i)).count(),
        deviation,
        pole_gap,
    })
}

fn mesh_digest(mesh: &Mesh) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    for p in &mesh.positions {
        p.x.to_bits().hash(&mut h);
        p.y.to_bits().hash(&mut h);
        p.z.to_bits().hash(&mut h);
    }
    for patch in &mesh.patches {
        patch.triangles.hash(&mut h);
    }
    h.finish()
}

fn outcome_json(o: &Outcome) -> String {
    match o {
        Outcome::Mesh(m) => format!(
            "{{\"ok\":true,\"tris\":{},\"closed\":{},\"wound\":{},\"volume\":{}}}",
            crate::validate::triangle_count(m),
            crate::validate::check_mesh(m).is_ok(),
            crate::validate::check_winding(m).is_ok(),
            num(crate::validate::signed_volume(m)),
        ),
        Outcome::Refused(e) => {
            let s = format!("{e:?}");
            format!("{{\"ok\":false,\"variant\":\"{}\",\"error\":\"{}\"}}", esc(variant(&s)), esc(&s))
        }
        Outcome::Panicked(p) => format!("{{\"ok\":false,\"variant\":\"panic\",\"error\":\"{}\"}}", esc(p)),
    }
}

/// A refusal's outcome with the refusing face's own notes, where its lane
/// ran and recorded.
fn refusal_json(r: &Run, f: FaceKey) -> String {
    let mut o = outcome_json(&r.outcome);
    if let Some(x) = r.faces.iter().find(|x| x.face == f) {
        o.pop();
        let _ = write!(o, ",\"lane\":\"{}\",\"notes\":{}}}", x.lane, notes_json(&x.notes));
    }
    o
}

fn notes_json(notes: &[(&'static str, f64)]) -> String {
    // Points added sum over rounds; a fold round is one `fold_added`
    // note; every other key keeps its last value.
    let mut keys: Vec<&str> = Vec::new();
    let mut vals: Vec<f64> = Vec::new();
    let mut fold_rounds = 0usize;
    for &(k, v) in notes {
        if k == "fold_added" {
            fold_rounds += 1;
        }
        match keys.iter().position(|&x| x == k) {
            Some(i) if k.ends_with("_added") => vals[i] += v,
            Some(i) => vals[i] = v,
            None => {
                keys.push(k);
                vals.push(v);
            }
        }
    }
    let mut s = String::from("{");
    for (i, (k, v)) in keys.iter().zip(&vals).enumerate() {
        if i > 0 {
            s.push(',');
        }
        let _ = write!(s, "\"{k}\":{}", num(*v));
    }
    if fold_rounds > 0 {
        let _ = write!(s, ",\"fold_rounds\":{fold_rounds}");
    }
    s.push('}');
    s
}

/// A cone face's least over greatest distance from its apex, over its
/// patch's points, and its half-angle.
fn cone_json(body: &Body<f64>, mesh: Option<&Mesh>, fk: FaceKey) -> String {
    let Ok(Surface::Cone { frame, half_angle }) = crate::tessellate::face_surface(body, fk) else {
        return "null".into();
    };
    let Some(patch) = mesh.and_then(|m| m.patches.iter().find(|p| p.face == fk)) else {
        return format!("{{\"alpha\":{}}}", num(half_angle.get()));
    };
    let mesh = mesh.unwrap();
    let o = frame.origin();
    let (mut lo, mut hi) = (f64::INFINITY, 0.0f64);
    for &i in patch.triangles.iter().flatten() {
        let p = mesh.positions[i as usize];
        let d = ((p.x - o.x).powi(2) + (p.y - o.y).powi(2) + (p.z - o.z).powi(2)).sqrt();
        lo = lo.min(d);
        hi = hi.max(d);
    }
    format!("{{\"alpha\":{},\"apex_ratio\":{}}}", num(half_angle.get()), num(lo / hi))
}

fn facts_json(f: Option<&PatchFacts>) -> String {
    f.map_or_else(
        || "null".into(),
        |f| {
            format!(
                "{{\"tris\":{},\"verts\":{},\"bverts\":{},\"dev\":{},\"pole_gap\":{}}}",
                f.tris,
                f.verts,
                f.boundary_verts,
                f.deviation.map_or("null".into(), num),
                f.pole_gap.map_or("null".into(), num),
            )
        },
    )
}

fn boundary_ids(mesh: &Mesh) -> HashSet<u32> {
    mesh.boundaries.iter().flat_map(|b| b.points.iter().copied()).collect()
}

fn write_lines(lines: &[String]) {
    let Some(dir) = out_dir() else { return };
    static LOCK: Mutex<()> = Mutex::new(());
    let _held = LOCK.lock().unwrap();
    let path = format!("{dir}/{}.jsonl", std::process::id());
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    for l in lines {
        writeln!(f, "{l}").unwrap();
    }
}

/// **The shadow run**: measures `body` at δ, 2δ and δ/2 three ways —
/// as main routes it (A), with rectangles on the chart lane (B), and with
/// that and the chart lane's cone rows off (C) — where
/// `CAD_RECT_MEASURE_OUT` is set and the body routes some face to the
/// curved lane or holds a cone face. Never changes what the caller's own
/// run returns.
pub(crate) fn shadow(body: &Body<f64>, delta: f64, tol: Tol) {
    if out_dir().is_none() || IN_SHADOW.with(Cell::get) || !(delta.is_finite() && delta > 0.0) {
        return;
    }
    let Ok(band) = geom_core::Band::linear(tol) else { return };
    IN_SHADOW.with(|s| s.set(true));
    let held = SHADOW.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    WALK.with(|w| w.set(Some(false)));
    let (routes, _) = geom_core::k_stats::detached(|| crate::tessellate::Routes::of(body, band).0);
    let curved: Vec<FaceKey> = body
        .faces()
        .map(|(fk, _)| fk)
        .filter(|&fk| routes.rectangle(fk).is_some())
        .collect();
    let cones: Vec<FaceKey> = body
        .faces()
        .map(|(fk, _)| fk)
        .filter(|&fk| matches!(crate::tessellate::face_surface(body, fk), Ok(Surface::Cone { .. })))
        .collect();
    if curved.is_empty() && cones.is_empty() {
        drop(held);
        IN_SHADOW.with(|s| s.set(false));
        return;
    }
    let mut measured: Vec<FaceKey> = curved.clone();
    measured.extend(cones.iter().copied().filter(|f| !curved.contains(f)));
    let reps = reps();
    let index_of = |fk: FaceKey| body.faces().position(|(k, _)| k == fk).unwrap_or(usize::MAX);
    let context = esc(&std::env::args().collect::<Vec<_>>().join(" "));
    let call = next_session();
    let mut lines = Vec::new();
    let mut base_digest = None;
    let mut base_tris = 0usize;
    for (label, d) in [("base", delta), ("coarse", 2.0 * delta), ("fine", 0.5 * delta)] {
        if label == "fine" && base_tris > 400_000 {
            lines.push(format!(
                "{{\"kind\":\"skip\",\"ctx\":\"{context}\",\"call\":{call},\"delta\":\"{label}\",\"base_tris\":{base_tris}}}"
            ));
            continue;
        }
        let off = run_once(body, d, tol, false, &[], None, reps);
        if let Outcome::Mesh(m) = &off.outcome {
            if label == "base" {
                base_digest = Some(mesh_digest(m));
                base_tris = crate::validate::triangle_count(m);
            }
        }
        // B: the chart lane, keeping each rectangle it refuses on the
        // curved lane and running again, so every other face is measured.
        let mut keep: Vec<FaceKey> = Vec::new();
        let mut kept = Vec::new();
        let on = if curved.is_empty() {
            None
        } else {
            Some(loop {
                let on = run_once(body, d, tol, true, &keep, None, reps);
                let culprit = match &on.outcome {
                    Outcome::Mesh(_) => None,
                    Outcome::Refused(e) => error_face(body, e).filter(|f| curved.contains(f) && !keep.contains(f)),
                    Outcome::Panicked(_) => curved.iter().copied().filter(|f| !keep.contains(f)).find(|&f| {
                        let others: Vec<FaceKey> = curved.iter().copied().filter(|&g| g != f).collect();
                        matches!(run_once(body, d, tol, true, &others, None, 1).outcome, Outcome::Panicked(_))
                    }),
                };
                match culprit {
                    Some(f) => {
                        kept.push((f, refusal_json(&on, f)));
                        keep.push(f);
                    }
                    None => break on,
                }
            })
        };
        // D: B with the walk arm, keeping each rectangle the walk arm
        // refuses on the curved lane.
        let ruled: Vec<FaceKey> = curved
            .iter()
            .copied()
            .filter(|&f| matches!(crate::tessellate::face_surface(body, f), Ok(Surface::Cylinder { .. } | Surface::Cone { .. })))
            .collect();
        let mut keep_w: Vec<FaceKey> = Vec::new();
        let mut walk_kept = Vec::new();
        let mut declines: Vec<(FaceKey, &'static str)> = Vec::new();
        let walk = if ruled.is_empty() {
            None
        } else {
            WALK.with(|w| w.set(Some(true)));
            let w = loop {
                DECLINES.with(|d| d.borrow_mut().clear());
                let r = run_once(body, d, tol, true, &keep_w, None, reps);
                declines = DECLINES.with(|d| d.borrow().clone());
                let culprit = match &r.outcome {
                    Outcome::Mesh(_) => None,
                    Outcome::Refused(e) => error_face(body, e).filter(|f| curved.contains(f) && !keep_w.contains(f)),
                    Outcome::Panicked(_) => curved.iter().copied().filter(|f| !keep_w.contains(f)).find(|&f| {
                        let others: Vec<FaceKey> = curved.iter().copied().filter(|&g| g != f).collect();
                        matches!(run_once(body, d, tol, true, &others, None, 1).outcome, Outcome::Panicked(_))
                    }),
                };
                match culprit {
                    Some(f) => {
                        walk_kept.push((f, refusal_json(&r, f)));
                        keep_w.push(f);
                    }
                    None => break r,
                }
            };
            WALK.with(|w| w.set(Some(false)));
            Some(w)
        };
        // C: B with the cone rows off, keeping rows on each cone face that
        // refuses without them.
        let mut keep_rows: Vec<FaceKey> = Vec::new();
        let mut keep_c: Vec<FaceKey> = Vec::new();
        let mut rowless_kept = Vec::new();
        let rowless = if cones.is_empty() {
            None
        } else {
            Some(loop {
                let r = run_once(body, d, tol, true, &keep_c, Some(&keep_rows), reps);
                let fresh = |f: &FaceKey| {
                    (curved.contains(f) && !keep_c.contains(f)) || (!curved.contains(f) && cones.contains(f) && !keep_rows.contains(f))
                };
                let culprit = match &r.outcome {
                    Outcome::Mesh(_) => None,
                    Outcome::Refused(e) => error_face(body, e).filter(|f| fresh(f)),
                    Outcome::Panicked(_) => measured.iter().copied().filter(|f| fresh(f)).find(|&f| {
                        let others: Vec<FaceKey> = curved.iter().copied().filter(|&g| g != f).collect();
                        let rows: Vec<FaceKey> = cones.iter().copied().filter(|&g| g != f).collect();
                        matches!(
                            run_once(body, d, tol, true, &others, Some(&rows), 1).outcome,
                            Outcome::Panicked(_)
                        )
                    }),
                };
                match culprit {
                    Some(f) => {
                        rowless_kept.push((f, refusal_json(&r, f)));
                        if curved.contains(&f) {
                            keep_c.push(f);
                        } else {
                            keep_rows.push(f);
                        }
                    }
                    None => break r,
                }
            })
        };
        let digest = base_digest.map_or("null".into(), |g| format!("\"{g:016x}\""));
        let oj = |r: &Option<Run>| r.as_ref().map_or("null".into(), |r| outcome_json(&r.outcome));
        lines.push(format!(
            "{{\"kind\":\"body\",\"ctx\":\"{context}\",\"call\":{call},\"digest\":{digest},\"delta\":\"{label}\",\"d\":{},\"curved_faces\":{},\"cone_faces\":{},\"off\":{},\"on\":{},\"rowless\":{},\"kept\":{},\"kept_rows\":{}}}",
            num(d),
            curved.len(),
            cones.len(),
            outcome_json(&off.outcome),
            oj(&on),
            oj(&rowless),
            keep.len(),
            keep_rows.len() + keep_c.len(),
        ));
        fn mesh_of(r: Option<&Run>) -> Option<&Mesh> {
            match r.map(|r| &r.outcome) {
                Some(Outcome::Mesh(m)) => Some(m),
                _ => None,
            }
        }
        let meshes = [
            mesh_of(Some(&off)),
            mesh_of(on.as_ref()),
            mesh_of(rowless.as_ref()),
            mesh_of(walk.as_ref()),
        ];
        let bounds: Vec<Option<HashSet<u32>>> = meshes.iter().map(|m| m.map(boundary_ids)).collect();
        for &fk in &measured {
            let surface = crate::tessellate::face_surface(body, fk)
                .map(|s| format!("{:?}", s.kind()))
                .unwrap_or_default();
            let rec = |r: Option<&Run>| {
                r.and_then(|r| r.faces.iter().find(|x| x.face == fk)).map_or_else(
                    || "null".into(),
                    |x| {
                        format!(
                            "{{\"lane\":\"{}\",\"ns\":{},\"ok\":{},\"notes\":{}}}",
                            x.lane,
                            x.nanos,
                            x.ok,
                            notes_json(&x.notes)
                        )
                    },
                )
            };
            let facts = |k: usize| {
                facts_json(
                    meshes[k]
                        .and_then(|m| patch_facts(body, m, fk, bounds[k].as_ref().unwrap()))
                        .as_ref(),
                )
            };
            let refusal = |v: &[(FaceKey, String)]| {
                v.iter().find(|(f, _)| *f == fk).map_or("null".into(), |(_, j)| j.clone())
            };
            lines.push(format!(
                "{{\"kind\":\"face\",\"ctx\":\"{context}\",\"call\":{call},\"digest\":{digest},\"delta\":\"{label}\",\"d\":{},\"face\":{},\"surface\":\"{surface}\",\"rectangle\":{},\"cone\":{},\"off\":{},\"on\":{},\"rowless\":{},\"off_mesh\":{},\"on_mesh\":{},\"rowless_mesh\":{},\"chart_refusal\":{},\"rowless_refusal\":{},\"walk\":{},\"walk_mesh\":{},\"walk_refusal\":{},\"walk_decline\":{}}}",
                num(d),
                index_of(fk),
                curved.contains(&fk),
                cone_json(body, meshes[0].or(meshes[1]), fk),
                rec(Some(&off)),
                rec(on.as_ref()),
                rec(rowless.as_ref()),
                facts(0),
                facts(1),
                facts(2),
                refusal(&kept),
                refusal(&rowless_kept),
                rec(walk.as_ref()),
                facts(3),
                refusal(&walk_kept),
                declines
                    .iter()
                    .find(|(f, _)| *f == fk)
                    .map_or("null".into(), |(_, c)| format!("\"{c}\"")),
            ));
        }
    }
    WALK.with(|w| w.set(None));
    drop(held);
    write_lines(&lines);
    IN_SHADOW.with(|s| s.set(false));
}
