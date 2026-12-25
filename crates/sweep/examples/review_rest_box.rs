//! A review probe: a seat with an arc, over a box (`Interval`), by the
//! box's half width. Run on two trees and compare.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::collections::BTreeMap;
use std::sync::Arc;

use geom_core::{
    Arc2, Decide, Interval, ParamSymbol, Point2, RigidMotion, Sym, SymBudget, Tol, Vec3,
};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestPolicy, FinishedBody, Isometry};

type Boxed = Sym<Interval>;

fn seat<T: Decide + AtRestPolicy>(x: T, half: f64) -> String {
    let tol = Tol::witness();
    let f = T::from_f64;
    let p = |x: f64, y: f64| Point2::new(f(x), f(y));
    let swept = |outline: profile::ProfileLoop<T>, x: T, z: f64| {
        let profile = Profile::new(SketchPlane::<T>::xy(), vec![outline])
            .validate(tol)
            .expect("the profile validates");
        let along = Extrusion::straight(f(0.5), ExtrudeSide::Along);
        let leaf = extrude(&profile, along, tol).expect("it extrudes").body;
        let body = topo::take::<T>(&Arc::new(leaf), tol).expect("it finishes");
        let by = RigidMotion::translation(Vec3::new(x, f(0.0), f(z))).unwrap();
        FinishedBody::moved_by(&*body, &Isometry::Proper(by), tol).expect("it moves")
    };
    let quarter = Segment::Arc(Arc2 {
        centre: p(0.0, 0.0),
        radius: f(0.25),
        sweep: T::pi() * f(0.5),
    });
    let round = RawLoop::new([
        (p(0.25, 0.0), quarter),
        (p(0.0, 0.25), Segment::Line),
        (p(0.0, 0.0), Segment::Line),
    ]);
    let w = half;
    let square = RawLoop::new([
        (p(-w, -0.5), Segment::Line),
        (p(0.5, -0.5), Segment::Line),
        (p(0.5, 0.5), Segment::Line),
        (p(-w, 0.5), Segment::Line),
    ]);
    let mut assembled = topo::Assembled::<T>::new();
    for body in [swept(round, f(0.0), 0.0), swept(square, x, 0.5)] {
        assembled.graft_finished(&body, None, tol).unwrap();
    }
    match T::finish_assembled(assembled, tol) {
        Err(_) => "not finished".into(),
        Ok(done) => {
            let mut m = BTreeMap::new();
            for e in &done.findings {
                let s = format!("{e:?}");
                let head = |s: &str| {
                    s.chars()
                        .take_while(|c| c.is_alphanumeric())
                        .collect::<String>()
                };
                let sub = s
                    .split_once("contact: ")
                    .or_else(|| s.split_once("reason: "))
                    .or_else(|| s.split_once("ChartRegion("))
                    .map(|(_, r)| head(r))
                    .unwrap_or_default();
                *m.entry(format!("{}/{sub}", head(&s))).or_insert(0) += 1;
            }
            format!("{m:?}")
        }
    }
}
fn main() {
    // The square's near side: clear of the round, or flush with its flat.
    for w in [0.5, 0.0, -0.1] {
        println!("near side at {}: point {}", -w, seat::<f64>(0.0, w));
        for half in [1e-11, 1e-8, 1e-4, 1e-2] {
            let budget = SymBudget {
                max_terms: 4096,
                max_degree: 128,
            };
            let said = std::panic::catch_unwind(|| {
                geom_core::sym::with_session(budget, || {
                    seat(
                        Boxed::param_over(
                            ParamSymbol::new(1),
                            Interval::from_bounds(-half, half),
                            -half,
                            half,
                        ),
                        w,
                    )
                })
                .0
            });
            println!(
                "  box ±{half:e}: {}",
                said.unwrap_or_else(|_| "panicked in the build".into())
            );
        }
    }
}
