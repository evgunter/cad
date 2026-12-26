// Paste into `mod presentation_rows` of crates/topo/src/injective.rs, before `mod closed_line_rows`.
    /// A face over the parallel `v = ½ ± d` (thin: `2d ≤ 4ε`) whose edge on it
    /// runs from the convex corner `V` at `u = 0` to the reflex corner `W` at
    /// `u = 0.3`; past `W` the face goes on below the line. A plane face with
    /// its corner at `V`, shared alone, leaves `V` just below the parallel's
    /// plane: it crosses the wall along `v = v_V − s·sin u`, in the strip
    /// between the line's value and its low end, `0.3` to `0.9` from `V`.
    #[test]
    fn zz_open2() {
        let eps = band().zero();
        let surface = cylinder();
        let l3 = |v: Vec3<f64>| Vec3::new(iv0(v.x), iv0(v.y), iv0(v.z));
        let z3 = Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0));
        let x3 = Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0));
        for dw in [0.0, 1e-3, 0.1, 0.5, 1.0, 1.9, 2.1, 10.0] {
            let d = dw * eps;
            let (mut n, mut cert, mut clear, mut worst) = (0, 0, 0, (0.0_f64, String::new()));
            for frac in [0.5, 1.0, 1.5, 2.0] {
                // V's value: `gap` above the enclosure's low end
                let gap = frac * d;
                let vv = 0.5 - d + gap;
                let line = Interval::from_bounds(0.5 - d, 0.5 + d);
                let mut b = staircase(&[(0.0, 0.5), (0.3, 0.5), (0.3, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
                for e in &mut b.edges {
                    let us = &mut e.uses[0];
                    let iso = us.iso.as_mut().unwrap();
                    if iso.held == Axis::V && iso.at.lo() == 0.5 { iso.at = line; }
                    let im = us.image.unwrap().map(|p| if p.y.lo() == 0.5 { Point2::new(p.x, line) } else { p });
                    us.image = Some(im);
                    let iso = us.iso.unwrap();
                    let (p, q) = (iso.moving(im[0]), iso.moving(im[1]));
                    let c = if iso.held == Axis::U { Curve3::line(surface.eval(iso.at, iv0(0.0)), geom_core::UnitVec3::exact_z()) } else { Curve3::circle(Point3::new(iv0(0.0), iv0(0.0), iso.at), z3, geom_core::Size::fixture(iv0(1.0)), x3) };
                    let fwd = mid(p) < mid(q);
                    e.arc = Some(RunEdge::new(c, if fwd { (p, q) } else { (q, p) }));
                    if !fwd { e.ends.swap(0, 1); e.uses[0].image = Some([im[1], im[0]]); e.uses[0].plus = false; }
                }
                b.extent = Some([(0.0, 1.0), (0.0, 1.0)]);
                for hull in [true, false] {
                let mut b = b.clone();
                let von = surface.eval(iv0(0.0), iv0(vv));
                let vat = if hull { surface.eval(iv0(0.0), line) } else { von };
                b.vertices.insert(vertex(1), vat);
                b.vertices.insert(vertex(2), surface.eval(iv0(0.3), line));
                let b = b.with_tier_3_read();
                let v0 = Point3::new(1.0, 0.0, vv);
                for depth in [0.5, 0.9, 1.1, -0.5] {
                    // the slope that reaches `depth` of the gap at `u = 0.6`
                    let s = if d == 0.0 { depth * 1e-9 } else { depth * gap / 0.6_f64.sin() };
                    let l = (1.0 + s * s).sqrt();
                    let e1 = Vec3::new(0.0, 1.0 / l, -s / l);
                    let e2 = Vec3::new(1.0, 0.0, 0.0);
                    let nrm = e1.cross(e2);
                    for phi in [-0.785, -1.2, -0.3, 0.5] {
                        let (du, dv) = (e1 * phi.cos() + e2 * phi.sin(), e1 * -phi.sin() + e2 * phi.cos());
                        let plane = Surface::Plane { frame: geom::Frame::new(von, l3(nrm), l3(e1)) };
                        let big = 3.0;
                        let mut q = staircase(&[(0.0, 0.0), (big, 0.0), (big, big), (0.0, big)]);
                        let off = |a: f64, c: f64| Point3::new(von.x + iv0(du.x * a + dv.x * c), von.y + iv0(du.y * a + dv.y * c), von.z + iv0(du.z * a + dv.z * c));
                        let ln = |o: Point3<Interval>, d: Vec3<f64>| Curve3::line(o, geom_core::UnitVec3::checked(l3(d)));
                        let arcs = [ln(von, du), ln(off(big, 0.0), dv), ln(off(big, big), du * -1.0), ln(off(0.0, big), dv * -1.0)];
                        for (i, (e, c)) in q.edges.iter_mut().zip(arcs).enumerate() { e.key = edge(40 + i as u64); e.ends = [vertex(40 + i as u64), vertex(40 + (i as u64 + 1) % 4)]; e.arc = Some(RunEdge::new(c, (iv0(0.0), iv0(big)))); for u in &mut e.uses { u.image = None; u.iso = None; } }
                        q.edges[0].ends[0] = vertex(1); q.edges[3].ends[1] = vertex(1);
                        for i in 1..4u64 { q.vertices.insert(vertex(40 + i), match i { 1 => off(big, 0.0), 2 => off(big, big), _ => off(0.0, big) }); }
                        q.vertices.insert(vertex(1), vat);
                        let q = q.with_tier_3_read();
                        let pad = if d == 0.0 { 1e-3 * eps } else { 0.0 };
                        for (cu, cv) in [((0.0, 0.9), (0.5 - d, 0.5 + d + pad)), ((0.0, 0.9), (0.5 - 0.95 * d, 0.5 + 0.9 * d + pad)), ((0.0, 0.5), (0.5 - d, 0.5 + pad)), ((0.0, 0.9), (0.5 - d, 0.6))] {
                            if cv.0 >= cv.1 { continue; }
                            let ys = 0.95;
                            let la = Local { edges: vec![0, 1, 5], vertices: vec![vertex(1), vertex(2)] };
                            let lb = Local { edges: vec![0, 3], vertices: vec![vertex(1)] };
                            let held = surface.eval(Interval::from_bounds(cu.0, cu.1), Interval::from_bounds(cv.0, cv.1));
                            let piece = |n, surface, boundary, (u, v): ChartRect, local, held| Piece { face: face(n), surface, whole: false, boundary, u, v, local, toward: None, ball: Ball::holding(von, held) };
                            let yr = ((-ys, ys), (-ys, ys));
                            let x = piece(1, &surface, &b, (cu, cv), &la, held);
                            let yy = piece(2, &plane, &q, yr, &lb, plane.rect_enclosure(yr.0, yr.1));
                            let near = Near { edges: vec![], vertices: vec![vertex(1)] };
                            let none = FacePoses::default();
                            let got = departure(&x, &yy, &near, band(), true, (&none, &none));
                            if phi == -0.785 && frac == 1.0 && depth == 0.9 && hull {
                                let near_v = [vertex(1)];
                                let said = match present_chart(&x, &[], &near_v, band()) { Ok(Presentation::Of(p)) => format!("x {:?} y {:?} zero {:?}", p.x, p.y, p.zero), Ok(Presentation::Vacuous) => "vacuous".into(), Ok(_) => "pieces".into(), Err(e) => format!("{e:?}") };
                                println!("ZQP {dw} eps slope {s:e} cell {cu:?} x {cv:?}: {said}; {got:?}");
                            }
                            // where the two meet: v = vv - s sin u, the wall's part: v above the line, or u past W
                            let mut far = 0.0_f64;
                            for i in 1..400 {
                                let u = cu.0 + (cu.1 - cu.0) * i as f64 / 400.0;
                                let v = vv - s * u.sin();
                                if !(cv.0 < v && v < cv.1) || (v < vv && u < 0.3) { continue; }
                                let w = Point3::new(u.cos(), u.sin(), v) - v0;
                                if w.dot(du) > 0.0 && w.dot(dv) > 0.0 { far = far.max(w.norm()); }
                            }
                            let ok = matches!(got, Outcome::Certified { .. });
                            if far == 0.0 { clear += i32::from(ok); } else { n += 1; if ok { cert += 1; if far > worst.0 { worst = (far, format!("V {gap:e} over the low end, stored {}, slope {s:e} phi {phi} cell {cu:?} x {cv:?} {got:?}", if hull { "as its hull" } else { "exact" })); } } }
                        }
                    }
                }
                }
            }
            println!("ZQ line 1/2 +- {dw} eps: clear certified {clear}; crossing {n} certified {cert}, farthest {worst:?}");
        }
    }
