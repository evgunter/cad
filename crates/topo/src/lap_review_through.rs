//! Reviewer probe of PR 9647, written against the API both the base and
//! the head have: a closed conic read through its join has its pieces cut
//! over `(t0 - half, t0 + half)` (`through_of`, `present_curved_as`), and
//! is continued (`continued = closed && lap && lattice`).
use super::{Axis, ChartCurve, Pieces, Surface, TURN, at, monotone_run, runs};
use geom_core::Bounds as _;
use geom_core::{Point3, Vec3};

fn circle(phi: f64) -> ChartCurve {
    // (u, v) = (cos(t + phi), sin(t + phi))
    let (s, c) = phi.sin_cos();
    let row = geom_brep::Pcurve::Harmonic {
        u: geom_brep::Channel::Free { c: at(0.0), a: at(c), b: at(-s), l: at(0.0) },
        v: geom_brep::Channel::Free { c: at(0.0), a: at(s), b: at(c), l: at(0.0) },
    };
    ChartCurve::of(row, (0.0, TURN), true).expect("a chart curve")
}

/// Every run `runs` makes of a plane's closed circle read through its
/// join, over a ladder of phases and column bands: where `monotone_run`
/// reads one as a graph, the curve is monotone on the column axis over
/// the run's parameters (`params` of its first and last members), which
/// is what `narrowed` and `graph_read` then rest on.
#[test]
fn probe_a_run_read_as_one_graph_is_monotone_over_its_parameters() {
    let plane: Surface<f64> = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let plane = plane.map_scalar(geom_core::lift::Embed);
    let half = super::CONIC_HALF_SPAN;
    let (mut read, mut bad) = (0_u32, Vec::new());
    for step in 0..400 {
        let phi = TURN * f64::from(step) / 400.0;
        let c = circle(phi);
        for through in [true, false] {
            let span = if through { (-half, half) } else { (0.0, TURN) };
            let p = Pieces::of(&c, Axis::V, span, true);
            for z in [0.02_f64, 0.035, 0.04, 0.05, 0.08] {
                for a1 in [-0.97, -0.9, -0.5] {
                    let cols = (-(z * core::f64::consts::PI).cos(), a1);
                    let Some(all) = runs(&p, &plane, cols) else { continue };
                    for run in all {
                        let Some((run, rising)) = monotone_run(&p, run, cols, None) else { continue };
                        read += 1;
                        let (ts, te) = (p.params(run.first().expect("m")).lo(), p.params(run.last().expect("m")).hi());
                        let v = |t: f64| (t + phi).sin();
                        let n = 4000;
                        let mono = (0..n).all(|k| {
                            let (t0, t1) = (ts + (te - ts) * f64::from(k) / f64::from(n), ts + (te - ts) * f64::from(k + 1) / f64::from(n));
                            let d = v(t1) - v(t0);
                            if rising { d > -1e-13 } else { d < 1e-13 }
                        });
                        if !mono {
                            bad.push((through, step, cols, run.len(), rising, ts, te));
                        }
                    }
                }
            }
        }
    }
    eprintln!("PROBE through-join circle: {read} runs read as one graph, {} not monotone over their parameters ({} of them cut over the through span, {} over the edge's own)", bad.len(), bad.iter().filter(|b| b.0).count(), bad.iter().filter(|b| !b.0).count());
    for b in bad.iter().take(5) {
        eprintln!("PROBE   not monotone: through {} phase step {} cols {:?} members {} rising {} params ({}, {})", b.0, b.1, b.2, b.3, b.4, b.5, b.6);
    }
    assert!(bad.is_empty(), "{} runs read as one graph turn back inside their parameters", bad.len());
}
