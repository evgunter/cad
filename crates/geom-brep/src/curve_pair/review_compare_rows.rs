//! `meet` over a population, answers and decision logs, for a diff of two trees. Not for merge.
#![allow(clippy::all, clippy::pedantic, unused)]
use super::review_draw::*;
use super::*;
use geom::{Circle, Curve3, Ellipse, Frame, Line};
use geom_core::lift::Stated;
use geom_core::*;
use std::fmt::Write;

fn nudge(r: &mut Rng, f: &Frame<f64>, z: f64) -> Frame<f64> {
    // Second curve's frame: coplanar, tilted a little, lifted a little, or free.
    let (tilt, lift) = match r.n(8) {
        0 | 1 | 2 => (0., 0.),
        3 => (r.lg(0.01 * z, 100. * z), 0.),
        4 => (0., r.lg(0.1 * z, 100. * z)),
        5 => (r.lg(1e-9, 1e-2), r.lg(0.1 * z, 100. * z)),
        6 => (r.u(0.05, 1.5), 0.),
        _ => (r.u(0.05, 1.5), r.u(-0.5, 0.5)),
    };
    let d = r.u(-3., 3.);
    let u = f.u_ref() * d.cos() + f.v_ref() * d.sin();
    let v = f.axis().cross(u);
    let axis = f.axis() * tilt.cos() + v * tilt.sin();
    Frame::new(f.origin() + f.axis() * lift, axis, u)
}

fn log<T: geom::StoresFoot + std::fmt::Debug>(a: &Span<'_, T>, b: &Span<'_, T>, band: Band) -> (String, String) {
    let (got, rec) = k_stats::detached(|| meet(a, b, band));
    let kind = match &got { Ok(m) => format!("ok{}{}", m.points.len(), if m.shared.is_some() { "s" } else { "" }), Err(e) => format!("err {:?}", e.fault).chars().take(28).collect() };
    (format!("{got:?} ## {:?}", rec.recorded()), kind)
}

#[test]
fn dump() {
    let n: u64 = std::env::var("N").ok().and_then(|s| s.parse().ok()).unwrap_or(150);
    let part: u64 = std::env::var("PART").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    let i = <Interval as Real>::from_f64;
    let mut out = String::new();
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for z in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(z, 10. * z).unwrap();
        for (ka, kb) in [(0, 0), (0, 1), (1, 0), (0, 2), (2, 0), (0, 1), (2, 0), (1, 1), (1, 2), (2, 1), (2, 2)] {
            let mut r = Rng(9001 + part * 1000 + ka * 10 + kb);
            for case in 0..n {
                let (a, mut b) = pair(&mut r, ka, kb, 20.);
                // near touches and small offsets
                if r.n(3) == 0 { let d = r.lg(0.1 * z, 1e3 * z); b.mv([d, -d]); }
                let fa = frame(r.n(3));
                // a tilt pivots at the frame's origin, so stand it on the pair
                let p = a.at(0.5 * (a.span().0 + a.span().1));
                let o = fa.at_local((p[0], p[1], 0.));
                let g = nudge(&mut r, &Frame::new(o, fa.axis(), fa.u_ref()), z);
                let mut b2 = b;
                b2.mv([-p[0], -p[1]]);
                let (ca, cb) = (a.curve(&fa), b2.curve(&g));
                let mut spans = [Span::new(&ca, a.span()), Span::new(&cb, b.span())];
                let endless = r.n(12) == 0;
                if endless { for (s, k) in spans.iter_mut().zip([ka, kb]) { if k > 0 { *s = s.endless(); } } }
                let (l, k) = log(&spans[0], &spans[1], band);
                writeln!(out, "{z:e} {ka}{kb} {case} f {l}").unwrap();
                *tally.entry(format!("f {ka}{kb} {k}")).or_default() += 1;
                let (ia, ib) = (ca.fixture_at(Stated(i)), cb.fixture_at(Stated(i)));
                let q = |(x, y): (f64, f64)| (i(x), i(y));
                let mut si = [Span::new(&ia, q(a.span())), Span::new(&ib, q(b.span()))];
                if endless { for (s, k) in si.iter_mut().zip([ka, kb]) { if k > 0 { *s = s.endless(); } } }
                let (l, k) = log(&si[0], &si[1], band);
                writeln!(out, "{z:e} {ka}{kb} {case} i {l}").unwrap();
                *tally.entry(format!("i {ka}{kb} {k}")).or_default() += 1;
            }
        }
    }
    std::fs::write(std::env::var("DUMP").unwrap_or("/tmp/dump.txt".into()), out).unwrap();
    println!("{tally:#?}");
}
