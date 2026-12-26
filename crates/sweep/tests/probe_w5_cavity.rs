//! Review probe: a solid's cavity shell slid out of its outer shell. Tier 3's
//! check 10 refuses it on a sphere (`ShellWinding`); on a spheroid nothing does.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, missing_docs)]
use core::f64::consts::PI;
use geom_core::*;
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{Revolution, RevolveAxis};
use topo::{Body, LeafBody as _};

fn tol() -> Tol { Tol::witness() }
fn arc<T: Real>(y: f64, (a, c): (f64, f64), sweep: f64) -> Segment<T> {
    let at = T::from_f64;
    let centre = Point2::new(at(0.0), at(y));
    if a == c {
        Segment::Arc(Arc2 { centre, radius: at(a), sweep: at(sweep) })
    } else {
        Segment::Ellipse(Ellipse2 { centre, principal: UnitVec2::exact_x(), semi_u: at(a), semi_v: at(c), sweep: at(sweep) })
    }
}
/// The outer shell of radii `o`, and a cavity of radii `i` about height 0.013.
fn hollow<T: Decide + topo::AtRestPolicy>(o: (f64, f64), i: (f64, f64)) -> Body<T> {
    let p = |y: f64| Point2::new(T::zero(), T::from_f64(y));
    let l = RawLoop::new([(p(-o.1), arc(0.0, o, PI)), (p(o.1), Segment::Line), (p(0.013 + i.1), arc(0.013, i, -PI)), (p(0.013 - i.1), Segment::Line)]);
    let vp = Profile::new(SketchPlane::xy(), vec![l]).validate(tol()).unwrap();
    let ax = RevolveAxis { origin: p(0.0), dir: Vec2::new(T::zero(), T::one()) };
    sweep::revolve(&vp, ax, Revolution::Full, tol()).unwrap().body.into_body()
}
/// The cavity moved up the axis to height `to`, every stored number with it.
fn slid<T: Decide>(b: &Body<T>, d: f64, to: f64) -> Body<T> where T: Bounds {
    let mut m = b.clone();
    let table = [(0.013, to), (0.013 + d, to + d), (0.013 - d, to - d)];
    topo::test_support::restate_geometry(&mut m, |_, x: T| table.iter().find(|(p, _)| (x - T::from_f64(*p)).abs().ends().is_some_and(|e| e.hi() < 1e-12)).map_or(x, |t| T::from_f64(t.1)));
    m
}
fn names(r: Result<(), Vec<topo::ValidationError>>) -> String {
    r.err().map_or("PASSES".into(), |e| e.iter().map(|e| format!("{e:?}").split([' ', '{']).next().unwrap().to_owned()).collect::<Vec<_>>().join("+"))
}
fn run<T: Decide + topo::AtRestPolicy + Bounds>(what: &str, t3: fn(&Body<T>) -> Result<(), Vec<topo::ValidationError>>) {
    for (o, i) in [((1.0, 1.0), (0.31, 0.31)), ((1.0, 1.5), (0.31, 0.52)), ((1.5, 1.0), (0.52, 0.31)), ((1.0, 10.0), (0.31, 0.52)), ((1.0, 1.5), (0.31, 0.31)), ((1.0, 1.0), (0.31, 0.52))] {
        let b = hollow::<T>(o, i);
        println!("{what} outer {o:?} cavity {i:?}: as built {}", names(t3(&b)));
        for (where_, to) in [("half out", o.1), ("wholly outside, a radius clear", o.1 + 2.0 * i.1), ("ten metres off", 10.0 + o.1)] {
            let m = slid(&b, i.1, to);
            println!("     cavity {where_}: {}", names(t3(&m)));
        }
    }
}
#[test]
fn cavity_f64() {
    run::<f64>("f64", |b| topo::validate_geometric(b, tol()));
    let m = slid(&hollow::<f64>((1.0, 1.5), (0.31, 0.52)), 0.52, 3.0);
    println!("finish of the spheroid's: {}", topo::finish(topo::Built::of(m), tol()).map_or_else(|e| format!("refused {e}").chars().take(200).collect(), |_| "AT REST".to_owned()));
    let m = slid(&hollow::<f64>((1.0, 1.0), (0.31, 0.31)), 0.31, 3.0);
    println!("finish of the sphere's: {}", topo::finish(topo::Built::of(m), tol()).map_or_else(|e| format!("refused {e}").chars().take(200).collect(), |_| "AT REST".to_owned()));
}
#[test]
fn cavity_interval() {
    run::<Interval>("Interval", |b| topo::validate_geometric(b, tol()));
}
fn spin(l: ProfileLoop<f64>, t: Revolution<f64>) -> Body<f64> {
    let vp = Profile::new(SketchPlane::xy(), vec![l]).validate(tol()).unwrap();
    sweep::revolve(&vp, RevolveAxis { origin: Point2::origin(), dir: Vec2::new(0.0, 1.0) }, t, tol()).unwrap().body.into_body()
}
fn told(b: &Body<f64>, table: &[(f64, f64)]) -> Body<f64> {
    let mut m = b.clone();
    topo::test_support::restate_geometry(&mut m, |_, x: f64| table.iter().find(|(p, _)| (x.abs() - p.abs()).abs() < 1e-12).map_or(x, |t| t.1.copysign(x)));
    m
}
const PAIRS: [(f64, f64); 5] = [(1.0, 1.0), (1.0, 1.5), (1.5, 1.0), (1.0, 10.0), (10.0, 1.0)];
/// A bowl whose hollow's pole is moved past its outer pole: one shell through
/// itself. The sphere's bowl has a sphere's hollow of the depth `d`.
#[test]
fn bowls_beside_the_spheres() {
    for (a, c) in PAIRS {
        let (w, d) = if a == c { (0.71, 0.71) } else { (0.83 * a, 0.7123 * c) };
        let p = |x: f64, y: f64| Point2::new(x, y);
        let b = spin(RawLoop::new([(p(0.0, -c), arc(0.0, (a, c), PI / 2.0)), (p(a, 0.0), Segment::Line), (p(w, 0.0), arc(0.0, (w, d), -PI / 2.0)), (p(0.0, -d), Segment::Line)]), Revolution::Full);
        print!("BOWL ({a},{c}): {};", names(topo::validate_geometric(&b, tol())));
        for k in [-20.0, 2.0, 20.0, 100.0, 1e6] {
            let to = c + k * tol().eps();
            print!(" {k} eps past {};", names(topo::validate_geometric(&told(&b, &[(d, to)]), tol())));
        }
        println!();
    }
}
/// A zone between two parallels, its rims exchanged.
#[test]
fn rims_exchanged() {
    for (a, c) in PAIRS {
        for turn in [Revolution::Full] {
            let (a, c) = (1.07 * a, 1.07 * c);
            let (u, v) = (0.2_f64, 0.9_f64);
            let q = |t: f64| Point2::new(a * t.cos(), c * t.sin());
            let z = |t: f64| Point2::new(0.0, c * t.sin());
            let b = spin(RawLoop::new([(z(u), Segment::Line), (q(u), { let o: Segment<f64> = arc(0.0, (a, c), v - u); o }), (q(v), Segment::Line), (z(v), Segment::Line)]), turn);
            let r = |t: f64| a * t.cos();
            let mut table = vec![(c * u.sin(), c * v.sin()), (c * v.sin(), c * u.sin()), (r(u), r(v)), (r(v), r(u))];
            for g in [1f64.cos(), 1f64.sin()] { table.push((r(u) * g, r(v) * g)); table.push((r(v) * g, r(u) * g)); }
            println!("RIMS ({a},{c}): {}; exchanged {}", names(topo::validate_geometric(&b, tol())), names(topo::validate_geometric(&told(&b, &table), tol())));
        }
    }
}
/// The cavity slid up by a share of its own height past the outer pole.
#[test]
fn cavity_shares() {
    for (o, i) in [((1.0, 1.0), (0.31, 0.31)), ((1.0, 1.5), (0.31, 0.52)), ((1.5, 1.0), (0.52, 0.31))] {
        let b = hollow::<f64>(o, i);
        print!("SHARE outer {o:?} cavity {i:?}:");
        for s in [0.001, 0.1, 0.5, 0.9, 1.1, 1.5, 1.9, 1.999, 2.1] {
            let m = slid(&b, i.1, o.1 - i.1 + s * i.1);
            let v = topo::validate_geometric(&m, tol());
            print!(" {s}: {}{};", names(v), if i.0 == i.1 { "" } else { "" });
        }
        println!();
    }
}
/// The notched zone of a true sphere, sound: does its hole measure?
#[test]
fn a_holed_sphere_face() {
    let p = |x: f64, y: f64| Point2::new(x, y);
    let r = (1.0f64 - 0.61 * 0.61).sqrt();
    let zone = spin(RawLoop::new([(p(0.0, 0.0), Segment::Line), (p(1.0, 0.0), arc(0.0, (1.0, 1.0), 0.61f64.asin())), (p(r, 0.61), Segment::Line), (p(0.0, 0.61), Segment::Line)]), Revolution::Full);
    let wedge = spin(RawLoop::new([(p(0.0, 0.13), Segment::Line), (p(2.0, 0.13), Segment::Line), (p(2.0, 0.37), Segment::Line), (p(0.0, 0.37), Segment::Line)]), Revolution::Partial(1.0));
    let f = |b| topo::test_support::finished("operand", b, tol());
    let cut = topo::subtract(&f(zone), &f(wedge), tol()).unwrap();
    println!("HOLED true sphere: {}", names(topo::validate_geometric(&cut.body().unwrap().body, tol())));
}

/// The control for [`bowls_beside_the_spheres`]: a cup of a cylinder, its hole's
/// floor moved out through its base. No spheroid, and the same locality.
#[test]
fn a_cup_through_itself() {
    let p = |x: f64, y: f64| Point2::new(x, y);
    let b = spin(RawLoop::new([(p(0.0, -1.07), Segment::Line), (p(1.03, -1.07), Segment::Line), (p(1.03, 0.0), Segment::Line), (p(0.61, 0.0), Segment::Line), (p(0.61, -0.77), Segment::Line), (p(0.0, -0.77), Segment::Line)]), Revolution::Full);
    topo::test_support::restate_geometry(&mut b.clone(), |_, x: f64| { print!("{x} "); x });
    println!();
    for d in [1.07 + 100.0 * tol().eps(), 1.27] {
        let m = told(&b, &[(0.77, d)]);
        println!("CUP: {}; floor at {d}: {} {:?}", names(topo::validate_geometric(&b, tol())), names(topo::validate_geometric(&m, tol())), topo::validate_geometric(&m, tol()).err().map(|e| format!("{:?}", e[0]).chars().take(300).collect::<String>()));
    }
}
