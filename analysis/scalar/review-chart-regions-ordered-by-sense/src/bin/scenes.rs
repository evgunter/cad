//! The at-rest gate over two-solid bodies with a thin face, at the run's ε.
use geom::Surface;
use geom_core::{Band, Point3, Tol};
use std::panic::{AssertUnwindSafe, catch_unwind};
use topo::test_support::{FaceGeometry, prism_ops};
use topo::{Body, ContactRecords, FaceKey};

fn tol() -> Tol { Tol::witness() }
type P = Vec<(f64, f64)>;
fn rect(x0: f64, x1: f64, y0: f64, y1: f64) -> P { vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)] }
fn prism(p: &[(f64, f64)], z: (f64, f64)) -> Body<f64> {
    let mut b = Body::new();
    let _ = prism_ops(&mut b, p, z, Point3::new, FaceGeometry::Certified, tol());
    topo::test_support::describe_as_intersections(&mut b, tol());
    b
}
/// lobes `w` wide, `h` half-high; neck `n` high from `0`.
fn dumbbell(at: (f64, f64), len: f64, w: f64, h: f64, n: f64) -> P {
    let (x, y) = at;
    [(0.0, -h), (w, -h), (w, 0.0), (len - w, 0.0), (len - w, -h), (len, -h), (len, h), (len - w, h), (len - w, n), (w, n), (w, h), (0.0, h)]
        .iter().map(|&(a, b)| (x + a, y + b)).collect()
}
fn caps(b: &Body<f64>, z: f64) -> Vec<FaceKey> {
    let mut v: Vec<_> = b.faces().filter_map(|(k, _)| match b.face_surface(k) {
        Ok(Surface::Plane { frame, .. }) if (frame.origin().z - z).abs() < 1e-9 && frame.axis().z.abs() > 0.5 => Some(k),
        _ => None,
    }).collect();
    v.sort();
    v
}
fn word(e: &impl core::fmt::Debug) -> String {
    let s = format!("{e:?}");
    let mut out: String = s.chars().take_while(|c| c.is_alphanumeric()).collect();
    for key in ["DegenerateLoop", "SenseInverted", "TouchingBoundary", "chart_region_orientation", "chart_region_area", "Orientation", "ThinInBand", "MayOverlap", "ConformalPatch", "EdgeFacePierce", "Deduced", "Interiors", "Region", "Patch", "Overlap", "predicate: Some("] {
        if let Some(i) = s.find(key) {
            let t: String = if key.starts_with("pred") { s[i + 16..].chars().take_while(|&c| c != ')').collect() } else { key.into() };
            out += "/"; out += &t;
        }
    }
    out
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let e = Band::linear(tol()).unwrap().zero();
    println!("eps {e:e}");
    let mut shapes: Vec<(String, Box<dyn Fn(f64, f64) -> P>)> = vec![];
    for k in [1.0, 3.0, 8.0, 15.0, 21.0, 40.0] {
        shapes.push((format!("tri{k}"), Box::new(move |x, y| vec![(x, y), (x + 1.0, y), (x + 0.5, y + k * e)])));
    }
    for k in [1.0, 5.0, 11.0, 15.0] {
        shapes.push((format!("strip{k}"), Box::new(move |x, y| rect(x, x + 1.0, y, y + k * e))));
    }
    for (n, h) in [(1.0, 60.0), (0.5, 60.0), (1.0, 300.0), (12.0, 60.0), (3.0, 60.0)] {
        shapes.push((format!("bell{n}/{h}"), Box::new(move |x, y| dumbbell((x, y), 1.0, 400.0 * e, h * e, n * e))));
    }
    // The block is [0,2]x[-1,1].
    let wide = |s: &P| s.iter().fold(f64::MIN, |m, p| m.max(p.0)) - s.iter().fold(f64::MAX, |m, p| m.min(p.0));
    let _ = wide;
    let places: [(&str, f64, f64); 9] = [("apart", 3.0, 0.0), ("apart20e", 2.0 + 20.0 * e, 0.0), ("inside", 0.4, 0.1), ("across", 1.5, 0.1), ("abut-end", 2.0, 0.1), ("lobe-in", 2.0 - 200.0 * e, 0.1), ("abut-side", 0.4, 1.0), ("side-in", 0.4, 1.0 - 60.0 * e), ("overhang", -0.5, 0.1)];
    for (name, shape) in &shapes {
        for (place, x, y) in places {
            for (how, z) in [("rest", (1.0, 2.0)), ("flush", (0.0, 1.0)), ("low", (0.5, 1.0))] {
                let run = || {
                    let mut body = prism(&rect(0.0, 2.0, -1.0, 1.0), (0.0, 1.0));
                    let thin = prism(&shape(x, y), z);
                    if let Err(e) = topo::validate_geometric(&thin, tol()) {
                        return format!("thin body refused: {}", word(&e[0]));
                    }
                    topo::graft_disjoint(&mut body, &thin).unwrap();
                    let say = |rec: &ContactRecords| match topo::validate_pseudomanifold(&body, rec, tol()) {
                        Ok(()) => "OK".to_owned(),
                        Err(es) => {
                            let mut w: Vec<_> = es.iter().map(word).collect();
                            w.sort(); 
                            let mut c: Vec<(String, usize)> = vec![];
                            for s in w { match c.last_mut() { Some(l) if l.0 == s => l.1 += 1, _ => c.push((s, 1)) } }
                            c.iter().map(|(s, n)| format!("{s}x{n}")).collect::<Vec<_>>().join(" ")
                        }
                    };
                    let mut out = format!("bare: {}", say(&ContactRecords::default()));
                    if how == "rest" {
                        if let [a, b] = caps(&body, 1.0)[..] {
                            let rec = ContactRecords::from_iter(vec![topo::Cited::new(
                                topo::Contact::new(&body, topo::Cell::Face(a), topo::Cell::Face(b)).unwrap(),
                                topo::Cites::decided(0),
                            )]);
                            out += &format!(" | recorded: {}", say(&rec));
                        }
                    }
                    out
                };
                let said = catch_unwind(AssertUnwindSafe(run)).unwrap_or_else(|p| {
                    let m = p.downcast_ref::<String>().cloned().unwrap_or_default();
                    format!("PANIC {}", m.chars().take(80).collect::<String>().replace('\n', " "))
                });
                println!("{name:10} {place:9} {how:5} {said}");
            }
        }
    }
}
