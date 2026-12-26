//! The crossing of two sides, asked of the cones: wrong answers both ways.
#![allow(warnings, clippy::all, clippy::pedantic)]
use super::*;
use crate::test_support_fixtures::prism_z;
use geom_core::Tol;
type Ring = Vec<(f64, f64)>;

fn ask<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(a: &Ring, b: &Ring) -> [String; 2] {
    let tol = Tol::witness();
    let (x, y) = (prism_z::<T>(a, 0.0, 1.0, tol), prism_z::<T>(b, 0.0, 1.0, tol));
    let mut body = x.body;
    let keys = crate::graft_disjoint_all_keyed(&mut body, &y.body).unwrap();
    let geo = snapshot(&body);
    let (f, g) = (planar_face(&geo, x.top_face).unwrap(), planar_face(&geo, keys.face(y.top_face).unwrap()).unwrap());
    let band = Band::new(1e-9, 1e-8).unwrap();
    [(f, g), (g, f)].map(|(p, q)| match planar_interiors_meet(&body, &geo, p, q, Facing::Same, band) {
        Ok(v) => format!("{v}"),
        Err(e) => format!("{e:?}"),
    })
}
fn turn(r: &[(f64, f64)], t: f64, by: (f64, f64)) -> Ring {
    let (s, c) = t.sin_cos();
    r.iter().map(|&(x, y)| (c * x - s * y + by.0, s * x + c * y + by.1)).collect()
}

/// Two strips that cross and share a lozenge: never `false`.
#[test]
fn review_delta_strips() {
    let mut n = std::collections::BTreeMap::<String, usize>::new();
    for lt in 0..32 {
        let t = 10f64.powf(-8.0 + lt as f64 * 0.25);
        for w in [1e-7, 1e-5, 1e-3, 0.1, 1.0] {
            for past in [2e-8, 1e-6, 1e-3, 1.0] {
                // Strip b turned by t about the origin; each runs past the lozenge by `past`.
                let half = (w / t.sin()) * (1.0 + t.cos()) + w * 2.0 + past;
                if half > 100.0 { continue; }
                let strip = [(-half, 0.0), (half, 0.0), (half, w), (-half, w)];
                let a: Ring = turn(&strip, 0.3, (0.7, -0.2));
                let b = turn(&strip, 0.3 + t, (0.7, -0.2));
                for said in ask::<f64>(&a, &b) {
                    if said != "true" && *n.get(&said).unwrap_or(&0) < 6 {
                        eprintln!("  {said}: angle {t:e} wide {w:e} past {past:e}, a lozenge {:e} by {w:e}", w / t.sin());
                    }
                    *n.entry(said).or_default() += 1;
                }
            }
        }
    }
    eprintln!("strips: {n:?}");
}

/// One triangle whose three corners stick a hair past the other's sides.
#[test]
fn review_delta_crossings_beside_ends() {
    let mut n = std::collections::BTreeMap::<String, usize>::new();
    for past in [2e-8, 5e-8, 1e-6, 1e-4] {
        for lt in 0..14 {
            let t = 10f64.powf(-3.5 + lt as f64 * 0.25);
            // Above the line y = 0 a wedge of angle t with its corner `past` below it, in every turn.
            for lean in [0.0, 0.2, 1.0] {
                let r = 1.0;
                let tip = (0.0, -past);
                let tri = vec![tip, (r * (lean as f64).cos(), r * (lean as f64).sin() + if lean == 0.0 { -past } else { 0.0 }), (r * (lean + t).cos(), r * (lean + t).sin())];
                let slab = vec![(-2.0, 0.0), (2.0, 0.0), (2.0, 2.0), (-2.0, 2.0)];
                let area = t > 1e-6;
                for said in ask::<f64>(&turn(&tri, 0.4, (0.1, 0.2)), &turn(&slab, 0.4, (0.1, 0.2))) {
                    if said != "true" && area { eprintln!("  {said}: past {past:e} angle {t:e} lean {lean}"); }
                    *n.entry(said).or_default() += 1;
                }
            }
        }
    }
    eprintln!("beside ends: {n:?}");
}

/// Faces cut away up to the crossing of their sides, the cut standing `off` it,
/// slivers of `thin`, at every turn: apart where each sliver is clear.
#[test]
fn review_delta_bows() {
    let mut n = std::collections::BTreeMap::<String, usize>::new();
    for off in [0.0, 1e-10, 0.9e-9, 3e-9, 2e-8, 1e-6, 1e-3] {
        for thin in [1e-6, 1e-4, 1e-2, 0.3, 0.8] {
            for turned in [0.02, 0.4, 1.0, 1.5707963267948966, 2.0, 3.0] {
                // Corner of the cut `off` above the side: a strip `off` wide runs on.
                let bow = [(-3.0, 0.0), (3.0, 0.0), (3.0, thin), (0.0, off), (-3.0, thin)];
                // Apart where the slivers of one, [0, atan(thin/3)] and its mate, miss the other's.
                let s = (thin / 3.0f64).atan();
                let apart = off == 0.0 && turned > s && turned + 2.0 * s < std::f64::consts::PI;
                let truly = if off > 1e-8 || !apart && off == 0.0 { "true" } else if off == 0.0 { "false" } else { "band" };
                for said in ask::<f64>(&turn(&bow, 0.9, (0.3, 0.1)), &turn(&bow, 0.9 + turned, (0.3, 0.1))) {
                    let key = format!("{truly} said {said}");
                    if truly != "band" && truly != said { eprintln!("  {key}: off {off:e} thin {thin} turned {turned}"); }
                    *n.entry(key).or_default() += 1;
                }
            }
        }
    }
    eprintln!("bows: {n:?}");
}

/// The bow by the public door.
#[test]
fn review_delta_bow_public() {
    let tol = Tol::witness();
    let bow = vec![(-3.0, 0.0), (3.0, 0.0), (3.0, 1.0), (0.0, 0.0), (-3.0, 1.0)];
    let q: Ring = bow.iter().map(|&(a, b)| (b, -a)).collect();
    for z in [(0.0, 1.0), (0.2, 0.8), (1.0, 2.0)] {
        let mut body = prism_z::<f64>(&bow, 0.0, 1.0, tol).body;
        crate::graft_disjoint_all_keyed(&mut body, &prism_z::<f64>(&q, z.0, z.1, tol).body).unwrap();
        let stood = crate::finish_assembled(crate::Assembled::of_solids(body), tol).unwrap();
        for f in &stood.findings {
            let s = format!("{f:?}");
            if !s.starts_with("Unrecorded") { eprintln!("{z:?}: {}", s.chars().take(260).collect::<String>()); }
        }
        eprintln!("{z:?}: {} findings", stood.findings.len());
    }
}
