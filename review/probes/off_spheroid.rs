//! Review probe (report branch only): `geom::cover::off_spheroid` at `f64`
//! and at `Interval` against distances taken at 50 digits
//! (`review/probes/oracle.py`, `gen.py`). Prints; the one assertion is that
//! no certified low end passes the distance.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Frame, SpheroidRadii, Surface};
use geom_core::{Interval, Point3, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};

fn rows(name: &str) -> Vec<Vec<f64>> {
    let path = format!("{}/../../review/probes/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|l| l.split_whitespace().map(|x| x.parse().unwrap()).collect())
        .collect()
}

fn surface(a: f64, c: f64) -> Option<Surface<Interval>> {
    let radii = catch_unwind(AssertUnwindSafe(|| {
        SpheroidRadii::<Interval>::fixture_at(a, c, Tol::witness())
    }))
    .ok()?;
    let frame = Frame::<f64>::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
        .fixture_at(|x| Interval::from_bounds(x, x));
    Some(Surface::Spheroid { frame, radii })
}

#[test]
fn points() {
    let (mut n, mut skipped) = (0, 0);
    let (mut worst_f64, mut worst_iv) = (0.0f64, f64::NEG_INFINITY);
    let mut past = Vec::new();
    // The least share of the distance the certified low end keeps, inside
    // and outside, by how deep (in units of the least radius of curvature).
    let mut share: std::collections::BTreeMap<(bool, i32), (f64, String)> = Default::default();
    for r in rows("off_spheroid_points.txt") {
        let (a, c, x, y, truth, inside) = (r[0], r[1], r[2], r[3], r[4], r[5] > 0.5);
        let Some(s) = surface(a, c) else {
            skipped += 1;
            continue;
        };
        n += 1;
        let radii = SpheroidRadii::<f64>::fixture(a, c, Tol::witness());
        let point = geom::cover::off_spheroid(radii, x * x, y);
        let scale = a.max(c).max(x.hypot(y));
        worst_f64 = worst_f64.max((point - truth) / scale);
        let iv = |v: f64| Interval::from_bounds(v, v);
        let low = geom::cover::off_meridian(&s, iv(x), iv(y));
        worst_iv = worst_iv.max((low - truth) / scale);
        if low > truth {
            past.push(format!("({a}, {c}) at ({x}, {y}): low end {low:e} past {truth:e}"));
        }
        if truth > 0.0 {
            let curv = a.min(c).powi(2) / a.max(c);
            let depth = (truth / curv).log10().round() as i32;
            let entry = share.entry((inside, depth)).or_insert((f64::INFINITY, String::new()));
            if low / truth < entry.0 {
                *entry = (low / truth, format!("({a}, {c}) at ({x:e}, {y:e}), distance {truth:e}, read {low:e}"));
            }
        }
    }
    println!("{n} points ({skipped} skipped: radii the mint refuses)");
    println!("f64: the bound past the distance by at most {worst_f64:e} of the scale");
    println!("Interval: low end less the distance, at most {worst_iv:e} of the scale");
    for ((inside, depth), (least, at)) in &share {
        println!(
            "{} | distance ~1e{depth} of m²/M | least share kept {least:.4} | {at}",
            if *inside { "inside" } else { "outside" }
        );
    }
    assert!(past.is_empty(), "{past:#?}");
}

#[test]
fn boxes() {
    let mut past = Vec::new();
    let (mut n, mut certified) = (0, 0);
    for r in rows("off_spheroid_boxes.txt") {
        let (a, c, x0, x1, y0, y1, least) = (r[0], r[1], r[2], r[3], r[4], r[5], r[6]);
        let Some(s) = surface(a, c) else { continue };
        n += 1;
        let low = geom::cover::off_meridian(&s, Interval::from_bounds(x0, x1), Interval::from_bounds(y0, y1));
        assert!(!low.is_nan());
        if low > 0.0 {
            certified += 1;
        }
        if low > least * (1.0 + 1e-12) {
            past.push(format!("({a}, {c}) over [{x0}, {x1}]x[{y0}, {y1}]: {low:e} past {least:e}"));
        }
    }
    println!("{n} boxes, {certified} with a positive low end");
    assert!(past.is_empty(), "{past:#?}");
}
