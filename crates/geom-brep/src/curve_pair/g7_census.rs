//! Review probe: the census's door at cuts and corners, printed for a comparison of two trees.
#![allow(clippy::all, clippy::disallowed_methods, clippy::unwrap_used, clippy::panic)]
use super::{Span, SpanEnd};
use geom::Curve3;
use geom_core::{Band, Interval, Point3, Real, Tol, Vec3};
use test_utils::fuzz::Rng;


fn cut<'a, T: geom_core::Decide>(s: Span<'a, T>, end: SpanEnd) -> Span<'a, T> { s.ending_at_cut(end) }

fn run<T: geom::StoresFoot>(lane: &str, known: impl Fn(f64, f64) -> T) {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut rng = Rng::from_seed(77);
    let k = T::from_f64;
    let up = Some(Vec3::new(k(0.0), k(0.0), k(1.0)));
    for n in 0..40 {
        let spans = 4 + rng.below(5);
        let knots: Vec<f64> = [0.0; 3].into_iter().chain((0..=spans).map(|x| x as f64)).chain([spans as f64; 3]).collect();
        let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
        let (turn, wob, freq) = (rng.range(1.0, 7.0), rng.range(0.0, 0.25), rng.range(1.0, 9.0));
        let poles: Vec<(f64, f64)> = (0..spans + 3).map(|i| { let a = turn * i as f64 / (spans + 2) as f64; let r = 1.0 + 0.1 * a + wob * (freq * a).sin(); (r * a.cos(), r * a.sin()) }).collect();
        for wide in [0.0, 3e-9, 1e-8, 1e-7, 1e-5, 1e-3] {
            let net = poles.iter().map(|p| Point3::new(known(p.0, wide), known(p.1, wide), k(0.0))).collect::<Vec<_>>();
            let m = net.len();
            let kn = geom_core::spline::Knots::from(knots.clone()).fixture_at(k);
            let curve = geom::NurbsCurve3::new(kn, net, vec![k(1.0); m]).unwrap();
            let curve = Curve3::Nurbs(std::sync::Arc::new(curve));
            let whole = Span::new(&curve, (k(0.0), k(spans as f64)));
            let Ok(parts) = super::parts_that_run_on(&whole, band) else { println!("G7 {lane} spline {n} {wide:e} unread"); continue };
            let got: Vec<bool> = parts.windows(2).map(|p| {
                let (a, b) = (cut(Span::new(&curve, p[0]), SpanEnd::Stop), cut(Span::new(&curve, p[1]), SpanEnd::Start));
                super::apart_past_ends(&a, &b, &[(SpanEnd::Stop, SpanEnd::Start)], up, band)
            }).collect();
            println!("G7 {lane} spline {n} {wide:e} {got:?}");
        }
    }
    for n in 0..300 {
        let (size, turn, bend) = (rng.log_uniform(1e-7, 3.0), rng.range(-3.1, 3.1), rng.range(0.3, 3.0));
        let off = rng.range(-0.9, 0.9) * band.zero();
        let long = rng.log_uniform(1e-6, 2.0);
        for wide in [0.0, 1e-8, 1e-4, 1e-2] {
            let wide = f64::min(wide, size / 4.0);
            let r = known(size, wide);
            let v = Point3::new(known(0.3, wide), known(-0.2, wide), k(0.0));
            let c = Point3::new(v.x - r + k(off), v.y, k(0.0));
            let arc = Curve3::Circle(geom::Circle::new(geom::Frame::new(c, Vec3::unit_z(), Vec3::unit_x()), geom_core::Size::fixture(r)));
            let d = (turn.cos(), turn.sin());
            let line = Curve3::Line(geom::Line { origin: v, dir: geom_core::UnitVec3::along(Vec3::new(k(d.0), k(d.1), k(0.0))) });
            let a = Span::new(&arc, (k(0.0), k(bend))).joined(SpanEnd::Start, v, band);
            let b = Span::new(&line, (k(0.0), k(long))).joined(SpanEnd::Start, v, band);
            let got = super::apart_past_ends(&a, &b, &[(SpanEnd::Start, SpanEnd::Start)], up, band);
            println!("G7 {lane} corner {n} {wide:e} {got}");
        }
    }
}
#[test]
#[ignore = "probe"]
fn census() {
    run::<f64>("f64", |c, _| c);
    run::<Interval>("interval", |c, h| if h == 0.0 { Interval::from_f64(c) } else { Interval::from_bounds(c - h, c + h) });
}
