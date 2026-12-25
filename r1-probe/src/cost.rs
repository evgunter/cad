//! The cost of one opening, best and median of a few runs.
use crate::*;
fn time(what: &str, b: &AtRestBody<f64>, f: &[FaceKey], t: f64, n: usize) {
    let mut ms: Vec<f64> = (0..n).map(|_| {
        let c = std::time::Instant::now();
        let ok = open(b, f, t);
        if let Err(e) = &ok { println!("  {what} refuses {}", e.chars().take(90).collect::<String>()); }
        c.elapsed().as_secs_f64() * 1e3
    }).collect();
    ms.sort_by(f64::total_cmp);
    println!("{what}: best {:.1} ms, median {:.1} ms of {n}", ms[0], ms[n / 2]);
}
pub fn main() {
    let deg = 5f64.to_radians().tan();
    let top = |b: &AtRestBody<f64>, h: f64| on_plane(b, [0., 0., h], [0., 0., 1.]);
    let up = |a: [f64; 3], b: [f64; 3]| (a[2] - b[2]).abs() > 15.;
    let w = [30., 30., 20., 20.];
    let plain = frustum(w, [0.; 4], 30.).unwrap();
    time("plain box, open", &plain, &top(&plain, 30.), 2., 9);
    time("plain box, closed", &plain, &[], 2., 9);
    let cup = fillet_some(&plain, 4., up).unwrap();
    time("upright cup r4", &cup, &top(&cup, 30.), 2., 9);
    let bottom = fillet_some(&plain, 4., |a, b| a[2] < 15. || b[2] < 15.).unwrap();
    time("box, all but the top's edges rounded", &bottom, &top(&bottom, 30.), 2., 5);
    let all = fillet_some(&plain, 4., |_, _| true).unwrap();
    time("box, all edges rounded", &all, &top(&all, 30.), 2., 5);
    for s in [1., -1.] {
        let k = [s * deg, s * deg, s * deg * 2. / 3., s * deg * 2. / 3.];
        let sharp = frustum(w, k, 30.).unwrap();
        time(&format!("drafted cup {s}, sharp"), &sharp, &top(&sharp, 30.), 2., 5);
        let round = fillet_some(&sharp, 4., up).unwrap();
        time(&format!("drafted cup {s}, r4"), &round, &top(&round, 30.), 2., 5);
    }
}
