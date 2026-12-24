//! **Review rows of PR 10306's fix pass** (head `f6f2d8c33`; never merge
//! this file as it stands).

#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use geom_core::k_stats::{Bracket, Recorded};

fn keys() -> (Band, Tol) {
    let tol = Tol::witness();
    (Band::linear(tol).unwrap(), tol)
}

fn recorded<R>(work: impl FnOnce() -> R) -> (R, Recorded) {
    let bracket = Bracket::open();
    let out = work();
    (out, bracket.finish())
}

fn brick() -> Body<f64> {
    crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), keys().1)
}

fn ask(sel: &SolidFaces<'_, f64>, q: (f64, f64, f64), band: Band) -> String {
    let q = Point3::new(q.0, q.1, q.2);
    format!("{:?}", point_in_solid_faces(sel, q, band, keys().1))
}

/// **Two threads that ask one selection at once, at one band or at two,
/// each answer and record as a selection of its own would.** Holds.
#[test]
fn two_threads_asking_one_selection_at_once_record_as_a_selection_each() {
    let body = brick();
    let q = (2.0, 0.5, 0.5);
    let wide = Band::new(1e-8, 1e-5).unwrap();
    for bands in [[keys().0, keys().0], [keys().0, wide]] {
        for _ in 0..50 {
            let shared = SolidFaces::of_body(&body).unwrap();
            let gate = std::sync::Barrier::new(2);
            let got: Vec<_> = std::thread::scope(|s| {
                let asked: Vec<_> = bands
                    .iter()
                    .map(|&band| {
                        let (shared, gate) = (&shared, &gate);
                        s.spawn(move || {
                            gate.wait();
                            recorded(|| ask(shared, q, band))
                        })
                    })
                    .collect();
                asked.into_iter().map(|t| t.join().unwrap()).collect()
            });
            for (got, band) in got.into_iter().zip(bands) {
                let fresh = SolidFaces::of_body(&body).unwrap();
                assert_eq!(got, recorded(|| ask(&fresh, q, band)));
            }
        }
    }
}
