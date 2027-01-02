//! Every knot of a loop, its own start and end with them, as the place of a cut: the spans and the ends of the view `opened` asks for.
use geom_core::Point3;
fn main() {
    for (n, r, c) in [(64u32, 1.0f64, 0.0f64), (128, 0.137, 3.7), (513, 12.3, -871.25)] {
        let pts: Vec<_> = (0..n).map(|k| { let a = core::f64::consts::TAU * f64::from(k) / f64::from(n); Point3::new(c + r * a.cos(), r * a.sin(), 0.2 * r * (2.0 * a).sin()) }).collect();
        let p = geom::PeriodicNurbs3::interpolate(&pts).unwrap();
        let turn = p.base_opening();
        let period = p.period();
        let least = |v: &geom::NurbsCurve3<f64>| { let b: Vec<f64> = v.knot_values().breakpoints().collect(); b.windows(2).map(|w| w[1] - w[0]).fold(f64::MAX, f64::min) };
        let own = least(&turn);
        let (mut refused, mut short, mut worst) = (0, 0, 0.0f64);
        let knots: Vec<f64> = turn.knot_values().breakpoints().collect();
        for &k in &knots {
            match p.clamped_view((k, k + period)) {
                Err(e) => { refused += 1; println!("   knot {k}: {e:?}"); }
                Ok(v) => {
                    if least(&v) < 0.5 * own { short += 1; println!("   knot {k}: span {:e}", least(&v)); }
                    let (lo, hi) = v.domain();
                    worst = worst.max(v.eval(lo).distance(turn.eval(k))).max(v.eval(hi).distance(turn.eval(k)));
                }
            }
        }
        println!("{n} radius {r}: domain {:?} knots {} refused {refused} short {short} ends off {worst:e}", turn.domain(), knots.len());
    }
}
