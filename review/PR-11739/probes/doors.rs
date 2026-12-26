// Review probe: every geom-brep answer the Boolean's glue reads of a pair, in bits, on both trees.
#![allow(clippy::all, clippy::pedantic, dead_code)]
use super::edge_draw::*;
use super::*;
use geom_core::Tol;
fn hash(s: &str) -> u64 { s.bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }
#[test]
fn doors() {
    use std::fmt::Write;
    let n: u64 = std::env::var("PROBE_N").ok().and_then(|s| s.parse().ok()).unwrap_or(100_000);
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let mut out = String::new();
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for i in 0..n {
        let c = case(i, None);
        let (a, b) = (c.a.surface(), c.b.surface());
        let at = c.spec.carrier.eval(c.spec.t0);
        let h = Vec3::new(0.7, 0.7, 0.7);
        let reach = geom_brep::ExtentBall::of_box(at - h, at + h);
        for (x, y) in [(&a, &b), (&b, &a)] {
            let l = format!("{:?}", geom_brep::tangent_locus(x, y, reach, band));
            let p = format!("{:?}", geom_brep::coaxial_tangent(x, y, geom_core::test_support::fixture_lever(1.0), band));
            let s = format!("{:?}", geom_brep::coaxial_touch_sites(x, y));
            let kinds = (geom_brep::tangent_locus_kinds(x.kind(), y.kind()), geom_brep::coaxial_tangent_kinds(x.kind(), y.kind()));
            for (d, t) in [("line", &l), ("circle", &p)] {
                let head: String = t.chars().take(12).collect();
                *counts.entry(format!("{d} {head}")).or_default() += 1;
            }
            writeln!(out, "{i} {} {:x} {:x} {:x} {kinds:?}", c.name, hash(&l), hash(&p), hash(&s)).unwrap();
        }
    }
    std::fs::write(std::env::var("PROBE_OUT").unwrap(), out).unwrap();
    println!("{counts:#?}");
}
