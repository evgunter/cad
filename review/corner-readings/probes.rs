// Probes of the read of the delta (delta.md). Test code, not built by the workspace.
//
// Paste this whole file into `crates/topo/src/injective.rs`, in `mod presentation_rows`, just above
// `#[cfg(test)] mod closed_line_rows;`, and run `cargo test -p topo --lib rv_ -- --nocapture`.
//   rv_perhaps     the wrong certificate (D1)          rv_slot_joint  the full cell read empty (D2)
//   rv_short       edges shorter than their enclosures (D4)
//   rv_fuzz        the earlier random check            rv_fuzz2       the new one
//   RVSEED, RVN    the seed and the number of draws: seeds 1 to 7 and 60000 here
//   RVD=1          one line a draw: number, certified, truly crossing
// On main, `rv_metres` and `rv_strip` do not compile and are left out.

    // ---- review probes
    /// A face polygon with stated true lines and an enclosure of each.
    struct Fz { pts: Vec<(f64, f64)>, enc: Vec<[Interval; 2]>, b: Boundary }
    fn fz_new(pts: &[(f64, f64)], w: &mut dyn FnMut(f64, Axis) -> Interval, turn: f64) -> Fz {
        let mut b = staircase(pts);
        let n = pts.len();
        let enc_of = |x: f64, a: Axis, w: &mut dyn FnMut(f64, Axis) -> Interval| w(x, a);
        // one enclosure a line: consecutive vertices share it
        let mut enc: Vec<[Interval; 2]> = pts.iter().map(|p| [enc_of(p.0, Axis::U, w), enc_of(p.1, Axis::V, w)]).collect();
        for i in 0..n {
            let (p, q) = (pts[i], pts[(i + 1) % n]);
            if p.0 == q.0 {
                let e = enc_of(p.0, Axis::U, w);
                enc[i][0] = e; enc[(i + 1) % n][0] = e;
            } else {
                let e = enc_of(p.1, Axis::V, w);
                enc[i][1] = e; enc[(i + 1) % n][1] = e;
            }
        }
        for i in 0..n {
            let j = (i + 1) % n;
            let u = &mut b.edges[i].uses[0];
            let vertical = pts[i].0 == pts[j].0;
            let sh = |e: Interval| if turn == 0.0 { e } else { wrap_by(e, turn) };
            u.iso.as_mut().unwrap().at = if vertical { sh(enc[i][0]) } else { enc[i][1] };
            u.image = Some([Point2::new(sh(enc[i][0]), enc[i][1]), Point2::new(sh(enc[j][0]), enc[j][1])]);
        }
        let hull = |k: usize| {
            let lo = b.edges.iter().flat_map(|e| e.uses[0].image.unwrap()).map(|p| certified_lo(if k == 0 { p.x } else { p.y })).fold(f64::INFINITY, f64::min);
            let hi = b.edges.iter().flat_map(|e| e.uses[0].image.unwrap()).map(|p| certified_hi(if k == 0 { p.x } else { p.y })).fold(f64::NEG_INFINITY, f64::max);
            (lo, hi)
        };
        b.extent = Some([hull(0), hull(1)]);
        let s = cylinder();
        for i in 0..n { b.vertices.insert(vertex(i as u64 + 1), s.eval(iv0(pts[i].0), iv0(pts[i].1))); }
        let b = b.with_tier_3_read();
        Fz { pts: pts.to_vec(), enc, b }
    }
    fn fz_in(p: &[(f64, f64)], (x, y): (f64, f64)) -> bool {
        let n = p.len();
        (0..n).filter(|&i| { let (a, b) = (p[i], p[(i + 1) % n]); (a.1 > y) != (b.1 > y) && x < a.0 }).count() % 2 == 1
    }
    /// The crossing with a plane `held = c`, interior of the face, in the closed cell,
    /// away from all vertices and from the shared edge: its length and whether inside the open cell.
    fn fz_cross(f: &Fz, cell: ChartRect, held: Axis, c: f64) -> Option<(f64, f64, bool)> {
        let (h0, h1) = held.of(cell);
        if !(h0 <= c && c <= h1) { return None; }
        let (m0, m1) = held.other().of(cell);
        let mut ts: Vec<f64> = f.pts.iter().map(|p| if held == Axis::U { p.1 } else { p.0 }).chain([m0, m1]).filter(|t| m0 <= *t && *t <= m1).collect();
        ts.sort_by(f64::total_cmp);
        for w in ts.windows(2) {
            if w[1] - w[0] < 1e-6 { continue; }
            let m = 0.5 * (w[0] + w[1]);
            let at = |d: f64| if held == Axis::U { (c + d, m) } else { (m, c + d) };
            if fz_in(&f.pts, at(1e-9)) && fz_in(&f.pts, at(-1e-9)) {
                return Some((w[0], w[1], h0 + 1e-9 < c && c < h1 - 1e-9));
            }
        }
        None
    }
    #[allow(clippy::too_many_arguments)]
    fn fz_ask(f: &Fz, cell: ChartRect, held: Axis, c: f64, shared: Option<usize>, sv: Option<usize>, turn: f64) -> (Outcome, bool) {
        let frame = rv_plane(held, c);
        fz_ask_on(f, cell, frame, &shared.into_iter().collect::<Vec<_>>(), sv, turn)
    }
    fn rv_plane(held: Axis, c: f64) -> geom::Frame<Interval> {
        if held == Axis::V {
            geom::Frame::new(Point3::new(iv0(0.0), iv0(0.0), iv0(c)), Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0)), Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0)))
        } else {
            let a = iv0(c);
            geom::Frame::new(origin(), Vec3::new(-a.sin(), a.cos(), iv0(0.0)), Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0)))
        }
    }
    /// The plane through the wall's point `at` that meets it along `v = at.v - slope sin(u - at.u)`.
    fn rv_lean(at: (f64, f64), slope: f64) -> geom::Frame<Interval> {
        let (sin, cos) = (iv0(at.0).sin(), iv0(at.0).cos());
        let long = (iv0(1.0) + iv0(slope) * iv0(slope)).sqrt();
        let normal = Vec3::new(-sin * iv0(slope), cos * iv0(slope), iv0(1.0)) / long;
        geom::Frame::new(cylinder().eval(iv0(at.0), iv0(at.1)), normal, Vec3::new(-cos, -sin, iv0(0.0)))
    }
    /// The partner's edges `0..` are the face's `shared`, a run along one line.
    fn fz_ask_on(f: &Fz, cell: ChartRect, frame: geom::Frame<Interval>, shared: &[usize], sv: Option<usize>, turn: f64) -> (Outcome, bool) {
        let s = cylinder();
        let n = f.pts.len();
        let near_box = |a: Interval, b: Interval, (lo, hi): (f64, f64)| {
            certified_lo(a).min(certified_lo(b)) <= hi + 1e-7 && lo - 1e-7 <= certified_hi(a).max(certified_hi(b))
        };
        let les: Vec<usize> = (0..n).filter(|&i| { let j = (i + 1) % n; near_box(f.enc[i][0], f.enc[j][0], cell.0) && near_box(f.enc[i][1], f.enc[j][1], cell.1) }).collect();
        let lvs: Vec<usize> = (0..n).filter(|&i| near_box(f.enc[i][0], f.enc[i][0], cell.0) && near_box(f.enc[i][1], f.enc[i][1], cell.1)).collect();
        let _ = turn;
        let plane = Surface::Plane { frame };
        let mut q = staircase(&[(-9.0, -9.0), (0.0, -9.0), (9.0, -9.0), (9.0, 9.0), (-9.0, 9.0)]);
        for (i, r) in q.edges.iter_mut().enumerate() {
            r.key = edge(40 + i as u64);
            r.ends = [vertex(40 + i as u64), vertex(40 + (i as u64 + 1) % 5)];
            for u in &mut r.uses { u.image = None; }
        }
        let mut both: Vec<usize> = Vec::new();
        for (k, &e) in shared.iter().enumerate() {
            q.edges[k].key = f.b.edges[e].key;
            q.edges[k].ends = f.b.edges[e].ends;
            both.extend([e, (e + 1) % n]);
        }
        both.sort_unstable();
        both.dedup();
        if let Some(v) = sv { q.edges[0].ends[0] = vertex(v as u64 + 1); q.edges[4].ends[1] = vertex(v as u64 + 1); both.push(v); }
        for &v in &both { q.vertices.insert(vertex(v as u64 + 1), f.b.vertices[&vertex(v as u64 + 1)]); }
        let q = q.with_tier_3_read();
        let nv: Vec<VertexKey> = both.iter().filter(|v| lvs.contains(v)).map(|&v| vertex(v as u64 + 1)).collect();
        let ne: Vec<(usize, usize)> = shared.iter().enumerate().filter(|(_, e)| les.contains(e)).map(|(k, &e)| (e, k)).collect();
        if nv.is_empty() && ne.is_empty() { return (Outcome::Split { arm: CertificateArm::Departure, shared: SharedCell::Vertex(vertex(1)), refine: None }, false); }
        let la = Local { edges: les, vertices: lvs.iter().map(|&v| vertex(v as u64 + 1)).collect() };
        let lb = Local { edges: ne.iter().map(|p| p.1).collect(), vertices: nv.clone() };
        let held3 = s.eval(Interval::from_bounds(cell.0.0, cell.0.1), Interval::from_bounds(cell.1.0, cell.1.1));
        let piece = |n, surface, boundary, (u, v): ChartRect, local, held| Piece { face: face(n), surface, whole: false, boundary, u, v, local, toward: None, ball: Ball::holding(origin(), held) };
        let x = piece(1, &s, &f.b, cell, &la, held3);
        let y = piece(2, &plane, &q, ((-3.0, 3.0), (-3.0, 3.0)), &lb, held3);
        if std::env::var("RVP").is_ok() {
            let shown = |r: Result<Presentation<'_>, Unpresented>| match r { Ok(Presentation::Vacuous) => "Vacuous".to_string(), Ok(Presentation::Of(p)) => format!("Of {:?} {:?} {:?}", p.x, p.y, p.zero), Err(e) => format!("{e:?}"), _ => "other".to_string() };
            println!("    walls {:?} x: {}", la.edges, shown(present_chart(&x, &ne.iter().map(|e| e.0).collect::<Vec<_>>(), &nv, band())));
        }
        let near = Near { edges: ne, vertices: nv };
        let none = FacePoses::default();
        (departure(&x, &y, &near, band(), true, (&none, &none)), true)
    }
    #[test]
    fn rv_fuzz() {
        let mut st: u64 = std::env::var("RVSEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let total: usize = std::env::var("RVN").ok().and_then(|s| s.parse().ok()).unwrap_or(20000);
        let mut r = move || { st ^= st << 13; st ^= st >> 7; st ^= st << 17; (st >> 11) as f64 / (1u64 << 53) as f64 };
        let shapes: [&[(f64, f64)]; 5] = [
            &[(0.1, 0.0), (1.1, 0.0), (1.1, 0.5), (0.6, 0.5), (0.6, 1.0), (0.1, 1.0)],
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            // a slot of width .04 at v .5...54
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.5), (0.3, 0.5), (0.3, 0.54), (1.0, 0.54), (1.0, 1.0), (0.0, 1.0)],
            // a slot of width .04 in u
            &[(0.0, 0.0), (0.5, 0.0), (0.5, 0.7), (0.54, 0.7), (0.54, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            // a slit notch in the middle
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.4), (0.5, 0.4), (0.5, 0.6), (1.0, 0.6), (1.0, 1.0), (0.0, 1.0)],
        ];
        let (mut asked, mut cert, mut crossing) = (0, 0, 0);
        let mut bad: BTreeMap<String, (usize, String)> = BTreeMap::new();
        let widths = [0.0, 1e-15, 1e-14, 1e-10, 3e-9, 5e-8, 2e-7, 1e-3, 0.03, 0.06];
        for _ in 0..total {
            let si = (r() * 5.0) as usize;
            let pts = shapes[si];
            let mode = r();
            let base = widths[(r() * 10.0) as usize];
            let turn = if r() < 0.3 { [1.0, -1.0, 3.0][(r() * 3.0) as usize] } else { 0.0 };
            let f = fz_new(pts, &mut |x, _| {
                let w = if mode < 0.4 { base } else { widths[(r() * 10.0) as usize] };
                let (a, b) = match (r() * 3.0) as usize { 0 => (0.0, 1.0), 1 => (1.0, 0.0), _ => (0.5, 0.5) };
                Interval::from_bounds(x - w * a, x + w * b)
            }, turn);
            let mut pick = |k: usize| {
                let one = |r: &mut dyn FnMut() -> f64| {
                    let i = (r() * pts.len() as f64) as usize;
                    let (t, e) = (if k == 0 { pts[i].0 } else { pts[i].1 }, f.enc[i][k]);
                    match (r() * 6.0) as usize {
                        0 => t, 1 => certified_lo(e), 2 => certified_hi(e),
                        3 => certified_lo(e) + (certified_hi(e) - certified_lo(e)) * r(),
                        4 => t + (r() - 0.5) * 0.2,
                        _ => (r() * 1.2 * 16.0).round() / 16.0,
                    }
                };
                let (a, b) = (one(&mut r), one(&mut r));
                if a < b { (a, b) } else { (b, a) }
            };
            let cell = (pick(0), pick(1));
            if cell.0.1 - cell.0.0 <= 0.0 || cell.1.1 - cell.1.0 <= 0.0 { continue; }
            let e = (r() * pts.len() as f64) as usize;
            let (p, q) = (pts[e], pts[(e + 1) % pts.len()]);
            let held = if p.0 == q.0 { Axis::U } else { Axis::V };
            let (shared, sv, held, c) = if r() < 0.6 {
                (Some(e), None, held, if held == Axis::U { p.0 } else { p.1 })
            } else {
                let h = if r() < 0.5 { Axis::U } else { Axis::V };
                (None, Some(e), h, if h == Axis::U { p.0 } else { p.1 })
            };
            let (got, ran) = fz_ask(&f, cell, held, c, shared, sv, turn);
            if !ran { continue; }
            asked += 1;
            let certd = matches!(got, Outcome::Certified { .. });
            cert += usize::from(certd);
            let x = fz_cross(&f, cell, held, c);
            crossing += usize::from(x.is_some());
            if std::env::var("RVD").is_ok() { println!("D {asked} {} {}", u8::from(certd), u8::from(x.is_some())); }
            if certd && let Some((m0, m1, strict)) = x {
                let maxw = f.enc.iter().flatten().map(|e| certified_hi(*e) - certified_lo(*e)).fold(0.0, f64::max);
                let k = format!("shape {si} shared {} strict {strict} maxw {}", shared.is_some(), if maxw <= 4e-9 { "narrow" } else { "WIDE" });
                let d = format!("cell {cell:?} held {held:?} c {c} e {e} turn {turn} cross {m0}..{m1} enc {:?}", f.enc.iter().map(|e| [(certified_lo(e[0]), certified_hi(e[0])), (certified_lo(e[1]), certified_hi(e[1]))]).collect::<Vec<_>>());
                let ent = bad.entry(k).or_insert((0, d.clone()));
                ent.0 += 1;
                if m1 - m0 > 0.05 && ent.1.len() > d.len() { ent.1 = d; }
            }
        }
        println!("RVF asked {asked} certified {cert} crossing {crossing}");
        for (k, (n, d)) in &bad { println!("BAD {n} {k}\n   {d}"); }
    }
    #[test]
    fn rv_strip() {
        let started = |lo: f64, hi: f64| {
            let mut b = staircase(&[(lo, 0.0), (hi, 0.0), (hi, 1.0), (lo, 1.0)]);
            b.extent = Some([(lo, hi), (0.0, 1.0)]);
            crate::clearance::turn_start(&cylinder(), &b, Axis::U, full_turn())
        };
        for lo in [0.0, 1e-300, 4.16e-17, 2e-16, 4e-16, 8e-16, 1.78e-15, 1e-14] {
            let (a, z) = started(lo, 1.5);
            let copy = lo + TURN;
            println!("RVS lo {lo:e}: window ({a}, {z}) moved {} copy a turn on in the window: {}", (a, z) != full_turn(), certified_lo(wrap_by(iv0(lo), 1.0)) < z && lo >= a);
            let _ = copy;
        }
        let mut st = 7u64;
        let mut r = move || { st ^= st << 13; st ^= st >> 7; st ^= st << 17; (st >> 11) as f64 / (1u64 << 53) as f64 };
        for _ in 0..200_000 {
            let lo = (r() - 0.5) * 10f64.powi((r() * 6.0) as i32 - 2);
            let hi = lo + r() * 8.0 * 10f64.powi(-((r() * 18.0) as i32));
            let (a, z) = started(lo, hi);
            assert!(z >= certified_lo(wrap_by(iv0(a), 1.0)) && a.is_finite(), "{lo} {hi}: {a} {z}");
            assert!((a, z) == full_turn() || (a <= lo && hi <= z), "{lo} {hi}: {a} {z}");
        }
    }
    #[test]
    fn rv_metres() {
        for rad in [1e-6, 1e-3, 1.0, 1e3, 1e6] {
            let s = Surface::Cylinder { frame: geom::Frame::new(origin(), Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0)), Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0))), radius: geom::Radius::fixture(iv0(rad), geom_core::Tol::witness()) };
            let mut most = 0.0;
            for k in 0..400 { let w = 10f64.powf(-18.0 + k as f64 * 0.05); if JointEnd::of(&s, vertex(1), ((1.0, 1.0 + w), (0.5, 0.5)), band()).is_some() { most = w; } }
            println!("RVM radius {rad:e}: widest angle conceded {most:e} = {:e} m of eps {:e}", most * rad, band().zero());
        }
    }
    #[test]
    fn rv_slot() {
        for (lab, gap) in [("0.05", 0.05), ("1e-3", 1e-3), ("1e-6", 1e-6)] {
            // face below .5+gap/2 and above .5+gap; the upper line enclosed [.5,.5+gap]
            let pts = [(0.0, 0.0), (1.0, 0.0), (1.0, 0.5 + gap / 2.0), (0.3, 0.5 + gap / 2.0), (0.3, 0.5 + gap), (1.0, 0.5 + gap), (1.0, 1.0), (0.0, 1.0)];
            let f = fz_new(&pts, &mut |x, a| if a == Axis::V && x == 0.5 + gap { Interval::from_bounds(0.5, 0.5 + gap) } else { iv0(x) }, 0.0);
            let cell = ((0.5, 0.75), (0.25, 0.5));
            let la = Local { edges: vec![4], vertices: vec![] };
            let s = cylinder();
            let p = Piece { face: face(1), surface: &s, whole: false, boundary: &f.b, u: cell.0, v: cell.1, local: &la, toward: None, ball: Ball::holding(origin(), origin()) };
            println!("RVV gap {lab}: {}", match present_chart(&p, &[], &[], band()) { Ok(Presentation::Vacuous) => "Vacuous".to_string(), Ok(Presentation::Of(p)) => format!("Of {:?} {:?}", p.x, p.y), Err(e) => format!("{e:?}"), _ => "other".to_string() });
        }
    }

    /// The slot's cell with the walls its own ball reads, and the slot no wider than a joint.
    #[test]
    fn rv_slot_joint() {
        for low in [1.2e-9, 1.5e-9, 2e-9, 3e-9] {
            for wide in [1e-9, 3e-9, 6e-9, 1.2e-8, 1e-7, 1e-3] {
                let up = 3.9e-9;
                let pts = [(0.0, 0.0), (1.0, 0.0), (1.0, 0.5 + low), (0.3, 0.5 + low), (0.3, 0.5 + up), (1.0, 0.5 + up), (1.0, 1.0), (0.0, 1.0)];
                let f = fz_new(&pts, &mut |x, a| if a == Axis::V && x == 0.5 + up { Interval::from_bounds(0.5, 0.5 + up) } else { iv0(x) }, 0.0);
                let s = cylinder();
                for (what, cell) in [("square", ((0.6, 0.6 + wide), (0.5 - wide, 0.5)))] {
                    let held = s.eval(Interval::from_bounds(cell.0.0, cell.0.1), Interval::from_bounds(cell.1.0, cell.1.1));
                    let ball = chart_ball(&s, cell.0, cell.1);
                    let _ = held;
                    let mut la = Local::of(&f.b, ball, band());
                    if !la.edges.contains(&4) { la.edges.push(4); }
                    let p = Piece { face: face(1), surface: &s, whole: false, boundary: &f.b, u: cell.0, v: cell.1, local: &la, toward: None, ball };
                    println!("RVW slot from {low:e} to {up:e}, {what} cell {wide:e}: walls {:?} {}", la.edges, match present_chart(&p, &[], &[], band()) { Ok(Presentation::Vacuous) => "Vacuous".to_string(), Ok(Presentation::Of(p)) => format!("Of {:?} {:?}", p.x, p.y), Err(e) => format!("{e:?}"), _ => "other".to_string() });
                }
            }
        }
    }
    /// **An edge whose end may lie in the cell is not read, and a line across a slot drops
    /// what is behind it.** The face is `v > 0` but for the slot `1/2 < u < 9/10`, `v < 3/10`.
    /// `V = (1/2, 0)` is enclosed `0..w` in `v`. The plane meets the face at `V` and along
    /// `v = rise (1/2 - u)` from there to the face's side `u = 0`, in its interior.
    /// The two cells hold the whole face.
    #[test]
    fn rv_perhaps() {
        for (w, rise) in [(0.0, 0.015), (0.017, 0.03), (1e-3, 1.5e-3), (1e-5, 1.5e-5), (1e-6, 1.5e-6), (1e-7, 1.5e-7), (2e-8, 3e-8), (1e-8, 1.5e-8), (5e-9, 9e-9), (3.9e-9, 7e-9), (3.9e-9, 5e-9), (1.9e-9, 3.5e-9), (3.9e-9, 1e-2), (3.9e-9, 1e-3)] {
            let pts = [(0.0, 0.0), (0.5, 0.0), (0.5, 0.3), (0.9, 0.3), (0.9, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
            for all in [false, true] {
                let mut f = fz_new(&pts, &mut |x, a| if a == Axis::V && x == 0.0 { Interval::from_bounds(0.0, w) } else { iv0(x) }, 0.0);
                if !all {
                    // the line across the slot is another edge's, stored exact
                    f = fz_keep(&pts, w);
                }
                for cell in [((0.0, 1.0), (0.0, w)), ((0.0, 0.5), (w, 0.3)), ((0.5, 0.9), (w, 0.3)), ((0.9, 1.0), (w, 0.3)), ((0.0, 1.0), (0.3, 1.0))] {
                    if cell.1.0 >= cell.1.1 { continue; }
                    let got = fz_ask_on(&f, cell, rv_lean((0.5, 0.0), rise), &[], Some(1), 0.0);
                    println!("RVX all {all} w {w:e} deepest {:e} {cell:?}: ran {} {}", rise * 0.5f64.sin(), got.1, format!("{:?}", got.0).chars().take(60).collect::<String>());
                }
            }
        }
    }
    fn fz_keep(pts: &[(f64, f64)], w: f64) -> Fz {
        let mut n = 0;
        // the first two vertices' line is wide, the other two's exact
        fz_new(pts, &mut |x, a| if a == Axis::V && x == 0.0 { n += 1; if [1, 2, 5].contains(&n) { Interval::from_bounds(0.0, w) } else { iv0(x) } } else { iv0(x) }, 0.0)
    }
    fn enc_by<'x>(of: &'x [(Axis, f64, (f64, f64))]) -> impl FnMut(f64, Axis) -> Interval + 'x {
        move |x, a| of.iter().find(|o| o.0 == a && o.1 == x).map_or(iv0(x), |o| Interval::from_bounds(o.2.0, o.2.1))
    }
    /// **An edge shorter than its ends' enclosures.** Each true face crosses the plane
    /// `v = 1/2` in its interior, beside the short edge, inside the cell.
    #[test]
    fn rv_short() {
        let e = 1e-9;
        for (lab, below, above) in [("exact", 0.0, 0.0), ("[-1e-9,+2e-9]", e, 2.0 * e), ("[-1e-9,0]", e, 0.0), ("[-1e-12,+1e-12]", 1e-12, 1e-12), ("[-1e-15,+1e-15]", 1e-15, 1e-15)] {
            for scale in [1.0, 1e-3, 1e-6, 1e-7] {
                // across_vertex: the reflex corner L = .39 and the split vertex V = .45
                let at = |x: f64| 0.4 + (x - 0.4) * scale;
                let pts = [(0.0, 0.2), (at(0.39), 0.2), (at(0.39), 0.5), (at(0.45), 0.5), (1.0, 0.5), (1.0, 1.0), (0.0, 1.0)];
                let v = (Axis::V, 0.5, (0.5 - below, 0.5 + above));
                let of = [v, (Axis::U, at(0.39), (at(0.25), at(0.4))), (Axis::U, at(0.45), (at(0.3), at(0.6)))];
                let f = fz_new(&pts, &mut enc_by(&of), 0.0);
                let cell = ((at(0.3), at(0.6)), (0.5 - below, 0.5 + 0.2 * scale));
                let got = fz_ask_on(&f, cell, rv_plane(Axis::V, 0.5), &[2, 3], None, 0.0);
                println!("RVA across_vertex v {lab} scale {scale:e}: ran {} {:?}", got.1, got.0);
                // past_corner: the convex corner P = .35, the reflex corner Q = .4
                let pts = [(at(0.35), 0.5), (at(0.42), 0.5), (at(0.42), 0.2), (1.0, 0.2), (1.0, 1.0), (at(0.35), 1.0)];
                let of = [v, (Axis::U, at(0.35), (at(0.3), at(0.6))), (Axis::U, at(0.42), (at(0.35), at(0.7)))];
                let f = fz_new(&pts, &mut enc_by(&of), 0.0);
                let got = fz_ask_on(&f, cell, rv_plane(Axis::V, 0.5), &[0], None, 0.0);
                println!("RVB past_corner v {lab} scale {scale:e}: ran {} {:?}", got.1, got.0);
            }
        }
    }
    /// **What a [`ThinLine`] hides.** The face is above `v = 1/2`, its line enclosed
    /// `[1/2, 1/2 + w]`; the plane leaves the shared vertex `(0, 1/2)` up into the face, at
    /// `rise` a radian, and so stays in the enclosure all along the cell.
    #[test]
    fn rv_thin() {
        for w in [0.0, 1.9e-9, 3.9e-9, 4.1e-9, 1e-3] {
            for rise in [1.5e-9, 3.5e-9] {
                let pts = [(0.0, 0.5), (1.0, 0.5), (1.0, 1.0), (0.0, 1.0)];
                let f = fz_new(&pts, &mut enc_by(&[(Axis::V, 0.5, (0.5, 0.5 + w))]), 0.0);
                for cell in [((0.0, 0.9), (0.25, 0.5 + w)), ((0.0, 0.9), (0.5, 0.5 + w)), ((0.0, 0.9), (0.5, 0.75))] {
                    if cell.1.0 >= cell.1.1 { continue; }
                    let got = fz_ask_on(&f, cell, rv_lean((0.0, 0.5), -rise), &[], Some(0), 0.0);
                    println!("RVH w {w:e} rise {rise:e} v {:?}: ran {} {:?}", cell.1, got.1, got.0);
                }
            }
        }
    }
    /// Faces with a vertex inside a line, close to a corner or not, and a plane through a run
    /// of a line, or leaning through a vertex. The rest is [`rv_fuzz`]'s.
    #[test]
    fn rv_fuzz2() {
        let mut st: u64 = std::env::var("RVSEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let total: usize = std::env::var("RVN").ok().and_then(|s| s.parse().ok()).unwrap_or(20000);
        let mut r = move || { st ^= st << 13; st ^= st >> 7; st ^= st << 17; (st >> 11) as f64 / (1u64 << 53) as f64 };
        let shapes: [&[(f64, f64)]; 5] = [
            &[(0.0, 0.2), (0.39, 0.2), (0.39, 0.5), (0.42, 0.5), (1.0, 0.5), (1.0, 1.0), (0.0, 1.0)],
            &[(0.35, 0.5), (0.4, 0.5), (0.4, 0.2), (1.0, 0.2), (1.0, 1.0), (0.35, 1.0)],
            &[(0.0, 0.0), (0.5, 0.0), (0.53, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            &[(0.0, 0.0), (0.5, 0.0), (0.5, 0.3), (0.54, 0.3), (0.54, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.5), (0.6, 0.5), (0.6, 0.53), (0.55, 0.53), (0.55, 1.0), (0.0, 1.0)],
        ];
        let (mut asked, mut cert, mut crossing) = (0, 0, 0);
        let mut bad: BTreeMap<String, (usize, String)> = BTreeMap::new();
        let widths = [0.0, 0.0, 1e-15, 1e-12, 1e-9, 3e-9, 2e-7, 0.03, 0.06, 0.12];
        for _ in 0..total {
            let si = (r() * 5.0) as usize;
            let pts = shapes[si];
            let n = pts.len();
            let turn = if r() < 0.2 { [1.0, -1.0, 3.0][(r() * 3.0) as usize] } else { 0.0 };
            // one axis may be narrow all over while the other is wide
            let narrow = (r() * 3.0) as usize;
            let f = fz_new(pts, &mut |x, a| {
                let k = if narrow == a.index() { (r() * 6.0) as usize } else { (r() * 10.0) as usize };
                let w = widths[k];
                let t = [0.0, 1.0, 0.5, r()][(r() * 4.0) as usize];
                Interval::from_bounds(x - w * t, x + w * (1.0 - t))
            }, turn);
            let mut pick = |k: usize| {
                let one = |r: &mut dyn FnMut() -> f64| {
                    let i = (r() * n as f64) as usize;
                    let (t, e) = (if k == 0 { pts[i].0 } else { pts[i].1 }, f.enc[i][k]);
                    match (r() * 6.0) as usize {
                        0 => t, 1 => certified_lo(e), 2 => certified_hi(e),
                        3 => certified_lo(e) + (certified_hi(e) - certified_lo(e)) * r(),
                        4 => t + (r() - 0.5) * 0.2,
                        _ => (r() * 1.2 * 16.0).round() / 16.0,
                    }
                };
                let (a, b) = (one(&mut r), one(&mut r));
                if a < b { (a, b) } else { (b, a) }
            };
            let cell = (pick(0), pick(1));
            if cell.0.1 - cell.0.0 <= 0.0 || cell.1.1 - cell.1.0 <= 0.0 { continue; }
            let e = (r() * n as f64) as usize;
            let (p, q) = (pts[e], pts[(e + 1) % n]);
            let held = if p.0 == q.0 { Axis::U } else { Axis::V };
            let level = if held == Axis::U { p.0 } else { p.1 };
            let (ran, got, x, what) = if r() < 0.6 {
                let mut run = vec![e];
                let next = pts[(e + 2) % n];
                if (if held == Axis::U { next.0 } else { next.1 }) == level { run.push((e + 1) % n); }
                let (got, ran) = fz_ask_on(&f, cell, rv_plane(held, level), &run, None, turn);
                (ran, got, fz_cross(&f, cell, held, level), format!("run {}", run.len()))
            } else {
                let slope = [0.0, 0.3, -0.3, 3.0, -3.0, 30.0][(r() * 6.0) as usize];
                let (got, ran) = fz_ask_on(&f, cell, rv_lean(p, slope), &[], Some(e), turn);
                let mut hit = None;
                for k in 1..2000 {
                    let u = cell.0.0 + (cell.0.1 - cell.0.0) * f64::from(k) / 2000.0;
                    let v = p.1 - slope * (u - p.0).sin();
                    let deep = (-1..=1).all(|i| (-1..=1).all(|j| fz_in(pts, (u + 1e-8 * f64::from(i), v + 1e-8 * f64::from(j)))));
                    if deep && (u - p.0).abs().max((v - p.1).abs()) > 1e-6 && cell.1.0 <= v && v <= cell.1.1 {
                        hit = Some((u, v, cell.1.0 + 1e-9 < v && v < cell.1.1 - 1e-9));
                        break;
                    }
                }
                (ran, got, hit, format!("lean {slope}"))
            };
            if !ran { continue; }
            asked += 1;
            let certd = matches!(got, Outcome::Certified { .. });
            cert += usize::from(certd);
            crossing += usize::from(x.is_some());
            if std::env::var("RVD").is_ok() { println!("D {asked} {} {}", u8::from(certd), u8::from(x.is_some())); }
            if certd && let Some((m0, m1, strict)) = x {
                let k = format!("shape {si} {what} strict {strict}");
                let d = format!("cell {cell:?} e {e} turn {turn} at {m0} {m1} enc {:?}", f.enc.iter().map(|e| [(certified_lo(e[0]), certified_hi(e[0])), (certified_lo(e[1]), certified_hi(e[1]))]).collect::<Vec<_>>());
                let ent = bad.entry(k).or_insert((0, d.clone()));
                ent.0 += 1;
                if ent.1.len() > d.len() { ent.1 = d; }
            }
        }
        println!("RVG asked {asked} certified {cert} crossing {crossing}");
        for (k, (n, d)) in &bad { println!("BAD {n} {k}\n   {d}"); }
    }
