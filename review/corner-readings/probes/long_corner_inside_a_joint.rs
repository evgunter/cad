// Paste into `mod presentation_rows` of crates/topo/src/injective.rs, before `mod closed_line_rows`.
    /// **What a corner named inside a joint's enclosure concedes.** `notched`'s
    /// reflex corner, its ruling and its parallel each enclosed no wider than a
    /// joint, the vertex anywhere in the box, and a cell inside the enclosure on
    /// one axis or both and long on the other. The other face is a plane with its
    /// corner at the vertex, shared alone, near to the ruling's own plane, the
    /// parallel's, or leaning at random. How far from the vertex, and how deep,
    /// do faces cross that are certified? Beside it the same cell with the two
    /// lines exact at the rectangle's corner, and the same stored vertex and plane.
    /// `ZS`, `ZN`.
    #[test]
    fn zz_long_corner() {
        let var = |k: &str, d: u64| std::env::var(k).map_or(d, |x| x.parse().unwrap());
        let mut s = var("ZS", 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut r = move || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s >> 11) as f64 / (1u64 << 53) as f64 };
        let eps = band().zero();
        let surface = cylinder();
        let l3 = |v: Vec3<f64>| Vec3::new(iv0(v.x), iv0(v.y), iv0(v.z));
        let z3 = l3(Vec3::new(0.0, 0.0, 1.0));
        let x3 = l3(Vec3::new(1.0, 0.0, 0.0));
        // [enclosed, exact]: crossing, certified, certified past 10 eps, farthest, deepest
        let mut n = [[0u32; 3]; 2];
        let mut far_of = [(0.0_f64, 0.0_f64, String::new()), (0.0, 0.0, String::new())];
        let (mut only_enclosed, mut deeper) = (0, [0.0_f64; 2]);
        for _ in 0..var("ZN", 20000) {
            let mut w = |r: &mut dyn FnMut() -> f64| [0.0, 0.1, 0.5, 0.9, 1.3, 1.9][(r() * 6.0) as usize] * eps;
            let (du, dv) = (w(&mut r), w(&mut r));
            if du == 0.0 && dv == 0.0 { continue; }
            let (lu, lv) = (Interval::from_bounds(0.5 - du, 0.5 + du), Interval::from_bounds(0.5 - dv, 0.5 + dv));
            let (uv, vv) = (0.5 - du + 2.0 * du * r(), 0.5 - dv + 2.0 * dv * r());
            let v0 = Point3::new(uv.cos(), uv.sin(), vv);
            let von = surface.eval(iv0(uv), iv0(vv));
            let h = [1e-3, 0.02, 0.2][(r() * 3.0) as usize];
            let frac = |r: &mut dyn FnMut() -> f64| if r() < 0.5 { 0.0 } else { r() };
            // inside the enclosure on `u`, on `v`, or on both
            let (inu, inv) = [(true, false), (false, true), (true, true)][(r() * 3.0) as usize];
            let along = |inside: bool, d: f64, r: &mut dyn FnMut() -> f64| if inside && d > 0.0 { (0.5 - d + d * frac(r), 0.5 + d - 0.9 * d * frac(r)) } else { (0.5 - d - h, 0.5 - d) };
            let cell = (along(inu, du, &mut r), along(inv, dv, &mut r));
            let t = Vec3::new(-uv.sin(), uv.cos(), 0.0);
            let rad = Vec3::new(uv.cos(), uv.sin(), 0.0);
            let up = Vec3::new(0.0, 0.0, 1.0);
            let mut small = |r: &mut dyn FnMut() -> f64| (if r() < 0.5 { 1.0 } else { -1.0 }) * match (r() * 4.0) as usize { 0 => 0.0, 1 => r(), 2 => 10.0 * eps / h * r(), _ => 10f64.powf(-9.0 * r()) };
            let m = match (r() * 2.0) as usize { 0 => t + up * small(&mut r) + rad * small(&mut r) * 0.1, _ => up + t * small(&mut r) + rad * small(&mut r) * 0.1 };
            let nrm = m * (1.0 / m.norm());
            let a = nrm.cross(rad); let uref = a * (1.0 / a.norm()); let vref = nrm.cross(uref);
            let phi = r() * core::f64::consts::TAU;
            let (d1, d2) = (uref * phi.cos() + vref * phi.sin(), vref * phi.cos() - uref * phi.sin());
            let plane = Surface::Plane { frame: geom::Frame::new(von, l3(nrm), l3(uref)) };
            let big = 3.0;
            let mut q = staircase(&[(0.0, 0.0), (big, 0.0), (big, big), (0.0, big)]);
            let off = |a: f64, c: f64| Point3::new(von.x + iv0(d1.x * a + d2.x * c), von.y + iv0(d1.y * a + d2.y * c), von.z + iv0(d1.z * a + d2.z * c));
            let line = |o: Point3<Interval>, d: Vec3<f64>| Curve3::line(o, geom_core::UnitVec3::along(l3(d)));
            let arcs = [line(von, d1), line(off(big, 0.0), d2), line(off(big, big), d1 * -1.0), line(off(0.0, big), d2 * -1.0)];
            for (i, (e, c)) in q.edges.iter_mut().zip(arcs).enumerate() { e.key = edge(40 + i as u64); e.ends = [vertex(40 + i as u64), vertex(40 + (i as u64 + 1) % 4)]; e.arc = Some(RunEdge::new(c, (iv0(0.0), iv0(big)))); for u in &mut e.uses { u.image = None; u.iso = None; } }
            q.edges[0].ends[0] = vertex(4); q.edges[3].ends[1] = vertex(4);
            for i in 1..4u64 { q.vertices.insert(vertex(40 + i), match i { 1 => off(big, 0.0), 2 => off(big, big), _ => off(0.0, big) }); }
            q.vertices.insert(vertex(4), von);
            let q = q.with_tier_3_read();
            let mut certs = [false; 2];
            let mut crossed = [0.0_f64; 2];
            for k in 0..2 {
                let (lu, lv, cell) = if k == 0 { (lu, lv, cell) } else { (iv0(0.5 + du), iv0(0.5 + dv), ((cell.0.0, 0.5 + du), (cell.1.0, 0.5 + dv))) };
                let mut b = notched();
                b.edges[2].uses[0].iso.as_mut().unwrap().at = lv;
                b.edges[3].uses[0].iso.as_mut().unwrap().at = lu;
                for (e, j) in [(1, 1), (2, 0), (2, 1), (3, 0), (3, 1), (4, 0)] {
                    let p = &mut b.edges[e].uses[0].image.as_mut().unwrap()[j];
                    *p = Point2::new(if p.x.lo() == 0.5 { lu } else { p.x }, if p.y.lo() == 0.5 { lv } else { p.y });
                }
                for e in &mut b.edges {
                    let iso = e.uses[0].iso.unwrap();
                    let im = e.uses[0].image.unwrap();
                    let (p, q) = (iso.moving(im[0]), iso.moving(im[1]));
                    let c = if iso.held == Axis::U { Curve3::line(surface.eval(iso.at, iv0(0.0)), geom_core::UnitVec3::exact_z()) } else { Curve3::circle(Point3::new(iv0(0.0), iv0(0.0), iso.at), z3, geom_core::Size::fixture(iv0(1.0)), x3) };
                    let fwd = mid(p) < mid(q);
                    e.arc = Some(RunEdge::new(c, if fwd { (p, q) } else { (q, p) }));
                    if !fwd { e.ends.swap(0, 1); e.uses[0].image = Some([im[1], im[0]]); e.uses[0].plus = false; }
                }
                b.vertices.insert(vertex(4), von);
                let b = b.with_tier_3_read();
                let la = Local { edges: vec![2, 3], vertices: vec![vertex(4)] };
                let lb = Local { edges: vec![0, 3], vertices: vec![vertex(4)] };
                let held = surface.eval(Interval::from_bounds(cell.0.0, cell.0.1), Interval::from_bounds(cell.1.0, cell.1.1));
                let piece = |n, surface, boundary, (u, v): ChartRect, local, held| Piece { face: face(n), surface, whole: false, boundary, u, v, local, toward: None, ball: Ball::holding(von, held) };
                let ys = 1.5 * h;
                let yr = ((-ys, ys), (-ys, ys));
                let x = piece(1, &surface, &b, cell, &la, held);
                let y = piece(2, &plane, &q, yr, &lb, plane.rect_enclosure(yr.0, yr.1));
                let near = Near { edges: vec![], vertices: vec![vertex(4)] };
                let none = FacePoses::default();
                let got = departure(&x, &y, &near, band(), true, (&none, &none));
                certs[k] = matches!(got, Outcome::Certified { .. });
                // The value over the cell, less the quadrant past the vertex (enclosed)
                // or past the lines (exact): where it is zero on the plane face.
                let (vu, vv1) = if k == 0 { (uv, vv) } else { (0.5 + du, 0.5 + dv) };
                let value = |u: f64, v: f64| { let w = Point3::new(u.cos(), u.sin(), v) - v0; w.dot(nrm) };
                const N: usize = 60;
                let g = |c: (f64, f64), i: usize| c.0 + (c.1 - c.0) * i as f64 / N as f64;
                let mut far = 0.0_f64;
                let (mut lo, mut hi) = (0.0_f64, 0.0_f64);
                for i in 0..=N { for j in 0..=N {
                    let (u, v) = (g(cell.0, i), g(cell.1, j));
                    if u > vu && v > vv1 { continue; }
                    let here = value(u, v);
                    lo = lo.min(here); hi = hi.max(here);
                    for (a, c) in [(i + 1, j), (i, j + 1)] {
                        if a > N || c > N { continue; }
                        let (u1, v1) = (g(cell.0, a), g(cell.1, c));
                        if u1 > vu && v1 > vv1 { continue; }
                        let there = value(u1, v1);
                        if here * there < 0.0 {
                            let f = here / (here - there);
                            let (u, v) = (u + f * (u1 - u), v + f * (v1 - v));
                            let w = Point3::new(u.cos(), u.sin(), v) - v0;
                            if w.dot(d1) > 0.0 && w.dot(d2) > 0.0 { far = far.max(w.norm()); }
                        }
                    }
                } }
                crossed[k] = far;
                if far > 0.0 {
                    n[k][0] += 1;
                    if certs[k] {
                        n[k][1] += 1;
                        if far > 10.0 * eps { n[k][2] += 1; }
                        deeper[k] = deeper[k].max(hi.min(-lo));
                        if far > far_of[k].0 { far_of[k] = (far, hi.min(-lo) / eps, format!("d {:.1} by {:.1} eps, cell {cell:?}, V ({uv}, {vv}), n {nrm:?} phi {phi:.2}", du / eps, dv / eps)); }
                    }
                }
            }
            if certs[0] && !certs[1] && crossed[0] > 10.0 * eps { only_enclosed += 1; }
        }
        for (k, what) in ["enclosed", "exact"].iter().enumerate() {
            println!("ZLONG {what}: crossing {} certified {} past 10 eps {}; deepest {:.2} eps; farthest {:?}", n[k][0], n[k][1], n[k][2], deeper[k] / eps, far_of[k]);
        }
        println!("ZLONG certified far enclosed and not exact: {only_enclosed}");
    }

    /// The same draws, the first face's window about the vertex cut as the walk cuts
    /// it (`corner_cut`, `line_cut`, then halves): are all its cells against the
    /// plane face certified where the two cross in the inside of both? `ZS`, `ZN`, `ZD` depth.
    #[test]
    fn zz_tiled() {
        let var = |k: &str, d: u64| std::env::var(k).map_or(d, |x| x.parse().unwrap());
        let mut s = var("ZS", 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut r = move || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s >> 11) as f64 / (1u64 << 53) as f64 };
        let eps = band().zero();
        let surface = cylinder();
        let l3 = |v: Vec3<f64>| Vec3::new(iv0(v.x), iv0(v.y), iv0(v.z));
        let z3 = l3(Vec3::new(0.0, 0.0, 1.0));
        let x3 = l3(Vec3::new(1.0, 0.0, 0.0));
        let (mut drawn, mut crossing, mut whole, mut wrong, mut leaves) = (0u32, 0u32, [0u32; 2], 0u32, 0u64);
        let mut worst = (0.0_f64, String::new());
        for _ in 0..var("ZN", 20000) {
            let mut w = |r: &mut dyn FnMut() -> f64| [0.0, 0.1, 0.5, 0.9, 1.3, 1.9][(r() * 6.0) as usize] * eps;
            let (du, dv) = (w(&mut r), w(&mut r));
            if du == 0.0 && dv == 0.0 { continue; }
            let (lu, lv) = (Interval::from_bounds(0.5 - du, 0.5 + du), Interval::from_bounds(0.5 - dv, 0.5 + dv));
            let (uv, vv) = (0.5 - du + 2.0 * du * r(), 0.5 - dv + 2.0 * dv * r());
            let v0 = Point3::new(uv.cos(), uv.sin(), vv);
            let von = surface.eval(iv0(uv), iv0(vv));
            let h = [1e-3, 0.02, 0.2][(r() * 3.0) as usize];
            let frac = |r: &mut dyn FnMut() -> f64| if r() < 0.5 { 0.0 } else { r() };
            // inside the enclosure on `u`, on `v`, or on both
            let (inu, inv) = [(true, false), (false, true), (true, true)][(r() * 3.0) as usize];
            let along = |inside: bool, d: f64, r: &mut dyn FnMut() -> f64| if inside && d > 0.0 { (0.5 - d + d * frac(r), 0.5 + d - 0.9 * d * frac(r)) } else { (0.5 - d - h, 0.5 - d) };
            let cell = (along(inu, du, &mut r), along(inv, dv, &mut r));
            let t = Vec3::new(-uv.sin(), uv.cos(), 0.0);
            let rad = Vec3::new(uv.cos(), uv.sin(), 0.0);
            let up = Vec3::new(0.0, 0.0, 1.0);
            let mut small = |r: &mut dyn FnMut() -> f64| (if r() < 0.5 { 1.0 } else { -1.0 }) * match (r() * 4.0) as usize { 0 => 0.0, 1 => r(), 2 => 10.0 * eps / h * r(), _ => 10f64.powf(-9.0 * r()) };
            let m = match (r() * 2.0) as usize { 0 => t + up * small(&mut r) + rad * small(&mut r) * 0.1, _ => up + t * small(&mut r) + rad * small(&mut r) * 0.1 };
            let nrm = m * (1.0 / m.norm());
            let a = nrm.cross(rad); let uref = a * (1.0 / a.norm()); let vref = nrm.cross(uref);
            let phi = r() * core::f64::consts::TAU;
            let (d1, d2) = (uref * phi.cos() + vref * phi.sin(), vref * phi.cos() - uref * phi.sin());
            let plane = Surface::Plane { frame: geom::Frame::new(von, l3(nrm), l3(uref)) };
            let big = 3.0;
            let mut q = staircase(&[(0.0, 0.0), (big, 0.0), (big, big), (0.0, big)]);
            let off = |a: f64, c: f64| Point3::new(von.x + iv0(d1.x * a + d2.x * c), von.y + iv0(d1.y * a + d2.y * c), von.z + iv0(d1.z * a + d2.z * c));
            let line = |o: Point3<Interval>, d: Vec3<f64>| Curve3::line(o, geom_core::UnitVec3::along(l3(d)));
            let arcs = [line(von, d1), line(off(big, 0.0), d2), line(off(big, big), d1 * -1.0), line(off(0.0, big), d2 * -1.0)];
            for (i, (e, c)) in q.edges.iter_mut().zip(arcs).enumerate() { e.key = edge(40 + i as u64); e.ends = [vertex(40 + i as u64), vertex(40 + (i as u64 + 1) % 4)]; e.arc = Some(RunEdge::new(c, (iv0(0.0), iv0(big)))); for u in &mut e.uses { u.image = None; u.iso = None; } }
            q.edges[0].ends[0] = vertex(4); q.edges[3].ends[1] = vertex(4);
            for i in 1..4u64 { q.vertices.insert(vertex(40 + i), match i { 1 => off(big, 0.0), 2 => off(big, big), _ => off(0.0, big) }); }
            q.vertices.insert(vertex(4), von);
            let q = q.with_tier_3_read();
            let mut b = notched();
            b.edges[2].uses[0].iso.as_mut().unwrap().at = lv;
            b.edges[3].uses[0].iso.as_mut().unwrap().at = lu;
            for (e, j) in [(1, 1), (2, 0), (2, 1), (3, 0), (3, 1), (4, 0)] {
                let p = &mut b.edges[e].uses[0].image.as_mut().unwrap()[j];
                *p = Point2::new(if p.x.lo() == 0.5 { lu } else { p.x }, if p.y.lo() == 0.5 { lv } else { p.y });
            }
            for e in &mut b.edges {
                let iso = e.uses[0].iso.unwrap();
                let im = e.uses[0].image.unwrap();
                let (p, q) = (iso.moving(im[0]), iso.moving(im[1]));
                let c = if iso.held == Axis::U { Curve3::line(surface.eval(iso.at, iv0(0.0)), geom_core::UnitVec3::exact_z()) } else { Curve3::circle(Point3::new(iv0(0.0), iv0(0.0), iso.at), z3, geom_core::Size::fixture(iv0(1.0)), x3) };
                let fwd = mid(p) < mid(q);
                e.arc = Some(RunEdge::new(c, if fwd { (p, q) } else { (q, p) }));
                if !fwd { e.ends.swap(0, 1); e.uses[0].image = Some([im[1], im[0]]); e.uses[0].plus = false; }
            }
            b.vertices.insert(vertex(4), von);
            let b = b.with_tier_3_read();
            drawn += 1;
            // a crossing off the vertex, inside both faces by ten times the band
            let mut far = 0.0_f64;
            const N: usize = 400;
            for i in 1..=N { for vertical in [true, false] { for sg in [1.0, -1.0] {
                // on a ring about the vertex, the plane's zero by bisection along the other axis
                let o = sg * h * i as f64 / N as f64;
                let at = |x: f64| if vertical { (x, vv + o) } else { (uv + o, x) };
                let c0 = if vertical { uv } else { vv };
                let val = |x: f64| { let (u, v) = at(x); (Point3::new(u.cos(), u.sin(), v) - v0).dot(nrm) };
                let (mut lo, mut hi) = (c0 - h, c0 + h);
                if val(lo) * val(hi) > 0.0 { continue; }
                let up = val(hi) > 0.0;
                for _ in 0..60 { let m = 0.5 * (lo + hi); if (val(m) > 0.0) == up { hi = m; } else { lo = m; } }
                let (u, v) = at(lo);
                let w = Point3::new(u.cos(), u.sin(), v) - v0;
                let m = 10.0 * eps;
                let in_x = u < uv - m || v < vv - m;
                if in_x && w.dot(d1) > m && w.dot(d2) > m { far = far.max(w.norm()); }
            } } }
            if far > 0.0 { crossing += 1; }
            let ys = 1.5 * h;
            let none = FacePoses::default();
            let win = |c: f64| (c - h, c + h);
            let mut todo = vec![((win(0.5), win(0.5)), ((-ys, ys), (-ys, ys)), 0u32)];
            let mut all_certified = true;
            while let Some((cx, cy, deep)) = todo.pop() {
                let ex = surface.rect_enclosure(cx.0, cx.1);
                let ey = plane.rect_enclosure(cy.0, cy.1);
                let apart = |a: Interval, c: Interval| certified_lo(a) > certified_hi(c) + 2.0 * eps || certified_lo(c) > certified_hi(a) + 2.0 * eps;
                if apart(ex.x, ey.x) || apart(ex.y, ey.y) || apart(ex.z, ey.z) { continue; }
                let mid_of = |s: &Surface<Interval>, c: ChartRect| s.eval(iv0(0.5 * (c.0.0 + c.0.1)), iv0(0.5 * (c.1.0 + c.1.1)));
                let bx = Ball::holding(mid_of(&surface, cx), ex);
                let by = Ball::holding(mid_of(&plane, cy), ey);
                let (la, lb) = (Local::of(&b, bx, band()), Local::of(&q, by, band()));
                let piece = |n, surface, boundary, (u, v): ChartRect, local, ball| Piece { face: face(n), surface, whole: false, boundary, u, v, local, toward: None, ball };
                let x = piece(1, &surface, &b, cx, &la, bx);
                let y = piece(2, &plane, &q, cy, &lb, by);
                let near = Near { edges: vec![], vertices: vec![vertex(4)] };
                if matches!(departure(&x, &y, &near, band(), true, (&none, &none)), Outcome::Certified { .. }) { leaves += 1; continue; }
                if deep >= var("ZD", 9) as u32 { all_certified = false; break; }
                // the walk's cuts for the first face, then halves, the wider first
                let cut = [Axis::U, Axis::V].into_iter().find_map(|a| corner_cut(&b, &surface, a, cx).map(|c| (a, c)))
                    .or_else(|| [Axis::U, Axis::V].into_iter().find_map(|a| line_cut(&b, &surface, a, cx).map(|c| (a, c))));
                let halves = |c: ChartRect, (a, m): (Axis, f64)| match a { Axis::U => [((c.0.0, m), c.1), ((m, c.0.1), c.1)], Axis::V => [(c.0, (c.1.0, m)), (c.0, (m, c.1.1))] };
                let widest = |c: ChartRect| { let (w, z) = (c.0.1 - c.0.0, c.1.1 - c.1.0); if w >= z { (w, (Axis::U, 0.5 * (c.0.0 + c.0.1))) } else { (z, (Axis::V, 0.5 * (c.1.0 + c.1.1))) } };
                if let Some(cut) = cut { todo.extend(halves(cx, cut).map(|c| (c, cy, deep))); }
                else if widest(cx).0 >= widest(cy).0 { todo.extend(halves(cx, widest(cx).1).map(|c| (c, cy, deep + 1))); }
                else { todo.extend(halves(cy, widest(cy).1).map(|c| (cx, c, deep + 1))); }
            }
            if all_certified {
                whole[usize::from(far > 0.0)] += 1;
                if far > 0.0 { wrong += 1; if far > worst.0 { worst = (far, format!("d {:.2} by {:.2} eps, h {h}, V ({uv}, {vv}), n {nrm:?} phi {phi:.3}", du / eps, dv / eps)); } }
            }
        }
        println!("ZTILE drawn {drawn}, crossing past 10 eps inside both {crossing}; every cell certified: {} with no such crossing, {} with one; {leaves} leaves certified; farthest {worst:?}; wrong {wrong}", whole[0], whole[1]);
    }

