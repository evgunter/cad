//! Review probes for PR 12078 (reviewer r2): bodies of the reviewer's own,
//! moved, offset and shelled natively and after a STEP round trip, against
//! volumes integrated slice by slice with no kernel code in them.
//!
//! Every case prints one `ROW|` line. A case that builds with a wrong
//! volume is `WRONG`; a refusal is `REFUSED` with its cause; a panic is
//! `PANIC`.

use core::f64::consts::{FRAC_PI_2, PI};
use std::panic::{AssertUnwindSafe, catch_unwind};

use geom_core::{Band, Point2, Point3, Tol, UnitVec3, Vec2, Vec3, WorkAllowance};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, SketchPlane};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::splitting::{SplitPart, SplitPlane, split};
use topo::{AtRestBody, Body};

fn tol() -> Tol {
    Tol::witness()
}

// ---------------------------------------------------------------- oracle

/// A half-space `a·x + b·z + ny·y ≤ c` (unit normal).
#[derive(Clone, Copy, Debug)]
struct Hp {
    a: f64,
    b: f64,
    ny: f64,
    c: f64,
}

impl Hp {
    /// The side of the plane through `o` with normal `n` that `n` points
    /// away from (`keep_above = false`) or to (`true`).
    fn of(o: Point3<f64>, n: Vec3<f64>, keep_above: bool) -> Self {
        let len = (n.x * n.x + n.y * n.y + n.z * n.z).sqrt();
        let n = Vec3::new(n.x / len, n.y / len, n.z / len);
        let c = n.x * o.x + n.y * o.y + n.z * o.z;
        if keep_above {
            Self { a: -n.x, b: -n.z, ny: -n.y, c: -c }
        } else {
            Self { a: n.x, b: n.z, ny: n.y, c }
        }
    }
    fn moved_out(self, d: f64) -> Self {
        Self { c: self.c + d, ..self }
    }
}

fn clip(poly: &[(f64, f64)], (a, b, c): (f64, f64, f64)) -> Vec<(f64, f64)> {
    let n = poly.len();
    let mut out = Vec::with_capacity(n + 2);
    for i in 0..n {
        let p = poly[i];
        let q = poly[(i + 1) % n];
        let fp = a * p.0 + b * p.1 - c;
        let fq = a * q.0 + b * q.1 - c;
        if fp <= 0.0 {
            out.push(p);
        }
        if (fp < 0.0 && fq > 0.0) || (fp > 0.0 && fq < 0.0) {
            let t = fp / (fp - fq);
            out.push((p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1)));
        }
    }
    out
}

/// The signed area of the disc of radius `r` about the origin inside the
/// triangle `(0, p, q)`.
fn tri(p: (f64, f64), q: (f64, f64), r: f64) -> f64 {
    let d = (q.0 - p.0, q.1 - p.1);
    let a = d.0 * d.0 + d.1 * d.1;
    let b = 2.0 * (p.0 * d.0 + p.1 * d.1);
    let c = p.0 * p.0 + p.1 * p.1 - r * r;
    let mut ts = vec![0.0];
    let disc = b * b - 4.0 * a * c;
    if a > 0.0 && disc > 0.0 {
        let s = disc.sqrt();
        for t in [(-b - s) / (2.0 * a), (-b + s) / (2.0 * a)] {
            if t > 0.0 && t < 1.0 {
                ts.push(t);
            }
        }
    }
    ts.push(1.0);
    let mut area = 0.0;
    for w in ts.windows(2) {
        let u = (p.0 + w[0] * d.0, p.1 + w[0] * d.1);
        let v = (p.0 + w[1] * d.0, p.1 + w[1] * d.1);
        let m = (0.5 * (u.0 + v.0), 0.5 * (u.1 + v.1));
        let cross = u.0 * v.1 - u.1 * v.0;
        // Strictly inside: a line that only touches the disc has its
        // midpoint on the circle, and is outside.
        if m.0 * m.0 + m.1 * m.1 < r * r * (1.0 - 1e-12) {
            area += 0.5 * cross;
        } else {
            let dot = u.0 * v.0 + u.1 * v.1;
            area += 0.5 * r * r * cross.atan2(dot);
        }
    }
    area
}

/// The area of the disc of radius `r` inside every half-plane
/// `a·x + b·z ≤ c`.
fn slice_area(r: f64, hps: &[(f64, f64, f64)]) -> f64 {
    if r <= 0.0 {
        return 0.0;
    }
    let big = 10.0 * (r + 1.0);
    let mut poly = vec![(-big, -big), (big, -big), (big, big), (-big, big)];
    for &hp in hps {
        poly = clip(&poly, hp);
        if poly.len() < 3 {
            return 0.0;
        }
    }
    let n = poly.len();
    (0..n).map(|i| tri(poly[i], poly[(i + 1) % n], r)).sum::<f64>().abs()
}

/// A convex solid of revolution cut by half-spaces: the radius at `y`, over
/// `y ∈ [y0, y1]`.
fn volume(r: &dyn Fn(f64) -> f64, (y0, y1): (f64, f64), hps: &[Hp]) -> f64 {
    let n = 40_000usize;
    let h = (y1 - y0) / n as f64;
    let f = |y: f64| {
        let at: Vec<_> = hps.iter().map(|hp| (hp.a, hp.b, hp.c - hp.ny * y)).collect();
        slice_area(r(y), &at)
    };
    let mut s = f(y0) + f(y1);
    for i in 1..n {
        s += if i % 2 == 1 { 4.0 } else { 2.0 } * f(y0 + h * i as f64);
    }
    s * h / 3.0
}

/// A cone of revolution about `y`, radius `r0 + k·(y − ya)`, between the
/// stations `ya` and `yb`, with a cap at each station whose radius there is
/// positive, and its half-spaces.
#[derive(Clone)]
struct Solid {
    ya: f64,
    yb: f64,
    r0: f64,
    k: f64,
    hps: Vec<Hp>,
}

impl Solid {
    fn radius(&self, t: f64) -> impl Fn(f64) -> f64 + '_ {
        move |y| (self.r0 + self.k * (y - self.ya) - t * self.k.hypot(1.0)).max(0.0)
    }
    /// The volume of the solid with every face moved in by `t` (out for a
    /// negative one).
    fn inset(&self, t: f64) -> f64 {
        let apex_a = self.r0.abs() < 1e-12;
        let apex_b = (self.r0 + self.k * (self.yb - self.ya)).abs() < 1e-12;
        let slide = t.abs() * self.k.hypot(1.0) / self.k.abs().max(1e-300) + 1e-6;
        let ya = if apex_a { self.ya - slide } else { self.ya + t };
        let yb = if apex_b { self.yb + slide } else { self.yb - t };
        let hps: Vec<_> = self.hps.iter().map(|hp| hp.moved_out(-t)).collect();
        volume(&self.radius(t), (ya, yb), &hps)
    }
    fn with(&self, hp: Hp) -> Self {
        let mut s = self.clone();
        s.hps.push(hp);
        s
    }
}

// ---------------------------------------------------------------- bodies

fn revolved(pts: &[(f64, f64)], turn: Revolution<f64>) -> Body<f64> {
    let lp = bulge_loop(pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect());
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .expect("the meridian validates");
    revolve(
        &profile,
        RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        turn,
        tol(),
    )
    .expect("revolves")
    .body
    .into_body()
}

fn fin(body: &Body<f64>) -> AtRestBody<f64> {
    sweep::test_support::finished("a probe body", body.clone(), tol())
}

fn unit(v: Vec3<f64>) -> UnitVec3<f64> {
    let band = Band::linear(tol()).expect("band");
    UnitVec3::new(v, topo::PoseQueryRead::UnitNorm, band).expect("a normal has a length")
}

/// The side of `body` the plane's normal points to (`above`) or away from.
fn keep(body: &Body<f64>, o: Point3<f64>, n: Vec3<f64>, above: bool) -> Result<Body<f64>, String> {
    let plane = SplitPlane {
        origin: o,
        normal: unit(n),
    };
    let got = split(&fin(body), &plane, tol()).map_err(|e| short(&format!("split: {e:?}")))?;
    let part = if above { &got.above } else { &got.below };
    match part {
        SplitPart::Body(b) => Ok(Body::clone(b)),
        SplitPart::Empty => Err("split: no material".into()),
    }
}

fn short(s: &str) -> String {
    let s: String = s.chars().filter(|c| *c != '\n').collect();
    if s.len() > 420 { format!("{}…", &s[..420]) } else { s }
}

fn step(body: &Body<f64>) -> Result<Body<f64>, String> {
    let text = step_export::step_string(&fin(body), &step_export::StepOptions::default(), tol())
        .map_err(|e| short(&format!("export: {e:?}")))?;
    match step_import::import_step(&text, &step_import::ImportOptions::default(), tol()) {
        Ok(step_import::StepImport::Solid { body, .. }) => Ok(Body::clone(&body)),
        Ok(other) => Err(short(&format!("import: no solid: {other:?}"))),
        Err(e) => Err(short(&format!("import: {e:?}"))),
    }
}

fn measure(body: &AtRestBody<f64>) -> (f64, f64) {
    let m = topo::test_support::pinned_volume("measured", body, tol());
    (m.volume, m.volume_pad)
}

// ---------------------------------------------------------------- doors

type Op<'a> = &'a dyn Fn(&Body<f64>) -> Result<AtRestBody<f64>, String>;

/// The per-chart door: the plane face across `n` through `at`, moved `d`
/// along `n`.
fn move_face(body: &Body<f64>, at: Point3<f64>, n: Vec3<f64>, d: f64) -> Result<AtRestBody<f64>, String> {
    let len = (n.x * n.x + n.y * n.y + n.z * n.z).sqrt();
    let n = Vec3::new(n.x / len, n.y / len, n.z / len);
    let across: Vec<_> = body
        .faces()
        .filter_map(|(key, _)| match body.face_surface(key) {
            Ok(geom::Surface::Plane { frame, .. }) => {
                let along = frame.axis().dot(n);
                let on = (frame.origin() - at).dot(n).abs() < 1e-6;
                (on && along.abs() > 1.0 - 1e-9).then_some((key, along.signum()))
            }
            _ => None,
        })
        .collect();
    let [(face, along)] = across[..] else {
        return Err(format!("faces across the cut: {}", across.len()));
    };
    let mut work = body.clone();
    topo::replace_face_offset(&mut work, face, along * d, tol(), WorkAllowance::ONE)
        .map_err(|e| short(&format!("{e:?}")))?;
    Ok(fin(&work))
}

fn chart_moves(body: &Body<f64>, t: f64) -> Vec<topo::ChartMove<f64>> {
    let mut charts: Vec<(topo::SurfaceKey, topo::ChartMove<f64>)> = Vec::new();
    for (key, face) in body.faces() {
        match charts.iter_mut().find(|(s, _)| *s == face.surface) {
            Some((_, chart)) => chart.faces.push(key),
            None => charts.push((
                face.surface,
                topo::ChartMove {
                    faces: vec![key],
                    distance: face.sense.signed(-t),
                },
            )),
        }
    }
    charts.into_iter().map(|(_, chart)| chart).collect()
}

/// The general door: every face in by `t`.
fn all_in(body: &Body<f64>, t: f64) -> Result<AtRestBody<f64>, String> {
    let mut work = body.clone();
    let moves = chart_moves(&work, t);
    let band = Band::linear(tol()).expect("band");
    topo::offset_surfaces_together(&mut work, &moves, band, tol(), WorkAllowance::ONE)
        .map_err(|e| short(&format!("{e:?}")))?;
    Ok(fin(&work))
}

/// The axial door: every face in by `t`.
fn axial_in(body: &Body<f64>, t: f64) -> Result<AtRestBody<f64>, String> {
    let mut work = body.clone();
    let moves = chart_moves(&work, t);
    let band = Band::linear(tol()).expect("band");
    topo::offset_charts_together(&mut work, &moves, band, tol())
        .map_err(|e| short(&format!("{e:?}")))?;
    Ok(fin(&work))
}

fn shelled(body: &Body<f64>, t: f64) -> Result<AtRestBody<f64>, String> {
    topo::shell(&fin(body), t, tol(), WorkAllowance::ONE)
        .map(|s| s.body)
        .map_err(|e| short(&format!("{e:?}")))
}

// ---------------------------------------------------------------- rows

fn payload(p: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = p.downcast_ref::<String>() {
        short(s)
    } else if let Some(s) = p.downcast_ref::<&str>() {
        short(s)
    } else {
        "a panic".into()
    }
}

/// One row: `op` on `body`, its volume against `want`. Returns what it
/// printed after `ROW|name|`.
fn row(name: &str, body: &Result<Body<f64>, String>, op: Op<'_>, want: f64) -> String {
    let started = std::time::Instant::now();
    let got = catch_unwind(AssertUnwindSafe(|| {
        let body = body.as_ref().map_err(Clone::clone)?;
        let made = op(body)?;
        Ok::<_, String>(measure(&made))
    }));
    let out = match got {
        Ok(Ok((v, pad))) => {
            let diff = v - want;
            let ok = diff.abs() <= pad + 1e-9 + 10.0 * tol().eps();
            format!(
                "{}|got {v:.10}|want {want:.10}|diff {diff:.2e}|pad {pad:.2e}",
                if ok { "AGREES" } else { "WRONG" }
            )
        }
        Ok(Err(why)) => format!("REFUSED|{why}"),
        Err(p) => format!("PANIC|{}", payload(p)),
    };
    println!("ROW|{name}|{out}|{:.1}s", started.elapsed().as_secs_f64());
    out
}

/// A row run on the body as built and on the body read back from STEP.
fn both(name: &str, body: &Result<Body<f64>, String>, op: Op<'_>, want: f64) -> (String, String) {
    let native = row(&format!("{name} [native]"), body, op, want);
    let read = catch_unwind(AssertUnwindSafe(|| body.as_ref().map_err(Clone::clone).and_then(step)))
        .unwrap_or_else(|p| Err(format!("PANIC in the round trip: {}", payload(p))));
    let back = row(&format!("{name} [step]"), &read, op, want);
    (native, back)
}

fn guard<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|p| Err(format!("PANIC building: {}", payload(p))))
}

fn frustum(r0: f64, r1: f64) -> (Body<f64>, Solid) {
    let body = if r1 == 0.0 {
        revolved(&[(0.0, 0.0), (r0, 0.0), (0.0, 1.0)], Revolution::Full)
    } else if r0 == 0.0 {
        revolved(&[(0.0, 0.0), (r1, 1.0), (0.0, 1.0)], Revolution::Full)
    } else {
        revolved(&[(0.0, 0.0), (r0, 0.0), (r1, 1.0), (0.0, 1.0)], Revolution::Full)
    };
    let solid = Solid {
        ya: 0.0,
        yb: 1.0,
        r0,
        k: r1 - r0,
        hps: vec![],
    };
    (body, solid)
}

fn x_hat() -> Vec3<f64> {
    Vec3::new(1.0, 0.0, 0.0)
}
fn z_hat() -> Vec3<f64> {
    Vec3::new(0.0, 0.0, 1.0)
}
fn tilted(phi: f64) -> Vec3<f64> {
    Vec3::new(phi.sin(), phi.cos(), 0.0)
}

/// One cut of a cone, the half kept, and its cut face moved by each `d`.
fn cut_and_move(
    what: &str,
    (body, solid): &(Body<f64>, Solid),
    (o, n): (Point3<f64>, Vec3<f64>),
    above: bool,
    ds: &[f64],
    with_step: bool,
) {
    let half = guard(|| keep(body, o, n, above));
    let side = if above { "above" } else { "below" };
    // The half as cut, to see the oracle and the split agree.
    let as_cut = solid.with(Hp::of(o, n, above)).inset(0.0);
    row(&format!("{what}, {side}, as cut"), &half, &|b| Ok(fin(b)), as_cut);
    for &d in ds {
        let to = o + n * d;
        let want = solid.with(Hp::of(to, n, above)).inset(0.0);
        let name = format!("{what}, {side}, cut face moved {d:+}");
        let op = |b: &Body<f64>| move_face(b, o, n, d);
        if with_step {
            both(&name, &half, &op, want);
        } else {
            row(&format!("{name} [native]"), &half, &op, want);
        }
    }
}

/// Fails the test so that a hosted run prints its rows; `RPROBE_QUIET`
/// leaves it green.
fn done() {
    if std::env::var("RPROBE_QUIET").is_err() {
        panic!("PROBE-END: the rows are above; this failure only prints them");
    }
}

fn selected(family: &str) -> bool {
    match std::env::var("RPROBE") {
        Ok(want) => want.split(',').any(|w| w == family),
        Err(_) => true,
    }
}

/// F1: a frustum cut along its axis, the cut face moved near and far, on
/// both nappes.
#[test]
fn f1_axis_parallel_cuts_moved() {
    if !selected("f1") {
        return;
    }
    for (name, r0, r1) in [("narrowing", 1.0, 0.5), ("widening", 0.5, 1.0)] {
        let f = frustum(r0, r1);
        let o = Point3::new(0.3, 0.0, 0.0);
        cut_and_move(&format!("F1 {name} x=0.3"), &f, (o, x_hat()), true, &[0.07, -0.28, -0.45, 0.3], true);
        cut_and_move(&format!("F1 {name} x=0.3"), &f, (o, x_hat()), false, &[0.07, -0.28, -0.45, 0.3], false);
    }
    done();
}

/// F2: tilts at and near the parabola's, on both nappes.
#[test]
fn f2_tilts_near_the_parabola() {
    if !selected("f2") {
        return;
    }
    let alpha = 0.5f64.atan();
    for (name, r0, r1, sign) in [("narrowing", 1.0, 0.5, 1.0), ("widening", 0.5, 1.0, -1.0)] {
        let f = frustum(r0, r1);
        for off in [0.0, 1e-6, -1e-6, 1e-4, -1e-4, 1e-2, -1e-2, 0.3] {
            // The parabola's tilt is the wall's own: the plane runs along
            // the generator across the axis.
            let phi = FRAC_PI_2 - sign * alpha + off;
            let o = Point3::new(0.0, 0.5, 0.0);
            cut_and_move(
                &format!("F2 {name} off {off:e}"),
                &f,
                (o, tilted(phi)),
                true,
                &[-0.05, 0.1],
                off == 0.0 || off == 1e-2,
            );
        }
    }
    done();
}

/// F3: a cone whole to its apex, either way up: cuts along the axis moved
/// across it, and a tilted hyperbola moved past the apex.
#[test]
fn f3_whole_cones() {
    if !selected("f3") {
        return;
    }
    for (name, r0, r1) in [("apex up", 1.0, 0.0), ("apex down", 0.0, 1.0)] {
        let f = frustum(r0, r1);
        let o = Point3::new(0.1, 0.0, 0.0);
        cut_and_move(&format!("F3 {name} x=0.1"), &f, (o, x_hat()), true, &[-0.2, 0.4, -0.099], true);
        cut_and_move(&format!("F3 {name} x=0.1"), &f, (o, x_hat()), false, &[-0.2, 0.4], false);
        for phi in [1.2, 1.9] {
            cut_and_move(&format!("F3 {name} tilt {phi}"), &f, (o, tilted(phi)), true, &[0.05, -0.05, 0.35, -0.35], false);
            cut_and_move(&format!("F3 {name} tilt {phi}"), &f, (o, tilted(phi)), false, &[0.05, -0.35], false);
        }
    }
    done();
}

/// F4: a cone cut twice along its axis, so two hyperbolas meet at a corner
/// on the wall: the per-chart, the general and the axial doors, and shell.
#[test]
fn f4_cones_cut_twice() {
    if !selected("f4") {
        return;
    }
    for (name, r0, r1, (cx, cz)) in [
        ("widening, corner on the wall", 0.5, 1.0, (0.5, 0.5)),
        ("narrowing, line through", 1.0, 0.5, (0.3, 0.2)),
        ("whole cone, corner on the wall", 1.0, 0.0, (0.2, 0.3)),
    ] {
        let (body, solid) = frustum(r0, r1);
        let (ox, oz) = (Point3::new(cx, 0.0, 0.0), Point3::new(0.0, 0.0, cz));
        let piece = guard(|| keep(&keep(&body, ox, x_hat(), true)?, oz, z_hat(), true));
        let s = solid.with(Hp::of(ox, x_hat(), true)).with(Hp::of(oz, z_hat(), true));
        let v = s.inset(0.0);
        row(&format!("F4 {name}, as cut"), &piece, &|b| Ok(fin(b)), v);
        for d in [0.05, -0.05] {
            let want = solid
                .with(Hp::of(ox + x_hat() * d, x_hat(), true))
                .with(Hp::of(oz, z_hat(), true))
                .inset(0.0);
            both(&format!("F4 {name}, x face moved {d:+}"), &piece, &|b| move_face(b, ox, x_hat(), d), want);
        }
        for t in [0.02, -0.02] {
            both(&format!("F4 {name}, general door, all in {t:+}"), &piece, &|b| all_in(b, t), s.inset(t));
            both(&format!("F4 {name}, axial door, all in {t:+}"), &piece, &|b| axial_in(b, t), s.inset(t));
        }
        both(&format!("F4 {name}, shell 0.02"), &piece, &|b| shelled(b, 0.02), v - s.inset(0.02));
    }
    done();
}

/// F5: one cut, every face moved together and shelled: the axial door for
/// a cut along the axis, the general one for a tilted cut.
#[test]
fn f5_halves_offset_and_shelled() {
    if !selected("f5") {
        return;
    }
    let alpha = 0.5f64.atan();
    for (name, r0, r1, sign) in [("narrowing", 1.0, 0.5, 1.0), ("widening", 0.5, 1.0, -1.0)] {
        let (body, solid) = frustum(r0, r1);
        for (cut, o, n) in [
            ("x=0.3", Point3::new(0.3, 0.0, 0.0), x_hat()),
            ("parabola", Point3::new(0.0, 0.5, 0.0), tilted(FRAC_PI_2 - sign * alpha)),
            ("tilted hyperbola", Point3::new(0.0, 0.5, 0.0), tilted(FRAC_PI_2 - sign * alpha + 0.3)),
        ] {
            for above in [true, false] {
                let half = guard(|| keep(&body, o, n, above));
                let s = solid.with(Hp::of(o, n, above));
                let v = s.inset(0.0);
                let what = format!("F5 {name} {cut} {}", if above { "above" } else { "below" });
                let with_step = above;
                for t in [0.03, -0.03] {
                    let op = |b: &Body<f64>| all_in(b, t);
                    if with_step {
                        both(&format!("{what}, general door {t:+}"), &half, &op, s.inset(t));
                    } else {
                        row(&format!("{what}, general door {t:+} [native]"), &half, &op, s.inset(t));
                    }
                }
                let op = |b: &Body<f64>| shelled(b, 0.03);
                if with_step {
                    both(&format!("{what}, shell 0.03"), &half, &op, v - s.inset(0.03));
                } else {
                    row(&format!("{what}, shell 0.03 [native]"), &half, &op, v - s.inset(0.03));
                }
            }
        }
    }
    done();
}

/// A wedge of a whole cone, `turn` about its axis, apex up or down, base
/// `r0` and height `h`.
fn wedge(r0: f64, h: f64, turn: f64, up: bool) -> (Body<f64>, Solid) {
    let at = |x: f64, z: f64| (x, if up { z } else { h - z });
    let mut meridian = vec![at(0.0, 0.0), at(r0, 0.0), at(0.0, h)];
    if !up {
        meridian.reverse();
    }
    let body = revolved(&meridian, Revolution::Partial(turn));
    // The sector between azimuths 0 and `turn`, or its mirror image: the
    // volumes are the same.
    let hps = vec![
        Hp { a: 0.0, b: -1.0, ny: 0.0, c: 0.0 },
        Hp { a: -turn.sin(), b: turn.cos(), ny: 0.0, c: 0.0 },
    ];
    let solid = if up {
        Solid { ya: 0.0, yb: h, r0, k: -r0 / h, hps }
    } else {
        Solid { ya: 0.0, yb: h, r0: 0.0, k: r0 / h, hps }
    };
    (body, solid)
}

/// F6: the corner at a cone's own tip, in and out, either way up, through
/// shell and through the axial and the general doors.
#[test]
fn f6_apex_corners() {
    if !selected("f6") {
        return;
    }
    for (r0, h, t) in [(1.0 / 16.0, 1.0 / 8.0, 1.0 / 128.0), (1.0, 1.0, 0.05), (1.0, 0.3, 0.03), (0.2, 1.0, 0.02)] {
        for turn in [PI / 2.0, 2.0 * PI / 3.0, 0.9 * PI] {
            for up in [true, false] {
                let (body, solid) = wedge(r0, h, turn, up);
                let body = Ok(body);
                let v = solid.inset(0.0);
                let what = format!("F6 cone {r0:.4}x{h:.4} turn {:.3} apex {}", turn, if up { "up" } else { "down" });
                row(&format!("{what}, as built"), &body, &|b| Ok(fin(b)), v);
                both(&format!("{what}, shell {t}"), &body, &|b| shelled(b, t), v - solid.inset(t));
                row(&format!("{what}, axial door in {t} [native]"), &body, &|b| axial_in(b, t), solid.inset(t));
                row(&format!("{what}, axial door out {t} [native]"), &body, &|b| axial_in(b, -t), solid.inset(-t));
                row(&format!("{what}, general door in {t} [native]"), &body, &|b| all_in(b, t), solid.inset(t));
                row(&format!("{what}, general door out {t} [native]"), &body, &|b| all_in(b, -t), solid.inset(-t));
            }
        }
    }
    done();
}

/// F7: a rectangular prism under a chamfer cone: flats that take a
/// hyperbola each, two of them over the top's rim and one under it.
#[test]
fn f7_a_chamfered_prism() {
    if !selected("f7") {
        return;
    }
    let made = guard(|| {
        let blank = fin(&revolved(
            &[(0.0, 0.0), (1.6, 0.0), (1.6, 0.5), (1.1, 1.0), (0.0, 1.0)],
            Revolution::Full,
        ));
        let prism = fin(&sweep::test_support::brick::<f64>((-1.0, 1.0), (-1.0, 2.0), (-0.9, 1.2), tol()));
        let got = topo::intersect(&blank, &prism, tol()).map_err(|e| short(&format!("{e:?}")))?;
        Ok(Body::clone(&got.body().ok_or("no body")?.body))
    });
    let flats = [
        (Point3::new(1.0, 0.0, 0.0), x_hat()),
        (Point3::new(-1.0, 0.0, 0.0), -x_hat()),
        (Point3::new(0.0, 0.0, 1.2), z_hat()),
        (Point3::new(0.0, 0.0, -0.9), -z_hat()),
    ];
    let oracle = |moved: usize, d: f64, t: f64| {
        let hps: Vec<Hp> = flats
            .iter()
            .enumerate()
            .map(|(i, &(o, n))| Hp::of(o + n * ((if i == moved { d } else { 0.0 }) - t), n, false))
            .collect();
        let r = move |y: f64| (1.6 - t).min(1.6 - (y - 0.5) - t * 2f64.sqrt());
        volume(&r, (t, 1.0 - t), &hps)
    };
    let v = oracle(9, 0.0, 0.0);
    row("F7 prism, as built", &made, &|b| Ok(fin(b)), v);
    for (i, d) in [(0usize, 0.05), (0, -0.05), (2, 0.03), (2, -0.05), (2, -0.25), (3, -0.05)] {
        let (o, n) = flats[i];
        both(&format!("F7 prism, flat {i} moved {d:+}"), &made, &|b| move_face(b, o, n, d), oracle(i, d, 0.0));
    }
    for t in [0.03, -0.03] {
        both(&format!("F7 prism, general door {t:+}"), &made, &|b| all_in(b, t), oracle(9, 0.0, t));
        both(&format!("F7 prism, axial door {t:+}"), &made, &|b| axial_in(b, t), oracle(9, 0.0, t));
    }
    for t in [0.03, 0.06] {
        both(&format!("F7 prism, shell {t}"), &made, &|b| shelled(b, t), v - oracle(9, 0.0, t));
    }
    done();
}

/// F8: a countersunk hole cut by a flat along its axis: the hyperbola on a
/// wall that faces the axis. At `x = 0.5` the flat cuts the countersink
/// alone; at `x = 0.15` it cuts the bore too, and its face is in two.
#[test]
fn f8_a_countersunk_hole_cut_by_a_flat() {
    if !selected("f8") {
        return;
    }
    for c0 in [0.5, 0.15] {
        let made = guard(|| {
            let block = fin(&sweep::test_support::brick::<f64>((-2.0, 2.0), (0.0, 1.0), (-2.0, 2.0), tol()));
            let tool = fin(&revolved(
                &[(0.0, -0.2), (0.3, -0.2), (0.3, 0.5), (0.9, 1.1), (0.0, 1.1)],
                Revolution::Full,
            ));
            let got = topo::subtract(&block, &tool, tol()).map_err(|e| short(&format!("{e:?}")))?;
            let drilled = Body::clone(&got.body().ok_or("no body")?.body);
            keep(&drilled, Point3::new(c0, 0.0, 0.0), x_hat(), true)
        });
        // The block past `x = c` less the hole past it, each face in by `t`.
        let oracle = |c: f64, t: f64| {
            let block = (4.0 - 2.0 * t) * (1.0 - 2.0 * t) * ((2.0 - t) - (c + t));
            let hole = move |y: f64| (0.3 + t).max(0.3 + (y - 0.5) + t * 2f64.sqrt());
            let cut = Hp::of(Point3::new(c + t, 0.0, 0.0), x_hat(), true);
            block - volume(&hole, (t, 1.0 - t), &[cut])
        };
        let v = oracle(c0, 0.0);
        let what = format!("F8 countersink cut at {c0}");
        row(&format!("{what}, as cut"), &made, &|b| Ok(fin(b)), v);
        let at = Point3::new(c0, 0.0, 0.0);
        if c0 == 0.5 {
            for d in [0.05, -0.05, -0.15, 0.2, -0.25] {
                both(&format!("{what}, cut face moved {d:+}"), &made, &|b| move_face(b, at, x_hat(), d), oracle(c0 + d, 0.0));
            }
        }
        for t in [0.03, -0.03] {
            both(&format!("{what}, general door {t:+}"), &made, &|b| all_in(b, t), oracle(c0, t));
            both(&format!("{what}, axial door {t:+}"), &made, &|b| axial_in(b, t), oracle(c0, t));
        }
        both(&format!("{what}, shell 0.03"), &made, &|b| shelled(b, 0.03), v - oracle(c0, 0.03));
    }
    done();
}

/// F10: a quarter of a frustum, each cap moved in and out through the
/// per-chart door: a generator becomes a hyperbola's arc, on both nappes.
#[test]
fn f10_wedge_caps_moved_in_and_out() {
    if !selected("f10") {
        return;
    }
    for (name, r0, r1) in [("narrowing", 1.0, 0.5), ("widening", 0.5, 1.0), ("whole, apex up", 1.0, 0.0)] {
        for turn in [FRAC_PI_2, 2.0 * PI / 3.0] {
            let pts: Vec<(f64, f64)> = if r1 == 0.0 {
                vec![(0.0, 0.0), (r0, 0.0), (0.0, 1.0)]
            } else {
                vec![(0.0, 0.0), (r0, 0.0), (r1, 1.0), (0.0, 1.0)]
            };
            let body = guard(|| Ok(revolved(&pts, Revolution::Partial(turn))));
            // The caps as the oracle has them, and as they may be mirrored.
            let caps = [
                (Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0)),
                (Vec3::new(-turn.sin(), 0.0, turn.cos()), Vec3::new(-turn.sin(), 0.0, -turn.cos())),
            ];
            let solid = Solid { ya: 0.0, yb: 1.0, r0, k: r1 - r0, hps: vec![] };
            let hp = |n: Vec3<f64>, c: f64| Hp { a: n.x, b: n.z, ny: 0.0, c };
            let v = solid.with(hp(caps[0].0, 0.0)).with(hp(caps[1].0, 0.0)).inset(0.0);
            let what = format!("F10 {name} turn {turn:.3}");
            row(&format!("{what}, as built"), &body, &|b| Ok(fin(b)), v);
            for which in 0..2 {
                for d in [-0.05, 0.05] {
                    // `d` along the cap's outward normal.
                    let mut hps = [0.0, 0.0];
                    hps[which] = d;
                    let want = solid.with(hp(caps[0].0, hps[0])).with(hp(caps[1].0, hps[1])).inset(0.0);
                    let op = |b: &Body<f64>| {
                        // The cap is the one the oracle names or its mirror image.
                        let (n, mirrored) = caps[which];
                        move_face(b, Point3::new(0.0, 0.0, 0.0), n, d)
                            .or_else(|first| move_face(b, Point3::new(0.0, 0.0, 0.0), mirrored, d).map_err(|e| format!("{first} / {e}")))
                    };
                    both(&format!("{what}, cap {which} moved {d:+} along its outward normal"), &body, &op, want);
                }
            }
        }
    }
    done();
}

/// F11: a pencil's wedge, a cylinder under a cone to its tip, united from
/// two bodies of which the cone is turned over: its chart's axis runs
/// against the cylinder's, and the corner at the tip is the cone's own.
#[test]
fn f11_a_tip_whose_cone_runs_against_the_frame() {
    if !selected("f11") {
        return;
    }
    let turn = FRAC_PI_2;
    for bis in [1.0, -1.0] {
        for flip_cone in [true, false] {
            let made = guard(|| {
                let line = unit(Vec3::new((turn / 2.0).cos(), 0.0, bis * (turn / 2.0).sin()));
                let over = |b: &Body<f64>, y: f64| -> Result<Body<f64>, String> {
                    let m = geom_core::RigidMotion::rotation_about_axis(Point3::new(0.0, y, 0.0), line, PI)
                        .map_err(|e| format!("{e:?}"))?;
                    topo::transform_rigid(b, &m).map_err(|e| short(&format!("{e:?}")))
                };
                let mut cyl = revolved(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], Revolution::Partial(turn));
                let mut cone = if flip_cone {
                    // Tip down between 0 and 1, turned over about the height 1.
                    over(&revolved(&[(0.0, 0.0), (1.0, 1.0), (0.0, 1.0)], Revolution::Partial(turn)), 1.0)?
                } else {
                    revolved(&[(0.0, 1.0), (1.0, 1.0), (0.0, 2.0)], Revolution::Partial(turn))
                };
                if !flip_cone {
                    cyl = over(&cyl, 0.5)?;
                }
                let got = topo::union(&fin(&cyl), &fin(&cone), tol()).map_err(|e| short(&format!("{e:?}")))?;
                let mut body = Body::clone(&got.body().ok_or("no body")?.body);
                body.merge_coplanar_faces(tol()).map_err(|e| short(&format!("{e:?}")))?;
                Ok(body)
            });
            let oracle = |t: f64| {
                let hps = [
                    Hp { a: 0.0, b: -1.0, ny: 0.0, c: -t },
                    Hp { a: -turn.sin(), b: turn.cos(), ny: 0.0, c: -t },
                ];
                let r = move |y: f64| (1.0 - t).min(2.0 - y - t * 2f64.sqrt()).max(0.0);
                let kink = 1.0 + t - t * 2f64.sqrt();
                                let top = 2.0 - t * 2f64.sqrt();
                volume(&r, (t, kink), &hps) + volume(&r, (kink, top.max(kink)), &hps)
            };
            let what = format!("F11 pencil, bisector {bis:+}, {} turned over", if flip_cone { "cone" } else { "cylinder" });
            let faces = made.as_ref().map(|b| b.faces().count()).unwrap_or(0);
            row(&format!("{what}, as united ({faces} faces)"), &made, &|b| Ok(fin(b)), oracle(0.0));
            for t in [0.05, 0.1] {
                row(&format!("{what}, axial door in {t} [native]"), &made, &|b| axial_in(b, t), oracle(t));
                row(&format!("{what}, shell {t} [native]"), &made, &|b| shelled(b, t), oracle(0.0) - oracle(t));
            }
        }
    }
    done();
}

/// F9: a slab of a frustum between two flats along the axis that do not
/// meet in the body, thick enough for the wall where the flats are far
/// apart: the moved flats cross inside the cavity from a thickness on. No
/// shell past that thickness may build.
#[test]
fn f9_moved_flats_that_cross() {
    if !selected("f9") {
        return;
    }
    let (body, solid) = frustum(0.5, 1.0);
    for (theta_deg, gap) in [(10.0f64, 0.02), (25.0, 0.05), (4.0, 0.01)] {
        let theta = theta_deg.to_radians();
        let a = 0.3;
        let zl = (1.0f64 - a * a).sqrt() + gap;
        let n2 = Vec3::new(theta.cos(), 0.0, theta.sin());
        let o1 = Point3::new(a, 0.0, 0.0);
        let o2 = Point3::new(a, 0.0, zl);
        let slab = guard(|| keep(&keep(&body, o1, x_hat(), true)?, o2, n2, false));
        let s = solid.with(Hp::of(o1, x_hat(), true)).with(Hp::of(o2, n2, false));
        let v = s.inset(0.0);
        row(&format!("F9 slab {theta_deg}°, as cut"), &slab, &|b| Ok(fin(b)), v);
        // Where the moved flats' line meets the moved cone's top rim.
        let crosses = |t: f64| {
            let z = zl - t * (1.0 + theta.cos()) / theta.sin();
            let r = 1.0 - 0.5 * t - t * 0.5f64.hypot(1.0);
            (a + t).powi(2) + z * z < r * r
        };
        let (mut lo, mut hi) = (0.0, 0.05);
        for _ in 0..80 {
            let mid = 0.5 * (lo + hi);
            if crosses(mid) { hi = mid } else { lo = mid }
        }
        let t_star = hi;
        println!("F9 slab {theta_deg}°: the moved flats first cross at t = {t_star:e}");
        for f in [0.5, 0.9, 0.999, 1.0 - 1e-6, 1.0 + 1e-6, 1.001, 1.1, 1.5, 3.0] {
            let t = t_star * f;
            let out = row(
                &format!("F9 slab {theta_deg}°, shell at {f} of the crossing thickness"),
                &slab,
                &|b| shelled(b, t),
                v - s.inset(t),
            );
            if f > 1.0 && !out.starts_with("REFUSED") {
                println!("F9-FALSE-CLEAR|{theta_deg}|{f}|{out}");
            }
        }
    }
    done();
}

/// The countersink's cut face moved, its spline edges read against the
/// plane and the cone they should lie on.
#[test]
fn dbg_f8_edges() {
    if !selected("dbg8") {
        return;
    }
    let block = fin(&sweep::test_support::brick::<f64>((-2.0, 2.0), (0.0, 1.0), (-2.0, 2.0), tol()));
    let tool = fin(&revolved(
        &[(0.0, -0.2), (0.3, -0.2), (0.3, 0.5), (0.9, 1.1), (0.0, 1.1)],
        Revolution::Full,
    ));
    let got = topo::subtract(&block, &tool, tol()).unwrap();
    let drilled = Body::clone(&got.body().unwrap().body);
    let cut = keep(&drilled, Point3::new(0.5, 0.0, 0.0), x_hat(), true).unwrap();
    let mut out = String::new();
    for d in [0.0, 0.05, -0.05, 0.2] {
        let body = if d == 0.0 {
            fin(&cut)
        } else {
            move_face(&cut, Point3::new(0.5, 0.0, 0.0), x_hat(), d).unwrap()
        };
        let c = 0.5 + d;
        out.push_str(&format!("DBG8|moved {d:+}: {} faces, {} edges, {} vertices\n", body.faces().count(), body.edges().count(), body.vertex_points().count()));
        for (k, p) in body.vertex_points() {
            out.push_str(&format!("DBG8|  vertex {k:?} ({:.6}, {:.6}, {:.6})\n", p.x, p.y, p.z));
        }
        for (key, _) in body.faces() {
            out.push_str(&format!("DBG8|  face {key:?} {:?}\n", body.face_surface(key).map(|s| s.kind())));
        }
        for view in body.edge_views() {
            let Some(curve) = view.certified() else { continue };
            let (t0, t1) = curve.params();
            let at = |i: usize| curve.carrier().eval(t0 + (t1 - t0) * i as f64 / 16.0);
            let (mut off_plane, mut off_cone, mut low): (f64, f64, f64) = (0.0, 0.0, 9.0);
            for i in 0..=16 {
                let q = at(i);
                off_plane = off_plane.max((q.x - c).abs());
                off_cone = off_cone.max(((q.x.hypot(q.z) - (q.y - 0.2)) / 2f64.sqrt()).abs());
                low = low.min(q.y);
            }
            let kind = format!("{:?}", curve.carrier()).chars().take(8).collect::<String>();
            let (a, b) = (at(0), at(16));
            out.push_str(&format!(
                "DBG8|  edge {:?} {kind} ({:.5},{:.5},{:.5})->({:.5},{:.5},{:.5}) off plane {off_plane:.2e} off cone {off_cone:.2e} lowest y {low:.5}\n",
                view.key(), a.x, a.y, a.z, b.x, b.y, b.z
            ));
        }
    }
    eprintln!("{out}");
    done();
}
