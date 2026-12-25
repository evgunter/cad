//! Review probes of PR 11245: `rvw lane b0 b1 turn half which vdeg reps`.
#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::sym::with_session;
use geom_core::{Decide, Interval, ParamSymbol, Point2, Point3, Real, Sym, SymBudget, Tol};
use profile::{ProfileLoop, SketchPlane, test_support::bulge_loop};
use std::time::Instant;

const BUDGET: SymBudget = SymBudget { max_terms: 4096, max_degree: 128 };

fn section<T: Decide>(b: T, turn: Option<T>, scale: T) -> Vec<ProfileLoop<T>> {
    let p = |x: f64, y: f64| {
        let (x, y) = (T::from_f64(x) * scale, T::from_f64(y) * scale);
        match turn {
            Some(t) => Point2::new(x * t.cos() - y * t.sin(), x * t.sin() + y * t.cos()),
            None => Point2::new(x, y),
        }
    };
    let z = T::zero();
    vec![bulge_loop(vec![(p(-1.0, -1.0), z), (p(1.0, -1.0), b), (p(1.0, 1.0), z), (p(-1.0, 1.0), z)])]
}

macro_rules! measure {
    ($t:ty, $b0:expr, $b1:expr, $turn:expr, $h:expr, $scale:expr, $deg:expr, $n:expr) => {{
        let tol = Tol::witness();
        let (z, h): ($t, $t) = (<$t>::zero(), $h);
        let deg: usize = $deg;
        let mut sections = vec![section::<$t>($b0, None, <$t>::one()), section::<$t>($b1, $turn, $scale)];
        let mut places = vec![SketchPlane::xy(), SketchPlane::xy_at(Point3::new(z, z, h))];
        if deg > 1 {
            sections.push(section::<$t>($b0, None, <$t>::one()));
            places.push(SketchPlane::xy_at(Point3::new(z, z, h + h)));
        }
        let mut out = String::new();
        let mut t = [f64::INFINITY; 2];
        for _ in 0..$n {
            let t0 = Instant::now();
            let built = sweep::loft_body::<$t>(&sections, &places, &sweep::LoftMatch::InOrder, deg, tol);
            t[0] = t[0].min(t0.elapsed().as_secs_f64());
            out = match built {
                Err(e) => format!("REFUSED {}", format!("{e}").chars().take(230).collect::<String>()),
                Ok(l) => {
                    let body = match topo::finish(topo::Built::of(topo::Body::clone(&l.body)), tol) {
                        Ok(b) => b,
                        Err(e) => {
                            out = format!("built; finish REFUSED {}", format!("{e}").chars().take(230).collect::<String>());
                            println!("{out}");
                            continue;
                        }
                    };
                    let t0 = Instant::now();
                    let r = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol));
                    t[1] = t[1].min(t0.elapsed().as_secs_f64());
                    match r {
                        Err(e) => format!("built; volume REFUSED {}", format!("{e}").chars().take(200).collect::<String>()),
                        Ok(m) => {
                            let e = m.enclosure;
                            let v = geom_core::Bounds::ends(e.volume_bracket()).unwrap();
                            let (lo, hi) = (v.lo(), v.hi());
                            format!("volume {lo:?} {hi:?} pad {:?} area {:?}", e.volume_pad, e.surface_area)
                        }
                    }
                }
            };
        }
        (out, t)
    }};
}

/// Three readers that take a wide weight for one number and say nothing of
/// it: each compiles against the head's public doors.
fn silent<T: Decide>(net: &geom::NurbsSurface<T>) -> (bool, f64, bool) {
    let ends = |w: &T| w.structure_ends().map(geom_core::Ends::pair);
    let w = net.held_weights();
    let constant = w.iter().all(|x| ends(x) == ends(&w[0]));
    let first = ends(&w[0]).map_or(f64::NAN, |(lo, _)| lo);
    let heavier = ends(&w[0]) > ends(&w[1]);
    (constant, first, heavier)
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("silent") {
        let k = || {
            let k = geom_core::spline::KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
            geom_core::spline::Knots::from(k).fixture_at(Interval::from_f64)
        };
        let p = |x: f64, y: f64| Point3::new(x, y, 0.0 * x);
        let c = [p(0.0, 0.0), p(0.0, 1.0), p(1.0, 0.0), p(1.0, 1.0)]
            .map(|p| Point3::new(Interval::from_f64(p.x), Interval::from_f64(p.y), Interval::from_f64(p.z)));
        let w = Interval::from_bounds(0.5, 1.5);
        let net = geom::NurbsSurface::new(k(), k(), c.to_vec(), vec![w; 4]).unwrap();
        println!("four weights in [0.5, 1.5]: (constant, the weight, heavier) = {:?}", silent(&net));
        return;
    }
    let a: Vec<String> = std::env::args().collect();
    let n = |i: usize| a.get(i).map_or(0.0, |x| x.parse::<f64>().unwrap());
    let (b0, b1, turn, half) = (n(2), n(3), n(4), n(5));
    let which = a.get(6).map_or("", String::as_str).to_string();
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let (deg, reps) = (n(7).max(1.0) as usize, n(8).max(1.0) as usize);
    let turning = turn != 0.0;
    let (out, t) = match a[1].as_str() {
        "f64" => measure!(f64, b0, b1, turning.then_some(turn), 1.0, 1.25, deg, reps),
        "int" => {
            type I = Interval;
            let on = |w: &str, c: f64| if which == w { I::from_bounds(c - half, c + half) } else { I::from_f64(c) };
            measure!(I, on("b0", b0), on("b1", b1), turning.then(|| on("turn", turn)), on("h", 1.0), on("scale", 1.25), deg, reps)
        }
        "symf" => with_session(BUDGET, || {
            type S = Sym<f64>;
            let on = |w: &str, c: f64| if which == w { S::param(ParamSymbol::new(5), c) } else { S::from_f64(c) };
            measure!(S, on("b0", b0), on("b1", b1), turning.then(|| on("turn", turn)), on("h", 1.0), on("scale", 1.25), deg, reps)
        }).0,
        "symi" => with_session(BUDGET, || {
            type S = Sym<Interval>;
            let on = |w: &str, c: f64| {
                if which == w {
                    S::param_over(ParamSymbol::new(5), Interval::from_bounds(c - half, c + half), c - half, c + half)
                } else {
                    S::from_f64(c)
                }
            };
            measure!(S, on("b0", b0), on("b1", b1), turning.then(|| on("turn", turn)), on("h", 1.0), on("scale", 1.25), deg, reps)
        }).0,
        x => panic!("{x}"),
    };
    println!("{} | {out} | build {:.4} volume {:.4}", a[1..].join(" "), t[0], t[1]);
}
