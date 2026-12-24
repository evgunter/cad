//! MEASUREMENT ONLY. `thread-scale <mode> ...`; one JSON line a stage.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::alloc::{GlobalAlloc, Layout, System};
use std::f64::consts::TAU;
use std::hint::black_box;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering::Relaxed};
use std::time::Instant;

use pncad::document::{
    BodyRead, Bodies, CancelToken, ChecksConfig, Coord, Dimension, DocEdit, DocRef, DocumentId,
    EvalOptions, Evaluation, Formula, LoftSection, LoopProgram, Node, Operand, PartResolver,
    Placed, ProfileDoc, ProfileProgram, RecipeNodeId, StationMove, Stop, Subject, TargetAxis,
    VarId, VarName, apply, content_pin, evaluate, load, product_recorded, run_checks_at_rest_on,
    save, stand,
};
use pncad::geom_core::{Point3, Tol, Vec3};
use pncad::prelude::AuthoredNode;
use pncad::topo::{AtRestBody, Body};
use pncad::workspace::{Missing, Workspace};

struct Counting;
static LIVE: AtomicI64 = AtomicI64::new(0);
static PEAK: AtomicI64 = AtomicI64::new(0);
fn add(n: i64) {
    let now = LIVE.fetch_add(n, Relaxed) + n;
    if n > 0 {
        PEAK.fetch_max(now, Relaxed);
    }
}
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        add(l.size() as i64);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        add(-(l.size() as i64));
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        add(n as i64 - l.size() as i64);
        unsafe { System.realloc(p, l, n) }
    }
}
#[cfg(not(feature = "system-alloc"))]
#[global_allocator]
static A: Counting = Counting;

fn live() -> i64 {
    LIVE.load(Relaxed)
}
fn hwm_kb() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .unwrap()
        .lines()
        .find_map(|l| l.strip_prefix("VmHWM:"))
        .and_then(|v| v.trim().trim_end_matches(" kB").parse().ok())
        .unwrap_or(0)
}

/// Times `f` as `stage`: wall, bytes left live by it, peak above its start.
struct Log {
    head: String,
}
impl Log {
    fn new(mode: &str, kind: &str, n: usize) -> Self {
        let (da, oc) = (cfg!(debug_assertions), false);
        let threads = std::env::var("RAYON_NUM_THREADS").unwrap_or_else(|_| "default(4)".into());
        Self {
            head: format!(
                "\"mode\":\"{mode}\",\"kind\":\"{kind}\",\"n\":{n},\"assertions\":{da},\"overflow_checks\":{oc},\"threads\":\"{threads}\""
            ),
        }
    }
    fn line(&self, stage: &str, rest: &str) {
        println!("{{{},\"stage\":\"{stage}\",{rest}}}", self.head);
    }
    fn time<R>(&self, stage: &str, f: impl FnOnce() -> R) -> R {
        let _ = geom_core::probe_span::take();
        let before = live();
        PEAK.store(before, Relaxed);
        let t = Instant::now();
        let r = f();
        let ms = t.elapsed().as_secs_f64() * 1e3;
        let (after, peak) = (live(), PEAK.load(Relaxed));
        let spans: Vec<String> = geom_core::probe_span::take()
            .into_iter()
            .map(|(k, ns, c)| format!("\"{k}\":[{:.3},{c}]", ns as f64 / 1e6))
            .collect();
        self.line(
            stage,
            &format!(
                "\"ms\":{ms:.3},\"held_bytes\":{},\"peak_bytes\":{},\"live_bytes\":{after},\"rss_hwm_kb\":{},\"spans\":{{{}}}",
                after - before,
                peak - before,
                hwm_kb(),
                spans.join(",")
            ),
        );
        r
    }
}

// ---- authoring, as the tour does it ----
fn len(m: f64) -> Formula {
    Formula::literal(m, Dimension::Length).unwrap()
}
fn ang(r: f64) -> Formula {
    Formula::literal(r, Dimension::Angle).unwrap()
}
fn edit(doc: &mut ProfileDoc, e: &DocEdit<ProfileProgram>, tol: Tol) -> Option<RecipeNodeId> {
    let applied = apply(doc, e, tol).unwrap_or_else(|e| panic!("edit refused: {e}"));
    *doc = applied.doc;
    applied.record.minted
}
fn insert(doc: &mut ProfileDoc, node: AuthoredNode, tol: Tol) -> RecipeNodeId {
    edit(
        doc,
        &DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
        tol,
    )
    .unwrap()
}
fn profile(doc: &mut ProfileDoc, loops: Vec<LoopProgram<Formula>>, tol: Tol) -> RecipeNodeId {
    insert(
        doc,
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
        tol,
    )
}
fn slides(by: [f64; 3]) -> Vec<(Coord<Operand>, Formula)> {
    TargetAxis::ALL
        .into_iter()
        .zip(by)
        .filter(|&(_, b)| b != 0.0)
        .map(|(a, b)| (Coord::slide(a), len(b)))
        .collect()
}
fn place(doc: &mut ProfileDoc, body: RecipeNodeId, by: [f64; 3], tol: Tol) -> RecipeNodeId {
    let bundle = if by == [0.0; 3] {
        stand().bundle()
    } else {
        Placed::unmated(slides(by)).bundle()
    };
    insert(
        doc,
        Node::place(BodyRead::plain(Operand::output(body, 0)), Operand::Var(VarId::WORLD), bundle),
        tol,
    )
}
fn set_product(doc: &mut ProfileDoc, of: &[RecipeNodeId], tol: Tol) {
    let one = match of {
        [one] => *one,
        many => insert(
            doc,
            Node::Assemble {
                members: Bodies::spelled(many.iter().map(|&n| BodyRead::plain(n)).collect()),
            },
            tol,
        ),
    };
    edit(
        doc,
        &DocEdit::SetProduct {
            product: Some(Operand::Node(one)),
        },
        tol,
    );
}

// ---- the spring ----
/// The tour's numbers (demos/tour/src/projectbox.rs), times a scale.
#[derive(Clone, Copy)]
struct Coil {
    r: f64,
    wire_h: f64,
    pitch: f64,
    turns: u32,
    per_turn: u32,
}
const TOUR: Coil = Coil {
    r: 0.14,
    wire_h: 0.025,
    pitch: 0.08,
    turns: 6,
    per_turn: 32,
};
impl Coil {
    fn scaled(self, s: f64) -> Self {
        Self {
            r: self.r * s,
            wire_h: self.wire_h * s,
            pitch: self.pitch * s,
            ..self
        }
    }
    fn path(self) -> pncad::geom::NurbsCurve3<f64> {
        let n = self.turns * self.per_turn;
        let pts: Vec<Point3<f64>> = (0..=n)
            .map(|k| {
                let s = f64::from(k) / f64::from(n);
                let a = TAU * f64::from(self.turns) * s;
                Point3::new(
                    self.r * a.cos(),
                    self.r * a.sin(),
                    self.pitch * f64::from(self.turns) * s,
                )
            })
            .collect();
        pncad::geom::NurbsCurve3::interpolate(&pts, 3).unwrap()
    }
}
type V = [f64; 3];
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn scale(a: V, s: f64) -> V {
    a.map(|x| x * s)
}
fn unit(a: V) -> V {
    scale(a, 1.0 / dot(a, a).sqrt())
}
fn reflect(v: V, n: V) -> V {
    let k = 2.0 * dot(v, n) / dot(n, n);
    sub(v, scale(n, k))
}
/// The rotation-minimizing frames `sweep_body` carries (double
/// reflection), as `(origin, x, y, z)` in the first station's axes.
/// With them, the first station itself in the coil's own axes.
fn stations(c: Coil) -> (Vec<(V, [V; 3])>, (V, [V; 3])) {
    let path = c.path();
    let (t0, t1) = path.domain();
    let n = c.turns * c.per_turn;
    let at = |k: u32| {
        let (p, d) = path.ders1(t0 + (t1 - t0) * f64::from(k) / f64::from(n));
        ([p.x, p.y, p.z], unit([d.x, d.y, d.z]))
    };
    let (p0, z0) = at(0);
    // The world x, made square to the tangent: any start roll will do.
    let x0 = unit(sub([1.0, 0.0, 0.0], scale(z0, z0[0])));
    let y0 = cross(z0, x0);
    let into = |v: V| [dot(v, x0), dot(v, y0), dot(v, z0)];
    let (mut p, mut t, mut x) = (p0, z0, x0);
    let mut out = vec![([0.0; 3], [into(x0), into(y0), into(z0)])];
    for k in 1..=n {
        let (q, u) = at(k);
        let chord = sub(q, p);
        let (xl, tl) = (reflect(x, chord), reflect(t, chord));
        x = reflect(xl, sub(u, tl));
        x = unit(sub(x, scale(u, dot(x, u))));
        (p, t) = (q, u);
        out.push((into(sub(q, p0)), [into(x), into(cross(u, x)), into(u)]));
    }
    (out, (p0, [x0, y0, z0]))
}

/// `[a, b, c]` with `[x, y, z]` the columns of `Rz(c) Ry(b) Rx(a)`.
fn euler([x, y, z]: [V; 3]) -> [f64; 3] {
    [y[2].atan2(z[2]), (-x[2]).asin(), x[1].atan2(x[0])]
}

/// The spring as a document: one `Node::Loft` of the square wire through
/// the 193 stations `sweep_body` uses. A document has no 3-D path node
/// (work/pydoor/the-klein-loop-sweep-has-no-document-spelling.md).
fn spring_doc(id: &str, c: Coil, tol: Tol) -> ProfileDoc {
    let mut doc = ProfileDoc::empty(DocumentId::derive(id), tol);
    let w = 2.0 * c.wire_h;
    let sq = profile(
        &mut doc,
        vec![LoopProgram::rectangle(0.0, 0.0, w, w).unwrap()],
        tol,
    );
    let (all, home) = stations(c);
    let then = all
        .into_iter()
        .skip(1)
        .map(|(o, [x, y, z])| {
            let [a, b, cc] = euler([x, y, z]);
            use pncad::document::Axis3::{X, Y, Z};
            LoftSection {
                id: None,
                profile: Operand::Node(sq),
                station: vec![
                    StationMove::Spin { about: X, by: ang(a) },
                    StationMove::Spin { about: Y, by: ang(b) },
                    StationMove::Spin { about: Z, by: ang(cc) },
                    StationMove::Slide { along: X, by: len(o[0]) },
                    StationMove::Slide { along: Y, by: len(o[1]) },
                    StationMove::Slide { along: Z, by: len(o[2]) },
                ],
            }
        })
        .collect();
    let loft = insert(
        &mut doc,
        Node::Loft {
            first: sq.into(),
            first_id: None,
            then,
            v_degree: Formula::count(3),
        },
        tol,
    );
    // Back into the coil's own axes: its axis on z, so copies are laid
    // out across it and two coils of one part axis are coaxial.
    let turns = TargetAxis::ALL.into_iter().zip(euler(home.1)).filter(|&(_, r)| r != 0.0);
    let mut moves: Vec<_> = turns.map(|(x, r)| (Coord::spin(x), ang(r))).collect();
    moves.extend(slides(home.0));
    let copy = insert(
        &mut doc,
        Node::place(BodyRead::plain(loft), Operand::Var(VarId::WORLD), Placed::unmated(moves).bundle()),
        tol,
    );
    set_product(&mut doc, &[copy], tol);
    doc
}
/// Shank and head, one full revolve of an L.
fn plain_doc(id: &str, tol: Tol) -> ProfileDoc {
    let mut doc = ProfileDoc::empty(DocumentId::derive(id), tol);
    let (r, l, hr, hl) = (7.0e-3, 24.0e-3, 12.0e-3, 8.0e-3);
    let p = profile(
        &mut doc,
        vec![
            LoopProgram::polygon([
                (0.0, 0.0),
                (r, 0.0),
                (r, l),
                (hr, l),
                (hr, l + hl),
                (0.0, l + hl),
            ])
            .unwrap(),
        ],
        tol,
    );
    let body = insert(
        &mut doc,
        Node::Revolve {
            profile: p.into(),
            axis_through: [len(0.0), len(0.0)],
            axis_heading: Formula::turn_over(4).unwrap(),
            angle: Formula::turn_over(1).unwrap(),
        },
        tol,
    );
    let copy = place(&mut doc, body, [0.0; 3], tol);
    set_product(&mut doc, &[copy], tol);
    doc
}

const BOLT_SCALE: f64 = 0.05;
/// The part documents by kind, and the spacing that separates copies.
fn part(kind: &str, tol: Tol) -> (ProfileDoc, f64) {
    match kind {
        "spring" => (spring_doc("probe-spring", TOUR.scaled(BOLT_SCALE), tol), 0.03),
        "spring-tour" => (spring_doc("probe-spring-tour", TOUR, tol), 0.6),
        "spring-1turn" => (
            spring_doc("probe-spring-1", Coil { turns: 1, ..TOUR.scaled(BOLT_SCALE) }, tol),
            0.03,
        ),
        "spring-12turn" => (
            spring_doc("probe-spring-12", Coil { turns: 12, ..TOUR.scaled(BOLT_SCALE) }, tol),
            0.03,
        ),
        "spring-coarse" => (
            spring_doc("probe-spring-c", Coil { per_turn: 16, ..TOUR.scaled(BOLT_SCALE) }, tol),
            0.03,
        ),
        "plain" => (plain_doc("probe-plain", tol), 0.04),
        k => panic!("no part {k}"),
    }
}
fn workspace(docs: &[&ProfileDoc], tol: Tol) -> (Workspace, Vec<DocRef>) {
    let dir = std::env::temp_dir().join(format!("thread-scale-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut ws = Workspace::open(&dir).unwrap();
    let refs = docs
        .iter()
        .map(|d| {
            ws.create(d, &[], Missing::Refuse, tol).unwrap();
            DocRef {
                id: d.id(),
                pin: content_pin(d, tol).unwrap(),
            }
        })
        .collect();
    (ws, refs)
}
fn opts(ws: &Workspace) -> EvalOptions {
    let resolver: Arc<dyn PartResolver> = Arc::new(ws.clone());
    EvalOptions {
        resolver: Some(resolver),
        ..EvalOptions::default()
    }
}
fn instance(doc: &mut ProfileDoc, r: DocRef, at: [f64; 3], tol: Tol) -> RecipeNodeId {
    let bundle = if at == [0.0; 3] {
        stand().bundle()
    } else {
        Placed::unmated(slides(at)).bundle()
    };
    insert(
        doc,
        Node::instantiate_part(r, Operand::Var(VarId::WORLD), bundle),
        tol,
    )
}
fn grid(i: usize, n: usize, step: f64) -> [f64; 3] {
    let side = (n as f64).sqrt().ceil() as usize;
    [(i % side) as f64 * step, (i / side) as f64 * step, 0.0]
}
fn run(doc: &ProfileDoc, prior: Option<&Evaluation<f64>>, o: &EvalOptions, tol: Tol) -> Evaluation<f64> {
    let ev = evaluate::<f64>(doc, prior, &CancelToken::new(), o, tol);
    if let Err(e) = product_ok(doc, &ev) {
        println!("{{\"refused\":{e:?}}}");
    }
    ev
}
fn product_ok(doc: &ProfileDoc, ev: &Evaluation<f64>) -> Result<(), String> {
    for id in doc.ids() {
        if let Err(e) = ev.stand(id) {
            let e = format!("{id:?} {e:?}");
            if !e.contains("NotEvaluated") {
                return Err(e.chars().take(1500).collect());
            }
        }
    }
    Ok(())
}

fn viewer_stages(log: &Log, doc: &ProfileDoc, ev: &Arc<Evaluation<f64>>, body: &AtRestBody<f64>, tol: Tol) {
    use viewer::{generation::Generation, pickindex::{PickIndex, PictureKey}, scene, world::Shown};
    let ask = scene::DisplayTolerance::new(scene::INITIAL_DELTA).unwrap();
    let fit = log.time("view.fit_delta", || scene::fit_delta(body, ask, tol));
    let fit = match fit {
        Ok(f) => f,
        Err(e) => return log.line("view.fit_delta.refused", &format!("\"why\":{:?}", e.to_string())),
    };
    log.line("view.delta", &format!("\"delta_m\":{:e},\"asked_m\":{:e}", fit.delta.get(), ask.get()));
    let mut memo = pncad::select::PickMemo::new();
    let key = PictureKey::of(Generation::FIRST.next(), fit.delta, Shown::none());
    let index = log.time("view.mesh_and_pick_index", || PickIndex::build_with(doc, ev, key.clone(), tol, &mut memo));
    let index = match index {
        Ok(i) => i,
        Err(e) => return log.line("view.index.refused", &format!("\"why\":{:?}", e.to_string())),
    };
    let tris: usize = index.parts().iter().map(|p| pncad::mesh::validate::triangle_count(p.mesh())).sum();
    log.line("view.triangles", &format!("\"triangles\":{tris},\"parts\":{},\"undrawn\":{},\"why_undrawn\":{:?}",
        index.parts().len(), index.undrawn().len(), index.undrawn().first().map(|u| format!("{}", u.error())).unwrap_or_default()));
    let mesh = log.time("view.scene_buffers", || index.scene());
    if let Ok(m) = &mesh {
        log.line("view.scene_bytes", &format!("\"vertices\":{},\"positions\":{},\"normals\":{},\"ids\":{},\"flags\":{}",
            m.positions().len(), size_of_val(m.positions()), size_of_val(m.normals()), size_of_val(m.ids()), size_of_val(m.flags())));
    }
    // One pick straight down on the first copy, and a rebuild with nothing moved.
    let again = log.time("view.index_rebuild_nothing_changed", || PickIndex::build_with(doc, ev, key, tol, &mut memo));
    drop(black_box(again));
    log.time("view.drop", || drop((mesh, index)));
}

fn body_split(log: &Log, body: &Body<f64>) {
    let held = |f: &dyn Fn() -> Box<dyn std::any::Any>| {
        let b = live();
        let x = f();
        let n = live() - b;
        drop(x);
        n
    };
    let whole = held(&|| Box::new(body.clone()));
    let surf = held(&|| Box::new(body.surface_slots().map(|(_, s)| s.clone()).collect::<Vec<_>>()));
    // A net is behind an `Arc` a body clone shares and a moved copy does not.
    let nets = held(&|| Box::new(body.described_surfaces().filter_map(|(_, s)| match s {
        pncad::geom::Surface::Nurbs(n) => Some((**n).clone()),
        _ => None,
    }).collect::<Vec<_>>()));
    let curves = held(&|| Box::new(body.curves().map(|(_, s)| s.clone()).collect::<Vec<_>>()));
    let pcurves = held(&|| Box::new(body.pcurves().map(|(_, s)| s.clone()).collect::<Vec<_>>()));
    let points = held(&|| Box::new(body.points().map(|(_, s)| *s).collect::<Vec<_>>()));
    log.line("bytes.body_clone", &format!(
        "\"whole_without_nets\":{whole},\"nets\":{nets},\"surfaces\":{surf},\"curves\":{curves},\"pcurves\":{pcurves},\"points\":{points},\"topology_and_provenance\":{},\"faces\":{},\"edges\":{},\"vertices\":{},\"control_points\":{}",
        whole - surf - curves - pcurves - points,
        body.faces().count(), body.edges().count(), body.vertices().count(),
        body.faces().map(|(f, _)| match body.face_surface(f) { Ok(pncad::geom::Surface::Nurbs(n)) => n.control().len(), _ => 0 }).sum::<usize>()));
    // Where the spline walls lie, from the coil's axis: checks the axes.
    let mut r = (f64::INFINITY, 0.0f64);
    let mut z = (f64::INFINITY, f64::NEG_INFINITY);
    for (f, _) in body.faces() {
        if let Ok(pncad::geom::Surface::Nurbs(n)) = body.face_surface(f) {
            for p in n.control() {
                let q = p.x.hypot(p.y);
                r = (r.0.min(q), r.1.max(q));
                z = (z.0.min(p.z), z.1.max(p.z));
            }
        }
    }
    log.line("net.extent", &format!("\"radius\":\"{:.7}..{:.7}\",\"z\":\"{:.7}..{:.7}\"", r.0, r.1, z.0, z.1));
}

fn asm(kind: &str, n: usize, family: bool) {
    let tol = Tol::witness();
    let log = Log::new(if family { "asm-family" } else { "asm" }, kind, n);
    let (part_doc, step) = part(kind, tol);
    let (ws, refs) = workspace(&[&part_doc], tol);
    let o = opts(&ws);
    let part_ev = log.time("part.evaluate", || run(&part_doc, None, &o, tol));
    drop(part_ev);
    let mut doc = ProfileDoc::empty(DocumentId::derive("probe-assembly"), tol);
    let mut first = None;
    log.time("author", || {
        if family {
            author_family(&mut doc, refs[0], n, step, tol);
        } else {
            let made: Vec<_> = (0..n)
                .map(|i| instance(&mut doc, refs[0], grid(i, n, step), tol))
                .collect();
            first = made.last().copied();
            set_product(&mut doc, &made, tol);
        }
    });
    let text = log.time("save", || save(&doc, tol).unwrap());
    log.line("save.size", &format!("\"file_bytes\":{}", text.len()));
    let back = log.time("load", || load(&text, tol).unwrap());
    drop((back, text));
    let ev = Arc::new(log.time("evaluate", || run(&doc, None, &o, tol)));
    let product = log.time("gather(product_recorded)", || product_recorded(&doc, &ev, tol));
    let product = match product {
        Ok(p) => p,
        Err(e) => return log.line("gather.refused", &format!("\"why\":{:?}", format!("{e:?}").chars().take(2000).collect::<String>())),
    };
    log.line("census.says", &format!("\"findings\":{},\"rows\":{},\"solids\":{},\"first\":{:?}",
        product.census.len(), product.coincidences.len(), product.solid_copies.len(),
        product.census.first().map(|f| format!("{f:?}").chars().take(600).collect::<String>()).unwrap_or_default()));
    // All but connectedness here; that one runs last, on its own.
    use pncad::document::{Advisory, Severity};
    let cfg = ChecksConfig { connectedness: Advisory::Off, ..ChecksConfig::default() };
    let checked = log.time("checks.all_but_connectedness", || run_checks_at_rest_on(&doc, &ev, Subject::Product(&product), &cfg, tol));
    match checked {
        Ok((report, door)) => {
            log.line("checks.says", &format!("\"findings\":{},\"door\":{}", report.findings.len(), door.is_some()));
            if let Some(job) = door {
                let stop = Stop::canceled_by(&CancelToken::new());
                let r = log.time("checks.coincidence_door", || job.run(&doc, &stop).is_ok());
                black_box(r);
            }
        }
        Err(e) => log.line("checks.refused", &format!("\"why\":{:?}", format!("{e:?}").chars().take(800).collect::<String>())),
    }
    if n <= 10 {
        body_split(&log, &product.body);
    }
    let body = log.time("view.product_in_world", || viewer::scene::product_in_world(product, tol).unwrap());
    viewer_stages(&log, &doc, &ev, &body, tol);
    let step_out = log.time("step_export", || pncad::step_export::step_string(&body, &pncad::step_export::StepOptions::default(), tol));
    match &step_out {
        Ok(s) => log.line("step.size", &format!("\"file_bytes\":{}", s.len())),
        Err(e) => log.line("step.refused", &format!("\"why\":{:?}", e.to_string())),
    }
    drop((step_out, body));
    // An edit: slide the last copy a little, evaluate from the prior, gather.
    if let Some(at) = first {
        let mut p = grid(n - 1, n, step);
        p[2] = 1.0e-3;
        let mut moved = doc.clone();
        log.time("edit.apply", || edit(&mut moved, &Placed::unmated(slides(p)).write(at), tol));
        let ev2 = log.time("edit.evaluate_from_prior", || run(&moved, Some(&ev), &o, tol));
        let p2 = log.time("edit.gather", || product_recorded(&moved, &ev2, tol).is_ok());
        black_box(p2);
    }
    // One classification an instance: the caller's `connect` cap on N.
    if n <= std::env::var("CONNECT_MAX").ok().and_then(|v| v.parse().ok()).unwrap_or(usize::MAX) {
        let product = product_recorded(&doc, &ev, tol).unwrap();
        let cfg = ChecksConfig {
            connectedness: Advisory::Warn,
            unproven_coincidence: Advisory::Off,
            at_rest: Severity::Off,
            unused: Advisory::Off,
        };
        let r = log.time("checks.connectedness", || run_checks_at_rest_on(&doc, &ev, Subject::Product(&product), &cfg, tol));
        log.line("checks.connectedness.says", &format!("\"findings\":\"{:?}\"", r.map(|r| r.0.findings.len()).map_err(|e| format!("{e:?}"))));
    }
    let _ = std::fs::remove_dir_all(ws.root());
}

/// One instance in a space of its own, patterned over `k = index(n)`,
/// each member placed by a formula, one `⊔` over the family read whole.
fn author_family(doc: &mut ProfileDoc, r: DocRef, n: usize, step: f64, tol: Tol) {
    let k = VarName::new("k").unwrap();
    edit(
        doc,
        &pncad::pattern::index_decl(k.clone(), Formula::count(n as i64), None),
        tol,
    );
    let one = insert(
        doc,
        Node::instantiate_part(r, Operand::Var(VarId::WORLD), stand().bundle()),
        tol,
    );
    let row = insert(
        doc,
        pncad::pattern::linear_pattern(
            &k,
            BodyRead::plain(Operand::Node(one)),
            Operand::Var(VarId::WORLD),
            &[(pncad::pattern::RowDirection::Axis(TargetAxis::X), len(step))],
            None,
        )
        .unwrap(),
        tol,
    );
    let var = doc.var_named("k").unwrap();
    let outputs = doc.outputs(row);
    edit(doc, &pncad::pattern::yields_edit(var, &outputs), tol);
    set_product(doc, &[row], tol);
}

fn holes(how: &str, n: usize) {
    let tol = Tol::witness();
    let log = Log::new("holes", how, n);
    let mut doc = ProfileDoc::empty(DocumentId::derive("probe-plate"), tol);
    let side = 0.110f64.max((n as f64).sqrt().ceil() * 0.011);
    let t = 3.0e-3;
    let cols = (n as f64).sqrt().ceil() as usize;
    let at = |i: usize| {
        let pitch = side / cols as f64;
        (((i % cols) as f64 + 0.5) * pitch, ((i / cols) as f64 + 0.5) * pitch)
    };
    let plate = LoopProgram::rectangle(side / 2.0, side / 2.0, side, side).unwrap();
    let hole = |i: usize| {
        let (x, y) = at(i);
        LoopProgram::circle(x, y, 2.0e-3).unwrap()
    };
    let mut last = None;
    log.time("author", || {
        if how == "loops" {
            let loops = std::iter::once(plate.clone()).chain((0..n).map(hole)).collect();
            let p = profile(&mut doc, loops, tol);
            last = Some(insert(&mut doc, Node::Extrude { profile: p.into(), distance: len(t) }, tol));
            return;
        }
        let p = profile(&mut doc, vec![plate.clone()], tol);
        let blank = insert(&mut doc, Node::Extrude { profile: p.into(), distance: len(t) }, tol);
        // Each pin a copy placed so it runs through and clear of both faces.
        let c = profile(&mut doc, vec![LoopProgram::circle(0.0, 0.0, 2.0e-3).unwrap()], tol);
        let pin = insert(&mut doc, Node::Extrude { profile: c.into(), distance: len(3.0 * t) }, tol);
        let blank = place(&mut doc, blank, [0.0; 3], tol);
        let pins: Vec<_> = (0..n)
            .map(|i| {
                let (x, y) = at(i);
                place(&mut doc, pin, [x, y, -t], tol)
            })
            .collect();
        let bodies = |v: &[RecipeNodeId]| Bodies::spelled(v.iter().map(|&n| BodyRead::plain(n)).collect());
        last = Some(match how {
            "chain" => pins.iter().fold(blank, |body, &pin| {
                insert(&mut doc, Node::Subtract { from: BodyRead::plain(body), tool: bodies(&[pin]) }, tol)
            }),
            "tools" => insert(&mut doc, Node::Subtract { from: BodyRead::plain(blank), tool: bodies(&pins) }, tol),
            "union" => {
                let u = insert(&mut doc, Node::Union { members: bodies(&pins) }, tol);
                insert(&mut doc, Node::Subtract { from: BodyRead::plain(blank), tool: bodies(&[u]) }, tol)
            }
            h => panic!("no way {h}"),
        });
    });
    let made = last.unwrap();
    let product = if how == "loops" { place(&mut doc, made, [0.0; 3], tol) } else { made };
    set_product(&mut doc, &[product], tol);
    let o = EvalOptions::default();
    let ev = Arc::new(log.time("evaluate", || run(&doc, None, &o, tol)));
    let p = log.time("gather(product_recorded)", || product_recorded(&doc, &ev, tol));
    match p {
        Ok(p) => {
            log.line("result", &format!("\"faces\":{},\"solids\":{}", p.body.faces().count(), p.solid_copies.len()));
            let body = viewer::scene::product_in_world(p, tol).unwrap();
            viewer_stages(&log, &doc, &ev, &body, tol);
        }
        Err(e) => log.line("refused", &format!("\"why\":{:?}", format!("{e:?}").chars().take(1500).collect::<String>())),
    }
}

/// `n` separated pairs of nested coaxial springs, `gap` between the
/// outer face of the inner wire and the inner face of the outer's.
fn near(n: usize, gap: f64, turns: u32) {
    let tol = Tol::witness();
    let log = Log::new("near", &format!("gap{gap:e}-turns{turns}"), n);
    let inner = Coil { turns, ..TOUR.scaled(BOLT_SCALE) };
    // The minimizing frame rolls the wire about the path, so the square's
    // corners sweep out its circumscribed circle: `gap` is between those.
    let outer = Coil { r: inner.r + 2.0 * 2.0f64.sqrt() * inner.wire_h + gap, ..inner };
    let (a, b) = (spring_doc("probe-in", inner, tol), spring_doc("probe-out", outer, tol));
    let (ws, refs) = workspace(&[&a, &b], tol);
    let o = opts(&ws);
    let mut doc = ProfileDoc::empty(DocumentId::derive("probe-near"), tol);
    let made: Vec<_> = (0..n)
        .flat_map(|i| {
            let p = grid(i, n, 0.05);
            // Both parts carry their coil's axis on z through the origin.
            [
                instance(&mut doc, refs[0], p, tol),
                instance(&mut doc, refs[1], p, tol),
            ]
        })
        .collect();
    set_product(&mut doc, &made, tol);
    let ev = log.time("evaluate", || run(&doc, None, &o, tol));
    match log.time("gather(product_recorded)", || product_recorded(&doc, &ev, tol)) {
        Ok(p) => {
            let kinds: Vec<String> = p.census.iter().map(|f| format!("{f:?}").chars().take(90).collect()).collect();
            log.line("census.says", &format!("\"findings\":{},\"rows\":{},\"first\":{:?},\"heads\":{:?}",
                p.census.len(), p.coincidences.len(),
                p.census.first().map(|f| format!("{f:?} || {f}").chars().take(1500).collect::<String>()).unwrap_or_default(),
                kinds.iter().take(6).cloned().collect::<Vec<_>>().join(" ;; ")));
            let cfg = ChecksConfig { connectedness: pncad::document::Advisory::Off, ..ChecksConfig::default() };
            match log.time("checks.all_but_connectedness", || run_checks_at_rest_on(&doc, &ev, Subject::Product(&p), &cfg, tol)) {
                Ok((r, _)) => log.line("checks.says", &format!("\"findings\":{},\"first\":{:?}", r.findings.len(),
                    r.findings.first().map(|f| format!("{f:?}").chars().take(1200).collect::<String>()).unwrap_or_default())),
                Err(e) => log.line("checks.refused", &format!("\"why\":{:?}", format!("{e:?}").chars().take(800).collect::<String>())),
            }
        }
        Err(e) => log.line("refused", &format!("\"why\":{:?}", format!("{e:?}").chars().take(1500).collect::<String>())),
    }
    let _ = std::fs::remove_dir_all(ws.root());
}

fn single(kind: &str, embed: bool) {
    let tol = Tol::witness();
    let log = Log::new("single", kind, 1);
    let body = if let Some(which) = kind.strip_prefix("kernel-") {
        let c = if which == "tour" { TOUR } else { TOUR.scaled(BOLT_SCALE) };
        let path = c.path();
        let (t0, _) = path.domain();
        let (p, d) = path.ders1(t0);
        let band = pncad::geom_core::Band::linear(tol).unwrap();
        let _: Vec3<f64> = d;
        let dir = pncad::geom_core::UnitVec3::new(d, "probe start", band).unwrap();
        let f = pncad::geom_core::RigidMotion::axes_xy(p)
            .turned_onto(dir, pncad::geom_core::Lever::session_box(), "probe start", band, tol)
            .unwrap();
        let h = c.wire_h;
        let wire = pncad::prelude::polygon(&[(-h, -h), (h, -h), (h, h), (-h, h)], tol).unwrap();
        let st = (c.turns * c.per_turn + 1) as usize;
        Arc::new(log.time("sweep_body(build+finish)", || {
            pncad::sweep::sweep_body::<f64>(&[wire], pncad::profile::SketchPlane::from_frame(f), &path, st, 3, tol)
                .unwrap().body
        }))
    } else {
        let (doc, _) = part(kind, tol);
        let ev = Arc::new(log.time("evaluate", || run(&doc, None, &EvalOptions::default(), tol)));
        let p = log.time("gather(product_recorded)", || product_recorded(&doc, &ev, tol)).unwrap();
        let b = viewer::scene::product_in_world(p, tol).unwrap();
        viewer_stages(&log, &doc, &ev, &b, tol);
        Arc::new(b)
    };
    let raw: &Body<f64> = &body;
    body_split(&log, raw);
    log.time("body.clone", || drop(black_box(raw.clone())));
    log.time("validate(tier1)", || topo::validate(raw).unwrap());
    log.time("validate_closed(tier2)", || topo::validate_closed(raw).unwrap());
    log.time("validate_geometric(tier3)", || topo::validate_geometric(raw, tol).unwrap());
    log.time("validate_pseudomanifold(tier3+census)", || topo::validate_pseudomanifold(raw, body.records(), tol).is_ok());
    log.time("mass_properties", || black_box(topo::mass_properties(&*body, tol, topo::Settle::Resolution(pncad::quantity::Length::from_meters(1.024e-6)).within(topo::Budget::readings(1.0e6))).is_ok()));
    if embed {
        use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, embedded};
        let g = log.time("embed.geometric(facts)", || topo::geometric(raw, tol).unwrap());
        for pairs in [65_536usize] {
            let faces = raw.faces().map(|(k, _)| k).collect();
            let r = log.time(&format!("embedded(pairs={pairs})"), || {
                embedded(&g, faces, pncad::geom_core::Band::linear(tol).unwrap(),
                    Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: pairs })
            });
            log.line("embedded.says", &format!("\"verdict\":{:?},\"receipt\":{:?}",
                format!("{:?}", r.verdict).chars().take(800).collect::<String>(), format!("{:?}", r.receipt)));
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize| a[i].parse::<usize>().unwrap();
    match a[0].as_str() {
        "asm" => asm(&a[1], n(2), false),
        "fam" => asm(&a[1], n(2), true),
        "holes" => holes(&a[1], n(2)),
        "near" => near(n(1), a[2].parse().unwrap(), a.get(3).map_or(6, |t| t.parse().unwrap())),
        "single" => single(&a[1], a.get(2).is_some()),
        m => panic!("no mode {m}"),
    }
}
