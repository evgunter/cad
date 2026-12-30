//! Review probe driver: bodies from a line language on stdin, shelled.
#![allow(warnings, clippy::all)]
use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3, WorkAllowance};
use sweep::test_support::{finished, prism_at};
use topo::{AtRestBody, Body, BooleanResult, FaceKey};

fn outline(r: f64, angles: &[f64]) -> Vec<(Point2<f64>, f64)> {
    let n = angles.len();
    (0..n)
        .map(|k| {
            let a = angles[k].to_radians();
            let mut b = angles[(k + 1) % n].to_radians();
            while b <= a + 1e-12 {
                b += 2.0 * PI;
            }
            (Point2::new(r * a.cos(), r * a.sin()), ((b - a) / 4.0).tan())
        })
        .collect()
}
fn mv(b: &Body<f64>, m: Affine3<f64>, tol: Tol) -> AtRestBody<f64> {
    let m = geom_core::test_support::rigid(&m, tol);
    finished("placed", topo::transform_rigid(b, &m).unwrap(), tol)
}
fn rot(a: Vec3<f64>, d: f64) -> Affine3<f64> {
    Affine3::rotation_about_axis(Point3::origin(), a, d.to_radians())
}
fn nums(s: &str) -> Vec<f64> {
    s.split(',')
        .filter(|s| !s.is_empty())
        .map(|x| x.parse().unwrap())
        .collect()
}

fn build(toks: &[&str], t: f64, tol: Tol) -> Result<AtRestBody<f64>, String> {
    let mut body: Option<AtRestBody<f64>> = None;
    for tok in toks {
        let f: Vec<&str> = tok.split(':').collect();
        let g = |k: usize| -> f64 { f[k].parse().unwrap() };
        let (tool, add) = match f[0] {
            // rod:R:z0:z1:angles
            "rod" => (
                finished(
                    "rod",
                    prism_at(
                        outline(g(1) - t, &nums(f[4])),
                        g(2) + t,
                        g(3) - g(2) - 2.0 * t,
                        tol,
                    ),
                    tol,
                ),
                true,
            ),
            // drod:R:d:z0:z1:angles — a round side cut by the chord of its first and last angle
            "drod" => {
                // chord x = d inset; arcs through angles; the ends of the round side lie on x = d
                let r = g(1) - t;
                let d = g(2) - t;
                let a = (d / r).acos().to_degrees();
                let mut an = vec![a];
                an.extend(nums(f[5]).into_iter().filter(|x| *x > a && *x < 360.0 - a));
                an.push(360.0 - a);
                let mut o = outline(r, &an);
                let l = o.len();
                o[l - 1].1 = 0.0;
                (
                    finished(
                        "drod",
                        prism_at(o, g(3) + t, g(4) - g(3) - 2.0 * t, tol),
                        tol,
                    ),
                    true,
                )
            }
            // +/-:r:z:turn:off:near:far:tilt:angles   along x, tilt about y first
            "+" | "-" => {
                let add = f[0] == "+";
                let (r, n, fa) = if add {
                    (g(1) - t, if g(5) < 0.0 { g(5) + t } else { g(5) }, g(6) - t)
                } else {
                    (g(1) + t, g(5) - t, g(6) + t)
                };
                let rod = prism_at(outline(r, &nums(f[8])), n, fa - n, tol);
                let m = rot(Vec3::unit_z(), g(3))
                    * Affine3::translation(Vec3::new(0.0, g(4), g(2)))
                    * rot(Vec3::unit_y(), 90.0 + g(7));
                (mv(&rod, m, tol), add)
            }
            // bore:r:angles / bore:r:angles:z0 (blind)
            "bore" => {
                let z0 = if f.len() > 3 { g(3) - t } else { -0.2 };
                (
                    finished(
                        "bore",
                        prism_at(outline(g(1) + t, &nums(f[2])), z0, 0.2 - z0, tol),
                        tol,
                    ),
                    false,
                )
            }
            // coaxial void bore closed: cav:r:z0:z1:angles
            "cav" => (
                finished(
                    "cav",
                    prism_at(
                        outline(g(1) + t, &nums(f[4])),
                        g(2) - t,
                        g(3) - g(2) + 2.0 * t,
                        tol,
                    ),
                    tol,
                ),
                false,
            ),
            // flat:turn:d
            "flat" => {
                let d = g(2) - t;
                let v = [(d, -0.2), (0.4, -0.2), (0.4, 0.2), (d, 0.2)]
                    .iter()
                    .map(|&(x, y)| (Point2::new(x, y), 0.0))
                    .collect();
                (
                    mv(&prism_at(v, -0.2, 0.4, tol), rot(Vec3::unit_z(), g(1)), tol),
                    false,
                )
            }
            // box:+|-:turn:x0:x1:y0:y1:z0:z1
            "box" => {
                let add = f[1] == "+";
                let s = if add { t } else { -t };
                let (x0, x1, y0, y1, z0, z1) =
                    (g(3) + s, g(4) - s, g(5) + s, g(6) - s, g(7) + s, g(8) - s);
                let v = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
                    .iter()
                    .map(|&(x, y)| (Point2::new(x, y), 0.0))
                    .collect();
                (
                    mv(
                        &prism_at(v, z0, z1 - z0, tol),
                        rot(Vec3::unit_z(), g(2)),
                        tol,
                    ),
                    add,
                )
            }
            // file:<path of the body>:<path of the same drawn inset>
            "file" => {
                let path = format!(
                    "/root/.local/share/cad-work/review-12183-r2-scratch/{}.step",
                    f[if t == 0.0 { 1 } else { 2 }]
                );
                match step_import::import_step(
                    &std::fs::read_to_string(path).unwrap(),
                    &Default::default(),
                    tol,
                ) {
                    Ok(step_import::StepImport::Solid { body, .. }) => (body, true),
                    Ok(_) => return Err("no solid".into()),
                    Err(e) => return Err(e.render()),
                }
            }
            o => panic!("token {o}"),
        };
        body = Some(match body {
            None => tool,
            Some(b) => {
                let made = if add {
                    topo::union(&b, &tool, tol)
                } else {
                    topo::subtract(&b, &tool, tol)
                };
                match made {
                    Ok(BooleanResult::Body(u)) => u.body,
                    Ok(o) => return Err(format!("{tok}: not one body")),
                    Err(e) => return Err(format!("{tok}: {e:?}").chars().take(300).collect()),
                }
            }
        });
    }
    Ok(body.unwrap())
}
fn vol(b: &AtRestBody<f64>, tol: Tol) -> (f64, f64) {
    let e = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure;
    (e.volume, e.surface_area)
}
fn cells(b: &Body<f64>) -> String {
    let (mut c, mut k) = (0, 0);
    for (f, _) in b.faces() {
        match b.face_surface(f) {
            Ok(geom::Surface::Cylinder { .. }) => c += 1,
            Ok(geom::Surface::Cone(_)) => k += 1,
            _ => {}
        }
    }
    format!(
        "f{} (cyl {c}, cone {k}) e{} v{}",
        b.faces().count(),
        b.edges().count(),
        b.vertices().count()
    )
}
fn describe(b: &Body<f64>, f: FaceKey) -> String {
    let mut lo = [f64::MAX; 3];
    let mut hi = [f64::MIN; 3];
    let Some(_) = b.get_face(f) else {
        return "dead".into();
    };
    for (e, _) in b.edges() {
        if topo::edge_faces(b, e).contains(&f) {
            let c = b.edge(e).unwrap().certified().unwrap();
            let (t0, t1) = c.params();
            for i in 0..=8 {
                let p = c.carrier().eval(t0 + (t1 - t0) * i as f64 / 8.0);
                for (k, x) in [p.x, p.y, p.z].into_iter().enumerate() {
                    lo[k] = lo[k].min(x * 1e3);
                    hi[k] = hi[k].max(x * 1e3);
                }
            }
        }
    }
    format!(
        "[{:.2},{:.2}]x[{:.2},{:.2}]x[{:.2},{:.2}]",
        lo[0], hi[0], lo[1], hi[1], lo[2], hi[2]
    )
}
static OPENF: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
fn main() {
    let tol = Tol::witness();
    println!("eps {}", tol.eps());
    let verbose = std::env::var("V").is_ok();
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let toks: Vec<&str> = line.split_whitespace().collect();
        *OPENF.lock().unwrap() = None;
        let mut t = 0.001;
        let (mut open, mut step, mut again, mut reach) = (0, false, 0.0, 6.0);
        let mut body = Vec::new();
        let mut wall = None;
        let mut file = None;
        for k in &toks[1..] {
            if let Some(v) = k.strip_prefix("t=") {
                t = v.parse().unwrap()
            } else if let Some(v) = k.strip_prefix("open=") {
                open = v.parse().unwrap()
            } else if let Some(v) = k.strip_prefix("reach=") {
                reach = v.parse().unwrap()
            } else if let Some(v) = k.strip_prefix("wall=") {
                let (r, by) = v.split_once(':').unwrap();
                wall = Some((r.parse::<f64>().unwrap(), by.parse::<f64>().unwrap()))
            } else if let Some(v) = k.strip_prefix("file=") {
                file = Some(v.to_string())
            } else if let Some(v) = k.strip_prefix("openf=") {
                *OPENF.lock().unwrap() = Some(v.to_string());
            } else if *k == "step" {
                step = true
            } else if let Some(v) = k.strip_prefix("again=") {
                again = v.parse().unwrap()
            } else {
                body.push(*k)
            }
        }
        let run = std::panic::catch_unwind(|| {
            let mut b = if let Some(f) = &file {
                match step_import::import_step(&std::fs::read_to_string(f).unwrap(), &Default::default(), tol) { Ok(step_import::StepImport::Solid { body, .. }) => body, Ok(_) => return "NOIMPORT".into(), Err(e) => return format!("NOIMPORT {}", e.render()) }
            } else { match build(&body, 0.0, tol) { Ok(b) => b, Err(e) => return format!("NOBUILD {e}") } };
            if step {
                let text = step_export::step_string(&b, &step_export::StepOptions::default(), tol).unwrap();
                if let Ok(p) = std::env::var("DUMP") { std::fs::write(p, &text).unwrap(); }
                b = match step_import::import_step(&text, &Default::default(), tol) { Ok(step_import::StepImport::Solid { body, .. }) => body, Ok(_) => return "NOIMPORT".into(), Err(e) => return format!("NOIMPORT {}", e.render()) };
            }
            if let Some((r, by)) = wall {
                let mut m: Body<f64> = (*b).clone();
                let faces: Vec<FaceKey> = m.faces().map(|(k, _)| k).filter(|k| matches!(m.face_surface(*k), Ok(geom::Surface::Cylinder { radius, .. }) if (radius.get() - r).abs() < 1e-9)).collect();
                let v0 = vol(&b, tol).0;
                return match topo::replace_faces_offset(&mut m, &faces, by, tol, WorkAllowance::ONE) {
                    Err(e) => format!("in {} REFUSED {} || {}", cells(&b), e.to_string().chars().take(420).collect::<String>(), format!("{e:?}").chars().take(200).collect::<String>()),
                    Ok(out) => { let said = topo::test_support::SaidOrigins::of_move(&m, &out.moved); let mut s = format!("in {} vol {v0:.12e} MOVED {} ", cells(&b), cells(&m)); s += &format!("origins {:?} ", topo::test_support::origins_stand(&b, &m, &said, reach * by.abs(), tol));
                        s += &format!("other {:?} dense {:?} ", said.other_faces(&b), topo::test_support::dense(&b, &m, &said, tol));
                        let fin = finished("moved", m, tol); s += &format!("{:?} vol {:.12e} mesh {:?}", topo::validate_geometric(&fin, tol).is_ok(), vol(&fin, tol).0, mesh::tessellate(&fin, 1e-4, tol).map(|m| mesh::validate::check_mesh(&m).is_ok()).ok()); s }
                };
            }
            check(b, t, open, again, reach, &body, tol, verbose)
        }).unwrap_or_else(|e| format!("PANIC {}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default().chars().take(600).collect::<String>()));
        println!("{} :: {run}", toks[0]);
    }
}
fn check(
    b: AtRestBody<f64>,
    t: f64,
    open: usize,
    again: f64,
    reach: f64,
    spec: &[&str],
    tol: Tol,
    verbose: bool,
) -> String {
    let start = std::time::Instant::now();
    let mut ends: Vec<FaceKey> = b.faces().filter(|(f, _)| matches!(b.face_surface(*f), Ok(geom::Surface::Plane { frame, .. }) if frame.axis().z.abs() > 0.99)).map(|(f, _)| f).collect();
    ends.truncate(open);
    if let Some(v) = OPENF.lock().unwrap().clone() {
        let all: Vec<FaceKey> = b.faces().map(|(f, _)| f).collect();
        if v == "list" {
            return all
                .iter()
                .enumerate()
                .map(|(i, f)| format!("\n  {i} {}", describe(&b, *f)))
                .collect();
        }
        ends = v
            .split(',')
            .map(|k| all[k.parse::<usize>().unwrap()])
            .collect();
    }
    let open = ends.len();
    let shelled = match topo::test_support::flat(ends) {
        None => topo::shell(&b, t, tol, WorkAllowance::ONE),
        Some(o) => topo::shell_open(&b, t, &o, tol, WorkAllowance::ONE),
    };
    let secs = start.elapsed().as_secs_f64();
    let mut out = format!("{secs:.1}s in {} ", cells(&b));
    let sh = match shelled {
        Ok(s) => s,
        Err(e) => {
            return format!(
                "{out} REFUSED {} || {}",
                e.to_string().chars().take(420).collect::<String>(),
                format!("{e:?}").chars().take(260).collect::<String>()
            );
        }
    };
    out += &format!("SHELLS {} ", cells(&sh.body));
    if let Err(e) = topo::validate_geometric(&sh.body, tol) {
        out += &format!("INVALID {e:?} ");
    }
    let (v, a) = vol(&sh.body, tol);
    if open == 0 && !spec.is_empty() {
        match build(spec, t, tol) {
            Ok(inner) => {
                let want = vol(&b, tol).0 - vol(&inner, tol).0;
                let rel = (v - want).abs() / want;
                out += &format!(
                    "vol {} ({rel:.1e}) ",
                    if rel < 1e-9 + 6e-3 * tol.eps() / want * 3.0 {
                        "ok"
                    } else {
                        "WRONGVOL"
                    }
                );
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let m = mesh::tessellate(&sh.body, 1e-4, tol).map_err(|e| format!("{e:?}"))?;
                    mesh::validate::check_mesh(&m).map_err(|e| format!("{e:?}"))?;
                    mesh::validate::check_volume(&m, want, a, 1e-4).map_err(|e| format!("{e:?}"))
                })) {
                    Ok(Ok(_)) => out += "mesh ok ",
                    o => out += &format!("MESHBAD {o:?} "),
                }
            }
            Err(e) => out += &format!("noref vol {v:.15e} {e} "),
        }
    } else {
        let m =
            mesh::tessellate(&sh.body, 1e-4, tol).map(|m| mesh::validate::check_mesh(&m).is_ok());
        out += &format!("mesh {:?} ", m.ok());
    }
    let said = topo::test_support::SaidOrigins::of_shell(&sh.naming);
    match topo::test_support::origins_stand(&b, &sh.body, &said, reach * t, tol) {
        Ok(()) => out += "origins ok ",
        Err(e) => out += &format!("ORIGINS {e} "),
    }
    /*NEW*/
    {
        out += &format!("other {:?} ", said.other_faces(&b));
        let d = topo::test_support::dense(&b, &sh.body, &said, tol);
        if !d.is_empty() {
            out += &format!("DENSE {d:?} ");
        }
    }
    /*NEW*/
    if verbose {
        out += "\n";
        for (f, o) in &said.faces {
            out += &format!(
                "   {f:?} {} is {o:?}: {}\n",
                describe(&sh.body, *f),
                o.faces()
                    .iter()
                    .map(|&f| describe(&b, f))
                    .collect::<Vec<_>>()
                    .join(" ; ")
            );
        }
    }
    if again > 0.0 {
        out += &match topo::shell(&sh.body, again, tol, WorkAllowance::ONE) {
            Ok(s2) => {
                let ok = topo::validate_geometric(&s2.body, tol);
                let said = topo::test_support::SaidOrigins::of_shell(&s2.naming);
                format!(
                    "AGAIN shells {} vol {:.12e} of {:.12e} {ok:?} origins {:?} dense {:?}",
                    cells(&s2.body),
                    vol(&s2.body, tol).0,
                    v,
                    topo::test_support::origins_stand(
                        &sh.body,
                        &s2.body,
                        &said,
                        reach * again,
                        tol
                    ),
                    /*NEW*/ topo::test_support::dense(&sh.body, &s2.body, &said, tol)
                )
            }
            Err(e) => format!(
                "AGAIN refused {}",
                e.to_string().chars().take(300).collect::<String>()
            ),
        };
    }
    out
}
