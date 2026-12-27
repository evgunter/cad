//! Reviewer's harness for PR 11816: a round loft whose radius, or height, is a
//! box, measured at `Sym<Interval>` and `Interval`; and at no width.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::print_stdout, clippy::disallowed_methods)]
use core::f64::consts::{PI, TAU};
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point2, Point3, Real, Sym, SymBudget, Tol};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
fn run<T: Decide + topo::AtRestPolicy + topo::CertifiedPolicy + geom_core::CertifiedBounds>(what: &str, r: T, h: T, taper: f64, arcs: usize, truth: (f64, f64)) {
    let tol = Tol::witness();
    let section = |z: T, k: f64| {
        let s = TAU / arcs as f64;
        let chain = (0..arcs).map(|i| { let t = s * i as f64 + 0.3; (Point2::new(r * T::from_f64(k * t.cos()), r * T::from_f64(k * t.sin())), T::from_f64((s / 4.0).tan())) }).collect();
        Profile::new(SketchPlane::xy_at(Point3::new(T::zero(), T::zero(), z)), vec![bulge_loop(chain)]).validate(tol).map_err(|e| format!("section {e:?}"))
    };
    let out = (|| -> Result<String, String> {
        let sections = [section(T::zero(), 1.0)?, section(h, taper)?];
        let l = sweep::test_support::loft_profiles_construction(&sections, &sweep::LoftMatch::InOrder, 1, tol).map_err(|e| format!("loft {e:?}"))?;
        let t = std::time::Instant::now();
        let m = topo::test_support::measure_unvalidated(&l.body, tol, topo::test_support::pinned_resolution(tol)).map_err(|e| format!("measure {e:?}"))?;
        let (lo, hi) = m.enclosure.volume_bracket().ends().ok_or("refused")?.pair();
        Ok(format!("stop {:?} [{lo:.12}, {hi:.12}] width {:.4e} pad {:.4e} truth's {:.4e} ratio {:.3} holds {} {:.0}ms", m.stop, hi - lo, m.enclosure.volume_pad, truth.1 - truth.0, (hi - lo) / (truth.1 - truth.0), lo <= truth.0 + 1e-15 * truth.0 && truth.1 * (1.0 - 1e-15) <= hi, t.elapsed().as_secs_f64() * 1e3))
    })();
    println!("BOX {what} arcs {arcs} taper {taper}: {}", out.unwrap_or_else(|e| format!("ERR {e:.200}")));
}
fn main() {
    let v = |r: f64, h: f64, k: f64| PI / 3.0 * h * r * r * (1.0 + k + k * k);
    for arcs in [2, 3] {
        for taper in [1.0, 0.6] {
            for half in [0.0, 1e-9, 1e-6, 1e-4, 1e-2, 0.1] {
                for tall in [false, true] {
                    let x = Interval::from_bounds(1.0 - half, 1.0 + half);
                    let truth = if tall { (v(1.0, 1.0 - half, taper), v(1.0, 1.0 + half, taper)) } else { (v(1.0 - half, 1.0, taper), v(1.0 + half, 1.0, taper)) };
                    let name = format!("half {half:e} tall {tall}");
                    let one = Interval::from_bounds(1.0, 1.0);
                    if half == 0.0 { run::<Interval>(&format!("Interval {name}"), one, one, taper, arcs, truth) }
                    geom_core::sym::with_session(SymBudget { max_terms: 4096, max_degree: 32 }, || {
                        let p: Sym<Interval> = Sym::param_over(ParamSymbol::new(1), x, 1.0 - half, 1.0 + half);
                        let one = Sym::<Interval>::from_f64(1.0);
                        if tall { run(&format!("Sym {name}"), one, p, taper, arcs, truth) } else { run(&format!("Sym {name}"), p, one, taper, arcs, truth) }
                    });
                }
            }
        }
    }
}
