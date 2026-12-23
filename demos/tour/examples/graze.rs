use pncad::geom::Surface;
use pncad::geom_brep;
use pncad::geom_core::{Band, Tol};
use std::time::Instant;
fn main() {
    let tol = Tol::witness();
    let arg = std::env::args().nth(1).unwrap_or_default();
    match arg.as_str() {
        "lily" => { demo_tour::lily::stops(tol); demo_tour::lily::wall_probes::<f64>(tol); return; }
        "teapot" => { demo_tour::teapot::stops(tol); return; }
        "skinned" => { demo_tour::skinned::stops(tol); return; }
        _ => {}
    }
    let band = Band::linear(tol).unwrap();
    println!("band {band:?}");
    let b = demo_tour::klein::bottle::<f64>(tol);
    for (fa, _) in b.bulb.faces() {
        let sa = b.bulb.face_surface(fa).unwrap().clone();
        println!("A {fa:?} {:?}", sa.kind());
        if let Surface::Cylinder { frame, radius } = &sa {
            println!("   origin {:?} axis {:?} r {:?}", frame.origin(), frame.axis(), radius.get());
        }
        for (fb, _) in b.top.faces() {
            let sb = b.top.face_surface(fb).unwrap().clone();
            if !matches!(sb, Surface::Nurbs(_)) || !matches!(sa, Surface::Cylinder{..} | Surface::Torus{..}) { continue; }
            let t = Instant::now();
            let r = geom_brep::pair_section(&sa, &sb, None, Some(geom_brep::SsiLane::<f64>::marched()), band);
            let s = match r {
                Ok(geom_brep::SectionRead::Built(s)) => format!("OK {:?}", s.components()),
                Ok(_) => "ELSEWHERE".into(),
                Err(e) => format!("ERR {e:?}"),
            };
            let s: String = s.chars().take(300).collect();
            println!("  B {fb:?} {:.3}s {s}", t.elapsed().as_secs_f64());
        }
    }
    for (fb, _) in b.top.faces() {
        if let Surface::Nurbs(n) = b.top.face_surface(fb).unwrap() {
            println!("NET {fb:?}|{:?}|{:?}|{:?}|{:?}|{:?}", n.control_counts(), n.knot_values_u(), n.knot_values_v(),
              n.weights().iter().collect::<Vec<_>>(), n.control().iter().map(|p| (p.x,p.y,p.z)).collect::<Vec<_>>());
        }
    }
    if std::env::args().any(|a| a == "bool") {
        for (n, r) in [("sub", { let t=Instant::now(); let r = pncad::topo::subtract(&b.bulb,&b.top,tol).err().map(|e| format!("{e:?}")); println!("{:.2}", t.elapsed().as_secs_f64()); r }),
                       ("uni", { let t=Instant::now(); let r = pncad::topo::union(&b.bulb,&b.top,tol).err().map(|e| format!("{e:?}")); println!("{:.2}", t.elapsed().as_secs_f64()); r })] {
            println!("BOOL {n}: {r:?}");
        }
    }
}
