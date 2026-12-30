//! Review probe: random and drawn round walls, shelled or moved, each held to
//! the body drawn moved.
#![allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    missing_docs
)]
use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3, WorkAllowance};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;
use sweep::test_support::{finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, BooleanResult, FaceKey};

#[path = "r1_side/mod.rs"]
mod side;

const REACH: f64 = 0.030;

fn tol() -> Tol {
    Tol::witness()
}

fn placed(body: &Body<f64>, axis: Vec3<f64>, by: f64, shift: Vec3<f64>) -> AtRestBody<f64> {
    let m = Affine3::translation(shift) * Affine3::rotation_about_axis(Point3::origin(), axis, by);
    let m = geom_core::test_support::rigid(&m, tol());
    finished("placed", topo::transform_rigid(body, &m).unwrap(), tol())
}

#[derive(Clone, Debug)]
struct C {
    r: f64,
    hole: bool,
    z: f64,
    turn: f64,
    off: f64,
    spin: f64,
    through: bool,
    arcs: usize,
    tilt: f64,
}

#[derive(Clone, Debug)]
struct Spec {
    big: f64,
    half: f64,
    slope: f64,
    /// corners of the outline, degrees
    at: Vec<f64>,
    /// corners of a second length over z > 0
    upper: Vec<f64>,
    crosses: Vec<C>,
}

fn rod_at(r: f64, (z0, z1): (f64, f64), at: &[f64]) -> Body<f64> {
    if at.len() == 1 {
        return cone(r, 0.0, (z0, z1), at[0]).into_body();
    }
    let n = at.len();
    let v = (0..n)
        .map(|k| {
            let a = at[k].to_radians();
            let b = at[(k + 1) % n].to_radians() + if k + 1 == n { 2.0 * PI } else { 0.0 };
            (Point2::new(r * a.cos(), r * a.sin()), ((b - a) / 4.0).tan())
        })
        .collect();
    prism_at(v, z0, z1 - z0, tol())
}

/// radius `mid - slope*z` at height z
fn cone(mid: f64, slope: f64, (z0, z1): (f64, f64), spin: f64) -> AtRestBody<f64> {
    let still = Vec3::new(0.0, 0.0, 0.0);
    let turn = [
        (0.0, z0),
        (mid - slope * z0, z0),
        (mid - slope * z1, z1),
        (0.0, z1),
    ];
    let turn = turn.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let y = revolved_about_y(turn, sweep::Revolution::Full, tol());
    let up = placed(&y, Vec3::unit_x(), FRAC_PI_2, still);
    placed(&up, Vec3::unit_z(), spin.to_radians(), still)
}

fn even(n: usize, seam: f64) -> Vec<f64> {
    (0..n).map(|k| seam + 360.0 * k as f64 / n as f64).collect()
}

/// every wall in by `t`, the run's own ends by `e`.
fn build(s: &Spec, t: f64, e: f64) -> Result<AtRestBody<f64>, String> {
    let still = Vec3::new(0.0, 0.0, 0.0);
    let ends = (-s.half + e, s.half - e);
    let mut body = if s.slope != 0.0 {
        cone(s.big - t * s.slope.hypot(1.0), s.slope, ends, s.at[0])
    } else if !s.upper.is_empty() {
        let low = finished("low", rod_at(s.big - t, (ends.0, 0.0), &s.at), tol());
        let up = finished("up", rod_at(s.big - t, (0.0, ends.1), &s.upper), tol());
        match topo::union(&low, &up, tol()) {
            Ok(BooleanResult::Body(b)) => b.body,
            _ => return Err("lengths".into()),
        }
    } else {
        finished("run", rod_at(s.big - t, ends, &s.at), tol())
    };
    for c in &s.crosses {
        let (r, far) = if c.hole {
            (c.r + t, 2.0 * REACH)
        } else {
            (c.r - t, REACH - t)
        };
        let near = match (c.through, c.hole) {
            (true, _) => -far,
            (false, true) => -t,
            (false, false) => t,
        };
        let rod = finished(
            "cross",
            rod_at(r, (near, far), &even(c.arcs, c.spin)),
            tol(),
        );
        let rod = placed(
            &rod,
            Vec3::unit_y(),
            FRAC_PI_2 - c.tilt.to_radians(),
            Vec3::new(0.0, c.off, c.z),
        );
        let rod = placed(&rod, Vec3::unit_z(), c.turn.to_radians(), still);
        let made = if c.hole {
            topo::subtract(&body, &rod, tol())
        } else {
            topo::union(&body, &rod, tol())
        };
        body = match made {
            Ok(BooleanResult::Body(b)) => b.body,
            Ok(_) => return Err("not one body".into()),
            Err(e) => return Err(format!("{e:?}").chars().take(100).collect()),
        };
    }
    Ok(body)
}

fn measure(b: &AtRestBody<f64>) -> f64 {
    topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap()
        .enclosure
        .volume
}

fn end_faces(body: &Body<f64>, half: f64) -> Vec<FaceKey> {
    body.faces()
        .map(|(f, _)| f)
        .filter(|f| {
            matches!(body.face_surface(*f).unwrap(), geom::Surface::Plane { frame, .. }
                if frame.axis().z.abs() > 0.999 && (frame.origin().z.abs() - half).abs() < 1e-9)
        })
        .collect()
}

fn read_back(b: &AtRestBody<f64>) -> Result<AtRestBody<f64>, String> {
    let text = step_export::step_string(b, &step_export::StepOptions::default(), tol())
        .map_err(|e| format!("export {e:?}"))?;
    match step_import::import_step(&text, &side::import_options(), tol()) {
        Ok(step_import::StepImport::Solid { body, .. }) => Ok(body),
        Ok(_) => Err("not solid".into()),
        Err(e) => Err(format!("import {}", e.render())),
    }
}

#[derive(Clone, Copy, Debug)]
enum Op {
    Closed(f64),
    Open(f64),
    /// the walls of the k-th cross's radius out by this
    Cross(usize, f64),
    /// the run's wall out by this
    Wall(f64),
}

fn head(s: String, n: usize) -> String {
    s.chars().take(n).collect()
}

/// Whether `out` is right; else what is wrong.
fn judge(
    before: &AtRestBody<f64>,
    out: &AtRestBody<f64>,
    said: &topo::test_support::SaidOrigins,
    want: f64,
    reach: f64,
) -> Vec<String> {
    let mut bad = Vec::new();
    if let Err(e) = topo::validate_geometric(out, tol()) {
        bad.push(format!("INVALID {}", head(format!("{e:?}"), 200)));
    }
    let got = measure(out);
    if (got - want).abs() > 1e-8 * want.abs() + 6e-3 * tol().eps() {
        bad.push(format!("VOLUME {got} want {want}"));
    }
    match mesh::tessellate(out, 1e-4, tol()) {
        Err(e) => bad.push(format!("NOMESH {}", head(format!("{e:?}"), 200))),
        Ok(m) => {
            if let Err(e) = mesh::validate::check_mesh(&m) {
                bad.push(format!("MESH {}", head(format!("{e:?}"), 200)));
            }
        }
    }
    if let Err(e) = topo::test_support::origins_stand(before, out, said, reach, tol()) {
        bad.push(format!("ORIGINS {}", head(e, 500)));
        if std::env::var("DETAIL").is_ok() {
            for (n, b) in [("before", &**before), ("after", &**out)] {
                for (k, _) in b.edges() {
                    let c = b.edge(k).unwrap().certified().unwrap();
                    let (t0, t1) = c.params();
                    let p = [0.0, 0.5, 1.0].map(|s| {
                        let p = c.carrier().eval(t0 + (t1 - t0) * s);
                        format!("({:.3},{:.3},{:.3})", p.x * 1e3, p.y * 1e3, p.z * 1e3)
                    });
                    let o = said
                        .edges
                        .iter()
                        .find(|r| r.0 == k)
                        .map(|r| format!("{:?}", r.1));
                    println!(
                        "  {n} {k:?} {p:?} {:?} {:?} said {o:?}",
                        b.edge_vertices(k),
                        topo::edge_faces(b, k)
                    );
                }
            }
        }
    }
    bad
}

fn run(name: &str, s: &Spec, op: Op, step: bool) {
    let r = catch_unwind(AssertUnwindSafe(|| run_in(s, op, step)));
    let line = match r {
        Ok(l) => l,
        Err(p) => {
            let m = p
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()));
            format!("PANIC {}", head(m.unwrap_or_default(), 400))
        }
    };
    println!("{name} | {line}");
}

fn run_in(s: &Spec, op: Op, step: bool) -> String {
    let made = match build(s, 0.0, 0.0) {
        Ok(b) => b,
        Err(e) => return format!("nobuild {e}"),
    };
    let body = if step {
        match read_back(&made) {
            Ok(b) => b,
            Err(e) => return format!("noread {}", head(e, 160)),
        }
    } else {
        made.clone()
    };
    let moved_spec = |k: Option<usize>, d: f64| {
        let mut m = s.clone();
        match k {
            Some(k) => m.crosses[k].r += d,
            None => m.big += d,
        }
        m
    };
    let drawn = match op {
        Op::Closed(t) => build(s, t, t),
        Op::Open(t) => build(s, t, 0.0),
        Op::Cross(k, d) => build(&moved_spec(Some(k), d), 0.0, 0.0),
        Op::Wall(d) => build(&moved_spec(None, d), 0.0, 0.0),
    };
    let start = Instant::now();
    let (out, said, reach, base) = match op {
        Op::Closed(t) | Op::Open(t) => {
            let open = if matches!(op, Op::Open(_)) {
                end_faces(&body, s.half)
            } else {
                vec![]
            };
            let got = match topo::test_support::flat(open.clone()) {
                None => topo::shell(&body, t, tol(), WorkAllowance::ONE),
                Some(o) => topo::shell_open(&body, t, &o, tol(), WorkAllowance::ONE),
            };
            match got {
                Ok(o) => {
                    let said = topo::test_support::SaidOrigins::of_shell(&o.naming);
                    (o.body, said, 6.0 * t, measure(&body))
                }
                Err(e) => {
                    let el = start.elapsed().as_secs_f64();
                    let d = drawn.map(|d| {
                        (
                            d.faces().count(),
                            topo::validate_geometric(&d, tol()).is_ok(),
                            d.shells().count(),
                        )
                    });
                    return format!(
                        "REFUSE {el:.1}s {} || {e} || drawn {d:?} of {}",
                        head(short(&format!("{e:?}")), 150),
                        body.faces().count()
                    );
                }
            }
        }
        Op::Cross(..) | Op::Wall(_) => {
            let (from, by) = match op {
                Op::Cross(k, d) => (s.crosses[k].r, if s.crosses[k].hole { -d } else { d }),
                Op::Wall(d) => (s.big, d),
                _ => unreachable!(),
            };
            let faces: Vec<FaceKey> = body
                .faces()
                .map(|(k, _)| k)
                .filter(|k| matches!(body.face_surface(*k), Ok(geom::Surface::Cylinder { radius, .. }) if (radius.get() - from).abs() < 1e-9))
                .collect();
            let mut b: Body<f64> = (*body).clone();
            // The sign convention is by the radius: `wall_moved` in the suite.
            let by = match op {
                Op::Cross(k, d) => {
                    let _ = (k, by);
                    d
                }
                _ => by,
            };
            match topo::replace_faces_offset(&mut b, &faces, by, tol(), WorkAllowance::ONE) {
                Ok(o) => {
                    let said = topo::test_support::SaidOrigins::of_move(&b, &o.moved);
                    (finished("moved", b, tol()), said, 6.0 * by.abs(), 0.0)
                }
                Err(e) => {
                    let el = start.elapsed().as_secs_f64();
                    let d = drawn.map(|d| d.faces().count());
                    return format!(
                        "REFUSE {el:.1}s {} || {e} || drawn {d:?} of {}",
                        head(short(&format!("{e:?}")), 150),
                        body.faces().count()
                    );
                }
            }
        }
    };
    let el = start.elapsed().as_secs_f64();
    let kinds = side::kinds(&said, &body);
    let Ok(drawn) = drawn else {
        return format!("SHELLED-BUT-UNDRAWN {el:.1}s {kinds} {:?}", drawn.err());
    };
    let want = if base == 0.0 {
        measure(&drawn)
    } else {
        base - measure(&drawn)
    };
    let mut bad = judge(&body, &out, &said, want, reach);
    let expect = if base == 0.0 {
        drawn.faces().count()
    } else {
        body.faces().count() + drawn.faces().count()
    };
    let fixed = matches!(op, Op::Open(_));
    if !fixed && out.faces().count() != expect {
        bad.push(format!("FACES {} drawn {expect}", out.faces().count()));
    }
    let word = if bad.is_empty() { "ok" } else { "BAD" };
    let shells = drawn.shells().count();
    format!(
        "{word} {el:.1}s {kinds} drawnshells {shells} {}",
        bad.join(" ;; ")
    )
}

fn short(s: &str) -> String {
    s.split("UnplacedDiag").next().unwrap_or(s).to_string()
}

fn random(rng: &mut test_utils::fuzz::Rng, mode: &str) -> (Spec, Op) {
    let n = 2 + rng.below(6);
    let mut at: Vec<f64> = Vec::new();
    let mut guard = 0;
    while at.len() < n && guard < 1000 {
        guard += 1;
        let a = rng.range(0.0, 360.0);
        let gap = |b: &f64| {
            let d = (a - b).abs();
            d.min(360.0 - d)
        };
        // some gaps close
        if at.iter().all(|b| gap(b) > 9.0) {
            at.push(a);
        }
    }
    at.sort_by(f64::total_cmp);
    if at.len() == 2 && (at[1] - at[0] < 40.0 || at[1] - at[0] > 320.0) {
        at[1] = at[0] + 150.0;
    }
    let count = 1 + rng.below(3);
    let t = rng.range(0.0006, 0.0014);
    let gap = rng.range(0.006, 0.018);
    let same = rng.below(2) == 0;
    let turn0 = rng.range(0.0, 360.0);
    let crosses = (0..count)
        .map(|k| {
            let hole = rng.below(3) != 0;
            C {
                r: rng.range(0.003, 0.0065),
                hole,
                z: (k as f64 - (count - 1) as f64 / 2.0) * gap,
                turn: if same { turn0 } else { rng.range(0.0, 360.0) },
                off: rng.range(-0.002, 0.002),
                spin: rng.range(0.0, 360.0),
                through: rng.below(2) == 0,
                arcs: 1 + rng.below(3),
                tilt: if mode == "lean" {
                    rng.range(-25.0, 25.0)
                } else {
                    0.0
                },
            }
        })
        .collect::<Vec<_>>();
    let op = match mode {
        "open" => Op::Open(t),
        "move" => {
            let d = if rng.below(2) == 0 { t } else { -t };
            if rng.below(3) == 0 {
                Op::Wall(d)
            } else {
                Op::Cross(rng.below(count), d)
            }
        }
        _ => Op::Closed(t),
    };
    {
        let upper = if mode == "joint" {
            let shift = rng.range(0.0, 60.0);
            if rng.below(2) == 0 {
                at.clone()
            } else {
                even(2 + rng.below(4), shift)
            }
        } else {
            vec![]
        };
        (
            Spec {
                big: 0.010,
                half: REACH,
                slope: 0.0,
                at,
                upper,
                crosses,
            },
            op,
        )
    }
}

fn hole(r: f64, z: f64, turn: f64) -> C {
    C {
        r,
        hole: true,
        z,
        turn,
        off: 0.0,
        spin: 0.0,
        through: true,
        arcs: 2,
        tilt: 0.0,
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a[0].as_str() {
        "fuzz" => {
            let (mode, from, n) = (
                a[1].as_str(),
                a[2].parse::<u64>().unwrap(),
                a[3].parse::<u64>().unwrap(),
            );
            let step = a.get(4).is_some_and(|s| s == "step");
            for seed in from..from + n {
                let mut rng =
                    test_utils::fuzz::Rng::from_seed(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
                let (mut s, op) = random(&mut rng, mode);
                // `same`: the holes are drilled in the other order, so that the arenas' keys are others.
                if std::env::var("REV").is_ok() {
                    s.crosses.reverse();
                }
                run(&format!("{mode} {seed}"), &s, op, step);
            }
        }
        "show" => {
            let mut rng = test_utils::fuzz::Rng::from_seed(
                a[2].parse::<u64>()
                    .unwrap()
                    .wrapping_mul(0x9E37_79B9_7F4A_7C15),
            );
            println!("{:#?}", random(&mut rng, &a[1]));
        }
        "named" => named(a.get(1).map_or("", |s| s)),
        "hoof" => hoof(),
        "which" => which(),
        "openhole" => open_holes(),
        "collar" => collars(),
        "wall" => open_walls(),
        _ => panic!("what"),
    }
}

fn named(only: &str) {
    let base = |at: Vec<f64>, crosses| Spec {
        big: 0.010,
        half: REACH,
        slope: 0.0,
        at,
        upper: vec![],
        crosses,
    };
    let mut go = |name: &str, s: Spec, op| {
        if name.contains(only) {
            run(name, &s, op, false);
        }
    };
    // holes on several cuts at once; a cut that meets two holes, one parted between
    go(
        "a cut meets two holes",
        base(
            even(4, 45.0),
            vec![hole(0.006, -0.009, 0.0), hole(0.006, 0.009, 0.0)],
        ),
        Op::Closed(0.001),
    );
    go(
        "cross holes on every cut",
        base(
            even(4, 45.0),
            vec![hole(0.0062, -0.010, 0.0), hole(0.0062, 0.010, 90.0)],
        ),
        Op::Closed(0.001),
    );
    go(
        "unlike arcs",
        base(vec![-44.0, 41.0, 60.0, 200.0], vec![hole(0.006, 0.0, 0.0)]),
        Op::Closed(0.001),
    );
    go(
        "narrow strip beside hole",
        base(vec![-38.0, 38.0, 48.0, 180.0], vec![hole(0.006, 0.0, 0.0)]),
        Op::Closed(0.001),
    );
    // a cut that comes to run at the hole's extreme: sin a = 7/9
    let edge = (7.0f64 / 9.0).asin().to_degrees();
    for d in [-1e-3, -1e-5, 0.0, 1e-5, 1e-3] {
        go(
            &format!("cut on the moved edge {d}"),
            base(
                vec![-edge - d, edge + d, 180.0],
                vec![hole(0.006, 0.0, 0.0)],
            ),
            Op::Closed(0.001),
        );
    }
    // leaning hole
    let mut l = hole(0.005, 0.0, 0.0);
    l.tilt = 25.0;
    go(
        "leaning hole on four",
        base(even(4, 38.0), vec![l.clone()]),
        Op::Closed(0.001),
    );
    go(
        "leaning hole on six",
        base(even(6, 33.0), vec![l]),
        Op::Closed(0.001),
    );
    // tube: the wall is thinner than two thicknesses
    let bore = |r| {
        let mut c = hole(r, 0.0, 0.0);
        c.tilt = 90.0;
        c
    };
    go(
        "thin tube",
        base(even(2, 20.0), vec![bore(0.0085)]),
        Op::Closed(0.001),
    );
    go(
        "thin tube four",
        base(even(4, 20.0), vec![bore(0.0085)]),
        Op::Closed(0.001),
    );
    // cut count cost
    for n in [6, 12, 24] {
        go(
            &format!("cost {n} arcs"),
            base(even(n, 45.0), vec![hole(0.006, 0.0, 0.0)]),
            Op::Closed(0.001),
        );
    }
}

fn hoof() {
    let still = Vec3::new(0.0, 0.0, 0.0);
    for (at, n) in [
        (vec![100.0, 220.0, 340.0], "3"),
        (vec![20.0, 100.0, 220.0], "3b"),
        (vec![0.0, 60.0, 90.0, 180.0, 270.0], "5"),
    ] {
        for off in [0.0, 0.003] {
            for step in [false, true] {
                let rod = finished("rod", rod_at(0.010, (0.0, 0.030), &at), tol());
                // keeps z < x + off... an oblique plane that runs off the lower end
                let plane = topo::test_support::split_plane(
                    Point3::new(-off, 0.0, 0.0),
                    Vec3::new(-1.0, 0.0, 1.0),
                    tol(),
                );
                let cut = topo::split(&rod, &plane, tol());
                let Ok(cut) = cut else {
                    println!("hoof {n} {off}: {:?}", cut.err());
                    continue;
                };
                for (side, part) in [("above", &cut.above), ("below", &cut.below)] {
                    let topo::SplitPart::Body(b) = part else {
                        println!("hoof {n} {off} {side}: no body");
                        continue;
                    };
                    let b: AtRestBody<f64> = b.clone();
                    let b = if step {
                        match read_back(&b) {
                            Ok(b) => b,
                            Err(e) => {
                                println!("hoof {n} {side}: {}", head(e, 200));
                                continue;
                            }
                        }
                    } else {
                        b
                    };
                    for t in [0.0005, 0.001, 0.002, 0.003] {
                        let r = topo::shell(&b, t, tol(), WorkAllowance::ONE);
                        let say = match &r {
                            Ok(o) => {
                                let said = topo::test_support::SaidOrigins::of_shell(&o.naming);
                                let st = topo::test_support::origins_stand(
                                    &b,
                                    &o.body,
                                    &said,
                                    8.0 * t,
                                    tol(),
                                );
                                format!(
                                    "shells {} vol {} {st:?}",
                                    side::kinds(&said, &b),
                                    measure(&o.body)
                                )
                            }
                            Err(e) => format!("REFUSE {} || {e}", head(format!("{e:?}"), 160)),
                        };
                        println!(
                            "hoof {n} off {off} {side} step {step} t {t} faces {}: {say}",
                            b.faces().count()
                        );
                    }
                }
            }
        }
    }
    let _ = still;
}

/// Opens faces of the round wall itself.
fn open_walls() {
    let base = |at: Vec<f64>, crosses| Spec {
        big: 0.010,
        half: REACH,
        slope: 0.0,
        at,
        upper: vec![],
        crosses,
    };
    let t = 0.001;
    let mut br = hole(0.0053, 0.0, 0.0);
    br.hole = false;
    br.through = false;
    for (name, s) in [
        ("plain", base(even(4, 45.0), vec![hole(0.004, 0.0, 0.0)])),
        ("parted", base(even(4, 45.0), vec![hole(0.006, 0.0, 0.0)])),
        ("joined", base(even(6, 30.0), vec![br])),
        (
            "used up",
            base(
                even(2, 30.0),
                vec![hole(0.006, -0.005, 0.0), hole(0.006, 0.005, 0.0)],
            ),
        ),
    ] {
        let body = build(&s, 0.0, 0.0).unwrap();
        let wall: Vec<FaceKey> = body.faces().map(|(f, _)| f)
            .filter(|f| matches!(body.face_surface(*f), Ok(geom::Surface::Cylinder { radius, .. }) if (radius.get() - s.big).abs() < 1e-9))
            .collect();
        let mut sets: Vec<Vec<FaceKey>> = vec![wall.clone()];
        sets.extend(wall.iter().map(|f| vec![*f]));
        for set in sets {
            let r = catch_unwind(AssertUnwindSafe(|| {
                let o = topo::test_support::flat(set.clone()).unwrap();
                match topo::shell_open(&body, t, &o, tol(), WorkAllowance::ONE) {
                    Ok(o) => {
                        let said = topo::test_support::SaidOrigins::of_shell(&o.naming);
                        let st = topo::test_support::origins_stand(
                            &body,
                            &o.body,
                            &said,
                            6.0 * t,
                            tol(),
                        );
                        format!(
                            "shells vol {} of {} valid {:?} faces {} rims {} {} stand {}",
                            measure(&o.body),
                            measure(&body),
                            topo::validate_geometric(&o.body, tol()).is_ok(),
                            o.body.faces().count(),
                            o.naming.rims.len(),
                            side::kinds(&said, &body),
                            head(format!("{st:?}"), 200)
                        )
                    }
                    Err(e) => format!("REFUSE {} || {e}", head(format!("{e:?}"), 200)),
                }
            }));
            let r = r.unwrap_or_else(|p| format!("PANIC {:?}", p.downcast_ref::<String>()));
            println!("wall {name} open {}/{} {set:?}: {r}", set.len(), wall.len());
        }
    }
}

/// The hoof below an oblique plane, its wall cut along rulings by the public Euler doors.
fn cut_hoof(at: &[f64]) -> Result<AtRestBody<f64>, String> {
    use topo::construction::Construct;
    let rod = finished(
        "rod",
        rod_at(0.010, (0.0, 0.030), &[100.0, 220.0, 340.0]),
        tol(),
    );
    let plane = topo::test_support::split_plane(
        Point3::new(-0.003, 0.0, 0.0),
        Vec3::new(-1.0, 0.0, 1.0),
        tol(),
    );
    let cut = topo::split(&rod, &plane, tol()).map_err(|e| format!("{e:?}"))?;
    let topo::SplitPart::Body(b) = cut.below else {
        return Err("no body".into());
    };
    let mut body: Body<f64> = (*b).clone();
    for a in at {
        let a = a.to_radians();
        let (x, y) = (0.010 * a.cos(), 0.010 * a.sin());
        let ends = [Point3::new(x, y, 0.0), Point3::new(x, y, x + 0.003)];
        let mut made = Vec::new();
        for p in ends {
            let mut hit = None;
            for (e, _) in body.edges() {
                let c = body.edge(e).unwrap().certified().unwrap();
                if matches!(c.carrier(), geom::Curve3::Line(_)) {
                    continue;
                }
                let (t0, t1) = c.params();
                // nearest parameter by bisection of the coarse minimum
                let f = |t: f64| c.carrier().eval(t).distance(p);
                let n = 2000;
                let k = (0..=n)
                    .min_by(|i, j| {
                        f(t0 + (t1 - t0) * *i as f64 / n as f64)
                            .total_cmp(&f(t0 + (t1 - t0) * *j as f64 / n as f64))
                    })
                    .unwrap();
                let h = (t1 - t0) / n as f64;
                let (mut lo, mut hi) = (t0 + h * (k as f64 - 1.0), t0 + h * (k as f64 + 1.0));
                for _ in 0..200 {
                    let (m, w) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                    if f(m) < f(w) { hi = w } else { lo = m }
                }
                let t = (lo + hi) / 2.0;
                if f(t) < 1e-9 && t > t0 && t < t1 {
                    hit = Some((e, t));
                }
            }
            let (e, t) = hit.ok_or("no edge at the end")?;
            made.push(
                body.split_edge(e, t, tol())
                    .map_err(|e| format!("split {e:?}"))?
                    .vertex,
            );
        }
        let on_cyl = |b: &Body<f64>, f: FaceKey| {
            matches!(b.face_surface(f), Ok(geom::Surface::Cylinder { .. }))
        };
        let halves = |b: &Body<f64>, v| -> Vec<(FaceKey, topo::HalfEdgeKey)> {
            let mut out = Vec::new();
            for (f, d) in b.faces() {
                if !on_cyl(b, f) {
                    continue;
                }
                let topo::LoopBoundary::Cycle { first } = b.get_loop(d.outer).unwrap().boundary
                else {
                    continue;
                };
                for he in b.loop_cycle(first).unwrap() {
                    if b.get_half_edge(he).unwrap().start == v {
                        out.push((f, he));
                    }
                }
            }
            out
        };
        let (h1, h2) = (halves(&body, made[0]), halves(&body, made[1]));
        let (face, he1) = h1[0];
        let he2 = h2.iter().find(|h| h.0 == face).ok_or("not on one face")?.1;
        let surface = body.get_face(face).unwrap().surface;
        let at = |v| body.vertex_points().find(|(k, _)| *k == v).unwrap().1;
        let (p1, p2) = (at(made[0]), at(made[1]));
        body.mef(
            topo::construction::MefSite::Chords { he1, he2 },
            geom_brep::EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::chart(surface),
                carrier: geom_brep::StatedCurve::new(geom::Curve3::line(
                    p1,
                    geom::stated_direction((p2 - p1) / (p2 - p1).norm()),
                )),
                param_start: 0.0,
                param_end: (p2 - p1).norm(),
            },
            topo::construction::FaceSurface::Inherit,
            tol(),
        )
        .map_err(|e| format!("mef {e:?}"))?;
    }
    topo::mint_pcurves(&mut body, tol()).map_err(|e| format!("rows {e:?}"))?;
    if std::env::var("OFFSET").is_ok() {
        // An offset door takes a body that nobody finished: its lid down, or its floor up.
        let flat: Vec<FaceKey> = body
            .faces()
            .map(|(f, _)| f)
            .filter(|f| matches!(body.face_surface(*f), Ok(geom::Surface::Plane { .. })))
            .collect();
        for f in flat {
            for d in [-0.0015, -0.0006, 0.0006] {
                let mut b = body.clone();
                let r = topo::replace_faces_offset(&mut b, &[f], d, tol(), WorkAllowance::ONE);
                let say = match &r {
                    Ok(o) => {
                        let said = topo::test_support::SaidOrigins::of_move(&b, &o.moved);
                        format!(
                            "moves; {:?} faces of {} {:?}",
                            b.faces().count(),
                            body.faces().count(),
                            topo::test_support::origins_stand(&body, &b, &said, 0.012, tol())
                        )
                    }
                    Err(e) => format!("REFUSE {} || {e}", head(format!("{e:?}"), 160)),
                };
                println!("  offset, cut at {at:?}, {f:?} by {d}: {say}");
            }
        }
    }
    topo::finish(topo::Built::of(body), tol()).map_err(|e| format!("finish {e:?}"))
}

fn which() {
    for at in [
        vec![100.0],
        vec![0.0],
        vec![60.0],
        vec![100.0, 0.0],
        vec![100.0, 98.0],
        vec![100.0, -100.0],
        vec![100.0, 90.0, 0.0],
    ] {
        let b = match cut_hoof(&at) {
            Ok(b) => b,
            Err(e) => {
                println!("which {at:?}: {}", head(e, 300));
                continue;
            }
        };
        for step in [false, true] {
            let b = if step {
                match read_back(&b) {
                    Ok(b) => b,
                    Err(e) => {
                        println!("which {at:?} read: {}", head(e, 200));
                        continue;
                    }
                }
            } else {
                b.clone()
            };
            for t in [0.0002, 0.0005, 0.001] {
                let plain = cut_hoof(&[]).unwrap();
                let want = topo::shell(&plain, t, tol(), WorkAllowance::ONE)
                    .map(|o| measure(&o.body))
                    .map_err(|e| format!("{e:?}"));
                let say = match topo::shell(&b, t, tol(), WorkAllowance::ONE) {
                    Ok(o) => {
                        let said = topo::test_support::SaidOrigins::of_shell(&o.naming);
                        format!(
                            "shells {} vol {} want {want:?} {:?}",
                            side::kinds(&said, &b),
                            measure(&o.body),
                            topo::test_support::origins_stand(&b, &o.body, &said, 8.0 * t, tol())
                        )
                    }
                    Err(e) => format!("REFUSE {} || {e}", head(format!("{e:?}"), 160)),
                };
                println!(
                    "which {at:?} step {step} t {t} faces {}: {say}",
                    b.faces().count()
                );
            }
        }
    }
}

/// Opens the wall of a hole, of which the inset leaves other faces of the walls.
fn open_holes() {
    let base = |at: Vec<f64>, crosses| Spec {
        big: 0.010,
        half: REACH,
        slope: 0.0,
        at,
        upper: vec![],
        crosses,
    };
    let t = 0.001;
    let mut four = hole(0.006, 0.0, 0.0);
    four.arcs = 4;
    four.spin = 20.0;
    let mut second = hole(0.004, 0.0, 90.0);
    second.r = 0.0045;
    for (name, s, r) in [
        (
            "small",
            base(even(4, 38.0), vec![hole(0.006, 0.0, 0.0)]),
            0.006,
        ),
        ("parted", base(even(4, 45.0), vec![four.clone()]), 0.006),
        (
            "crossed four arcs",
            base(even(4, 45.0), vec![four, second.clone()]),
            0.006,
        ),
        (
            "crossed, second",
            base(even(4, 45.0), vec![hole(0.006, 0.0, 0.0), second]),
            0.0045,
        ),
        (
            "used up",
            base(
                even(2, 30.0),
                vec![hole(0.006, -0.005, 0.0), hole(0.0061, 0.005, 0.0)],
            ),
            0.0061,
        ),
    ] {
        let r = catch_unwind(AssertUnwindSafe(|| {
            let body = build(&s, 0.0, 0.0).unwrap();
            let wall: Vec<FaceKey> = body.faces().map(|(f, _)| f)
                .filter(|f| matches!(body.face_surface(*f), Ok(geom::Surface::Cylinder { radius, .. }) if (radius.get() - r).abs() < 1e-9))
                .collect();
            let o = topo::test_support::flat(wall.clone()).unwrap();
            match topo::shell_open(&body, t, &o, tol(), WorkAllowance::ONE) {
                Ok(o) => {
                    let said = topo::test_support::SaidOrigins::of_shell(&o.naming);
                    let st =
                        topo::test_support::origins_stand(&body, &o.body, &said, 6.0 * t, tol());
                    // the cavity: every other wall in, this hole's wall where it stands
                    let mut d = s.clone();
                    for c in d.crosses.iter_mut() {
                        if (c.r - r).abs() < 1e-9 {
                            c.r -= t;
                        }
                    }
                    let want = build(&d, t, t).map(|d| measure(&body) - measure(&d));
                    format!(
                        "shells vol {} want {want:?} valid {:?} meshes {:?} faces {} {} stand {}",
                        measure(&o.body),
                        topo::validate_geometric(&o.body, tol()).is_ok(),
                        mesh::tessellate(&o.body, 1e-4, tol())
                            .map(|m| mesh::validate::check_mesh(&m).is_ok())
                            .is_ok(),
                        o.body.faces().count(),
                        side::kinds(&said, &body),
                        head(format!("{st:?}"), 300)
                    )
                }
                Err(e) => format!("REFUSE {} || {e}", head(format!("{e:?}"), 300)),
            }
        }));
        let r = r.unwrap_or_else(|p| format!("PANIC {:?}", p.downcast_ref::<String>()));
        println!("openhole {name}: {r}");
    }
}

/// Round walls that the inset leaves no height, their cuts and all.
fn collars() {
    let one = |r| match r {
        Ok(BooleanResult::Body(b)) => Ok::<AtRestBody<f64>, String>(b.body),
        Ok(_) => Err("not one".into()),
        Err(e) => Err(head(format!("{e:?}"), 200)),
    };
    let rod = |r: f64, z: (f64, f64), at: &[f64]| finished("rod", rod_at(r, z, at), tol());
    let mut all: Vec<(String, Result<AtRestBody<f64>, String>)> = Vec::new();
    for n in [1usize, 2, 4] {
        for h in [0.0015, 0.0019] {
            let run = rod(0.010, (-0.02, 0.02), &even(2, 10.0));
            let ring = rod(0.013, (0.0, h), &even(n, 35.0));
            all.push((
                format!("collar {n} arcs {h}"),
                one(topo::union(&run, &ring, tol())),
            ));
            all.push((
                format!("disc {n} arcs {h}"),
                Ok(rod(0.010, (0.0, h), &even(n, 35.0))),
            ));
            let groove = topo::subtract(
                &rod(0.013, (0.0, h), &even(n, 35.0)),
                &rod(0.010, (-0.01, 0.01), &even(2, 10.0)),
                tol(),
            );
            if let Ok(g) = one(groove) {
                all.push((format!("washer {n} arcs {h}"), Ok(g)));
            }
            // a pocket ring cut into a fat rod leaves a thin fin
            let fat = rod(0.013, (-0.02, 0.02), &even(n, 35.0));
            let cutter = |z0: f64, z1: f64| {
                one(topo::subtract(
                    &rod(0.02, (z0, z1), &even(2, 0.0)),
                    &rod(0.010, (-0.03, 0.03), &even(2, 10.0)),
                    tol(),
                ))
            };
            if let (Ok(a), Ok(b)) = (cutter(h, 0.012), cutter(-0.012, 0.0)) {
                let f = one(topo::subtract(&fat, &a, tol()))
                    .and_then(|f| one(topo::subtract(&f, &b, tol())));
                all.push((format!("fin {n} arcs {h}"), f));
            }
        }
    }
    // a narrow flat on a rod drawn in arcs, its cut beside it
    for n in [2usize, 4, 6] {
        let run = rod(0.010, (-0.02, 0.02), &even(n, 0.0));
        let flat = finished(
            "box",
            prism_at(
                vec![
                    (Point2::new(0.00995, -0.02), 0.0),
                    (Point2::new(0.02, -0.02), 0.0),
                    (Point2::new(0.02, 0.02), 0.0),
                    (Point2::new(0.00995, 0.02), 0.0),
                ],
                -0.01,
                0.0015,
                tol(),
            ),
            tol(),
        );
        all.push((
            format!("notch in {n} arcs"),
            one(topo::subtract(&run, &flat, tol())),
        ));
        let slot = finished(
            "box",
            prism_at(
                vec![
                    (Point2::new(0.007, -0.0008), 0.0),
                    (Point2::new(0.02, -0.0008), 0.0),
                    (Point2::new(0.02, 0.0008), 0.0),
                    (Point2::new(0.007, 0.0008), 0.0),
                ],
                -0.01,
                0.0015,
                tol(),
            ),
            tol(),
        );
        all.push((
            format!("key in {n} arcs"),
            one(topo::subtract(&run, &slot, tol())),
        ));
        let rib = finished(
            "box",
            prism_at(
                vec![
                    (Point2::new(0.0, -0.0008), 0.0),
                    (Point2::new(0.02, -0.0008), 0.0),
                    (Point2::new(0.02, 0.0008), 0.0),
                    (Point2::new(0.0, 0.0008), 0.0),
                ],
                -0.01,
                0.01,
                tol(),
            ),
            tol(),
        );
        all.push((
            format!("rib on {n} arcs"),
            one(topo::union(&run, &rib, tol())),
        ));
    }
    for (name, b) in all {
        let b = match b {
            Ok(b) => b,
            Err(e) => {
                println!("{name}: nobuild {e}");
                continue;
            }
        };
        let r = catch_unwind(AssertUnwindSafe(|| {
            let start = Instant::now();
            let r = topo::shell(&b, 0.001, tol(), WorkAllowance::ONE);
            let el = start.elapsed().as_secs_f64();
            match r {
                Ok(o) => {
                    let said = topo::test_support::SaidOrigins::of_shell(&o.naming);
                    format!(
                        "{el:.1}s SHELLS vol {} of {} valid {} {}",
                        measure(&o.body),
                        measure(&b),
                        topo::validate_geometric(&o.body, tol()).is_ok(),
                        side::kinds(&said, &b)
                    )
                }
                Err(e) => format!("{el:.1}s REFUSE {} || {e}", head(format!("{e:?}"), 170)),
            }
        }));
        println!(
            "{name}: {}",
            r.unwrap_or_else(|p| format!("PANIC {:?}", p.downcast_ref::<String>()))
        );
    }
}
