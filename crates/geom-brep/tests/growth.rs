//! scratch
use geom::Surface;
use geom_brep::SurfaceSide;
use geom_brep::growth::{Grown, Stretch, grow};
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
            Stretch {
                from: p,
                toward: Vec3::new(0.0, -h, y),
                to: None,
            },
            6.28 * a,
            (kind, r),
            band,
        );
        let t = now.elapsed();
        match got {
            Ok(g) => println!(
                "{a} {side:?} {kind:?} {r}: ok chord {:?} fold {:?} sections {} swept {} in {t:?}",
                g.chord(),
                g.fold(),
                g.sections().len(),
                g.region().map_or(0, |r| r.pieces().len())
            ),
            Err(e) => println!("{a} {side:?} {kind:?} {r}: {e:?} in {t:?}"),
        }
    };
    use SurfaceSide::{Inner, Outer};
    let _ = &run;
    let go = |what: &str,
              s: [Surface<f64>; 2],
              sides,
              from: Point3<f64>,
              toward,
              to,
              ext,
              kind,
              r: f64| {
        let now = std::time::Instant::now();
        let got = grow(
            [&s[0], &s[1]],
            sides,
            Stretch { from, toward, to },
            ext,
            (kind, r),
            band,
        );
        let t = now.elapsed();
        match got {
            Ok(g) => println!(
                "{what} {kind:?} {r}: ok chord {:?} fold {:?} sections {} swept {} in {t:?}",
                g.chord().least,
                g.fold().least,
                g.sections().len(),
                g.region().map_or(0, |r| r.pieces().len())
            ),
            Err(e) => println!("{what} {kind:?} {r}: {e:?} in {t:?}"),
        }
    };
    // the hole's edge in two open halves
    let at = |a: f64, th: f64| {
        let (y, h) = (a * th.cos(), a * th.sin());
        (
            Point3::new((1e-4 - y * y).sqrt(), y, h),
            Vec3::new(0.0, -h, y),
        )
    };
    let shaft = || [cyl(z, x, 1e-2), cyl(x, z, 3e-3)];
    let (p, t) = at(3e-3, 0.3);
    let (q, _) = at(3e-3, 0.3 + 3.3);
    let (n, _) = at(3e-3, 0.2);
    for (nm, to, e) in [("half", q, 10e-3), ("nearly round", n, 18e-3)] {
        for r in [1e-3, 3.4e-3, 4e-3] {
            go(
                nm,
                shaft(),
                [Inner, Outer],
                p,
                t,
                Some(to),
                e,
                Grown::Ball,
                r,
            );
        }
    }
    for r in [1e-3, 3.4e-3, 4e-3] {
        run(3e-3, Inner, Grown::Ball, r);
    }
    run(8.5e-3, Inner, Grown::Ball, 1e-3);
    run(6e-3, Outer, Grown::Ball, 1e-3);
    run(3e-3, Inner, Grown::Flat, 1e-3);
}
