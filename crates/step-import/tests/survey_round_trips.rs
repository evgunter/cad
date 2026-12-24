//! **A survey of what our own verbs build and STEP brings back.** Bodies
//! from the public verbs, of random ordinary sizes, are exported and
//! imported again, and each answer is printed as a row: the family, the
//! case, the file's uncertainty, and what became of it. It asserts nothing
//! and is run by hand:
//!
//! ```text
//! SURVEY_N=40 SURVEY_SEED=1 cargo test --release -p step-import --test all \
//!     survey_round_trips -- --ignored --nocapture
//! ```
//!
//! `SURVEY_FAMILY` keeps the families whose name holds it, `SURVEY_ONLY`
//! one case of them, and `SURVEY_DUMP` names a directory that the refused
//! files are written to. `SURVEY_FILES` names a directory of STEP files to
//! read in place of the families, each with its body's volume and that
//! volume's pad beside it in a file ending `.volume`. `SURVEY_RAW` prints
//! each refusal whole.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, Vec2, Vec3, WorkAllowance};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, SketchPlane, ValidatedProfile};
use step_import::{StepImport, StepImportError, import_step};
use sweep::{
    ExtrudeSide, Extrusion, PathLeg, Revolution, RevolveAxis, TubeWindow, extrude, path_sweep,
    revolve,
};
use test_utils::fuzz::Rng;
use topo::{AtRestBody, BooleanResult};

type Solid = AtRestBody<f64>;
type Frame = RigidMotion<f64>;
/// A shape, or the verb that would not build it.
type Built = Result<Solid, String>;
type Loop2 = Vec<(Point2<f64>, f64)>;

fn tol() -> Tol {
    Tol::witness()
}

fn no<E: core::fmt::Debug>(verb: &'static str) -> impl FnOnce(E) -> String {
    move |e| {
        format!(
            "{verb}: {}",
            format!("{e:?}").chars().take(160).collect::<String>()
        )
    }
}

/// The sizes of one case: a part of `size` metres, its numbers whole
/// twentieths of it where it is `round`.
struct Make {
    rng: Rng,
    size: f64,
    round: bool,
}

impl Make {
    fn unit(&mut self, lo: f64, hi: f64) -> f64 {
        let x = self.rng.range(lo, hi);
        if self.round {
            ((x * 20.0).round() / 20.0).clamp(lo, hi)
        } else {
            x
        }
    }
    /// A length between two parts of the size.
    fn len(&mut self, lo: f64, hi: f64) -> f64 {
        self.size * self.unit(lo, hi)
    }
    fn angle(&mut self, lo: f64, hi: f64) -> f64 {
        let a = self.rng.range(lo, hi);
        if self.round {
            let step = PI / 12.0;
            ((a / step).round() * step).clamp(lo, hi)
        } else {
            a
        }
    }
    fn yes(&mut self, odds: f64) -> bool {
        self.rng.unit() < odds
    }
    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.rng.below(of.len())]
    }
    fn direction(&mut self) -> UnitVec3<f64> {
        loop {
            let v = Vec3::new(
                self.rng.range(-1.0, 1.0),
                self.rng.range(-1.0, 1.0),
                self.rng.range(-1.0, 1.0),
            );
            if (0.1..1.0).contains(&v.norm()) {
                return UnitVec3::squared(v);
            }
        }
    }
    fn anywhere(&mut self) -> Frame {
        let axis = self.direction();
        let angle = self.rng.range(0.2, 3.0);
        let s = self.size;
        let at = Vec3::new(
            self.rng.range(-2.0, 2.0) * s,
            self.rng.range(-2.0, 2.0) * s,
            self.rng.range(-2.0, 2.0) * s,
        );
        Frame::rotation(axis, angle)
            .unwrap()
            .translated(at)
            .unwrap()
    }
}

// ---- Outlines, counterclockwise. ----

fn rect(cx: f64, cy: f64, w: f64, h: f64) -> Loop2 {
    [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
        .map(|(x, y)| (Point2::new(cx + x * w, cy + y * h), 0.0))
        .to_vec()
}

fn round_rect(cx: f64, cy: f64, w: f64, h: f64, r: f64) -> Loop2 {
    let b = (PI / 8.0).tan();
    let (x, y) = (0.5 * w, 0.5 * h);
    [
        (-x + r, -y, 0.0),
        (x - r, -y, b),
        (x, -y + r, 0.0),
        (x, y - r, b),
        (x - r, y, 0.0),
        (-x + r, y, b),
        (-x, y - r, 0.0),
        (-x, -y + r, b),
    ]
    .map(|(px, py, b)| (Point2::new(cx + px, cy + py), b))
    .to_vec()
}

fn slot(cx: f64, cy: f64, l: f64, r: f64, a: f64) -> Loop2 {
    let (s, c) = a.sin_cos();
    [(-l, -r, 0.0), (l, -r, 1.0), (l, r, 0.0), (-l, r, 1.0)]
        .map(|(x, y, b)| (Point2::new(cx + x * c - y * s, cy + x * s + y * c), b))
        .to_vec()
}

fn disc(cx: f64, cy: f64, r: f64) -> Loop2 {
    vec![
        (Point2::new(cx + r, cy), 1.0),
        (Point2::new(cx - r, cy), 1.0),
    ]
}

fn regular(cx: f64, cy: f64, r: f64, n: usize, a: f64) -> Loop2 {
    (0..n)
        .map(|i| {
            let t = a + TAU * i as f64 / n as f64;
            (Point2::new(cx + r * t.cos(), cy + r * t.sin()), 0.0)
        })
        .collect()
}

fn ell(w: f64, h: f64, t: f64) -> Loop2 {
    [(0.0, 0.0), (w, 0.0), (w, t), (t, t), (t, h), (0.0, h)]
        .map(|(x, y)| (Point2::new(x - 0.5 * w, y - 0.5 * h), 0.0))
        .to_vec()
}

/// An outline about the origin, within half the size.
fn outline(m: &mut Make) -> Loop2 {
    match m.rng.below(8) {
        0 => rect(0.0, 0.0, m.len(0.4, 1.0), m.len(0.4, 1.0)),
        1 => {
            let (w, h) = (m.len(0.5, 1.0), m.len(0.5, 1.0));
            let r = m.len(0.05, 0.2);
            round_rect(0.0, 0.0, w, h, r)
        }
        2 => slot(0.0, 0.0, m.len(0.15, 0.3), m.len(0.15, 0.25), 0.0),
        3 => disc(0.0, 0.0, m.len(0.2, 0.5)),
        4 => {
            let n = 3 + m.rng.below(6);
            let a = m.angle(0.0, 3.0);
            regular(0.0, 0.0, m.len(0.3, 0.5), n, a)
        }
        5 => ell(m.len(0.6, 1.0), m.len(0.6, 1.0), m.len(0.15, 0.35)),
        6 => {
            // A disc with a flat.
            let r = m.len(0.3, 0.5);
            let a = m.angle(0.4, 1.2);
            let (s, c) = a.sin_cos();
            vec![
                (Point2::new(r * c, r * s), ((TAU - 2.0 * a) / 4.0).tan()),
                (Point2::new(r * c, -r * s), 0.0),
            ]
        }
        _ => {
            let n = 5 + m.rng.below(4);
            let from = m.angle(0.0, 3.0);
            (0..n)
                .map(|i| {
                    let t = from + TAU * i as f64 / n as f64;
                    let r = m.len(0.25, 0.5);
                    (Point2::new(r * t.cos(), r * t.sin()), 0.0)
                })
                .collect()
        }
    }
}

// ---- Solids. ----

fn drawn(frame: Frame, loops: Vec<Loop2>) -> Result<ValidatedProfile<f64>, String> {
    let loops: Vec<ProfileLoop<f64>> = loops.into_iter().map(bulge_loop).collect();
    Profile::new(SketchPlane::from_frame(frame), loops)
        .validate(tol())
        .map_err(no("profile"))
}

fn prism(frame: Frame, loops: Vec<Loop2>, depth: f64) -> Built {
    let distance = Extrusion::Distance {
        depth,
        side: ExtrudeSide::Along,
    };
    extrude(&drawn(frame, loops)?, distance, tol())
        .map(|e| e.body)
        .map_err(no("extrude"))
}

/// The half profile `(radius, height)` turned about `frame`'s own z.
fn turned(frame: Frame, half: Loop2, by: Revolution<f64>) -> Built {
    let upright = frame
        .compose(Frame::rotation(UnitVec3::exact_x(), FRAC_PI_2).unwrap())
        .unwrap();
    let about = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    revolve(&drawn(upright, vec![half])?, about, by, tol())
        .map(|r| r.body)
        .map_err(no("revolve"))
}

fn half(points: &[(f64, f64)]) -> Loop2 {
    points
        .iter()
        .map(|&(x, z)| (Point2::new(x, z), 0.0))
        .collect()
}

/// A block about its own middle.
fn block(frame: Frame, x: f64, y: f64, z: f64) -> Built {
    prism(
        lifted(frame, 0.0, 0.0, -0.5 * z),
        vec![rect(0.0, 0.0, x, y)],
        z,
    )
}

/// A round bar from `lo` to `hi` along `frame`'s z.
fn bar(frame: Frame, r: f64, lo: f64, hi: f64) -> Built {
    prism(
        lifted(frame, 0.0, 0.0, lo),
        vec![disc(0.0, 0.0, r)],
        hi - lo,
    )
}

fn cone(frame: Frame, (r0, z0): (f64, f64), (r1, z1): (f64, f64)) -> Built {
    let mut points = vec![(0.0, z0), (r0, z0)];
    if r1 > 0.0 {
        points.push((r1, z1));
    }
    points.push((0.0, z1));
    turned(frame, half(&points), Revolution::Full)
}

fn ball(frame: Frame, r: f64) -> Built {
    let half = vec![(Point2::new(0.0, -r), 1.0), (Point2::new(0.0, r), 0.0)];
    turned(frame, half, Revolution::Full)
}

fn ring(frame: Frame, major: f64, minor: f64) -> Built {
    sweep::tube_along_arc(frame, major, TubeWindow::Full, minor, tol())
        .map(|r| r.body)
        .map_err(no("tube"))
}

fn at(x: f64, y: f64, z: f64) -> Frame {
    Frame::world_at(Point3::new(x, y, z)).unwrap()
}

/// `frame` moved by a step in its own coordinates.
fn lifted(frame: Frame, x: f64, y: f64, z: f64) -> Frame {
    frame.compose(at(x, y, z)).unwrap()
}

/// `frame` turned about its own axis `about` by `angle`.
fn leaned(frame: Frame, about: UnitVec3<f64>, angle: f64) -> Frame {
    if angle == 0.0 {
        return frame;
    }
    frame
        .compose(Frame::rotation(about, angle).unwrap())
        .unwrap()
}

type Op = fn(&Solid, &Solid, Tol) -> Result<BooleanResult<f64>, topo::BooleanError>;

fn joined(name: &'static str, op: Op, a: &Solid, b: &Solid) -> Built {
    match op(a, b, tol()) {
        Ok(BooleanResult::Body(body)) => Ok(body.body),
        Ok(BooleanResult::Empty) => Err(format!("{name}: empty")),
        Err(e) => Err(no(name)(e)),
    }
}
fn cut(a: &Solid, b: &Solid) -> Built {
    joined("cut", topo::subtract, a, b)
}
fn union(a: &Solid, b: &Solid) -> Built {
    joined("union", topo::union, a, b)
}
fn common(a: &Solid, b: &Solid) -> Built {
    joined("common", topo::intersect, a, b)
}

// ---- Families. ----

fn extrudes(m: &mut Make) -> Built {
    let mut loops = vec![outline(m)];
    if m.yes(0.4) {
        let r = m.len(0.03, 0.09);
        loops.push(match m.rng.below(3) {
            0 => disc(0.0, 0.0, r),
            1 => rect(0.0, 0.0, 2.0 * r, r),
            _ => slot(0.0, 0.0, 0.5 * r, 0.5 * r, 0.3),
        });
    }
    let depth = m.len(0.05, 1.2);
    prism(Frame::world(), loops, depth)
}

/// A turned part's half profile: steps, tapers and arcs up the axis.
fn turned_half(m: &mut Make, bored: bool) -> Loop2 {
    let mut out: Loop2 = Vec::new();
    let inner = if bored { m.len(0.05, 0.1) } else { 0.0 };
    out.push((Point2::new(inner, 0.0), 0.0));
    let (mut r, mut z) = (m.len(0.2, 0.5), 0.0);
    out.push((Point2::new(r, z), 0.0));
    for _ in 0..1 + m.rng.below(4) {
        let next = m.len(0.15, 0.5);
        let up = m.len(0.1, 0.4);
        match m.rng.below(4) {
            0 => {
                z += up;
                out.push((Point2::new(r, z), 0.0));
                if (next - r).abs() > 0.02 * m.size {
                    out.push((Point2::new(next, z), 0.0));
                    r = next;
                }
            }
            1 => {
                z += up;
                r = next;
                out.push((Point2::new(r, z), 0.0));
            }
            _ => {
                let bulge = m.pick(&[0.2, 0.35, -0.2, -0.3]);
                out.last_mut().unwrap().1 = bulge;
                z += up;
                r = next;
                out.push((Point2::new(r, z), 0.0));
            }
        }
    }
    out.push((Point2::new(inner, z), 0.0));
    out
}

fn revolves(m: &mut Make) -> Built {
    let bored = m.yes(0.5);
    let half = turned_half(m, bored);
    turned(Frame::world(), half, Revolution::Full)
}

fn part_revolves(m: &mut Make) -> Built {
    let bored = m.yes(0.5);
    let half = turned_half(m, bored);
    let by = m.angle(0.3, 5.9);
    turned(Frame::world(), half, Revolution::Partial(by))
}

fn round_outlines_revolved(m: &mut Make) -> Built {
    let away = m.len(0.55, 1.2);
    let half: Loop2 = outline(m)
        .into_iter()
        .map(|(p, b)| (Point2::new(p.x + away, p.y), b))
        .collect();
    let by = if m.yes(0.5) {
        Revolution::Full
    } else {
        Revolution::Partial(m.angle(0.3, 5.9))
    };
    turned(Frame::world(), half, by)
}

fn path(m: &mut Make, reach: f64) -> Vec<PathLeg<f64>> {
    let mut legs = Vec::new();
    for i in 0..1 + m.rng.below(4) {
        if m.yes(0.45) && !matches!(legs.last(), Some(PathLeg::Line { .. })) {
            legs.push(PathLeg::Line {
                length: m.len(0.2, 1.0),
            });
        } else {
            let c = reach * m.rng.range(1.3, 4.0) * if m.yes(0.6) || i == 0 { 1.0 } else { -1.0 };
            legs.push(PathLeg::Turn {
                axis: RevolveAxis {
                    origin: Point2::new(c, 0.0),
                    dir: Vec2::new(0.0, c.signum()),
                },
                angle: m.angle(0.2, 1.7),
            });
        }
    }
    legs
}

fn swept(m: &mut Make, loops: Vec<Loop2>, reach: f64) -> Built {
    let legs = path(m, reach);
    path_sweep(&drawn(Frame::world(), loops)?, &legs, tol())
        .map(|p| p.body)
        .map_err(no("path_sweep"))
}

fn pipes(m: &mut Make) -> Built {
    let r = m.len(0.05, 0.2);
    let mut loops = vec![disc(0.0, 0.0, r)];
    if m.yes(0.5) {
        loops.push(disc(0.0, 0.0, r * 0.8));
    }
    swept(m, loops, r)
}

fn section_sweeps(m: &mut Make) -> Built {
    let loops = vec![outline(m)];
    let reach = 0.55 * m.size;
    swept(m, loops, reach)
}

/// A section carried along a cubic, which its bend sets out from straight up.
fn spline_sweeps(m: &mut Make) -> Built {
    let section = if m.yes(0.4) {
        let r = m.len(0.05, 0.2);
        disc(0.0, 0.0, r)
    } else {
        let (w, h) = (m.len(0.1, 0.3), m.len(0.1, 0.3));
        rect(0.0, 0.0, w, h)
    };
    let (rise, reach) = (m.len(0.5, 1.5), m.len(0.0, 1.0));
    let aside = if m.yes(0.5) { m.len(0.0, 0.7) } else { 0.0 };
    let poles = vec![
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.0, 0.0, 0.5 * rise),
        Point3::new(0.5 * reach, aside, rise),
        Point3::new(reach, aside, 1.5 * rise),
    ];
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let knots = geom_core::spline::KnotVector::clamped(knots, 3).map_err(no("knots"))?;
    let path = geom::NurbsCurve3::new(knots, poles, vec![1.0; 4]).map_err(no("path"))?;
    let stations = 3 + m.rng.below(6);
    let degree = 1 + m.rng.below(3).min(stations - 2);
    let place = SketchPlane::from_frame(Frame::world());
    sweep::sweep_body(
        &[bulge_loop(section)],
        place,
        &path,
        stations,
        degree,
        tol(),
    )
    .map(|l| l.body)
    .map_err(no("sweep_body"))
}

fn tubes(m: &mut Make) -> Built {
    let (big, small) = (m.len(0.4, 1.0), m.len(0.05, 0.3));
    let window = if m.yes(0.4) {
        TubeWindow::Full
    } else {
        let t0 = m.angle(-1.0, 1.0);
        let t1 = t0 + m.angle(0.4, 5.0);
        TubeWindow::Arc { t0, t1 }
    };
    if m.yes(0.5) {
        sweep::tube_along_arc(Frame::world(), big, window, small, tol())
    } else {
        sweep::tube_along_arc_hollow(Frame::world(), big, window, small, 0.25 * small, tol())
    }
    .map(|r| r.body)
    .map_err(no("tube"))
}

fn lofts(m: &mut Make) -> Built {
    let kind = m.rng.below(5);
    let n = 2 + m.rng.below(3);
    let mut z = 0.0;
    let sides = 3 + m.rng.below(4);
    let mut sections = Vec::new();
    for _ in 0..n {
        let r = m.len(0.2, 0.5);
        let turn = if m.yes(0.5) { m.angle(0.0, 0.5) } else { 0.0 };
        let (w, h) = (m.len(0.4, 1.0), m.len(0.4, 1.0));
        let (x, y) = if m.yes(0.4) {
            (m.len(0.0, 0.2), m.len(0.0, 0.2))
        } else {
            (0.0, 0.0)
        };
        let lp = match kind {
            0 => rect(x, y, w, h),
            1 => regular(x, y, r, sides, turn),
            2 => disc(x, y, r),
            3 => round_rect(x, y, w, h, 0.15 * m.size),
            _ => slot(x, y, 0.5 * r, r, turn),
        };
        let frame = if m.yes(0.3) {
            leaned(at(0.0, 0.0, z), UnitVec3::exact_x(), m.angle(0.0, 0.3))
        } else {
            at(0.0, 0.0, z)
        };
        sections.push(drawn(frame, vec![lp])?);
        z += m.len(0.4, 1.0);
    }
    let degree = 1 + m.rng.below(n - 1);
    sweep::loft_profiles(&sections, degree, tol())
        .map(|l| l.body)
        .map_err(no("loft"))
}

/// A block, a round bar, or a turned part, to work on.
fn stock(m: &mut Make) -> Built {
    match m.rng.below(4) {
        0 | 1 => {
            let (x, y, z) = (m.len(0.5, 1.0), m.len(0.5, 1.0), m.len(0.15, 0.6));
            block(Frame::world(), x, y, z)
        }
        2 => {
            let (r, z) = (m.len(0.25, 0.5), m.len(0.15, 0.5));
            bar(Frame::world(), r, -z, z)
        }
        _ => {
            let lp = outline(m);
            let z = m.len(0.1, 0.5);
            prism(at(0.0, 0.0, -0.5 * z), vec![lp], z)
        }
    }
}

fn shells(m: &mut Make) -> Built {
    let solid = match m.rng.below(5) {
        0 | 1 => stock(m)?,
        2 => revolves(m)?,
        3 => pipes(m)?,
        _ => extrudes(m)?,
    };
    let wall = m.len(0.01, 0.05);
    let open: Vec<_> = if m.yes(0.6) {
        let faces: Vec<_> = solid
            .faces()
            .filter(|(_, f)| solid.get_surface(f.surface).unwrap().kind().name() == "plane")
            .map(|(k, _)| k)
            .collect();
        if faces.is_empty() {
            Vec::new()
        } else {
            vec![faces[m.rng.below(faces.len())]]
        }
    } else {
        Vec::new()
    };
    topo::shell_open(&solid, wall, &open, tol(), WorkAllowance::ONE)
        .map(|s| s.body)
        .map_err(no("shell"))
}

/// Some of `solid`'s edges, or all, rounded or bevelled.
fn blended(m: &mut Make, solid: &Solid) -> Built {
    let all: Vec<_> = solid.edges().map(|(k, _)| k).collect();
    let edges: Vec<_> = match m.rng.below(4) {
        0 => all,
        1 => vec![all[m.rng.below(all.len())]],
        _ => {
            let odds = m.rng.range(0.1, 0.7);
            all.into_iter().filter(|_| m.yes(odds)).collect()
        }
    };
    let size = m.len(0.01, 0.07);
    if m.yes(0.6) {
        sweep::fillet::fillet_edges(solid, &edges, size, tol())
            .map(|b| b.body)
            .map_err(no("fillet"))
    } else {
        sweep::chamfer::chamfer_edges(solid, &edges, size, tol())
            .map(|b| b.body)
            .map_err(no("chamfer"))
    }
}

fn blends(m: &mut Make) -> Built {
    let solid = stock(m)?;
    blended(m, &solid)
}

/// The two rims of a disc's cap, and a chain of rounded sides.
fn blended_caps(m: &mut Make) -> Built {
    let solid = match m.rng.below(3) {
        0 => {
            let r = m.len(0.25, 0.5);
            bar(Frame::world(), r, 0.0, m.len(0.2, 0.8))?
        }
        1 => {
            let (w, h) = (m.len(0.5, 1.0), m.len(0.5, 1.0));
            let lp = round_rect(0.0, 0.0, w, h, 0.15 * m.size);
            prism(Frame::world(), vec![lp], m.len(0.2, 0.8))?
        }
        _ => {
            let bored = m.yes(0.5);
            let lp = turned_half(m, bored);
            turned(Frame::world(), lp, Revolution::Full)?
        }
    };
    // One cap's whole boundary.
    let caps: Vec<_> = solid
        .faces()
        .filter(|(_, f)| solid.get_surface(f.surface).unwrap().kind().name() == "plane")
        .map(|(k, _)| k)
        .collect();
    let cap = caps[m.rng.below(caps.len())];
    let edges: Vec<_> = solid
        .edges()
        .filter(|(_, e)| {
            [e.he_plus, e.he_minus]
                .into_iter()
                .any(|h| solid.face_of_half_edge(h) == Some(cap))
        })
        .map(|(k, _)| k)
        .collect();
    let size = m.len(0.01, 0.07);
    if m.yes(0.6) {
        sweep::fillet::fillet_edges(&solid, &edges, size, tol())
            .map(|b| b.body)
            .map_err(no("fillet"))
    } else {
        sweep::chamfer::chamfer_edges(&solid, &edges, size, tol())
            .map(|b| b.body)
            .map_err(no("chamfer"))
    }
}

/// A tool's frame over `stock`, square to it or leaning.
fn over(m: &mut Make, lean: f64) -> Frame {
    let (x, y) = (m.len(-0.25, 0.25), m.len(-0.25, 0.25));
    let frame = at(x, y, 0.0);
    if m.yes(lean) {
        let about = m.pick(&[UnitVec3::exact_x(), UnitVec3::exact_y()]);
        leaned(frame, about, m.angle(-0.7, 0.7))
    } else {
        frame
    }
}

/// A drill: through or blind, plain, coned, countersunk or counterbored.
fn drill(m: &mut Make, lean: f64) -> Built {
    let frame = over(m, lean);
    let (r, s) = (m.len(0.04, 0.12), m.size);
    let floor = if m.yes(0.4) {
        m.len(-0.1, 0.05)
    } else {
        -2.0 * s
    };
    match m.rng.below(4) {
        0 | 1 => bar(frame, r, floor, 2.0 * s),
        2 => {
            // A drill's point.
            let tip = (0.0, floor - 0.5 * r);
            turned(
                frame,
                half(&[tip, (r, floor), (r, 2.0 * s), (0.0, 2.0 * s)]),
                Revolution::Full,
            )
        }
        _ => {
            let (z, wide) = (m.len(0.05, 0.1), 1.8 * r);
            let mut points = vec![(0.0, floor), (r, floor)];
            if m.yes(0.5) {
                points.extend([(r, z), (wide, z)]);
            } else {
                points.extend([(r, z - 0.8 * r), (wide, z)]);
            }
            points.extend([(wide, 2.0 * s), (0.0, 2.0 * s)]);
            turned(frame, half(&points), Revolution::Full)
        }
    }
}

fn holes(m: &mut Make) -> Built {
    let solid = stock(m)?;
    let tool = drill(m, 0.4)?;
    cut(&solid, &tool)
}

fn more_holes(m: &mut Make) -> Built {
    let mut solid = stock(m)?;
    for _ in 0..2 + m.rng.below(2) {
        let tool = drill(m, 0.3)?;
        solid = cut(&solid, &tool)?;
    }
    Ok(solid)
}

fn small_outline(m: &mut Make) -> Loop2 {
    let part = m.rng.range(0.3, 0.6);
    outline(m)
        .into_iter()
        .map(|(p, b)| (Point2::new(p.x * part, p.y * part), b))
        .collect()
}

fn pockets(m: &mut Make) -> Built {
    let solid = stock(m)?;
    let frame = over(m, 0.25);
    let lp = small_outline(m);
    let floor = m.len(-0.1, 0.1);
    let reach = 2.0 * m.size;
    let tool = prism(lifted(frame, 0.0, 0.0, floor), vec![lp], reach)?;
    cut(&solid, &tool)
}

fn bosses(m: &mut Make) -> Built {
    let solid = stock(m)?;
    let frame = over(m, 0.3);
    let (top, r) = (m.len(0.35, 0.8), m.len(0.05, 0.2));
    let tool = match m.rng.below(4) {
        0 => bar(frame, r, 0.0, top)?,
        1 => cone(frame, (r, 0.0), (0.6 * r, top))?,
        2 => ball(lifted(frame, 0.0, 0.0, m.len(0.1, 0.3)), m.len(0.15, 0.3))?,
        _ => {
            let lp = small_outline(m);
            prism(frame, vec![lp], top)?
        }
    };
    union(&solid, &tool)
}

fn grooves(m: &mut Make) -> Built {
    let r = m.len(0.25, 0.5);
    let l = m.len(0.4, 1.0);
    let shaft = bar(Frame::world(), r, -l, l)?;
    let z = m.len(-0.2, 0.2);
    let (w, d) = (m.len(0.03, 0.1), m.len(0.03, 0.1));
    let tool = match m.rng.below(4) {
        0 => ring(at(0.0, 0.0, z), r, d)?,
        1 => turned(at(0.0, 0.0, z), rect(r, 0.0, 2.0 * d, w), Revolution::Full)?,
        2 => turned(
            at(0.0, 0.0, z),
            half(&[(r - d, 0.0), (r + d, -w - d), (r + d, w + d)]),
            Revolution::Full,
        )?,
        // A keyway.
        _ => {
            let frame = leaned(at(0.0, 0.0, z), UnitVec3::exact_y(), FRAC_PI_2);
            let lp = slot(0.0, 0.0, 0.15 * m.size, d, FRAC_PI_2);
            prism(lifted(frame, 0.0, 0.0, 0.7 * r), vec![lp], r)?
        }
    };
    cut(&shaft, &tool)
}

/// Round bars that cross: a cross bore, a tee, or what two share.
fn crossing_bars(m: &mut Make) -> Built {
    let r = m.len(0.2, 0.4);
    let l = m.len(0.6, 1.0);
    let first = bar(Frame::world(), r, -l, l)?;
    let same = m.yes(0.2);
    let q = if same { r } else { r * m.rng.range(0.2, 0.9) };
    let lean = if m.yes(0.5) {
        FRAC_PI_2
    } else {
        m.angle(0.6, 1.5)
    };
    let aside = if m.yes(0.6) { 0.0 } else { m.len(0.02, 0.15) };
    let frame = leaned(at(0.0, aside, 0.0), UnitVec3::exact_y(), lean);
    match m.rng.below(3) {
        0 => cut(&first, &bar(frame, q, -2.0 * l, 2.0 * l)?),
        1 => union(&first, &bar(frame, q, 0.0, 1.2 * l)?),
        _ => common(&first, &bar(frame, q, -2.0 * l, 2.0 * l)?),
    }
}

fn crossing_bores(m: &mut Make) -> Built {
    let (x, y, z) = (m.len(0.6, 1.0), m.len(0.6, 1.0), m.len(0.5, 0.8));
    let solid = block(Frame::world(), x, y, z)?;
    let r = m.len(0.06, 0.15);
    let one = cut(&solid, &bar(Frame::world(), r, -2.0 * z, 2.0 * z)?)?;
    let q = if m.yes(0.2) {
        r
    } else {
        r * m.rng.range(0.3, 0.9)
    };
    let aside = if m.yes(0.6) { 0.0 } else { 0.3 * q };
    let lean = if m.yes(0.6) {
        FRAC_PI_2
    } else {
        m.angle(0.8, 1.5)
    };
    let frame = leaned(at(0.0, aside, 0.0), UnitVec3::exact_y(), lean);
    let from = if m.yes(0.5) { -2.0 * x } else { 0.0 };
    cut(&one, &bar(frame, q, from, 2.0 * x)?)
}

fn balls(m: &mut Make) -> Built {
    let solid = stock(m)?;
    let frame = over(m, 0.0);
    let tool = ball(lifted(frame, 0.0, 0.0, m.len(0.0, 0.3)), m.len(0.1, 0.35))?;
    match m.rng.below(3) {
        0 => cut(&solid, &tool),
        1 => union(&solid, &tool),
        _ => common(&solid, &tool),
    }
}

fn patterns(m: &mut Make) -> Built {
    let flat = m.yes(0.5);
    let z = m.len(0.1, 0.3);
    let mut solid = if flat {
        block(Frame::world(), 1.2 * m.size, 0.8 * m.size, z)?
    } else {
        bar(Frame::world(), 0.6 * m.size, -0.5 * z, 0.5 * z)?
    };
    let n = 2 + m.rng.below(4);
    let r = m.len(0.03, 0.08);
    let add = m.yes(0.4);
    let sides = m.pick(&[0, 0, 4, 6]);
    for i in 0..n {
        let frame = if flat {
            at((i as f64 - 0.5 * (n - 1) as f64) * 0.2 * m.size, 0.0, 0.0)
        } else {
            let a = TAU * i as f64 / n as f64;
            at(0.4 * m.size * a.cos(), 0.4 * m.size * a.sin(), 0.0)
        };
        let lp = if sides == 0 {
            disc(0.0, 0.0, r)
        } else {
            regular(0.0, 0.0, r, sides, 0.3)
        };
        solid = if add {
            union(&solid, &prism(frame, vec![lp], z)?)?
        } else {
            cut(
                &solid,
                &prism(lifted(frame, 0.0, 0.0, -z), vec![lp], 2.0 * z)?,
            )?
        };
    }
    Ok(solid)
}

fn blends_then_holes(m: &mut Make) -> Built {
    let solid = blends(m)?;
    let tool = drill(m, 0.2)?;
    cut(&solid, &tool)
}

fn holes_then_blends(m: &mut Make) -> Built {
    let solid = if m.yes(0.5) { holes(m)? } else { bosses(m)? };
    blended(m, &solid)
}

/// Any body of the plainer families.
fn any(m: &mut Make) -> Built {
    match m.rng.below(8) {
        0 | 1 => stock(m),
        2 => extrudes(m),
        3 => revolves(m),
        4 => part_revolves(m),
        5 => pipes(m),
        6 => tubes(m),
        _ => blends(m),
    }
}

fn paired(m: &mut Make, first: Solid) -> Built {
    let mut m2 = Make {
        rng: Rng::from_seed(m.rng.next_u64()),
        size: 0.7 * m.size,
        round: m.round,
    };
    let second = any(&mut m2)?;
    let s = m.size;
    let mut motion = at(
        m.rng.range(-0.3, 0.3) * s,
        m.rng.range(-0.3, 0.3) * s,
        m.rng.range(-0.3, 0.3) * s,
    );
    if m.yes(0.6) {
        let about = m.direction();
        motion = leaned(motion, about, m.rng.range(0.2, 2.5));
    }
    let second = moved(second, motion)?;
    match m.rng.below(3) {
        0 => cut(&first, &second),
        1 => union(&first, &second),
        _ => common(&first, &second),
    }
}

fn pairs(m: &mut Make) -> Built {
    let first = any(m)?;
    paired(m, first)
}

fn pairs_with_a_sweep(m: &mut Make) -> Built {
    let first = match m.rng.below(3) {
        0 => lofts(m)?,
        1 => section_sweeps(m)?,
        _ => round_outlines_revolved(m)?,
    };
    let tool = drill(m, 0.5)?;
    if m.yes(0.7) {
        cut(&first, &tool)
    } else {
        paired(m, first)
    }
}

/// A shelled part with a hole or a boss, or a cut then a shell.
fn shells_worked(m: &mut Make) -> Built {
    let solid = shells(m)?;
    let tool = drill(m, 0.3)?;
    cut(&solid, &tool)
}

fn moved(body: Solid, motion: Frame) -> Built {
    body.moved_by(&topo::Isometry::Proper(motion), tol())
        .map_err(no("move"))
}

type Family = (&'static str, fn(&mut Make) -> Built);
const FAMILIES: &[Family] = &[
    ("extrude", extrudes),
    ("revolve", revolves),
    ("revolve-part", part_revolves),
    ("revolve-outline", round_outlines_revolved),
    ("pipe", pipes),
    ("sweep-section", section_sweeps),
    ("tube", tubes),
    ("loft", lofts),
    ("shell", shells),
    ("blend", blends),
    ("blend-cap", blended_caps),
    ("hole", holes),
    ("holes", more_holes),
    ("pocket", pockets),
    ("boss", bosses),
    ("groove", grooves),
    ("bars-cross", crossing_bars),
    ("bores-cross", crossing_bores),
    ("ball", balls),
    ("pattern", patterns),
    ("blend-hole", blends_then_holes),
    ("hole-blend", holes_then_blends),
    ("pair", pairs),
    ("pair-sweep", pairs_with_a_sweep),
    ("shell-hole", shells_worked),
    ("spline-sweep", spline_sweeps),
];

// ---- The trip. ----

fn kinds(body: &Solid) -> BTreeMap<&'static str, usize> {
    let mut census = BTreeMap::new();
    for (_, face) in body.faces() {
        *census
            .entry(body.get_surface(face.surface).unwrap().kind().name())
            .or_default() += 1;
    }
    census
}

/// The area and the half-width of its bracket.
fn area(body: &Solid) -> Result<(f64, f64), String> {
    body.measure(topo::test_support::pinned_resolution::<f64>(tol()))
        .map(|m| (m.enclosure.surface_area, m.enclosure.area_pad))
        .map_err(|e| format!("{e:?}").chars().take(200).collect())
}

/// Whether two brackets of one quantity miss each other.
fn part(was: &Result<(f64, f64), String>, is: &Result<(f64, f64), String>) -> bool {
    matches!((was, is), (Ok((v, p)), Ok((w, q))) if (v - w).abs() > p + q + 1e-9 * v.abs())
}

fn volume(body: &Solid) -> Result<(f64, f64), String> {
    body.measure(topo::test_support::pinned_resolution::<f64>(tol()))
        .map(|m| (m.enclosure.volume, m.enclosure.volume_pad))
        .map_err(|e| format!("{e:?}").chars().take(200).collect())
}

/// What a refusal says, its numbers left out.
fn said(e: &StepImportError) -> String {
    let variant: String = format!("{e:?}")
        .chars()
        .take_while(|c| c.is_alphanumeric())
        .collect();
    if asked::<String>("SURVEY_RAW").is_some() {
        return format!("{variant}\t{}", e.render().replace(['\n', '\t'], " "));
    }
    let mut told = String::new();
    for c in e.render().chars() {
        if c.is_ascii_digit() {
            if !told.ends_with('N') {
                told.push('N');
            }
        } else if !(matches!(c, '.' | '-') && told.ends_with('N')) {
            told.push(if c.is_whitespace() { ' ' } else { c });
        }
    }
    format!("{variant}\t{}", told.chars().take(420).collect::<String>())
}

/// What became of each file of `dir`, at its own uncertainty and at the
/// coarser ones.
fn files(dir: &str) {
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "step"))
        .collect();
    paths.sort();
    for path in paths {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&path).unwrap();
        let want: Vec<f64> = std::fs::read_to_string(path.with_extension("volume"))
            .unwrap()
            .split_whitespace()
            .map(|n| n.parse().unwrap())
            .collect();
        for (label, eps_in) in [("eps", None), ("1e-6", Some(1e-6)), ("1e-5", Some(1e-5))] {
            let from = Instant::now();
            let options = step_import::ImportOptions { eps_in };
            let answer = match catch_unwind(|| import_step(&text, &options, tol())) {
                Err(_) => "PANIC\t".to_owned(),
                Ok(Err(e)) => format!("REFUSED\t{}", said(&e)),
                Ok(Ok(StepImport::Solid { body, .. })) => match volume(&body) {
                    Ok((v, pad)) if (v - want[0]).abs() > pad + want[1] + 1e-9 * want[0].abs() => {
                        format!("WRONG\tvolume {want:?} back {v} {pad}")
                    }
                    Ok(_) => "BACK\t".to_owned(),
                    Err(e) => format!("UNMEASURED\t{e}"),
                },
                Ok(Ok(_)) => "NOT-SOLID\t".to_owned(),
            };
            let ms = from.elapsed().as_millis();
            println!("ROW\t{name}\t0\t{label}\t{answer}\t{ms}");
        }
    }
}

/// What became of `body` in a file of the stated uncertainty (m).
fn trip(body: &Solid, uncertainty: Option<f64>, dump: Option<&str>) -> String {
    let options = step_export::StepOptions {
        uncertainty_m: uncertainty,
        ..Default::default()
    };
    let text = match step_export::step_string(body, &options, tol()) {
        Ok(text) => text,
        Err(e) => return format!("UNEXPORTED\t{}", no("export")(e)),
    };
    let read = catch_unwind(|| import_step(&text, &crate::common::own_import_options(), tol()));
    let answer = match read {
        Err(_) => "PANIC\t".to_owned(),
        Ok(Err(e)) => format!("REFUSED\t{}", said(&e)),
        Ok(Ok(StepImport::Solid { body: back, .. })) => {
            let (was, is) = (volume(body), volume(&back));
            let census = crate::common::arena_census;
            if part(&was, &is) {
                format!("WRONG\tvolume {was:?} back {is:?}")
            } else if part(&area(body), &area(&back)) {
                format!("WRONG\tarea {:?} back {:?}", area(body), area(&back))
            } else if census(body) != census(&back) || kinds(body) != kinds(&back) {
                format!(
                    "DIFFERS\t{:?} {:?} back {:?} {:?}",
                    census(body),
                    kinds(body),
                    census(&back),
                    kinds(&back)
                )
            } else if was.is_err() || is.is_err() {
                format!("UNMEASURED\t{was:?} back {is:?}")
            } else {
                "BACK\t".to_owned()
            }
        }
        Ok(Ok(_)) => "NOT-SOLID\t".to_owned(),
    };
    if let Some(path) = dump
        && !answer.starts_with("BACK")
    {
        std::fs::write(path, &text).unwrap();
    }
    answer
}

fn asked<T: core::str::FromStr>(name: &str) -> Option<T> {
    std::env::var(name).ok()?.parse().ok()
}

#[test]
#[ignore = "a survey that asserts nothing; its run command is in the module's docs"]
fn survey_round_trips() {
    let n: usize = asked("SURVEY_N").unwrap_or(10);
    let seed: u64 = asked("SURVEY_SEED").unwrap_or(1);
    let only: Option<usize> = asked("SURVEY_ONLY");
    let family: String = asked("SURVEY_FAMILY").unwrap_or_default();
    let dump: Option<String> = asked("SURVEY_DUMP");
    std::panic::set_hook(Box::new(|_| {}));
    if let Some(dir) = asked::<String>("SURVEY_FILES") {
        return files(&dir);
    }
    let cases: Vec<(usize, usize)> = FAMILIES
        .iter()
        .enumerate()
        .filter(|(_, (name, _))| name.contains(&family))
        .flat_map(|(f, _)| (0..n).map(move |i| (f, i)))
        .filter(|(_, i)| only.is_none_or(|only| only == *i))
        .collect();
    let next = AtomicUsize::new(0);
    let out = Mutex::new(());
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some(&(f, i)) = cases.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let (name, make) = FAMILIES[f];
                    let mut rng = Rng::from_seed(
                        seed.wrapping_mul(1_000_003) ^ ((f as u64) << 40) ^ (i as u64 + 1),
                    );
                    for _ in 0..3 {
                        rng.next_u64();
                    }
                    let mut m = Make {
                        size: [0.05, 0.12, 0.3, 1.0][rng.below(4)],
                        round: rng.unit() < 0.4,
                        rng,
                    };
                    println!("START\t{name}\t{i}");
                    let from = Instant::now();
                    let built = catch_unwind(AssertUnwindSafe(|| {
                        let body = make(&mut m)?;
                        if m.yes(0.5) {
                            let motion = m.anywhere();
                            moved(body, motion)
                        } else {
                            Ok(body)
                        }
                    }))
                    .unwrap_or_else(|_| Err("PANIC".to_owned()));
                    let ms = from.elapsed().as_millis();
                    let body = match built {
                        Ok(body) => body,
                        Err(why) => {
                            let _held = out.lock().unwrap();
                            println!("ROW\t{name}\t{i}\t-\tUNBUILT\t{why}\t{ms}");
                            continue;
                        }
                    };
                    for (label, uncertainty) in
                        [("eps", None), ("1e-6", Some(1e-6)), ("1e-5", Some(1e-5))]
                    {
                        let from = Instant::now();
                        let path = dump
                            .as_ref()
                            .map(|d| format!("{d}/{name}-{i}-{label}.step"));
                        let answer = trip(&body, uncertainty, path.as_deref());
                        let ms = from.elapsed().as_millis();
                        let _held = out.lock().unwrap();
                        println!("ROW\t{name}\t{i}\t{label}\t{answer}\t{ms}");
                    }
                }
            });
        }
    });
}
