//! Scratch probes.
#![allow(clippy::all, clippy::pedantic, unused)]
use crate::chart_singularity::{FaceLoop, place_on_boundary};
use crate::props::LoopEdge;
use crate::curve_pair::{Span, meet};
use geom::{Curve3, StoresFoot};
use geom_core::k_stats::detached;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Real, Tol, UnitVec3, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The corner `b` at `(p, 0)`, its edges leaving it away from the origin.
fn corner<T: StoresFoot>(p: T, first: bool) -> String {
    let z = T::zero();
    let h = T::from_f64(core::f64::consts::FRAC_1_SQRT_2);
    let (dn, up) = (Vec3::new(h, h, z), Vec3::new(z - h, h, z));
    let b = Point3::new(p, z, z);
    let c = Point3::new(p + h, h, z);
    let d = Point3::new(p + h, z - h, z);
    let line = |o: Point3<T>, d: Vec3<T>, len: f64| LoopEdge {
        carrier: Curve3::line(o, UnitVec3::checked(d)),
        t0: z,
        t1: T::from_f64(len),
        forward: true,
        carrier_id: None, start: 0, end: 1, vertices: None, lifted: None,
    };
    let _ = up;
    let edges = vec![
        line(c, Vec3::new(z, -T::one(), z), 2.0 * core::f64::consts::FRAC_1_SQRT_2),
        line(d, Vec3::new(z - h, h, z), 1.0),
        line(b, dn, 1.0),
    ];
    let corners = vec![c, d, b];
    let _ = first;
    let loops = [FaceLoop { edges: &edges, corners: &corners }];
    let x = Point3::new(z, z, z);
    let (got, rec) = detached(|| place_on_boundary(&loops, x, band()));
    let r = rec.recorded();
    format!("{got:?} | verdicts {:?} | escalations {:?}",
        r.verdicts.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>(), r.escalations)
}

#[test]
fn probe_corner() {
    let e = band().zero_width().at::<f64>();
    println!("box    {}", corner(Interval::from_bounds(0.5 * e, 4.0), true));
    println!("member {}", corner(0.5 * e, true));
    println!("member {}", corner(0.5, true));
    println!("nominal {}", corner(2.0, true));
}

/// Two circles through `(±1, 0, 0)`, their centres off by `d1`, `d2`.
fn circles<T: StoresFoot>(d1: T, d2: T) -> String {
    let z = T::zero();
    let (o, l) = (T::one(), |x: f64| T::from_f64(x));
    let circle = |d: T, tilt: f64| {
        let (s, c) = (l(tilt.sin()), l(tilt.cos()));
        // The plane holds the x axis and (0, c, s).
        let r = (o + d.powi(2)).sqrt();
        Curve3::circle(
            Point3::new(z, d * c, d * s),
            Vec3::new(z, z - s, c),
            geom_core::Size::fixture(r),
            Vec3::new(z, c, s),
        )
    };
    let (a, b) = (circle(d1, 0.3), circle(d2, 1.4));
    let w = (l(-0.4), l(5.8));
    let (sa, sb) = (Span::new(&a, w), Span::new(&b, w));
    let (got, rec) = detached(|| meet(&sa, &sb, band()));
    let r = rec.recorded();
    let pts = got.map(|m| m.points.iter().map(|p| format!("{:?} {:?} {:?}", p.point, p.on_a, p.on_b)).collect::<Vec<_>>());
    format!("{pts:#?}\n verdicts {} escalations {}", r.verdicts.len(), r.escalations.len())
}

#[test]
fn probe_circles() {
    println!("member 1.4: {}", circles(1.4, 1.5));
    println!("nominal 1.5: {}", circles(1.5, 1.5));
    println!("member 1.6: {}", circles(1.6, 1.5));
    for w in [1e-13, 1e-11, 1e-10] {
        println!("box ±{w}: {}", circles(Interval::from_bounds(1.5 - w, 1.5 + w), Interval::from_f64(1.5)));
    }
}

/// The hairpin with branches `h` apart, held to an interval that ends by
/// the point's place on the far branch.
fn hairpin<T: StoresFoot>(h: f64, y: T) -> String {
    let c = geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap(),
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.4, 0.0, 0.0),
            Point3::new(1.4, h, 0.0),
            Point3::new(0.0, h, 0.0),
        ],
        vec![1.0; 4],
    ).unwrap();
    let c = Curve3::Nurbs(std::sync::Arc::new(c));
    let p = c.eval(0.08);
    let ct: Curve3<T> = c.fixture_at(geom_core::lift::Embed);
    let q = Point3::new(T::from_f64(p.x), y, T::zero());
    let l = |x: f64| T::from_f64(x);
    let (got, rec) = detached(|| {
        let f = ct.foot_within(q, (l(0.01), l(0.92)), l(0.08), band());
        f.on_carrier(band())
    });
    format!("{got:?} esc {}", rec.recorded().escalations.len())
}

#[test]
fn probe_hairpin() {
    let h = 4e-10;
    for y in [0.0, 0.5e-10, 1.9e-10, 2.1e-10, 3e-10, 4e-10] {
        println!("member y={y:e}: {}", hairpin(h, y));
    }
    println!("box: {}", hairpin(h, Interval::from_bounds(0.0, h)));
}
