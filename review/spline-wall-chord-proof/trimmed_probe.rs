/// Reviewer's probes (PR 10717, claim 3). Included in `trimmed.rs`'s tests.
mod rv {
    use super::*;
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> f64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
        }
        fn at(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.next() }
        fn pick(&mut self, n: usize) -> usize { (self.next() * n as f64) as usize }
    }
    fn gl(n: usize) -> Vec<(f64, f64)> {
        (1..=n).map(|i| {
            let mut x = (core::f64::consts::PI * (i as f64 - 0.25) / (n as f64 + 0.5)).cos();
            let mut d = 1.0;
            for _ in 0..50 {
                let (mut a, mut b) = (1.0, x);
                for k in 2..=n { let c = ((2 * k - 1) as f64 * x * b - (k - 1) as f64 * a) / k as f64; a = b; b = c; }
                d = n as f64 * (x * b - a) / (x * x - 1.0);
                x -= b / d;
            }
            (0.5 * (x + 1.0), 1.0 / ((1.0 - x * x) * d * d))
        }).collect()
    }
    /// The signed double integral `∫_p^q ∫_{lo}^{ℓ(u)} f dv du`, cut at every
    /// knot of `v`, and at `u`'s and at the chord's crossings: apart from the lane.
    fn under(c: &reference::Chart, a: (f64, f64), b: (f64, f64)) -> f64 {
        let (sign, a, b) = if a.0 <= b.0 { (1.0, a, b) } else { (-1.0, b, a) };
        if a.0 == b.0 { return 0.0; }
        let l = |u: f64| if a.1 == b.1 { a.1 } else { a.1 + (u - a.0) * ((b.1 - a.1) / (b.0 - a.0)) };
        let mut us = vec![a.0, b.0];
        us.extend(c.ku.iter().copied().filter(|&k| k > a.0 && k < b.0));
        for &k in &c.kv {
            if (a.1 - k) * (b.1 - k) < 0.0 {
                let u = a.0 + (k - a.1) / (b.1 - a.1) * (b.0 - a.0);
                if u > a.0 && u < b.0 { us.push(u); }
            }
        }
        us.sort_by(f64::total_cmp);
        let g = gl(18);
        let mut out = 0.0;
        for w in us.windows(2) {
            if w[1] <= w[0] { continue; }
            for &(x, wx) in &g {
                let u = w[0] + (w[1] - w[0]) * x;
                let top = l(u).clamp(c.kv[0], *c.kv.last().unwrap());
                let mut vs = vec![c.kv[0]];
                vs.extend(c.kv.iter().copied().filter(|&k| k > c.kv[0] && k < top));
                vs.push(top);
                vs.dedup();
                for s in vs.windows(2) {
                    for &(y, wy) in &g {
                        out += wx * (w[1] - w[0]) * wy * (s[1] - s[0]) * c.fg(u, s[0] + (s[1] - s[0]) * y).0;
                    }
                }
            }
        }
        sign * out
    }
    fn truth(c: &reference::Chart, poly: &[(f64, f64)]) -> f64 {
        -(0..poly.len()).map(|i| under(c, poly[i], poly[(i + 1) % poly.len()])).sum::<f64>()
    }
    fn knots(r: &mut Rng, p: usize) -> Vec<f64> {
        let mut k = vec![0.0; p + 1];
        let mut at = vec![];
        for x in [0.25, 0.5, 0.75] {
            let x = if r.next() < 0.5 { x } else { x + r.at(-0.1, 0.1) };
            match r.pick(4) {
                0 => at.push(x),
                1 => at.extend(vec![x; 1 + r.pick(p)]),
                2 => { at.push(x); at.push(x + [f64::EPSILON / 2.0, 4.0 * f64::EPSILON, 1e-13, 1e-10][r.pick(4)]); }
                _ => {}
            }
        }
        if p < 2 { at.dedup(); }
        k.extend(at);
        k.extend(vec![1.0; p + 1]);
        k
    }
    /// A chart over a plane sheet with lumps `amp` high; `amp = 0` is flat.
    fn chart(r: &mut Rng, (pu, pv): (usize, usize), amp: f64) -> reference::Chart {
        let (ku, kv) = (knots(r, pu), knots(r, pv));
        let (nu, nv) = (ku.len() - pu - 1, kv.len() - pv - 1);
        let grev = |k: &[f64], p: usize, i: usize| k[i + 1..=i + p].iter().sum::<f64>() / p as f64;
        let mut control = vec![];
        for i in 0..nu { for j in 0..nv {
            let mut l = || amp * r.at(-1.0, 1.0);
            control.push([grev(&ku, pu, i) + 0.2 * l(), grev(&kv, pv, j) + 0.2 * l(), 1.0 + l()]);
        } }
        reference::Chart { ku, kv, pu, pv, weights: vec![1.0; control.len()], control }
    }
    fn distinct(k: &[f64]) -> Vec<f64> { let mut k = k.to_vec(); k.dedup(); k }

    /// Whole faces: a side along a knot of either direction, each of its two
    /// ends off it by a few ulps or more, or known only to a bracket.
    #[test]
    fn faces() {
        let seed = std::env::var("RV_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1u64);
        let n: usize = std::env::var("RV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(400);
        let mut r = Rng(seed);
        let (mut run, mut miss, mut wide, mut refused) = (0, 0, 0, 0);
        let mut worst = 0.0f64;
        while run < n {
            let deg = [(3, 2), (3, 3), (4, 2), (2, 4)][r.pick(4)];
            let amp = [0.0, 0.0, 0.15][r.pick(3)];
            let c = chart(&mut r, deg, amp);
            let (Ok(ku), Ok(kv)) = (KnotVector::clamped(c.ku.clone(), deg.0), KnotVector::clamped(c.kv.clone(), deg.1)) else { continue };
            let along_v = r.next() < 0.3;
            let ks = distinct(if along_v { &c.ku } else { &c.kv });
            let k = ks[r.pick(ks.len())];
            let other = if k == 0.0 { r.at(0.2, 0.8) } else if k == 1.0 { r.at(0.1, 0.8) } else if r.next() < 0.5 { r.at(0.0, 0.8 * k) } else { r.at(k + 0.2 * (1.0 - k), 1.0) };
            let mut off = |r: &mut Rng| -> f64 {
                let s = [0.0, 1.0, -1.0, 3.0, -3.0][r.pick(5)] * f64::EPSILON / 2.0;
                let s = if r.next() < 0.2 { s * 1e4 } else { s };
                // An exact end stands in the chart.
                if k == 1.0 { k - s.abs() } else if k == 0.0 { k + s.abs() } else { k + s }
            };
            let (mut k1, mut k2) = (off(&mut r), off(&mut r));
            // The middle of a bracket may stand past the chart; its end does not.
            let slack = if r.next() < 0.4 { [1e-15, 1e-12, 1e-9][r.pick(3)] } else { 0.0 };
            if slack > 0.0 { k1 += r.at(-0.9, 0.9) * slack; k2 += r.at(-0.9, 0.9) * slack; }
            let at = |s: f64, t: f64| if along_v { (t, s) } else { (s, t) };
            let (s0, s1) = (r.at(0.0, 0.3), r.at(0.6, 1.0));
            let poly = [at(s0, k1), at(s1, k2), at(r.at(0.5, 1.0), other), at(r.at(0.0, 0.4), other + r.at(-0.05, 0.05) * if other > 0.1 && other < 0.9 { 1.0 } else { 0.0 })];
            let br = |x: f64| Interval::from_bounds(x - slack, x + slack);
            let raw: Vec<RPt2> = poly.iter().enumerate().map(|(i, p)| if i < 2 { if along_v { (br(p.0), pt(p.1)) } else { (pt(p.0), br(p.1)) } } else { (pt(p.0), pt(p.1)) }).collect();
            let chords: Vec<TrimChord> = (0..4).map(|i| TrimChord { a: raw[i], b: raw[(i + 1) % 4], ..iso(poly[i], poly[(i + 1) % 4]) }).collect();
            let want = truth(&c, &poly);
            let (net, w) = (c.net(), vec![1.0; c.weights.len()]);
            let round = r.pick(3);
            run += 1;
            match trimmed(&patch(&ku, &kv, &net, &w), &chords, RoundWindow::at(round)) {
                Err(_) => refused += 1,
                Ok(out) => {
                    let f = out.bounds.flux;
                    let e = f.ends().unwrap();
                    let sgn = if want.abs() > 1e-9 && (want > 0.0) != (e.lo() + e.hi() > 0.0) { -1.0 } else { 1.0 };
                    let want = want * sgn;
                    let tol = 1e-12;
                    if want < e.lo() - tol || want > e.hi() + tol { miss += 1; println!("MISS {want} not in [{}, {}] deg {deg:?} amp {amp} k {k} ends {k1:e} {k2:e} slack {slack:e} along_v {along_v} other {other} ku {:?} kv {:?}", e.lo(), e.hi(), c.ku, c.kv); }
                    if amp == 0.0 { worst = worst.max(f.width()); if f.width() > 1e-3 { wide += 1; println!("WIDE {:e} round {round} deg {deg:?} k {k} ends {:e} {:e} slack {slack:e} along_v {along_v} kv {:?}", f.width(), k1 - k, k2 - k, c.kv); } }
                }
            }
        }
        println!("faces seed {seed}: {run} run, {miss} miss, {wide} wide (flat), {refused} refused, widest flat {worst:e}");
        assert_eq!(miss, 0);
    }

    /// One piece, whose chord's slope is known only to an interval wide enough
    /// for its middle to straddle knots: the reading holds the integral for
    /// every slope in it.
    #[test]
    fn pieces() {
        let seed = std::env::var("RV_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1u64);
        let mut r = Rng(seed ^ 0xABCD);
        let (mut rule, mut column, mut miss, mut across, mut by_knot) = (0, 0, 0, 0, 0);
        for _ in 0..std::env::var("RV_P").ok().and_then(|s| s.parse().ok()).unwrap_or(400usize) {
            let deg = [(3, 2), (3, 3), (2, 4)][r.pick(3)];
            let c = chart(&mut r, deg, 0.15);
            let (Ok(ku), Ok(kv)) = (KnotVector::clamped(c.ku.clone(), deg.0), KnotVector::clamped(c.kv.clone(), deg.1)) else { continue };
            let (net, w) = (c.net(), vec![1.0; c.weights.len()]);
            let net = patch(&ku, &kv, &net, &w);
            let poly = PolyChart::of(&net);
            let integrand = poly.integrand();
            let Some(wv) = exact_inner(deg.1) else { continue };
            let inner = InnerRule { nc: &wv, pieces: 1 };
            let (us, vs) = (distinct(&c.ku), distinct(&c.kv));
            let i = r.pick(us.len() - 1);
            if us[i + 1] - us[i] < 1e-3 { continue; }
            let (p, q) = { let a = r.at(us[i], us[i + 1]); let b = r.at(us[i], us[i + 1]); (a.min(b), a.max(b)) };
            let k = vs[1 + r.pick(vs.len() - 1)];
            let half = [1e-12, 1e-6, 1e-3, 3e-2][r.pick(4)];
            // Tilted across the knot: truly past it at one end.
            let tilt = if r.next() < 0.5 { 0.0 } else { r.at(-2.0, 2.0) * half };
            let v = k + r.at(-1.0, 1.0) * half;
            let (a, b) = ((p, v - tilt), (q, v + tilt));
            let sl = 2.0 * tilt / (q - p);
            let chord = Chord { a, b, slope: Interval::from_bounds(sl - half / (q - p), sl + half / (q - p)), slack: [0.0, half, 2.0 * half][r.pick(3)] };
            // The lane cuts at a crossing, so a piece it locates in one span has
            // no end in another: no such chord is handed over here.
            let lm = chord.ell(pt(geom::mid_param(p, q))).ends().unwrap();
            let span = cell_of(&vs, 0.5 * (lm.lo() + lm.hi()));
            let located = lm.lo() >= span.0 && lm.hi() <= span.1;
            let band = Interval::hull(chord.ell(pt(p)), chord.ell(pt(q))).ends().unwrap();
            if located && (band.lo() < span.0 || band.hi() > span.1) { continue; }
            if !located { by_knot += 1; }
            let Some(piece) = composite_piece(&integrand, &inner, &vs, &chord, &[], p, q) else { continue };
            for t in [-1.0, -0.4, 0.0, 0.7, 1.0] {
                let s = sl + t * half / (q - p) * 0.999_999;
                let want = under(&c, (p, a.1), (q, a.1 + s * (q - p)));
                if !located && (a.1 - k) * (a.1 + s * (q - p) - k) < 0.0 { across += 1; }
                let ok = match &piece {
                    Piece::Rule { value, remainder } => { let e = (*value + *remainder).ends().unwrap(); want >= e.lo() - 1e-13 && want <= e.hi() + 1e-13 }
                    Piece::Column(x) => want.abs() <= x + 1e-13,
                };
                if !ok { miss += 1; if miss < 6 { println!("MISS piece deg {deg:?} k {k} half {half:e} tilt {tilt:e} v {v} slope t {t} want {want}"); } }
            }
            match piece { Piece::Rule { .. } => rule += 1, Piece::Column(_) => column += 1 }
        }
        println!("pieces seed {seed}: {rule} by rule ({by_knot} unlocated), {column} by column, {across} readings truly across the knot, {miss} miss");
        assert_eq!(miss, 0);
    }

    /// `f = 1 + 100·max(v − ½, 0)`, by its closed form.
    struct Ramp;
    fn ramp(v: Interval) -> Interval {
        let e = v.ends().unwrap();
        Interval::from_bounds(1.0 + 100.0 * (e.lo() - 0.5).max(0.0), 1.0 + 100.0 * (e.hi() - 0.5).max(0.0))
    }
    impl PieceIntegrand for Ramp {
        fn f(&self, _: Collapse<'_>, v: Collapse<'_>) -> Interval {
            match v { Collapse::AtSpan { t, .. } => ramp(*t), Collapse::Over(r) => ramp(Interval::from_bounds(r.start(), r.end())), Collapse::At(_) => unreachable!() }
        }
        fn column(&self, _: &InnerRule<'_>, _: &Column, _: Collapse<'_>, top: Interval) -> (Interval, Interval) { (top, pt(0.0)) }
        fn column_uu(&self, _: &InnerRule<'_>, _: &Column, _: Collapse<'_>, _: Interval) -> Interval { pt(0.0) }
        fn slopes(&self, _: Collapse<'_>, _: Collapse<'_>) -> (Interval, Interval) { (pt(0.0), pt(0.0)) }
    }
    fn ramped(v0: f64, v1: f64) -> Piece {
        let chord = Chord { a: (0.0, v0), b: (1.0, v1), slope: pt(v1) - pt(v0), slack: 0.2 };
        composite_piece(&Ramp, &InnerRule { nc: &[], pieces: 1 }, &[0.0, 0.5], &chord, &[], 0.0, 1.0).unwrap()
    }
    /// A chord that truly crosses the knot, its middle on it.
    #[test]
    fn strip_of_a_tilted_chord() {
        let Piece::Rule { value, .. } = ramped(0.4, 0.60000001) else { panic!("by rule") };
        encloses(value, 0.5 + 1.0 / 12.0, "a tilted chord's strip");
    }
    /// A level chord past the knot, where `f` is larger than on the knot.
    #[test]
    fn strip_of_a_growing_integrand() {
        let Piece::Rule { value, .. } = ramped(0.56, 0.56) else { panic!("by rule") };
        encloses(value, 0.74, "a growing integrand's strip");
    }
}
