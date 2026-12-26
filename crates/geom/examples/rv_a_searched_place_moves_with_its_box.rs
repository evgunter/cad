//! Review probe of PR 11677: a reading at a searched place, final over a box,
//! which a part of the box decides. The search reads the middle of the box, so
//! the place that it draws, and the length read there, move with the box.
#![allow(clippy::unwrap_used, clippy::print_stdout, clippy::panic, missing_docs)]

use geom::Curve3;
use geom::one_foot::{FootSearch, admit, search, with_reads};
use geom_core::k_stats::decide_bound;
use geom_core::solved::decide_reaching_signed;
use geom_core::test_support::StandIn;
use geom_core::{Band, Interval, Margin, Point3, Real, UnitVec3};

fn main() {
    for eps in [1e-9, 1e-6] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        println!("== eps {eps:e}");
        let line = Curve3::<Interval>::Line(geom::Line {
            origin: Point3::origin(),
            dir: UnitVec3::exact_x(),
        });
        // A point past the feature at 0.5 by `lo` to `hi` eps, 0.3 off the line.
        let read = |lo: f64, hi: f64, side: f64| {
            let (a, b) = (0.5 + side * lo * eps, 0.5 + side * hi * eps);
            let q = Point3::new(
                Interval::from_bounds(a.min(b), a.max(b)),
                Interval::from_f64(0.3),
                Interval::zero(),
            );
            let found = with_reads(&line, |reads| search(reads, q, 0.5, None, band, 1e3));
            let FootSearch::Root(found) = found else {
                panic!("a foot");
            };
            let (t, bound) = admit::<Interval>(
                &found,
                q,
                &|s| {
                    let (c, d1) = line.ders1(s);
                    (c, d1, line.deriv2(s))
                },
                band,
            )
            .unwrap();
            let at = t - Interval::from_f64(0.5);
            let sign = decide_reaching_signed(StandIn::Reading, at, bound.along(), band)
                .map_err(|e| if e.terminal_sliver { "FINAL" } else { "split" });
            let claim = decide_bound(
                StandIn::Reading,
                Margin::of(at).either_way(bound.along()),
                band,
            )
            .map_err(|e| {
                if e.erased().terminal_sliver {
                    "FINAL"
                } else {
                    "split"
                }
            });
            println!(
                "  {side:+} [{lo}, {hi}] eps: drawn at {:.3} eps, reach {:?}: sign {sign:?}, claim {claim:?}",
                (found.candidate() - 0.5) / eps,
                bound.along()
            );
        };
        for side in [1.0, -1.0] {
            read(9.0, 10.6, side);
            read(9.8, 10.6, side);
            read(10.2, 10.6, side);
            read(10.4, 10.6, side);
            read(10.5, 10.6, side);
        }
    }
}
