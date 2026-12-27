//! Review probe for PR 11757 (never merged): a differential census of plane
//! splits at `f64` and documents driven over boxes, one line for each pose, so
//! that a run at the merge base and one at the head are compared by `diff`.
//!
//! `cargo test -p editor-core --example rv11757 --no-run`, then the binary with
//! `census --exact --nocapture` (`SEED`, `N`, `FAM`, `CAD_TOLERANCE_EPS`) or
//! `docs --exact --nocapture`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code, unused)]

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::test_support::{ang, len, plane_on_frame};
use editor_core::{
    Bodies, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand,
    ProfileDoc, ProfileProgram, RecipeNodeId, SplitHalf, UnitSym, VarName,
};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support as st;
use topo::{AtRestBody, Body};

#[path = "../../sweep/tests/an_edge_join_over_a_box_joins_by_what_its_witness_joins_by.rs"]
mod seam_rows;
#[path = "../../sweep/tests/a_wall_in_two_stretches_is_cut_as_one.rs"]
mod stretch_rows;

fn tol() -> Tol {
    Tol::witness()
}

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        10f64.powf(self.r(a, b))
    }
    fn sign(&mut self) -> f64 {
        if self.u() < 0.5 { -1.0 } else { 1.0 }
    }
}

type R = AtRestBody<f64>;

fn fin(b: Body<f64>) -> Result<R, String> {
    topo::finish(topo::Built::of(b), tol()).map_err(|e| format!("{e:?}").chars().take(80).collect())
}
fn cyl(n: usize, r: f64, z0: f64, h: f64) -> Result<R, String> {
    fin(st::cylinder_of_arcs_at(n, r, Point2::new(0.0, 0.0), z0, h, tol()))
}
fn brick(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Result<R, String> {
    fin(st::brick(x, y, z, tol()))
}
fn less(a: &R, b: &R) -> Result<R, String> {
    let c = topo::subtract(a, b, tol()).map_err(|e| format!("sub {e:?}").chars().take(80).collect::<String>())?;
    c.body().map(|b| b.body.clone()).ok_or_else(|| "empty".into())
}
fn plus(a: &R, b: &R) -> Result<R, String> {
    let c = topo::union(a, b, tol()).map_err(|e| format!("uni {e:?}").chars().take(80).collect::<String>())?;
    c.body().map(|b| b.body.clone()).ok_or_else(|| "empty".into())
}
fn washer(z0: f64, h: f64, neck: f64, out: f64) -> Result<R, String> {
    less(&cyl(2, out, z0, h)?, &cyl(2, neck, z0 - 1.0, h + 2.0)?)
}
fn moved(b: &R, m: &Affine3<f64>) -> Result<R, String> {
    fin(topo::transform_rigid(b, &geom_core::test_support::rigid(m, tol())).map_err(|e| format!("{e:?}"))?)
}

/// A body about `+z` from `z = -half` to `half` whose curved wall is
/// `r = r0 + slope * (z + half)`.
struct Case {
    body: R,
    half: f64,
    /// Radius at `z = 0`, and `dr/dz`.
    wall: (f64, f64),
}

fn case(fam: &str, g: &mut Rng) -> Result<Case, String> {
    let half = g.log(0.3, 1.5);
    let rod = |b: R| Case { body: b, half, wall: (1.0, 0.0) };
    Ok(match fam {
        // A rod with two or three grooves: three or four stretches.
        "grooves" => {
            let mut b = cyl(2 + (g.u() * 3.0) as usize, 1.0, -half, 2.0 * half)?;
            let n = 2 + (g.u() * 2.0) as usize;
            for i in 0..n {
                let cell = 2.0 * half / n as f64;
                let z0 = -half + cell * (i as f64 + g.r(0.1, 0.4));
                b = less(&b, &washer(z0, cell * g.r(0.2, 0.45), g.r(0.3, 0.9), 2.0)?)?;
            }
            rod(b)
        }
        // A wall split by its seam and by a slot along all its length, and a
        // blind pocket.
        "slot" => {
            let b = cyl(2, 1.0, -half, 2.0 * half)?;
            let c = g.r(-0.4, 0.4);
            let b = less(&b, &brick((c, c + g.r(0.1, 0.5)), (g.r(0.3, 0.8), 2.0), (-half - 1.0, half + 1.0))?)?;
            let z = g.r(-0.8, 0.0) * half;
            rod(less(&b, &brick((g.r(0.2, 0.7), 2.0), (-0.3, 0.35), (z, z + 0.5 * half))?)?)
        }
        // One wall record in several faces after a union with a collar.
        "collar" => {
            let b = cyl(2, 1.0, -half, 2.0 * half)?;
            let (w, z) = (g.r(1.1, 1.8), g.r(-0.6, 0.0) * half);
            let b = plus(&b, &brick((-w, w), (-w, w * g.r(0.9, 1.1)), (z, z + 0.5 * half))?)?;
            rod(b)
        }
        // A rod cut in two by a full gap would be two solids; a bridge at one
        // side leaves one wall in two far stretches and a long strip.
        "strip" => {
            let b = cyl(2, 1.0, -half, 2.0 * half)?;
            let c = g.r(-0.6, 0.2);
            rod(less(&b, &brick((c, 2.0), (-2.0, 2.0), (-half * g.r(0.3, 0.95), half * g.r(0.3, 0.95)))?)?)
        }
        // A frustum with a groove or two, about +z.
        "cone" | "tip" => {
            let half = g.log(-0.1, 0.9);
            let k = g.log(-1.5, 0.3);
            let r_top = if fam == "tip" { 0.0 } else { g.log(-1.5, 0.2) };
            let r_bot = r_top + 2.0 * half * k;
            let mut v = vec![(Point2::new(0.0, -half), 0.0), (Point2::new(r_bot, -half), 0.0)];
            v.push((Point2::new(r_top, half), 0.0));
            if r_top > 0.0 {
                v.push((Point2::new(0.0, half), 0.0));
            }
            let b = st::try_revolved_about_y_at(v, sweep::Revolution::Full, tol()).map_err(|e| format!("{e:?}").chars().take(60).collect::<String>())?;
            // +y to +z.
            let up = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), core::f64::consts::FRAC_PI_2);
            let mut b = moved(&fin(b)?, &up)?;
            let n = 1 + (g.u() * 2.0) as usize;
            for i in 0..n {
                let cell = 2.0 * half / n as f64;
                let z0 = -half + cell * (i as f64 + g.r(0.15, 0.4));
                let h = cell * g.r(0.1, 0.35);
                let neck = (r_top + k * (half - z0 - h)) * g.r(0.3, 0.9);
                b = less(&b, &washer(z0, h, neck, r_bot + 1.0)?)?;
            }
            Case { body: b, half, wall: (r_top + k * half, -k) }
        }
        _ => panic!("no family {fam}"),
    })
}

/// A plane `(point, normal)` for `c`, by the kind of pose.
fn pose(k: &str, c: &Case, g: &mut Rng) -> (Point3<f64>, Vec3<f64>) {
    let az = g.r(0.0, core::f64::consts::TAU);
    let (s, co) = az.sin_cos();
    let out = Vec3::new(co, s, 0.0);
    let side = Vec3::new(-s, co, 0.0);
    let z = Vec3::unit_z();
    let (r, k_w) = c.wall;
    let zc = g.r(-0.95, 0.95) * c.half;
    let rz = r + k_w * zc;
    match k {
        "any" => {
            let v = g.r(-1.0, 1.0);
            let q = (1.0 - v * v).sqrt();
            let n = out * q + z * v;
            (Point3::origin() + out * (rz * g.r(-0.9, 0.9)) + z * zc, n)
        }
        // Along a ruling's direction and leaned off it.
        "lean" => {
            let n = out - z * k_w;
            let lean = g.sign() * g.log(-11.0, -1.0);
            (Point3::origin() + out * (rz * g.r(-0.97, 0.97)) + z * zc, n / n.norm() + z * lean)
        }
        // Along the axis (a cone's hyperbola, a cylinder's rulings).
        "axial" => {
            let lean = if g.u() < 0.3 { 0.0 } else { g.sign() * g.log(-11.0, -1.0) };
            (Point3::origin() + out * (rz * g.r(-0.97, 0.97)) + z * zc, out + z * lean)
        }
        // Near tangent: off the wall by a little, leaned a little.
        "graze" => {
            let n = out - z * k_w;
            let n = n / n.norm();
            let lean = if g.u() < 0.3 { 0.0 } else { g.sign() * g.log(-11.0, -1.5) };
            let off = if g.u() < 0.2 { 0.0 } else { g.sign() * g.log(-10.0, -1.5) };
            let turn = if g.u() < 0.5 { 0.0 } else { g.log(-9.0, -2.0) };
            (Point3::origin() + out * rz + z * zc - n * off, n + z * lean + side * turn)
        }
        // Near square to the axis.
        "square" => {
            let t = if g.u() < 0.3 { 0.0 } else { g.log(-10.0, -1.0) };
            (Point3::origin() + z * zc, z + out * t)
        }
        // Through, or by, a cone's apex (a cylinder's far axis point).
        "apex" => {
            let at = if k_w.abs() > 0.0 { z * (-r / k_w) } else { z * (3.0 * c.half) };
            let off = if g.u() < 0.3 { 0.0 } else { g.sign() * g.log(-12.0, -2.0) };
            let v = if g.u() < 0.5 { g.r(-1.0, 1.0) } else {
                // near tangent to the cone
                let a = k_w.abs().atan();
                (a + g.sign() * g.log(-9.0, -1.0)).sin()
            };
            let n = out * (1.0 - v * v).max(0.0).sqrt() + z * v;
            (Point3::origin() + at + n * off, n)
        }
        _ => panic!(),
    }
}

/// A refusal's variants, its keys and numbers dropped.
fn word(e: &impl core::fmt::Debug) -> String {
    let s = format!("{e:?}");
    let mut out = String::new();
    for w in s.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
        if w.chars().next().is_some_and(char::is_uppercase) && w.len() > 3 {
            out.push_str(w);
            out.push('.');
        }
        if out.len() > 150 { break; }
    }
    out
}

fn vol(b: Option<&R>) -> f64 {
    b.map_or(0.0, |b| {
        topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol()))
            .map_or(f64::NAN, |m| m.enclosure.volume)
    })
}

#[test]
fn census() {
    let seed: u64 = std::env::var("SEED").map_or(1, |s| s.parse().unwrap());
    let n: usize = std::env::var("N").map_or(20, |s| s.parse().unwrap());
    let per: usize = std::env::var("PER").map_or(20, |s| s.parse().unwrap());
    let fams = std::env::var("FAM").unwrap_or_else(|_| "grooves,slot,collar,strip,cone,tip".into());
    let poses = std::env::var("POSES").unwrap_or_else(|_| "any,lean,axial,graze,square,apex".into());
    let poses: Vec<&str> = poses.split(',').collect();
    for (fi, fam) in fams.split(',').enumerate() {
        for i in 0..n {
            let mut g = Rng(0x9E37_79B9_7F4A_7C15 ^ (seed * 1_000_003 + fi as u64 * 7919 + i as u64).wrapping_mul(0xD134_2543_DE82_EF95));
            for _ in 0..8 { g.u(); }
            let c = match case(fam, &mut g) {
                Ok(c) => c,
                Err(e) => { println!("X {fam} {i} build {e}"); continue; }
            };
            let whole = vol(Some(&c.body));
            let turned = g.u() < 0.5;
            let m = Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.5), {let a = Vec3::new(g.r(-1.0,1.0), g.r(-1.0,1.0), 0.7); a / a.norm()}, g.r(0.1, 3.0));
            let body = if turned { match moved(&c.body, &m) { Ok(b) => b, Err(_) => continue } } else { c.body.clone() };
            for j in 0..per {
                let k = poses[j % poses.len()];
                let (p, nn) = pose(k, &c, &mut g);
                let (p, nn) = if turned { (m.transform_point(p), m.transform_vec(nn)) } else { (p, nn) };
                let plane = topo::test_support::split_plane(p, nn / nn.norm(), tol());
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::splitting::split(&body, &plane, tol())));
                let out = match r {
                    Err(_) => "PANIC".to_owned(),
                    Ok(Err(e)) => format!("NO {}", word(&e)),
                    Ok(Ok(s)) => {
                        let (a, b) = (vol(s.above.body()), vol(s.below.body()));
                        let faces = |b: Option<&R>| b.map_or(0, |b| b.faces().count());
                        let bad = if (a + b - whole).abs() > 1e-5 * whole { " SUM" } else { "" };
                        format!("OK {} {} {a:.7} {b:.7}{bad}", faces(s.above.body()), faces(s.below.body()))
                    }
                };
                println!("P {fam} {i} {j} {k} half={:.3} n={nn:?} p={p:?} | {out}", c.half);
            }
        }
    }
}

/// The lean strip of the page: a grooved rod of half length `half`, leans by
/// their sine, one line for each lean: how many of eight poses split.
#[test]
fn strip() {
    let eps = tol().eps();
    for half in [2.0, 20.0, 200.0] {
        let rod = less(&cyl(2, 1.0, -half, 2.0 * half).unwrap(), &washer(-half + 0.5, 2.0 * half - 1.0, 0.5, 2.0).unwrap()).unwrap();
        let mut last = String::new();
        for step in 0..=60 {
            let lean = 10f64.powf(-13.0 + f64::from(step) * 0.2);
            let mut seen = std::collections::BTreeMap::<String, usize>::new();
            for i in 0..8 {
                let off = 0.55 + 0.045 * f64::from(i);
                let (s, c) = (0.3 + 0.7 * f64::from(i)).sin_cos();
                let n = Vec3::new(c, s, lean);
                let plane = topo::test_support::split_plane(Point3::new(off * c, off * s, 0.0), n / n.norm(), tol());
                let w = match topo::splitting::split(&rod, &plane, tol()) {
                    Ok(_) => "OK".into(),
                    Err(e) => {
                        let w = word(&e).split('.').take(2).collect::<Vec<_>>().join(".");
                        if !seen.contains_key(&w) && w != last {
                            println!("  {w}: {}", e.render(geom_brep::recourse::Reading::Build));
                            println!("  {}", format!("{e:?}").chars().take(500).collect::<String>());
                            last.clone_from(&w);
                        }
                        w
                    }
                };
                *seen.entry(w).or_default() += 1;
            }
            println!("STRIP eps={eps:e} half={half} lean={lean:.2e} {seen:?}");
        }
    }
}

// ---- documents over boxes ----

fn step(doc: ProfileDoc, edit: DocEdit<ProfileProgram>) -> (ProfileDoc, Option<RecipeNodeId>) {
    let applied = doc.apply(&edit, tol()).unwrap();
    (applied.doc, applied.record.minted)
}
fn insert(doc: ProfileDoc, node: editor_core::AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
    let (doc, id) = step(doc, DocEdit::InsertNode { node: Box::new(node), fresh: Vec::new() });
    (doc, id.unwrap())
}
fn declared(value: f64, half: f64) -> (ProfileDoc, Formula) {
    let name = VarName::from_static("w");
    let doc = ProfileDoc::empty_derived("rv11757", tol());
    let (doc, _) = step(doc, DocEdit::DeclareVar {
        name: name.clone(),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform { lo: -half, hi: half }),
        }),
    });
    (doc, Formula::named(name, Dimension::Length))
}
fn extruded(doc: ProfileDoc, l: LoopProgram<Formula>, h: Formula) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = insert(doc, Node::Profile(ProfileProgram { loops: vec![l.into()], ids: Vec::new(), on: None }));
    insert(doc, Node::Extrude { profile: p.into(), distance: h, slide: editor_core::straight() })
}
fn cut(doc: ProfileDoc, body: impl Into<Operand> + Clone, at: [f64; 3], n: [f64; 3]) -> (ProfileDoc, RecipeNodeId) {
    let target: Operand = body.into();
    let tool = plane_on_frame(&doc, target.clone(), at, n, tol());
    insert(doc, Node::Split { target: target.into(), tool })
}

/// `(name, document at (value, half))`.
fn documents(value: f64, half: f64) -> Vec<(&'static str, ProfileDoc)> {
    let mut out = Vec::new();
    // A cylinder of height w, cut askew across both seams.
    for (name, n) in [("askew", [0.3, 0.2, 1.0]), ("steep", [1.0, 0.3, 0.25]), ("needle", [1.0, 0.2, 0.02])] {
        let (doc, w) = declared(value, half);
        let (doc, rod) = extruded(doc, LoopProgram::circle(0.0, 0.0, 0.5).unwrap(), w);
        out.push((name, cut(doc, rod, [0.05, 0.0, 0.5], n).0));
    }
    // Touching the bottom rim at an azimuth, across the wall's seam.
    {
        let (psi, phi): (f64, f64) = (0.7, 0.4);
        let (doc, w) = declared(value, half);
        let (doc, rod) = extruded(doc, LoopProgram::circle(0.0, 0.0, 1.0).unwrap(), w);
        let n = [phi.cos() * psi.cos(), phi.sin() * psi.cos(), psi.sin()];
        out.push(("touch", cut(doc, rod, [phi.cos(), phi.sin(), 0.0], n).0));
    }
    // A rod slotted along its length, so that its wall is in three faces; the
    // slot's width is w: cut askew, and along its axis.
    for (name, at, n) in [
        ("slot-askew", [0.0, 0.0, 0.8], [0.3, -0.2, 1.0]),
        ("slot-axial", [0.3, 0.0, 0.0], [1.0, 0.45, 0.0]),
        ("slot-steep", [0.1, 0.0, 0.5], [1.0, 0.3, 0.35]),
        ("slot-needle", [0.1, 0.0, 0.5], [1.0, 0.3, 0.02]),
    ] {
        let (doc, w) = declared(value * 0.2, half);
        let (doc, rod) = extruded(doc, LoopProgram::circle(0.0, 0.0, 1.0).unwrap(), len(1.7));
        let slot = LoopProgram::polygon_expr([
            [len(0.0), len(0.6)], [w.clone(), len(0.6)], [w, len(1.5)], [len(0.0), len(1.5)],
        ]);
        let (doc, slot) = extruded(doc, slot, len(1.7));
        let (doc, slot) = editor_core::test_support::against(doc, rod, slot, &editor_core::test_support::shift([0.0; 3]), tol());
        let (doc, body) = insert(doc, Node::Subtract { from: rod.into(), tool: Bodies::spelled(vec![Operand::Node(slot).into()]) });
        out.push((name, cut(doc, body, at, n).0));
    }
    // The rod's radius is w.
    for (name, n) in [("radius-askew", [0.3, 0.2, 1.0]), ("radius-steep", [1.0, 0.3, 0.25]), ("radius-needle", [1.0, 0.2, 0.02])] {
        let (doc, w) = declared(value * 0.5, half);
        let round = LoopProgram::Circle { centre: [len(0.0), len(0.0)], radius: w };
        let (doc, rod) = extruded(doc, round, len(1.0));
        out.push((name, cut(doc, rod, [0.05, 0.0, 0.5], n).0));
    }
    // Cut twice by crossing planes: the second cut's wall is in two faces with
    // an ellipse between.
    {
        let (doc, w) = declared(value, half);
        let (doc, rod) = extruded(doc, LoopProgram::circle(0.0, 0.0, 0.5).unwrap(), w);
        let (doc, one) = cut(doc, rod, [0.0, 0.0, 0.6], [0.3, 0.2, 1.0]);
        let low = doc.output(one, SplitHalf::Below.port()).unwrap();
        out.push(("twice", cut(doc, Operand::Var(low), [0.02, 0.0, 0.3], [1.0, 0.2, 0.4]).0));
    }
    out
}

#[test]
fn docs() {
    let only = std::env::var("DOC").ok();
    for half in [1e-6, 1e-3] {
        let count = documents(1.0, half).len();
        for i in 0..count {
            let (name, doc) = documents(1.0, half).swap_remove(i);
            if only.as_deref().is_some_and(|o| o != name) { continue; }
            let t = std::time::Instant::now();
            let v = drive(
                &doc,
                &analyzed_box(&doc, &AnalysisPolicy::default()),
                &DriveConfig { max_leaves: std::env::var("LEAVES").map_or(2, |s| s.parse().unwrap()), ..DriveConfig::default() },
                &editor_core::Stop::default(),
                tol(),
            );
            match v {
                Err(e) => println!("DOC {name} ±{half:e}: ERR {}", format!("{e:?}").chars().take(300).collect::<String>()),
                Ok(v) => {
                    println!("DOC {name} ±{half:e}: certified {} refused {} in {:.1}s", v.certified().len(), v.refused().len(), t.elapsed().as_secs_f64());
                    if let Some(l) = v.refused().first() {
                        println!("   first: {}", format!("{:?}", l.reason).chars().take(700).collect::<String>());
                    }
                }
            }
        }
    }
}
