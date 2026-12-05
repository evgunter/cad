#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use core::f64::consts::PI;
use crate::common::germ_pair::spin;
use geom_core::{Tol, Vec3};
use sweep::test_support::finished;
use topo::{Body, BooleanResult, ValidationError};

fn rod(z0: f64, z1: f64, phi: f64) -> Body<f64> {
    use sweep::{ExtrudeSide, Extrusion, extrude};
    let tol = Tol::witness();
    let lp = profile::circle(geom_core::Point2::new(0.0, 0.0), 1.0, tol).unwrap();
    let plane = profile::SketchPlane::xy_at(geom_core::Point3::new(0.0, 0.0, z0));
    let p = profile::Profile::new(plane, vec![lp.into()]).validate(tol).unwrap();
    let b = extrude(&p, Extrusion::Distance { depth: z1 - z0, side: ExtrudeSide::Along }, tol).unwrap().body;
    spin(&b, Vec3::new(0.0, 0.0, 1.0), phi)
}

fn tell(r: &Result<BooleanResult<f64>, topo::BooleanError>, want: f64) -> String {
    match r {
        Ok(BooleanResult::Body(out)) => {
            let tol = Tol::witness();
            let m = topo::mass_properties(&out.body, tol, topo::test_support::pinned_resolution(tol));
            match m {
                Ok(m) => format!("BUILT vol err {:.2e} pad {:.2e}", m.enclosure.volume - want, m.enclosure.volume_pad),
                Err(e) => format!("BUILT (mass refused {e:?})"),
            }
        }
        Ok(other) => format!("other {:?}", std::mem::discriminant(other)),
        Err(topo::BooleanError::ResultInvalid { findings }) => {
            let v: Vec<String> = findings.as_slice().iter().map(|f| match f {
                ValidationError::TiedVertexUnread { cause, .. } => match cause {
                    topo::TieRefused::Narrow(topo::TieGap::InBand(d)) => format!("Narrow(InBand {:?})", d),
                    c => format!("{c:?}"),
                },
                f => format!("{f:?}").chars().take(160).collect(),
            }).collect();
            format!("ResultInvalid x{}: {}", v.len(), v.join(" | "))
        }
        Err(e) => format!("ERR {}", format!("{e:?}").chars().take(200).collect::<String>()),
    }
}

fn cells(d: f64, phi_b: f64, what: &str) {
    let tol = Tol::witness();
    let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0);
    let a = finished("A", rod(-2.0, 2.0, 0.4), tol);
    let b = finished("B", across(&rod(d, 2.0, phi_b)), tol);
    let (va, vb) = (4.0 * PI, PI * (2.0 - d));
    let shared = { let s = (1.0 - d * d).sqrt(); 2.0 * (s.powi(3) / 3.0 - d * d.acos() + s) };
    for (op, r, want) in [
        ("A ∪ B", topo::union(&a, &b, tol), va + vb - shared),
        ("B ∪ A", topo::union(&b, &a, tol), va + vb - shared),
        ("B ∖ A", topo::subtract(&b, &a, tol), vb - shared),
        ("A ∩ B", topo::intersect(&a, &b, tol), shared),
        ("B ∩ A", topo::intersect(&b, &a, tol), shared),
        ("A ∖ B", topo::subtract(&a, &b, tol), va - shared),
    ] {
        println!("PROBE {what} d {d:e} w {:e} phiB {phi_b:.3e} {op}: {}", d * d / 2.0, tell(&r, want));
    }
}

#[test]
fn review_trace() {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let z = band.zero();
    println!("PROBE band zero {:e} escalate {:e}", z, band.escalate());
    for (d, w) in [(30000.0 * z, "30000z"), (50000.0 * z, "50000z"), (1e-4, "1e-4"), (1.41e-4, "1.41e-4"), (1.42e-4, "1.42e-4")] {
        cells(d, 0.4, w);
    }
}

#[test]
fn review_split_lune() {
    let s = std::env::var("PROBE_D").ok().map(|v| v.parse::<f64>().unwrap());
    for d in s.map_or(vec![1.2e-4, 1.35e-4], |d| vec![d]) {
        for frac in [0.0, 1.0 / 3.0, -0.5] {
            // B's rim vertex at -sin(phi) = z = frac * d
            cells(d, -(frac * d).asin(), &format!("split at {frac:.2}"));
        }
    }
}

fn dump(body: &Body<f64>, tag: &str) {
    let pts: std::collections::HashMap<_, _> = body.vertex_points().collect();
    let edges: Vec<_> = body.edges().map(|(k, _)| (k, body.edge_vertices(k).unwrap())).collect();
    let mut pairs = 0;
    for (i, (e, (a, b))) in edges.iter().enumerate() {
        for (f, (c, dd)) in &edges[i + 1..] {
            if (a == c && b == dd) || (a == dd && b == c) {
                pairs += 1;
                println!("PROBE {tag}: edges {e:?} {f:?} share ends {:?} {:?}", pts[a], pts[b]);
            }
        }
    }
    let near: Vec<_> = pts.values().filter(|p| p.x.abs() > 0.99 && (p.y.abs() < 1e-3)).collect();
    println!("PROBE {tag}: {} vertices, {} edges, {pairs} shared-end pairs; near-node vertices {near:?}", pts.len(), edges.len());
}

#[test]
fn review_split_dump() {
    let tol = Tol::witness();
    let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0);
    for (d, phi) in [(1.2e-4, 0.0), (1.5e-4, 0.4), (1.5e-4, 0.0)] {
        let a = finished("A", rod(-2.0, 2.0, 0.4), tol);
        let b = finished("B", across(&rod(d, 2.0, phi)), tol);
        if let Ok(BooleanResult::Body(out)) = topo::union(&a, &b, tol) {
            dump(&out.body, &format!("d {d:e} phi {phi} union"));
        }
    }
}
