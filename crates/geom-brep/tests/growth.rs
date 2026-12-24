//! scratch
use geom::Surface;
use geom_brep::growth::{Grown, Stretch, grow};
use geom_brep::SurfaceSide;
use geom_core::{Band, Point3, Tol, Vec3};

fn cyl(axis: Vec3<f64>, u: Vec3<f64>, r: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), axis, u),
        radius: geom::Radius::fixture(r, Tol::witness()),
    }
}

#[test]
fn probe() {
    let x = Vec3::new(1.0, 0.0, 0.0);
    let z = Vec3::new(0.0, 0.0, 1.0);
    let band = Band::linear(Tol::witness()).unwrap();
    let run = |a: f64, side: SurfaceSide, kind: Grown, r: f64| {
        let big = 10e-3;
        let s = [cyl(z, x, big), cyl(x, z, a)];
        let th = 0.3f64;
        let (y, h) = (a * th.cos(), a * th.sin());
        let p = Point3::new((big * big - y * y).sqrt(), y, h);
        let now = std::time::Instant::now();
        let got = grow(
            [&s[0], &s[1]],
            [side, SurfaceSide::Outer],
            Stretch { from: p, toward: Vec3::new(0.0, -h, y), to: None },
            6.28 * a,
            (kind, r),
            band,
        );
        let t = now.elapsed();
        match got {
            Ok(g) => println!("{a} {side:?} {kind:?} {r}: ok chord {:?} fold {:?} sections {} swept {} in {t:?}", g.chord(), g.fold(), g.sections().len(), g.swept().len()),
            Err(e) => println!("{a} {side:?} {kind:?} {r}: {e:?} in {t:?}"),
        }
    };
    use SurfaceSide::{Inner, Outer};
    for r in [0.5e-3, 2e-3, 3e-3, 3.1e-3, 3.4e-3, 3.49e-3, 3.51e-3, 4e-3, 6e-3, 11e-3] {
        run(3e-3, Inner, Grown::Ball, r);
    }
    for r in [0.5e-3, 0.7e-3, 0.74e-3, 1e-3] {
        run(8.5e-3, Inner, Grown::Ball, r);
    }
    run(6e-3, Outer, Grown::Ball, 1e-3);
    run(6e-3, Outer, Grown::Ball, 5e-3);
    for r in [0.5e-3, 2e-3, 5e-3, 7e-3, 20e-3, 25e-3] {
        run(3e-3, Inner, Grown::Flat, r);
    }
    run(6e-3, Outer, Grown::Flat, 1e-3);
}
