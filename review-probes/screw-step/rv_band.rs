//! Review probe: a rod whose wall the file states as a rational band wound
//! `q` quarter turns, of which the face takes one turn or less.
#![allow(clippy::all, clippy::pedantic, warnings)]
use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};
fn band(id: &str, q: usize, base: usize, a0: f64, r: f64, over: f64) -> String {
    // spans of a quarter turn from a0, the last one longer by `over`
    let sweep = std::f64::consts::FRAC_PI_2 * q as f64 + over;
    let h = sweep / q as f64 / 2.0;
    let n = 2 * q + 1;
    let (mut pts, mut rows, mut ws) = (String::new(), vec![], vec![]);
    let mut k = base;
    for i in 0..n {
        let a = a0 + h * i as f64; let odd = i % 2 == 1; let out = if odd { r / h.cos() } else { r };
        let mut row = vec![]; let mut w = vec![];
        for z in [-0.5, 1.5] { pts += &format!("#{k}=CARTESIAN_POINT('',({:?},{:?},{:?}));\n", out * a.cos(), out * a.sin(), z); row.push(format!("#{k}")); w.push(format!("{:?}", if odd { h.cos() } else { 1.0 })); k += 1; }
        rows.push(format!("({})", row.join(","))); ws.push(format!("({})", w.join(",")));
    }
    let mult: Vec<String> = (0..=q).map(|i| if i == 0 || i == q { "3".into() } else { "2".to_string() }).collect();
    let kn: Vec<String> = (0..=q).map(|i| format!("{:?}", i as f64)).collect();
    format!("{pts}{id}=(BOUNDED_SURFACE()B_SPLINE_SURFACE(2,1,({}),.UNSPECIFIED.,.F.,.F.,.F.)B_SPLINE_SURFACE_WITH_KNOTS(({}),(2,2),({}),(-0.5,1.5),.UNSPECIFIED.)GEOMETRIC_REPRESENTATION_ITEM()RATIONAL_B_SPLINE_SURFACE(({}))REPRESENTATION_ITEM('')SURFACE());\n", rows.join(","), mult.join(","), kn.join(","), ws.join(","))
}
fn main() {
    let tol = Tol::witness();
    use geom_core::Point2;
    use profile::{ConstructedProfile, SketchPlane};
    let hole = std::env::args().nth(1).is_some_and(|a| a == "hole");
    let prof = ConstructedProfile::new(SketchPlane::xy(), vec![profile::circle(Point2::new(0.0, 0.0), 1.0, tol).unwrap().loop_]).validate(tol).unwrap();
    let body = sweep::extrude(&prof, sweep::Extrusion::straight(1.0, sweep::ExtrudeSide::Along), tol).unwrap().body;
    let body = topo::finish(topo::Built::of((*body).clone()), tol).unwrap();
    let body = if hole {
        let block = topo::finish(topo::Built::of(topo::test_support::brick::<f64>((0.5, 1.5), (0.3, 0.6), (0.3, 0.6), tol)), tol).unwrap();
        topo::subtract(&body, &block, tol).unwrap().body().unwrap().body.clone()
    } else { body };
    let text = step_export::step_string(&body, &step_export::StepOptions::default(), tol).unwrap();
    println!("{}", text.lines().filter(|l| l.contains("CYLINDRICAL")).count());
    for (q, a0, over) in [(4, 0.0, 0.0), (4, 3.3, 0.0), (4, 0.0, 1e-10), (4, 0.0, 3e-9), (4, 0.0, 1e-7), (5, 0.0, 0.0), (5, 3.0, 0.0), (6, -1.0, 0.0), (8, 0.0, 0.0)] {
        let mut out = String::new(); let mut base = 900000;
        for l in text.lines() {
            if l.contains("CYLINDRICAL_SURFACE") { let id = l.split('=').next().unwrap().trim(); out += &band(id, q, base, a0, 1.0, over); base += 1000; } else { out += l; out.push('\n'); }
        }
        let t = std::time::Instant::now();
        let got = std::panic::catch_unwind(|| import_step(&out, &ImportOptions::default(), tol));
        let said = match got { Err(_) => "PANIC".into(), Ok(Err(e)) => format!("REFUSED {}", e.render().replace('\n', " ").chars().take(260).collect::<String>()),
            Ok(Ok(StepImport::Solid { body, .. })) => { let k: Vec<String> = body.faces().map(|(k, _)| format!("{:?}", body.face_surface(k).unwrap()).split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string()).collect();
                let v = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol)).map(|m| m.enclosure.volume); format!("read, {k:?}, volume {v:?}") }
            Ok(Ok(_)) => "other".into() };
        println!("BAND quarters {q} from {a0} over {over:.0e} hole {hole}: {:.2} s {said}", t.elapsed().as_secs_f64());
    }
}
