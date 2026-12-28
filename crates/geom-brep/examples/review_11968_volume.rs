//! Review of PR 11968: an elliptic wall's face measured with its edges read
//! over their own spans, against a quadrature of the wall.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::panic,
    missing_docs
)]
use geom::{Curve3, Frame, SectionAxes, Surface};
use geom_brep::props::{LoopEdge, curved_face_loops};
use geom_brep::{FaceSense, PlaneEllipticSection, Reach};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Decide, Dual, Interval, Point3, Real, Size, Tol, UnitVec3, Vec3};
fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn lit<T: Real>(x: f64) -> T {
    T::from_f64(x)
}
fn frame<T: Real>() -> Frame<T> {
    let v = |x: f64, y: f64, z: f64| {
        Vec3::new(
            lit::<T>(x) / lit(3.0),
            lit::<T>(y) / lit(3.0),
            lit::<T>(z) / lit(3.0),
        )
    };
    Frame::new(
        Point3::new(lit(-0.5), lit(4.0), lit(1.25)),
        v(2.0, 2.0, 1.0),
        v(1.0, -2.0, 2.0),
    )
}
fn wall<T: Real>(a: f64, b: f64) -> Surface<T> {
    Surface::EllipticCylinder {
        frame: frame(),
        section: SectionAxes::fixture_at(a, b, Tol::witness()),
    }
}
/// The height `h + p cos u + q sin u` as the kernel's own section of that plane.
fn section<T: Decide>(a: f64, b: f64, (h, p, q): (f64, f64, f64), flip: bool) -> Curve3<T> {
    let f = frame::<T>();
    // v - (p/a) x - (q/b) y = h
    let m = f.axis() - f.u_ref() * (lit::<T>(p) / lit(a)) - f.v_ref() * (lit::<T>(q) / lit(b));
    let n = m.normalize() * lit::<T>(if flip { -1.0 } else { 1.0 });
    let across = f.v_ref() - n * f.v_ref().dot(n);
    let plane = Surface::Plane {
        frame: Frame::new(f.origin() + f.axis() * lit(h), n, across.normalize()),
    };
    match geom_brep::plane_elliptic_section(
        &plane,
        &wall(a, b),
        &Reach::fixture(f.origin(), lit(5.0)),
        band(),
    ) {
        Ok(PlaneEllipticSection::Ellipse(c) | PlaneEllipticSection::Circle(c)) => c,
        o => panic!("{o:?}"),
    }
}
fn angle(a: f64, b: f64, p: Point3<f64>) -> f64 {
    let f = frame::<f64>();
    let w = p - f.origin();
    (w.dot(f.v_ref()) / b).atan2(w.dot(f.u_ref()) / a)
}
/// The edge over `u0 → u1` of the section at `T`, its parameters found at `f64`.
fn along<T: Decide>(
    a: f64,
    b: f64,
    cut: (f64, f64, f64),
    flip: bool,
    (u0, u1): (f64, f64),
) -> LoopEdge<T> {
    let c = section::<f64>(a, b, cut, flip);
    let at = angle(a, b, c.eval(0.0));
    let sense = if angle(a, b, c.eval(1e-4)) - at > 0.0 && angle(a, b, c.eval(1e-4)) - at < 1.0
        || angle(a, b, c.eval(1e-4)) - at < -5.0
    {
        1.0
    } else {
        -1.0
    };
    let (t0, t1) = (sense * (u0 - at), sense * (u1 - at));
    LoopEdge::hand_built(
        section::<T>(a, b, cut, flip),
        lit(t0.min(t1)),
        lit(t0.max(t1)),
        t0 < t1,
        0,
        1,
    )
}
fn up<T: Decide>(a: f64, b: f64, u: f64, (v0, v1): (f64, f64)) -> LoopEdge<T> {
    let f = frame::<T>();
    let (s, c) = u.sin_cos();
    let foot = f.origin() + f.u_ref() * lit(a * c) + f.v_ref() * lit(b * s);
    LoopEdge::hand_built(
        Curve3::line(foot, f.axis_unit()),
        lit(v0.min(v1)),
        lit(v0.max(v1)),
        v0 < v1,
        0,
        1,
    )
}
type Cut = (f64, f64, f64);
fn at(c: Cut, u: f64) -> f64 {
    c.0 + c.1 * u.cos() + c.2 * u.sin()
}
/// Flux about the world origin and area, by Gauss–Legendre on three nodes.
fn oracle(a: f64, b: f64, lo: Cut, hi: Cut, (u0, u1): (f64, f64)) -> (f64, f64) {
    let f = frame::<f64>();
    let o = f.origin() - Point3::origin();
    let (ou, ov) = (o.dot(f.u_ref()), o.dot(f.v_ref()));
    let x = 0.6f64.sqrt();
    let n = 4000;
    let w = (u1 - u0) / f64::from(n);
    let (mut fl, mut ar) = (0.0, 0.0);
    for i in 0..n {
        for (z, g) in [(-x, 5.0 / 18.0), (0.0, 8.0 / 18.0), (x, 5.0 / 18.0)] {
            let u = u0 + w * (f64::from(i) + 0.5 + 0.5 * z);
            let (s, c) = u.sin_cos();
            let high = (hi.0 - lo.0) + (hi.1 - lo.1) * c + (hi.2 - lo.2) * s;
            fl += g * w * high * (a * b + ou * b * c + ov * a * s);
            ar += g * w * high * (b * c).hypot(a * s);
        }
    }
    (fl, ar)
}
fn measure<T: Decide>(a: f64, b: f64, loops: Vec<Vec<LoopEdge<T>>>) -> Result<(T, T), String> {
    let l: Vec<&[LoopEdge<T>]> = loops.iter().map(Vec::as_slice).collect();
    curved_face_loops(&wall(a, b), &l, FaceSense::ALONG, band())
        .map(|m| (m.flux, m.area))
        .map_err(|e| format!("{e:?}").chars().take(150).collect())
}
fn loops<T: Decide>(
    a: f64,
    b: f64,
    lo: Cut,
    hi: Cut,
    (u0, u1): (f64, f64),
    flip: bool,
) -> Vec<Vec<LoopEdge<T>>> {
    if u1 - u0 > 6.28 {
        return vec![
            vec![along(a, b, lo, flip, (u0, u1))],
            vec![along(a, b, hi, !flip, (u1, u0))],
        ];
    }
    vec![vec![
        along(a, b, lo, flip, (u0, u1)),
        up(a, b, u1, (at(lo, u1), at(hi, u1))),
        along(a, b, hi, !flip, (u1, u0)),
        up(a, b, u0, (at(hi, u0), at(lo, u0))),
    ]]
}
fn faces() {
    let tau = core::f64::consts::TAU;
    for (a, b) in [(2.0, 1.25), (0.75, 2.0), (1.0, 1.00001), (3.0, 0.25)] {
        for (what, span, lo, hi) in [
            ("whole turn", (0.0, tau), (0.0, 0.1, 0.0), (2.0, -0.3, 0.4)),
            (
                "whole turn from 2.2",
                (2.2, 2.2 + tau),
                (0.0, 0.1, 0.0),
                (2.0, -0.3, 0.4),
            ),
            (
                "whole turn, 300 m",
                (0.3, 0.3 + tau),
                (0.0, 200.0, 0.0),
                (2.0, 200.0, -0.5),
            ),
            (
                "over the seam",
                (-0.4, 0.5),
                (0.0, 0.1, 0.0),
                (2.0, -0.3, 0.4),
            ),
            (
                "over the seam at pi",
                (2.9, 3.5),
                (0.0, 0.1, 0.0),
                (2.0, -0.3, 0.4),
            ),
            (
                "past half a turn",
                (0.2, 0.2 + 4.0),
                (0.0, 0.1, 0.0),
                (2.0, -0.3, 0.4),
            ),
            (
                "nearly a turn",
                (0.2, 0.2 + 6.1),
                (0.0, 0.1, 0.0),
                (2.0, -0.3, 0.4),
            ),
            (
                "exactly half",
                (0.2, 0.2 + tau / 2.0),
                (0.0, 0.1, 0.0),
                (2.0, -0.3, 0.4),
            ),
            (
                "1 km, short",
                (0.7, 0.7011),
                (-900.0 * 0.7f64.cos(), 900.0, 0.0),
                (1.0, 0.0, 0.1),
            ),
            (
                "1 km both",
                (1.2, 1.201),
                (-700.0 * 1.2f64.sin(), 0.0, 700.0),
                (3.0 - 500.0 * 1.2f64.cos(), 500.0, 0.0),
            ),
        ] {
            let (fl, ar) = oracle(a, b, lo, hi, span);
            for flip in [false, true] {
                let line = match measure(a, b, loops::<f64>(a, b, lo, hi, span, flip)) {
                    Ok((g, r)) => format!(
                        "flux {:+.1e} area {:+.1e}",
                        (g - fl) / fl.abs().max(1.0),
                        (r - ar) / ar
                    ),
                    Err(e) => format!("REFUSED {e}"),
                };
                let wide = match measure(a, b, loops::<Interval>(a, b, lo, hi, span, flip)) {
                    Ok((g, _)) => format!(
                        "holds {} width {:.0e}",
                        g.lo() - 1e-9 * fl.abs().max(1.0) <= fl
                            && fl <= g.hi() + 1e-9 * fl.abs().max(1.0),
                        g.hi() - g.lo()
                    ),
                    Err(e) => format!("REFUSED {}", e.chars().take(110).collect::<String>()),
                };
                let dual = measure(a, b, loops::<Dual<f64>>(a, b, lo, hi, span, flip))
                    .map(|m| m.0.value - fl);
                println!(
                    "({a}, {b}) {what} flip {flip}: {line} | interval {wide} | dual {}",
                    dual.is_ok()
                );
            }
        }
    }
}
/// A circle through the wall point at `u = 0` that touches it there, at the
/// slope `phi`, over so short a span that it stands within the zero band.
fn osculating() {
    let eps = Tol::witness().eps();
    let (a, b) = (2.0, 1.25);
    let f = frame::<f64>();
    for (radius, share) in [
        (0.5, 0.5),
        (3.0, 0.5),
        (3.0, 0.9),
        (10.0, 0.5),
        (100.0, 0.5),
        (1000.0, 0.5),
    ] {
        let phi: f64 = 0.7;
        let kappa = a / (b * b) * phi.cos().powi(2);
        let s = (2.0 * eps * share / (1.0f64 / radius - kappa).abs()).sqrt();
        let t = f.v_ref() * phi.cos() + f.axis() * phi.sin();
        let p0 = f.origin() + f.u_ref() * a + f.axis() * 1.0;
        let centre = p0 - f.u_ref() * radius;
        let c = Curve3::Circle(geom::Circle::new(
            Frame::new(centre, f.u_ref().cross(t), f.u_ref()),
            Size::fixture(radius),
        ));
        let hi = LoopEdge::hand_built(c.clone(), 0.0, s / radius, false, 0, 1);
        let off = (0..=50)
            .map(|i| {
                geom_brep::implicit_residual(&wall(a, b), c.eval(s / radius * f64::from(i) / 50.0))
                    .abs()
            })
            .fold(0.0, f64::max);
        let u1 = angle(a, b, c.eval(s / radius));
        let top = 1.0 + radius * (s / radius).sin() * phi.sin();
        let edges = vec![vec![
            along(a, b, (0.0, 0.0, 0.0), false, (0.0, u1)),
            up(a, b, u1, (0.0, top)),
            hi,
            up(a, b, 0.0, (1.0, 0.0)),
        ]];
        // The truth: the height runs evenly to its end, to a part in 1e6 of the rise.
        let area = 0.5 * (1.0 + top) * b * u1;
        let wide = 0.5 * (top - 1.0) * b * u1;
        println!(
            "circle of {radius} m, span {s:e} m, off the wall {:.2} eps: {}",
            off / eps,
            match measure(a, b, edges) {
                Ok((_, r)) => format!(
                    "MEASURED area {r:e} for {area:e}: off {:e}, over the length {:e} m; the whole part over the level is {wide:e}",
                    r - area,
                    (r - area) / (b * u1)
                ),
                Err(e) => format!("refused {e}"),
            }
        );
    }
}
/// An edge whose ends stand on the wall and whose middle does not.
fn leaves() {
    let eps = Tol::witness().eps();
    let f = frame::<f64>();
    let (a, b) = (2.0, 1.25);
    for bands in [0.5, 3.0, 12.0, 30.0, 1e4] {
        for (what, span) in [
            ("half a turn", (0.0, core::f64::consts::PI)),
            ("near its end", (0.0, 0.4)),
            ("clear of it", (1.3, 1.8)),
        ] {
            let c = Curve3::Ellipse(geom::Ellipse::new(
                Frame::new(f.origin() + f.axis(), f.axis(), f.u_ref()),
                Size::fixture(a),
                Size::fixture(b + bands * eps),
            ));
            let hi = LoopEdge::hand_built(c, span.0, span.1, false, 0, 1);
            let l = vec![vec![
                along(a, b, (0.0, 0.0, 0.0), false, span),
                up(a, b, span.1, (0.0, 1.0)),
                hi,
                up(a, b, span.0, (1.0, 0.0)),
            ]];
            println!(
                "middle off by {bands} eps, {what}: {}",
                match measure(a, b, l) {
                    Ok(m) => format!("measured {m:?}"),
                    Err(e) => e,
                }
            );
        }
    }
    let _ = UnitVec3::<f64>::exact_x();
}
fn main() {
    println!("eps {:e}", Tol::witness().eps());
    match std::env::args().nth(1).as_deref() {
        Some("faces") => faces(),
        Some("osculating") => osculating(),
        _ => leaves(),
    }
}
