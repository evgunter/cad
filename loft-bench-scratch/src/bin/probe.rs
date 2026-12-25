#![allow(warnings, clippy::all)]
use core::f64::consts::SQRT_2;
use geom::Surface;
use geom_core::{Affine3, Band, Point2, Tol};
use sweep::test_support::{rigid_places, turn_about};
fn sect<T: geom_core::Decide>(b: T) -> Vec<profile::ProfileLoop<T>> {
    let p = |x: f64, y: f64| Point2::new(T::from_f64(x), T::from_f64(y));
    vec![profile::test_support::bulge_loop(vec![(p(-1.0, -1.0), T::zero()), (p(1.0, -1.0), b), (p(1.0, 1.0), T::zero()), (p(-1.0, 1.0), T::zero())])]
}
fn sym(tol: Tol, b0: f64, b1: f64) {
    use geom_core::{ParamSymbol, Sym, SymBudget, Real};
    type S = Sym<f64>;
    let t = std::time::Instant::now();
    geom_core::sym::with_session(SymBudget { max_terms: std::env::args().nth(2).map_or(4096, |x| x.parse().unwrap()), max_degree: std::env::args().nth(3).map_or(128, |x| x.parse().unwrap()) }, || {
        let a = sect::<S>(S::param(ParamSymbol::new(0xb21), b0));
        let b = sect::<S>(S::from_f64(b1));
        let places = [0.0, 1.0].map(|z| profile::SketchPlane::<S>::xy_at(geom_core::Point3::new(S::zero(), S::zero(), S::from_f64(z))));
        let l = sweep::loft_body::<S>(&[a, b], &places, &sweep::LoftMatch::InOrder, 1, tol).map(|l| l.side_faces[0][1].len());
        println!("sym {b0} {b1}: walls {:?} in {:?}", l.map_err(|_| "refused"), t.elapsed());
    });
}
fn bulges(tol: Tol, v: &[f64]) {
    let s: Vec<_> = v.iter().map(|&b| sect::<f64>(b)).collect();
    let z: Vec<f64> = (0..v.len()).map(|k| k as f64).collect();
    let r = sweep::loft_body::<f64>(&s, &sweep::test_support::stacked_at(&z), &sweep::LoftMatch::InOrder, 2, tol);
    println!("{v:?}: {}", match r { Ok(l) => format!("{} walls", l.side_faces[0][1].len()), Err(e) => format!("{e:?}").chars().take(160).collect() });
}
fn inside(tol: Tol) {
    use geom_core::{Point3, Vec3};
    let band = Band::linear(tol).unwrap();
    let c = sweep::test_support::finished("c", sweep::test_support::lofted_cylinder(2.0, tol), tol);
    let (mut bad, mut n) = (0, 0);
    let mut seed = 12345u64;
    let mut r = || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) as f64 / (1u64 << 31) as f64 };
    for k in 0..400 {
        let p = if k < 100 { let i = k as f64; Point3::new(-1.45 + 0.029 * i, 0.0, 1.0) } else { Point3::new(-1.5 + 3.0 * r(), -1.5 + 3.0 * r(), -0.3 + 2.6 * r()) };
        let want = p.x.hypot(p.y) < 1.0 && p.z > 0.0 && p.z < 2.0;
        let got = topo::point_in_solid(&c, p, band, tol);
        n += 1;
        let s = format!("{got:?}");
        let ok = if want { s.starts_with("Ok(In") } else { s.starts_with("Ok(Out") };
        if !ok { bad += 1; if bad < 12 { println!("{p:?} want in {want}: {}", s.chars().take(160).collect::<String>()); } }
    }
    println!("inside: {bad} of {n} wrong or refused");
    for (what, r, at) in [("ball inside", 0.25, [0.0, 0.0, 1.0]), ("on axis", 1.5, [0.0, 0.0, 2.0])] {
        let b = sweep::test_support::finished("b", sweep::test_support::ball_poled_z(r, Vec3::new(at[0], at[1], at[2]), tol), tol);
        for (op, res) in [("u", topo::union(&c, &b, tol)), ("s", topo::subtract(&c, &b, tol)), ("i", topo::intersect(&c, &b, tol))] {
            println!("{what} {op}: {}", match res { Ok(r) => match r.body() { Some(b) => format!("V {:?}", topo::mass_properties(&b.body, tol, topo::test_support::pinned_resolution(tol)).map(|m| m.enclosure.volume)), None => "empty".into() }, Err(e) => format!("{e:?}").chars().take(200).collect() });
        }
    }
}
fn elbows(tol: Tol) {
    let c = |r: f64, t: f64| vec![profile::test_support::bulge_loop((0..2).map(|k| { let a = t + std::f64::consts::PI * k as f64; (Point2::new(r * a.cos(), r * a.sin()), 1.0) }).collect::<Vec<_>>())];
    for (off, angle) in [(1.001, 0.4), (1.02, 0.4), (1.02, 1.2)] { let mut row = String::new(); for start in (0..360).step_by(45) { for bulge in [1.0, -1.0] {
        let a = f64::from(start).to_radians();
        let q = |t: f64| Point2::new(t.cos(), t.sin());
        let pr = vec![profile::test_support::bulge_loop(vec![(q(a), bulge), (q(a + std::f64::consts::PI), bulge)])];
        let t = turn_about([off, 0.0, 0.0], [0.0, 0.3f64.cos(), 0.3f64.sin()], angle);
        row.push(if sweep::loft_body::<f64>(&vec![pr; 2], &rigid_places(&[Affine3::identity(), t], tol), &sweep::LoftMatch::InOrder, 1, tol).is_ok() { 'B' } else { 'x' });
    } } println!("spellings {off} {angle}: {row}"); }
    for tilt in [0.0f64, 0.3, 0.6, 1.0] { for angle in [0.1, 0.4, 1.2] { for m in [300.0, 1000.0, 3000.0] {
        let d = m * tol.eps();
        let t = turn_about([1.0 + d, 0.0, 0.0], [0.0, tilt.cos(), tilt.sin()], angle);
        let r = sweep::loft_body::<f64>(&vec![c(1.0, 45f64.to_radians()); 2], &rigid_places(&[Affine3::identity(), t], tol), &sweep::LoftMatch::InOrder, 1, tol);
        println!("{tilt} {angle} {m}: {}", match r { Ok(l) => format!("builds, {} faces {} edges", l.body.faces().count(), l.body.edges().count()), Err(e) => format!("{e:?}").chars().skip(50).take(110).collect() });
    } } }
}
fn tubes(tol: Tol) {
    use geom_core::{Point3, spline::KnotVector};
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let path = geom::NurbsCurve3::new(KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(), vec![Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 1.0, 0.0), Point3::new(0.0, 1.0, 0.0)], vec![1.0, h, 1.0]).unwrap();
    // The plane at (1,0,0) across +y; its frame's own x and y are read, not assumed.
    let base = geom_core::Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), geom_core::Vec3::new(1.0, 0.0, 0.0), -std::f64::consts::FRAC_PI_2);
    let m = geom_core::Affine3::translation(geom_core::Vec3::new(1.0, 0.0, 0.0)) * base;
    let place = rigid_places(&[m], tol)[0];
    let f = place.placement();
    let d = Point3::new(0.0, 0.0, 0.0) - place.origin();
    let toward = d.dot(f.linear.c1).atan2(d.dot(f.linear.c0));
    for r in [0.3f64, 0.6, 0.9] { for shift in [0.0f64, 45.0] {
        let a = toward - shift.to_radians();
        let q = |t: f64| Point2::new(r * t.cos(), r * t.sin());
        let pr = vec![profile::test_support::bulge_loop(vec![(q(a), 1.0), (q(a + std::f64::consts::PI), 1.0)])];
        match sweep::sweep_body::<f64>(&pr, place, &path, 3, 1, tol) {
            Ok(l) => { let v = topo::mass_properties(&l.body, tol, topo::test_support::pinned_resolution(tol)).map(|m| (m.enclosure.volume, m.enclosure.volume_pad)); println!("tube r {r} shift {shift}: builds, {} faces {} edges, V {v:?}", l.body.faces().count(), l.body.edges().count()) }
            Err(e) => println!("tube r {r} shift {shift}: {}", format!("{e:?}").chars().take(230).collect::<String>()),
        }
    } }
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("tubes") { return tubes(Tol::witness()); }
    if std::env::args().nth(1).as_deref() == Some("elbows") { return elbows(Tol::witness()); }
    if std::env::args().nth(1).as_deref() == Some("inside") { return inside(Tol::witness()); }
    if std::env::args().nth(1).as_deref() == Some("bulges") { for a in std::env::args().skip(2) { bulges(Tol::witness(), &a.split(',').map(|x| x.parse().unwrap()).collect::<Vec<_>>()); } return; }
    if let Some(a) = std::env::args().nth(1) { let v: Vec<f64> = a.split(',').map(|x| x.parse().unwrap()).collect(); return sym(Tol::witness(), v[0], v[1]); }
    let tol = Tol::witness();
    trips(tol);
    let circle = vec![profile::test_support::bulge_loop(vec![
        (Point2::new(0.0, 0.0), 1.0),
        (Point2::new(SQRT_2, SQRT_2), 1.0),
    ])];
    let turned = turn_about([0.0; 3], [1.0, -1.0, 0.0], 0.6);
    let body = sweep::loft_body::<f64>(&[circle.clone(), circle], &rigid_places(&[Affine3::identity(), turned], tol), &sweep::LoftMatch::InOrder, 1, tol).unwrap().body;
    let band = Band::linear(tol).unwrap();
    for (f, _) in body.faces() {
        let Ok(Surface::Nurbs(n)) = body.face_surface(f) else { continue };
        println!("wall {f:?} counts {:?}", n.control_counts());
        for (e, edge) in body.edges() {
            let Some(c) = body.get_curve_geom(edge.curve).and_then(|g| g.certified().cloned()) else { continue };
            let on = topo::edge_faces(&body, e).contains(&f);
            let (t0, t1) = c.params();
            let r = geom_brep::NurbsLane::<f64>::certified().chart_meetings(c.carrier(), (t0, t1), n, band);
            println!("  {e:?} {:?} its own {on}: {}", c.carrier().kind(), match r { Ok(v) => format!("ok {}", v.len()), Err(e) => format!("{e:?}") });
        }
    }
}
#[allow(dead_code)]
pub fn kinds(b: &topo::Body<f64>) -> std::collections::BTreeMap<String, usize> {
    let mut m = std::collections::BTreeMap::new();
    for (_, row) in b.pcurves() {
        let s = format!("{:?}", row.pcurve());
        let k = s.split(|c: char| !c.is_alphanumeric()).next().unwrap_or("").to_owned();
        *m.entry(k).or_insert(0) += 1;
    }
    for (_, e) in b.edges() { let k = b.get_curve_geom(e.curve).and_then(|g| g.certified()).map_or("none".to_owned(), |c| { let d = format!("{:?}", c.description()); format!("edge {:?} {}", c.carrier().kind(), d.split(|c: char| !c.is_alphanumeric()).next().unwrap_or("")) }); *m.entry(k).or_insert(0) += 1; }
    m
}
#[allow(dead_code)]
pub fn trips(tol: Tol) {
    for (what, degs) in [("unlike", [60.0f64, 50.0, 70.0]), ("one angle", [60.0f64, 60.0, 60.0]), ("half turns", [180.0, 180.0, 180.0]), ("three", [60.0, 170.0, 110.0])] {
        let s: Vec<_> = degs.iter().map(|d| vec![profile::test_support::bulge_loop(vec![
            (Point2::new(-1.0, -1.0), 0.0),
            (Point2::new(1.0, -1.0), (d.to_radians() / 4.0).tan()),
            (Point2::new(1.0, 1.0), 0.0),
            (Point2::new(-1.0, 1.0), 0.0)])]).collect();
        let b = match sweep::loft_body::<f64>(&s, &sweep::test_support::stacked_at(&[0.0, 1.0, 2.0]), &sweep::LoftMatch::InOrder, 2, tol) { Ok(b) => b.body, Err(e) => { println!("{what}: no loft"); continue } };
        println!("{what}: built {} faces {:?}", b.faces().count(), kinds(&b));
        let t = step_export::step_string(&b, &step_export::StepOptions::default(), tol).unwrap();
        match step_import::import_step(&t, &step_import::ImportOptions::default(), tol) {
            Ok(step_import::StepImport::Solid { body, .. }) => println!("{what}: back {} faces {:?}", body.faces().count(), kinds(&body)),
            Ok(_) => println!("other"), Err(e) => println!("{what}: {}", format!("{e:?}").chars().take(200).collect::<String>()),
        }
    }
}
