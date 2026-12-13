//! Review probes for PR 9138, second read (the chosen seam).
use super::{Conic, Ellipse, Held};
use crate::curves::Curve3;
use crate::frame::Frame;
use core::f64::consts::PI;
use geom_core::{Bounds, Interval, Point3, Real, Size, Vec3};

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn s(&mut self) -> f64 {
        2.0 * self.f() - 1.0
    }
}

fn ellipses(rng: &mut Rng, n: usize) -> Vec<(String, Ellipse<f64>)> {
    let mut out = Vec::new();
    for i in 0..n {
        let nrm = Vec3::new(rng.s(), rng.s(), rng.s() + 0.01);
        let toward = Vec3::new(rng.s(), rng.s() + 0.02, rng.s());
        let at = Point3::new(10.0 * rng.s(), 10.0 * rng.s(), 10.0 * rng.s());
        let a = 10f64.powf(3.0 * rng.s());
        let ratio = match i % 6 {
            0 => 1.0,
            1 => 1.0 + 1e-15,
            2 => 1.0 - 1e-12,
            3 => 1.0 + 3e-16,
            _ => 10f64.powf(2.0 * rng.s()),
        };
        let b = a * ratio;
        let (sa, sb) = (Size::fixture(a), Size::fixture(b));
        let anch = Ellipse::anchored(at, nrm, toward, sa, sb);
        let f = Conic::frame(&anch);
        out.push((format!("centre a={a:e} b={b:e}"), Ellipse::new(f, sa, sb)));
        out.push((format!("arc a={a:e} b={b:e}"), anch));
        for k in 1..4 {
            out.push((
                format!("arc turned {k} a={a:e} b={b:e}"),
                anch.seamed_near(f64::from(k) * PI / 2.0),
            ));
        }
    }
    out
}

fn thetas() -> Vec<f64> {
    let mut t: Vec<f64> = (0..=96).map(|i| -PI + 2.0 * PI * f64::from(i) / 96.0).collect();
    for k in -8i32..=8 {
        let base = f64::from(k) * PI / 8.0;
        for d in [-1e-9, -4e-16, 0.0, 4e-16, 1e-9] {
            t.push(base + d);
            t.push(f64::from_bits((base + d).to_bits() + 1));
        }
    }
    t.extend([-0.0, 7.0, -9.5, 100.0, 1e6]);
    t
}

fn vbits(e: &Ellipse<f64>) -> [u64; 3] {
    let v = e.frame().motion().v().get();
    [v.x, v.y, v.z].map(f64::to_bits)
}
fn ubits(e: &Ellipse<f64>) -> [u64; 3] {
    let v = e.at.u_ref();
    [v.x, v.y, v.z].map(f64::to_bits)
}

/// Every two outputs on one ellipse are each other's restatements,
/// bitwise; the middle lands within a quarter turn of zero; seaming a
/// seamed ellipse again changes nothing but the end.
#[test]
fn any_two_chosen_seams_are_restatements() {
    let mut rng = Rng(9138);
    let ths = thetas();
    let (mut same, mut half) = (0usize, 0usize);
    let mut range = (f64::INFINITY, f64::NEG_INFINITY);
    for (what, e) in ellipses(&mut rng, 72) {
        let outs: Vec<Ellipse<f64>> = ths.iter().map(|&t| e.seamed_across(t)).collect();
        let mut distinct: Vec<Ellipse<f64>> = Vec::new();
        for o in &outs {
            if !distinct.iter().any(|d| {
                Curve3::Ellipse(*d).same_content(&Curve3::Ellipse(*o))
                    && vbits(d) == vbits(o)
                    && ubits(d) == ubits(o)
            }) {
                distinct.push(*o);
            }
        }
        assert!(distinct.len() <= 2, "{what}: {} distinct seams", distinct.len());
        for a in &distinct {
            for b in &distinct {
                let r = a.restatements().map(|r| {
                    Curve3::Ellipse(r).same_content(&Curve3::Ellipse(*b)) && vbits(&r) == vbits(b)
                });
                match r {
                    [true, false, false, false] => same += 1,
                    [false, true, false, false] => half += 1,
                    _ => panic!("{what}: {r:?}\n{a:?}\n{b:?}"),
                }
            }
            // idempotent up to the end: re-seaming an output stays in the pair
            for &t in &[0.0, 1.0, 2.0, 3.0, -1.0, -2.5] {
                let again = a.seamed_across(t);
                assert!(
                    distinct.iter().any(|d| Curve3::Ellipse(*d).same_content(&Curve3::Ellipse(again))
                        && vbits(d) == vbits(&again)),
                    "{what}: re-seaming an output at {t} leaves the pair:\n{a:?}\n{again:?}"
                );
            }
        }
        let scale = (Conic::center(&e) - Point3::origin()).norm() + 2.0 * e.semi_u().max(e.semi_v());
        for (&t, o) in ths.iter().zip(&outs) {
            let found = (0..4).map(|k| f64::from(k) * PI / 2.0).find(|sh| {
                [0.0, 0.9, 2.1, -1.3].iter().all(|d| {
                    (o.point_at(t + d - sh) - e.point_at(t + d)).norm()
                        <= 64.0 * f64::EPSILON * scale * (1.0 + t.abs())
                })
            });
            let Some(sh) = found else {
                panic!("{what}: θ={t}: the seamed ellipse is not the locus at any quarter shift");
            };
            if (e.semi_u() - e.semi_v()).abs() > 1e-9 * e.semi_u() && t.abs() <= 4.0 {
                let mut s = (t - sh) % (2.0 * PI);
                if s > PI {
                    s -= 2.0 * PI
                }
                if s <= -PI {
                    s += 2.0 * PI
                }
                range = (range.0.min(s), range.1.max(s));
                assert!(s.abs() <= PI / 2.0 + 1e-8, "{what}: θ={t}: lands at {s}");
            }
        }
    }
    eprintln!("pairs: same {same}, half {half}; the middle's parameter range {range:?}");
}

fn lift(e: &Ellipse<f64>) -> Ellipse<Interval> {
    e.map_scalar(|f| f.map_scalar(Interval::from_f64), &geom_core::lift::Stated(Interval::from_f64))
}
fn uwidth(e: &Ellipse<Interval>) -> f64 {
    let u = e.at.u_ref();
    [u.x, u.y, u.z].into_iter().map(|c| c.hi() - c.lo()).fold(0.0, f64::max)
}
fn swidth(e: &Ellipse<Interval>) -> f64 {
    (e.semi_u().hi() - e.semi_u().lo()).max(e.semi_v().hi() - e.semi_v().lo())
}

/// At Interval no θ, however wide, and no overlap of the semi-axes
/// hulls a seam: the output's frame and sizes are as narrow as the
/// input's. And how often the Interval pick differs from the f64 pick.
#[test]
fn no_interval_straddle_hulls_a_seam() {
    let mut rng = Rng(4242);
    let (mut n, mut differ_end, mut differ_axis) = (0usize, 0usize, 0usize);
    let mut examples = Vec::new();
    for (what, e) in ellipses(&mut rng, 48) {
        let ei = lift(&e);
        for &t in &thetas() {
            for w in [0.0, 1e-15, 1e-12, 1e-9, 1e-6, 1e-3, 0.2, 2.0, 7.0] {
                let ti = Interval::from_bounds(t - w, t + w);
                let o = ei.seamed_across(ti);
                n += 1;
                assert!(
                    uwidth(&o) <= 4.0 * f64::EPSILON && swidth(&o) <= swidth(&ei),
                    "{what}: θ={t} ±{w}: a hulled seam, u width {:e}",
                    uwidth(&o)
                );
                let of = e.seamed_across(t);
                // compare the pick: semi order for the axis, u_ref sign for the end
                let axis_same = (o.semi_u().lo() == of.semi_u()) && (o.semi_v().lo() == of.semi_v());
                let u = o.at.u_ref();
                let uf = of.at.u_ref();
                let dot = u.x.lo() * uf.x + u.y.lo() * uf.y + u.z.lo() * uf.z;
                if !axis_same {
                    differ_axis += 1;
                    if examples.len() < 6 { examples.push(format!("AXIS {what} θ={t} ±{w}")); }
                } else if dot < 0.0 {
                    differ_end += 1;
                    if w == 0.0 && examples.len() < 12 { examples.push(format!("END {what} θ={t:e} ±0")); }
                }
            }
        }
    }
    eprintln!("{n} Interval calls: the end differs from f64's in {differ_end}, the axis in {differ_axis}");
    for x in examples { eprintln!("  {x}"); }
}

/// The exact ties: equal semi-axes, a middle whose cosine is exactly
/// zero, and overlapping semi-axis enclosures.
#[test]
fn the_exact_ties_keep_the_stored_seam() {
    let f = Frame::new(Point3::new(1.0, 2.0, 3.0), Vec3::new(0.3, 0.4, 0.5), Vec3::new(1.0, -0.2, 0.1));
    let size = Size::fixture;
    // equal semi-axes: the stored axis, at every θ
    let eq = Ellipse::new(f, size(1.5), size(1.5));
    for t in [0.0, 1.0, 2.0, 3.0, -1.0, -2.0] {
        let o = eq.seamed_across(t);
        assert!(ubits(&o) == ubits(&eq) || o.at.u_ref().equals_exactly(-eq.at.u_ref()), "equal semis θ={t}");
    }
    // a major-stored centre-held ellipse at θ = 0: sin θ = 0 exactly, a tie on the end
    let major = Ellipse::new(f, size(2.0), size(1.0));
    let (z, nz) = (major.seamed_across(0.0), major.seamed_across(-0.0));
    eprintln!("θ=0: u {:?}; θ=-0: u {:?}", z.at.u_ref(), nz.at.u_ref());
    assert_eq!(ubits(&z), ubits(&nz), "±0 pick one end");
    let tiny = [1e-300, -1e-300, 5e-324, -5e-324, 1e-17, -1e-17, 1e-12, -1e-12];
    for t in tiny {
        let o = major.seamed_across(t);
        eprintln!("θ={t:e}: same end as θ=0: {}", ubits(&o) == ubits(&z));
    }
    // arc-held, θ near π/2: cos θ is 6e-17, never exactly zero
    let arc = Ellipse::anchored(Point3::new(1.0, 2.0, 3.0), Vec3::new(0.3, 0.4, 0.5), Vec3::new(1.0, -0.2, 0.1), size(2.0), size(1.0));
    for t in [PI / 2.0, -PI / 2.0, f64::from_bits((PI / 2.0).to_bits() + 1), 3.0 * PI / 2.0] {
        let o = arc.seamed_across(t);
        eprintln!("arc θ={t}: cos {:e}: kept {}", t.cos(), ubits(&o) == ubits(&arc));
    }
    // overlapping semi-axis enclosures at Interval: a tie on the axis, the stored seam kept
    let fi = f.map_scalar(Interval::from_f64);
    for (a, b, w) in [(1.0, 1.0 - 1e-15, 1e-14), (1.0 + 5e-15, 1.0, 4e-15), (1.0, 1.0 + 5e-15, 4e-15)] {
        let wide = |x: f64| Interval::from_bounds(x - w, x + w);
        let e = Ellipse::new(fi, Size::new(wide(a)).unwrap(), Size::new(wide(b)).unwrap());
        for t in [0.0, 0.3, 1.0, 2.0, 3.0, -1.6] {
            let o = e.seamed_across(Interval::from_f64(t));
            assert!(uwidth(&o) <= 4.0 * f64::EPSILON, "a={a} b={b}: hulled");
            assert!(o.semi_u().lo() == e.semi_u().lo() && o.semi_u().hi() == e.semi_u().hi(), "a={a} b={b} θ={t}: the stored axis is kept at an axis tie");
        }
    }
    let _ = Held::<f64>::Centre;
}
