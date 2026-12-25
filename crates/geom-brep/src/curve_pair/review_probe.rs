//! Review probes of PR 11135: a pair met over boxes of width, its answer and
//! its whole record printed, to be compared with the merge base's.
use super::span::Span;
use geom::Curve3;
use geom_core::sym::{ParamSymbol, SymRetry, with_session_retry};
use geom_core::{Band, Interval, Point3, Real, Size, Sym, SymBudget, SymRules, Vec3};

type S = Sym<Interval>;
fn c(x: f64) -> S {
    S::from_f64(x)
}
fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

fn pairs(what: &str, build: impl Fn(&dyn Fn(u32, f64) -> S) -> [(Curve3<S>, (S, S)); 2]) {
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 32,
    };
    for half in [0.0, 1e-10, 1e-9, 1e-8, 1e-6, 1e-4, 1e-2] {
        let _ = with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
            let p = |id: u32, x: f64| {
                let (lo, hi) = (x - half, x + half);
                S::param_over(ParamSymbol::new(id.into()), Interval::from_bounds(lo, hi), lo, hi)
            };
            let [(a, sa), (b, sb)] = build(&p);
            let got = geom_core::k_stats::sealed(|| {
                super::meet(&Span::new(&a, sa), &Span::new(&b, sb), band())
            });
            let answer = match got.look() {
                Ok(m) => format!("ok {} points", m.points.len()),
                Err(e) => format!("REFUSED {:?}", e.fault).chars().take(170).collect(),
            };
            let rec = got.recorded();
            let mut esc = std::collections::BTreeMap::<String, usize>::new();
            for e in &rec.escalations {
                *esc.entry(format!("{:?}", e.source.predicate)).or_default() += 1;
            }
            let mut verdicts = std::collections::BTreeMap::<String, usize>::new();
            for v in &rec.verdicts {
                *verdicts.entry(format!("{}{:?}", v.predicate, v.sign)).or_default() += 1;
            }
            println!("ROW {what} half={half:e}: {answer}\nROW   escalations {esc:?}\nROW   verdicts {verdicts:?}");
        });
    }
}

fn v(x: f64, y: f64, z: f64) -> Vec3<S> {
    Vec3::new(c(x), c(y), c(z))
}

#[test]
fn crossing_arcs() {
    pairs("crossing", |p| {
        let (r, s, x) = (p(1, 1.25), p(2, 0.75), p(3, 0.3));
        let o = Point3::new(x, c(0.0), c(0.0));
        let ex = v(1.0, 0.0, 0.0);
        let a = Curve3::circle(o, v(0.0, 0.0, 1.0), Size::fixture(r), ex);
        let b = Curve3::circle(o + ex * (r + s), v(0.0, 0.8, 0.6), Size::fixture(s), -ex);
        let span = (c(-0.5), c(1.0));
        [(a, span), (b, span)]
    });
}

#[test]
fn arcs_sharing_an_end() {
    pairs("end", |p| {
        let (r, s, x) = (p(1, 1.25), p(2, 0.75), p(3, 0.3));
        let o = Point3::new(x, c(0.0), c(0.0));
        let ex = v(1.0, 0.0, 0.0);
        let a = Curve3::circle(o, v(0.0, 0.0, 1.0), Size::fixture(r), ex);
        let b = Curve3::circle(o + ex * (r + s), v(0.0, 0.8, 0.6), Size::fixture(s), -ex);
        let span = (c(0.0), c(1.0));
        [(a, span), (b, span)]
    });
}

#[test]
fn line_and_arc() {
    pairs("line", |p| {
        let (r, x) = (p(1, 1.25), p(3, 0.3));
        let o = Point3::new(x, c(0.0), c(0.0));
        let ex = v(1.0, 0.0, 0.0);
        let a = Curve3::circle(o, v(0.0, 0.0, 1.0), Size::fixture(r), ex);
        let b = Curve3::line(
            o + ex * r - v(0.0, 0.36, 0.48),
            geom_core::UnitVec3::squared(v(0.0, 0.6, 0.8)),
        );
        [(a, (c(-0.5), c(1.0))), (b, (c(0.0), c(1.0)))]
    });
}

#[test]
fn coplanar_ellipse_and_circle() {
    pairs("ellipse", |p| {
        let (r, s, x) = (p(1, 1.0), p(2, 0.5), p(3, 0.3));
        let o = Point3::new(x, c(0.0), c(0.0));
        let (ex, ez) = (v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0));
        let a = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(o, ez, ex),
            Size::fixture(r * c(2.0)),
            Size::fixture(r),
        ));
        // Through the end of the major axis, meeting it at an angle.
        let b = Curve3::circle(o + v(0.0, 0.0, 0.0) + ex * (r * c(2.0)) + v(0.0, 1.0, 0.0) * s, ez, Size::fixture(s), v(0.0, -1.0, 0.0));
        [(a, (c(-0.5), c(0.5))), (b, (c(-0.5), c(0.5)))]
    });
}

/// `ReachRead::FoldBinds` where the arm is the points' reach in another
/// spelling: what the reading leaves on the node's record, by the box.
#[test]
fn a_fold_at_its_reach() {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    for half in [0.0, 1e-8, 1e-6, 1e-4, 1e-2] {
        let _ = with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
            let p = |id: u32, x: f64| {
                let (lo, hi) = (x - half, x + half);
                S::param_over(ParamSymbol::new(id.into()), Interval::from_bounds(lo, hi), lo, hi)
            };
            let (r, t, h) = (p(1, 1.25), p(2, 0.4), p(3, 0.7));
            let round = v(1.0, 0.0, 0.0) * (r * t.cos()) + v(0.0, 1.0, 0.0) * (r * t.sin());
            let level = v(1.0, 0.0, 0.0) * r + v(0.0, 0.0, 1.0) * h;
            for (what, far, arm) in [
                ("turned", round.norm(), r),
                ("sum", (level - v(0.0, 0.0, 1.0) * h).norm(), r),
                ("product", (r + h) * (r - h), r.powi(2) - h.powi(2)),
            ] {
                let lever = geom_core::test_support::fixture_lever::<S>;
                let got = geom_core::k_stats::sealed(|| {
                    crate::ReachBounds::exact(lever(far)).folded(lever(arm)).above(band()).is_some()
                });
                println!(
                    "ROW fold {what} half={half:e}: {} verdicts {:?} escalations {}",
                    got.look(),
                    got.recorded().verdicts.iter().map(|v| v.sign).collect::<Vec<_>>(),
                    got.recorded().escalations.len()
                );
            }
        });
    }
}

fn ask(what: &str, m: S) {
    for bound in [true, false] {
        let t = std::time::Instant::now();
        let m = geom_core::Margin::of(m);
        let at = geom_core::test_support::StandIn::Reading;
        let got = if bound {
            geom_core::k_stats::decide(at, m.hull_bound(), band()).ok()
        } else {
            geom_core::k_stats::decide(at, m, band()).ok()
        };
        println!("ROW {what}: as a bound {bound}: {got:?} in {:?}", t.elapsed());
    }
}

/// Floors the change leaves as values, timed at zero width in a frame two
/// parameters turn: `EdgePairPose::Clear`'s (`Polish::closest`) and
/// `SeparatingRead::Apart`'s shape (two covers' ranges along a direction).
fn siblings(which: u8) {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let _ = with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
        let p = |id: u32, x: f64| {
            S::param_over(ParamSymbol::new(id.into()), Interval::from_f64(x), x, x)
        };
        let (r, s, x, tilt) = (p(1, 1.25), p(2, 0.75), p(3, 0.3), p(4, 0.4));
        let (u, w) = (p(5, 0.7), p(6, 0.35));
        let (ex, ey, ez) = (v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0));
        let x1 = ex * u.cos() + ey * u.sin();
        let ey = ey * u.cos() - ex * u.sin();
        let (ex, ez) = (x1 * w.cos() + ez * w.sin(), ez * w.cos() - x1 * w.sin());
        let o = Point3::new(x, c(0.0), c(0.0));
        let a = Curve3::circle(o, ez, Size::fixture(r), ex);
        let axis = ey * tilt.cos() + ez * tilt.sin();
        let b = Curve3::circle(o + ex * (r + s), axis, Size::fixture(s), -ex);
        if which == 0 {
            let q = a.eval(c(0.0));
            ask("Clear", (b.clearance(q).unwrap() - c(1e-8)).max(c(0.0)));
        } else {
            let of = |k: &Curve3<S>, t0: f64, t1: f64| {
                k.cover_over(geom::cover::ParamWindow::new(c(t0), c(t1))).ok().unwrap()
            };
            let (ca, cb) = (of(&a, -0.5, 1.0), of(&b, 0.0, 1.0));
            let from = a.eval(c(-0.5));
            let dir = (b.eval(c(0.0)) - a.eval(c(1.0))).normalize();
            let ((al, ah), (bl, bh)) = (ca.range_along(from, dir), cb.range_along(from, dir));
            ask("Apart", (bl - ah).max(al - bh) - c(2e-8));
        }
    });
}

#[test]
fn sibling_clear() {
    siblings(0);
}
#[test]
fn sibling_apart() {
    siblings(1);
}
