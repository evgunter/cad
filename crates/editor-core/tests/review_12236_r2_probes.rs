//! Review probes of PR 12236 (reviewer R2): parts side by side through the
//! document's door, each read against an oracle written here.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::too_many_lines,
    clippy::print_stdout,
    clippy::type_complexity,
    dead_code
)]

use crate::fixture::{self, insert, len, len2, scl};
use editor_core::{
    EvalOptions, LoopProgram, Node, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep,
    ProgramTarget,
};
use geom_core::{RigidMotion, Tol};

/// tan(pi/8): the bulge of a quarter turn.
const Q: f64 = 0.414_213_562_373_095_03;

#[derive(Clone, Debug)]
pub enum Outline {
    /// `(x, y, bulge to the next)`, counter-clockwise.
    Poly(Vec<(f64, f64, f64)>),
    Disc([f64; 2], f64),
    /// A rectangle whose upright corners are filleted by the radii (0: sharp).
    Rounded([f64; 2], [f64; 2], [f64; 4]),
}

#[derive(Clone, Debug)]
pub struct Part {
    pub outline: Outline,
    pub holes: Vec<([f64; 2], f64)>,
    pub high: f64,
    pub axis: [f64; 3],
    pub angle: f64,
    pub at: [f64; 3],
}

impl Part {
    pub fn new(outline: Outline, high: f64) -> Self {
        Self {
            outline,
            holes: Vec::new(),
            high,
            axis: [0.0, 0.0, 1.0],
            angle: 0.0,
            at: [0.0; 3],
        }
    }
    pub fn at(mut self, at: [f64; 3]) -> Self {
        self.at = at;
        self
    }
    pub fn hole(mut self, c: [f64; 2], r: f64) -> Self {
        self.holes.push((c, r));
        self
    }
    pub fn turn(mut self, axis: [f64; 3], angle: f64) -> Self {
        self.axis = axis;
        self.angle = angle;
        self
    }
}

/// A rectangle with each corner rounded by `r[k]` (0 for sharp), corners in
/// the order (lo,lo), (hi,lo), (hi,hi), (lo,hi).
pub fn rounded(lo: [f64; 2], hi: [f64; 2], r: [f64; 4]) -> Outline {
    Outline::Rounded(lo, hi, r)
}

fn rounded_poly(lo: [f64; 2], hi: [f64; 2], r: [f64; 4]) -> Outline {
    let c = [[lo[0], lo[1]], [hi[0], lo[1]], [hi[0], hi[1]], [lo[0], hi[1]]];
    // The direction of travel into corner k and out of it.
    let dirs = [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]];
    let mut pts = Vec::new();
    for k in 0..4 {
        let (din, dout) = (dirs[(k + 3) % 4], dirs[k]);
        if r[k] == 0.0 {
            pts.push((c[k][0], c[k][1], 0.0));
        } else {
            pts.push((c[k][0] - din[0] * r[k], c[k][1] - din[1] * r[k], Q));
            pts.push((c[k][0] + dout[0] * r[k], c[k][1] + dout[1] * r[k], 0.0));
        }
    }
    Outline::Poly(pts)
}

/// A half disc of radius `r`, its flat on `y = 0` from `-r` to `r`, the arc
/// above (`up`) or below.
pub fn half_round(r: f64, up: bool) -> Outline {
    if up {
        Outline::Poly(vec![(-r, 0.0, 0.0), (r, 0.0, 1.0)])
    } else {
        Outline::Poly(vec![(r, 0.0, 0.0), (-r, 0.0, 1.0)])
    }
}

fn loop_of(o: &Outline) -> LoopProgram<editor_core::Formula> {
    match o {
        Outline::Disc(c, r) => LoopProgram::Circle {
            centre: c.map(len),
            radius: len(*r),
        },
        Outline::Rounded(lo, hi, _) => LoopProgram::Rectangle {
            centre: [len(0.5 * (lo[0] + hi[0])), len(0.5 * (lo[1] + hi[1]))],
            width: len(hi[0] - lo[0]),
            height: len(hi[1] - lo[1]),
        },
        Outline::Poly(outline) => {
            let at = |k: usize| len2([outline[k].0, outline[k].1]);
            let last = outline.len() - 1;
            let sides = outline.iter().enumerate().map(|(k, &(.., bulge))| {
                let target = if k == last {
                    ProgramTarget::Start
                } else {
                    ProgramTarget::Point(at(k + 1))
                };
                if bulge == 0.0 {
                    ProgramStep::LineTo(target)
                } else {
                    let b = scl(bulge);
                    ProgramStep::ArcTo(ProgramArcData::Bulge { target, b })
                }
            });
            let chain = core::iter::once(ProgramStep::Start(at(0))).chain(sides);
            LoopProgram::Chain(chain.collect())
        }
    }
}

pub fn global(turn: bool) -> ([f64; 3], f64, [f64; 3]) {
    if turn {
        ([0.6, -0.3, 0.7], 0.8, [0.1, 0.2, 0.3])
    } else {
        ([0.0, 0.0, 1.0], 0.0, [0.0; 3])
    }
}

fn motion(axis: [f64; 3], angle: f64, at: [f64; 3]) -> RigidMotion<f64> {
    editor_core::rotate_then_translate(axis, angle, at, fixture::band()).expect("a motion")
}

fn placed(doc: ProfileDoc, p: &Part, turn: bool) -> ProfileDoc {
    let mut loops = vec![loop_of(&p.outline)];
    loops.extend(p.holes.iter().map(|&(c, r)| LoopProgram::Circle {
        centre: c.map(len),
        radius: len(r),
    }));
    let program = ProfileProgram {
        loops: loops.into_iter().map(Into::into).collect(),
        ids: Vec::new(),
        on: None,
    };
    let (doc, profile) = insert(doc, Node::Profile(program));
    let extrude = Node::Extrude {
        profile: profile.into(),
        distance: len(p.high),
        slide: editor_core::straight(),
    };
    let (mut doc, mut body) = insert(doc, extrude);
    if let Outline::Rounded(lo, hi, r) = &p.outline {
        let c = [[lo[0], lo[1]], [hi[0], lo[1]], [hi[0], hi[1]], [lo[0], hi[1]]];
        for k in 0..4 {
            if r[k] > 0.0 {
                let ev = fixture::run(&doc, &EvalOptions::default());
                let corner = editor_core::all_edges(&ev, body)
                    .into_iter()
                    .find(|name| {
                        let e = editor_core::edge_frame(&ev, body, name).expect("a frame");
                        e.axis.z.abs() > 0.5
                            && (e.origin.x - c[k][0]).hypot(e.origin.y - c[k][1]) < 1e-9
                    })
                    .expect("an upright edge there");
                let fillet = Node::Fillet {
                    radius: len(r[k]),
                    selection: editor_core::Operand::select(body, vec![corner]),
                };
                (doc, body) = insert(doc, fillet);
            }
        }
    }
    let (ga, gn, gt) = global(turn);
    let m = motion(ga, gn, gt)
        .compose(motion(p.axis, p.angle, p.at))
        .unwrap();
    fixture::in_world(doc, body, &m).0
}

/// What the check says of `parts`: its rows, its findings, and any failure
/// to build.
pub fn said(parts: &[&Part], turn: bool) -> (Vec<String>, Vec<String>, Vec<String>) {
    let doc = ProfileDoc::empty_derived("r2-probe", Tol::witness());
    let doc = parts.iter().fold(doc, |doc, p| placed(doc, p, turn));
    let ev = fixture::run(&doc, &EvalOptions::default());
    let failures = crate::corpus::failures(&ev);
    if !failures.is_empty() {
        return (Vec::new(), Vec::new(), failures);
    }
    let mut rows: Vec<String> = crate::coincidence_door::at_rest_rows(&doc, &ev)
        .iter()
        .map(|(_, row)| format!("{:?}", row.relation))
        .collect();
    rows.sort();
    let findings = match fixture::at_rest(&doc, &ev) {
        Ok(f) => f.iter().map(ToString::to_string).collect(),
        Err(e) => return (rows, Vec::new(), vec![format!("at_rest: {e:?}")]),
    };
    (rows, findings, Vec::new())
}

// ---------------------------------------------------------------- oracle

fn rot(axis: [f64; 3], angle: f64, p: [f64; 3]) -> [f64; 3] {
    let n = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    let k = [axis[0] / n, axis[1] / n, axis[2] / n];
    let (s, c) = angle.sin_cos();
    let kxp = [
        k[1] * p[2] - k[2] * p[1],
        k[2] * p[0] - k[0] * p[2],
        k[0] * p[1] - k[1] * p[0],
    ];
    let kp = k[0] * p[0] + k[1] * p[1] + k[2] * p[2];
    core::array::from_fn(|i| p[i] * c + kxp[i] * s + k[i] * kp * (1.0 - c))
}

/// The outline as a fine polygon.
pub fn polygon(o: &Outline, per_arc: usize) -> Vec<[f64; 2]> {
    match o {
        Outline::Rounded(lo, hi, r) => polygon(&rounded_poly(*lo, *hi, *r), per_arc),
        Outline::Disc(c, r) => (0..4 * per_arc)
            .map(|i| {
                let t = core::f64::consts::TAU * i as f64 / (4 * per_arc) as f64;
                [c[0] + r * t.cos(), c[1] + r * t.sin()]
            })
            .collect(),
        Outline::Poly(pts) => {
            let mut out = Vec::new();
            for (k, &(x, y, b)) in pts.iter().enumerate() {
                let (x1, y1, _) = pts[(k + 1) % pts.len()];
                out.push([x, y]);
                if b != 0.0 {
                    // Bulge b = tan(theta/4), counter-clockwise for b > 0.
                    let theta = 4.0 * b.atan();
                    let (dx, dy) = (x1 - x, y1 - y);
                    let chord = dx.hypot(dy);
                    let r = chord / (2.0 * (theta / 2.0).sin());
                    let h = r * (theta / 2.0).cos();
                    let (mx, my) = (0.5 * (x + x1), 0.5 * (y + y1));
                    let (cx, cy) = (mx - dy / chord * h, my + dx / chord * h);
                    let a0 = (y - cy).atan2(x - cx);
                    for i in 1..per_arc {
                        let t = a0 + theta * i as f64 / per_arc as f64;
                        out.push([cx + r.abs() * t.cos(), cy + r.abs() * t.sin()]);
                    }
                }
            }
            out
        }
    }
}

fn seg_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dy * dy;
    let t = if l2 == 0.0 {
        0.0
    } else {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2).clamp(0.0, 1.0)
    };
    (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)
}

pub struct Region {
    poly: Vec<[f64; 2]>,
    holes: Vec<([f64; 2], f64)>,
}

impl Region {
    pub fn of(p: &Part) -> Self {
        Self {
            poly: polygon(&p.outline, 256),
            holes: p.holes.clone(),
        }
    }
    /// Signed depth of `q` in the region: positive inside, by its distance to
    /// the boundary.
    pub fn depth(&self, q: [f64; 2]) -> f64 {
        let n = self.poly.len();
        let mut inside = false;
        let mut d = f64::INFINITY;
        for i in 0..n {
            let (a, b) = (self.poly[i], self.poly[(i + 1) % n]);
            d = d.min(seg_dist(q, a, b));
            if (a[1] > q[1]) != (b[1] > q[1])
                && q[0] < a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
            {
                inside = !inside;
            }
        }
        for &(c, r) in &self.holes {
            let rho = (q[0] - c[0]).hypot(q[1] - c[1]);
            d = d.min((rho - r).abs());
            if rho < r {
                inside = false;
            }
        }
        if inside { d } else { -d }
    }
    /// Points of the closed region: its boundary and a grid inside.
    pub fn samples(&self, grid: usize) -> Vec<[f64; 2]> {
        let mut out = self.poly.clone();
        for &(c, r) in &self.holes {
            out.extend((0..256).map(|i| {
                let t = core::f64::consts::TAU * f64::from(i) / 256.0;
                [c[0] + r * t.cos(), c[1] + r * t.sin()]
            }));
        }
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for p in &self.poly {
            for k in 0..2 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        for i in 0..=grid {
            for j in 0..=grid {
                let q = [
                    lo[0] + (hi[0] - lo[0]) * i as f64 / grid as f64,
                    lo[1] + (hi[1] - lo[1]) * j as f64 / grid as f64,
                ];
                if self.depth(q) >= 0.0 {
                    out.push(q);
                }
            }
        }
        out
    }
}

/// The deepest that a sampled point of `a` lies inside `b`, each in its own
/// pose: positive where the two solids share a volume for sure.
pub fn deepest(a: &Part, b: &Part) -> f64 {
    let (ra, rb) = (Region::of(a), Region::of(b));
    let mut best = f64::NEG_INFINITY;
    let zs = 8;
    for q in ra.samples(24) {
        for k in 0..=zs {
            let local = [q[0], q[1], a.high * f64::from(k) / f64::from(zs)];
            let w = rot(a.axis, a.angle, local);
            let w = [w[0] + a.at[0], w[1] + a.at[1], w[2] + a.at[2]];
            let l = [w[0] - b.at[0], w[1] - b.at[1], w[2] - b.at[2]];
            let l = rot(b.axis, -b.angle, l);
            let d = rb.depth([l[0], l[1]]).min(l[2]).min(b.high - l[2]);
            best = best.max(d);
        }
    }
    best
}

pub fn overlap_depth(a: &Part, b: &Part) -> f64 {
    deepest(a, b).max(deepest(b, a))
}

pub fn eps() -> f64 {
    Tol::witness().eps()
}

/// A scene's verdict against what is true of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Truth {
    Overlap,
    Touch,
    Apart,
}

/// Reads the scene both as drawn and turned, prints it, and says whether the
/// check was silent where it must not be.
pub fn judge(name: &str, parts: &[&Part], truth: Truth) -> bool {
    let mut wrong = false;
    for turn in [false, true] {
        let (rows, findings, failures) = said(parts, turn);
        if !failures.is_empty() {
            println!("BUILD-FAIL {name} turn={turn}: {failures:?}");
            continue;
        }
        let bad = match truth {
            Truth::Overlap => findings.is_empty(),
            Truth::Touch => findings.is_empty() && rows.is_empty(),
            Truth::Apart => false,
        };
        let tag = if bad {
            "SILENT-WRONG"
        } else if truth == Truth::Apart && !(findings.is_empty() && rows.is_empty()) {
            "LOUD-APART"
        } else if truth == Truth::Touch && !findings.is_empty() {
            "LOUD-TOUCH"
        } else {
            "ok"
        };
        println!(
            "{tag} {name} turn={turn} truth={truth:?} rows={rows:?} findings={}",
            findings.len()
        );
        if tag != "ok" {
            for f in findings.iter().take(3) {
                println!("      {f}");
            }
        }
        wrong |= bad;
    }
    wrong
}

pub fn plate(r: [f64; 4]) -> Part {
    Part::new(rounded([0.0, 0.0], [4.0, 3.0], r), 1.0)
}

fn block(w: f64, d: f64, h: f64) -> Part {
    Part::new(rounded([0.0, 0.0], [w, d], [0.0; 4]), h)
}

/// The oracle and the motions agree with the door on a plain scene.
#[test]
fn r2_sanity_the_oracle_reads_a_plain_scene() {
    let p = plate([0.0; 4]);
    let quarter = core::f64::consts::FRAC_PI_2;
    // A block turned a quarter about z: it then covers [-1, 0] x [0, 2].
    let b = block(2.0, 1.0, 0.5).turn([0.0, 0.0, 1.0], quarter);
    let on = b.clone().at([1.5, 1.0, 1.0]);
    assert!(overlap_depth(&p, &on) <= 1e-9, "{}", overlap_depth(&p, &on));
    let sunk = b.clone().at([1.5, 1.0, 0.9]);
    assert!(overlap_depth(&p, &sunk) > 0.05);
    assert!(!judge("sanity-on", &[&p, &on], Truth::Touch));
    assert!(!judge("sanity-sunk", &[&p, &sunk], Truth::Overlap));
    let off = b.at([1.5, 1.0, 1.1]);
    assert!(!judge("sanity-off", &[&p, &off], Truth::Apart));
}

/// Hand scenes a newcomer would draw.
#[test]
fn r2_hand_scenes() {
    let e = eps();
    let mut wrong = Vec::new();
    let mut go = |name: &str, parts: &[&Part], truth: Truth| {
        if judge(name, parts, truth) {
            wrong.push(name.to_string());
        }
    };
    let holed = plate([0.0, 0.25, 0.5, 0.0]).hole([3.2, 1.2], 0.3);
    // 1. A block on the plate, over the hole.
    for (dz, truth) in [(0.0, Truth::Touch), (-30.0 * e, Truth::Overlap), (30.0 * e, Truth::Apart), (-1e-3, Truth::Overlap)] {
        let b = block(1.0, 1.0, 0.5).at([2.7, 0.7, 1.0 + dz]);
        go(&format!("block-over-hole dz={dz:e}"), &[&holed, &b], truth);
        // over the rounded corner at (4,3), overhanging
        let b = block(1.0, 1.0, 0.5).at([3.4, 2.4, 1.0 + dz]);
        go(&format!("block-over-round-corner dz={dz:e}"), &[&holed, &b], truth);
        // a disc post on the plate, over the hole's rim
        let d = Part::new(Outline::Disc([0.0, 0.0], 0.4), 0.5).at([3.0, 1.0, 1.0 + dz]);
        go(&format!("disc-over-hole-rim dz={dz:e}"), &[&holed, &d], truth);
        // a half-round on the plate clear of everything
        let h = Part::new(half_round(0.4, true), 0.5).at([1.0, 1.0, 1.0 + dz]);
        go(&format!("half-round-on-plate dz={dz:e}"), &[&holed, &h], truth);
        // a disc exactly over the hole, same radius: its foot's rim on the hole's rim
        let d = Part::new(Outline::Disc([0.0, 0.0], 0.3), 0.5).at([3.2, 1.2, 1.0 + dz]);
        let t = if truth == Truth::Overlap { Truth::Apart } else { truth };
        go(&format!("disc-plug-over-equal-hole dz={dz:e}"), &[&holed, &d], t);
    }
    // 2. Side by side, half-round's flat against the plate's side y = 3.
    for (dy, truth) in [(0.0, Truth::Touch), (-30.0 * e, Truth::Overlap), (30.0 * e, Truth::Apart)] {
        for (z, what) in [(0.0, "level"), (1.0, "above"), (0.5, "half-up")] {
            let truth = if z == 1.0 && truth == Truth::Overlap { Truth::Touch } else { truth };
            let h = Part::new(half_round(0.5, true), 1.0).at([1.5, 3.0 + dy, z]);
            go(&format!("half-round-flat-on-side {what} dy={dy:e}"), &[&holed, &h], truth);
            // arc against the side: tangent at one point
            let h = Part::new(half_round(0.5, false), 1.0).at([1.5, 3.5 + dy, z]);
            go(&format!("half-round-arc-on-side {what} dy={dy:e}"), &[&holed, &h], truth);
            // disc against the side
            let d = Part::new(Outline::Disc([0.0, 0.0], 0.5), 1.0).at([1.5, 3.5 + dy, z]);
            go(&format!("disc-on-side {what} dy={dy:e}"), &[&holed, &d], truth);
            // a block with rounded corners against the side
            let b = Part::new(rounded([0.0, 0.0], [1.0, 1.0], [0.25; 4]), 1.0).at([1.0, 3.0 + dy, z]);
            go(&format!("rounded-block-on-side {what} dy={dy:e}"), &[&holed, &b], truth);
            // a block against the side, running over where the arc of the corner (4,3) r=.5 starts (x=3.5)
            let b = block(1.0, 1.0, 1.0).at([3.0, 3.0 + dy, z]);
            go(&format!("block-over-arc-start {what} dy={dy:e}"), &[&holed, &b], truth);
            // a block against the side ending exactly where the arc starts
            let b = block(1.0, 1.0, 1.0).at([2.5, 3.0 + dy, z]);
            go(&format!("block-to-arc-start {what} dy={dy:e}"), &[&holed, &b], truth);
        }
    }
    // 3. In the hole: a post tangent to the hole's wall from inside.
    let wide = plate([0.0; 4]).hole([1.5, 1.2], 0.4);
    for (dx, truth) in [(0.0, Truth::Touch), (30.0 * e, Truth::Overlap), (-30.0 * e, Truth::Apart)] {
        for z in [0.0_f64, 0.5, 1.0, -1.0] {
            let truth = if z.abs() == 1.0 && truth == Truth::Overlap { Truth::Touch } else { truth };
            let d = Part::new(Outline::Disc([0.0, 0.0], 0.2), 1.0).at([1.7 + dx, 1.2, z]);
            go(&format!("post-tangent-in-hole z={z} dx={dx:e}"), &[&wide, &d], truth);
            // a square peg whose four corners are on the hole's wall
            let s = 0.4 * core::f64::consts::FRAC_1_SQRT_2 + dx;
            let b = block(2.0 * s, 2.0 * s, 1.0).at([1.5 - s, 1.2 - s, z]);
            go(&format!("square-peg-in-hole z={z} dx={dx:e}"), &[&wide, &b], truth);
        }
    }
    // 4. A block's corner against the rounded corner's arc (vertex on arc), level and above.
    let rc = plate([0.0, 0.0, 0.5, 0.0]);
    let s = 0.5 * (1.0 - core::f64::consts::FRAC_1_SQRT_2);
    for (d, truth) in [(0.0, Truth::Touch), (-30.0 * e, Truth::Overlap), (30.0 * e, Truth::Apart)] {
        for z in [0.0, 1.0] {
            let truth = if z == 1.0 && truth == Truth::Overlap { Truth::Touch } else { truth };
            // turned 45 degrees so that its corner points at the arc's middle
            let b = block(1.0, 1.0, 1.0)
                .turn([0.0, 0.0, 1.0], core::f64::consts::FRAC_PI_4)
                .at([4.0 - s + d, 3.0 - s + d, z]);
            // the block's corner (0,0) is at `at`; turned 45 its body is along +y... put the corner on the arc
            go(&format!("corner-on-arc z={z} d={d:e}"), &[&rc, &b], truth);
            // a flat side tangent to the arc's middle
            let b = block(1.0, 1.0, 1.0)
                .turn([0.0, 0.0, 1.0], -core::f64::consts::FRAC_PI_4)
                .at([4.0 - s + d - 0.5 * core::f64::consts::FRAC_1_SQRT_2 * 1.0, 3.0 - s + d + 0.5 * core::f64::consts::FRAC_1_SQRT_2, z]);
            go(&format!("side-tangent-to-arc z={z} d={d:e}"), &[&rc, &b], truth);
        }
    }
    // 5. A block tilted on its bottom edge across the hole / the round corner.
    for (dz, truth) in [(0.0, Truth::Touch), (-30.0 * e, Truth::Overlap), (30.0 * e, Truth::Apart)] {
        for tilt in [0.3, 1e-3, core::f64::consts::FRAC_PI_4] {
            // tilt about the x axis: the edge y=0,z=0 stays down
            let b = block(1.5, 0.5, 0.5).turn([1.0, 0.0, 0.0], tilt).at([2.5, 1.2, 1.0 + dz]);
            go(&format!("tilted-edge-across-hole tilt={tilt} dz={dz:e}"), &[&holed, &b], truth);
            let b = block(1.5, 0.5, 0.5).turn([1.0, 0.0, 0.0], tilt).at([3.2, 2.7, 1.0 + dz]);
            go(&format!("tilted-edge-across-round-corner tilt={tilt} dz={dz:e}"), &[&holed, &b], truth);
            // a half-round tilted on its flat's bottom edge, on the plate
            let h = Part::new(half_round(0.4, true), 0.5).turn([1.0, 0.0, 0.0], tilt).at([3.0, 1.2, 1.0 + dz]);
            go(&format!("tilted-half-round-across-hole tilt={tilt} dz={dz:e}"), &[&holed, &h], truth);
        }
    }
    println!("WRONG: {wrong:?}");
    assert!(wrong.is_empty(), "{wrong:?}");
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn below(&mut self, n: usize) -> usize {
        ((self.next() * n as f64) as usize).min(n - 1)
    }
    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len())]
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
}

fn random_plate(r: &mut Lcg) -> Part {
    let radii = core::array::from_fn(|_| r.pick(&[0.0, 0.0, 0.25, 0.5]));
    let mut p = plate(radii);
    if r.below(2) == 0 {
        let c = [r.range(0.9, 3.1), r.range(0.9, 2.1)];
        p = p.hole(c, r.pick(&[0.3, 0.4]));
    }
    p
}

/// A visitor, and the stretch of `x` that its side on `y = 0` is straight over
/// (`None` where it has no straight side there).
fn random_visitor(r: &mut Lcg, high: f64) -> (Part, Option<[f64; 2]>, &'static str) {
    match r.below(6) {
        0 => {
            let (w, d) = (r.pick(&[0.5, 1.0, 1.5]), r.pick(&[0.5, 1.0]));
            (Part::new(rounded([0.0, 0.0], [w, d], [0.0; 4]), high), Some([0.0, w]), "block")
        }
        1 => {
            let (w, d) = (r.pick(&[1.0, 1.5]), 1.0);
            let radii: [f64; 4] = core::array::from_fn(|_| r.pick(&[0.0, 0.25]));
            (
                Part::new(rounded([0.0, 0.0], [w, d], radii), high),
                Some([radii[0], w - radii[1]]),
                "rounded-block",
            )
        }
        2 => (Part::new(half_round(0.5, true), high), Some([-0.5, 0.5]), "half-round"),
        3 => {
            // The arc toward the plate, lifted so that it is tangent to y = 0.
            let mut p = Part::new(half_round(0.5, false), high);
            if let Outline::Poly(pts) = &mut p.outline {
                for q in pts.iter_mut() {
                    q.1 += 0.5;
                }
            }
            (p, None, "half-round-arc-first")
        }
        4 => {
            let rad = r.pick(&[0.3, 0.5]);
            (Part::new(Outline::Disc([0.0, rad], rad), high), None, "disc")
        }
        _ => (
            Part::new(rounded([0.0, 0.0], [1.5, 1.0], [0.0; 4]), high).hole([0.75, 0.5], 0.3),
            Some([0.0, 1.5]),
            "holed-block",
        ),
    }
}

fn budget() -> usize {
    std::env::var("R2_SCENES").ok().and_then(|s| s.parse().ok()).unwrap_or(40)
}

fn seed() -> u64 {
    std::env::var("R2_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(7)
}

/// A visitor on the plate's top at a random place and turn, at rest on it, a
/// little into it, well into it, and a little above it.
#[test]
fn r2_fuzz_seats() {
    let e = eps();
    let mut r = Lcg(seed());
    let mut wrong = Vec::new();
    for i in 0..budget() {
        let p = random_plate(&mut r);
        let (v, _, kind) = random_visitor(&mut r, 0.5);
        let turn = if r.below(3) == 0 { 0.0 } else { r.range(0.0, 6.28) };
        let at = [r.range(-0.3, 4.3), r.range(-0.3, 3.3)];
        let put = |dz: f64| v.clone().turn([0.0, 0.0, 1.0], turn).at([at[0], at[1], 1.0 + dz]);
        let deep = overlap_depth(&p, &put(-0.25));
        if deep < 5e-3 {
            println!("skip seat {i} {kind}: the outlines share {deep:.2e}");
            continue;
        }
        for (dz, truth) in [
            (0.0, Truth::Touch),
            (-30.0 * e, Truth::Overlap),
            (-1e-3, Truth::Overlap),
            (30.0 * e, Truth::Apart),
        ] {
            let name = format!("seat {i} {kind} dz={dz:e} deep={deep:.3} {p:?} {:?}", put(dz));
            if judge(&name, &[&p, &put(dz)], truth) {
                wrong.push(name);
            }
        }
    }
    println!("WRONG: {wrong:#?}");
    assert!(wrong.is_empty());
}

/// A visitor against the plate's side `y = 3`, somewhere along it, at several
/// heights: flush, a little in, a little off.
#[test]
fn r2_fuzz_sides() {
    let e = eps();
    let mut r = Lcg(seed() ^ 0x5eed);
    let mut wrong = Vec::new();
    for i in 0..budget() {
        let p = random_plate(&mut r);
        let radii = match &p.outline {
            Outline::Rounded(_, _, radii) => *radii,
            _ => unreachable!(),
        };
        let straight = [radii[3], 4.0 - radii[2]];
        let (z, high) = r.pick(&[(0.0, 1.0), (1.0, 0.5), (0.5, 1.0), (-0.5, 1.0), (0.25, 0.5)]);
        let (v, side, kind) = random_visitor(&mut r, high);
        let x = 0.25 * (r.below(25) as f64) - 1.5;
        let touch = match side {
            Some([lo, hi]) => [(x + lo).max(straight[0]), (x + hi).min(straight[1])],
            // Tangent at the one point x.
            None => [x.max(straight[0]), x.min(straight[1])],
        };
        let long = touch[1] - touch[0];
        let rest = z == 1.0;
        for (dy, what) in [(0.0, "flush"), (-30.0 * e, "in"), (-1e-3, "well in"), (30.0 * e, "off")] {
            let truth = if dy > 0.0 || long < 0.0 {
                if dy >= 0.0 { Truth::Apart } else { continue }
            } else if dy == 0.0 {
                Truth::Touch
            } else if long > 0.01 || (side.is_none() && long >= 0.0 && dy < -1e-4) {
                if rest { Truth::Touch } else { Truth::Overlap }
            } else {
                continue;
            };
            let b = v.clone().at([x, 3.0 + dy, z]);
            let name = format!("side {i} {kind} {what} z={z} x={x} long={long:.2} plate={radii:?} holes={:?}", p.holes);
            if judge(&name, &[&p, &b], truth) {
                wrong.push(name);
            }
        }
    }
    println!("WRONG: {wrong:#?}");
    assert!(wrong.is_empty());
}

/// A visitor at a random pose about the plate: where a sampled point of one
/// is well inside the other, the check has a finding.
#[test]
fn r2_fuzz_poses() {
    let mut r = Lcg(seed() ^ 0xbeef);
    let mut wrong = Vec::new();
    let mut judged = 0;
    for i in 0..4 * budget() {
        let p = random_plate(&mut r);
        let high = r.pick(&[0.5, 1.0]);
        let (v, _, kind) = random_visitor(&mut r, high);
        let axis = match r.below(3) {
            0 => [1.0, 0.0, 0.0],
            1 => [0.0, 1.0, 0.0],
            _ => [r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(0.1, 1.0)],
        };
        let angle = match r.below(3) {
            0 => r.range(-0.02, 0.02),
            1 => core::f64::consts::FRAC_PI_2 * (r.below(4) as f64),
            _ => r.range(0.0, 6.28),
        };
        let at = [r.range(-0.5, 4.5), r.range(-0.5, 3.5), r.range(0.3, 1.3)];
        let b = v.turn(axis, angle).at(at);
        let deep = overlap_depth(&p, &b);
        // Shallow overlaps are the interesting ones.
        if !(2e-3..0.08).contains(&deep) {
            continue;
        }
        judged += 1;
        let name = format!("pose {i} {kind} deep={deep:.4} {p:?} {b:?}");
        if judge(&name, &[&p, &b], Truth::Overlap) {
            wrong.push(name);
        }
    }
    println!("judged {judged}; WRONG: {wrong:#?}");
    assert!(wrong.is_empty());
}

/// Ordinary scenes beside a plain plate: what is loud that a newcomer would
/// not expect.
#[test]
fn r2_ordinary_scenes_beside_a_plain_plate() {
    let p = plate([0.0; 4]);
    for (z, high, what) in [(0.0, 1.0, "level"), (1.0, 0.5, "above"), (0.5, 1.0, "half-up")] {
        for radii in [[0.0; 4], [0.25, 0.25, 0.0, 0.0], [0.25, 0.0, 0.0, 0.0], [0.0, 0.0, 0.25, 0.25], [0.25; 4]] {
            let b = Part::new(rounded([0.0, 0.0], [1.0, 1.0], radii), high).at([1.0, 3.0, z]);
            judge(&format!("plain-plate block radii={radii:?} {what}"), &[&p, &b], Truth::Touch);
        }
        let h = Part::new(half_round(0.5, true), high).at([1.5, 3.0, z]);
        judge(&format!("plain-plate half-round-flat {what}"), &[&p, &h], Truth::Touch);
    }
    // On the plate: a rounded block, a half-round, a disc, each wholly on it.
    for (name, o) in [
        ("rounded-block", rounded([0.0, 0.0], [1.0, 1.0], [0.25; 4])),
        ("half-round", half_round(0.5, true)),
        ("disc", Outline::Disc([0.0, 0.0], 0.4)),
    ] {
        let b = Part::new(o.clone(), 0.5).at([1.5, 1.0, 1.0]);
        judge(&format!("on plain plate: {name}"), &[&p, &b], Truth::Touch);
        // flush with the plate's edge y = 0 where it has a flat there
        let b = Part::new(o.clone(), 0.5).at([1.5, 0.0, 1.0]);
        judge(&format!("on plain plate at its edge: {name}"), &[&p, &b], Truth::Touch);
        // on a rounded plate, with a hole elsewhere
        let rp = plate([0.25; 4]).hole([3.2, 2.2], 0.3);
        let b = Part::new(o, 0.5).at([1.5, 1.0, 1.0]);
        judge(&format!("on a rounded holed plate: {name}"), &[&rp, &b], Truth::Touch);
    }
    // Two rounded plates side by side, level: straight sides touching between the fillets.
    let a = plate([0.25; 4]);
    let b = Part::new(rounded([0.0, 0.0], [4.0, 3.0], [0.25; 4]), 1.0).at([4.0, 0.0, 0.0]);
    judge("two rounded plates side by side", &[&a, &b], Truth::Touch);
    let b = Part::new(rounded([0.0, 0.0], [4.0, 3.0], [0.25; 4]), 1.0).at([0.0, 0.0, 1.0]);
    judge("two rounded plates stacked", &[&a, &b], Truth::Touch);
    let b = Part::new(rounded([0.0, 0.0], [4.0, 3.0], [0.25; 4]), 1.0).hole([2.0, 1.5], 0.5).at([0.0, 0.0, 1.0]);
    judge("a rounded holed plate stacked on a rounded plate", &[&a, &b], Truth::Touch);
    let b = Part::new(rounded([0.0, 0.0], [2.0, 2.0], [0.25; 4]), 1.0).at([1.0, 0.5, 1.0]);
    judge("a smaller rounded plate on a rounded plate", &[&a, &b], Truth::Touch);
}

/// Two discs that touch at a point of their rims that is no vertex of either
/// (the row in the PR puts both seams at the touch).
#[test]
fn r2_discs_touching_off_their_seams() {
    for (name, at) in [("along y", [0.0, 1.0]), ("askew", [0.6, 0.8]), ("along x (the PR's)", [1.0, 0.0])] {
        for foot in [0.0, 1.0] {
            let a = Part::new(Outline::Disc([0.0, 0.0], 0.5), 1.0);
            let b = Part::new(Outline::Disc([0.0, 0.0], 0.5), 1.0).at([at[0], at[1], foot]);
            for turn in [false, true] {
                let (rows, findings, failures) = said(&[&a, &b], turn);
                println!("DISCS {name} foot={foot} turn={turn} rows={rows:?} failures={} findings={}", failures.len(), findings.len());
                for f in &findings {
                    println!("    {}", f.chars().take(150).collect::<String>());
                }
            }
        }
    }
}
