//! Reviewer probes of PR 11587 on the cylinder's lane.
use super::*;

fn read(loops: &[&[TrimEdgeQ]], band: Band, window: RoundWindow) -> (Result<super::super::super::run::LaneRun, PropsError>, usize) {
    crate::props::quad::work_spent_by(|| {
        rotational_cut_face_rounds::<f64>(&unit_face(loops), band, window, &mut |_, _| Ok(false))
    })
}

fn why(e: &PropsError) -> String {
    match e {
        PropsError::Escalated { cause, .. } => format!("Escalated({:?}, {})", cause.predicate,
            if cause.terminal_sliver { "in band" } else { "straddle" }),
        o => format!("{o:?}").chars().take(50).collect(),
    }
}

/// Claims 1, 2, 4, 6: the ringed rectangle over radii about and off the band.
#[test]
fn cylinder_rings() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let (eps, k) = (tol.eps(), tol.k());
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let (mut worst, mut worst_ms) = ((0, 0), 0.0f64);
    let mut radii: Vec<f64> = (0..240).map(|i| 0.04 * 10f64.powf(-f64::from(i) / 24.0)).collect();
    for w in [0.5, 0.99, 0.999_999, 1.0, 1.000_001, 1.01, 2.0, 0.9 * k, 0.99 * k, 0.999_999 * k, k, k * (1.0 + 1e-9), 1.000_001 * k, 1.01 * k, 1.5 * k, 3.0 * k] {
        radii.push(2.0 * w * eps);
    }
    for (i, r) in radii.iter().copied().enumerate() {
        for level in [0.05, 0.2, 0.5, 0.77, 0.95] {
            for hole in [true, false] {
                let [outer, ring] = rectangle_with_circle(hole, 0.0, (r, level));
                let loops: [&[TrimEdgeQ]; 2] = [&outer, &ring];
                let (at0, s0) = read(&loops, band, RoundWindow::at(0));
                let t = std::time::Instant::now();
                let (got, spent) = read(&loops, band, RoundWindow::first_enclosure());
                let ms = t.elapsed().as_secs_f64() * 1e3;
                worst_ms = worst_ms.max(ms);
                let w = r / 2.0 / eps;
                match got {
                    Ok(run) => {
                        assert!(hole, "r {r:e} at {level}: a ring wound with its face was read");
                        assert!(w > k * (1.0 - 1e-6), "r {r:e} at {level}: decided in the band, w {w}");
                        worst = worst.max((run.rounds, spent));
                        let want = 2.0 - core::f64::consts::PI * r * r;
                        let near = |x: Interval| x.lo() - 1e-15 <= want && want <= x.hi() + 1e-15;
                        assert!(near(run.bounds.flux) && near(run.bounds.area), "r {r:e}: {run:?}");
                        *tally.entry(format!("ok rounds {}", run.rounds)).or_default() += 1;
                        if let Ok(z) = at0 {
                            assert_eq!((format!("{:?}", z.bounds), z.rounds, z.spent, z.next_cost, z.end), (format!("{:?}", run.bounds), run.rounds, run.spent, run.next_cost, run.end));
                            assert_eq!(s0, spent);
                        }
                    }
                    Err(e) => {
                        let e = why(&e);
                        if i >= 240 || spent > 100_000 { println!("w {w:.9} eps level {level} hole {hole}: {e} spent {spent} {ms:.1} ms"); }
                        *tally.entry(format!("hole {hole} {e}")).or_default() += 1;
                    }
                }
            }
        }
    }
    println!("eps {eps:e}: worst (rounds, spent) {worst:?}, {worst_ms:.1} ms");
    for (k, n) in tally { println!("  {n:5} {k}"); }
}

/// Claim 5: the ringed rectangle whole, and cut in two through its ring.
#[test]
fn a_reading_is_the_same_however_the_face_is_cut() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let pi = core::f64::consts::PI;
    for r in [0.1, 1e-3, 3e-4, 1e-4, 3e-5, 1e-5, 1e-6, 1e-7, 4e-8] {
        if r / 2.0 < 1.5 * tol.k() * tol.eps() { continue; }
        let level = 0.2;
        let [outer, ring] = rectangle_with_circle(true, 0.0, (r, level));
        let (whole, _) = read(&[&outer, &ring], band, RoundWindow::first_enclosure());
        let rim = |v: f64, a: f64, b: f64, fwd: bool| rim_q(v, (a, b), fwd, 0.0);
        let rule = |u: f64, a: f64, b: f64, fwd: bool| ruling_q(u, (a, b), fwd, 0.0);
        let arc = |from: f64| TrimEdgeQ {
            u: chan(1.0, r, 0.0, 0.0), v: chan(level, 0.0, r, 0.0),
            t0: pt(from), t1: pt(from + pi), forward: false,
            trig0: crate::props::trig::trig_at_limit(pt(from)),
            trig1: Some(crate::props::trig::trig_at_limit(pt(from + pi))), env: pt(0.0),
        };
        // Left of u = 1: up the cut past the ring's left half.
        let left = vec![rim(0.0, 0.0, 1.0, true), rule(1.0, 0.0, level - r, true), arc(pi / 2.0),
            rule(1.0, level + r, 1.0, true), rim(1.0, 0.0, 1.0, false), rule(0.0, 0.0, 1.0, false)];
        let right = vec![rim(0.0, 1.0, 2.0, true), rule(2.0, 0.0, 1.0, true), rim(1.0, 1.0, 2.0, false),
            rule(1.0, level + r, 1.0, false), arc(-pi / 2.0), rule(1.0, 0.0, level - r, false)];
        let (l, _) = read(&[&left], band, RoundWindow::first_enclosure());
        let (g, _) = read(&[&right], band, RoundWindow::first_enclosure());
        match (whole, l, g) {
            (Ok(w), Ok(l), Ok(g)) => {
                let sum = l.bounds.flux + g.bounds.flux;
                let want = 2.0 - pi * r * r;
                assert!(sum.lo() - 1e-14 <= want && want <= sum.hi() + 1e-14, "{sum:?}");
                println!("r {r:e}: whole reads {} (rounds {}), cut in two reads {} (rounds {}, {}): ratio {:.2}",
                    w.spent, w.rounds, l.spent + g.spent, l.rounds, g.rounds, w.spent as f64 / (l.spent + g.spent) as f64);
            }
            other => println!("r {r:e}: {other:?}"),
        }
    }
}
