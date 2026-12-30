#![allow(warnings, clippy::all)]
use super::{Cone, Dir, Fan, Material};
use geom_core::k_stats::Bracket;
use geom_core::test_support::fixture;
use geom_core::{Band, Decide, Interval, ParamSymbol, Point3, Sym, SymBudget, Tol, Vec3};
fn band() -> Band { Band::linear(Tol::witness()).unwrap() }
fn over<R>(symbol: &str, (mid, half): (f64, f64), read: impl FnOnce(Sym<Interval>) -> R) -> R {
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    let symbol = ParamSymbol::new(77);
    let (read, _) = geom_core::sym::with_session(budget, || {
        let boxed = Interval::from_bounds(-half, half);
        read(fixture::<Sym<Interval>>(mid) + Sym::param_over(symbol, boxed, -half, half))
    });
    read
}

/// rv: over a box against its members, runs drawn unknown.
#[allow(warnings)]
pub(crate) fn rv_boxes() {
    let mut state = std::env::var("SEED").map_or(1u64, |s| s.parse().unwrap()).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut f = move || { state ^= state << 13; state ^= state >> 7; state ^= state << 17;
        f64::from(u32::try_from(state >> 33).unwrap()) / f64::from(1_u32 << 31) };
    let z = band().zero();
    let (mut members, mut runref, mut turns, mut passed_by, mut marked) = (0usize, 0usize, 0usize, 0usize, 0usize);
    let (mut boxes, mut cert, mut bad_ref, mut bad_other, mut cert_ref) = (0usize, 0usize, 0usize, 0usize, 0usize);
    let start = std::time::Instant::now();
    while start.elapsed().as_secs() < 55 {
        // Two slabs' corners tied over z = 0, each sheet of a few wedges.
        let kind = (f() * 3.0) as usize;
        let n = 3 + (f() * 3.0) as usize;
        let lean = [0.0, 0.5 * z, 0.9 * z][(f() * 3.0) as usize] * if f() < 0.5 { 1.0 } else { -1.0 };
        let reach: Vec<f64> = (0..8).map(|_| 0.1 + f()).collect();
        let unknown: Vec<bool> = (0..32).map(|_| f() < 0.75).collect();
        let turn0 = f() * 6.0;
        let half = [0.3, 0.05, 1e-3, 1e-6][(f() * 4.0) as usize];
        let moves = (f() * 3.0) as usize;
        let ql = [0.5, 3.0, 30.0][(f() * 3.0) as usize];
        let qz = [0.4, -0.4, 5.0 * z, 30.0 * z, -30.0 * z][(f() * 5.0) as usize];
        let qt = f() * 6.283;
        let ang: Vec<f64> = (0..8).map(|_| 0.4 + 0.8 * f()).collect();
        let first = (f() * 8.0) as usize;
        // read at t: sheet A whole turn in n wedges about z = 0 facing up split
        // into two sectors; a wall corner: B above.
        fn go<T: Decide>(t: T, c: (&[f64], &[bool], &[f64], f64, f64, f64, f64, f64, usize, usize, usize)) -> (Option<Material>, bool, usize) {
            let (reach, unknown, ang, turn0, lean, ql, qz, qt, first, kind, moves) = c;
            let k = fixture::<T>;
            let o = Point3::<T>::origin();
            let mut u = 0;
            let mut ray = |r: Vec3<T>, div: bool| { let d = super::point_ray(o, o + r); u += 1; if div && unknown[u % 32] || unknown[(u * 7 + 3) % 32] { d.of_unknown_run() } else { d } };
            let spin = |a: T, r: f64, h: T| Vec3::new(a.cos() * k(r), a.sin() * k(r), h);
            let mv = if moves == 0 { t } else { T::zero() }; let mb = if moves == 2 { t } else { T::zero() };
            // Corner A (below z = 0): wide wedge from a0 to a0+A in two wedges, its walls down.
            let a0 = k(0.0); let a1 = k(ang[0]) + mv; let a2 = k(ang[0] + ang[1]) ;
            let b0 = k(turn0); let b1 = b0 + k(ang[2]) + mb; let b2 = b0 + k(ang[2] + ang[3]);
            let down = Vec3::new(T::zero(), T::zero(), k(-reach[6]));
            let up = Vec3::new(T::zero(), T::zero(), k(reach[7]));
            let h = |a: f64| k(lean * a);
            let ra = [spin(a0, reach[0], k(0.0)), spin(a1, reach[1], k(0.0)), spin(a2, reach[2], k(0.0))];
            let rb = [spin(b0, reach[3], h(1.0)), spin(b1, reach[4], h(0.3)), spin(b2, reach[5], h(0.5))];
            let mut fans = Vec::new();
            // A's top: outward +z; rays clockwise as the file's cone does (b, a).
            fans.push(Fan { outward: ra[2].cross(ra[0]).normalize() * k(-1.0), apex: o, rays: vec![ray(ra[2], false), ray(ra[1], true), ray(ra[0], false)] });
            fans.push(Fan { outward: ra[0].cross(down).normalize() * k(-1.0), apex: o, rays: vec![ray(ra[0], false), ray(down, false)] });
            fans.push(Fan { outward: down.cross(ra[2]).normalize() * k(-1.0), apex: o, rays: vec![ray(down, false), ray(ra[2], false)] });
            // B above
            fans.push(Fan { outward: rb[0].cross(rb[2]).normalize() * k(-1.0), apex: o, rays: vec![ray(rb[0], false), ray(rb[1], true), ray(rb[2], false)] });
            fans.push(Fan { outward: rb[2].cross(up).normalize() * k(-1.0), apex: o, rays: vec![ray(rb[2], false), ray(up, false)] });
            fans.push(Fan { outward: up.cross(rb[0]).normalize() * k(-1.0), apex: o, rays: vec![ray(up, false), ray(rb[0], false)] });
            let n = fans.len(); fans.rotate_left(first % n);
            let q = if moves == 1 { k(qt) + t } else { k(qt) };
            let q = Vec3::new(q.cos() * k(ql), q.sin() * k(ql), k(qz * ql));
            let Ok(cone) = Cone::gathered(o, fans, Vec::new()) else { return (None, false, 1) };
            let bracket = Bracket::open();
            let got = cone.reads_tied(super::point_ray(o, o + q), &[], band());
            let log = bracket.finish();
            let run = got.as_ref().err().is_some_and(|w| w.run_unknown());
            let gone = log.marks.iter().any(|m| m.site == super::REFERENCES_PASSED.site());
            (got.ok(), run, log.escalations.len() + usize::from(gone) * 1000)
        }
        let c = (&reach[..], &unknown[..], &ang[..], turn0, lean, ql, qz, qt, first, kind, moves);

        let mem = |t: f64| std::panic::catch_unwind(|| go::<f64>(t, c)).unwrap_or((None, false, 0));
        let at: Vec<f64> = (-10..=10).map(|i| i as f64 * 0.03 + 0.0007).collect();
        let got: Vec<_> = at.iter().map(|&t| mem(t)).collect();
        for (p, w) in at.windows(2).zip(got.windows(2)) {
            members += 1;
            if w[0].1 { runref += 1; }
            if (w[0].0, w[0].1) == (w[1].0, w[1].1) { continue }
            let (mut lo, mut hi) = (p[0], p[1]);
            for _ in 0..45 { let m = 0.5 * (lo + hi); let g = mem(m); if (g.0, g.1) == (w[0].0, w[0].1) { lo = m } else { hi = m } }
            turns += 1;
            for (off, half) in [(0.0, 1e-5), (0.9e-3, 1e-3), (-0.9e-3, 1e-3), (0.0, 1e-3)] {
                let mid = lo + off;
                let Ok(boxed) = std::panic::catch_unwind(|| over("rv", (mid, half), |t| go(t, c))) else { continue };
                boxes += 1;
                if boxed.0.is_none() || boxed.2 % 1000 > 0 { continue }
                // `gone` marks count as uncertified; tell the two apart.
                let clean = boxed.2 == 0;
                cert += usize::from(clean); passed_by += usize::from(!clean);
                for i in -8..=8 {
                    let t = mid + half * (1.0 - 1e-9) * f64::from(i) / 8.0;
                    let m = mem(t);
                    if m.0 == boxed.0 { continue }
                    if m.0.is_none() { if clean { bad_ref += 1; if m.1 { cert_ref += 1; } } else { marked += 1 }
                        if clean && bad_ref < 5 { println!("REFUSES {boxed:?} member {m:?} t {t} mid {mid} half {half} {c:?}"); } }
                    else { bad_other += 1; println!("OTHER clean {clean} {boxed:?} {m:?} t {t} {c:?}"); }
                    break;
                }
            }
        }
    }
    println!("members {members} refusing for a run {runref}, turns {turns}; boxes {boxes} certify {cert}, answer with a mark {passed_by}; certified and a member refuses {bad_ref} (for a run {cert_ref}); marked and a member refuses {marked}; answers otherwise {bad_other}");
}

/// One dihedral edge: sheet `s` on z = 0, y > 0, its runs known; sheet `on`
/// from the same edge at `open` from it, its divider's run unknown; `q` in `s`'s plane, off it.
fn dihedral<T: Decide>(open: T, qx: f64) -> (Option<Material>, bool, usize, bool) {
    let k = fixture::<T>;
    let o = Point3::<T>::origin();
    let ray = |r: Vec3<T>| super::point_ray(o, o + r);
    let l = Vec3::new(k(1.0), k(0.0), k(0.0));
    let ds = Vec3::new(k(0.0), k(1.0), k(0.0));
    let don = Vec3::new(k(0.0), open.cos(), T::zero() - open.sin());
    let s = Fan { outward: Vec3::new(k(0.0), k(0.0), k(1.0)), apex: o, rays: vec![ray(l), ray(ds), ray(l * k(-1.0))] };
    let on = Fan { outward: Vec3::new(k(0.0), T::zero() - open.sin(), T::zero() - open.cos()), apex: o, rays: vec![ray(l * k(-1.0)), ray(don).of_unknown_run(), ray(l)] };
    let cone = Cone::gathered(o, vec![s, on], Vec::new()).unwrap();
    let q = Vec3::new(k(qx), k(-1.0), k(0.0));
    let bracket = Bracket::open();
    let got = cone.reads_tied(super::point_ray(o, o + q), &[], band());
    let log = bracket.finish();
    let run = got.as_ref().err().is_some_and(|w| w.run_unknown());
    (got.ok(), run, log.escalations.len(), log.marks.iter().any(|m| m.site == super::REFERENCES_PASSED.site()))
}
pub(crate) fn rv_dihedral() {
    let right = core::f64::consts::FRAC_PI_2;
    for mode in [crate::rv::NOREF, 0] {
        crate::rv::set(mode);
        println!("mode {mode} (1 is without the refusal): answer, for a run, escalations, mark");
        for qx in [0.0, 0.3, -2.0] {
            for d in [-0.5, -0.01, -1e-6, 0.0, 1e-6, 0.01, 0.5] { println!("  qx {qx} open 90° {d:+}: {:?}", dihedral::<f64>(right + d, qx)); }
            for half in [0.2, 0.01, 1e-6] { println!("  qx {qx} BOX 90° ± {half}: {:?}", over("d", (right, half), |t| dihedral(t, qx))); }
        }
    }
    crate::rv::set(0);
}
