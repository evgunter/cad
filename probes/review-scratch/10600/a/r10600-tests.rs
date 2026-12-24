    struct R(u64);
    impl R {
        fn n(&mut self) -> f64 {
            self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
            ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
        }
        fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.n() }
        fn l(&mut self, a: f64, b: f64) -> f64 { 10f64.powf(self.r(a, b)) }
        fn s(&mut self) -> f64 { if self.n() < 0.5 { -1.0 } else { 1.0 } }
        fn k(&mut self, n: usize) -> usize { ((self.n() * n as f64) as usize).min(n - 1) }
        fn unit(&mut self) -> Vec3<f64> {
            loop {
                let v = Vec3::new(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0));
                let l = v.norm();
                if l > 0.2 && l < 1.0 { return v * (1.0 / l); }
            }
        }
    }
    fn r_perp(n: Vec3<f64>, t: Vec3<f64>) -> Vec3<f64> {
        let p = t - n * n.dot(t);
        p * (1.0 / p.norm())
    }
    fn r_i(v: Vec3<f64>) -> Vec3<Interval> { v.map(iv0) }
    fn r_p(v: Point3<f64>) -> Point3<Interval> { v.map(iv0) }

    /// Oracle: no Off with the face through the carrier by more than eps.
    #[test]
    fn r10600_oracle() {
        let eps = band().zero();
        let seeds: u64 = std::env::var("R10600_N").ok().and_then(|x| x.parse().ok()).unwrap_or(40000);
        let s0: u64 = std::env::var("R10600_SEED").ok().and_then(|x| x.parse().ok()).unwrap_or(1);
        let kinds = ["cyl", "cone", "sphere", "torus"];
        let modes = ["between", "past", "past+iso-low", "chord", "edge-err"];
        let mut tally: BTreeMap<String, [usize; 4]> = BTreeMap::new();
        let mut bad = Vec::new();
        let mut worst = [0.0f64; 5];
        for i in 0..seeds {
            let mut g = R(s0.wrapping_mul(1_000_003).wrapping_add(i * 7919));
            let size = g.l(-3.0, 3.0).min(eps * 1e14);
            let posed = g.n() < 0.5;
            let (o, ax, ur) = if posed {
                let a = g.unit();
                let t = g.unit();
                let u = r_perp(a, t);
                let q = g.unit() * (size * g.n());
                (Point3::origin() + q, a, u)
            } else {
                (Point3::origin(), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0))
            };
            let frame = geom::Frame::new(r_p(o), r_i(ax), r_i(ur));
            let kind = g.k(4);
            let tol = geom_core::Tol::witness();
            let surface = match kind {
                0 => Surface::Cylinder { frame, radius: geom::Radius::fixture(iv0(size), tol) },
                1 => Surface::Cone { frame, half_angle: geom::HalfAngle::fixture(iv0(g.r(0.1, 1.4))) },
                2 => Surface::Sphere { frame, radius: geom::Radius::fixture(iv0(size), tol) },
                _ => Surface::Torus { frame, ring: geom::RingTorus::fixture(iv0(size * g.r(1.2, 3.0)), iv0(size), tol) },
            };
            let pt = |u: f64, v: f64| { let p = surface.point_eval(u, v); Point3::new(mid(p.x), mid(p.y), mid(p.z)) };
            let nap = if kind == 1 { g.s() } else { 1.0 };
            let u0 = g.r(-3.0, 3.0);
            let v0 = match kind { 0 => g.r(-1.0, 1.0) * size, 1 => nap * g.l(-2.0, 0.0) * size, 2 => g.r(-1.3, 1.3), _ => g.r(-3.0, 3.0) };
            let j = surface.jet(iv0(u0), iv0(v0));
            let nn = vmid(j.du.cross(j.dv));
            if !(nn.norm() > 0.0) { continue; }
            let nn = nn * (g.s() / nn.norm());
            let d = match g.k(4) { 0 => 0.0, 1 => g.r(0.1, 40.0) * eps, _ => g.l(-9.0, -1.0) * size };
            let tilt = if g.n() < 0.2 { 0.0 } else { g.l(-7.0, -0.1) };
            let apexed = kind == 1 && g.n() < 0.4;
            let td = r_perp(nn, if apexed { vmid(j.du) } else { g.unit() });
            let n = nn + td * tilt;
            let n = n * (1.0 / n.norm());
            let p0 = if apexed { o + n * (if g.n() < 0.5 { 0.0 } else { g.r(-1.0, 1.0) * eps }) } else { pt(u0, v0) - n * d };
            // The other carrier: a plane, or a big sphere.
            let round = g.n() < 0.2;
            let rho = g.l(0.0, 2.0) * size;
            let sg = g.s();
            let c = p0 - n * (rho * sg);
            let psi_at = |q: Point3<f64>| if round { (q - c).norm() - rho } else { (q - p0).dot(n) };
            let t1 = r_perp(n, g.unit());
            let cut = if round {
                Surface::Sphere { frame: geom::Frame::new(r_p(c), r_i(t1), r_i(n)), radius: geom::Radius::fixture(iv0(rho), tol) }
            } else {
                Surface::Plane { frame: geom::Frame::new(r_p(p0), r_i(n), r_i(t1)) }
            };
            let across = if (kind == 2 || kind == 3) && g.n() < 0.4 { Axis::V } else { Axis::U };
            let (w0, r0) = match across { Axis::U => (u0, v0), Axis::V => (v0, u0) };
            let lin_along = across == Axis::U && kind < 2;
            let alen = if lin_along { size } else { 1.0 };
            let half = g.l(-5.0, -0.3) * alen;
            let (mut ra, mut rb) = (r0 - half * g.n(), r0 + half * g.n());
            if kind == 1 {
                if nap > 0.0 { ra = ra.max(0.0); if apexed && g.n() < 0.7 { ra = 0.0; } } else { rb = rb.min(0.0); if apexed && g.n() < 0.7 { rb = 0.0; } }
            }
            if kind == 2 && across == Axis::U { ra = ra.max(-1.5); rb = rb.min(1.5); }
            if !(ra < rb) { continue; }
            let at_w = |w: f64, r: f64| match across { Axis::U => pt(w, r), Axis::V => pt(r, w) };
            let f = |w: f64, r: f64| psi_at(at_w(w, r));
            let reach = if across == Axis::V && kind == 2 { 0.25 } else { 2.9 };
            let level = if g.n() < 0.3 { g.r(-1.0, 1.0) * eps } else { 0.0 };
            // The zeros either side of w0 of psi = level.
            let side_zero = |r: f64, dir: f64| -> Option<f64> {
                let h = |x: f64| f(w0 + dir * x, r) - level;
                let mut a = 0.0;
                let fa = h(0.0);
                let mut x = 1e-7;
                while x < reach {
                    if h(x) * fa < 0.0 || h(x) == 0.0 {
                        let (mut l, mut u) = (a, x);
                        for _ in 0..70 { let m = 0.5 * (l + u); if h(m) * fa > 0.0 { l = m } else { u = m } }
                        return Some(w0 + dir * u);
                    }
                    a = x;
                    x *= 1.15;
                }
                None
            };
            let mode = g.k(5);
            let grid: Vec<f64> = (0..=16).map(|k| ra + (rb - ra) * k as f64 / 16.0).collect();
            let hi_at = |r: f64| side_zero(r, 1.0);
            let lo_at = |r: f64| side_zero(r, -1.0);
            let far = w0 + match g.k(3) { 0 => g.r(0.0, 2.8), 1 => g.l(-4.0, 0.4), _ => g.l(-2.0, 0.0) };
            let far = if kind == 2 && across == Axis::V { (w0 + g.l(-3.0, -0.7)).min(1.5) } else { far };
            let low = w0 + g.l(-6.0, 0.0) * g.s();
            // the region at r, as a function
            let region = |r: f64| -> Option<(f64, f64)> {
                let (a, b) = match mode {
                    0 | 4 => (lo_at(r)?, hi_at(r)?),
                    1 => (hi_at(r)?, far),
                    2 => (hi_at(r).unwrap_or(low).max(low), far),
                    _ => (hi_at(r)?, far + 0.0 * r),
                };
                (a <= b).then_some((a, b))
            };
            let regs: Vec<_> = grid.iter().map(|&r| region(r)).collect();
            if regs.iter().flatten().count() < 3 || regs.iter().any(|x| x.is_none()) { continue; }
            let lo = regs.iter().flatten().fold(f64::INFINITY, |m, x| m.min(x.0));
            let hi = regs.iter().flatten().fold(f64::NEG_INFINITY, |m, x| m.max(x.1));
            let pad = 1e-3 * (hi - lo) + 1e-15;
            let (lo, hi) = (if mode == 2 { low } else { lo - pad }, if matches!(mode, 0 | 4) { hi + pad } else { far });
            if !(hi - lo < TURN) { continue; }
            let whole = |w: (f64, f64), r: (f64, f64)| match across { Axis::U => (w, r), Axis::V => (r, w) };
            let line = |off: f64| Some(RunEdge::new(
                Curve3::line(r_p(p0 + n * off), geom_core::UnitVec3::checked(r_i(t1))), (iv0(-size), iv0(size))));
            let arc = |k: u64, ends: [u64; 2]| {
                let mut e = ruling_at(k, ends, 0.0, (0.0, 1.0));
                e.arc = line(level);
                e.uses[0].iso = None;
                e.uses[0].image = None;
                e
            };
            let iso = |k: u64, held: Axis, x: f64, plus: bool| {
                let mut e = ruling_at(k, [3, 4], 0.0, (0.0, 1.0));
                e.uses[0].plus = plus;
                let r = if held == across { (ra, rb) } else { (lo, hi) };
                let q = |t: f64| if held == Axis::U { p2((x, t)) } else { p2((t, x)) };
                e.uses[0].image = Some([q(r.0), q(r.1)]);
                e.uses[0].iso = Some(Iso { held, at: iv0(x), full: false });
                e
            };
            let along = across.other();
            // inside stands left of each line
            let up = |held: Axis, low: bool| (held == Axis::U) != low;
            let mut edges = vec![iso(5, along, ra, up(along, true)), iso(6, along, rb, up(along, false)), arc(1, [1, 4])];
            match mode {
                0 | 4 => edges.push(arc(2, [2, 3])),
                1 => edges.push(iso(3, across, far, up(across, false))),
                2 => { edges.push(iso(3, across, far, up(across, false))); edges.push(iso(4, across, low, up(across, true))); }
                _ => {
                    // a chord across the region, a real unshared edge
                    edges.push(iso(3, across, far, up(across, false)));
                    let mut e = ruling_at(7, [5, 6], 0.0, (0.0, 1.0));
                    let q = |w: f64, r: f64| if across == Axis::U { p2((w, r)) } else { p2((r, w)) };
                    let ends = [q(g.r(lo, hi), g.r(ra, rb)), q(g.r(lo, hi), g.r(ra, rb))];
                    e.uses[0] = Use { plus: true, image: Some(ends), iso: None, curve: Some(ChartCurve::segment([ends[0].x, ends[0].y], [ends[1].x, ends[1].y])) };
                    edges.push(e);
                }
            }
            let mut vertices = BTreeMap::new();
            for (k, &r) in [ra, 0.5 * (ra + rb), rb].iter().enumerate() {
                if kind == 1 && r == 0.0 { continue; }
                vertices.insert(vertex(20 + k as u64), r_p(at_w(regs[8].unwrap().0, r)));
            }
            let at_apex = kind == 1 && ra * rb == 0.0;
            let mut facts = Facts::default();
            if at_apex { vertices.insert(vertex(1), r_p(o)); facts.singular.insert(vertex(1)); }
            let ext = whole((lo, hi), (ra, rb));
            let ext = [ext.0, ext.1];
            let rr = { let a = g.r(ra, rb); let w = g.l(-4.0, 0.0) * (rb - ra); ((a - w).max(ra), (a + w).min(rb)) };
            let rr = if g.n() < 0.3 { (ra, (ra + g.l(-3.0, 0.0) * (rb - ra)).min(rb)) } else { rr };
            let Some(reg) = region(0.5 * (rr.0 + rr.1)) else { continue };
            let k = if periodic(&surface, across) { (g.k(3) as f64 - 1.0) * TURN } else { 0.0 };
            let ww = { let a = if g.n() < 0.4 { reg.0 } else { g.r(reg.0, reg.1) }; let w = g.l(-4.0, 0.0) * (reg.1 - reg.0) + 1e-14; (a - w + k, a + w + k) };
            let cell = whole(ww, rr);
            let held = |facts: &Facts| Boundary {
                sense: geom_brep::FaceSense::ALONG,
                edges: vec![arc(1, [1, 4]), arc(2, [2, 3])],
                vertices: if at_apex { [(vertex(1), r_p(o))].into() } else { BTreeMap::new() },
                facts: Some(facts.clone()),
                ..Boundary::default()
            };
            let mut got = Bowed::Unread;
            let local = Local::default();
            for turn in [geom_brep::Convexity::Convex, geom_brep::Convexity::Concave] {
                facts.classes = [1, 2].map(|k| (edge(k), crate::EdgeClass::Crease(turn))).into();
                let b = Boundary { sense: geom_brep::FaceSense::ALONG, edges: edges.clone(), extent: Some(ext), unmet: Some(ext),
                    loops: [0, 1].map(|k| (!periodic(&surface, [Axis::U, Axis::V][k])).then_some(ext[k])),
                    vertices: vertices.clone(), closes: true, facts: Some(facts.clone()), ..Boundary::default() };
                let h = held(&facts);
                let face = quadrant_piece(&surface, &b, &local, 1, cell);
                let sep = quadrant_piece(&cut, &h, &local, 2, ((-0.1, 0.1), (-0.1, 0.1)));
                let psi = Psi::Carrier(implicit_of(&sep, band()).expect("carrier"));
                let one = bowed_across(&psi, &sep, &face, across, band());
                if one == Bowed::Off { got = one; break; }
                if one != Bowed::Unread { got = one; }
            }
            // truth
            let (mut pos, mut neg, mut cnt) = (0.0f64, 0.0f64, 0);
            for a in 0..=16 {
                let r = rr.0 + (rr.1 - rr.0) * a as f64 / 16.0;
                let Some((l, h)) = region(r) else { continue };
                let (l, h) = (l.max(ww.0 - k), h.min(ww.1 - k));
                if l > h { continue; }
                for b in 0..=24 {
                    let x = f(l + (h - l) * b as f64 / 24.0, r);
                    pos = pos.max(x); neg = neg.max(-x); cnt += 1;
                }
            }
            if cnt == 0 { continue; }
            let deep = pos.min(neg);
            let slack = 4e-15 * (size + if round { rho } else { 0.0 }) + 1e-3 * eps;
            let key = format!("{} {:?} {} {}", kinds[kind], across, modes[mode], if round { "sphere-sep" } else { "plane-sep" });
            let t = tally.entry(key.clone()).or_default();
            t[0] += 1;
            if got == Bowed::Off { t[1] += 1; worst[mode] = worst[mode].max(deep / eps); }
            if matches!(got, Bowed::InSmaller(_)) { t[2] += 1; }
            if deep > eps + slack { t[3] += 1; }
            if got == Bowed::Off && deep > eps + slack {
                bad.push(format!("#{i} {key} size {size:e} d {d:e} tilt {tilt:e} lvl {:e} cell {cell:?} ext {ext:?} deep {:e} eps", level / eps, deep / eps));
            }
        }
        for (k, v) in &tally { eprintln!("{k:40} asked {:6} off {:6} smaller {:5} crossing {:6}", v[0], v[1], v[2], v[3]); }
        eprintln!("worst conceded depth/eps by mode {worst:?}; bad {}", bad.len());
        for b in bad.iter().take(12) { eprintln!("{b}"); }
        assert!(bad.is_empty());
    }

    #[test]
    fn r10600_stated() {
        let eps = band().zero();
        // two shared rulings whose image is k eps through the cut
        let a = 1e-2f64;
        for k in [0.9, 1.8, 30.0, 1e4] {
            let at_u = (a.cos() + k * eps).acos();
            eprintln!("between, both images {k} eps past the cut: {}", slice_read(&wall_slice((-a, a), vec![]), (-a, a), (0.2, 0.3), at_u, &[1, 2]));
        }
        // past one end: slope clean (cell and extent away from the tip), arc stated off by k eps
        for k in [0.0, 0.9, 1.8, 30.0, 1e4] {
            let mut w = horned_wall((0.0, 1.0), k * eps, vec![]);
            w.extent = Some([(0.1, 1.0), (0.0, 1.0)]);
            w.unmet = w.extent;
            w.edges[0].uses[0].iso = Some(Iso { held: Axis::U, at: iv0(0.1), full: false });
            eprintln!("past one, slope clean, arc stated {k} eps off: {:?}", horn_read(&w, ((0.2, 0.3), (0.2, 0.3))));
        }
        // a name standing for two edges of the wall, one of them the cut's
        for (wo, co) in [(vec![1], vec![1]), (vec![1, 11], vec![1]), (vec![1, 11], vec![1, 12]), (vec![11], vec![12])] {
            let own = |mut b: Boundary, e: &[u64]| {
                let mut f = b.facts.take().unwrap_or_default();
                f.owns = BTreeMap::from([(edge(1), e.iter().map(|&x| edge(x)).collect())]);
                b.facts = Some(f);
                b
            };
            let wall = own(horned_wall((0.0, 1.0), 0.0, vec![]), &wo);
            eprintln!("wall owns {wo:?}, cut owns {co:?}: {:?}", horn_read_under(&wall, ((0.0, 0.3), (0.0, 0.3)), |c| own(c, &co)));
        }
        // sphere: an unshared edge across the lines, stored canonical or on the twin sheet
        let s = unit_sphere();
        let (sn, c) = LEAN.sin_cos();
        let cut = Surface::Plane { frame: geom::Frame::new(Point3::new(iv0(1.0), iv0(0.0), iv0(0.0)), Vec3::new(iv0(c), iv0(0.0), iv0(sn)), Vec3::new(iv0(0.0), iv0(1.0), iv0(0.0))) };
        let pi = core::f64::consts::PI;
        for twin in [false, true] {
            for present in [false, true] {
                let mut w = horned_wall((0.0, TURN), 0.0, vec![]);
                let arc = w.edges[0].arc.clone();
                w.edges[1].arc = arc;
                w.edges[1].key = edge(1);
                let e = |q: (f64, f64)| if twin { p2((q.0 + pi, pi - q.1)) } else { p2(q) };
                let ends = [e((0.32, 0.4)), e((0.38, 0.5))];
                let mut r = ruling_at(5, [5, 6], 0.0, (0.0, 1.0));
                r.uses[0] = Use { plus: true, image: Some(ends), iso: None, curve: Some(ChartCurve::segment([ends[0].x, ends[0].y], [ends[1].x, ends[1].y])) };
                if present { w.edges.push(r); }
                let top = if twin { 2.8 } else { 1.0 };
                w.extent = Some([(0.0, TURN), (0.0, top)]);
                w.unmet = w.extent;
                let held = Boundary { sense: geom_brep::FaceSense::ALONG, edges: vec![ruling_at(1, [1, 4], 0.0, (0.0, 1.0))], ..Boundary::default() };
                let local = Local::default();
                let face = quadrant_piece(&s, &w, &local, 1, ((0.4, 0.5), (0.3, 0.6)));
                let sep = quadrant_piece(&cut, &held, &local, 2, ((-0.5, 0.5), (0.0, 1.0)));
                let psi = Psi::Carrier(implicit_of(&sep, band()).expect("a plane"));
                eprintln!("sphere, lift through the pole {twin}, edge across {present}: {:?}", bowed_across(&psi, &sep, &face, Axis::U, band()));
            }
        }
    }
