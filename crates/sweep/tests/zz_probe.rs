//! Review probes: every subset of torus bits over real bodies.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]
use geom::Surface;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y, try_revolved_about_y_at};
use topo::{Body, FaceKey};

pub fn p(x: f64, y: f64, b: f64) -> (Point2<f64>, f64) { (Point2::new(x, y), b) }
pub fn q() -> f64 { (std::f64::consts::PI / 8.0).tan() }

pub fn torus_faces(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces().map(|(f, _)| f)
        .filter(|&f| matches!(body.face_surface(f), Ok(Surface::Torus { .. })))
        .collect()
}
fn names(errs: &[topo::ValidationError]) -> String {
    let mut n: Vec<String> = errs.iter().map(|e| {
        let d = format!("{e:?}");
        let head = d.split([' ', '(', '{']).next().unwrap().to_owned();
        if head == "VolumeUncomputable" { d.chars().take(230).collect() } else { head }
    }).collect();
    n.sort(); n.dedup(); n.join("+")
}
/// What tiers 3 and 3′ say of it, and its volume where tier 3 passes.
pub fn verdict(body: &Body<f64>, tol: Tol) -> String {
    match topo::validate_geometric(body, tol) {
        Err(e) => names(&e),
        Ok(()) => {
            let three = match topo::validate_pseudomanifold(body, &topo::ContactRecords::default(), tol) { Ok(_) => "3' ok".into(), Err(e) => format!("3' {}", names(&e)) };
            let b = finished("x", body.clone(), tol);
            let v = topo::mass_properties(&b, tol, topo::test_support::pinned_resolution(tol)).map(|m| m.enclosure.volume);
            format!("PASSES {v:?} {three}")
        }
    }
}
/// Every subset of the torus faces' bits turned (all but none, at most 5 faces).
pub fn subsets(what: &str, body: &Body<f64>, tol: Tol) {
    let faces = torus_faces(body);
    println!("## {what}: {} torus faces, sound: {}", faces.len(), verdict(body, tol));
    let n = faces.len().min(5);
    for mask in 1u32..(1 << n) {
        let mut b = body.clone();
        for (i, &f) in faces.iter().enumerate().take(n) {
            if mask >> i & 1 == 1 { b = b.flipped_face_sense_for_tests(f, tol).unwrap(); }
        }
        println!("   {what} bits {mask:0n$b}: {}", verdict(&b, tol));
        if let Ok(r) = b.revert() { 
            let v = verdict(&r, tol);
            if v.starts_with("PASSES") { println!("   {what} bits {mask:0n$b} reverted: {v}"); }
        }
    }
}
pub fn less(a: &Body<f64>, b: &Body<f64>, tol: Tol) -> Result<Body<f64>, String> {
    let (a, b) = (finished("a", a.clone(), tol), finished("b", b.clone(), tol));
    match topo::subtract(&a, &b, tol) {
        Ok(cut) => cut.body().map(|b| b.body.clone().into_body()).ok_or("empty".into()),
        Err(e) => Err(format!("{e:?}").chars().take(200).collect()),
    }
}
/// The part of a ring between radii and heights, over `span` from azimuth `at`.
pub fn wedge((r0, r1): (f64, f64), (y0, y1): (f64, f64), at: f64, span: f64, tol: Tol) -> Body<f64> {
    let b = revolved_about_y(vec![p(r0, y0, 0.0), p(r1, y0, 0.0), p(r1, y1, 0.0), p(r0, y1, 0.0)], Revolution::Partial(span), tol);
    let m = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), at);
    topo::transform_rigid(&b, &geom_core::test_support::rigid(&m, tol)).unwrap()
}
pub fn profiles() -> Vec<(&'static str, Vec<(Point2<f64>, f64)>)> {
    let q = q();
    let rim = |b| vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(1.0, 0.3, b), p(1.0, 0.7, 0.0), p(1.0, 1.0, 0.0), p(0.0, 1.0, 0.0)];
    vec![
        ("round", vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(1.0, 0.8, q), p(0.8, 1.0, 0.0), p(0.0, 1.0, 0.0)]),
        ("fillet", vec![p(0.0, 0.0, 0.0), p(3.0, 0.0, 0.0), p(3.0, 0.5, 0.0), p(1.2, 0.5, -q), p(1.0, 0.7, 0.0), p(1.0, 2.0, 0.0), p(0.0, 2.0, 0.0)]),
        ("fillet and round", vec![p(0.0, 0.0, 0.0), p(3.0, 0.0, 0.0), p(3.0, 0.5, 0.0), p(1.2, 0.5, -q), p(1.0, 0.7, 0.0), p(1.0, 1.8, q), p(0.8, 2.0, 0.0), p(0.0, 2.0, 0.0)]),
        ("ogee", vec![p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), p(2.0, 0.3, q), p(1.8, 0.5, -q), p(1.6, 0.7, 0.0), p(1.6, 1.4, 0.0), p(0.0, 1.4, 0.0)]),
        ("groove", rim(-0.2)),
        ("deep groove", rim(-1.0)),
        ("bead", rim(0.6)),
        ("bored groove", vec![p(0.4, 0.0, 0.0), p(1.0, 0.0, 0.0), p(1.0, 1.0, 0.0), p(0.4, 1.0, 0.0), p(0.4, 0.7, 0.3), p(0.4, 0.3, 0.0)]),
        ("o-ring", vec![p(1.5, -0.5, 1.0), p(1.5, 0.5, 1.0)]),
        ("quartered o-ring", vec![p(1.5, -0.5, q), p(2.0, 0.0, q), p(1.5, 0.5, q), p(1.0, 0.0, q)]),
    ]
}

#[test]
fn turned_profiles() {
    let tol = Tol::witness();
    for (what, prof) in profiles() {
        for turn in [0.52, 1.5, 3.3, 6.1] {
            match try_revolved_about_y_at(prof.clone(), Revolution::Partial(turn), tol) {
                Ok(b) => subsets(&format!("{what} {turn}"), &b, tol),
                Err(e) => println!("## {what} {turn}: {}", format!("{e:?}").chars().take(200).collect::<String>()),
            }
        }
    }
}
#[test]
fn whole_turns() {
    let tol = Tol::witness();
    for (what, prof) in profiles() {
        subsets(&format!("{what} full"), &revolved_about_y(prof, Revolution::Full, tol), tol);
    }
}
/// Bands and donuts less a wedge: loops of arcs with holes, notched rims,
/// and seams cut.
fn cut(what: &str, i: usize) {
    let tol = Tol::witness();
    let prof = profiles().into_iter().find(|(n, _)| *n == what).unwrap().1;
    let body = revolved_about_y(prof, Revolution::Full, tol);
    // height ranges and radii: inside one band, over its rim, over all.
    let tools = [
        ("hole above", (1.2, 1.8), (0.3, 0.9)),
        ("over the outer rim", (1.6, 3.5), (-0.2, 0.3)),
        ("through", (0.05, 3.5), (-1.0, 3.0)),
        ("above all", (0.05, 3.5), (0.25, 3.0)),
        ("low", (0.05, 3.5), (0.62, 3.0)),
        ("outer", (0.9, 3.5), (0.55, 0.65)),
    ];
    let (name, r, y) = tools[i];
    for (at, span) in [(0.7, 0.9), (-0.45, 0.9), (0.7, 4.5)] {
        let w = format!("{what} less {name} {at} {span}");
        match less(&body, &wedge(r, y, at, span, tol), tol) {
            Ok(b) => subsets(&w, &b, tol),
            Err(e) => println!("## {w}: {e}"),
        }
    }
}
macro_rules! cuts { ($($n:ident $w:literal $i:literal;)*) => { $(#[test] fn $n() { cut($w, $i); })* } }
cuts! {
    oring0 "o-ring" 0; oring1 "o-ring" 1; oring2 "o-ring" 2; oring3 "o-ring" 3;
    round2 "round" 2; round3 "round" 3; fillet2 "fillet" 2; fillet4 "fillet" 4; fillet5 "fillet" 5;
    groove2 "groove" 2; groove5 "groove" 5; bead2 "bead" 2; bead5 "bead" 5;
    ogee2 "ogee" 2; bored2 "bored groove" 2; deep5 "deep groove" 5;
}
/// Rounds and fillets of a few tolerances.
#[test]
fn thin_faces() {
    let tol = Tol::witness();
    let e = tol.eps();
    for k in [36.0, 40.0, 60.0, 100.0] {
        let r = k * e;
        for (what, prof) in [
            ("round", vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(1.0, 1.0 - r, q()), p(1.0 - r, 1.0, 0.0), p(0.0, 1.0, 0.0)]),
            ("fillet", vec![p(0.0, 0.0, 0.0), p(3.0, 0.0, 0.0), p(3.0, 0.5, 0.0), p(1.0 + r, 0.5, -q()), p(1.0, 0.5 + r, 0.0), p(1.0, 2.0, 0.0), p(0.0, 2.0, 0.0)]),
        ] {
            for turn in [Revolution::Full, Revolution::Partial(1.5), Revolution::Partial(12.0 * e), Revolution::Partial(25.0 * e)] {
                let t = matches!(turn, Revolution::Full);
                match try_revolved_about_y_at(prof.clone(), turn, tol) {
                    Ok(b) => {
                        println!("{what} r = {k} eps full {t} {turn:?}: {}", verdict(&b, tol));
                        let f = torus_faces(&b)[0];
                        println!("   turned: {}", verdict(&b.flipped_face_sense_for_tests(f, tol).unwrap(), tol));
                    }
                    Err(e) => println!("{what} r = {k} eps full {t}: at {turn:?} refused {}", format!("{e:?}").chars().take(330).collect::<String>()),
                }
            }
        }
    }
}

/// Random plane cuts of a donut: all its torus faces turned, and each alone.
fn random_cuts(seed: u64) {
    let tol = Tol::witness();
    let mut s = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut r = move |a: f64, b: f64| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; a + (b - a) * ((s >> 11) as f64 / (1u64 << 53) as f64) };
    let donut = revolved_about_y(vec![p(1.5, -0.5, 1.0), p(1.5, 0.5, 1.0)], Revolution::Full, tol);
    for _ in 0..3 {
        let (th, tilt, off) = (r(0.0, 6.28), r(-0.5, 0.5), r(0.2, 1.8));
        let half = wedge_block(off, th, tilt, tol);
        let w = format!("cut th {th:.3} tilt {tilt:.3} off {off:.3}");
        match less(&donut, &half, tol) { Ok(b) => subsets(&w, &b, tol), Err(e) => println!("## {w}: {e}") }
    }
}
fn wedge_block(off: f64, th: f64, tilt: f64, tol: Tol) -> Body<f64> {
    use profile::{Profile, SketchPlane, test_support::bulge_loop};
    let s = Profile::new(SketchPlane::xy_at(Point3::new(0.0, 0.0, -6.0)), vec![bulge_loop(vec![p(off, -5.0, 0.0), p(9.0, -5.0, 0.0), p(9.0, 5.0, 0.0), p(off, 5.0, 0.0)])]).validate(tol).unwrap();
    let b = sweep::extrude(&s, sweep::Extrusion::straight(12.0, sweep::ExtrudeSide::Along), tol).unwrap().body.into_body();
    let m = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), th) * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), tilt);
    topo::transform_rigid(&b, &geom_core::test_support::rigid(&m, tol)).unwrap()
}
#[test] fn cuts_a() { random_cuts(1) }
#[test] fn cuts_b() { random_cuts(2) }
#[test] fn cuts_c() { random_cuts(3) }
#[test] fn cuts_d() { random_cuts(4) }
