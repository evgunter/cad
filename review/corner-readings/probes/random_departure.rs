// Paste into `mod presentation_rows` of crates/topo/src/injective.rs, before `mod closed_line_rows`.
// ZS seed, ZN draws, ZB=1 aims at a corner enclosed wide, ZONLY prints one case.
    // ---- review probe
    fn zz_poly(k: usize) -> (Vec<(usize, usize)>, usize) {
        match k {
            0 => (vec![(0, 0), (1, 0), (1, 1), (0, 1)], 2),
            1 => (vec![(0, 0), (2, 0), (2, 1), (1, 1), (1, 2), (0, 2)], 3),
            2 => (vec![(0, 0), (3, 0), (3, 2), (2, 2), (2, 1), (1, 1), (1, 2), (0, 2)], 4),
            // a joint on a straight side
            3 => (vec![(0, 0), (1, 0), (2, 0), (2, 1), (0, 1)], 3),
            4 => (vec![(0, 0), (1, 0), (2, 0), (2, 1), (1, 1), (1, 2), (0, 2)], 3),
            _ => unreachable!(),
        }
    }
    #[test]
    fn zz_fuzz() {
        let n: u64 = std::env::var("ZN").map_or(20000, |x| x.parse().unwrap());
        let seed: u64 = std::env::var("ZS").map_or(1, |x| x.parse().unwrap());
        let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut r = move || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s >> 11) as f64 / (1u64 << 53) as f64 };
        let only: Option<u64> = std::env::var("ZONLY").ok().map(|x| x.parse().unwrap());
        let eps = band().zero();
        let (mut cert, mut crossing, mut wrong, mut split, mut refuse, mut widecert) = (0, 0, 0, 0, 0, 0);
        let mut shown = 0;
        for case in 0..n {
            let (poly, m) = zz_poly((r() * 5.0) as usize);
            let rot = (r() * 4.0) as usize;
            let on_cyl = r() < 0.75;
            let ws = [0.0, 1e-14, eps * 0.5, eps * 1.2, 5.0 * eps, 1e-6, 1e-3, 0.05];
            let step = |a: f64| if a < 0.3 { 0.13 } else { 0.5 };
            let start = if on_cyl && r() < 0.5 { [-0.3, 5.5, 0.0, 6.0][(r() * 4.0) as usize] } else { 0.0 };
            // lines: centre, half width, realised value; per axis
            let mut lines = [Vec::new(), Vec::new()];
            for (ax, l) in lines.iter_mut().enumerate() {
                let mut c = if ax == 0 { start } else { 0.0 };
                for _ in 0..m {
                    let w = if r() < 0.6 { ws[(r() * ws.len() as f64) as usize] } else { 0.0 };
                    let at = Interval::from_bounds(c - w, c + w);
                    let t = r();
                    let real = if w == 0.0 { c } else if t < 0.35 { c - w } else if t < 0.7 { c + w } else { c - w + 2.0 * w * r() };
                    l.push((at, real, w));
                    c += step(r());
                }
            }
            // rotate the polygon's indices by quarter turns, kept counter-clockwise
            let turn = |(i, j): (usize, usize)| match rot { 0 => (i, j), 1 => (m - 1 - j, i), 2 => (m - 1 - i, m - 1 - j), _ => (j, m - 1 - i) };
            let pts: Vec<(usize, usize)> = poly.iter().map(|&p| turn(p)).collect();
            let used = |ax: usize, i: usize| pts.iter().any(|p| (if ax == 0 { p.0 } else { p.1 }) == i);
            let k = pts.len(); let kk = k;
            let surface = if on_cyl { cylinder() } else { floor() };
            let boxp = |p: (usize, usize)| (lines[0][p.0].0, lines[1][p.1].0);
            let real = |p: (usize, usize)| (lines[0][p.0].1, lines[1][p.1].1);
            let mut b = staircase(&pts.iter().map(|&p| real(p)).collect::<Vec<_>>());
            for i in 0..k {
                let (a, c) = (pts[i], pts[(i + 1) % k]);
                let (ba, bc) = (boxp(a), boxp(c));
                let e = &mut b.edges[i];
                e.uses[0].image = Some([Point2::new(ba.0, ba.1), Point2::new(bc.0, bc.1)]);
                let u_held = a.0 == c.0;
                e.uses[0].iso.as_mut().unwrap().at = if u_held { ba.0 } else { ba.1 };
                let (s0, s1) = if u_held { (ba.1, bc.1) } else { (ba.0, bc.0) };
                let x3 = Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0));
                let z3 = Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0));
                let fwd = certified_hi(s0) < certified_lo(s1);
                assert!(fwd || certified_hi(s1) < certified_lo(s0));
                let carrier = match (on_cyl, u_held) {
                    (true, true) => Curve3::line(surface.eval(ba.0, iv0(0.0)), geom_core::UnitVec3::exact_z()),
                    (true, false) => Curve3::circle(Point3::new(iv0(0.0), iv0(0.0), ba.1), z3, geom_core::Size::fixture(iv0(1.0)), x3),
                    (false, true) => Curve3::line(Point3::new(ba.0, iv0(0.0), iv0(0.0)), geom_core::UnitVec3::exact_y()),
                    (false, false) => Curve3::line(Point3::new(iv0(0.0), ba.1, iv0(0.0)), geom_core::UnitVec3::exact_x()),
                };
                let ends = e.ends;
                e.arc = Some(RunEdge::new(carrier, if fwd { (s0, s1) } else { (s1, s0) }));
                if !fwd { e.ends = [ends[1], ends[0]]; e.uses[0].plus = false; let im = e.uses[0].image.unwrap(); e.uses[0].image = Some([im[1], im[0]]); }
            }
            for i in 0..k { let p = boxp(pts[i]); b.vertices.insert(vertex(i as u64 + 1), surface.eval(p.0, p.1)); }
            let ext = |ax: usize| { let us: Vec<usize> = (0..m).filter(|&i| used(ax, i)).collect(); (certified_lo(lines[ax][us[0]].0), certified_hi(lines[ax][*us.last().unwrap()].0)) };
            b.extent = Some([ext(0), ext(1)]);
            let b = b.with_tier_3_read();
            // the partner: a plane through the realised vertex, or along a realised edge at it
            let vi = (r() * k as f64) as usize;
            let vp = real(pts[vi]);
            let von = surface.eval(iv0(vp.0), iv0(vp.1));
            let bias = std::env::var("ZB").is_ok();
            if bias && lines[0][pts[vi].0].2 < 3.0 * eps && lines[1][pts[vi].1].2 < 3.0 * eps { continue; }
            let share_edge = r() < 0.5;
            let ei = if r() < 0.5 { vi } else { (vi + k - 1) % k };
            let u_held = b.edges[ei].uses[0].iso.unwrap().held == Axis::U;
            let th = r() * core::f64::consts::TAU;
            let nrm = if share_edge {
                if on_cyl && !u_held { Vec3::new(0.0, 0.0, 1.0) }
                else if on_cyl { Vec3::new(th.cos(), th.sin(), 0.0) }
                else if u_held { Vec3::new(th.cos(), 0.0, th.sin()) } else { Vec3::new(0.0, th.cos(), th.sin()) }
            } else {
                let t = r() * 2.0 - 1.0; let q = (1.0 - t * t).sqrt();
                match (r() * 4.0) as usize { 0 => Vec3::new(0.0, 0.0, 1.0), 1 => Vec3::new(th.cos(), th.sin(), 0.0), _ => Vec3::new(q * th.cos(), q * th.sin(), t) }
            };
            if !on_cyl && nrm.z.abs() > 0.999 { continue; }
            let uref = { let a = if nrm.z.abs() < 0.9 { Vec3::new(0.0, 0.0, 1.0) } else { Vec3::new(1.0, 0.0, 0.0) }; let c = nrm.cross(a); c * (1.0 / c.norm()) };
            let l3 = |v: Vec3<f64>| Vec3::new(iv0(v.x), iv0(v.y), iv0(v.z));
            // origin well off V, exact at the realised vertex to a rounding
            let plane = Surface::Plane { frame: geom::Frame::new(von, l3(nrm), l3(uref)) };
            let big = 3.0;
            let mut q = staircase(&[(-big, -big), (big, -big), (big, big), (-big, big)]);
            for (i, e) in q.edges.iter_mut().enumerate() {
                e.key = edge(40 + i as u64);
                e.ends = [vertex(40 + i as u64), vertex(40 + (i as u64 + 1) % 4)];
                for u in &mut e.uses { u.image = None; }
            }
            if share_edge { q.edges[0].key = b.edges[ei].key; q.edges[0].arc = b.edges[ei].arc.clone(); q.edges[0].ends = b.edges[ei].ends;
                for (v, p) in &b.vertices { if b.edges[ei].ends.contains(v) { q.vertices.insert(*v, *p); } } }
            let v = vertex(vi as u64 + 1);
            let phi = r() * core::f64::consts::TAU;
            let vref0 = nrm.cross(uref);
            let (du, dv) = (uref * phi.cos() + vref0 * phi.sin(), vref0 * phi.cos() - uref * phi.sin());
            if !share_edge {
                // the partner's corner at V: the quadrant (du, dv)
                let line = |o: Point3<Interval>, d: Vec3<f64>| Curve3::line(o, geom_core::UnitVec3::checked(l3(d)));
                let off = |a: f64, c: f64| Point3::new(von.x + iv0(du.x * a + dv.x * c), von.y + iv0(du.y * a + dv.y * c), von.z + iv0(du.z * a + dv.z * c));
                let mv = |d: Vec3<f64>, s: f64| Vec3::new(d.x * s, d.y * s, d.z * s);
                let arcs = [line(von, du), line(off(big, 0.0), dv), line(off(big, big), mv(du, -1.0)), line(off(0.0, big), mv(dv, -1.0))];
                for (e, c) in q.edges.iter_mut().zip(arcs) { e.arc = Some(RunEdge::new(c, (iv0(0.0), iv0(big)))); }
                q.edges[0].ends[0] = v; q.edges[3].ends[1] = v;
                for i in 1..4u64 { q.vertices.insert(vertex(40 + i), match i { 1 => off(big, 0.0), 2 => off(big, big), _ => off(0.0, big) }); }
            }
            // a shared edge's partner: the edge and three lines, a corner of any angle at each of its ends
            let mut ring: Vec<(f64, f64)> = Vec::new();
            if share_edge {
                let e = &b.edges[ei];
                let real_of = |k: VertexKey| { let i = (0..kk).find(|&i| vertex(i as u64 + 1) == k).unwrap(); real(pts[i]) };
                let (ca, cb) = (real_of(e.ends[0]), real_of(e.ends[1]));
                let ev3 = |c: (f64, f64)| if on_cyl { Point3::new(c.0.cos(), c.0.sin(), c.1) } else { Point3::new(c.0, c.1, 0.0) };
                let o3 = ev3(vp);
                let to2 = |p3: Point3<f64>| ((p3 - o3).dot(uref), (p3 - o3).dot(vref0));
                let arc: Vec<(f64, f64)> = (0..=400).map(|i| { let t = i as f64 / 400.0; to2(ev3((ca.0 + (cb.0 - ca.0) * t, ca.1 + (cb.1 - ca.1) * t))) }).collect();
                let tan = |a: (f64, f64), c: (f64, f64)| { let d = (c.0 - a.0, c.1 - a.1); let l = d.0.hypot(d.1); (d.0 / l, d.1 / l) };
                let (ta, tb) = (tan(arc[0], arc[1]), tan(arc[399], arc[400]));
                let sd = if r() < 0.5 { 1.0 } else { -1.0 };
                let mut lean = |t: (f64, f64)| { let d = if r() < 0.4 { 0.0 } else { (r() - 0.5) * 5.0 }; let n = (-t.1 * sd, t.0 * sd); (n.0 * d.cos() - n.1 * d.sin(), n.0 * d.sin() + n.1 * d.cos()) };
                let (da, db) = (lean(ta), lean(tb));
                let l = 0.3;
                let (a2, b2) = ((arc[0].0 + l * da.0, arc[0].1 + l * da.1), (arc[400].0 + l * db.0, arc[400].1 + l * db.1));
                ring = arc.clone(); ring.push(b2); ring.push(a2);
                let nn = ring.len();
                let cr = |o: (f64, f64), a: (f64, f64), c: (f64, f64)| (a.0 - o.0) * (c.1 - o.1) - (a.1 - o.1) * (c.0 - o.0);
                let hit = |a: (f64, f64), c: (f64, f64), d: (f64, f64), e: (f64, f64)| cr(a, c, d) * cr(a, c, e) <= 0.0 && cr(d, e, a) * cr(d, e, c) <= 0.0;
                let tail = nn - 3;
                if (tail..nn).any(|i| (0..nn).any(|j| { let (ni, nj) = ((i + 1) % nn, (j + 1) % nn); i != j && ni != j && nj != i && hit(ring[i], ring[ni], ring[j], ring[nj]) })) { continue; }
                let area: f64 = (0..nn).map(|i| { let (a, c) = (ring[i], ring[(i + 1) % nn]); a.0 * c.1 - a.1 * c.0 }).sum();
                let ccw = area > 0.0;
                let p3 = |p: (f64, f64)| Point3::new(von.x + iv0(uref.x * p.0 + vref0.x * p.1), von.y + iv0(uref.y * p.0 + vref0.y * p.1), von.z + iv0(uref.z * p.0 + vref0.z * p.1));
                let seg = |a: (f64, f64), c: (f64, f64)| { let t = tan(a, c); let len = (c.0 - a.0).hypot(c.1 - a.1);
                    let d = Vec3::new(uref.x * t.0 + vref0.x * t.1, uref.y * t.0 + vref0.y * t.1, uref.z * t.0 + vref0.z * t.1);
                    Some(RunEdge::new(Curve3::line(p3(a), geom_core::UnitVec3::checked(l3(d))), (iv0(0.0), iv0(len)))) };
                let (va, vb2) = (e.ends[0], e.ends[1]);
                let (ka, kb) = (vertex(51), vertex(52));
                let set = |i: usize, q: &mut Boundary, key: EdgeKey, arc, ends, plus| { let t = &mut q.edges[i]; t.key = key; t.arc = arc; t.ends = ends; t.uses[0].plus = plus; };
                let ek = |i| edge(i);
                set(0, &mut q, e.key, e.arc.clone(), [va, vb2], ccw);
                set(1, &mut q, ek(41), seg(arc[400], b2), [vb2, kb], ccw);
                set(2, &mut q, ek(42), seg(b2, a2), [kb, ka], ccw);
                set(3, &mut q, ek(43), seg(a2, arc[0]), [ka, va], ccw);
                if !ccw { q.edges.reverse(); }
                q.vertices.insert(ka, p3(a2)); q.vertices.insert(kb, p3(b2));
            }
            let qe = q.edges.iter().position(|e| share_edge && e.key == b.edges[ei].key).unwrap_or(0);
            q.vertices.insert(v, b.vertices[&v]);
            let q = q.with_tier_3_read();
            // the cell: about V, on bounds often
            let vb = boxp(pts[vi]);
            let mut side = |at: Interval, x: f64| {
                let w = certified_hi(at) - certified_lo(at);
                let scale = [w.max(1e-13), 3.0 * w.max(1e-13), 1e-2, 0.2, 0.02 * eps.max(1e-13)][(r() * 5.0) as usize];
                let c = x + (r() - 0.5) * 2.0 * scale;
                let (mut lo, mut hi) = (c - r() * scale, c + r() * scale);
                let t = r();
                if t < 0.2 { lo = certified_lo(at); } else if t < 0.4 { hi = certified_hi(at); } else if t < 0.55 { lo = certified_hi(at); } else if t < 0.7 { hi = certified_lo(at); }
                if lo >= hi { hi = lo + scale; }
                (lo, hi)
            };
            let mut cell = (side(vb.0, vp.0), side(vb.1, vp.1));
            // a cell whole inside V's enclosures, often
            let (b0, b1) = if bias { (r() < 0.75, r() < 0.75) } else { (true, true) };
            if r() < if bias { 0.85 } else { 0.4 } { let mut within = |at: Interval| { let (a, c) = (certified_lo(at), certified_hi(at)); let (p, q) = (a + (c - a) * r(), a + (c - a) * r()); (p.min(q), p.max(q)) };
                if certified_lo(vb.0) < certified_hi(vb.0) { if b0 { cell.0 = within(vb.0); } }
                if certified_lo(vb.1) < certified_hi(vb.1) { if b1 { cell.1 = within(vb.1); } } }
            if !(cell.0.0 < cell.0.1 && cell.1.0 < cell.1.1) { continue; }
            let all = |b: &Boundary| Local { edges: (0..b.edges.len()).collect(), vertices: vec![] };
            let mut la = all(&b); la.vertices = b.vertices.keys().copied().collect();
            let lb = Local { edges: if share_edge { vec![0, 1, 2, 3] } else { vec![0, 3] }, vertices: vec![v] };
            let held = surface.eval(Interval::from_bounds(cell.0.0, cell.0.1), Interval::from_bounds(cell.1.0, cell.1.1));
            let piece = |n, surface, boundary, (u, v): ChartRect, local, held, at| Piece { face: face(n), surface, whole: false, boundary, u, v, local, toward: None, ball: Ball::holding(at, held) };
            let ys = [2.5, 2.5, 0.1, 1e-3, 4.0 * (cell.0.1 - cell.0.0).max(cell.1.1 - cell.1.0).max(eps)][(r() * 5.0) as usize]; let ybig = (-ys, ys);
            let x = piece(1, &surface, &b, cell, &la, held, von);
            let y = piece(2, &plane, &q, (ybig, ybig), &lb, plane.rect_enclosure(ybig, ybig), von);
            let near = Near { edges: if share_edge { vec![(ei, qe)] } else { vec![] }, vertices: vec![v] };
            let none = FacePoses::default();
            let got = departure(&x, &y, &near, band(), true, (&none, &none));
            if only == Some(case) { println!("ZZP case {case} got {got:?}"); }
            // truth on the realised body
            let edges: Vec<((f64, f64), (f64, f64))> = (0..k).map(|i| (real(pts[i]), real(pts[(i + 1) % k]))).collect();
            let turns: Vec<f64> = if on_cyl { vec![-TURN, 0.0, TURN] } else { vec![0.0] };
            let inface = |u: f64, v: f64| turns.iter().any(|t| { let u = u + t; edges.iter().filter(|(a, c)| a.0 == c.0 && a.0 > u && (a.1.min(c.1) < v) && v < a.1.max(c.1)).count() % 2 == 1 });
            let ev = |u: f64, v: f64| if on_cyl { Point3::new(u.cos(), u.sin(), v) } else { Point3::new(u, v, 0.0) };
            let v0 = ev(vp.0, vp.1);
            let psi = |u: f64, v: f64| (ev(u, v) - v0).dot(nrm);
            const G: usize = 13;
            let gp = |(a, c): (f64, f64), i: usize| a + (c - a) * (i as f64 + 0.503) / G as f64;
            let mut meets: Option<(f64, f64, f64)> = None;
            for i in 0..G { for j in 0..G { for (di, dj) in [(1, 0), (0, 1)] {
                if i + di >= G || j + dj >= G { continue; }
                let (p, p2) = ((gp(cell.0, i), gp(cell.1, j)), (gp(cell.0, i + di), gp(cell.1, j + dj)));
                let along = |t: f64| (p.0 + (p2.0 - p.0) * t, p.1 + (p2.1 - p.1) * t);
                if !(0..=8).all(|t| { let (u, v) = along(t as f64 / 8.0); inface(u, v) }) { continue; }
                let (f0, f1) = (psi(p.0, p.1), psi(p2.0, p2.1));
                if !(f0 * f1 < 0.0 && f0.abs() > 1e-15 && f1.abs() > 1e-15) { continue; }
                let (mut a, mut c) = (0.0, 1.0);
                for _ in 0..60 { let m = 0.5 * (a + c); let z = along(m); if psi(z.0, z.1) * f0 > 0.0 { a = m } else { c = m } }
                let z = along(a); let pt = ev(z.0, z.1);
                let mut far = (pt - v0).norm();
                let (pu, pv) = ((pt - v0).dot(uref), (pt - v0).dot(vref0)); if pu.abs() > ys || pv.abs() > ys { continue; }
                if share_edge { let nn = ring.len(); let inq = |x: f64, y: f64| (0..nn).filter(|&i| { let (a, c) = (ring[i], ring[(i + 1) % nn]); (a.1 > y) != (c.1 > y) && x < a.0 + (y - a.1) * (c.0 - a.0) / (c.1 - a.1) }).count() % 2 == 1;
                    let d = 0.05 * far; if !(inq(pu, pv) && inq(pu + d, pv) && inq(pu - d, pv) && inq(pu, pv + d) && inq(pu, pv - d)) { continue; } }
                if !share_edge && ((pt - v0).dot(du) < 0.0 || (pt - v0).dot(dv) < 0.0) { continue; }
                if share_edge { let (a, c) = edges[ei]; let cl = |x: f64, p: f64, q: f64| x.clamp(p.min(q), p.max(q));
                    for t in &turns { let near = ev(cl(z.0 + t, a.0, c.0), cl(z.1, a.1, c.1)); far = far.min((pt - near).norm()); } }
                if far > meets.map_or(0.0, |m| m.2) { meets = Some((z.0, z.1, far)); }
            } } }
            let far = meets.is_some_and(|m| m.2 > 5.0 * eps);
            crossing += i32::from(far);
            match &got {
                Outcome::Certified { .. } => { cert += 1; if lines.iter().flatten().any(|l| l.2 > 0.0) { widecert += 1; } if far { wrong += 1; if shown < 400 { shown += 1;
                    println!("ZF WRONG {:.1} eps off, V box half {:.1} x {:.1} eps, case {case} cyl {on_cyl} rot {rot} poly {k} share {share_edge} e{ei} v{vi} cell {cell:?} meet {meets:?} nrm {nrm:?}\n   lines u {:?}\n   lines v {:?}", meets.unwrap().2 / eps, lines[0][pts[vi].0].2 / eps, lines[1][pts[vi].1].2 / eps, lines[0].iter().map(|l| (l.0, l.1)).collect::<Vec<_>>(), lines[1].iter().map(|l| (l.0, l.1)).collect::<Vec<_>>()); } } }
                Outcome::Split { .. } => split += 1,
                _ => refuse += 1,
            }
        }
        println!("ZF n {n} seed {seed} certified {cert} (with a wide line {widecert}) split {split} refuse {refuse}; crossing far from what is shared {crossing}; WRONG {wrong}");
    }
