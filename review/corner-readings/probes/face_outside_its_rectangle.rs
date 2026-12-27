// Paste into `mod presentation_rows` of crates/topo/src/injective.rs, before `mod closed_line_rows`.
    /// **Is every point of the face in a cell in the rectangle it is presented
    /// by?** Random rectilinear faces on a cylinder (up to five by five grid
    /// cells, holes and slots among them), each edge's line and each joint's own
    /// extra reading enclosed at random about its value, joints as the lift
    /// holds them (one enclosure for both uses: the crossing line's, hulled with
    /// the edge's own end). Cells end mostly at a bound of some enclosure, their
    /// edges by the ball. The arrangement of the values cut at the cell and the
    /// rectangle is asked rectangle by rectangle, but within `4ε` of a corner.
    /// `ZS` seed, `ZN` draws, `ZX=0` no end wider than the line it meets,
    /// `ZJ=1` no enclosure wider than a joint's.
    #[test]
    fn zz_superset() {
        let var = |k: &str, d: u64| std::env::var(k).map_or(d, |x| x.parse().unwrap());
        let (n, seed, extra, joint) = (var("ZN", 20000), var("ZS", 1), var("ZX", 1), var("ZJ", 0));
        let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut r = move || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s >> 11) as f64 / (1u64 << 53) as f64 };
        // `ZNEAR=1`: some edges in reach are shared, on a stream of its own.
        let near_on = var("ZNEAR", 0);
        let mut s2 = seed.wrapping_mul(0xD134_2543_DE82_EF95) | 1;
        let mut r2 = move || { s2 ^= s2 << 13; s2 ^= s2 >> 7; s2 ^= s2 << 17; (s2 >> 11) as f64 / (1u64 << 53) as f64 };
        let eps = band().zero();
        let surf = cylinder();
        let (mut vac, mut of, mut refused, mut bad, mut badvac, mut full) = (0, 0, 0, 0, 0, 0);
        let mut shown = 0;
        'case: for case in 0..n {
            const G: usize = 5;
            let g = 2 + (r() * 4.0) as usize;
            let mut mask = [[false; G]; G];
            let fill = 0.5 + 0.45 * r();
            for row in mask.iter_mut().take(g) { for c in row.iter_mut().take(g) { *c = r() < fill; } }
            let on = |m: &[[bool; G]; G], i: isize, j: isize| i >= 0 && j >= 0 && (i as usize) < g && (j as usize) < g && m[i as usize][j as usize];
            // one component, no bowtie
            let Some(first) = (0..g * g).find(|&k| mask[k / g][k % g]) else { continue };
            let mut comp = [[false; G]; G];
            let mut todo = vec![(first / g, first % g)];
            while let Some((i, j)) = todo.pop() {
                if comp[i][j] { continue; }
                comp[i][j] = true;
                for (di, dj) in [(0isize, 1isize), (1, 0), (0, -1), (-1, 0)] {
                    let (a, b) = (i as isize + di, j as isize + dj);
                    if on(&mask, a, b) { todo.push((a as usize, b as usize)); }
                }
            }
            let gi = g as isize;
            for i in 0..=gi { for j in 0..=gi {
                let q = [on(&comp, i - 1, j - 1), on(&comp, i, j - 1), on(&comp, i, j), on(&comp, i - 1, j)];
                if q[0] == q[2] && q[1] == q[3] && q[0] != q[1] { continue 'case; }
            } }
            let steps = [0.25, 0.25, 0.1, 0.02, 1e-3, 30.0 * eps, 6.0 * eps];
            let start = [0.0, 0.0, 5.6, 6.1, -0.3][(r() * 5.0) as usize];
            let axis = |at: f64, r: &mut dyn FnMut() -> f64| { let mut v = vec![at]; for _ in 0..g { let l = *v.last().unwrap(); v.push(l + steps[(r() * steps.len() as f64) as usize]); } v };
            let xs = axis(start, &mut r);
            let ys = axis(0.0, &mut r);
            let ws = [0.0, 1e-13, 0.3 * eps, 1.5 * eps, 3.0 * eps, 5.0 * eps, 1e-6, 1e-3, 0.02, 0.1];
            let nw = if joint == 1 { 4 } else { ws.len() };
            let about = |x: f64, p: f64, r: &mut dyn FnMut() -> f64| {
                if r() > p { return iv0(x); }
                let w = ws[(r() * nw as f64) as usize];
                match (r() * 3.0) as usize { 0 => Interval::from_bounds(x - w, x), 1 => Interval::from_bounds(x, x + w), _ => Interval::from_bounds(x - 0.5 * w, x + 0.5 * w) }
            };
            // directed unit steps with the face on the left, then maximal edges
            let mut next: BTreeMap<(isize, isize), (isize, isize)> = BTreeMap::new();
            for i in 0..gi { for j in 0..gi { if on(&comp, i, j) {
                if !on(&comp, i, j - 1) { next.insert((i, j), (i + 1, j)); }
                if !on(&comp, i + 1, j) { next.insert((i + 1, j), (i + 1, j + 1)); }
                if !on(&comp, i, j + 1) { next.insert((i + 1, j + 1), (i, j + 1)); }
                if !on(&comp, i - 1, j) { next.insert((i, j + 1), (i, j)); }
            } } }
            let mut b = staircase(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
            b.edges.clear();
            let mut corners: Vec<(f64, f64)> = vec![];
            let mut key = 1u64;
            let (mut ex, mut ey) = ((f64::MAX, f64::MIN), (f64::MAX, f64::MIN));
            while let Some((&p0, _)) = next.iter().next() {
                let mut ring = vec![p0];
                let mut at = next.remove(&p0).unwrap();
                while at != p0 { ring.push(at); at = next.remove(&at).unwrap(); }
                let k = ring.len();
                let turns_here = |i: usize| { let (a, c, d) = (ring[(i + k - 1) % k], ring[i], ring[(i + 1) % k]); (c.0 - a.0, c.1 - a.1) != (d.0 - c.0, d.1 - c.1) };
                let pts: Vec<(isize, isize)> = (0..k).filter(|&i| turns_here(i)).map(|i| ring[i]).collect();
                let k = pts.len();
                let val = |p: (isize, isize)| (xs[p.0 as usize], ys[p.1 as usize]);
                let held: Vec<bool> = (0..k).map(|i| pts[i].0 == pts[(i + 1) % k].0).collect();
                let lines: Vec<Interval> = (0..k).map(|i| { let v = val(pts[i]); about(if held[i] { v.0 } else { v.1 }, 0.35, &mut r) }).collect();
                let hull = |a: Interval, c: Interval| Interval::from_bounds(certified_lo(a).min(certified_lo(c)), certified_hi(a).max(certified_hi(c)));
                let joints: Vec<(Interval, Interval)> = (0..k).map(|i| {
                    let (before, after) = (lines[(i + k - 1) % k], lines[i]);
                    let v = val(pts[i]);
                    let (lx, ly) = if held[i] { (after, before) } else { (before, after) };
                    if extra == 0 { return (lx, ly); }
                    (hull(lx, about(v.0, 0.3, &mut r)), hull(ly, about(v.1, 0.3, &mut r)))
                }).collect();
                for i in 0..k {
                    let j = (i + 1) % k;
                    let (p, q) = (joints[i], joints[j]);
                    let mut e = rim(key + i as u64, [key + i as u64, key + j as u64], if held[i] { Axis::U } else { Axis::V }, 0.0, (0.0, 0.0), (0.0, 0.0));
                    e.uses[0].iso.as_mut().unwrap().at = lines[i];
                    let (s0, s1) = if held[i] { (p.1, q.1) } else { (p.0, q.0) };
                    let (v0, v1) = (val(pts[i]), val(pts[j]));
                    let fwd = if held[i] { v0.1 < v1.1 } else { v0.0 < v1.0 };
                    let (lo, hi) = if fwd { (s0, s1) } else { (s1, s0) };
                    if certified_hi(lo) >= certified_lo(hi) { continue 'case; }
                    let c = if held[i] { Curve3::line(surf.eval(lines[i], iv0(0.0)), geom_core::UnitVec3::exact_z()) } else { Curve3::circle(Point3::new(iv0(0.0), iv0(0.0), lines[i]), Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0)), geom_core::Size::fixture(iv0(1.0)), Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0))) };
                    e.arc = Some(RunEdge::new(c, (lo, hi)));
                    let im = [Point2::new(p.0, p.1), Point2::new(q.0, q.1)];
                    e.uses[0].image = Some(im);
                    if !fwd { e.ends.swap(0, 1); e.uses[0].image = Some([im[1], im[0]]); e.uses[0].plus = false; }
                    b.edges.push(e);
                    b.vertices.insert(vertex(key + i as u64), surf.eval(p.0, p.1));
                    corners.push(v0);
                    for x in [certified_lo(p.0), certified_hi(p.0)] { ex = (ex.0.min(x), ex.1.max(x)); }
                    for y in [certified_lo(p.1), certified_hi(p.1)] { ey = (ey.0.min(y), ey.1.max(y)); }
                }
                key += k as u64;
            }
            b.extent = Some([ex, ey]);
            // what a cell may end at
            let mut at = [xs[..=g].to_vec(), ys[..=g].to_vec()];
            for e in &b.edges { let u = &e.uses[0]; let iso = u.iso.unwrap(); let k = iso.held.index(); at[k].extend([certified_lo(iso.at), certified_hi(iso.at)]); for p in u.image.unwrap() { at[0].extend([certified_lo(p.x), certified_hi(p.x)]); at[1].extend([certified_lo(p.y), certified_hi(p.y)]); } }
            let b = b.with_tier_3_read();
            for _ in 0..12 {
                let mut pick = |k: usize| { let one = |r: &mut dyn FnMut() -> f64| { let x = at[k][(r() * at[k].len() as f64) as usize]; if r() < 0.7 { x } else { x + (r() - 0.5) * [2.0 * eps, 1e-6, 1e-3, 0.1][(r() * 4.0) as usize] } }; let (a, c) = (one(&mut r), one(&mut r)); (a.min(c), a.max(c)) };
                let (cx, cy) = (pick(0), pick(1));
                if cx.1 - cx.0 < 1e-12 || cy.1 - cy.0 < 1e-12 { continue; }
                let ball = chart_ball(&surf, cx, cy);
                let local: Vec<usize> = (0..b.edges.len()).filter(|&i| !ball.clear_of_edge(b.edges[i].arc.as_ref().unwrap(), StopError::Band, band())).collect();
                // What the pair shares, in half the draws: some of the edges in reach, with their ends.
                let shared: Vec<usize> = if near_on == 1 && r2() < 0.5 { local.iter().copied().filter(|_| r2() < 0.5).collect() } else { vec![] };
                let nv: Vec<VertexKey> = shared.iter().flat_map(|&i| b.edges[i].ends).collect();
                let got = presented_near(&surf, &b, &local, (&shared, &nv), (cx, cy), read);
                let rect = match got { Read::Vacuous => { vac += 1; None } Read::Of(x, y) => { of += 1; Some((x, y)) } _ => { refused += 1; continue; } };
                let cut = |v: &[f64], c: (f64, f64), q: Option<(f64, f64)>| { let mut a: Vec<f64> = v.iter().copied().chain(q.into_iter().flat_map(|q| [q.0, q.1])).filter(|&x| c.0 < x && x < c.1).chain([c.0, c.1]).collect(); a.sort_by(f64::total_cmp); a };
                let (ax, ay) = (cut(&xs, cx, rect.map(|q| q.0)), cut(&ys, cy, rect.map(|q| q.1)));
                let inside = |v: &[f64], x: f64| (0..g).find(|&i| v[i] < x && x < v[i + 1]);
                let mut lost: Option<(f64, f64, f64)> = None;
                for w in ax.windows(2) { for h in ay.windows(2) {
                    if w[1] - w[0] < 1e-13 || h[1] - h[0] < 1e-13 { continue; }
                    let (x, y) = (0.5 * (w[0] + w[1]), 0.5 * (h[0] + h[1]));
                    let (Some(i), Some(j)) = (inside(&xs, x), inside(&ys, y)) else { continue };
                    if !comp[i][j] { continue; }
                    if rect.is_some_and(|(p, q)| p.0 < x && x < p.1 && q.0 < y && y < q.1) { continue; }
                    // the farthest point of what is lost from every corner
                    let far = [(w[0], h[0]), (w[0], h[1]), (w[1], h[0]), (w[1], h[1]), (x, y)].iter().map(|p| corners.iter().map(|c| (p.0 - c.0).hypot(p.1 - c.1)).fold(f64::MAX, f64::min)).fold(0.0, f64::max);
                    if far > 6.0 * eps && lost.is_none_or(|l| l.2 < far) { lost = Some((w[1] - w[0], h[1] - h[0], far)); }
                } }
                if let Some((dx, dy, far)) = lost {
                    bad += 1; badvac += i32::from(rect.is_none());
                    if dx.min(dy) > 6.0 * eps { full += 1; }
                    if shown < 12 { shown += 1; println!("ZSUP case {case} {got:?} cell {cx:?} x {cy:?}: lost {dx:.3e} by {dy:.3e}, {far:.3e} from a corner; edges {local:?} of {}", b.edges.len()); }
                }
            }
        }
        println!("ZSUP seed {seed} n {n} extra {extra} joint {joint}: vacuous {vac} presented {of} refused {refused}; LOST {bad} (vacuous {badvac}; wider than 6 eps both ways {full})");
    }

