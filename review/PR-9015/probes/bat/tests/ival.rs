//! Reviewer's Interval probe (P4, and what the deleted `nearest_rows` pinned):
//! a boxed line against a wall through `line_wall_roots::<Interval>`.
use geom_brep::curve_face::line_quadric::{WallRoots, line_wall_roots};
use geom_core::{Band, Bounds, Interval, Point3, Real, Tol, Vec3};
fn wall_of<T: Real>(r: f64) -> (geom::Line<T>, T) {
    (geom::Line { origin: Point3::new(0.0, 0.0, 0.0).map(T::from_f64), dir: geom_core::UnitVec3::exact_z() }, T::from_f64(r))
}
/// family A: the start slides `u·amp` ALONG d-perp (the base's deleted `along` shape)
fn along<T: Real>(u: T, amp: f64, r: f64, off: f64) -> geom::Line<T> {
    let l = T::from_f64;
    let tilt = 10f64.to_radians();
    let d = Vec3::new(tilt.sin(), 0.0, tilt.cos());
    geom::Line { origin: Point3::new(l(-0.05) + l(amp) * u, l(off * r), l(0.0)), dir: geom_core::UnitVec3::squared(d.map(l)) }
}
/// family B: the direction's tilt off the axis is boxed: a wide foot
fn tilted<T: Real>(u: T, tilt0: f64, damp: f64, r: f64) -> geom::Line<T> {
    let l = T::from_f64;
    let d = Vec3::new(l(tilt0) + l(damp) * u, l(0.0), l(1.0));
    geom::Line { origin: Point3::new(l(-3.0 * r), l(0.4 * r), l(0.0)), dir: geom_core::UnitVec3::squared(d) }
}
fn read<T: geom_core::Decide>(line: geom::Line<T>, wall: (geom::Line<T>, T), span: T, band: Band) -> Result<WallRoots<T>, String> {
    #[cfg(feature = "base")]
    let g = line_wall_roots(line, wall.0, wall.1, span, band, geom_brep::curve_face::line_quadric::About::Nearest);
    #[cfg(not(feature = "base"))]
    let g = line_wall_roots(line, wall.0, wall.1, span, band);
    g.map_err(|f| format!("{:?}", f.rung))
}
fn two<T: Copy>(w: WallRoots<T>) -> Option<[T; 2]> {
    match w {
        #[cfg(feature = "base")]
        WallRoots::Two(ts, _) => Some(ts),
        #[cfg(not(feature = "base"))]
        WallRoots::Two(ts) => Some(ts),
        _ => None,
    }
}
fn main() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let report = |name: String, mk: &dyn Fn(Interval) -> geom::Line<Interval>, mkf: &dyn Fn(f64) -> geom::Line<f64>, r: f64, span: f64, half: f64| {
        let got = read(mk(Interval::from_bounds(-half, half)), wall_of::<Interval>(r), Interval::from_f64(span), band);
        let verdict = match &got {
            Err(e) => format!("refused:{e}"),
            Ok(w) => match two(*w) {
                Some(ts) => {
                    // containment of sampled members' f64 roots
                    let mut escaped = 0; let mut n = 0;
                    for i in 0..=32 {
                        let u = -half + 2.0 * half * f64::from(i) / 32.0;
                        if let Ok(wf) = read(mkf(u), wall_of::<f64>(r), span, band) { if let Some(tf) = two(wf) {
                            for k in 0..2 { n += 1; let pad = 1e-9 * tf[k].abs().max(r); if !(ts[k].lo() - pad <= tf[k] && tf[k] <= ts[k].hi() + pad) { escaped += 1; } }
                        } }
                    }
                    format!("two widths [{:.3e}, {:.3e}] escaped {escaped}/{n}", ts[0].hi() - ts[0].lo(), ts[1].hi() - ts[1].lo())
                }
                None => format!("{:?}", w).chars().take(20).collect(),
            },
        };
        println!("{name}\t{verdict}");
    };
    for (amp, r, off) in [(1e-2, 1.2e-3, 0.0), (1e-3, 1.2e-3, 0.0), (1e-4, 1.2e-3, 0.3), (1e-2, 1.0, 0.3), (1e-1, 1.0, 0.0)] {
        for half in [1.0, 0.1, 1e-3, 1e-6] {
            report(format!("along amp={amp} r={r} off={off} half={half}"), &|u| along(u, amp, r, off), &|u| along(u, amp, r, off), r, 2.0, half);
        }
    }
    for (tilt0, damp, r) in [(1e-2, 5e-3, 1.0), (1e-3, 5e-4, 1.0), (1e-3, 9e-4, 1.0), (1e-4, 5e-5, 1e-2), (0.2, 1e-3, 1.0)] {
        for half in [1.0, 0.1, 1e-3] {
            report(format!("tilted tilt={tilt0} damp={damp} r={r} half={half}"), &|u| tilted(u, tilt0, damp, r), &|u| tilted(u, tilt0, damp, r), r, 5.0 * r / tilt0, half);
        }
    }
}
