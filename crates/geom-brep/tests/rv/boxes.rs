//! Review probe (PR 10761, narrow read): a line held as a box, its origin and
//! its direction both wide, against the charts of `compare.rs`. What the box
//! answers every member drawn has to answer; and a member refused where the
//! box answered, or answered where the box was refused, with nothing left on
//! the box's record, is counted.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, clippy::disallowed_methods)]
#[path = "compare.rs"]
mod compare;
use geom_brep::curve_face::line_patch::{read_measured, Measure, PatchCrossing, PatchRefusal};
use geom_core::{k_stats::detached, Band, Interval, Point3, Real, Sign, UnitVec3, Vec3};
use test_utils::fuzz::Rng;

fn signs<T>(f: &[PatchCrossing<T>]) -> (usize, usize) {
    let p = f.iter().filter(|c| c.incidence == Sign::Positive).count();
    (p, f.len() - p)
}

#[test]
fn boxes() {
    let secs: f64 = std::env::var("RV_SECS").map_or(40.0, |x| x.parse().unwrap());
    let seed: u64 = std::env::var("RV_SEED").map_or(1, |x| x.parse().unwrap());
    let from = std::time::Instant::now();
    let on = |x: f64| <Interval as Real>::from_f64(x);
    let (mut boxes, mut ok, mut refused, mut members, mut wrong, mut stopped, mut silent, mut quiet) = (0, 0, 0, 0, 0, 0, 0, 0);
    let only: Option<u64> = std::env::var("RV_CASE").ok().map(|x| x.parse().unwrap());
    for case in only.unwrap_or(0).. {
        if only.is_some_and(|k| k != case) { break; }
        if from.elapsed().as_secs_f64() > secs { break; }
        let mut rng = Rng::from_seed(seed.wrapping_mul(7_000_003).wrapping_add(case));
        let kind = [0, 1, 2, 4][rng.below(4)];
        let Some((name, c)) = compare::chart(&mut rng, kind) else { continue };
        let wide = c.fixture_at(on);
        let ((a, b), (e, f)) = (c.knot_values_u().domain(), c.knot_values_v().domain());
        for l in 0..4 {
            let j = c.ders(rng.range(a, b), rng.range(e, f));
            let t = j.du * rng.range(-1.0, 1.0) / j.du.norm().max(1e-30) + j.dv * rng.range(-1.0, 1.0) / j.dv.norm().max(1e-30);
            let d = if rng.below(4) == 0 { compare::way(&mut rng) } else { t.normalize() + compare::way(&mut rng) * rng.log_uniform(1e-3, 1.0) };
            if !(d.norm() > 1e-12) { continue; }
            let d = d.normalize();
            let r = rng.log_uniform(1e-13, 1e-3);
            let q = if rng.below(2) == 0 { 0.0 } else { r };
            let o = j.point + compare::way(&mut rng) * rng.log_uniform(1e-10, 1e-2);
            let eps = [1e-6, 1e-9, 1.37e-12][rng.below(3)];
            let band = Band::new(eps, 10.0 * eps).unwrap();
            let span = (-rng.log_uniform(1e-2, 4.0), rng.log_uniform(1e-2, 4.0));
            let w = |x: f64, r: f64| Interval::from_bounds(x - r, x + r);
            let line = geom::Line {
                origin: Point3::new(w(o.x, r), w(o.y, r), w(o.z, r)),
                dir: UnitVec3::squared(Vec3::new(w(d.x, q), w(d.y, q), w(d.z, q))),
            };
            let (got, rec) = detached(|| read_measured(&line, (on(span.0), on(span.1)), &wide, band, &mut Measure::default()));
            let empty = rec.recorded().escalations.is_empty();
            boxes += 1;
            if only.is_some() { println!("BOX {case}.{l} {name} eps {eps:e} r {r:e} span {span:?} o {o:?} d {d:?} left nothing: {empty}: {got:?}"); }
            let have = match &got { Ok(f) => { ok += 1; Some(signs(f)) } Err(PatchRefusal::Stretches { .. } | PatchRefusal::Whole(_)) => { refused += 1; None } };
            quiet += usize::from(have.is_none() && empty);
            let mut told = false;
            for _ in 0..6 {
                let mut m = |x: f64, r: f64| x + rng.range(-1.0, 1.0) * r;
                let own = geom::Line {
                    origin: Point3::new(m(o.x, r), m(o.y, r), m(o.z, r)),
                    dir: UnitVec3::squared(Vec3::new(m(d.x, q), m(d.y, q), m(d.z, q))),
                };
                members += 1;
                let says = read_measured(&own, span, &c, band, &mut Measure::default());
                if only.is_some() { println!("  MEMBER {:?} {says:?}", own.origin); }
                match (&have, says) {
                    (Some(h), Ok(f)) if signs(&f) != *h => { wrong += 1; println!("WRONG {case}.{l} {name} eps {eps:e} r {r:e} q {q:e}: box {h:?}, member {:?}", signs(&f)); }
                    (Some(_), Err(_)) if empty => { stopped += 1; println!("STOPPED {case}.{l} {name} eps {eps:e} r {r:e} q {q:e}"); }
                    (None, Ok(_)) if empty && !told => { told = true; silent += 1; println!("SILENT {case}.{l} {name} eps {eps:e} r {r:e} q {q:e}"); }
                    _ => {}
                }
            }
        }
    }
    println!("BOXES {boxes}: answered {ok}, refused {refused} ({quiet} with nothing left), members {members}, WRONG {wrong}, STOPPED {stopped}, SILENT {silent}");
}
