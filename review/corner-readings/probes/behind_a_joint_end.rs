// Paste into `mod presentation_rows` of crates/topo/src/injective.rs, before `mod closed_line_rows`.
    /// A face on a cylinder, left of the ruling `u = m` (its edge `M`, down from
    /// `V = (m, ½)` to `W = (m, 0.4)`), below the parallel `v = 0.4` right of it
    /// (`N`, from `W`), and above `v = ½` (`L`, from `V` to the right). `M` holds
    /// `m`. `V`'s one enclosure in `u` is `[m − w, m]`, the hull of `m` and of
    /// `L`'s own end, a joint's; `W`'s is `m`. A cell inside `V`'s enclosure in
    /// `u` and short of `m` is left of `M` whatever, so the face fills it at
    /// `v < ½`. How such a cell is read, below both `N` and `L`, and across them,
    /// and against a plane with its corner at `V`, the one vertex shared,
    /// crossing the face down along the strip.
    #[test]
    fn zz_behind() {
        let eps = band().zero();
        let s = cylinder();
        let m = 0.5;
        for k in [0.0, 0.5, 1.5, 3.0, 3.9, 5.0] {
            let w = k * eps;
            let end = Interval::from_bounds(m - w, m);
            let mut b = staircase(&[(0.0, 0.0), (1.2, 0.0), (1.2, 0.4), (m, 0.4), (m, 0.5), (1.0, 0.5), (1.0, 1.0), (0.0, 1.0)]);
            for (e, j) in [(3, 1), (4, 0)] {
                let q = &mut b.edges[e].uses[0].image.as_mut().unwrap()[j];
                *q = Point2::new(end, q.y);
            }
            b.extent = Some([(0.0, 1.2), (0.0, 1.0)]);
            let wide = w.max(eps);
            // (name, u of the cell, v of the cell, edges and vertices in its ball)
            for (name, cu, cv, le, lv) in [
                ("below, to m", (m - wide, m), (0.1, 0.3), &[][..], &[][..]),
                ("below, half", (m - wide, m - 0.6 * wide), (0.1, 0.3), &[][..], &[][..]),
                ("below, L listed", (m - wide, m - 0.6 * wide), (0.1, 0.4 - eps), &[2, 3, 4][..], &[4, 5][..]),
                ("across, to m", (m - wide, m), (0.1, 0.6), &[2, 3, 4][..], &[4, 5][..]),
                ("across, half", (m - wide, m - 0.6 * wide), (0.1, 0.6), &[2, 3, 4][..], &[4, 5][..]),
            ] {
                let nv: Vec<VertexKey> = lv.iter().map(|&x| vertex(x)).collect();
                let got = presented_near(&s, &b, le, (&[], &nv), (cu, cv), |r| match r {
                    Ok(Presentation::Of(p)) => format!("x m-{:e}..m-{:e} y {:?} zero {:?}", m - p.x.0, m - p.x.1, p.y, p.zero),
                    Ok(Presentation::Vacuous) => "VACUOUS".into(),
                    Ok(_) => "pieces".into(),
                    Err(e) => format!("{e:?}"),
                });
                println!("ZH w {k} eps, {name}: {got}");
            }
            // The plane: spanned by the radius and `t`, down and a little left.
            let (cu, cv) = ((m - wide, m - 0.6 * wide), (0.1, 0.6));
            let t = 0.8 * wide / 0.3;
            let (sn, cs) = (m.sin(), m.cos());
            let r = Vec3::new(cs, sn, 0.0);
            let down = Vec3::new(sn * t, -cs * t, -1.0).normalize();
            let h = core::f64::consts::FRAC_1_SQRT_2;
            let (d1, d2) = ((down + r) * h, (down - r) * h);
            let l3 = |v: Vec3<f64>| Vec3::new(iv0(v.x), iv0(v.y), iv0(v.z));
            let on = s.eval(iv0(m), iv0(0.5));
            let plane = Surface::Plane { frame: geom::Frame::new(on, l3(d1.cross(d2)), l3(d1)) };
            let mut a = b.clone();
            a.vertices.insert(vertex(5), on);
            a.vertices.insert(vertex(4), s.eval(iv0(m), iv0(0.4)));
            let a = a.with_tier_3_read();
            let mut q = staircase(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
            for (i, r) in q.edges.iter_mut().enumerate() {
                r.key = edge(40 + i as u64);
                r.ends = [i, (i + 1) % 4].map(|k| vertex(if k == 0 { 5 } else { 40 + k as u64 }));
            }
            q.vertices.insert(vertex(5), on);
            let q = q.with_tier_3_read();
            for (what, cv, le, lv, far, shared) in [
                ("across", cv, &[2, 3, 4][..], &[4, 5][..], (0.0, 0.6), true),
                ("below", (0.23, 0.27), &[][..], &[][..], (0.1, 0.4), false),
            ] {
                let vs = |x: &[u64]| x.iter().map(|&x| vertex(x)).collect::<Vec<_>>();
                let la = Local { edges: le.to_vec(), vertices: vs(lv) };
                let lb = Local { edges: if shared { vec![0, 3] } else { vec![] }, vertices: if shared { vs(&[5]) } else { vec![] } };
                let held = s.eval(Interval::from_bounds(cu.0, cu.1), Interval::from_bounds(cv.0, cv.1));
                let piece = |n, surface, boundary, (u, v), local, held| Piece {
                    face: face(n), surface, whole: false, boundary, u, v, local, toward: None, ball: Ball::holding(on, held),
                };
                let x = piece(1, &s, &a, (cu, cv), &la, held);
                let y = piece(2, &plane, &q, (far, far), &lb, plane.rect_enclosure(far, far));
                let near = Near { edges: vec![], vertices: if shared { vs(&[5]) } else { vec![] } };
                let none = FacePoses::default();
                let got = departure(&x, &y, &near, band(), shared, (&none, &none));
                // Where the two cross in the cell, in the face: u = m - t (½ - v).
                let hits: Vec<f64> = (1..400).map(|i| 0.5 - 0.5 * f64::from(i) / 400.0)
                    .filter(|&v| { let u = m - t * (0.5 - v); cu.0 < u && u < cu.1 && cv.0 < v && v < cv.1 }).collect();
                println!("ZH w {k} eps, {what}: crossing from {:?} to {:?} m below V; {got:?}", hits.first().map(|v| 0.5 - v), hits.last().map(|v| 0.5 - v));
            }
        }
    }

    /// The same face with `N` at `v = 0.4` and `L` a fifth of `w` above it, its
    /// arcs real, and `L`'s start enclosed `[m − w, m]` at any width `w`, in its
    /// arc and its image; `M` holds `m`, and `V` is at `m`. The cell is left of
    /// `m` and below `N`, `w` or less wide and half as high, full of the face.
    /// Its edges are the ones its ball does not clear. The other face is level,
    /// through the cell's middle, and shares nothing.
    #[test]
    fn zz_behind_far() {
        let eps = band().zero();
        let s = cylinder();
        let m = 0.5;
        let z3 = Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0));
        let x3 = Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0));
        for w in [eps, 3.0 * eps, 5.0 * eps, 1e-6, 1e-4, 1e-3, 1e-2, 0.1, 0.3] {
            let end = Interval::from_bounds(m - w, m);
            let (n, l) = (0.4, 0.4 + 0.2 * w);
            let mut b = staircase(&[(0.0, 0.0), (1.2, 0.0), (1.2, n), (m, n), (m, l), (1.0, l), (1.0, 1.0), (0.0, 1.0)]);
            for (e, j) in [(3, 1), (4, 0)] {
                let q = &mut b.edges[e].uses[0].image.as_mut().unwrap()[j];
                *q = Point2::new(end, q.y);
            }
            for e in &mut b.edges {
                let iso = e.uses[0].iso.unwrap();
                let im = e.uses[0].image.unwrap();
                let (p, q) = (iso.moving(im[0]), iso.moving(im[1]));
                let c = if iso.held == Axis::U { Curve3::line(s.eval(iso.at, iv0(0.0)), geom_core::UnitVec3::exact_z()) } else { Curve3::circle(Point3::new(iv0(0.0), iv0(0.0), iso.at), z3, geom_core::Size::fixture(iv0(1.0)), x3) };
                let fwd = mid(p) < mid(q);
                e.arc = Some(RunEdge::new(c, if fwd { (p, q) } else { (q, p) }));
                if !fwd { e.ends.swap(0, 1); e.uses[0].image = Some([im[1], im[0]]); e.uses[0].plus = false; }
            }
            b.extent = Some([(0.0, 1.2), (0.0, 1.0)]);
            let pts = [(0.0, 0.0), (1.2, 0.0), (1.2, n), (m, n), (m, l), (1.0, l), (1.0, 1.0), (0.0, 1.0)];
            for (i, p) in pts.iter().enumerate() { b.vertices.insert(vertex(i as u64 + 1), s.eval(iv0(p.0), iv0(p.1))); }
            let b = b.with_tier_3_read();
            for (k, short) in [(1.0, 0.0), (0.9, 0.0), (0.5, 0.0), (0.9, 0.05)] {
                let cell = ((m - k * w, m - short * w), (n - 0.5 * w, n));
                let ball = chart_ball(&s, cell.0, cell.1);
                let edges: Vec<usize> = (0..b.edges.len()).filter(|&i| !ball.clear_of_edge(b.edges[i].arc.as_ref().unwrap(), StopError::Band, band())).collect();
                let la = Local { edges: edges.clone(), vertices: vec![] };
                let mid_v = n - 0.25 * w;
                let c = Point3::new(iv0(m.cos()), iv0(m.sin()), iv0(mid_v));
                let plane = Surface::Plane { frame: geom::Frame::new(c, z3, x3) };
                let far = 2.0 * w;
                let mut q = staircase(&[(-far, -far), (far, -far), (far, far), (-far, far)]);
                for (i, r) in q.edges.iter_mut().enumerate() { r.key = edge(40 + i as u64); r.ends = [i, (i + 1) % 4].map(|k| vertex(40 + k as u64)); }
                let q = q.with_tier_3_read();
                let lb = Local { edges: vec![], vertices: vec![] };
                let held = s.eval(Interval::from_bounds(cell.0.0, cell.0.1), Interval::from_bounds(cell.1.0, cell.1.1));
                let piece = |n, surface, boundary, (u, v), local, held| Piece { face: face(n), surface, whole: false, boundary, u, v, local, toward: None, ball: Ball::holding(c, held) };
                let x = piece(1, &s, &b, cell, &la, held);
                let r2 = ((-1.5 * w, 1.5 * w), (-1.5 * w, 1.5 * w));
                let y = piece(2, &plane, &q, r2, &lb, plane.rect_enclosure(r2.0, r2.1));
                let said = read(present_chart(&x, &[], &[], band()));
                let near = Near { edges: vec![], vertices: vec![] };
                let none = FacePoses::default();
                let got = departure(&x, &y, &near, band(), false, (&none, &none));
                println!("ZFAR w {w:e} cell m-{k}w..m-{short}w: edges {edges:?} read {said:?}; {got:?}");
            }
        }
    }

