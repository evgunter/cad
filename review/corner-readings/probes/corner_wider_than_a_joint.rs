// Paste into `mod presentation_rows` of crates/topo/src/injective.rs, before `mod closed_line_rows`.
    #[test]
    fn zz_corner() {
        let eps = band().zero();
        let surface = cylinder();
        let l3 = |v: Vec3<f64>| Vec3::new(iv0(v.x), iv0(v.y), iv0(v.z));
        let mut worst: BTreeMap<String, (f64, String)> = BTreeMap::new();
        let mut told: BTreeMap<String, [u32; 3]> = BTreeMap::new();
        for d in [1e-14, 0.5 * eps, 5.0 * eps, 1e-6, 1e-3, 0.05] {
            for at_lo in [true, false] {
                // the notched face, the reflex corner's ruling enclosed 1/2 +- d, its value at one end
                let mut b = notched_wide(d);
                let uv = if at_lo { 0.5 - d } else { 0.5 + d };
                let z3 = Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0));
                let x3 = Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0));
                for i in 0..b.edges.len() {
                    let iso = b.edges[i].uses[0].iso.unwrap();
                    let im = b.edges[i].uses[0].image.unwrap();
                    let (p, q) = (iso.moving(im[0]), iso.moving(im[1]));
                    let c = if iso.held == Axis::U { Curve3::line(surface.eval(iso.at, iv0(0.0)), geom_core::UnitVec3::exact_z()) } else { Curve3::circle(Point3::new(iv0(0.0), iv0(0.0), iso.at), z3, geom_core::Size::fixture(iv0(1.0)), x3) };
                    let fwd = mid(p) < mid(q);
                    b.edges[i].arc = Some(RunEdge::new(c, if fwd { (p, q) } else { (q, p) }));
                    if !fwd { b.edges[i].ends.swap(0, 1); b.edges[i].uses[0].image = Some([im[1], im[0]]); b.edges[i].uses[0].plus = false; }
                }
                for hull in [true, false] {
                b.vertices.insert(vertex(4), if hull { surface.eval(Interval::from_bounds(0.5 - d, 0.5 + d), iv0(0.5)) } else { surface.eval(iv0(uv), iv0(0.5)) });
                let b = b.clone().with_tier_3_read();
                let v0 = Point3::new(uv.cos(), uv.sin(), 0.5);
                let von = surface.eval(iv0(uv), iv0(0.5));
                let t = Vec3::new(-uv.sin(), uv.cos(), 0.0);
                for s in [0.9 * eps / (2.0 * d), 0.4 * eps / (2.0 * d), 0.1 * eps / (2.0 * d), 1e-2] { for sgn in [1.0, -1.0] {
                    let s = (s * sgn).clamp(-1.0, 1.0);
                    let m = Vec3::new(t.x * s, t.y * s, 1.0); let nrm = m * (1.0 / m.norm());
                    let a = nrm.cross(Vec3::new(uv.cos(), uv.sin(), 0.0)); let uref = a * (1.0 / a.norm()); let vref = nrm.cross(uref);
                    for k in 0..8 {
                        let phi = k as f64 * core::f64::consts::FRAC_PI_4 + 0.3;
                        let (du, dv) = (uref * phi.cos() + vref * phi.sin(), vref * phi.cos() - uref * phi.sin());
                        let plane = Surface::Plane { frame: geom::Frame::new(von, l3(nrm), l3(uref)) };
                        let big = 3.0;
                        let mut q = staircase(&[(0.0, 0.0), (big, 0.0), (big, big), (0.0, big)]);
                        let off = |a: f64, c: f64| Point3::new(von.x + iv0(du.x * a + dv.x * c), von.y + iv0(du.y * a + dv.y * c), von.z + iv0(du.z * a + dv.z * c));
                        let line = |o: Point3<Interval>, d: Vec3<f64>| Curve3::line(o, geom_core::UnitVec3::checked(l3(d)));
                        let arcs = [line(von, du), line(off(big, 0.0), dv), line(off(big, big), du * -1.0), line(off(0.0, big), dv * -1.0)];
                        for (i, (e, c)) in q.edges.iter_mut().zip(arcs).enumerate() { e.key = edge(40 + i as u64); e.ends = [vertex(40 + i as u64), vertex(40 + (i as u64 + 1) % 4)]; e.arc = Some(RunEdge::new(c, (iv0(0.0), iv0(big)))); for u in &mut e.uses { u.image = None; u.iso = None; } }
                        q.edges[0].ends[0] = vertex(4); q.edges[3].ends[1] = vertex(4);
                        for i in 1..4u64 { q.vertices.insert(vertex(40 + i), match i { 1 => off(big, 0.0), 2 => off(big, big), _ => off(0.0, big) }); }
                        q.vertices.insert(vertex(4), b.vertices[&vertex(4)]);
                        let q = q.with_tier_3_read();
                        for (cu, h) in [((0.5 - 0.8 * d, 0.5 + 0.8 * d), 0.1), ((0.5 - 0.8 * d, 0.5 + 0.8 * d), 1e-3), ((0.5 - d, 0.5 + d), 1e-2), ((0.5, 0.5 + d), 1e-3)] { for ys in [0.5, 1e-2] {
                            let cell = (cu, (0.5 - h, 0.5));
                            let la = Local { edges: vec![2, 3], vertices: vec![vertex(4)] };
                            let lb = Local { edges: vec![0, 3], vertices: vec![vertex(4)] };
                            let held = surface.eval(Interval::from_bounds(cell.0.0, cell.0.1), Interval::from_bounds(cell.1.0, cell.1.1));
                            let piece = |n, surface, boundary, (u, v): ChartRect, local, held| Piece { face: face(n), surface, whole: false, boundary, u, v, local, toward: None, ball: Ball::holding(von, held) };
                            let yr = ((-ys, ys), (-ys, ys));
                            let x = piece(1, &surface, &b, cell, &la, held);
                            let y = piece(2, &plane, &q, yr, &lb, plane.rect_enclosure(yr.0, yr.1));
                            let near = Near { edges: vec![], vertices: vec![vertex(4)] };
                            let none = FacePoses::default();
                            let got = departure(&x, &y, &near, band(), true, (&none, &none));
                            // where they meet: the plane's height over the cell, below 1/2 (the face, whatever the ruling)
                            let mut far = 0.0_f64;
                            for i in 0..=200 { let u = cell.0.0 + (cell.0.1 - cell.0.0) * i as f64 / 200.0;
                                let z = 0.5 - (nrm.x * (u.cos() - uv.cos()) + nrm.y * (u.sin() - uv.sin())) / nrm.z;
                                let p = Point3::new(u.cos(), u.sin(), z); let w = p - v0;
                                if z < 0.5 - 1e-15 && z > cell.1.0 && w.dot(du) > 0.0 && w.dot(dv) > 0.0 && w.dot(uref).abs() < ys && w.dot(vref).abs() < ys { far = far.max(w.norm()); } }
                            let key = format!("V 1/2 +- {d:e} ({:.1} eps), its value at {}, stored {}", d / eps, if at_lo { "lo" } else { "hi" }, if hull { "as its hull" } else { "exact" });
                            let t = told.entry(key.clone()).or_default();
                            if far > 0.0 { t[0] += 1; if matches!(got, Outcome::Certified { .. }) { t[1] += 1; if far > 5.0 * eps { t[2] += 1; }
                                let w = worst.entry(key).or_insert((0.0, String::new()));
                                if far > w.0 { *w = (far, format!("slope {s:e} phi {phi:.2} cell {cell:?} y {ys} {got:?}")); } } }
                        } }
                    }
                } }
                }
            }
        }
        for (k, t) in &told { let w = worst.get(k); println!("ZC {k}: crossing {} certified {} (past 5 eps {}) farthest {:?}", t[0], t[1], t[2], w); }
    }
