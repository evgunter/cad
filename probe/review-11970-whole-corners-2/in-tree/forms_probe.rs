//! Reviewer probe: `parting` on forms given by their principal bends, dumped
//! for a 50-digit check outside.
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Decide, Interval, Lever, Mat3, NonzeroSign, Vec3};

use super::forms::{Parting, parting};
use crate::bound_side::FaceBend;

fn frame(seed: u64) -> [Vec3<f64>; 3] {
    let mut s = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let mut r = || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((s >> 11) as f64) / ((1u64 << 53) as f64) - 0.5 };
    let n = Vec3::new(r(), r(), r()).normalize();
    let t = n.cross(if n.x.abs() < 0.6 { Vec3::unit_x() } else { Vec3::unit_y() }).normalize();
    [t, n.cross(t), n]
}

#[derive(Clone, Copy, Debug)]
struct Form { k1: f64, k2: f64, th: f64, s: f64, junk: f64 }

trait K: Decide { fn k(v: f64, w: f64, at: f64) -> Self; }
impl K for f64 { fn k(v: f64, w: f64, at: f64) -> Self { v + v.abs() * w * at } }
impl K for Interval { fn k(v: f64, w: f64, at: f64) -> Self { if at == 2.0 { Interval::from_bounds(v - v.abs() * w, v + v.abs() * w) } else { { let x = v + v.abs() * w * at; Interval::from_bounds(x, x) } } } }

fn bend<T: K>(f: Option<Form>, w: f64, at: f64, [t, sv, n]: [Vec3<f64>; 3]) -> FaceBend<T> {
    let Some(f) = f else { return FaceBend::Plane };
    let k = |v: f64| -> T { T::k(v, w, at) };
    let (e1, e2) = (t * f.th.cos() + sv * f.th.sin(), sv * f.th.cos() - t * f.th.sin());
    let lift = |v: Vec3<f64>| Vec3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z));
    let (k1, k2) = (k(f.k1), k(f.k2));
    let col = |j: usize| {
        let c = |v: Vec3<f64>| [v.x, v.y, v.z][j];
        (lift(e1) * (k1 * T::from_f64(c(e1))) + lift(e2) * (k2 * T::from_f64(c(e2)))) * T::from_f64(-f.s)
            + lift(n * c(e1) + e1 * c(n)) * T::from_f64(f.junk * f.s.abs() * f.k1.abs().max(f.k2.abs()))
            + lift(n * c(n)) * T::from_f64(f.junk * 0.7 * f.s.abs() * f.k1.abs().max(f.k2.abs()))
    };
    FaceBend::Implicit {
        gradient: lift(n * f.s),
        hessian: Mat3::from_cols(col(0), col(1), col(2)),
        radius: T::from_f64(1.0 / f.k1.abs().max(f.k2.abs())),
        round: None,
    }
}

fn show<T: K>(read: &Result<Option<Parting<T>>, geom_core::decision::Escalation<super::forms::FormRead>>, [t, s, _]: [Vec3<f64>; 3]) -> String {
    let mid = |v: T| v.middle().unwrap_or(f64::NAN);
    let bearing = |d: geom_core::UnitVec3<T>| {
        let d = d.get();
        let d = Vec3::new(mid(d.x), mid(d.y), mid(d.z));
        d.dot(s).atan2(d.dot(t)).rem_euclid(core::f64::consts::PI)
    };
    let sg = |s: NonzeroSign| if s == NonzeroSign::Positive { "+" } else { "-" };
    match read {
        Err(e) => format!("Err {}", format!("{e:?}").chars().take(400).collect::<String>().split("predicate").nth(1).unwrap_or("?").chars().take(40).collect::<String>().replace(' ', "")),
        Ok(None) => "None".into(),
        Ok(Some(Parting::Same)) => "Same".into(),
        Ok(Some(Parting::Clear(s))) => format!("Clear {}", sg(*s)),
        Ok(Some(Parting::Touch { line, side })) => format!("Touch {} {:.17e}", sg(*side), bearing(*line)),
        Ok(Some(Parting::Cross { lines, over })) => format!("Cross {:.17e} {:.17e} {:.17e}", bearing(lines[0]), bearing(lines[1]), bearing(*over)),
    }
}

#[test]
fn probe_dump() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let mut out = String::new();
    let mut id = 0u64;
    let mags = [1e-6, 1e-4, 1e-2, 0.3, 1.0, 7.0, 1e2, 1e4, 1e6];
    let mut cases: Vec<(Option<Form>, Option<Form>, f64)> = Vec::new();
    let mut s = 99u64;
    let mut r = || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((s >> 11) as f64) / ((1u64 << 53) as f64) };
    for &ka in &mags {
        for &kb in &mags {
            for shape in 0..8 {
                let (th_a, th_b) = (3.0 * r(), 3.0 * r());
                let sa = if r() < 0.5 { 1.0 } else { -2.5 };
                let sb = if r() < 0.5 { 0.4 } else { -1.0 };
                let (fa, fb) = match shape {
                    0 => (Form { k1: ka, k2: ka * (0.2 + r()), th: th_a, s: sa, junk: r() }, Form { k1: kb, k2: -kb * r(), th: th_b, s: sb, junk: r() }),
                    1 => (Form { k1: ka, k2: 0.0, th: th_a, s: sa, junk: 0.0 }, Form { k1: kb, k2: 0.0, th: th_b, s: sb, junk: r() }),
                    2 => (Form { k1: ka, k2: 0.0, th: th_a, s: sa, junk: r() }, Form { k1: kb, k2: 0.0, th: th_a, s: sb, junk: 0.0 }),
                    3 => (Form { k1: -ka, k2: ka * r(), th: th_a, s: sa, junk: r() }, Form { k1: kb, k2: kb, th: th_b, s: sb, junk: r() }),
                    4 => (Form { k1: ka, k2: ka * 1e-20, th: th_a, s: sa, junk: r() }, Form { k1: -kb, k2: 0.0, th: th_b, s: sb, junk: r() }),
                    5 => (Form { k1: ka, k2: -ka, th: th_a, s: sa, junk: r() }, Form { k1: kb, k2: -kb, th: th_b, s: sb, junk: r() }),
                    6 => (Form { k1: ka, k2: ka, th: th_a, s: sa, junk: r() }, Form { k1: ka * (1.0 + kb * 1e-9), k2: ka, th: th_a, s: sb, junk: r() }),
                    _ => (Form { k1: ka, k2: 0.5 * ka, th: th_a, s: sa, junk: r() }, Form { k1: ka * (1.0 + 1e-3 * kb.min(1.0)), k2: 0.5 * ka * (1.0 - 1e-6 * kb.min(1.0)), th: th_a + 1e-4 * r(), s: sb, junk: r() }),
                };
                for reach in [1.0, 0.01, 100.0] {
                    cases.push((Some(fa), Some(fb), reach));
                    if shape < 2 { cases.push((Some(fa), None, reach)); cases.push((None, Some(fb), reach)); }
                }
            }
        }
    }
    for (fa, fb, reach) in cases {
        id += 1;
        let fr = frame(id);
        let lever = |x: f64| geom_core::test_support::fixture_lever(x);
        let n64 = geom_core::UnitVec3::along(fr[2]);
        let run64 = |w: f64, at: f64| geom_core::k_stats::detached(|| parting::<f64>(n64, [bend(fa, w, at, fr), bend(fb, 0.0, 0.0, fr)], lever(reach), band));
        let (read, _) = run64(0.0, 0.0);
        let p = |f: Option<Form>| match f { None => "plane 0 0 0 1".to_string(), Some(f) => format!("form {:.17e} {:.17e} {:.17e} {:.17e}", f.k1, f.k2, f.th, f.s) };
        out.push_str(&format!("{id} | {} | {} | {reach} | {}", p(fa), p(fb), show(&read, fr)));
        // over a box on the first face's bends
        for w in [1e-12, 1e-6, 1e-2] {
            let nb = geom_core::UnitVec3::along(Vec3::new({ let x = fr[2].x; Interval::from_bounds(x, x) }, { let x = fr[2].y; Interval::from_bounds(x, x) }, { let x = fr[2].z; Interval::from_bounds(x, x) }));
            let lev = geom_core::test_support::fixture_lever::<Interval>(Interval::from_bounds(reach, reach));
            let (over, rec) = geom_core::k_stats::detached(|| parting::<Interval>(nb, [bend(fa, w, 2.0, fr), bend(fb, 0.0, 0.0, fr)], lev, band));
            let closed = over.is_ok() && rec.recorded().escalations.is_empty();
            let mut note = if closed { "closed".to_string() } else { "open".to_string() };
            if closed {
                let kind = |s: String| s.split(' ').take(2).collect::<Vec<_>>().join(" ");
                let want = kind(show(&over, fr));
                for at in [-1.0, 0.0, 1.0, 0.37] {
                    let (m, mrec) = run64(w, at);
                    let got = kind(show(&m, fr));
                    if got.split(' ').next() != want.split(' ').next() || (want.starts_with("Clear") || want.starts_with("Touch")) && got != want {
                        note = format!("BOXPARTS box {want} member({at}) {got}");
                    } else if mrec.recorded().verdicts != rec.recorded().verdicts {
                        note = format!("RECORDPARTS box {want} member({at})");
                    }
                }
            }
            out.push_str(&format!(" | w{w:e} {note}"));
        }
        out.push('\n');
    }
    let path = std::env::var("PROBE_OUT").unwrap_or_else(|_| "/tmp/forms.out".into());
    std::fs::write(&path, out).unwrap();
    println!("{id} cases at {path}");
}
