//! Reviewer's harness: a face's held rims handed to its image under a rigid
//! motion, as `KeptSign::moved` hands them, against the image read afresh.
#![allow(clippy::unwrap_used, clippy::print_stdout, clippy::cast_precision_loss)]
use geom_brep::props::quad::{PatchNet, RoundWindow, TrimChord, trimmed_patch_face_rounds};
use geom_core::{Band, Tol, interval::Interval, spline::KnotVector, test_support::RawEnds as _};
fn main() {
    let iv = |x: f64| Interval::from_bounds(x, x);
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let w = [1.0, 0.7, 1.3, 0.9];
    let point = |i: usize, j: usize| {
        let (x, y) = (i as f64 / 3.0, j as f64 / 3.0);
        [x + 0.07 * (3.0 * x + y).sin(), y + 0.05 * (2.0 * x - 5.0 * y).cos(), 0.4 + 0.3 * (4.0 * x + 2.0 * y).sin()]
    };
    let ws: Vec<f64> = (0..16).map(|k| w[k / 4]).collect();
    let corners = [(0.1, 0.2), (0.9, 0.2), (0.9, 0.8), (0.1, 0.8)];
    let chords: Vec<TrimChord> = (0..4).map(|i| {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        TrimChord { a: (iv(a.0), iv(a.1)), b: (iv(b.0), iv(b.1)), piece: None, forward: true, env: iv(0.0) }
    }).collect();
    let band = Band::linear(Tol::witness()).unwrap();
    for far in [0.0, 1.0, 100.0, 1e4, 1e6] {
        let (s, c) = 0.3f64.sin_cos();
        let map = |p: [f64; 3]| [c * p[0] - s * p[1] + far, s * p[0] + c * p[1] - 0.37 * far, p[2] + 0.71 * far];
        let read = |moved: bool, held| {
            let about = if moved { map([0.0; 3]) } else { [0.0; 3] };
            let control: Vec<_> = (0..16).map(|k| {
                let p = point(k / 4, k % 4);
                let p = if moved { map(p) } else { p };
                [0, 1, 2].map(|k| iv(p[k]) - iv(about[k]))
            }).collect();
            let net = PatchNet::new(&ku, &kv, &control, &ws).unwrap();
            trimmed_patch_face_rounds::<f64>(&net, &[&chords], band, RoundWindow::at(0), held, &mut |_, _| Ok(false)).unwrap()
        };
        let home = read(false, None);
        let (fresh, kept) = (read(true, None).bounds.flux, read(true, home.held).bounds.flux);
        println!("moved {far:e}: fresh [{:.17}, w {:.1e}]  kept [{:.17}, w {:.1e}]  {}", fresh.lo(), fresh.hi() - fresh.lo(), kept.lo(), kept.hi() - kept.lo(),
            if kept.lo() <= fresh.hi() && fresh.lo() <= kept.hi() { "meet" } else { "DISJOINT" });
    }
}
