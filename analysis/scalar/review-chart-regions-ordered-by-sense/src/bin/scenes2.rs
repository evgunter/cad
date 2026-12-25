//! Second set: neck-only crossings, near misses and a groove, against exact areas.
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
type R = (f64, f64, f64, f64);
/// A groove: a neck `n` wide round three sides of a unit square, between two lobes. With its rectangles.
fn groove(x: f64, y: f64, w: f64, n: f64) -> (P, Vec<R>) {
    let p = [(0.0, 0.0), (w, 0.0), (w, w), (n, w), (n, 1.0 - n), (1.0 - n, 1.0 - n), (1.0 - n, w), (1.0 - w, w), (1.0 - w, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let r = [(0.0, w, 0.0, w), (1.0 - w, 1.0, 0.0, w), (0.0, n, w, 1.0), (1.0 - n, 1.0, w, 1.0), (n, 1.0 - n, 1.0 - n, 1.0)];
    (p.iter().map(|&(a, b)| (a + x, b + y)).collect(), r.iter().map(|&(a, b, c, d)| (a + x, b + x, c + y, d + y)).collect())
}
fn bell(x: f64, y: f64, w: f64, h: f64, n: f64) -> (P, Vec<R>) {
    (dumbbell((x, y), 1.0, w, h, n), vec![(x, x + w, y - h, y + h), (x + 1.0 - w, x + 1.0, y - h, y + h), (x + w, x + 1.0 - w, y, y + n)])
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let e = Band::linear(tol()).unwrap().zero();
    println!("eps {e:e}");
    let mut n = [0usize; 4];
    let mut run = |name: String, blk: R, (thin, rs): (P, Vec<R>)| {
        // greatest inradius-like width of what the two share, in eps
        let truth = rs.iter().map(|r| (r.1.min(blk.1) - r.0.max(blk.0)).min(r.3.min(blk.3) - r.2.max(blk.2))).fold(f64::MIN, f64::max) / e;
        for (how, z) in [("rest", (1.0, 2.0)), ("flush", (0.0, 1.0)), ("low", (0.5, 1.0))] {
            let f = || {
                let mut body = prism(&rect(blk.0, blk.1, blk.2, blk.3), (0.0, 1.0));
                let t = prism(&thin, z);
                if let Err(e) = topo::validate_geometric(&t, tol()) { return format!("thin body refused: {}", word(&e[0])); }
                topo::graft_disjoint(&mut body, &t).unwrap();
                let say = |rec: &ContactRecords| match topo::validate_pseudomanifold(&body, rec, tol()) {
                    Ok(()) => "OK".to_owned(),
                    Err(es) => { let same = es.iter().filter(|e| word(e).starts_with("SameSide")).map(|e| format!("{e:?}").chars().take(400).collect::<String>()).collect::<Vec<_>>();
                        let mut w: Vec<_> = es.iter().map(word).filter(|w| !w.starts_with("BoundaryCrosses")).collect(); w.sort(); w.dedup(); if std::env::var("SHOW").is_ok() { return format!("{} {same:#?}", same.len()); } w.join(" ") }
                };
                let mut out = format!("bare: {}", say(&ContactRecords::default()));
                if how == "rest" { if let [a, b] = caps(&body, 1.0)[..] {
                    let rec = ContactRecords::from_iter(vec![topo::Cited::new(topo::Contact::new(&body, topo::Cell::Face(a), topo::Cell::Face(b)).unwrap(), topo::Cites::decided(0))]);
                    out += &format!(" | recorded: {}", say(&rec));
                } }
                out
            };
            let said = catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|p| format!("PANIC {}", p.downcast_ref::<String>().cloned().unwrap_or_default().chars().take(80).collect::<String>()));
            let meets = said.contains("SameSideInterference") || (how == "rest" && said.contains("ConformalPatch"));
            let apart = said.contains("Stale");
            let bad = meets && truth <= 0.0 || apart && truth > 10.0;
            n[0] += 1; n[1] += usize::from(meets); n[2] += usize::from(apart); n[3] += usize::from(bad);
            println!("{}{name:28} {truth:9.2} {how:5} {said}", if bad { "BAD " } else { "" });
        }
    };
    let blk = (0.0, 2.0, -1.0, 1.0);
    let (w, h) = (400.0 * e, 60.0 * e);
    for k in [0.3, 0.5, 1.0, 2.0, 5.0] {
        let nk = k * e;
        run(format!("bell{k} neck-only"), (0.3, 0.7, -1.0, 1.0), bell(0.0, 0.1, w, h, nk));
        run(format!("bell{k} neck-end"), (0.3, 0.7, -1.0, 0.1), bell(0.0, 0.1, w, h, nk));
        for d in [-3.0, -0.5, -0.1, 0.1, 0.5, 3.0] {
            run(format!("bell{k} neck-end{d}"), (0.3, 0.7, -1.0, 0.1 + d * e), bell(0.0, 0.1, w, h, nk));
            run(format!("bell{k} neck-top{d}"), (0.3, 0.7, 0.1 + nk + d * e, 1.0), bell(0.0, 0.1, w, h, nk));
        }
        run(format!("groove{k} inside"), blk, groove(0.5, -0.5, w, nk));
        run(format!("groove{k} neck-only"), blk, groove(0.5, 0.5, w, nk));
        run(format!("groove{k} lobes-only"), blk, groove(0.5, 1.0 - 200.0 * e, w, nk));
        run(format!("groove{k} straddle"), blk, groove(1.5, 0.0, w, nk));
        run(format!("groove{k} round-block"), (0.8, 1.2, 0.0, 0.4), groove(0.5, -0.1, w, nk));
        for g in [-30.0, -12.0, -5.0, -2.0, -0.5, 0.0, 0.5, 2.0, 5.0, 12.0, 30.0] {
            run(format!("bell{k} end{g}"), blk, bell(2.0 + g * e, 0.1, w, h, nk));
            run(format!("bell{k} side{g}"), blk, bell(0.4, 1.0 + h + g * e, w, h, nk));
            run(format!("bell{k} corner{g}"), blk, bell(2.0 + g * e, 1.0 + h + g * e, w, h, nk));
            run(format!("groove{k} foot{g}"), blk, groove(0.5, 1.0 + g * e, w, nk));
        }
    }
    println!("cases {} meets {} apart {} BAD {}", n[0], n[1], n[2], n[3]);
}
