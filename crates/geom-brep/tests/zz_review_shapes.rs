//! REVIEW PROBE (not for merge): faces that are and are not iso rectangles,
//! rims off by about the band, and records jittered within it.
#![allow(clippy::all, warnings)]
use super::zz_review_probe::*;
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom::{Curve3, Frame, Surface, Ellipse, SpheroidRadii};
use geom_brep::FaceSense;
use geom_brep::props::*;
use geom_core::{Band, Interval, Point3, Real, Size, Tol, Vec3};
const N: f64 = f64::INFINITY; const Z: f64 = f64::NEG_INFINITY;
fn zone(a: f64, c: f64, lo: f64, hi: f64, du: f64) -> (f64, f64) {
    // composite Simpson in sine: area; volume thrice about the centre a^2 c du ds
    let s = |v: f64| if v == N { 1. } else if v == Z { -1. } else { v.sin() };
    let (s0, s1) = (s(lo), s(hi)); let n = 20000; let h = (s1 - s0) / n as f64;
    let g = |x: f64| a * (c * c + (a * a - c * c) * x * x).sqrt();
    let mut t = g(s0) + g(s1); for i in 1..n { t += g(s0 + h * i as f64) * if i % 2 == 1 { 4. } else { 2. } }
    (a * a * c * du * (s1 - s0), t * h / 3. * du)
}
fn show(r: &Result<FaceContribution<f64>, PropsError>) -> String { match r { Ok(m) => format!("Ok flux {:.9} area {:.9}", m.flux, m.area), Err(e) => format!("Err {:.140}", format!("{e:?}")) } }
#[test]
#[ignore = "review probe"]
fn shapes() {
    for (a, c) in [(1., 3.), (3., 1.), (1., 1.), (1., 100.), (100., 1.), (1., 1. + 1e-10)] {
        let p = P { a, c, o: [0.; 3], th: 0., ph: 0. };
        let s = S::<f64>::new(p, a, c);
        println!("== {a} {c}  whole {:?} north cap(.2) {:?}", zone(a, c, Z, N, TAU), zone(a, c, 0.2, N, TAU));
        let both = |name: &str, loops: Vec<Vec<LoopEdge<f64>>>, held: &[Point3<f64>]| {
            for (d, l) in [("fwd", loops.clone()), ("rev", backwards(&loops))] { for (t, sense) in [("ALONG", FaceSense::ALONG), ("AGAINST", FaceSense::AGAINST)] {
                let ls: Vec<&[_]> = l.iter().map(Vec::as_slice).collect();
                println!("  {name:28} {d} {t:8} {}", show(&curved_face_holding(&s.surface(), &ls, held, sense, band())));
            } }
        };
        let (np, sp) = (s.o + s.k * c, s.o - s.k * c);
        let poly = |c: &[(f64, f64)]| vec![s.polygon(c)];
        both("rim only", vec![stated(vec![s.rim(0.2, 0., TAU, true, (0, 0))])], &[]);
        both("rim only, holds N", vec![stated(vec![s.rim(0.2, 0., TAU, true, (0, 0))])], &[np]);
        both("wedge cap", poly(&[(0., 0.2), (1., 0.2), (1., N), (0., N)]), &[]);
        both("wedge cap, holds S", poly(&[(0., 0.2), (1., 0.2), (1., N), (0., N)]), &[sp]);
        both("lune", poly(&[(0., Z), (1., Z), (1., N), (0., N)]), &[]);
        both("L to pole", poly(&[(0., -0.3), (2., -0.3), (2., N), (1., N), (1., 0.4), (0., 0.4)]), &[]);
        // Two rims on one latitude, bounding from one side: a zone whose floor is split by a notch to the south pole
        both("two floors, one latitude, slot to S", poly(&[(0., 0.1), (1., 0.1), (1., Z), (2., Z), (2., 0.1), (3., 0.1), (3., 0.6), (0., 0.6)]), &[]);
        both("two wedges at N (bowtie)", poly(&[(0., 0.1), (1., 0.1), (1., N), (2., N), (2., 0.1), (3., 0.1), (3., N), (0., N)]), &[]);
        both("zigzag same lat, up/down", poly(&[(0., 0.1), (1., 0.1), (1., 0.5), (2., 0.5), (2., 0.1), (3., 0.1), (3., 0.9), (0., 0.9)]), &[]);
        both("floor and ceiling at one lat", poly(&[(0., 0.1), (1., 0.1), (1., 0.7), (2., 0.7), (2., 0.1), (3., 0.1), (3., -0.5), (0., -0.5)]), &[]);
        both("nearly full zone", poly(&[(0., -0.3), (TAU - 1e-6, -0.3), (TAU - 1e-6, 0.5), (0., 0.5)]), &[]);
        both("full zone, seamed", poly(&[(0., -0.3), (TAU, -0.3), (TAU, 0.5), (0., 0.5)]), &[]);
        both("zone, two loops", s.face(-0.3, 0.5, 0., None), &[]);
        // window in a cap; window in a zone; window whose rims are the zone's own? (a hole cannot touch)
        let win = backwards(&poly(&[(1., 0.3), (2., 0.3), (2., 0.6), (1., 0.6)])).remove(0);
        both("cap with a window", vec![stated(vec![s.rim(0.1, 0., TAU, true, (0, 0))]), win.clone()], &[np]);
        both("whole less a window", vec![win.clone()], &[np, sp]);
        both("two windows one band", vec![win.clone(), backwards(&poly(&[(3., 0.3), (4., 0.3), (4., 0.6), (3., 0.6)])).remove(0)], &[np, sp]);
        // hole = a lune with both poles: whole less two lunes
        both("whole less two lunes", vec![backwards(&poly(&[(0., Z), (1., Z), (1., N), (0., N)])).remove(0), backwards(&poly(&[(3., Z), (4., Z), (4., N), (3., N)])).remove(0)], &[]);
        // the cap over the pole, one meridian through it
        if a != c || true {
            let mut e = s.mer(0., 0.4, PI - 0.4, (1, 0));
            both("half cap over the pole", vec![stated(vec![s.rim(0.4, PI, TAU, true, (0, 1)), e])], &[]);
        }
        // staircase whose two ceilings part by d
        for d in [5e-10, 0.9e-9, 1.1e-9, 5e-9, 9.9e-9, 1.1e-8, 1e-7] {
            let g = ((a as f64 * 0.5f64.sin()).powi(2) + (c * 0.5f64.cos()).powi(2)).sqrt(); // metres per radian of latitude
            let h2 = 0.5 + d / g;
            let e = stated(vec![s.rim(-0.3, 0., 2., true, (0, 1)), s.mer(2., -0.3, h2, (1, 2)), s.rim(h2, 1., 2., false, (2, 3)), s.mer(1., h2, 0.5, (3, 4)), s.rim(0.5, 0., 1., false, (4, 5)), s.mer(0., 0.5, -0.3, (5, 0))]);
            println!("  step of {d:e} m           {}", show(&s.measure(&[e], FaceSense::ALONG)));
        }
        println!("     zone(-.3,.5,2) {:?}", zone(a, c, -0.3, 0.5, 2.));
        // a rim off its spheroid by d, radially and axially, and a plane tilted by d
        for d in [0.9e-9, 1.1e-9, 9e-9, 1.1e-8] {
            let (sv, cv) = 0.3f64.sin_cos();
            for (nm, r, z) in [("radially", d, 0.), ("axially", 0., d)] {
                let e = stated(vec![LoopEdge::hand_built(Curve3::circle(s.o + s.k * (c * sv + z), s.k, Size::fixture(a * cv + r), s.x), 0., TAU, true, 0, 0)]);
                println!("  rim off {nm} {d:e}   {}", show(&s.measure(&[e], FaceSense::ALONG)));
            }
            let t = d / (a * cv);
            let n = s.k * t.cos() + s.x * t.sin();
            let e = stated(vec![LoopEdge::hand_built(Curve3::circle(s.o + s.k * (c * sv), n, Size::fixture(a * cv), s.y), 0., TAU, true, 0, 0)]);
            println!("  rim tilted {d:e}       {}", show(&s.measure(&[e], FaceSense::ALONG)));
            // the tilted section as the ellipse it is
            let rho = a * cv;
            let e = stated(vec![LoopEdge::hand_built(Curve3::Ellipse(Ellipse::new(Frame::new(s.o + s.k * (c * sv), n, s.y), Size::fixture(rho), Size::fixture(rho * (1. - 1e-12)))), 0., TAU, true, 0, 0)]);
            println!("  as an ellipse {d:e}    {}", show(&s.measure(&[e], FaceSense::ALONG)));
        }
    }
}
/// Sound faces whose vertices, rims and meridians are each off by up to a share of
/// the band, on ever flatter spheroids: what refuses.
#[test]
#[ignore = "review probe"]
fn flat_jitter() {
    for ratio in [1., 2., 5., 10., 30., 100.] { for (nm, a, c) in [("oblate", 1., 1. / ratio), ("prolate", 1. / ratio, 1.)] { for share in [0.02, 0.05, 0.1, 0.3, 0.9] {
        let mut r = Rng(9); let mut n = [0; 2]; let mut errs = std::collections::BTreeMap::<String, usize>::new();
        let mut round = 0;
        for _ in 0..400 {
            let p = P { a, c, o: [0.; 3], th: r.u(0., 3.), ph: r.u(0., 6.) };
            let s = S::<f64>::new(p, a, c);
            let (lo, hi, u0, w) = (r.u(-1.4, 0.), r.u(0.1, 1.4), r.u(0., 6.), r.u(0.3, 5.));
            let mut j = |r: &mut Rng| share * 1e-9 * r.u(-1., 1.) / 2.;
            // each edge slides along its own normal-ish direction: rims move axially, meridian arcs end early or late
            let mut l = s.polygon(&[(u0, lo), (u0 + w, lo), (u0 + w, hi), (u0, hi)]);
            for e in &mut l { if let Curve3::Circle(ci) = e.carrier.clone() && (a != c) { let d = j(&mut r); let dr = j(&mut r);
                let f = ci.frame(); e.carrier = Curve3::circle(f.origin() + s.k * d, f.axis(), Size::fixture(ci.radius() + dr), f.u_ref()); } }
            let ok = s.measure(&[l], FaceSense::ALONG);
            match ok { Ok(_) => n[0] += 1, Err(e) => { n[1] += 1; *errs.entry(format!("{:.110}", format!("{e:?}"))).or_default() += 1; } }
        }
        println!("{nm} {ratio} share {share}: ok {} refused {} {:?}", n[0], n[1], errs.into_iter().max_by_key(|x| x.1));
    } } }
}
