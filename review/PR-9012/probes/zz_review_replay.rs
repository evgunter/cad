//! Review probe (PR 9012): one stated body replayed through the public door.
#![allow(clippy::all, clippy::pedantic, clippy::restriction)]
use std::sync::Arc;

use geom::{NurbsSurface, Surface};
use geom_brep::read_point_incidence;
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3};

#[test]
fn review_replay() {
    let text = std::fs::read_to_string(std::env::var("REVIEW_REPLAY").expect("REVIEW_REPLAY")).unwrap();
    let rows: Vec<Vec<f64>> = text
        .lines()
        .map(|l| l.split_whitespace().map(|x| x.parse().unwrap()).collect())
        .collect();
    let (pu, pv, _nu, _nv) = (rows[0][0] as usize, rows[0][1] as usize, rows[0][2] as usize, rows[0][3] as usize);
    let chart = NurbsSurface::new(
        KnotVector::clamped(rows[1].clone(), pu).unwrap(),
        KnotVector::clamped(rows[2].clone(), pv).unwrap(),
        rows[4].chunks(3).map(|c| Point3::new(c[0], c[1], c[2])).collect(),
        rows[3].clone(),
    )
    .unwrap();
    let surface = Surface::Nurbs(Arc::new(chart));
    for (name, row) in [("point", 5), ("foot", 6)] {
        let q = Point3::new(rows[row][0], rows[row][1], rows[row][2]);
        for eps in [1e-12, 1e-11, 1e-9] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            let read = read_point_incidence(q, &surface, band);
            let text: String = format!("{read:?}").chars().take(330).collect();
            eprintln!("REPLAY {name} eps={eps:e}: {text}");
        }
    }
}
