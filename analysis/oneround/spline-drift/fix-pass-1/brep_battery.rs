//! U2 battery (not committed): spline-point incidence, base against head.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::NurbsSurface;
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol};
use std::io::Write;

fn out(line: String) {
    let Some(p) = std::env::var_os("U2_OUT") else { return };
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap();
    writeln!(f, "{line}").unwrap();
}

fn chart(rng: &mut test_utils::fuzz::Rng, l: f64, o: f64, d: f64, p: usize) -> NurbsSurface<f64> {
    let n = p + 2;
    let mut knots = vec![d; p + 1];
    knots.push(d + 0.5);
    knots.extend(vec![d + 1.0; p + 1]);
    let k = || KnotVector::clamped(knots.clone(), p).unwrap();
    let mut control = Vec::new();
    let mut w = Vec::new();
    for i in 0..n {
        for j in 0..n {
            let h = rng.range(-0.2, 0.2);
            control.push(Point3::new(o + l * i as f64 / (n - 1) as f64, o + l * j as f64 / (n - 1) as f64, o + l * h));
            w.push(10f64.powf(rng.range(-1.5, 1.5)));
        }
    }
    NurbsSurface::new(k(), k(), control, w).unwrap()
}

const STEPS: [f64; 13] = [-11.0, -10.0, -9.0, -1.01, -0.99, -0.5, 0.0, 0.5, 0.99, 1.01, 9.0, 10.0, 11.0];

#[test]
fn u2_battery_spline_point_incidence() {
    let mut rng = test_utils::fuzz::start("u2-battery-incidence");
    for case in 0..36 {
        let l = [1.0, 10.0, 100.0, 1000.0][case % 4];
        let o = [0.0, 450.0, -999.0][(case / 4) % 3];
        let o = if o + l > 1000.0 { 1000.0 - l } else { o };
        let d = [0.0, 1e3, 1e6][(case / 12) % 3];
        let p = 2 + case % 2;
        let c = chart(&mut rng, l, o, d, p);
        if std::env::var("U2_DUMP").ok().as_deref() == Some(&case.to_string()) {
            out(format!("DUMP case{case} knots_u {:?}", c.knot_values_u().values()));
            out(format!("DUMP control {:?}", c.control().iter().map(|p| [p.x, p.y, p.z]).collect::<Vec<_>>()));
            out(format!("DUMP weights {:?}", c.weights()));
        }
        for q in 0..24 {
            let (u, v) = (d + rng.range(0.0, 1.0), d + rng.range(0.0, 1.0));
            let step = STEPS[rng.below(STEPS.len())];
            let jet = c.ders(u, v);
            let n = jet.du.cross(jet.dv).normalize();
            {
                let tol = Tol::witness();
                let eps = tol.eps();
                let band = Band::linear(tol).unwrap();
                let pt = jet.point + n * (step * eps);
                if std::env::var("U2_DUMP").ok().as_deref() == Some(&case.to_string()) {
                    out(format!("DUMP q{q} uv ({u:?}, {v:?}) step {step} point {:?} foot {:?}", [pt.x, pt.y, pt.z], [jet.point.x, jet.point.y, jet.point.z]));
                }
                let r = super::spline_point_incidence_as("u2_battery", &c, pt, band);
                let s = format!("{r:?}");
                let v = s.split(|c: char| c == '(' || c == '{' || c == ' ').take(2).collect::<Vec<_>>().join(":");
                out(format!("incidence\t{eps:e}\tcase{case}\tl{l}\to{o}\td{d}\tp{p}\tq{q}\tstep{step}\t{v}"));
            }
        }
    }
}
