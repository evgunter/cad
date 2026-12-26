//! Review probe, head only: the reading of which outline is round the other,
//! as it is and with no point placed, on every kind of curved floor.
#![allow(warnings, clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom_core::{Point2, Tol};
use sweep::Revolution;
use sweep::test_support::{finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, FaceKey};
type B = AtRestBody<f64>;
fn tol() -> Tol { Tol::witness() }
fn blk(a: [f64; 3], b: [f64; 3]) -> B { let m = 1e-3; finished("b", prism_at(vec![(Point2::new(a[0] * m, a[1] * m), 0.), (Point2::new(b[0] * m, a[1] * m), 0.), (Point2::new(b[0] * m, b[1] * m), 0.), (Point2::new(a[0] * m, b[1] * m), 0.)], a[2] * m, (b[2] - a[2]) * m, tol()), tol()) }
fn turn(o: &[(f64, f64, f64)], r: Revolution<f64>) -> B { finished("t", revolved_about_y(o.iter().map(|&(x, y, b)| (Point2::new(x * 1e-3, y * 1e-3), b)).collect(), r, tol()), tol()) }
fn one(r: topo::BooleanResult<f64>) -> B { finished("o", Body::clone(&r.body().expect("a body").body), tol()) }
fn say(what: &str, r: Result<Result<topo::Shelled<f64>, topo::ShellError<f64>>, Box<dyn std::any::Any + Send>>) {
    match r { Err(e) => println!("  {what}: PANIC {:?}", e.downcast_ref::<String>()), Ok(Err(e)) => println!("  {what}: REFUSED {}", format!("{e} {}", if let topo::ShellError::NotValid { findings } = &e { format!("{findings:?}") } else { String::new() }).chars().take(420).collect::<String>()),
        Ok(Ok(s)) => { let v = topo::mass_properties(&s.body, tol(), topo::test_support::pinned_resolution(tol())).map(|m| m.enclosure.volume * 1e9);
            let m = mesh::tessellate(&s.body, 2e-5, tol()).map_err(|e| format!("{e:?}").chars().take(160).collect::<String>()).map(|m| mesh::validate::check_mesh(&m).is_ok());
            println!("  {what}: opened, around {:?}, tier 3 {}, volume {v:?}, mesh {m:?}", s.naming.rims[0].around, topo::validate_geometric(&s.body, tol()).is_ok()) } }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let whole = blk([-20., 0., -40.], [20., 40., 0.]);
    let ball = turn(&[(0., -10., (core::f64::consts::PI / 4. ).tan().min(1.)), (0., 30., 0.)], Revolution::Full);
    let column = blk([-7., 11., -30.], [8., 24., 5.]);
    let cone = turn(&[(0., -20., 0.), (30., -20., 0.), (10., 40., 0.), (0., 40., 0.)], Revolution::Full);
    let ring = std::panic::catch_unwind(|| turn(&[(10., 17., 1.), (30., 17., 1.)], Revolution::Full));
    let rod = turn(&[(0., -50., 0.), (20., -50., 0.), (20., 90., 0.), (0., 90., 0.)], Revolution::Full);
    let mut cases = vec![("sphere", ball), ("cone", cone), ("cylinder", rod)];
    if let Ok(r) = ring { cases.push(("torus", r)); }
    for (what, solid) in cases {
        // a pocket cut down from z = 0 to the turned surface's far side is a
        // column met with the turned solid
        let cutter = match topo::intersect(&solid, &column, tol()) { Ok(c) => match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| one(c))) { Ok(c) => c, Err(_) => { println!("{what}: the cutter is not one body"); continue } }, Err(e) => { println!("{what}: cutter {}", format!("{e:?}").chars().take(200).collect::<String>()); continue } };
        let body = match topo::subtract(&whole, &cutter, tol()) { Ok(c) => one(c), Err(e) => { println!("{what}: cut {}", format!("{e:?}").chars().take(200).collect::<String>()); continue } };
        let floor: Vec<FaceKey> = body.faces().map(|(f, _)| f).filter(|&f| !matches!(body.face_surface(f), Ok(geom::Surface::Plane { .. }))).collect();
        println!("{what} floor: {} faces", floor.len());
        for t in [0.5, 1., 2.] {
            let go = || std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::shell_open(&body, t * 1e-3, &floor, tol(), geom_core::WorkAllowance::ONE)));
            say(&format!("t {t} as read"), go());
            say(&format!("t {t} unread"), topo::test_support::with_rim_sides_unread(go));
        }
    }
    // An L whose top is a torus: its inner side meets the top on a spiric.
    let ring = std::panic::catch_unwind(|| turn(&[(20., 20., 1.), (100., 20., 1.)], Revolution::Full));
    let Ok(ring) = ring else { println!("no ring"); return };
    let ell = finished("ell", prism_at([(0., 0.), (40., 0.), (40., 15.), (15., 15.), (15., 40.), (0., 40.)].iter().map(|&(x, y): &(f64, f64)| (Point2::new(x * 1e-3, y * 1e-3), 0.)).collect(), 60e-3, 80e-3, tol()), tol());
    match topo::intersect(&ring, &ell, tol()) {
        Err(e) => println!("ring and L: {}", format!("{e:?}").chars().take(300).collect::<String>()),
        Ok(r) => { let body = one(r);
            let kinds: Vec<_> = body.edges().filter_map(|(e, _)| body.edge(e).unwrap().certified().map(|c| format!("{:?}", c.carrier().kind()))).collect();
            println!("ring and L: edges {kinds:?}");
            for (what, axis, at) in [("x = 15", 0, 15e-3), ("y = 15", 1, 15e-3), ("x = 40, no rise", 0, 40e-3)] {
                let side: Vec<FaceKey> = body.faces().map(|(f, _)| f).filter(|&f| match body.face_surface(f) { Ok(geom::Surface::Plane { frame }) => { let (n, o) = (frame.axis(), frame.origin()); [n.x, n.y][axis].abs() > 0.9 && ([o.x, o.y][axis] - at).abs() < 1e-9 } _ => false }).collect();
                for t in [1., 2.] { say(&format!("{what} t {t}, {} face", side.len()), std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::shell_open(&body, t * 1e-3, &side, tol(), geom_core::WorkAllowance::ONE)))); }
            }
        }
    }
}
