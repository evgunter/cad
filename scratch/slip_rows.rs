
/// The search the reviews of PR 12081 asked for: a corner of two arcs whose
/// second arc starts slipped off the vertex, by nothing, a rounding or up to
/// 0.95 ε, on the rim's far side or on its own side (reflex or a wedge), the
/// vertex on the cell's edge, a hair beside it, or inside. Asked at `tied_rim`
/// and at `present` with the rim shared: every face point of the cell, off the
/// boundary by more than 2 ε, is in the region read, on its side of the zero.
#[test]
fn r12081_slip() {
    let eps = band().zero();
    let n: u64 = std::env::var("R12038_N").ok().and_then(|x| x.parse().ok()).unwrap_or(10000);
    let seed: u64 = std::env::var("R12038_SEED").ok().and_then(|x| x.parse().ok()).unwrap_or(1);
    let mut by: BTreeMap<String, [usize; 3]> = BTreeMap::new();
    let mut bad = 0;
    let mut deepest: f64 = 0.0;
    let from: u64 = std::env::var("R12081_FROM").ok().and_then(|x| x.parse().ok()).unwrap_or(0);
    for i in from..n {
        let mut g = Rng(seed * 7_000_003 + i * 15_485_863);
        let s = g.log(1e-7, 0.1);
        let (to, up) = (g.s(), g.s());
        let b = if g.f() < 0.2 { g.s() * g.log(1.0, 30.0) } else { g.small() };
        let c = if g.f() < 0.5 { g.s() * g.log(1e-2, 1e2) / s.max(1e-3) } else { g.small() };
        // 0: the far side; 1: the rim's own side, reflex; 2: own side, a wedge.
        let layout = (g.f() * 3.0) as usize;
        let d = g.s() * g.log(1e-3, 3.0);
        let b2 = match layout {
            0 => b + d,
            // On the rim's own side its slope over the rim's, the face's way or not.
            1 => b - up * to * d.abs(),
            _ => b + up * to * d.abs(),
        };
        let c2 = if g.f() < 0.5 { c } else { g.r(-3.0, 3.0) };
        let k = g.f();
        let slip = if std::env::var_os("FINESLIP").is_some() { g.log(1e-11, 0.9) * eps } else if k < 0.25 { 0.0 } else if k < 0.5 { 1e-16 } else { g.r(0.3, 0.95) * eps };
        let dir = g.r(0.0, core::f64::consts::TAU);
        let slip = (slip * dir.cos(), slip * dir.sin());
        let mut place = |g: &mut Rng, size: f64| {
            let k = g.f();
            let hair = g.s() * g.log(1e-16, 1e-9);
            let from = if k < 0.3 { 0.0 } else if k < 0.6 { hair } else if k < 0.75 { size } else if k < 0.9 { size + hair } else { g.r(0.0, size) };
            (-from, size - from)
        };
        let u = place(&mut g, s);
        let v = place(&mut g, s * (1.0 + b.abs()));
        let w = Wall2 { n: 10, c, b, to, up, other: Other::Arc, extra: None, second: (c2, b2) };
        let surface = Cyl { c: Vec3::new(0.0, 0.0, 0.0), a: Vec3::new(0.0, 0.0, 1.0), e: V0, b: Vec3::new(0.0, 1.0, 0.0), r: 1.0 }.surface();
        let mut bound = w.bound();
        if layout > 0 {
            // The second arc on the rim's own side, from the vertex, traversed back.
            let mut arc = harmonic_rim(11, if to > 0.0 { [VX, 11] } else { [11, VX] },
                harmonic([slip.0, slip.1 - c2], 1.0, (c2, b2, 0.0)),
                if to > 0.0 { (0.0, 1.0) } else { (-1.0, 0.0) });
            arc.uses[0].plus = up < 0.0;
            bound.edges[1] = arc;
        } else {
            let mut arc = harmonic_rim(11, if to < 0.0 { [VX, 11] } else { [11, VX] },
                harmonic([slip.0, slip.1 - c2], 1.0, (c2, b2, 0.0)),
                if to < 0.0 { (0.0, 1.0) } else { (-1.0, 0.0) });
            arc.uses[0].plus = up > 0.0;
            bound.edges[1] = arc;
        }
        let g2 = |u: f64| slip.1 + b2 * (u - slip.0).sin() - 2.0 * c2 * ((u - slip.0) / 2.0).sin().powi(2);
        let far_u = if layout > 0 { to } else { -to };
        bound.vertices.insert(vertex(10), on_cyl(to, w.g(to)));
        bound.vertices.insert(vertex(11), on_cyl(far_u + slip.0, g2(far_u + slip.0)));
        let ray = i3(Vec3::new(0.0, to, to * b).normalize());
        let bound = bound.with_tie_between(vertex(VX), [edge(10), edge(20)], ray, i3(V0));
        let ball = chart_ball(&surface, u, v);
        let local = Local::of(&bound, ball, band());
        let p = Piece { toward: None, face: face(1), surface: &surface, whole: false, boundary: &bound, u, v, local: &local, ball };
        // The truth off the two graphs over `u`: where the arcs on one side cross
        // within the cell's reach the face is no face, and the case is left out.
        let reach = 2.0 * u.0.abs().max(u.1.abs());
        if layout > 0 {
            let s0 = (g2(1e-12 * to + slip.0) - w.g(1e-12 * to)).signum();
            if (1..400).any(|k| { let x = to * reach * f64::from(k) / 400.0; (g2(x) - w.g(x)).signum() != s0 }) { continue; }
        }
        let is_face = |pu: f64, pv: f64| -> Option<bool> {
            let (h1, h2) = (up * (pv - w.g(pu)), up * (pv - g2(pu)));
            let near = |f: &dyn Fn(f64) -> f64| (0..=40).map(|k| {
                let t = pu + (f64::from(k) / 20.0 - 1.0) * 4.0 * eps;
                (t - pu).hypot(pv - f(t))
            }).fold(f64::INFINITY, f64::min);
            if near(&|t| w.g(t)) < 2.0 * eps || near(&g2) < 2.0 * eps || pu.hypot(pv) < 2.0 * eps { return None; }
            let on_rim = pu * to >= 0.0;
            Some(match layout {
                0 => if on_rim { h1 >= 0.0 } else { h2 >= 0.0 },
                1 => !on_rim || h1 >= 0.0 || h2 <= 0.0,
                _ => on_rim && h1 >= 0.0 && h2 <= 0.0,
            })
        };
        let tie = bound.facts.as_ref().unwrap().ties[&vertex(VX)][0];
        let unposed = FacePoses::default();
        let unposed = Poses::none(&unposed);
        for (at, got) in [
            ("tied_rim", tied_rim(&p, vertex(VX), &tie, band()).map(|t| t.0)),
            ("present", present(&p, &[0], &[vertex(VX)], band(), &unposed).ok()),
        ] {
            let e = by.entry(format!("{at} layout {layout}")).or_default();
            let Some(read) = got else { e[1] += 1; continue; };
            e[0] += 1;
            let pieces: Vec<&Presented<'_>> = match &read {
                Presentation::Of(q) => vec![&**q],
                Presentation::Pair(a, b) => vec![&**a, &**b],
                _ => { continue; }
            };
            let holds = |pu: f64, pv: f64| pieces.iter().any(|q| {
                let inside = pu >= q.x.0 - eps && pu <= q.x.1 + eps && pv >= q.y.0 - eps && pv <= q.y.1 + eps;
                inside && match &q.zero {
                    Zero::Curve(side, c) if side.axis() == Axis::V => {
                        let [_, cv] = c.form.chart().at(iv0(pu));
                        let past = pv - mid(cv);
                        (if side.low() { past } else { -past }) >= -2.0 * eps
                    }
                    _ => true,
                }
            });
            let mut worst = None;
            for a in 0..=24 {
                for f in 0..=24 {
                    let pu = (u.0 + (u.1 - u.0) * f64::from(a) / 24.0).min(u.1);
                    let pv = (v.0 + (v.1 - v.0) * f64::from(f) / 24.0).min(v.1);
                    if !holds(pu, pv) && is_face(pu, pv) == Some(true) {
                        let d = pu.hypot(pv) / eps;
                        if worst.is_none_or(|(w, _, _)| d > w) { worst = Some((d, pu, pv)); }
                    }
                }
            }
            if std::env::var("R12081_CASE").is_ok_and(|c| c == i.to_string()) {
                println!("CASE {i} {at} layout {layout} s {s:e} to {to} up {up} b {b} c {c} b2 {b2} c2 {c2} slip {slip:?} u {u:?} v {v:?} worst {worst:?}");
                for q in &pieces {
                    let z = match &q.zero { Zero::Curve(sd, cv) => format!("curve axis {:?} low {} at u0 {:?} at u1 {:?} t {:?} past {:?}", sd.axis(), sd.low(), cv.form.chart().at(iv0(u.0)), cv.form.chart().at(iv0(u.1)), cv.t, cv.past), z => format!("{z:?}").chars().take(200).collect() };
                    println!("CASE   rect {:?} {:?} zero {z}", q.x, q.y);
                }
                if let Some((_, pu, pv)) = worst { println!("CASE   point ({pu:e}, {pv:e}) rim {:e} arc {:e} face {:?}", w.g(pu), g2(pu), is_face(pu, pv)); }
            }
            if let Some((d, pu, pv)) = worst {
                e[2] += 1;
                bad += 1;
                deepest = deepest.max(d);
                if bad < 8 { println!("BAD {i} {at} layout {layout} s {s:e} slip {slip:?} u {u:?} v {v:?} point ({pu:e}, {pv:e}) {d:.2e} eps off V; region {:?}", pieces.iter().map(|q| (q.x, q.y)).collect::<Vec<_>>()); }
            }
        }
    }
    println!("bad {bad} deepest point {deepest:.3e} eps from V {by:?}");
    assert_eq!(bad, 0);
}
