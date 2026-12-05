//! MEASUREMENT ONLY (embed/wedge-trace): a face curling back over its
//! neighbour. `WT_ROUTE` / `WT_STRIP` switch the prototype.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use geom_core::{Arc2, Band, Interval, Point2, Tol};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::LeafBody as _;

fn row<T>(h: f64, scalar: &str)
where
    T: geom_core::Decide
        + geom_core::Certifies
        + geom_core::CertifiedBounds
        + topo::AtRestPolicy
        + geom_brep::ScalarLanes
        + geom_core::Real,
{
    let tol = Tol::witness();
    let p = |x: f64, y: f64| Point2::new(x, y).map(T::from_f64);
    let c = h / 2.0;
    let r = (0.85f64 * 0.85 + c * c).sqrt();
    let lp = RawLoop::new([
        (p(0.0, 0.0), Segment::Line),
        (
            p(2.0, 0.0),
            Segment::Arc(Arc2 {
                centre: p(1.15, c),
                radius: T::from_f64(r),
                sweep: T::from_f64(core::f64::consts::PI),
            }),
        ),
        (p(0.3, h), Segment::Line),
    ]);
    let head = format!("CURL h={h:e} scalar={scalar}");
    let prof = match Profile::new(SketchPlane::<T>::xy(), vec![lp]).validate(tol) {
        Ok(v) => v,
        Err(e) => return println!("{head} | profile refuses: {e:?}"),
    };
    let built = match extrude(&prof, Extrusion::Distance { depth: T::from_f64(1.0), side: ExtrudeSide::Along }, tol) {
        Ok(b) => b,
        Err(e) => return println!("{head} | extrude refuses: {e:?}"),
    };
    let body = built.body.into_body();
    let g = match topo::geometric(&body, tol) {
        Ok(g) => g,
        Err(v) => return println!("{head} | tier 3 refuses: {v:?}"),
    };
    let rep = topo::clearance::embedded(
        &g,
        body.faces().map(|(k, _)| k).collect(),
        Band::linear(tol).unwrap(),
        topo::clearance::Budgets { max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 },
    );
    let r = &rep.receipt;
    let v = format!("{:?}", rep.verdict);
    println!(
        "{head} | {} | cand={} disch={} refused={} splits={} cert={}",
        &v[..v.len().min(400)], r.candidates, r.discharged, r.refused, r.splits, r.certified
    );
}

#[test]
fn curl_back() {
    for h in [1e-2, 1e-6, 5e-8, 2e-8, 5e-9, 0.0] {
        for s in ["f64", "Interval"] {
            let _ = std::panic::catch_unwind(|| match s {
                "f64" => row::<f64>(h, s),
                _ => row::<Interval>(h, s),
            })
            .map_err(|_| println!("CURL h={h:e} scalar={s} | PANIC"));
        }
    }
}
