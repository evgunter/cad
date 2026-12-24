//! Review probe: brute force containment, and the old reading beside the new.
use super::super::*;
use super::{across, ipt, iv, ivec, point, unit, unit_at};
use crate::Curve3;
use crate::curves::NurbsCurve3;
use core::f64::consts::TAU;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, KnotVector};
use std::collections::BTreeMap;
use test_utils::fuzz::{self, Rng};

type I = Interval;
type S = Vec<Point3<I>>;

fn sc(v: Vec3<I>, k: I) -> Vec3<I> {
    Vec3::new(v.x * k, v.y * k, v.z * k)
}

#[derive(Default, Debug)]
struct Stat {
    reads: usize,
    out_i: usize,
    out_f: f64,
    looser_abs: f64,
    looser_ulp: f64,
    tighter: f64,
}

#[test]
fn brute() {
    let mut rng = fuzz::start("review::brute");
    let mut stats: BTreeMap<String, Stat> = BTreeMap::new();
    let mut first: Vec<String> = Vec::new();
    for case in 0..260 {
        for out in [0.0, 1e3, 1e6] {
            build(&mut rng, out, case, &mut stats, &mut first);
        }
    }
    for (k, s) in &stats {
        println!("{k:28} {s:?}");
    }
    for f in first.iter().take(20) {
        println!("BAD {f}");
    }
    assert!(first.is_empty());
}

fn build(
    rng: &mut Rng,
    out: f64,
    case: usize,
    stats: &mut BTreeMap<String, Stat>,
    first: &mut Vec<String>,
) {
    let away = unit(rng) * out;
    let c = point(rng, 1.0) + away;
    // Frames: orthonormal, or skew and scaled.
    let axis1 = unit(rng);
    let (axis, u) = match case % 3 {
        0 => (axis1, across(axis1, rng)),
        1 => (axis1 * rng.range(0.3, 2.0), unit(rng) * rng.range(0.3, 2.0)),
        _ => (axis1, (across(axis1, rng) + axis1 * 0.2) * 1.3),
    };
    let sign = |r: &mut Rng| if r.range(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
    let major = rng.range(0.0, 2.0) * sign(rng);
    let minor = rng.range(0.05, 1.5) * sign(rng);
    let half = rng.range(0.05, 1.0) * sign(rng);
    let turn = (rng.range(-7.0, 7.0), rng.range(-7.0, 7.0));
    let tilt = (rng.range(-7.0, 7.0), rng.range(-7.0, 7.0));
    let h = (rng.range(-2.0, 2.0), rng.range(-2.0, 2.0));
    let pts: Vec<Point3<f64>> = (0..6).map(|_| point(rng, 1.0) + away).collect();
    let ip: Vec<_> = pts.iter().map(|&p| ipt(p)).collect();
    let knots =
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0, 3.0], 3).unwrap();
    let w: Vec<f64> = (0..6).map(|_| rng.range(0.3, 3.0)).collect();
    let spline = Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(knots, pts.clone(), w).unwrap(),
    ));
    let (au, uu) = (axis1, across(axis1, rng));
    let sz = |x: f64| geom_core::Size::new(x).unwrap();
    let (sa, sb) = (sz(1.0 + major.abs()), sz(minor.abs().min(0.9)));
    let held = Curve3::ellipse_anchored(c, au, uu, (sa, sb)).unwrap();
    let lift = |k: &Curve3<f64>| k.fixture_at(geom_core::lift::Stated(Interval::from_f64));
    let (isp, iheld) = (lift(&spline), lift(&held));

    let win = |(a, b): (f64, f64)| ParamWindow::new(iv(a), iv(b));
    let fwin = |(a, b): (f64, f64)| ParamWindow::new(a, b);
    let ff = Frame::new(c, axis, u);
    let fi = Frame::new(ipt(c), ivec(axis), ivec(u));
    let (iu, iva, ia) = (fi.u_ref(), fi.v_ref(), fi.axis());
    let rho = |t: I| {
        let (s, k) = t.sin_cos();
        sc(iu, k) + sc(iva, s)
    };
    let lerp = |(a, b): (f64, f64), s: f64| {
        let x = a + (b - a) * s;
        x.clamp(a.min(b), a.max(b))
    };
    let mut r = |n: usize| -> Vec<f64> {
        let mut v = vec![0.0, 1.0];
        v.extend((0..n).map(|_| rng.range(0.0, 1.0)));
        v
    };
    let ss = r(24);
    let tt = r(24);
    let kk = r(24);
    let ci = ipt(c);
    let ring = |maj: f64, uw: (f64, f64), vw: (f64, f64)| -> S {
        ss.iter()
            .flat_map(|&s| tt.iter().take(8).map(move |&t| (s, t)))
            .map(|(s, t)| {
                let ro = rho(iv(lerp(uw, s)));
                let (sv, cv) = iv(lerp(vw, t)).sin_cos();
                ci + sc(ro, iv(maj)) + sc(sc(ro, cv) + sc(ia, sv), iv(minor))
            })
            .collect()
    };
    let arc: S = ss
        .iter()
        .chain(&tt)
        .map(|&s| {
            let (sn, cs) = iv(lerp(turn, s)).sin_cos();
            ci + sc(iu, iv(major) * cs) + sc(iva, iv(minor) * sn)
        })
        .collect();
    // solids about the unit axis
    let ax1 = unit_at(ivec(axis1));
    let fax1 = unit_at(axis1);
    let e1 = ivec(uu);
    let e1 = e1 - sc(ax1.get(), e1.dot(ax1.get()) / ax1.get().norm_squared());
    let e2 = ax1.get().cross(e1);
    let solid = |rad: &dyn Fn(I) -> I| -> S {
        let mut v = Vec::new();
        for (&s, &t) in ss.iter().zip(&tt) {
            for &k in kk.iter().take(6) {
                let hh = iv(lerp(h, s));
                let (sn, cs) = iv(TAU * t).sin_cos();
                let d = sc(e1, cs) + sc(e2, sn);
                let d = sc(d, iv(1.0) / d.norm());
                v.push(ci + sc(ax1.get(), hh) + sc(d, rad(hh) * iv(k * (1.0 - 1e-12))));
            }
        }
        v
    };
    let tan = half.tan();
    let slab_pts = solid(&|_| iv(minor.abs()));
    let fr_pts = solid(&|x| (x * iv(tan)).abs());
    let within_f = Cover::segment(pts[0], pts[1]).unwrap();
    let within_i = Cover::segment(ip[0], ip[1]).unwrap();
    // wall / cone surfaces over the heights `within` spans
    let un = sc(ia, iv(1.0) / ia.norm());
    let (w0, w1) = ((ip[0] - ci).dot(un), (ip[1] - ci).dot(un));
    let (wl, wh) = (w0.hi().min(w1.hi()), w0.lo().max(w1.lo()));
    let inside = |x: &Point3<I>| {
        let q = (*x - ci).dot(un);
        q.lo() >= wl && q.hi() <= wh
    };
    let wall: S = ss
        .iter()
        .flat_map(|&s| tt.iter().take(10).map(move |&t| (s, t)))
        .map(|(s, t)| {
            let ro = sc(rho(iv(TAU * s)), iv(minor));
            let goal = iv(lerp((wl, wh), t)) - ro.dot(un);
            ci + ro + sc(un, iv((goal.lo() + goal.hi()) * 0.5))
        })
        .filter(inside)
        .collect();
    let conep: S = ss
        .iter()
        .flat_map(|&s| tt.iter().take(10).map(move |&t| (s, t)))
        .map(|(s, t)| {
            let (sn, cs) = iv(half).sin_cos();
            let g = sc(ia, cs) + sc(rho(iv(TAU * s)), sn);
            let v = iv(lerp((wl, wh), t)) / g.dot(un);
            ci + sc(g, iv((v.lo() + v.hi()) * 0.5))
        })
        .filter(inside)
        .collect();
    let seg = |a: usize, b: usize| -> S {
        ss.iter().map(|&s| ip[a] + sc(ip[b] - ip[a], iv(s))).collect()
    };
    let cv = |k: &Curve3<I>, (a, b): (f64, f64)| -> S {
        ss.iter().chain(&tt).map(|&s| k.eval(iv(lerp((a, b), s)))).collect()
    };
    let cat = |a: S, b: S| a.into_iter().chain(b).collect::<S>();
    let conv = {
        let (a, b) = (seg(0, 1), arc.clone());
        a.iter()
            .zip(&b)
            .zip(&kk)
            .map(|((x, y), &k)| *x + sc(*y - *x, iv(k)))
            .collect::<S>()
    };
    let sp = (0.4, 2.3);
    let far = c + unit(&mut fuzz::start("x")) * 1e4;
    let mut rows: Vec<(&str, Option<Cover<f64>>, Option<Cover<I>>, S)> = vec![
        ("points", Cover::points(pts.clone()), Cover::points(ip.clone()), ip.clone()),
        ("segment", Cover::segment(pts[0], pts[1]), Cover::segment(ip[0], ip[1]), seg(0, 1)),
        ("arc", Cover::arc(&ff, (major, minor), fwin(turn)), Cover::arc(&fi, (iv(major), iv(minor)), win(turn)), arc.clone()),
        ("whole", Cover::arc(&ff, (major, minor), CoverSpan::Whole), Cover::arc(&fi, (iv(major), iv(minor)), CoverSpan::Whole), arc.clone()),
        ("held arc", held.cover_over(fwin(turn)).ok(), iheld.cover_over(win(turn)).ok(), cv(&iheld, turn)),
        ("slab", Cover::slab(c, fax1, minor, fwin(h)), Cover::slab(ci, ax1, iv(minor), win(h)), slab_pts),
        ("frustum", Cover::frustum(c, fax1, tan, fwin(h)), Cover::frustum(ci, ax1, iv(tan), win(h)), fr_pts),
        ("wall", Cover::wall(&ff, minor, &within_f), Cover::wall(&fi, iv(minor), &within_i), wall),
        ("cone", Cover::cone(&ff, half, &within_f), Cover::cone(&fi, iv(half), &within_i), conep),
        ("patch", Cover::patch(&ff, (major, minor), fwin(turn), fwin(tilt)), Cover::patch(&fi, (iv(major), iv(minor)), win(turn), win(tilt)), ring(major, turn, tilt)),
        ("tube", Cover::tube(&ff, major, minor), Cover::tube(&fi, iv(major), iv(minor)), ring(major, (0.0, TAU), (0.0, TAU))),
        ("sphere", Cover::sphere(&ff, minor), Cover::sphere(&fi, iv(minor)), ring(0.0, (0.0, TAU), (0.0, TAU))),
        ("net+spline", spline.cover_over(fwin(sp)).ok(), isp.cover_over(win(sp)).ok(), cv(&isp, sp)),
        ("meet", Cover::tube(&ff, major, minor).zip(Cover::patch(&ff, (major, minor), fwin(turn), fwin(tilt))).map(|(a, b)| a.meet(b)),
            Cover::tube(&fi, iv(major), iv(minor)).zip(Cover::patch(&fi, (iv(major), iv(minor)), win(turn), win(tilt))).map(|(a, b)| a.meet(b)), ring(major, turn, tilt)),
        ("hull", Cover::segment(pts[0], pts[1]).zip(Cover::arc(&ff, (major, minor), fwin(turn))).map(|(a, b)| a.hull(b)),
            Cover::segment(ip[0], ip[1]).zip(Cover::arc(&fi, (iv(major), iv(minor)), win(turn))).map(|(a, b)| a.hull(b)), cat(seg(0, 1), arc.clone())),
        ("convex", Cover::segment(pts[0], pts[1]).zip(Cover::arc(&ff, (major, minor), fwin(turn))).map(|(a, b)| a.hull(b).convex()),
            Cover::segment(ip[0], ip[1]).zip(Cover::arc(&fi, (iv(major), iv(minor)), win(turn))).map(|(a, b)| a.hull(b).convex()), conv),
    ];
    let dirs: Vec<(Vec3<f64>, Vec3<I>)> = {
        let mut r2 = fuzz::start("review::dirs");
        for _ in 0..case {
            unit(&mut r2);
        }
        let e = unit(&mut r2);
        let wide = |e: Vec3<f64>, w: f64| e.map(|x| Interval::from_bounds(x - w, x + w));
        vec![
            (e, ivec(e)),
            (e * 37.0, ivec(e * 37.0)),
            (e * 1e-9, ivec(e * 1e-9)),
            (e * 1e-300, ivec(e * 1e-300)),
            (Vec3::new(0.0, 0.0, 0.0), ivec(Vec3::new(0.0, 0.0, 0.0))),
            (e, wide(e, 1e-6)),
            (e, wide(e, 0.9)),
        ]
    };
    let mut from = |rows: &mut Vec<(&str, Option<Cover<f64>>, Option<Cover<I>>, S)>, name: &str, p: Point3<f64>, pi: Point3<I>| {
        for (what, f, i, samples) in rows.iter() {
            let (Some(f), Some(i)) = (f, i) else { continue };
            for (k, (e, ei)) in dirs.iter().enumerate() {
                let s = stats.entry(format!("{what}/{name}/{out:e}")).or_default();
                let (flo, fhi) = f.range_along(p, *e);
                let (lo, hi) = i.range_along(pi, *ei);
                let old_hi = i.support(*ei) - (pi - Point3::origin()).dot(*ei);
                let old_lo = Interval::zero() - i.support(-*ei) - (pi - Point3::origin()).dot(*ei);
                let size = (pi - Point3::origin()).norm().hi() + 1e-300 + (ci - pi).norm().hi() + 10.0;
                let el = ei.norm().hi();
                s.reads += 1;
                let loose = (hi.hi() - old_hi.hi()).max(old_lo.lo() - lo.lo());
                s.looser_abs = s.looser_abs.max(loose / el.max(1e-300));
                s.looser_ulp = s.looser_ulp.max(loose / (size * el * f64::EPSILON + 1e-320));
                s.tighter = s.tighter.max((old_hi.hi() - hi.hi()) / el.max(1e-300));
                for x in samples {
                    // a member of the direction's enclosure
                    let v = (*x - pi).dot(ivec(*e));
                    if v.lo() > hi.hi() || v.hi() < lo.lo() || hi.hi().is_nan() || lo.lo().is_nan() {
                        s.out_i += 1;
                        if first.len() < 40 {
                            first.push(format!("{what} {name} out {out:e} dir#{k} case {case}: {v:?} not in [{lo:?},{hi:?}]"));
                        }
                    }
                    if k < 5 {
                        let over = (v.lo() - fhi).max(flo - v.hi());
                        s.out_f = s.out_f.max(over / (size * el * f64::EPSILON + 1e-320));
                    }
                }
            }
        }
    };
    let near = pts[2];
    from(&mut rows, "in", pts[0], ipt(pts[0]));
    from(&mut rows, "beside", near, ipt(near));
    from(&mut rows, "far", far, ipt(far));
    let wide_p = near.map(|x| Interval::from_bounds(x - 1e-3, x + 1e-3));
    from(&mut rows, "widep", near, wide_p);
}

/// A wall whose stored origin stands far down its axis from its window.
#[test]
fn stored_origin_far() {
    let c = Point3::new(0.0, 0.0, -1e4);
    let f = Frame::new(ipt(c), ivec(Vec3::unit_z()), ivec(Vec3::unit_x()));
    let p = ipt(Point3::new(0.0, 0.0, 0.5));
    let e = Vec3::new(0.6, 0.0, 0.8).map(|x| Interval::from_bounds(x - 1e-6, x + 1e-6));
    let win = |a: f64, b: f64| ParamWindow::new(iv(a), iv(b));
    let ax = unit_at(ivec(Vec3::unit_z()));
    let near = Cover::slab(ipt(Point3::origin()), ax, iv(1.0), win(0.0, 1.0)).unwrap();
    let far = Cover::slab(ipt(c), ax, iv(1.0), win(1e4, 1e4 + 1.0)).unwrap();
    let cone = Cover::frustum(ipt(c), ax, iv(1e-4), win(1e4, 1e4 + 1.0)).unwrap();
    let _ = f;
    for (w, k) in [("origin at the window", near), ("origin 1e4 down the axis", far), ("frustum, apex 1e4 down", cone)] {
        println!("{w}: {:?}", k.range_along(p, e));
    }
}

/// Every `Pieced` arm holds its pieces, from a point near and far.
#[test]
fn pieced_holds() {
    let mut rng = fuzz::start("review::pieced");
    let mut n = 0;
    let mut kinds = std::collections::BTreeMap::<&str, u32>::new();
    for _ in 0..60 {
        for out in [0.0, 1e3, 1e6] {
            let away = unit(&mut rng) * out;
            let o = point(&mut rng, 1.0) + away;
            let a = unit(&mut rng);
            let u = across(a, &mut rng);
            let sz = |x: f64| geom_core::Size::new(x).unwrap();
            let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0, 3.0], 3).unwrap();
            let net: Vec<_> = (0..6).map(|_| point(&mut rng, 1.0) + away).collect();
            let spiric = Curve3::spiric(
                o, a, u,
                crate::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
                0.3,
                geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
            ).unwrap();
            for (what, c, (lo, hi)) in [
                ("ellipse", Curve3::ellipse(o, a, sz(2.0), sz(0.7), u).unwrap(), (0.0, 6.0)),
                ("held", Curve3::ellipse_anchored(o, a, u, (sz(2.0), sz(0.7))).unwrap(), (0.0, 6.0)),
                ("spline", Curve3::Nurbs(std::sync::Arc::new(NurbsCurve3::new(knots, net, vec![1.0; 6]).unwrap())), (0.0, 3.0)),
                ("spiric", spiric, (0.0, 6.0)),
            ] {
                let c = c.fixture_at(geom_core::lift::Stated(Interval::from_f64));
                let cut = |k: usize| lo + (hi - lo) * k as f64 / 5.0;
                let windows: Vec<_> = (0..5).map(|k| ParamWindow::new(iv(cut(k)), iv(cut(k + 1)))).collect();
                let pieces = c.pieces_over(&windows);
                *kinds.entry(match &pieces.0 { Pieces::Arcs { .. } => "arcs", Pieces::Covers(_) => "covers", Pieces::Met { .. } => "met" }).or_default() += 1;
                for p in [o, o + unit(&mut rng) * 1e4] {
                    let e = unit(&mut rng) * 3.0;
                    let ranges = pieces.range_along(ipt(p), ivec(e));
                    for (k, r) in ranges.iter().enumerate() {
                        let (l, h) = r.unwrap();
                        for j in 0..=20 {
                            let t = (cut(k) + (cut(k + 1) - cut(k)) * j as f64 / 20.0).clamp(cut(k), cut(k + 1));
                            let x = (c.eval(iv(t)) - ipt(p)).dot(ivec(e));
                            assert!(l.lo() <= x.hi() && x.lo() <= h.hi(), "{what} {out} piece {k}: {x:?} [{l:?},{h:?}]");
                            n += 1;
                        }
                    }
                }
            }
        }
    }
    println!("{n} samples, {kinds:?}");
}
