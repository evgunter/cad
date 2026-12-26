//! Claims 2, 3, 8: named scenes, and what a boolean, a mesh, a STEP file and a fillet make of them.
use review_probes::*; use sweep::*; use geom_core::*; use topo::{AtRestBody, BooleanResult};
use std::f64::consts::PI;
fn vol(b: &AtRestBody<f64>) -> f64 { topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol())).unwrap().enclosure.volume }
fn try_(what: &str, f: impl FnOnce() -> String + std::panic::UnwindSafe) { let r = std::panic::catch_unwind(f); println!("{what}: {}", match r { Ok(s) => s, Err(e) => format!("PANIC {}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()) }.chars().take(600).collect::<String>()); }
fn all(b: &AtRestBody<f64>, want: f64, solids: usize) -> String {
    let v = vol(b); let mut s = format!("vol err {:.1e}", (v - want) / want);
    if ((v - want) / want).abs() > 1e-9 { s += " VOLUME-WRONG"; }
    if b.solids().count() != solids { s += &format!(" SOLIDS {}", b.solids().count()); }
    match topo::validate_geometric(b, tol()) { Ok(_) => s += " tier3", Err(e) => s += &format!(" TIER3-BAD {e:?}") }
    match mesh::tessellate(b, 1e-3, tol()) { Ok(m) => { s += &format!(" mesh {:?} dv {:.1e}", mesh::validate::check_mesh(&m).is_ok(), (mesh::validate::signed_volume(&m) - want) / want);
        for k in b.solids().map(|x| x.0) { let mut sub = m.clone(); sub.patches.retain(|p| p.solid == k); if mesh::validate::signed_volume(&sub) <= 0.0 { s += " INVERTED-SOLID"; } } if let Err(e) = mesh::read_bounds(&m) { s += &format!(" BOUNDS {e:?}"); } } Err(e) => s += &format!(" MESH-REFUSED {e:?}") }
    match step_export::step_string(b, &step_export::StepOptions::default(), tol()) { Err(e) => s += &format!(" STEP-REFUSED {e}"),
        Ok(t) => match step_import::import_step(&t, &step_import::ImportOptions::default(), tol()) { Ok(step_import::StepImport::Solid { body, .. }) => { let w = vol(&body); s += &format!(" step solids {} dv {:.1e}", body.solids().count(), (w - want) / want); } Ok(_) => s += " STEP-OTHER", Err(e) => s += &format!(" STEP-IMPORT {}", e.render()) } }
    s }
fn ax() -> RevolveAxis<f64> { RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) } }
fn ex(ls: &[Lp], d: f64) -> Extruded<f64> { extrude(&valid(ls).unwrap(), Extrusion::Distance { depth: d, side: ExtrudeSide::Along, slide: Vec2::new(0.0, 0.0) }, tol()).unwrap() }
fn area(ls: &[Lp]) -> (f64, f64) { let r = profile::Profile::new(profile::SketchPlane::xy(), ls.iter().map(lp).collect()).validate_recording(tol()).unwrap().1; let mut a = (0.0, 0.0); for (i, l) in ls.iter().enumerate() { let (x, m) = moments(l); let s = if r.loops[i].inside.len() % 2 == 0 { 1.0 } else { -1.0 }; a.0 += s * x.abs(); a.1 += s * m.abs(); } a }
fn main() {
    let c = poly(&[(0.0, 0.0), (4.0, 0.0), (4.0, 6.0), (0.0, 6.0), (0.0, 5.0), (3.0, 5.0), (3.0, 1.0), (0.0, 1.0)]);
    let half = |y: f64, r: f64| -> Lp { vec![(0.0, y - r, 1.0), (0.0, y + r, 0.0)] };
    let scenes: Vec<(&str, Vec<Lp>)> = vec![
        ("island in hole", vec![rect(1.0, 0.0, 6.0, 6.0), rect(2.0, 1.0, 4.0, 4.0), rect(3.0, 2.0, 2.0, 2.0)]),
        ("circle rings 4 deep", vec![circ(6.0, 0.0, 5.0), circ(6.0, 0.0, 4.0), circ(6.0, 0.0, 3.0), circ(6.0, 0.0, 2.0)]),
        ("two on the axis", vec![rect(0.0, 0.0, 1.0, 1.0), rect(0.0, 2.0, 2.0, 1.0)]),
        ("balls on the axis", vec![half(0.0, 1.0), half(3.0, 1.5), half(-2.5, 0.7)]),
        ("C, ball in its gap, block in the ball-free off-axis", vec![c.clone(), half(3.0, 1.0), rect(1.5, 2.5, 1.0, 1.0)]),
        ("C, C-in-C, ball", vec![c.clone(), poly(&[(0.0, 1.5), (2.5, 1.5), (2.5, 4.5), (0.0, 4.5), (0.0, 4.0), (2.0, 4.0), (2.0, 2.0), (0.0, 2.0)]), half(3.0, 0.5)]),
        ("touches axis + one off with hole + island", vec![rect(0.0, 0.0, 1.0, 4.0), rect(2.0, 0.0, 4.0, 4.0), circ(4.0, 2.0, 1.5), circ(4.0, 2.0, 0.5)]),
        ("vertex on axis + off", vec![poly(&[(0.0, 0.0), (2.0, -1.0), (2.0, 1.0)]), rect(3.0, 0.0, 1.0, 1.0)]),
        ("one region", vec![rect(1.0, 0.0, 2.0, 1.0)]),
    ];
    for (w, ls) in &scenes {
        let n = valid(ls).unwrap().regions().len(); let (a, m) = area(ls);
        for (k, order) in [("fwd", ls.clone()), ("rev", ls.iter().rev().map(rev).collect::<Vec<_>>())] {
            try_(&format!("{w} [{k}] extrude"), || all(&ex(&order, 1.25).body, 1.25 * a, n));
            for (rn, r, th) in [("full", Revolution::Full, 2.0 * PI), ("half", Revolution::Partial(PI), PI), ("-half", Revolution::Partial(-PI), PI), ("1.0", Revolution::Partial(1.0), 1.0), ("5.0", Revolution::Partial(5.0), 5.0)] {
                try_(&format!("{w} [{k}] revolve {rn}"), || match revolve(&valid(&order).unwrap(), ax(), r, tol()) { Ok(x) => all(&x.body, th * m, n), Err(e) => format!("refused: {e}") });
            }
        }
    }
    // path sweep, a sharp corner whose axis one region touches
    let two = vec![rect(0.0, 0.0, 1.0, 1.0), rect(2.0, 0.0, 1.0, 1.0), rect(0.0, 2.0, 3.0, 3.0), rect(1.0, 3.0, 1.0, 1.0)];
    for (w, legs, extra) in [("corner on the axis", vec![PathLeg::Line { length: 2.0 }, PathLeg::Turn { axis: RevolveAxis { origin: Point2::new(3.0, 0.0), dir: Vec2::new(0.0, 1.0) }, angle: PI / 2.0 }, PathLeg::Line { length: 1.0 }], true), ("turn only", vec![PathLeg::Turn { axis: RevolveAxis { origin: Point2::new(8.0, 0.0), dir: Vec2::new(0.0, 1.0) }, angle: PI / 3.0 }], false)] {
        let ax_x = if extra { 3.0 } else { 8.0 }; let ang = if extra { PI / 2.0 } else { PI / 3.0 }; let (a, m) = area(&two); let want = if extra { 3.0 * a } else { 0.0 } + ang * (ax_x * a - m);
        try_(&format!("path {w}"), || match path_sweep(&valid(&two).unwrap(), &legs, tol()) { Ok(x) => all(&x.body, want, 3), Err(e) => format!("refused: {e}") });
    }
    // booleans
    let word = vec![rect(0.0, 0.0, 0.5, 2.0), poly(&[(1.0, 0.0), (2.0, 0.0), (2.0, 0.5), (1.5, 0.5), (1.5, 2.0), (1.0, 2.0)]), circ(3.5, 1.0, 0.9), circ(3.5, 1.0, 0.5), circ(3.5, 1.0, 0.2)];
    let (wa, _) = area(&word); let plate = vec![rect(-1.0, -1.0, 6.5, 4.0)];
    let at = |ls: &[Lp], z: f64, d: f64| { let f = profile::SketchPlane::from_frame(RigidMotion::axes_xy(Point3::new(0.0, 0.0, z))); extrude(&profile::Profile::new(f, ls.iter().map(lp).collect()).validate(tol()).unwrap(), Extrusion::Distance { depth: d, side: ExtrudeSide::Along, slide: Vec2::new(0.0, 0.0) }, tol()).unwrap().body };
    let res = |r: Result<BooleanResult<f64>, topo::BooleanError>, want: f64, n: usize| match r { Ok(BooleanResult::Body(b)) => all(&topo::test_support::finished("r", b.body, tol()), want, n), Ok(_) => "EMPTY".into(), Err(e) => format!("refused {e}") };
    let (w, p) = (at(&word, 0.5, 1.0), at(&plate, 0.0, 1.0)); let pa = 26.0;
    try_("plate - word (pocket)", || res(topo::subtract(&p, &w, tol()), pa - 0.5 * wa, 1));
    try_("plate - word (through)", || res(topo::subtract(&p, &at(&word, -0.5, 2.0), tol()), pa - wa, 3));
    try_("plate - word (flush bottom)", || res(topo::subtract(&p, &at(&word, 0.0, 2.0), tol()), pa - wa, 3));
    try_("plate + word (overlap)", || res(topo::union(&p, &w, tol()), pa + 0.5 * wa, 1));
    try_("plate + word (flush emboss)", || res(topo::union(&p, &at(&word, 1.0, 0.25), tol()), pa + 0.25 * wa, 1));
    try_("word & plate", || res(topo::intersect(&w, &p, tol()), 0.5 * wa, 4));
    try_("word - plate", || res(topo::subtract(&w, &p, tol()), 0.5 * wa, 4));
    try_("word swallowed by plate minus", || res(topo::subtract(&p, &at(&word, 0.25, 0.5), tol()), pa - 0.5 * wa, 1));
    try_("ring full revolve - box", || { let r = revolve(&valid(&scenes[0].1).unwrap(), ax(), Revolution::Full, tol()).unwrap(); let b = extrude(&profile::Profile::new(profile::SketchPlane::from_frame(RigidMotion::axes_xy(Point3::new(0.0, 0.0, 0.0))), vec![lp(&rect(-10.0, -1.0, 20.0, 9.0))]).validate(tol()).unwrap(), Extrusion::Distance { depth: 10.0, side: ExtrudeSide::Along, slide: Vec2::new(0.0, 0.0) }, tol()).unwrap().body; res(topo::subtract(&r.body, &b, tol()), PI * area(&scenes[0].1).1, 2) });
    // fillet: each region's top rim edges, alone, and at once
    let x = ex(&word, 1.0);
    for (i, r) in x.regions.iter().enumerate() { for li in r.loops.loops() { let es: Vec<_> = x.walls[li].iter().map(|w| w.top_rim).collect(); try_(&format!("fillet region {i} loop {li}"), || match sweep::blend::build::fillet_edges(&x.body, &es, 0.05, tol()) { Ok(b) => format!("shells {} solids {} tier3 {:?} dv {:.3e}", b.shells.len(), b.body.solids().count(), topo::validate_geometric(&b.body, tol()).is_ok(), vol(&b.body) - wa), Err(e) => format!("refused {e}") }); } }
    let es: Vec<_> = x.walls.iter().flatten().map(|w| w.top_rim).collect();
    try_("fillet all", || match sweep::blend::build::fillet_edges(&x.body, &es, 0.05, tol()) { Ok(b) => format!("shells {} tier3 {:?} dv {:.3e}", b.shells.len(), topo::validate_geometric(&b.body, tol()).is_ok(), vol(&b.body) - wa), Err(e) => format!("refused {e}") });
    // loft refusal order and what the refusal says
    let e1: Lp = rect(0.0, 0.0, 1.0, 1.0); let e2 = rect(3.0, 0.0, 1.0, 1.0);
    let pl = |z: f64| profile::SketchPlane::from_frame(RigidMotion::axes_xy(Point3::new(0.0, 0.0, z)));
    for (w, a, b, m) in [("2 v 2", vec![lp(&e1), lp(&e2)], vec![lp(&e1), lp(&e2)], LoftMatch::InOrder), ("2 v 1 count", vec![lp(&e1), lp(&e2)], vec![lp(&circ(0.0, 0.0, 1.0))], LoftMatch::InOrder), ("empty then 2", vec![], vec![lp(&e1), lp(&e2)], LoftMatch::InOrder)] {
        try_(&format!("loft {w}"), || match loft_body(&[a, b], &[pl(0.0), pl(1.0)], &m, 1, tol()) { Ok(_) => "BUILT".into(), Err(e) => format!("{e}") }); }
    try_("each region alone lofts and unites", || { let l = |s: &Lp| loft_body(&[vec![lp(s)], vec![lp(s)]], &[pl(0.0), pl(1.0)], &LoftMatch::InOrder, 1, tol()).unwrap().body; res(topo::union(&topo::test_support::finished("a", l(&e1), tol()), &topo::test_support::finished("b", l(&e2), tol()), tol()), 2.0, 2) });
}
