//! The operations, with the gate and (REVIEW_NO_GATE=1) without it.
use geom::{NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Affine3, Band, Point2, Point3, RigidMotion, Tol, Vec3};
use profile::SketchPlane;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;
use step_import::{StepImport, import_step};
use sweep::test_support::{brick, finished, stacked_at};
use topo::{AtRestBody, BooleanError, BooleanResult};

pub type Solid = AtRestBody<f64>;
pub type Op = fn(&Solid, &Solid, Tol) -> Result<BooleanResult<f64>, BooleanError>;
pub fn tol() -> Tol {
    Tol::witness()
}
pub fn vol(b: &Solid) -> f64 {
    b.measure(topo::test_support::pinned_resolution::<f64>(tol()))
        .map(|m| m.enclosure.volume)
        .unwrap_or(f64::NAN)
}
pub fn boxed(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Solid {
    finished("a brick", brick::<f64>(x, y, z, tol()), tol())
}
pub fn say(r: &Result<BooleanResult<f64>, BooleanError>) -> String {
    match r {
        Ok(BooleanResult::Body(b)) => format!(
            "body {:.10} faces {} tier3 {:?}",
            vol(&b.body),
            b.body.faces().count(),
            topo::validate_geometric(&b.body, tol()).is_ok()
        ),
        Ok(BooleanResult::Empty) => "empty".into(),
        Err(e) => format!(
            "REFUSED {}",
            format!("{e:?}").chars().take(170).collect::<String>()
        ),
    }
}
fn body(r: Result<BooleanResult<f64>, BooleanError>) -> Option<Solid> {
    match r {
        Ok(BooleanResult::Body(b)) => Some(b.body),
        _ => None,
    }
}
pub fn run(name: &str, op: Op, a: &Solid, b: &Solid) -> Option<Solid> {
    let t = Instant::now();
    let r = catch_unwind(AssertUnwindSafe(|| op(a, b, tol())));
    match r {
        Ok(r) => {
            println!(
                "RES {name}: {} [{:.1}s]",
                say(&r),
                t.elapsed().as_secs_f64()
            );
            body(r)
        }
        Err(_) => {
            println!("RES {name}: PANIC");
            None
        }
    }
}
fn only() -> String {
    std::env::var("ONLY").unwrap_or_default()
}

/// `b` cut by `tool` and united again, and its pocket in a block filled again.
fn there_and_back(name: &str, b: &Solid, tool: &Solid) {
    if !name.contains(&only()) {
        return;
    }
    println!(
        "RES {name}: whole {:.10} faces {}",
        vol(b),
        b.faces().count()
    );
    let (l, r) = (
        run(&format!("{name}: less"), topo::subtract, b, tool),
        run(&format!("{name}: common"), topo::intersect, b, tool),
    );
    if let (Some(l), Some(r)) = (l, r) {
        run(&format!("{name}: union l r"), topo::union, &l, &r);
        run(&format!("{name}: union r l"), topo::union, &r, &l);
        run(&format!("{name}: common l r"), topo::intersect, &l, &r);
        run(&format!("{name}: l less r"), topo::subtract, &l, &r);
        run(&format!("{name}: whole and l"), topo::union, b, &l);
        let (l, r) = (turn(&l), turn(&r));
        run(&format!("{name}: TURNED union l r"), topo::union, &l, &r);
        run(&format!("{name}: TURNED l less r"), topo::subtract, &l, &r);
    }
}

// ---- lofts ----
pub fn loft(
    name: &str,
    sections: Vec<Vec<((f64, f64), f64)>>,
    places: &[SketchPlane<f64>],
    degree: usize,
) -> Option<Solid> {
    let s: Vec<_> = sections
        .iter()
        .map(|c| {
            vec![profile::test_support::bulge_loop(
                c.iter()
                    .map(|&((x, y), b)| (Point2::new(x, y), b))
                    .collect(),
            )]
        })
        .collect();
    match sweep::loft_body::<f64>(&s, places, &sweep::LoftMatch::InOrder, degree, tol()) {
        Ok(b) => Some(b.body),
        Err(e) => {
            println!(
                "RES {name}: loft refused {}",
                format!("{e:?}").chars().take(200).collect::<String>()
            );
            None
        }
    }
}
pub fn square(w: f64, h: f64, turn: f64, at: (f64, f64), bulge: f64) -> Vec<((f64, f64), f64)> {
    [(-w, -h), (w, -h), (w, h), (-w, h)]
        .iter()
        .map(|&(x, y)| {
            (
                (
                    at.0 + x * turn.cos() - y * turn.sin(),
                    at.1 + x * turn.sin() + y * turn.cos(),
                ),
                bulge,
            )
        })
        .collect()
}
#[test]
fn everyday_lofts() {
    let q = std::f64::consts::FRAC_PI_4;
    let mut all: Vec<(String, Option<Solid>, Solid)> = vec![];
    let wide = |z: (f64, f64)| boxed((-9.0, 9.0), (-9.0, 9.0), z);
    // Barrel, waist, round to square, twist, thin, long, swaying, S.
    all.push((
        "barrel".into(),
        loft(
            "barrel",
            vec![
                square(1., 1., 0., (0., 0.), 0.),
                square(1.2, 1.2, 0., (0., 0.), 0.),
                square(1., 1., 0., (0., 0.), 0.),
            ],
            &stacked_at(&[0., 1., 2.]),
            2,
        ),
        wide((0.6, 1.3)),
    ));
    all.push((
        "bulged".into(),
        loft(
            "bulged",
            vec![
                square(1., 1., 0., (0., 0.), 0.1),
                square(1.2, 1.2, 0., (0., 0.), 0.2),
                square(1., 1., 0., (0., 0.), 0.1),
            ],
            &stacked_at(&[0., 1., 2.]),
            2,
        ),
        wide((0.6, 1.3)),
    ));
    all.push((
        "round".into(),
        loft(
            "round",
            vec![
                square(1., 1., 0., (0., 0.), 0.41421356237309503),
                square(1.2, 1.2, 0., (0., 0.), 0.41421356237309503),
                square(1., 1., 0., (0., 0.), 0.41421356237309503),
            ],
            &stacked_at(&[0., 1., 2.]),
            2,
        ),
        wide((0.6, 1.3)),
    ));
    for (n, turn) in [(5usize, 1.57), (9, 6.28)] {
        let s = (0..n)
            .map(|i| square(1., 1., turn * i as f64 / (n - 1) as f64, (0., 0.), 0.))
            .collect();
        let z: Vec<f64> = (0..n).map(|i| i as f64).collect();
        all.push((
            format!("twist {turn}"),
            loft("twist", s, &stacked_at(&z), 3),
            wide((1.3, 2.6)),
        ));
    }
    {
        let s = (0..9)
            .map(|i| square(0.02, 1.0, 0.0, (0.3 * (i as f64).sin(), 0.), 0.))
            .collect();
        let z: Vec<f64> = (0..9).map(|i| i as f64).collect();
        all.push((
            "thin blade".into(),
            loft("thin", s, &stacked_at(&z), 3),
            wide((2.3, 5.6)),
        ));
        let s = (0..9)
            .map(|i| square(0.05, 0.05, 0.0, (3. * (i as f64).sin(), 0.), 0.))
            .collect();
        let z: Vec<f64> = (0..9).map(|i| 10.0 * i as f64).collect();
        all.push((
            "long rod".into(),
            loft("long", s, &stacked_at(&z), 3),
            wide((23., 56.)),
        ));
        let s = (0..17)
            .map(|i| {
                square(
                    0.5,
                    0.5,
                    0.0,
                    ((i as f64 * 1.3).sin(), (i as f64 * 0.9).cos()),
                    0.,
                )
            })
            .collect();
        let z: Vec<f64> = (0..17).map(|i| i as f64).collect();
        all.push((
            "seventeen sections".into(),
            loft("seventeen", s, &stacked_at(&z), 3),
            wide((3.3, 9.6)),
        ));
    }
    for (name, l, tool) in all {
        if let Some(l) = l {
            there_and_back(&name, &l, &tool);
        }
    }
}

fn sweep_along(name: &str, pts: &[[f64; 3]], stations: usize, half: f64) -> Option<Solid> {
    let n = pts.len();
    let p = 3.min(n - 1);
    let kv = KnotVector::clamped(super::net::uniform(n, p), p).unwrap();
    let path = NurbsCurve3::new(
        kv,
        pts.iter().map(|q| Point3::new(q[0], q[1], q[2])).collect(),
        vec![1.0; n],
    )
    .unwrap();
    let sq = vec![profile::test_support::bulge_loop(
        square(half, half, 0.0, (0., 0.), 0.)
            .into_iter()
            .map(|((x, y), b)| (Point2::new(x, y), b))
            .collect(),
    )];
    match sweep::sweep_body::<f64>(&sq, start(&path), &path, stations, 3, tol()) {
        Ok(b) => Some(b.body),
        Err(e) => {
            println!(
                "RES {name}: sweep refused {}",
                format!("{e:?}").chars().take(200).collect::<String>()
            );
            None
        }
    }
}
#[test]
fn everyday_sweeps() {
    let s = [[0., 0., 0.], [0., 0., 2.], [2., 0., 3.], [2., 0., 5.]];
    let u = [
        [0., 0., 0.],
        [0., 0., 3.],
        [0., 0., 4.5],
        [2., 0., 4.5],
        [2., 0., 3.],
        [2., 0., 0.],
    ];
    if let Some(b) = sweep_along("s", &s, 9, 0.2) {
        there_and_back("sweep s", &b, &boxed((-9., 9.), (-9., 9.), (1., 2.6)));
    }
    if let Some(b) = sweep_along("u", &u, 13, 0.2) {
        there_and_back(
            "sweep u, both legs",
            &b,
            &boxed((-9., 9.), (-9., 9.), (1., 2.0)),
        );
        there_and_back(
            "sweep u, one leg",
            &b,
            &boxed((-1., 1.), (-9., 9.), (1., 2.0)),
        );
    }
    for turns in [2, 5] {
        let pts: Vec<[f64; 3]> = (0..=8 * turns)
            .map(|i| {
                let a = 0.7853981633974483 * i as f64;
                [a.cos(), a.sin(), 0.6 * i as f64 / 8.0]
            })
            .collect();
        let name = format!("coil {turns}");
        if let Some(b) = sweep_along(&name, &pts, 12 * turns + 1, 0.08) {
            there_and_back(&name, &b, &boxed((0.1, 9.), (-0.4, 0.5), (0.3, 0.9)));
        }
    }
}

// ---- the crossing ----
/// The bar of `a_lofts_wall_that_comes_back_on_itself.rs`, half-width `w` across, inner wall arched.
fn bar(reach: f64, w: f64, bulge: f64) -> Option<Solid> {
    let h = 0.2;
    // Local x runs across the bend (inner side at x = +-h), local y along world y.
    let sec: Vec<((f64, f64), f64)> = vec![
        ((-h, -w), 0.),
        ((h, -w), 0.),
        ((h, w), 0.),
        ((-h, w), bulge),
    ];
    let put = |x: f64, z: f64, along: Vec3<f64>, across: Vec3<f64>| {
        SketchPlane::from_frame(RigidMotion::squared(Point3::new(x, 0.0, z), along, across))
    };
    // The frame's normal goes along the path, and its x across the bend, outward.
    let (x, z) = (Vec3::new(1., 0., 0.), Vec3::new(0., 0., 1.));
    let places = [
        put(0.7, 0.0, z, x),
        put(reach, 1.0, z, x),
        put(0.7, 2.0, z, x),
        put(0.0, 3.2, -x, z),
        put(-0.7, 2.0, -z, -x),
        put(-reach, 1.0, -z, -x),
        put(-0.7, 0.0, -z, -x),
    ];
    loft("bar", vec![sec; 7], &places, 2)
}
/// One solid of a body of several, by way of its file.
fn solids(b: &Solid) -> Vec<Solid> {
    let text = step_export::step_string(b, &Default::default(), tol()).unwrap();
    let ids: Vec<String> = text
        .lines()
        .filter(|l| l.contains("MANIFOLD_SOLID_BREP"))
        .map(|l| l.split(" =").next().unwrap().trim().to_string())
        .collect();
    if ids.len() < 2 {
        println!("RES solids: {} in the file", ids.len());
    }
    ids.iter()
        .filter_map(|keep| {
            let text: String = text
                .lines()
                .map(|l| {
                    let mut l = l.to_string();
                    if l.contains("ADVANCED_BREP_SHAPE_REPRESENTATION") {
                        for id in ids.iter().filter(|i| *i != keep) {
                            l = l
                                .replace(&format!(", {id})"), ")")
                                .replace(&format!(", {id},"), ",");
                        }
                    }
                    l + "\n"
                })
                .collect();
            let text = without(
                &text,
                &ids.iter()
                    .filter(|i| *i != keep)
                    .cloned()
                    .collect::<Vec<_>>(),
            );
            match import_step(&text, &Default::default(), tol()) {
                Ok(StepImport::Solid { body, .. }) => Some(body),
                Ok(_) => {
                    println!("RES solids: not one solid");
                    None
                }
                Err(e) => {
                    println!(
                        "RES solids: {}",
                        e.render().chars().take(300).collect::<String>()
                    );
                    None
                }
            }
        })
        .collect()
}
const OPS: [(&str, Op); 3] = [
    ("union", topo::union),
    ("common", topo::intersect),
    ("less", topo::subtract),
];
#[test]
fn crossing_kin() {
    for (reach, w, bulge) in [
        (0.256, 0.5, 0.12),
        (0.256, 0.5, 0.2),
        (0.27, 0.5, 0.24),
        (0.256, 0.3, 0.3),
        (0.2, 0.5, 0.0),
        (0.24, 0.5, 0.0),
        (0.30, 0.5, 0.1),
    ] {
        let name = format!("kin reach {reach} w {w} bulge {bulge}");
        if !name.contains(&only()) {
            continue;
        }
        let Some(bar) = bar(reach, w, bulge) else {
            continue;
        };
        for (f, _) in bar.faces() {
            if let Ok(Surface::Nurbs(n)) = bar.face_surface(f) {
                println!(
                    "RES {name}: a wall shown={}",
                    topo::review_one_sheet(&Surface::Nurbs(n.clone()))
                );
            }
        }
        let Some(legs) = run(
            &format!("{name}: legs"),
            topo::intersect,
            &bar,
            &boxed((-3., 3.), (-2., 2.), (0.5, 1.5)),
        ) else {
            continue;
        };
        let legs = solids(&legs);
        if legs.len() != 2 {
            println!("RES {name}: {} legs", legs.len());
            continue;
        }
        let block = boxed((-0.5, 0.3), (-w - 0.05, w + 0.05), (0.45, 1.55));
        let big = boxed((-1.5, 1.5), (-w - 0.05, w + 0.05), (0.45, 1.55));
        for (k, block) in [("block", &block), ("big", &big)] {
            let Some(holed) = run(
                &format!("{name}: {k} less far"),
                topo::subtract,
                block,
                &legs[1],
            ) else {
                continue;
            };
            println!(
                "RES {name}: near {:.10} holed {:.10}",
                vol(&legs[0]),
                vol(&holed)
            );
            for (o, op) in OPS {
                run(&format!("{name}: {k} {o} near holed"), op, &legs[0], &holed);
                run(&format!("{name}: {k} {o} holed near"), op, &holed, &legs[0]);
            }
        }
        for (o, op) in OPS {
            run(&format!("{name}: two legs {o}"), op, &legs[0], &legs[1]);
        }
    }
}

/// Legs near one another, not crossing: gaps by a flat inner wall, in tolerances.
#[test]
fn near_legs() {
    let eps = tol().eps();
    for gap in [0.0, 0.5, 5.0, 50.0, 1e4] {
        let name = format!("near {gap} eps");
        if !name.contains(&only()) {
            continue;
        }
        // way = 2 (x of the wall's waist); find reach.
        let waist = |b: &Solid| {
            b.faces()
                .filter_map(|(f, _)| match b.face_surface(f) {
                    Ok(Surface::Nurbs(n)) => {
                        let (u, v) = (n.knot_values_u().domain(), n.knot_values_v().domain());
                        let at = |t: f64| n.eval(0.5 * (u.0 + u.1), v.0 + t * (v.1 - v.0));
                        if at(0.0).y.abs() > 0.1 || (at(0.0).x - 0.5).abs() > 0.05 {
                            return None;
                        }
                        let (mut lo, mut hi) = (0.02, 0.4);
                        for _ in 0..200 {
                            let (a, c) = (lo + (hi - lo) / 3., hi - (hi - lo) / 3.);
                            if at(a).x < at(c).x { hi = c } else { lo = a }
                        }
                        Some(2.0 * at(0.5 * (lo + hi)).x)
                    }
                    _ => None,
                })
                .next()
                .unwrap()
        };
        let mut reach = 0.22;
        let mut b = bar(reach, 0.5, 0.0).unwrap();
        for _ in 0..12 {
            reach += 0.5 * (gap * eps - waist(&b));
            b = bar(reach, 0.5, 0.0).unwrap();
        }
        println!("RES {name}: waist {:e}", waist(&b));
        let Some(legs) = run(
            &format!("{name}: legs"),
            topo::intersect,
            &b,
            &boxed((-3., 3.), (-2., 2.), (0.5, 1.5)),
        ) else {
            continue;
        };
        let legs = solids(&legs);
        if legs.len() != 2 {
            continue;
        }
        let big = boxed((-1.5, 1.5), (-0.55, 0.55), (0.45, 1.55));
        let Some(holed) = run(&format!("{name}: holed"), topo::subtract, &big, &legs[1]) else {
            continue;
        };
        println!(
            "RES {name}: near {:.12} far {:.12} holed {:.12}",
            vol(&legs[0]),
            vol(&legs[1]),
            vol(&holed)
        );
        for (o, op) in OPS {
            run(&format!("{name}: {o} near holed"), op, &legs[0], &holed);
            run(&format!("{name}: {o} holed near"), op, &holed, &legs[0]);
        }
        for (o, op) in OPS {
            run(&format!("{name}: two legs {o}"), op, &legs[0], &legs[1]);
        }
    }
}

// ---- files ----
fn files() -> Vec<std::path::PathBuf> {
    let mut out = vec![];
    let mut dirs = vec![std::path::PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/.."
    ))];
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                dirs.push(p)
            } else if p.extension().is_some_and(|x| x == "step" || x == "stp") {
                out.push(p)
            }
        }
    }
    out.sort();
    out
}
fn import(p: &std::path::Path) -> Option<Solid> {
    let text = String::from_utf8_lossy(&std::fs::read(p).ok()?).into_owned();
    if !text.contains("B_SPLINE_SURFACE") && !text.contains("SURFACE_OF") {
        return None;
    }
    match catch_unwind(AssertUnwindSafe(|| {
        import_step(&text, &Default::default(), tol())
    })) {
        Ok(Ok(StepImport::Solid { body, .. })) => Some(body),
        _ => None,
    }
}
/// Every spline wall of every file in the tree, asked.
#[test]
fn walls_of_the_files() {
    for p in files() {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        let Some(b) = import(&p) else { continue };
        let (mut yes, mut no, mut slow) = (0, vec![], 0.0f64);
        for (f, _) in b.faces() {
            if let Ok(s) = b.face_surface(f) {
                if let Some(n) = s.spline_chart() {
                    let t = Instant::now();
                    let shown = topo::review_one_sheet(s);
                    slow = slow.max(t.elapsed().as_secs_f64());
                    if shown {
                        yes += 1
                    } else {
                        no.push(format!("{f:?} {:?}", n.control_counts()))
                    }
                }
            }
        }
        if yes + no.len() > 0 {
            println!("RES file {name}: shown {yes} not {no:?} slowest {slow:.3}s");
        }
    }
}
/// Each body cut through its middle and united again.
#[test]
fn files_cut_and_united() {
    for p in files() {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if !name.contains(&only()) {
            continue;
        }
        let Some(b) = import(&p) else { continue };
        if !b
            .faces()
            .any(|(f, _)| b.face_surface(f).is_ok_and(|s| s.spline_chart().is_some()))
        {
            continue;
        }
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for (_, p) in b.vertex_points() {
            for (i, x) in [p.x, p.y, p.z].into_iter().enumerate() {
                lo[i] = lo[i].min(x);
                hi[i] = hi[i].max(x);
            }
        }
        for axis in 0..3 {
            let mut r = [0, 1, 2].map(|i| {
                (
                    lo[i] - 5.0 * (hi[i] - lo[i]) - 1.0,
                    hi[i] + 5.0 * (hi[i] - lo[i]) + 1.0,
                )
            });
            r[axis].0 = lo[axis] + 0.437 * (hi[axis] - lo[axis]);
            let tool = boxed(r[0], r[1], r[2]);
            let n = format!("{name} axis {axis}");
            let (l, c) = (
                run(&format!("{n} less"), topo::subtract, &b, &tool),
                run(&format!("{n} common"), topo::intersect, &b, &tool),
            );
            if let (Some(l), Some(c)) = (l, c) {
                println!("RES {n}: whole {:.10}", vol(&b));
                run(&format!("{n} union"), topo::union, &l, &c);
            }
        }
    }
}

// ---- a round wall of one net, in a file ----
/// A body turned about z: its wall one rational net over the quadratic with control `(r, z)`, or a cylinder.
fn turned_file(row: [(f64, f64); 3], spline: bool, end: impl Fn(&mut Vec<[f64; 3]>)) -> String {
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let round = [
        (1., 0.),
        (1., 1.),
        (0., 1.),
        (-1., 1.),
        (-1., 0.),
        (-1., -1.),
        (0., -1.),
        (1., -1.),
        (1., 0.),
    ];
    let mut pts: Vec<[f64; 3]> = round
        .iter()
        .flat_map(|&(x, y)| row.map(|(r, z)| [r * x, r * y, z]))
        .collect();
    end(&mut pts);
    let mut s = String::from(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));\nENDSEC;\nDATA;\n",
    );
    let mut id = 100;
    let mut out = String::new();
    let mut put = |t: String| {
        id += 1;
        out += &format!("#{id} = {t};\n");
        id
    };
    let pt = |p: [f64; 3]| format!("CARTESIAN_POINT('',({:?},{:?},{:?}))", p[0], p[1], p[2]);
    let (r0, z0, r1, z1) = (row[0].0, row[0].1, row[2].0, row[2].1);
    let up = put("DIRECTION('',(0.,0.,1.))".into());
    let x = put("DIRECTION('',(1.,0.,0.))".into());
    let mut ax = [0; 2];
    let mut v = [0; 2];
    let mut c = [0; 2];
    for (k, (r, z)) in [(r0, z0), (r1, z1)].into_iter().enumerate() {
        let o = put(pt([0., 0., z]));
        ax[k] = put(format!("AXIS2_PLACEMENT_3D('',#{o},#{up},#{x})"));
        let p = put(pt([r, 0., z]));
        v[k] = put(format!("VERTEX_POINT('',#{p})"));
        let g = put(format!("CIRCLE('',#{},{r:?})", ax[k]));
        c[k] = put(format!("EDGE_CURVE('',#{0},#{0},#{g},.T.)", v[k]));
    }
    let seam = if spline {
        let q: Vec<String> = row
            .iter()
            .map(|&(r, z)| format!("#{}", put(pt([r, 0., z]))))
            .collect();
        put(format!(
            "B_SPLINE_CURVE_WITH_KNOTS('',2,({}),.UNSPECIFIED.,.F.,.F.,(3,3),(0.,1.),.UNSPECIFIED.)",
            q.join(",")
        ))
    } else {
        let p = put(pt([r0, 0., z0]));
        let d = put(format!("VECTOR('',#{up},1.)"));
        put(format!("LINE('',#{p},#{d})"))
    };
    let seam = put(format!("EDGE_CURVE('',#{},#{},#{seam},.T.)", v[0], v[1]));
    let oe: Vec<usize> = [(c[0], ".T."), (seam, ".T."), (c[1], ".F."), (seam, ".F.")]
        .iter()
        .map(|(e, s)| put(format!("ORIENTED_EDGE('',*,*,#{e},{s})")))
        .collect();
    let lp = put(format!(
        "EDGE_LOOP('',(#{},#{},#{},#{}))",
        oe[0], oe[1], oe[2], oe[3]
    ));
    let bd = put(format!("FACE_OUTER_BOUND('',#{lp},.T.)"));
    let wall = if spline {
        let q: Vec<usize> = pts.iter().map(|&p| put(pt(p))).collect();
        let rows: Vec<String> = q
            .chunks(3)
            .map(|c| format!("(#{},#{},#{})", c[0], c[1], c[2]))
            .collect();
        let w: Vec<String> = (0..9)
            .map(|i| {
                let w = if i % 2 == 1 { h } else { 1.0 };
                format!("({w:?},{w:?},{w:?})")
            })
            .collect();
        put(format!(
            "( BOUNDED_SURFACE() B_SPLINE_SURFACE(2,2,({}),.UNSPECIFIED.,.T.,.F.,.F.) B_SPLINE_SURFACE_WITH_KNOTS((3,2,2,2,3),(3,3),(0.,0.25,0.5,0.75,1.),(0.,1.),.UNSPECIFIED.) GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE(({})) REPRESENTATION_ITEM('') SURFACE() )",
            rows.join(","),
            w.join(",")
        ))
    } else {
        put(format!("CYLINDRICAL_SURFACE('',#{},{r0:?})", ax[0]))
    };
    let mut faces = vec![put(format!("ADVANCED_FACE('',(#{bd}),#{wall},.T.)"))];
    for k in 0..2 {
        let o = put(format!(
            "ORIENTED_EDGE('',*,*,#{},{})",
            c[k],
            if k == 0 { ".F." } else { ".T." }
        ));
        let l = put(format!("EDGE_LOOP('',(#{o}))"));
        let b = put(format!("FACE_OUTER_BOUND('',#{l},.T.)"));
        let p = put(format!("PLANE('',#{})", ax[k]));
        faces.push(put(format!(
            "ADVANCED_FACE('',(#{b}),#{p},{})",
            if k == 0 { ".F." } else { ".T." }
        )));
    }
    let sh = put(format!(
        "CLOSED_SHELL('',({}))",
        faces
            .iter()
            .map(|f| format!("#{f}"))
            .collect::<Vec<_>>()
            .join(",")
    ));
    let sol = put(format!("MANIFOLD_SOLID_BREP('',#{sh})"));
    let l = put("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($,.METRE.) )".into());
    let a = put("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) )".into());
    let st = put("( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() )".into());
    let u = put(format!(
        "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-09),#{l},'distance_accuracy_value','confusion accuracy')"
    ));
    let cx = put(format!(
        "( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{u})) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{l},#{a},#{st})) REPRESENTATION_CONTEXT('',''))"
    ));
    let rep = put(format!(
        "ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{sol}),#{cx})"
    ));
    let ac =
        put("APPLICATION_CONTEXT('core data for automotive mechanical design processes')".into());
    let pc = put(format!("PRODUCT_CONTEXT('',#{ac},'mechanical')"));
    let pr = put(format!("PRODUCT('a','a','',(#{pc}))"));
    let pf = put(format!("PRODUCT_DEFINITION_FORMATION('','',#{pr})"));
    let dc = put(format!(
        "PRODUCT_DEFINITION_CONTEXT('part definition',#{ac},'design')"
    ));
    let pd = put(format!("PRODUCT_DEFINITION('design','',#{pf},#{dc})"));
    let ps = put(format!("PRODUCT_DEFINITION_SHAPE('','',#{pd})"));
    put(format!("SHAPE_DEFINITION_REPRESENTATION(#{ps},#{rep})"));
    drop(put);
    s + &out + "ENDSEC;\nEND-ISO-10303-21;\n"
}
/// [`turned_file`], its circle one quintic arc, so the wall is one face.
fn quintic_file(row: [(f64, f64); 3], spline: bool, end: impl Fn(&mut Vec<[f64; 3]>)) -> String {
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let round = [
        (1., 0.),
        (1., 4.),
        (-3., 2.),
        (-3., -2.),
        (1., -4.),
        (1., 0.),
    ];
    let mut pts: Vec<[f64; 3]> = round
        .iter()
        .flat_map(|&(x, y)| row.map(|(r, z)| [r * x, r * y, z]))
        .collect();
    end(&mut pts);
    let mut s = String::from(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));\nENDSEC;\nDATA;\n",
    );
    let mut id = 100;
    let mut out = String::new();
    let mut put = |t: String| {
        id += 1;
        out += &format!("#{id} = {t};\n");
        id
    };
    let pt = |p: [f64; 3]| format!("CARTESIAN_POINT('',({:?},{:?},{:?}))", p[0], p[1], p[2]);
    let (r0, z0, r1, z1) = (row[0].0, row[0].1, row[2].0, row[2].1);
    let up = put("DIRECTION('',(0.,0.,1.))".into());
    let x = put("DIRECTION('',(1.,0.,0.))".into());
    let mut ax = [0; 2];
    let mut v = [0; 2];
    let mut c = [0; 2];
    for (k, (r, z)) in [(r0, z0), (r1, z1)].into_iter().enumerate() {
        let o = put(pt([0., 0., z]));
        ax[k] = put(format!("AXIS2_PLACEMENT_3D('',#{o},#{up},#{x})"));
        let p = put(pt([r, 0., z]));
        v[k] = put(format!("VERTEX_POINT('',#{p})"));
        let g = put(format!("CIRCLE('',#{},{r:?})", ax[k]));
        c[k] = put(format!("EDGE_CURVE('',#{0},#{0},#{g},.T.)", v[k]));
    }
    let seam = if spline {
        let q: Vec<String> = row
            .iter()
            .map(|&(r, z)| format!("#{}", put(pt([r, 0., z]))))
            .collect();
        put(format!(
            "B_SPLINE_CURVE_WITH_KNOTS('',2,({}),.UNSPECIFIED.,.F.,.F.,(3,3),(0.,1.),.UNSPECIFIED.)",
            q.join(",")
        ))
    } else {
        let p = put(pt([r0, 0., z0]));
        let d = put(format!("VECTOR('',#{up},1.)"));
        put(format!("LINE('',#{p},#{d})"))
    };
    let seam = put(format!("EDGE_CURVE('',#{},#{},#{seam},.T.)", v[0], v[1]));
    let oe: Vec<usize> = [(c[0], ".T."), (seam, ".T."), (c[1], ".F."), (seam, ".F.")]
        .iter()
        .map(|(e, s)| put(format!("ORIENTED_EDGE('',*,*,#{e},{s})")))
        .collect();
    let lp = put(format!(
        "EDGE_LOOP('',(#{},#{},#{},#{}))",
        oe[0], oe[1], oe[2], oe[3]
    ));
    let bd = put(format!("FACE_OUTER_BOUND('',#{lp},.T.)"));
    let wall = if spline {
        let q: Vec<usize> = pts.iter().map(|&p| put(pt(p))).collect();
        let rows: Vec<String> = q
            .chunks(3)
            .map(|c| format!("(#{},#{},#{})", c[0], c[1], c[2]))
            .collect();
        let w: Vec<String> = (0..6)
            .map(|i| {
                let w = if i % 5 != 0 { 0.2 } else { 1.0 };
                format!("({w:?},{w:?},{w:?})")
            })
            .collect();
        put(format!(
            "( BOUNDED_SURFACE() B_SPLINE_SURFACE(5,2,({}),.UNSPECIFIED.,.T.,.F.,.F.) B_SPLINE_SURFACE_WITH_KNOTS((6,6),(3,3),(0.,1.),(0.,1.),.UNSPECIFIED.) GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE(({})) REPRESENTATION_ITEM('') SURFACE() )",
            rows.join(","),
            w.join(",")
        ))
    } else {
        put(format!("CYLINDRICAL_SURFACE('',#{},{r0:?})", ax[0]))
    };
    let mut faces = vec![put(format!("ADVANCED_FACE('',(#{bd}),#{wall},.T.)"))];
    for k in 0..2 {
        let o = put(format!(
            "ORIENTED_EDGE('',*,*,#{},{})",
            c[k],
            if k == 0 { ".F." } else { ".T." }
        ));
        let l = put(format!("EDGE_LOOP('',(#{o}))"));
        let b = put(format!("FACE_OUTER_BOUND('',#{l},.T.)"));
        let p = put(format!("PLANE('',#{})", ax[k]));
        faces.push(put(format!(
            "ADVANCED_FACE('',(#{b}),#{p},{})",
            if k == 0 { ".F." } else { ".T." }
        )));
    }
    let sh = put(format!(
        "CLOSED_SHELL('',({}))",
        faces
            .iter()
            .map(|f| format!("#{f}"))
            .collect::<Vec<_>>()
            .join(",")
    ));
    let sol = put(format!("MANIFOLD_SOLID_BREP('',#{sh})"));
    let l = put("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($,.METRE.) )".into());
    let a = put("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) )".into());
    let st = put("( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() )".into());
    let u = put(format!(
        "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-09),#{l},'distance_accuracy_value','confusion accuracy')"
    ));
    let cx = put(format!(
        "( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{u})) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{l},#{a},#{st})) REPRESENTATION_CONTEXT('',''))"
    ));
    let rep = put(format!(
        "ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{sol}),#{cx})"
    ));
    let ac =
        put("APPLICATION_CONTEXT('core data for automotive mechanical design processes')".into());
    let pc = put(format!("PRODUCT_CONTEXT('',#{ac},'mechanical')"));
    let pr = put(format!("PRODUCT('a','a','',(#{pc}))"));
    let pf = put(format!("PRODUCT_DEFINITION_FORMATION('','',#{pr})"));
    let dc = put(format!(
        "PRODUCT_DEFINITION_CONTEXT('part definition',#{ac},'design')"
    ));
    let pd = put(format!("PRODUCT_DEFINITION('design','',#{pf},#{dc})"));
    let ps = put(format!("PRODUCT_DEFINITION_SHAPE('','',#{pd})"));
    put(format!("SHAPE_DEFINITION_REPRESENTATION(#{ps},#{rep})"));
    drop(put);
    s + &out + "ENDSEC;\nEND-ISO-10303-21;\n"
}
pub fn read(name: &str, text: &str) -> Option<Solid> {
    match import_step(text, &Default::default(), tol()) {
        Ok(StepImport::Solid { body, .. }) => {
            println!(
                "RES {name}: imported, volume {:.10}, faces {:?}",
                vol(&body),
                body.faces()
                    .filter_map(|(f, _)| body.face_surface(f).ok().map(|s| s.kind()))
                    .collect::<Vec<_>>()
            );
            Some(body)
        }
        Ok(_) => {
            println!("RES {name}: imported, not one solid");
            None
        }
        Err(e) => {
            println!(
                "RES {name}: import refused {}",
                e.render().chars().take(400).collect::<String>()
            );
            None
        }
    }
}
/// A round wall of one net leaving a cylinder's rim smoothly: does a pose reach `junction_of`'s line?
#[test]
fn a_flare_on_a_cylinder() {
    let post = read(
        "post",
        &turned_file([(1., -1.), (1., -0.5), (1., 0.)], false, |_| ()),
    );
    for (n, row) in [
        ("flare", [(1., 0.), (1., 1.), (1.5, 2.)]),
        ("neck", [(1., 0.), (1., 1.), (0.6, 2.)]),
        ("straight", [(1., 0.), (1., 1.), (1., 2.)]),
    ] {
        for (n, text) in [
            (n.to_string(), turned_file(row, true, |_| ())),
            (format!("{n} of one arc"), quintic_file(row, true, |_| ())),
        ] {
            let f = read(&n, &text);
            if let (Some(p), Some(f)) = (&post, &f) {
                for (o, op) in OPS {
                    run(&format!("{n}: {o} post f"), op, p, f);
                    run(&format!("{n}: {o} f post"), op, f, p);
                }
            }
        }
    }
}
/// A round wall of one net, closed exactly and to a rounding, cut by bricks and united again.
#[test]
fn closed_walls_cut_and_united() {
    let row = [(1., 0.), (1.4, 1.), (1., 2.)];
    let exact = turned_file(row, true, |_| ());
    // The last row off the first by a rounding, as a file prints sin(2 pi).
    let ulp = turned_file(row, true, |p| {
        for k in 24..27 {
            p[k][1] = -2.4492935982947064e-16;
        }
    });
    let digit = turned_file(row, true, |p| {
        for k in 24..27 {
            p[k][0] = p[k][0] * (1.0 - 1e-15);
        }
    });
    let one = quintic_file(row, true, |_| ());
    let one_digit = quintic_file(row, true, |p| {
        for k in 15..18 {
            p[k][0] = p[k][0] * (1.0 - 1e-15);
        }
    });
    let one_ulp = quintic_file(row, true, |p| {
        for k in 15..18 {
            p[k][1] = -2.4492935982947064e-16;
        }
    });
    for (n, t) in [
        ("one arc", one),
        ("one arc, digit", one_digit),
        ("one arc, ulp", one_ulp),
        ("exact", exact),
        ("ulp", ulp),
        ("digit", digit),
    ] {
        let Some(b) = read(n, &t) else { continue };
        for (tn, tool) in [
            ("across", boxed((-3., 3.), (-3., 3.), (0.7, 1.3))),
            ("top", boxed((-3., 3.), (-3., 3.), (0.7, 3.))),
            ("half", boxed((-3., 0.2), (-3., 3.), (-1., 3.))),
            (
                "notch off the seam",
                boxed((-3., -0.3), (-0.5, 0.6), (0.6, 1.4)),
            ),
            (
                "notch on the seam",
                boxed((0.3, 3.), (-0.5, 0.6), (0.6, 1.4)),
            ),
        ] {
            there_and_back(&format!("closed {n}, {tn}"), &b, &tool);
        }
        let block = boxed((-3., 3.), (-3., 3.), (-1., 3.));
        if let Some(h) = run(&format!("closed {n}: pocket"), topo::subtract, &block, &b) {
            run(&format!("closed {n}: pocket filled"), topo::union, &h, &b);
            run(
                &format!("closed {n}: pocket common"),
                topo::intersect,
                &h,
                &b,
            );
        }
    }
}
pub fn start(path: &NurbsCurve3<f64>) -> SketchPlane<f64> {
    let (lo, _) = path.domain();
    let d = path.deriv(lo);
    let l = (d.x * d.x + d.y * d.y + d.z * d.z).sqrt();
    let n = Vec3::new(d.x / l, d.y / l, d.z / l);
    let x = if n.x.abs() < 0.9 {
        Vec3::new(1., 0., 0.)
    } else {
        Vec3::new(0., 1., 0.)
    };
    let k = x.x * n.x + x.y * n.y + x.z * n.z;
    let x = Vec3::new(x.x - k * n.x, x.y - k * n.y, x.z - k * n.z);
    let m = (x.x * x.x + x.y * x.y + x.z * x.z).sqrt();
    SketchPlane::from_frame(RigidMotion::squared(
        path.eval(lo),
        n,
        Vec3::new(x.x / m, x.y / m, x.z / m),
    ))
}

/// `b` turned so that nothing of it lies along an axis.
pub fn turn(b: &Solid) -> Solid {
    let axis = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
    let t = Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.1), axis, 0.7);
    let t = geom_core::test_support::rigid(&t, tol());
    finished("turned", topo::transform_rigid(b, &t).unwrap(), tol())
}
/// The U bars whose legs are cut off and put back: legs `apart` between their inner walls.
#[test]
fn u_bars() {
    for apart in [1.0, 0.5, 0.2, 0.05] {
        for (long, half) in [(3.0, 0.2), (3.0, 1.0)] {
            let r = 0.5 * apart + 0.2;
            let pts = [
                [-r, 0., 0.],
                [-r, 0., long * 0.6],
                [-r, 0., long],
                [-r, 0., long + r],
                [r, 0., long + r],
                [r, 0., long],
                [r, 0., long * 0.6],
                [r, 0., 0.],
            ];
            let name = format!("u bar {apart} apart, {half} half wide");
            let sec = vec![
                ((-0.2, -half), 0.),
                ((0.2, -half), 0.),
                ((0.2, half), 0.),
                ((-0.2, half), 0.),
            ];
            let n = pts.len();
            let kv = KnotVector::clamped(super::net::uniform(n, 3), 3).unwrap();
            let path = NurbsCurve3::new(
                kv,
                pts.iter().map(|q| Point3::new(q[0], q[1], q[2])).collect(),
                vec![1.0; n],
            )
            .unwrap();
            let sq = vec![profile::test_support::bulge_loop(
                sec.into_iter()
                    .map(|((x, y), b)| (Point2::new(x, y), b))
                    .collect(),
            )];
            match sweep::sweep_body::<f64>(&sq, start(&path), &path, 17, 3, tol()) {
                Ok(b) => {
                    for (f, _) in b.body.faces() {
                        if let Ok(s) = b.body.face_surface(f) {
                            if s.spline_chart().is_some() {
                                println!("RES {name}: a wall shown={}", topo::review_one_sheet(s));
                            }
                        }
                    }
                    there_and_back(&name, &b.body, &boxed((-9., 0.0), (-9., 9.), (0.8, 1.6)));
                }
                Err(e) => println!(
                    "RES {name}: refused {}",
                    format!("{e:?}").chars().take(200).collect::<String>()
                ),
            }
        }
    }
}

/// The file without the entities `drop`, and what only they name.
fn without(text: &str, drop: &[String]) -> String {
    use std::collections::{BTreeMap, BTreeSet};
    let refs = |l: &str| -> Vec<u64> {
        l.split('#')
            .skip(1)
            .filter_map(|t| {
                t.chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect::<String>()
                    .parse()
                    .ok()
            })
            .collect()
    };
    let all: BTreeMap<u64, Vec<u64>> = text
        .lines()
        .filter(|l| l.starts_with('#'))
        .map(|l| {
            let r = refs(l);
            (r[0], r[1..].to_vec())
        })
        .collect();
    let drop: BTreeSet<u64> = drop.iter().map(|d| d[1..].parse().unwrap()).collect();
    let named: BTreeSet<u64> = all.values().flatten().copied().collect();
    let mut keep = BTreeSet::new();
    let mut open: Vec<u64> = all
        .keys()
        .copied()
        .filter(|k| !named.contains(k) && !drop.contains(k))
        .collect();
    while let Some(k) = open.pop() {
        if keep.insert(k) {
            open.extend(all.get(&k).into_iter().flatten().copied());
        }
    }
    text.lines()
        .filter(|l| !l.starts_with('#') || keep.contains(&refs(l)[0]))
        .map(|l| l.to_string() + "\n")
        .collect()
}

/// A U bar whose straight legs stand `k` tolerances apart: the surface passes no point twice, and comes in the band of it.
#[test]
fn legs_within_the_band() {
    for k in [0.0, 0.1, 0.5, 2.0, 5.0, 20.0, 1e6] {
        let apart = k * tol().eps();
        let name = format!("legs {k} eps apart");
        if !name.contains(&only()) {
            continue;
        }
        let h = 0.2;
        let g = 0.5 * apart;
        let put = |x: f64, z: f64, n: Vec3<f64>, across: Vec3<f64>| {
            SketchPlane::from_frame(RigidMotion::squared(Point3::new(x, 0.0, z), n, across))
        };
        let (x, z) = (Vec3::new(1., 0., 0.), Vec3::new(0., 0., 1.));
        let places = [
            put(g + h, 0., z, x),
            put(g + h, 1., z, x),
            put(g + h, 2., z, x),
            put(0.0, 3.2, -x, z),
            put(-g - h, 2., -z, -x),
            put(-g - h, 1., -z, -x),
            put(-g - h, 0., -z, -x),
        ];
        // Degree 1 up the legs keeps them straight; the wall is one face all the same or it is not, and that is said.
        for degree in [2usize] {
            let sec = square(h, 0.5, 0.0, (0., 0.), 0.0);
            let Some(b) = loft(&name, vec![sec; 7], &places, degree) else {
                continue;
            };
            for (f, _) in b.faces() {
                if let Ok(s) = b.face_surface(f) {
                    if s.spline_chart().is_some() {
                        println!("RES {name}: a wall shown={}", topo::review_one_sheet(s));
                    }
                }
            }
            let Some(legs) = run(
                &format!("{name}: legs"),
                topo::intersect,
                &b,
                &boxed((-3., 3.), (-2., 2.), (0.2, 0.8)),
            ) else {
                continue;
            };
            let legs = solids(&legs);
            if legs.len() != 2 {
                println!("RES {name}: {} legs", legs.len());
                continue;
            }
            let big = boxed((-1.5, 1.5), (-0.55, 0.55), (0.1, 0.9));
            let holed = run(&format!("{name}: holed"), topo::subtract, &big, &legs[1]);
            println!(
                "RES {name}: near {:.12} far {:.12}",
                vol(&legs[0]),
                vol(&legs[1])
            );
            for (o, op) in OPS {
                run(&format!("{name}: two legs {o}"), op, &legs[0], &legs[1]);
            }
            if let Some(holed) = holed {
                for (o, op) in OPS {
                    run(&format!("{name}: {o} near holed"), op, &legs[0], &holed);
                    run(&format!("{name}: {o} holed near"), op, &holed, &legs[0]);
                }
            }
        }
    }
}
/// The author's pose; and it folded with a third body, in each order.
#[test]
fn the_pose_and_folds() {
    let fix = |t: &str| read("leg", t).unwrap();
    let near = fix(include_str!("../fixtures/crossed_legs/near.step"));
    let far = fix(include_str!("../fixtures/crossed_legs/far.step"));
    let block = boxed((-0.5, 0.3), (-0.55, 0.55), (0.5, 1.5));
    let Some(holed) = run("pose: holed", topo::subtract, &block, &far) else {
        return;
    };
    println!(
        "RES pose: near {:.9} holed {:.9}; right: union {:.9} common {:.9} less {:.9}",
        vol(&near),
        vol(&holed),
        vol(&holed) + 1.428999e-3,
        vol(&near) - 1.428999e-3,
        1.428999e-3
    );
    for (o, op) in OPS {
        run(&format!("pose: {o} near holed"), op, &near, &holed);
        run(&format!("pose: {o} holed near"), op, &holed, &near);
    }
    let third = boxed((-0.5, 0.3), (-0.55, 0.55), (1.5, 1.8));
    let far_off = boxed((3., 4.), (3., 4.), (3., 4.));
    for (n, list) in [
        ("near holed top", [&near, &holed, &third]),
        ("top near holed", [&third, &near, &holed]),
        ("holed top near", [&holed, &third, &near]),
        ("near off holed", [&near, &far_off, &holed]),
        ("off holed near", [&far_off, &holed, &near]),
    ] {
        let m: Vec<_> = list
            .iter()
            .map(|b| topo::NaryMember::<f64> { body: *b, rank: 0 })
            .collect();
        let r = topo::nary_boolean(
            topo::NaryOp::Union,
            &m,
            topo::SweepStrategy::Realized,
            tol(),
        );
        match r.result() {
            Some(b) => println!("RES fold {n}: {:.10}", vol(&b.body)),
            None => println!(
                "RES fold {n}: {}",
                format!("{:?}", r.end).chars().take(260).collect::<String>()
            ),
        }
    }
    // A chain that starts away from the crossing: the parts of the leg and of the block below it, then the rest.
    let low = boxed((-3., 3.), (-3., 3.), (0.4, 0.62));
    if let (Some(nl), Some(nh)) = (
        run("chain: near low", topo::intersect, &near, &low),
        run("chain: near high", topo::subtract, &near, &low),
    ) {
        let a = run("chain: holed and near low", topo::union, &holed, &nl);
        if let Some(a) = a {
            run("chain: and near high", topo::union, &a, &nh);
        }
        run("chain: holed and near high", topo::union, &holed, &nh);
        run("chain: holed less near low", topo::subtract, &holed, &nl);
    }
    // The splitter on a body holding both walls, and the two at rest in one body.
    let _ = run("legs: near and far", topo::union, &near, &far);
    let _ = run("legs: near less far", topo::subtract, &near, &far);
    let _ = run("legs: near common far", topo::intersect, &near, &far);
}

/// Straight legs of one wall that turns back, a gap apart, from `LEGS` (the generator's directory); `STEM` names the pair.
#[test]
fn legs_from_files() {
    let (dir, stem) = (
        std::env::var("LEGS").unwrap(),
        std::env::var("STEM").unwrap(),
    );
    let get = |w: &str| {
        read(
            w,
            &std::fs::read_to_string(format!("{dir}/{stem}_{w}.step")).unwrap(),
        )
    };
    let (Some(near), Some(far)) = (get("near"), get("far")) else {
        return;
    };
    for (t, near, far, turned) in [
        ("", near.clone(), far.clone(), false),
        ("TURNED ", turn(&near), turn(&far), true),
    ] {
        let block = boxed((-0.5, 0.5), (-0.55, 0.55), (0.5, 1.5));
        let block = if turned { turn(&block) } else { block };
        for (o, op) in OPS {
            run(&format!("{t}{stem}: near {o} far"), op, &near, &far);
        }
        let Some(own) = run(
            &format!("{t}{stem}: block less near"),
            topo::subtract,
            &block,
            &near,
        ) else {
            continue;
        };
        for (o, op) in OPS {
            run(
                &format!("{t}{stem}: near {o} its own hole"),
                op,
                &near,
                &own,
            );
        }
        let Some(holed) = run(
            &format!("{t}{stem}: block less far"),
            topo::subtract,
            &block,
            &far,
        ) else {
            continue;
        };
        for (o, op) in OPS {
            run(
                &format!("{t}{stem}: near {o} far's hole"),
                op,
                &near,
                &holed,
            );
            run(
                &format!("{t}{stem}: far's hole {o} near"),
                op,
                &holed,
                &near,
            );
        }
    }
}
/// A lofted U bar: a leg cut off and put back, as it stands and with every part turned; and a gentle C.
#[test]
fn lofted_u() {
    for (n, h, g, half) in [
        ("U square bar", 0.2, 0.5, 0.2),
        ("U plate", 0.05, 0.5, 0.5),
        ("U channel", 0.05, 0.2, 1.0),
    ] {
        if !n.contains(&only()) {
            continue;
        }
        let put = |x: f64, z: f64, n: Vec3<f64>, across: Vec3<f64>| {
            SketchPlane::from_frame(RigidMotion::squared(Point3::new(x, 0.0, z), n, across))
        };
        let (x, z) = (Vec3::new(1., 0., 0.), Vec3::new(0., 0., 1.));
        let c = g + h;
        let places = [
            put(c, 0., z, x),
            put(c, 1., z, x),
            put(c, 2., z, x),
            put(0.0, 2.0 + c, -x, z),
            put(-c, 2., -z, -x),
            put(-c, 1., -z, -x),
            put(-c, 0., -z, -x),
        ];
        let sec = square(h, half, 0.0, (0., 0.), 0.0);
        let Some(b) = loft(n, vec![sec; 7], &places, 2) else {
            continue;
        };
        for (f, _) in b.faces() {
            if let Ok(s) = b.face_surface(f) {
                if s.spline_chart().is_some() {
                    println!("RES {n}: a wall shown={}", topo::review_one_sheet(s));
                }
            }
        }
        let tool = boxed((0.0, 9.0), (-9., 9.), (-1.0, 0.7));
        let (tb, tt) = (turn(&b), turn(&tool));
        for (t, b, tool) in [("", &b, &tool), ("TURNED ", &tb, &tt)] {
            if let (Some(l), Some(r)) = (
                run(&format!("{t}{n}: less"), topo::subtract, b, tool),
                run(&format!("{t}{n}: common"), topo::intersect, b, tool),
            ) {
                println!("RES {t}{n}: whole {:.10}", vol(b));
                run(&format!("{t}{n}: put back"), topo::union, &l, &r);
                run(&format!("{t}{n}: l less r"), topo::subtract, &l, &r);
            }
        }
    }
}
