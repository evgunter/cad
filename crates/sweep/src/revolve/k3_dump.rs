//! Review probe (k3): line and circle revolves printed whole, to be
//! compared between the base and the head. Not for the PR.
use super::*;
use geom_core::{Arc2, Vec2};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};

fn arc(cx: f64, cy: f64, r: f64, sweep: f64) -> Segment<f64> {
    Segment::Arc(Arc2 { centre: Point2::new(cx, cy), radius: r, sweep })
}

#[test]
fn k3_dump() {
    use core::f64::consts::{FRAC_PI_2, PI, TAU};
    let tol = Tol::witness();
    let p = Point2::new;
    let l = || Segment::Line;
    let sq = |x: f64, y: f64, w: f64, h: f64| RawLoop::new([(p(x, y), l()), (p(x + w, y), l()), (p(x + w, y + h), l()), (p(x, y + h), l())]);
    let hole = RawLoop::new([(p(2.4, 0.4), l()), (p(2.4, 0.6), l()), (p(2.6, 0.6), l()), (p(2.6, 0.4), l())]);
    let lands = |a: Point2<f64>, s: &Segment<f64>| match s { Segment::Arc(a2) => a2.landing(a), _ => a };
    let a0 = p(3.0, 0.0);
    let bow = arc(2.5, 1.0, (0.25f64 + 1.0).sqrt(), 1.0);
    let shapes: Vec<(&str, Vec<ProfileLoop<f64>>)> = vec![
        ("square", vec![sq(2.0, 0.0, 1.0, 1.0)]),
        ("square on axis", vec![sq(0.0, 0.0, 1.0, 1.0)]),
        ("holed", vec![sq(2.0, 0.0, 1.0, 1.0), hole]),
        ("left", vec![sq(-3.0, 0.0, 1.0, 1.0)]),
        ("cone", vec![RawLoop::new([(p(0.0, 0.0), l()), (p(1.0, 0.0), l()), (p(0.0, 2.0), l())])]),
        ("ball", vec![RawLoop::new([(p(0.0, -1.0), arc(0.0, 0.0, 1.0, PI)), (p(0.0, 1.0), l())])]),
        ("ball in two", vec![RawLoop::new([(p(0.0, -1.0), arc(0.0, 0.0, 1.0, FRAC_PI_2)), (p(1.0, 0.0), arc(0.0, 0.0, 1.0, FRAC_PI_2)), (p(0.0, 1.0), l())])]),
        ("bowl", vec![RawLoop::new([(p(0.0, 0.0), l()), (p(2.0, 0.0), l()), (p(2.0, 2.0), l()), (p(1.0, 2.0), arc(0.0, 2.0, 1.0, -FRAC_PI_2)), (p(0.0, 1.0), l())])]),
        ("ring", vec![RawLoop::new([(p(3.0, 0.0), arc(2.0, 0.0, 1.0, TAU))])]),
        ("ring in two", vec![RawLoop::new([(p(3.0, 0.0), arc(2.0, 0.0, 1.0, PI)), (p(1.0, 0.0), arc(2.0, 0.0, 1.0, PI))])]),
        ("bowed", vec![RawLoop::new([(a0, bow), (lands(a0, &bow), l()), (p(1.0, 0.5), l())])]),
        ("across", vec![RawLoop::new([(p(1.5, 0.0), arc(0.5, 0.0, 1.0, TAU))])]),
        ("whole ball circle", vec![RawLoop::new([(p(1.0, 0.0), arc(0.0, 0.0, 1.0, TAU))])]),
        ("spindle", vec![RawLoop::new([(p(0.0, -0.8), arc(-0.6, 0.0, 1.0, 2.0 * (0.8f64).atan2(0.6))), (p(0.0, 0.8), l())])]),
    ];
    let mut out = String::new();
    for (name, loops) in shapes {
        for plane in [SketchPlane::xy(), SketchPlane::yz(), SketchPlane::xy_at(Point3::new(10.0, -20.0, 30.0))] {
            let vp = match Profile::new(plane, loops.clone()).validate(tol) {
                Ok(v) => v,
                Err(e) => { out.push_str(&format!("{name}: {e:?}\n")); continue }
            };
            for dir in [Vec2::new(0.0, 1.0), Vec2::new(0.0, -2.0), Vec2::new(1e-10, 1.0), Vec2::new(5e-9, 1.0)] {
                for turn in [Revolution::Full, Revolution::Partial(1.0), Revolution::Partial(-2.0), Revolution::Partial(PI)] {
                    let ax = RevolveAxis { origin: Point2::new(0.0, 0.25), dir };
                    let got = Classified::of(&vp, ax, turn, tol);
                    out.push_str(&format!("{name} {dir:?} {turn:?}\n"));
                    match got {
                        Ok(g) => out.push_str(&format!("C {:?} {:?}\n", g.classes[0].walls, g.loops[0].iter().map(|s| (s.a, s.b)).collect::<Vec<_>>())),
                        Err(e) => out.push_str(&format!("C {e:?} = {e}\n")),
                    }
                    let bracket = geom_core::k_stats::Bracket::open();
                    let built = revolve(&vp, ax, turn, tol);
                    out.push_str(&format!("S {:?}\n", bracket.finish()));
                    match built {
                        Ok(b) => out.push_str(&format!("B {b:?}\n")),
                        Err(e) => out.push_str(&format!("B {e:?} = {e}\n")),
                    }
                }
            }
        }
    }
    std::fs::write(std::env::var("K3_OUT").unwrap(), out).unwrap();
}
