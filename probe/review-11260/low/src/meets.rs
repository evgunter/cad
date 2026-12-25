//! Touches near a run's end over boxes: head's clearance with head's
//! `Pose::meets` and with the merge base's. A box that closes must read as its
//! members do, by the bare pose and by the crossing reading.
use geom::{Curve3, Surface};
use geom_brep::curve_face::pose::{Pose, R11260_OLD_MEETS};
use geom_brep::curve_face::{cross, pose};
use geom_brep::curve_pair::Span;
use geom_core::{Band, Interval, Point3, Real, Size, Vec3};
use test_utils::fuzz::Rng;

type Said = (String, Vec<String>, usize);
fn name<T: Real>(p: &Pose<T>) -> &'static str {
    match p { Pose::Apart => "Apart", Pose::Lies(_) => "Lies", Pose::Tangent(_) => "Tangent", Pose::Through(_) => "Through", Pose::Isolated(_) => "Isolated" }
}
fn logged(f: impl FnOnce() -> String) -> Said {
    let br = geom_core::k_stats::Bracket::open();
    let said = f();
    let log = br.finish();
    (said, log.verdicts.iter().map(|v| format!("{:?}{:?}", v.predicate, v.sign)).collect(), log.escalations.len())
}
fn say<T: geom_brep::ScalarLanes>((r, m, d, run): (T, f64, T, (T, T)), b: Band, old: bool) -> [Said; 2] {
    let z = T::zero();
    // The circle of radius r about the origin, its trough at 3pi/2, over y = -(r + d) along a normal turned by m.
    let c = Curve3::circle(Point3::origin(), Vec3::unit_z(), Size::fixture(r), Vec3::unit_x());
    let (sn, cs) = T::from_f64(m).sin_cos();
    let n = Vec3::new(sn, cs, z);
    let s = Surface::Plane { frame: geom::Frame::new(Point3::origin() - n * (r + d), n, Vec3::unit_z()) };
    R11260_OLD_MEETS.with(|f| f.set(old));
    let span = Span::new(&c, run);
    let out = [
        logged(|| pose(&span, &s, b).map_or("refused".into(), |p| name(&p).into())),
        logged(|| cross(&span, &s, b).map_or("refused".into(), |f| format!("{} {}", name(&f.pose), f.meetings.len()))),
    ];
    R11260_OLD_MEETS.with(|f| f.set(false));
    out
}
pub fn run() {
    let secs = 50.0;
    let start = std::time::Instant::now();
    let mut rng = Rng::from_seed(std::env::args().nth(2).unwrap().parse().unwrap());
    let b = Band::new(1e-9, 1e-8).unwrap();
    let mut t = std::collections::BTreeMap::<String, usize>::new();
    while start.elapsed().as_secs_f64() < secs {
        let r = rng.log_uniform(1e-2, 1e2);
        let m = rng.range(-1.0, 1.0);
        let d = 1e-9 * [rng.range(-1.5, 1.5), rng.range(-12., 12.), 0.0][rng.below(3)];
        // The touch at 3pi/2 - m; the run starts beside it by up to three of its reaches.
        let at = 1.5 * std::f64::consts::PI - m;
        let reach = (2e-8 / r).sqrt();
        let from = at + reach * rng.range(-1.0, 3.0);
        let long = [rng.log_uniform(1e-6, 1e-2), rng.range(0.01, 3.0)][rng.below(2)];
        let (wr, wd, wt) = (r * rng.log_uniform(1e-12, 1e-4) * [0., 1.][rng.below(2)], rng.log_uniform(1e-12, 1e-8) * [0., 1.][rng.below(2)], reach * rng.log_uniform(1e-4, 1.0) * [0., 1.][rng.below(2)]);
        let i = |x: f64, w: f64| Interval::from_bounds(x - w, x + w);
        for old in [false, true] {
            let whole = say((i(r, wr), m, i(d, wd), (i(from, wt), Interval::from_f64(from + long))), b, old);
            for (k, what) in ["pose", "cross"].iter().enumerate() {
                let w = &whole[k];
                let label = if old { "old meets" } else { "head     " };
                let shut = w.2 == 0 && w.0 != "refused";
                *t.entry(format!("{label} {what} {} {}", w.0, if shut { "closed" } else { "open" })).or_default() += 1;
                if shut {
                    for _ in 0..6 {
                        let mut c = |x: f64, w: f64| x + w * [1., -1., rng.range(-1., 1.)][rng.below(3)];
                        let member = say((c(r, wr), m, c(d, wd), (c(from, wt), from + long)), b, old);
                        let e = t.entry(format!("{label} {what} members alike {}", member[k] == *w)).or_default();
                        *e += 1;
                        if member[k] != *w && *e < 4 { println!("{label} {what} box {w:?} member {:?} r {r:e} d {d:e}", member[k]); }
                    }
                }
            }
        }
    }
    println!("{t:#?}");
}
