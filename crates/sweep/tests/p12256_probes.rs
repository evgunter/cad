//! Probes. Each prints its table; those named `falsify_` go red on a wrong body.
#![allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    dead_code
)]
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;

use geom_core::{Point2, Point3, RigidMotion, Tol, Vec3};
use sweep::test_support::cut_block::{CutBlock, Ranges};
use sweep::test_support::{ball_poled_z, corners, cylinder_of_arcs_at, prism, revolved_about_y_at};
use test_utils::fuzz::{Rng, replay, scaled, start};
use topo::{AtRestBody, Body, FaceKey, ShellError};

use crate::flat_parts::{Polyhedron, at_rest, slab};

type Done = AtRestBody<f64>;
const PI: f64 = core::f64::consts::PI;
fn tol() -> Tol {
    Tol::witness()
}

fn shell(b: &Done, t: f64, open: &[FaceKey]) -> Result<Done, ShellError<f64>> {
    topo::shell_open(b, t, open, tol(), geom_core::WorkAllowance::ONE).map(|s| s.body)
}
fn vol(b: &Done) -> (f64, f64) {
    let e = topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap()
        .enclosure;
    (e.volume, e.volume_pad)
}
fn done(b: Body<f64>) -> Done {
    at_rest(b).expect("finishes")
}
fn less(a: &Done, b: Body<f64>) -> Option<Done> {
    let b = at_rest(b)?;
    let out = catch_unwind(AssertUnwindSafe(|| topo::subtract(a, &b, tol())))
        .ok()?
        .ok()?;
    at_rest(Body::clone(&out.body()?.body))
}
fn kind(e: &ShellError<f64>) -> String {
    let s = format!("{e:?}");
    let k = s.split([' ', '{', '(']).next().unwrap().to_owned();
    if k == "Face" {
        if let ShellError::Face { error, .. } = e {
            let s = format!("{error:?}");
            return format!("Face:{}", s.split([' ', '{', '(']).next().unwrap());
        }
    }
    k
}
fn turned(b: &Body<f64>, axis: Vec3<f64>, by: f64) -> Body<f64> {
    let m = geom_core::Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), axis, by);
    topo::transform_rigid(b, &geom_core::test_support::rigid(&m, tol())).unwrap()
}
fn moved(b: &Body<f64>, by: Vec3<f64>) -> Body<f64> {
    topo::transform_rigid(b, &RigidMotion::translation(by).unwrap()).unwrap()
}

// ---- 1. Leaning, bent and staggered slots in every direction, opened or not. ----

fn inset(before: &Polyhedron, depth: &dyn Fn(FaceKey) -> f64) -> (Polyhedron, Option<String>) {
    let mut out = before.clone();
    for f in &mut out.faces {
        f.through = f.through + f.normal * -depth(f.key);
    }
    let fault = out
        .solve_corners(&|_| true)
        .map(|v| format!("no corner {v}"));
    let turned = || {
        before
            .faces
            .iter()
            .flat_map(|f| f.sides())
            .find_map(|(p, q)| {
                let run = |of: &Polyhedron| of.at[&q] - of.at[&p];
                (run(before).dot(run(&out)) <= 0.0).then(|| format!("side {p} {q} turns over"))
            })
    };
    let fault = fault.or_else(turned);
    (out, fault)
}

/// A slot's tool: a bent ribbon of varying width, extruded, turned.
fn ribbon(rng: &mut Rng) -> Body<f64> {
    let n = 2 + rng.below(2);
    let mut at = (rng.range(-1.5, 1.5), rng.range(-1.6, 0.9));
    let (mut l, mut r) = (vec![], vec![]);
    let mut dir: f64 = PI / 2.0 + rng.range(-0.3, 0.3);
    for i in 0..n {
        let (wl, wr) = (
            rng.log_uniform(0.01, 0.4) / 2.0,
            rng.log_uniform(0.01, 0.4) / 2.0,
        );
        let (s, c) = dir.sin_cos();
        l.push((at.0 - s * wl, at.1 + c * wl));
        r.push((at.0 + s * wr, at.1 - c * wr));
        if i + 1 < n {
            dir += if n == 3 { rng.range(-1.3, 1.3) } else { 0.0 };
            let step = rng.range(0.4, 2.0);
            at = (at.0 + step * dir.cos(), at.1 + step * dir.sin());
        }
    }
    r.extend(l.into_iter().rev());
    let (lo, hi) = (rng.range(-4.0, 0.0), rng.range(0.3, 4.0));
    let b = slab(&r, (lo, hi));
    let b = match rng.below(3) {
        0 => b,
        1 => turned(&b, Vec3::unit_x(), PI / 2.0),
        _ => turned(&b, Vec3::unit_y(), PI / 2.0),
    };
    match rng.below(3) {
        0 => b,
        1 => {
            let small = rng.log_uniform(1e-6, 0.1);
            turned(
                &b,
                {
                    let v = Vec3::new(rng.range(-1.0, 1.0), 1.0, 0.3);
                    v * (1.0 / v.norm())
                },
                small,
            )
        }
        _ => turned(&b, Vec3::unit_z(), rng.range(0.0, 3.0)),
    }
}

#[test]
fn falsify_leaning_slots() {
    let mut rng = start("p12256_leaning");
    let (mut served, mut parts, mut air) = (0, 0, 0);
    let mut tally: BTreeMap<(String, bool), usize> = BTreeMap::new();
    let mut wrong = vec![];
    let mut sample: Vec<String> = vec![];
    while served < scaled(40) && parts < scaled(400) {
        parts += 1;
        let mut body = done(slab(
            &[(-3.0, -2.0), (3.0, -2.0), (3.0, 2.0), (-3.0, 2.0)],
            (-1.5, 1.5),
        ));
        for _ in 0..1 + rng.below(3) {
            let tool = match catch_unwind(AssertUnwindSafe(|| ribbon(&mut rng))) {
                Ok(t) => t,
                _ => continue,
            };
            if let Some(b) = less(&body, tool) {
                body = b;
            }
        }
        let before = Polyhedron::of(&body);
        if before.faces.len() <= 6 {
            continue;
        }
        for _ in 0..4 {
            let open: Vec<FaceKey> = match rng.below(2) {
                0 => vec![],
                _ => vec![before.faces[rng.below(before.faces.len())].key],
            };
            let t = rng.log_uniform(0.01, 0.6);
            let d = |f: FaceKey| if open.contains(&f) { 0.0 } else { t };
            let (want, fault) = inset(&before, &d);
            let fault = fault.or_else(|| want.wrong(&mut rng, 600));
            match shell(&body, t, &open) {
                Ok(out) => {
                    served += 1;
                    let after = Polyhedron::of(&out).wrong(&mut rng, 1500);
                    if fault.is_some() || after.is_some() {
                        wrong.push(format!(
                            "part {parts} t {t} open {open:?}: {fault:?} {after:?}; {}",
                            replay()
                        ));
                    }
                }
                Err(e) => {
                    let k = kind(&e);
                    if let ShellError::WallClearance {
                        face,
                        other,
                        gap,
                        needed,
                    } = &e
                    {
                        // Are the two faces, by their own corners, across air?
                        let of = |k: &FaceKey| before.faces.iter().find(|f| f.key == *k).unwrap();
                        let (a, b) = (of(face), of(other));
                        let out = |b: &crate::flat_parts::Flat, a: &crate::flat_parts::Flat| {
                            b.loops
                                .iter()
                                .flatten()
                                .map(|v| (before.at[v] - a.through).dot(a.normal))
                                .fold(f64::MAX, f64::min)
                        };
                        let (x, y) = (out(a, b), out(b, a));
                        if x.max(y) > 1e-6 {
                            *tally
                                .entry(("AIR-PAIR-REFUSED".into(), fault.is_none()))
                                .or_default() += 1;
                            if sample.len() < 12 {
                                sample.push(format!("AIR part {parts} t {t} gap {gap} needed {needed} corners outside {x} {y} sound {}", fault.is_none()));
                            }
                        }
                    }
                    if k == "WallClearance" && fault.is_none() && sample.len() < 6 {
                        sample.push(format!("part {parts} t {t} open {} : {e}", open.len()));
                    }
                    *tally.entry((k, fault.is_none())).or_default() += 1;
                }
            }
        }
        air += 1;
    }
    println!(
        "LEAN served {served} of {parts} parts ({air} with slots); refused (kind, oracle says sound) {tally:#?}"
    );
    for s in &sample {
        println!("  false refusal: {s}");
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

// ---- 2. A round void anywhere in a rod. ----

#[test]
fn falsify_coin_in_rod() {
    let mut rng = start("p12256_coin");
    let mut tally: BTreeMap<(String, bool), usize> = BTreeMap::new();
    let mut wrong = vec![];
    let (mut served, mut narrow) = (0, 0);
    for i in 0..scaled(60) {
        let (r, high) = (rng.range(0.2, 0.85), rng.log_uniform(0.01, 0.6));
        let t = rng.range(0.03, 0.3);
        let tilt = if rng.below(2) == 0 {
            0.0
        } else {
            rng.log_uniform(1e-4, 0.4)
        };
        let off = if rng.below(2) == 0 {
            0.0
        } else {
            rng.range(0.0, 0.5)
        };
        let axis = Vec3::unit_y();
        let coin = |r: f64, h: f64| {
            moved(
                &turned(
                    &cylinder_of_arcs_at(2, r, Point2::new(0.0, 0.0), -h / 2.0, h, tol()),
                    axis,
                    tilt,
                ),
                Vec3::new(off, 0.0, 0.0),
            )
        };
        let rod = done(cylinder_of_arcs_at(
            2,
            1.0,
            Point2::new(0.0, 0.0),
            -1.0,
            2.0,
            tol(),
        ));
        // The largest reach of the grown coin's rims.
        let (gr, gh) = (r + t, high / 2.0 + t);
        let reach = |r: f64, h: f64| {
            (0..20000).fold((0.0f64, 0.0f64), |m, k| {
                let a = k as f64 / 20000.0 * 2.0 * PI;
                [h, -h].iter().fold(m, |m, &z| {
                    let (x, y) = (r * a.cos(), r * a.sin());
                    let (x, z) = (
                        x * tilt.cos() + z * tilt.sin() + off,
                        -x * tilt.sin() + z * tilt.cos(),
                    );
                    (m.0.max((x * x + y * y).sqrt()), m.1.max(z.abs()))
                })
            })
        };
        let own = reach(r, high / 2.0);
        if own.0 > 0.99 || own.1 > 0.99 {
            continue;
        }
        println!("COINCASE {i}: r {r:?} high {high:?} t {t:?} tilt {tilt:?} off {off:?}");
        let Some(part) = less(&rod, coin(r, high)) else {
            println!("coin {i}: no part");
            continue;
        };
        let grown = reach(gr, gh);
        let slack = (1.0 - t - grown.0).min(1.0 - t - grown.1);
        if high < 2.0 * t {
            narrow += 1;
        }
        println!("  built");
        let began = Instant::now();
        let answer = shell(&part, t, &[]);
        println!(
            "COINTIME {:.1} s: r {r} high {high} t {t} tilt {tilt} off {off} narrow {} slack {slack:.4} {}",
            began.elapsed().as_secs_f64(),
            high < 2.0 * t,
            answer.is_ok()
        );
        match answer {
            Ok(out) => {
                served += 1;
                let want = 2.0 * PI
                    - PI * r * r * high
                    - (PI * (1.0 - t).powi(2) * (2.0 - 2.0 * t) - PI * gr * gr * 2.0 * gh);
                let (v, pad) = vol(&out);
                if slack < -1e-9 || (v - want).abs() > pad + 1e-6 {
                    wrong.push(format!("r {r} high {high} t {t} tilt {tilt} off {off}: slack {slack}, narrow {}, vol {v} want {want}", high < 2.0 * t));
                }
            }
            Err(e) => {
                *tally
                    .entry((
                        format!("{} narrow={}", kind(&e), high < 2.0 * t),
                        slack > 0.0,
                    ))
                    .or_default() += 1;
                if slack > 0.0 {
                    println!(
                        "  refused with room: r {r:.4} high {high:.4} t {t:.4} tilt {tilt:.5} off {off:.4} slack {slack:.4}: {e}"
                    );
                }
            }
        }
    }
    println!("COIN served {served}, narrow {narrow}; refused (kind, has room) {tally:#?}");
    let bad: Vec<_> = wrong.iter().filter(|w| w.contains("narrow true")).collect();
    println!(
        "COIN wrong {} of which narrow {}: {wrong:#?}",
        wrong.len(),
        bad.len()
    );
    assert!(bad.is_empty());
}

// ---- 3. Sheets and slots of a few eps. ----

#[test]
fn table_few_eps() {
    let eps = tol().eps();
    for k in [0.5, 0.9, 1.0, 1.1, 1.5, 1.9, 2.0, 3.0, 5.0, 10.0, 100.0] {
        let w = k * eps;
        for (what, cut) in [
            ("slot ", vec![[(0.5, 0.5 + w), (-1.0, 2.0), (0.4, 2.0)]]),
            ("void ", vec![[(0.5, 0.5 + w), (0.3, 0.7), (0.3, 0.7)]]),
            (
                "sheet",
                vec![
                    [(0.2, 0.5), (-1.0, 2.0), (0.4, 2.0)],
                    [(0.5 + w, 0.8), (-1.0, 2.0), (0.4, 2.0)],
                ],
            ),
        ] {
            let part = CutBlock {
                block: [(0.0, 1.0); 3],
                cuts: cut,
            };
            let got = catch_unwind(AssertUnwindSafe(|| part.body(tol())));
            let Ok(body) = got else {
                println!("EPS {eps:e} {what} {k} eps: does not build");
                continue;
            };
            let faces = body.faces().count();
            match shell(&body, 0.05, &[]) {
                Ok(o) => println!(
                    "EPS {eps:e} {what} {k} eps: {faces} faces shells, volume off by {:e}; tier3 {}",
                    vol(&o).0 - part.walls(0.05),
                    topo::validate_geometric(&o, tol()).is_ok()
                ),
                Err(e) => println!(
                    "EPS {eps:e} {what} {k} eps: {faces} faces {} : {e}",
                    kind(&e)
                ),
            }
        }
    }
}

// ---- 4. Two solids in one body. ----

#[test]
fn table_two_solids() {
    let rod = |r: f64, high: f64| {
        let rod = done(cylinder_of_arcs_at(
            2,
            1.0,
            Point2::new(0.0, 0.0),
            -1.0,
            2.0,
            tol(),
        ));
        less(
            &rod,
            cylinder_of_arcs_at(2, r, Point2::new(0.0, 0.0), -high / 2.0, high, tol()),
        )
        .unwrap()
    };
    let block = CutBlock {
        block: [(0.0, 3.0), (0.0, 2.0), (0.0, 2.0)],
        cuts: vec![[(1.4, 1.5), (-1.0, 3.0), (0.8, 3.0)]],
    };
    let t = 0.15;
    let pair = |a: &Done, b: &Done, dx: f64| {
        let mut out = Body::clone(a);
        topo::graft_disjoint(&mut out, &moved(b, Vec3::new(dx, 0.0, 0.0))).unwrap();
        done(out)
    };
    for (what, a, b) in [
        (
            "good narrow coin + slotted block",
            rod(0.6, 0.1),
            block.body(tol()),
        ),
        (
            "bad narrow coin + slotted block",
            rod(0.9, 0.1),
            block.body(tol()),
        ),
        (
            "slotted block + bad narrow coin",
            block.body(tol()),
            rod(0.9, 0.1),
        ),
        (
            "good narrow coin + bad WIDE coin",
            rod(0.6, 0.1),
            rod(0.9, 0.35),
        ),
        (
            "bad WIDE coin + slotted block",
            rod(0.9, 0.35),
            block.body(tol()),
        ),
        ("bad WIDE coin alone twice", rod(0.9, 0.35), rod(0.9, 0.35)),
    ] {
        let two = pair(&a, &b, 5.0);
        println!(
            "TWO {what}: {}",
            match shell(&two, t, &[]) {
                Ok(o) => format!("shells {}", vol(&o).0),
                Err(e) => format!("{}: {e}", kind(&e)),
            }
        );
        // Overlapping boxes do not matter: the two are never read against each other.
    }
}

// ---- 5. Opened faces, any of them, of random cut blocks. ----

#[test]
fn falsify_opened_cut_blocks() {
    let mut rng = start("p12256_opened");
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let (mut served, mut wrong) = (0, vec![]);
    for _ in 0..scaled(120) {
        let block: Ranges = [(0.0, 6.0), (0.0, 4.0), (0.0, 3.0)];
        let cuts: Vec<Ranges> = (0..1 + rng.below(3))
            .map(|_| {
                let across = rng.below(3);
                [0, 1, 2].map(|a| {
                    let whole = block[a].1;
                    if a == across {
                        let w = rng.log_uniform(0.01, 0.6);
                        let at = rng.range(0.1, whole - 0.7);
                        (at, at + w)
                    } else {
                        let lo = rng.range(0.1, 0.6 * whole);
                        let hi = lo + rng.range(0.1, 0.9) * (whole - lo);
                        match rng.below(4) {
                            0 => (-0.1, whole + 0.1),
                            1 => (lo, whole + 0.1),
                            2 => (-0.1, hi),
                            _ => (lo, hi),
                        }
                    }
                })
            })
            .collect();
        let part = CutBlock { block, cuts };
        let Ok(body) = catch_unwind(AssertUnwindSafe(|| part.body(tol()))) else {
            continue;
        };
        let faces: Vec<(FaceKey, usize, f64)> = body
            .faces()
            .filter_map(|(f, _)| {
                let Ok(geom::Surface::Plane { frame }) = body.face_surface(f) else {
                    return None;
                };
                let (n, o) = (frame.axis(), frame.origin());
                let a = [n.x, n.y, n.z].iter().position(|c| c.abs() > 0.9)?;
                Some((f, a, [o.x, o.y, o.z][a]))
            })
            .collect();
        for _ in 0..4 {
            let (_, a, at) = faces[rng.below(faces.len())];
            let open: Vec<FaceKey> = faces
                .iter()
                .filter(|f| f.1 == a && f.2 == at)
                .map(|f| f.0)
                .collect();
            let t = rng.log_uniform(0.02, 0.5);
            // The hollow with that plane left where it is.
            let grow = |of: Ranges, by: f64| {
                let mut o = of;
                for k in 0..3 {
                    if !(k == a && of[k].0 == at) {
                        o[k].0 -= by;
                    }
                    if !(k == a && of[k].1 == at) {
                        o[k].1 += by;
                    }
                }
                o
            };
            let hollow = CutBlock {
                block: grow(part.block, -t),
                cuts: part.cuts.iter().map(|&c| grow(c, t)).collect(),
            };
            let want = part.volume() - hollow.volume();
            match shell(&body, t, &open) {
                Ok(o) => {
                    served += 1;
                    let (v, pad) = vol(&o);
                    if (v - want).abs() > pad + 1e-6 {
                        wrong.push(format!(
                            "{part:?} t {t} open axis {a} at {at}: {v} want {want}; {}",
                            replay()
                        ));
                    }
                }
                Err(e) => *tally.entry(kind(&e)).or_default() += 1,
            }
        }
    }
    println!(
        "OPEN served {served} wrong {} refused {tally:#?}",
        wrong.len()
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// ---- 6. Cost. ----

fn plate(holes: usize, width: f64) -> Done {
    // A plate 10 per hole long; a groove of `width` at x = -5.
    let side = (holes as f64).sqrt().ceil() as usize;
    let (lx, ly) = (side as f64 * 2.0, side as f64 * 2.0);
    let mut b = done(sweep::test_support::brick::<f64>(
        (-4.0, lx),
        (0.0, ly),
        (0.0, 1.0),
        tol(),
    ));
    if width > 0.0 {
        b = less(
            &b,
            sweep::test_support::brick::<f64>(
                (-2.0, -2.0 + width),
                (-1.0, ly + 1.0),
                (0.5, 2.0),
                tol(),
            ),
        )
        .unwrap();
    }
    for k in 0..holes {
        let c = Point2::new((k % side) as f64 * 2.0 + 1.0, (k / side) as f64 * 2.0 + 1.0);
        b = less(&b, cylinder_of_arcs_at(2, 0.4, c, -1.0, 3.0, tol())).unwrap();
    }
    b
}

#[test]
fn table_cost() {
    for holes in [1usize, 4, 16, 64, 144] {
        for width in [0.05, 1.0] {
            let b = plate(holes, width);
            let mut best = f64::MAX;
            let mut said = String::new();
            for _ in 0..2 {
                let s = Instant::now();
                let r = shell(&b, 0.1, &[]);
                best = best.min(s.elapsed().as_secs_f64());
                said = match r {
                    Ok(_) => "shells".into(),
                    Err(e) => e.to_string(),
                };
            }
            println!(
                "COST holes {holes} faces {} slot {width}: {best:.3} s {said}",
                b.faces().count()
            );
        }
    }
}

#[test]
fn table_comb() {
    for slots in [10usize, 40, 100] {
        let len = slots as f64 * 5.0 + 5.0;
        let part = CutBlock {
            block: [(0.0, len), (0.0, 40.0), (0.0, 30.0)],
            cuts: (0..slots)
                .map(|k| {
                    [
                        (5.0 * k as f64 + 4.7, 5.0 * k as f64 + 5.0),
                        (-1.0, 41.0),
                        (10.0, 31.0),
                    ]
                })
                .collect(),
        };
        let s = Instant::now();
        let b = part.body(tol());
        let built = s.elapsed().as_secs_f64();
        for t in [2.0, 2.4] {
            let s = Instant::now();
            let r = shell(&b, t, &[]);
            let took = s.elapsed().as_secs_f64();
            println!(
                "COMB {slots} slots, {} faces (built {built:.1} s) t {t}: {took:.2} s {}",
                b.faces().count(),
                match r {
                    Ok(o) => format!(
                        "off by {:e} of {}",
                        vol(&o).0 - part.walls(t),
                        part.walls(t)
                    ),
                    Err(e) => e.to_string(),
                }
            );
        }
    }
}

// ---- 7. Round bodies with a slot that have room: narrow against wide. ----

#[test]
fn table_round_bodies() {
    let t = 0.1;
    for w in [0.05, 0.15, 0.3] {
        let slot_z = |w: f64| {
            sweep::test_support::brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (0.2, 0.2 + w), tol())
        };
        let groove = |w: f64| {
            sweep::test_support::brick::<f64>((-w / 2.0, w / 2.0), (-3.0, 3.0), (0.2, 3.0), tol())
        };
        let off = |w: f64| {
            sweep::test_support::brick::<f64>((0.3, 0.3 + w), (-3.0, 3.0), (0.1, 3.0), tol())
        };
        let void =
            |w: f64| sweep::test_support::brick::<f64>((-0.3, 0.3), (-0.3, 0.3), (0.0, w), tol());
        let coin = |w: f64| cylinder_of_arcs_at(2, 0.4, Point2::new(0.0, 0.0), 0.0, w, tol());
        let ring = |r: f64, big: f64| {
            revolved_about_y_at(
                vec![
                    (Point2::new(big + r, 0.0), 1.0),
                    (Point2::new(big - r, 0.0), 1.0),
                ],
                sweep::Revolution::Full,
                tol(),
            )
        };
        let frustum = || {
            revolved_about_y_at(
                corners(&[(0.0, -1.0), (1.4, -1.0), (0.9, 1.0), (0.0, 1.0)]),
                sweep::Revolution::Full,
                tol(),
            )
        };
        let _ = slot_z;
        let bodies: Vec<(&str, Box<dyn Fn() -> Body<f64>>)> = vec![
            (
                "ball",
                Box::new(|| ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol())),
            ),
            (
                "rod",
                Box::new(|| cylinder_of_arcs_at(2, 1.0, Point2::new(0.0, 0.0), -1.0, 2.0, tol())),
            ),
            (
                "cone",
                Box::new(move || turned(&frustum(), Vec3::unit_x(), PI / 2.0)),
            ),
            (
                "torus",
                Box::new(move || turned(&ring(0.5, 1.5), Vec3::unit_x(), PI / 2.0)),
            ),
        ];
        for (what, make) in &bodies {
            for (cut, tool) in [
                ("groove", groove(w)),
                ("offgroove", off(w)),
                ("boxvoid", void(w)),
                ("coinvoid", coin(w)),
            ] {
                let tool = if *what == "torus" {
                    moved(&tool, Vec3::new(1.5, 0.0, 0.0))
                } else {
                    tool
                };
                let Ok(b) = catch_unwind(AssertUnwindSafe(|| done(make()))) else {
                    println!("ROUND {what}: no body");
                    break;
                };
                let Some(p) = less(&b, tool) else {
                    println!("ROUND {what} {cut} {w}: no part");
                    continue;
                };
                let s = Instant::now();
                let r = shell(&p, t, &[]);
                println!(
                    "ROUND {what} {cut} {w}: {:.2} s {}",
                    s.elapsed().as_secs_f64(),
                    match r {
                        Ok(o) => format!("shells {}", vol(&o).0),
                        Err(e) => format!("{}: {e}", kind(&e)),
                    }
                );
            }
        }
    }
}

// ---- 8. A drilled, slotted block: the hole's grown wall against the slot's. ----

#[test]
fn falsify_hole_beside_slot() {
    let mut rng = start("p12256_hole");
    let mut tally: BTreeMap<(String, bool), usize> = BTreeMap::new();
    let (mut served, mut wrong) = (0, vec![]);
    for _ in 0..scaled(60) {
        let (r, w, t) = (
            rng.range(0.2, 0.8),
            rng.log_uniform(0.01, 0.3),
            rng.range(0.05, 0.3),
        );
        let (cx, cy) = (rng.range(1.0, 2.8), rng.range(1.0, 3.0));
        let lean: f64 = if rng.below(2) == 0 {
            0.0
        } else {
            rng.range(-0.05, 0.05)
        };
        // A through slot at x = 3 leaning about z, 1 to 3 in y.
        let k = lean.tan();
        let q = [
            (3.0 + k, 1.0),
            (3.0 + w + k, 1.0),
            (3.0 + w + 3.0 * k, 3.0),
            (3.0 + 3.0 * k, 3.0),
        ];
        let b = done(sweep::test_support::brick::<f64>(
            (0.0, 6.0),
            (0.0, 4.0),
            (0.0, 2.0),
            tol(),
        ));
        let Some(b) = less(
            &b,
            moved(&prism(corners(&q), 4.0, tol()), Vec3::new(0.0, 0.0, -1.0)),
        ) else {
            continue;
        };
        let Some(b) = less(
            &b,
            cylinder_of_arcs_at(2, r, Point2::new(cx, cy), -1.0, 4.0, tol()),
        ) else {
            continue;
        };
        // The grown slot, by its own moved lines.
        let n = (1.0 + k * k).sqrt();
        let (y0, y1) = (1.0 - t, 3.0 + t);
        let left = |y: f64| 3.0 + k * y - t * n;
        let slot = [
            (left(y0), y0),
            (left(y0) + w + 2.0 * t * n, y0),
            (left(y1) + w + 2.0 * t * n, y1),
            (left(y1), y1),
        ];
        let dist = (0..4)
            .map(|i| {
                let (a, b) = (slot[i], slot[(i + 1) % 4]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let s = (((cx - a.0) * dx + (cy - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                ((cx - a.0 - s * dx).powi(2) + (cy - a.1 - s * dy).powi(2)).sqrt()
            })
            .fold(f64::MAX, f64::min);
        let inside = (0..4).all(|i| {
            let (a, b) = (slot[i], slot[(i + 1) % 4]);
            (b.0 - a.0) * (cy - a.1) - (b.1 - a.1) * (cx - a.0) > 0.0
        });
        let wall = [cx, 6.0 - cx, cy, 4.0 - cy]
            .into_iter()
            .fold(f64::MAX, f64::min)
            - t
            - (r + t);
        // Where the hole runs into the slot there is no wall between them.
        let run_in = q.iter().zip(q.iter().cycle().skip(1)).any(|(a, b)| {
            (0..=2000).any(|i| {
                let s = i as f64 / 2000.0;
                ((a.0 + s * (b.0 - a.0) - cx).powi(2) + (a.1 + s * (b.1 - a.1) - cy).powi(2)).sqrt()
                    < r
            })
        });
        let slack = if run_in {
            wall
        } else if inside {
            -1.0
        } else {
            (dist - (r + t)).min(wall)
        };
        // The union of a disc and a quad, by strips.
        let union = |p: &[(f64, f64)], r: f64| {
            let n = 400_000;
            let (lo, hi) = (0.0, 4.0);
            let dy = (hi - lo) / n as f64;
            (0..n)
                .map(|i| {
                    let y = lo + (i as f64 + 0.5) * dy;
                    let xs: Vec<f64> = (0..4)
                        .filter_map(|i| {
                            let (a, b) = (p[i], p[(i + 1) % 4]);
                            ((a.1 <= y) != (b.1 <= y))
                                .then(|| a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0))
                        })
                        .collect();
                    let quad = (xs.len() == 2).then(|| (xs[0].min(xs[1]), xs[0].max(xs[1])));
                    let h = r * r - (y - cy).powi(2);
                    let disc = (h > 0.0).then(|| (cx - h.sqrt(), cx + h.sqrt()));
                    match (quad, disc) {
                        (Some(q), Some(d)) => {
                            (q.1 - q.0) + (d.1 - d.0) - (q.1.min(d.1) - q.0.max(d.0)).max(0.0)
                        }
                        (Some(q), None) => q.1 - q.0,
                        (None, Some(d)) => d.1 - d.0,
                        _ => 0.0,
                    }
                })
                .sum::<f64>()
                * dy
        };
        match shell(&b, t, &[]) {
            Ok(o) => {
                served += 1;
                let area = |p: &[(f64, f64)]| {
                    (0..p.len())
                        .map(|i| {
                            let (a, b) = (p[i], p[(i + 1) % p.len()]);
                            a.0 * b.1 - b.0 * a.1
                        })
                        .sum::<f64>()
                        .abs()
                        / 2.0
                };
                let want = if run_in {
                    (24.0 - union(&q, r)) * 2.0
                        - ((6.0 - 2.0 * t) * (4.0 - 2.0 * t) - union(&slot, r + t))
                            * (2.0 - 2.0 * t)
                } else {
                    (24.0 - area(&q) - PI * r * r) * 2.0
                        - ((6.0 - 2.0 * t) * (4.0 - 2.0 * t) - area(&slot) - PI * (r + t).powi(2))
                            * (2.0 - 2.0 * t)
                };
                let (v, pad) = vol(&o);
                if slack < -1e-9 || (v - want).abs() > pad + 2e-5 {
                    wrong.push(format!("run_in {run_in} r {r} w {w} t {t} at {cx},{cy} lean {lean}: slack {slack} narrow {} vol {v} want {want}", w < 2.0 * t));
                }
            }
            Err(e) => {
                *tally.entry((kind(&e), slack > 0.0)).or_default() += 1;
                if slack > 0.0 {
                    println!(
                        "  hole refused with room {slack:.4}: r {r:.4} w {w:.4} t {t:.4} at {cx:.4},{cy:.4} lean {lean:.4}: {e}"
                    );
                }
            }
        }
    }
    println!(
        "HOLE served {served} refused (kind, has room) {tally:#?}; wrong {}: {wrong:#?}",
        wrong.len()
    );
    assert!(!wrong.iter().any(|w| w.contains("narrow true")));
}

// ---- 9. The coin of the PR's body over its height: where main and head part. ----

#[test]
fn table_coin_heights() {
    for high in [0.05, 0.1, 0.29, 0.2999999, 0.3, 0.3000001, 0.31, 0.35, 0.6] {
        let rod = done(cylinder_of_arcs_at(
            2,
            1.0,
            Point2::new(0.0, 0.0),
            -1.0,
            2.0,
            tol(),
        ));
        for r in [0.6, 0.9] {
            let p = less(
                &rod,
                cylinder_of_arcs_at(2, r, Point2::new(0.0, 0.0), -high / 2.0, high, tol()),
            )
            .unwrap();
            println!(
                "HEIGHT r {r} high {high}: {}",
                match shell(&p, 0.15, &[]) {
                    Ok(o) => format!("shells {}", vol(&o).0),
                    Err(e) => format!("{}: {e}", kind(&e)),
                }
            );
        }
    }
}
fn _u(_: BTreeSet<u8>) {}

// ---- 10. Witnesses for the live mutants. ----

/// `body` shelled by `t`: the answer, and what the polygon oracle says.
fn judged(what: &str, body: &Done, t: f64) -> String {
    let before = Polyhedron::of(body);
    let (want, fault) = inset(&before, &|_| t);
    let mut rng = Rng::from_seed(7);
    let fault = fault.or_else(|| want.wrong(&mut rng, 2000));
    let got = match shell(body, t, &[]) {
        Ok(o) => format!(
            "shells, vol {:.6}, fault {:?}",
            vol(&o).0,
            Polyhedron::of(&o).wrong(&mut rng, 2000)
        ),
        Err(e) => format!("{}: {e}", kind(&e)),
    };
    format!("WITNESS {what} t {t}: {got} | oracle fault {fault:?}")
}

/// A slot one of whose sides ends at a ledge: its plane, run on, crosses
/// the other side below. Only one way round is it wholly outside.
#[test]
fn table_undercut_slot() {
    for mirror in [1.0, -1.0] {
        for (top, low) in [(0.21, 0.01), (0.11, 0.01), (0.21, 0.21)] {
            // Left side upright from z 30 to 5; right side leans to 20, then a ledge and a pocket 8 wide.
            let mut o = vec![
                (-20.0, 0.0),
                (30.0, 0.0),
                (30.0, 30.0),
                (top, 30.0),
                (low, 20.0),
                (8.0, 20.0),
                (8.0, 5.0),
                (0.0, 5.0),
                (0.0, 30.0),
                (-20.0, 30.0),
            ];
            if mirror < 0.0 {
                o = o.into_iter().map(|(x, z)| (-x, z)).rev().collect();
            }
            let body = done(slab(&o, (0.0, 10.0)));
            println!(
                "{}",
                judged(
                    &format!("undercut {top} to {low} mirror {mirror}"),
                    &body,
                    2.0
                )
            );
        }
    }
}

/// A void whose floor leans through the level of a shallow foot of the
/// block: a wall 0.02 thick at one end, and the void below that foot's level
/// at the other, where the block runs deeper.
#[test]
fn table_leaning_void() {
    for (l, r) in [(0.03, -0.02), (0.08, -0.05), (0.2, -0.15), (0.02, 0.01)] {
        let block = done(slab(
            &[
                (-1.0, 0.0),
                (1.0, 0.0),
                (1.0, -1.0),
                (3.0, -1.0),
                (3.0, 2.0),
                (-1.0, 2.0),
            ],
            (-1.0, 1.0),
        ));
        let void = slab(&[(0.2, l), (1.8, r), (1.8, 0.8), (0.2, 0.8)], (-0.3, 0.3));
        let body = less(&block, void).unwrap();
        println!("{}", judged(&format!("void {l} to {r}"), &body, 0.25));
    }
}

/// A round void in a rod whose two ends lean apart: narrower than two walls
/// everywhere, and past the drift the wall gate reads.
#[test]
fn table_wedge_coin() {
    let t = 0.15;
    for (r, lean) in [
        (0.9, 0.0f64),
        (0.9, 0.03),
        (0.9, 0.06),
        (0.9, 0.08),
        (0.9, 0.1),
        (0.6, 0.1),
    ] {
        let coin = done(cylinder_of_arcs_at(
            2,
            r,
            Point2::new(0.0, 0.0),
            -0.1,
            1.0,
            tol(),
        ));
        // Everything above the plane z = 0.05 + x tan(lean).
        let lid = moved(
            &turned(
                &sweep::test_support::brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (0.0, 3.0), tol()),
                Vec3::unit_y(),
                -lean,
            ),
            Vec3::new(0.0, 0.0, 0.05),
        );
        let Some(coin) = less(&coin, lid) else {
            println!("WEDGE {r} {lean}: no coin");
            continue;
        };
        let rod = done(cylinder_of_arcs_at(
            2,
            1.0,
            Point2::new(0.0, 0.0),
            -1.0,
            2.0,
            tol(),
        ));
        let Some(p) = less(&rod, Body::clone(&coin)) else {
            println!("WEDGE {r} {lean}: no part");
            continue;
        };
        let (lo, hi) = (0.15 - r * lean.tan(), 0.15 + r * lean.tan());
        println!(
            "WEDGE r {r} lean {lean}, {lo:.3} to {hi:.3} high, two walls 0.3: {}",
            match shell(&p, t, &[]) {
                Ok(o) => format!(
                    "shells {} (r + t {} against 1 - t {})",
                    vol(&o).0,
                    r + t,
                    1.0 - t
                ),
                Err(e) => format!("{}: {e}", kind(&e)),
            }
        );
    }
}

/// The coin whose cavity question does not come back: `P12256_CASE` is
/// `r high t tilt off`.
#[test]
fn one_coin() {
    let Ok(said) = std::env::var("P12256_CASE") else {
        return;
    };
    let v: Vec<f64> = said.split(' ').map(|x| x.parse().unwrap()).collect();
    let [r, high, t, tilt, off] = v[..] else {
        panic!("five")
    };
    let coin = moved(
        &turned(
            &cylinder_of_arcs_at(2, r, Point2::new(0.0, 0.0), -high / 2.0, high, tol()),
            Vec3::unit_y(),
            tilt,
        ),
        Vec3::new(off, 0.0, 0.0),
    );
    let rod = done(cylinder_of_arcs_at(
        2,
        1.0,
        Point2::new(0.0, 0.0),
        -1.0,
        2.0,
        tol(),
    ));
    let part = less(&rod, coin).unwrap();
    let s = Instant::now();
    let a = shell(&part, t, &[]);
    println!(
        "ONE {said}: {:.1} s, {}",
        s.elapsed().as_secs_f64(),
        match a {
            Ok(o) => format!("shells {}", vol(&o).0),
            Err(e) => format!("{}: {e}", kind(&e)),
        }
    );
}
