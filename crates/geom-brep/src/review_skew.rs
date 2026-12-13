//! Reviewer probe for PR 9167: a frame admitted with a rounding-level skew.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, dead_code)]
use crate::review_dy::{Dy, sin_cos};
use geom::Conic;
use geom_core::{Point3, Vec3};

#[test]
fn review_9167_admitted_skew_frame() {
    let u = geom_core::UNIT_ROUNDOFF;
    for k in [0.0, 4.0, 12.0, 20.0, 28.0] {
        for a in [1.0, 1e3] {
            let axis = Vec3::new(0.0, 0.0, 1.0);
            let u_ref = Vec3::new(1.0, 0.0, k * u);
            let Some(frame) = geom::Frame::admitted(Point3::new(0.0, 0.0, 0.0), axis, u_ref) else {
                println!("S k={k}: not admitted");
                continue;
            };
            let e = geom::Ellipse::new(frame, geom_core::Size::fixture(a), geom_core::Size::fixture(0.5 * a));
            let c = Point3::new(0.0, 0.0, -0.125 * a);
            let line = geom::Line { origin: c, dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)) };
            let (big, small) = (1.0 * a, 0.25 * a);
            let position = e.position();
            let h = position.height(c, Vec3::new(0.0, 0.0, 1.0));
            let form = crate::conic_torus_form(&e, line, big, small);
            let (uu, vv) = (e.u_ref(), e.v_ref());
            let (mut worst_h, mut worst_f, mut worst_j) = (0.0f64, 0.0f64, 0.0f64);
            for i in 0..64 {
                let t = f64::from(i) * core::f64::consts::TAU / 64.0;
                let (s, co) = sin_cos(t);
                let q: [Dy; 3] = core::array::from_fn(|j| {
                    let (cj, uj, vj) = ([c.x, c.y, c.z][j], [uu.x, uu.y, uu.z][j], [vv.x, vv.y, vv.z][j]);
                    Dy::of(-cj).add(&Dy::of(uj).mul(&Dy::of(a)).mul(&co)).add(&Dy::of(vj).mul(&Dy::of(0.5 * a)).mul(&s))
                });
                let hh = q[2].clone();
                let ss = q[0].mul(&q[0]).add(&q[1].mul(&q[1])).add(&q[2].mul(&q[2]));
                let kk = Dy::of(big).mul(&Dy::of(big)).sub(&Dy::of(small).mul(&Dy::of(small)));
                let p = ss.add(&kk);
                let f = p.mul(&p).sub(&Dy::int(4).mul(&Dy::of(big)).mul(&Dy::of(big)).mul(&ss.sub(&hh.mul(&hh))));
                let got_h = h.value_at(t);
                worst_h = worst_h.max(Dy::of(got_h.value).sub(&hh).to_f64().abs() / got_h.error);
                let got_f = form.f.value_at(t);
                worst_f = worst_f.max(Dy::of(got_f.value).sub(&f).to_f64().abs() / got_f.error);
                let jet = crate::conic_torus_jet(&e, line, big, small, t);
                worst_j = worst_j.max(Dy::of(jet[0].value).sub(&f).to_f64().abs() / jet[0].error);
            }
            println!("S k={k} a={a:e}: share of bound spent: height {worst_h:.3}, form value {worst_f:.3}, jet value {worst_j:.3}");
        }
    }
}

#[test]
fn review_9167_net_on_an_admitted_skew_frame() {
    use geom_core::{Bounds, Interval, Real};
    let u = geom_core::UNIT_ROUNDOFF;
    let fi = Interval::from_f64;
    for k in [0.0, 4.0, 12.0, 20.0, 28.0] {
        for a in [1.0, 1e3, 1e6] {
            let axis = Vec3::new(0.0, 0.0, 1.0);
            let u_ref = Vec3::new(1.0, 0.0, k * u);
            let Some(frame) = geom::Frame::admitted(Point3::new(0.0, 0.0, 0.0), axis, u_ref) else { continue };
            let e = geom::Ellipse::new(frame, geom_core::Size::fixture(a), geom_core::Size::fixture(0.5 * a));
            let (uu, vv) = (e.u_ref(), e.v_ref());
            let curve = geom::Curve3::Ellipse(e);
            let breaks = [0.0, 0.25, 0.5, 0.75, 1.0];
            let Ok(net) = crate::carrier_net::carrier_net(&curve, (0.0, 1.0), &breaks) else { println!("T k={k} a={a:e}: refused"); continue };
            let (knots, _, coords) = net.operand();
            let p = knots.degree();
            let (mut worst, mut width) = (0.0f64, 0.0f64);
            for (s_k, pair) in breaks.windows(2).enumerate() {
                for j in 0..=16 {
                    let t = (pair[0] + (pair[1] - pair[0]) * f64::from(j) / 16.0).clamp(pair[0], pair[1]);
                    let (s, co) = sin_cos(t);
                    let si = (fi(t) - fi(pair[0])) / (fi(pair[1]) - fi(pair[0]));
                    for d in 0..3 {
                        let (uj, vj) = ([uu.x, uu.y, uu.z][d], [vv.x, vv.y, vv.z][d]);
                        let want = Dy::of(uj).mul(&Dy::of(a)).mul(&co).add(&Dy::of(vj).mul(&Dy::of(0.5 * a)).mul(&s));
                        let ctl = &coords[d][s_k * p..=s_k * p + p];
                        let val = ctl.iter().enumerate().fold(Interval::zero(), |acc, (i, bz)| {
                            acc + *bz * fi(geom_core::spline::pieces::binomial(p, i)) * si.powi(i as i32) * (Interval::one() - si).powi((p - i) as i32)
                        });
                        let out = Dy::of(val.lo()).sub(&want).to_f64().max(want.sub(&Dy::of(val.hi())).to_f64());
                        if d == 2 { width = width.max(val.hi() - val.lo()); }
                        worst = worst.max(out);
                    }
                }
            }
            println!("T k={k} a={a:e}: net's worst miss of the stored curve {worst:.3e} (z box width {width:.3e}, skew·a = {:.3e})", k * u * a);
        }
    }
}
