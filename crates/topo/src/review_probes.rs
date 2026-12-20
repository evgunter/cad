// REVIEW PROBES for PR 9654 (collapsed-side certificate). Included into
// `injective::presentation_rows::review_probes`. Not for merging as is.

type Rect = ((f64, f64), (f64, f64));

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
    fn pick(&mut self, n: usize) -> usize {
        (((self.next() + 1.0) * 0.5 * n as f64) as usize).min(n - 1)
    }
}

/// A net collapsing `u = 0` to the origin (vertex 3): `rows[a][b]`,
/// `a` across the side (degree `rows.len() - 1`, one span; `rows[0]` is
/// ignored and written as the origin), `b` along it at degree `q`, uniform
/// clamped knots. `wide` widens every point off the side to an interval
/// of that half-width. `high` mirrors it onto `u = 1`.
fn gen_net(rows: &[Vec<[f64; 3]>], q: usize, wide: f64, high: bool) -> (Surface<Interval>, Boundary) {
    let d = rows.len() - 1;
    let n = rows[1].len();
    let tip = pt3(0.0, 0.0, 0.0);
    let w = |x: f64| {
        if wide > 0.0 {
            Interval::from_bounds(x - wide, x + wide)
        } else {
            iv0(x)
        }
    };
    let breaks: Vec<f64> = (0..=n - q).map(|k| k as f64 / (n - q) as f64).collect();
    let mut control = Vec::new();
    for a in 0..=d {
        let a = if high { d - a } else { a };
        for b in 0..n {
            control.push(if a == 0 {
                tip
            } else {
                let p = rows[a][b];
                Point3::new(w(p[0]), w(p[1]), w(p[2]))
            });
        }
    }
    let far = |b: usize| {
        let p = rows[d][b];
        Point3::new(w(p[0]), w(p[1]), w(p[2]))
    };
    let (us, uf) = if high { (1.0, 0.0) } else { (0.0, 1.0) };
    let corners = if high {
        [((0.0, 0.0), 1), ((1.0, 0.0), 3), ((1.0, 1.0), 3), ((0.0, 1.0), 2)]
    } else {
        [((0.0, 0.0), 3), ((1.0, 0.0), 1), ((1.0, 1.0), 2), ((0.0, 1.0), 3)]
    };
    let _ = (us, uf);
    net_face_of_degree(
        [d, q],
        [&[0.0, 1.0][..], &breaks[..]],
        Interval::from_f64,
        control,
        &corners,
        &[(1, far(0)), (2, far(n - 1)), (3, tip)],
        Some([(0.0, 1.0), (0.0, 1.0)]),
        3,
    )
}

fn ev(s: &Surface<Interval>, u: f64, v: f64) -> [f64; 3] {
    let p = s.eval(iv0(u), iv0(v));
    [mid(p.x), mid(p.y), mid(p.z)]
}

fn cell(depth: u32, a: usize, k: usize, high: bool) -> Rect {
    let h = 0.5f64.powi(depth as i32);
    let u = (a as f64 * h, (a + 1) as f64 * h);
    let u = if high { (1.0 - u.1, 1.0 - u.0) } else { u };
    (u, (k as f64 * h, (k + 1) as f64 * h))
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Möller–Trumbore, strictly inside the segment and the triangle.
fn seg_tri(p: [f64; 3], q: [f64; 3], a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> bool {
    let (d, e1, e2) = (sub(q, p), sub(b, a), sub(c, a));
    let h = cross3(d, e2);
    let det = dot3(e1, h);
    let scale = dot3(e1, e1).sqrt() * dot3(e2, e2).sqrt() * dot3(d, d).sqrt();
    if det.abs() <= 1e-9 * scale || scale == 0.0 {
        return false;
    }
    let s = sub(p, a);
    let u = dot3(s, h) / det;
    let qv = cross3(s, e1);
    let v = dot3(d, qv) / det;
    let t = dot3(e2, qv) / det;
    let m = 1e-6;
    u > m && v > m && u + v < 1.0 - m && t > m && t < 1.0 - m
}

struct Mesh {
    m: usize,
    pts: Vec<[f64; 3]>,
}
impl Mesh {
    fn of(s: &Surface<Interval>, r: Rect, m: usize) -> Self {
        let mut pts = Vec::new();
        for i in 0..=m {
            for j in 0..=m {
                let u = r.0.0 + (r.0.1 - r.0.0) * i as f64 / m as f64;
                let v = r.1.0 + (r.1.1 - r.1.0) * j as f64 / m as f64;
                pts.push(ev(s, u, v));
            }
        }
        Mesh { m, pts }
    }
    fn id(&self, i: usize, j: usize) -> usize {
        i * (self.m + 1) + j
    }
    fn tris(&self) -> Vec<[usize; 3]> {
        let mut t = Vec::new();
        for i in 0..self.m {
            for j in 0..self.m {
                let (a, b, c, d) = (
                    self.id(i, j),
                    self.id(i + 1, j),
                    self.id(i + 1, j + 1),
                    self.id(i, j + 1),
                );
                t.push([a, b, c]);
                t.push([a, c, d]);
            }
        }
        t
    }
    fn edges(&self) -> Vec<[usize; 2]> {
        let mut e = Vec::new();
        for t in self.tris() {
            e.push([t[0], t[1]]);
            e.push([t[1], t[2]]);
            e.push([t[2], t[0]]);
        }
        e
    }
}

/// Two meshes cross transversally somewhere (an edge of one strictly
/// through a triangle of the other).
fn cross_meshes(a: &Mesh, b: &Mesh) -> bool {
    let go = |a: &Mesh, b: &Mesh| {
        let tb = b.tris();
        a.edges().iter().any(|e| {
            tb.iter().any(|t| {
                seg_tri(a.pts[e[0]], a.pts[e[1]], b.pts[t[0]], b.pts[t[1]], b.pts[t[2]])
            })
        })
    };
    go(a, b) || go(b, a)
}

/// A mesh crosses itself: an edge strictly through a triangle it shares
/// no vertex with.
fn cross_self(a: &Mesh) -> bool {
    let ts = a.tris();
    a.edges().iter().any(|e| {
        ts.iter().any(|t| {
            !t.contains(&e[0])
                && !t.contains(&e[1])
                && seg_tri(a.pts[e[0]], a.pts[e[1]], a.pts[t[0]], a.pts[t[1]], a.pts[t[2]])
        })
    })
}

fn certified(o: &Outcome) -> bool {
    matches!(o, Outcome::Certified { .. })
}

fn tag(o: &Outcome) -> &'static str {
    match o {
        Outcome::Certified { .. } => "CERT",
        Outcome::Refuse(EngineRefusal::CollapsedChart { .. }) => "REFUSE-Collapsed",
        Outcome::Refuse(_) => "REFUSE-other",
        Outcome::Split { .. } => "split",
        #[allow(unreachable_patterns)]
        _ => "other",
    }
}

fn hull_tag(o: &Option<Outcome>) -> &'static str {
    match o {
        None => "none(split)",
        Some(o) => tag(o),
    }
}

/// Every non-meeting pair and every meeting hull of the cells in the
/// first `layers` layers at the side, at `depths`, with their outcomes.
fn walk(
    s: &Surface<Interval>,
    b: &Boundary,
    depths: &[u32],
    layers: usize,
    high: bool,
    mut pair: impl FnMut(Rect, Rect, &Outcome),
    mut hull: impl FnMut(Rect, &Option<Outcome>),
) {
    let mut cells: Vec<Rect> = Vec::new();
    for &d in depths {
        let m = 1usize << d;
        for a in 0..layers.min(m) {
            for k in 0..m {
                cells.push(cell(d, a, k, high));
            }
        }
    }
    for (i, &x) in cells.iter().enumerate() {
        for &y in &cells[i + 1..] {
            if rects_meet(x, y) {
                let h = hull_of(x, y);
                let got = if monotone(s, h.0, h.1) {
                    Some(Outcome::Certified { corner: true })
                } else {
                    monotone_at_collapse(s, b, FaceKey::default(), h, band())
                };
                hull(h, &got);
            } else {
                for (p, q) in [(x, y), (y, x)] {
                    let got = self_pair(s, b, p, q);
                    pair(p, q, &got);
                }
            }
        }
    }
}

/// The planar fan `S = t·(1, slope(r), 0)` (degree 1 across), `slope`
/// the polyline through `slopes`: two cells' images overlap exactly
/// where their slope ranges do.
fn flat_fan(slopes: &[f64], wide: f64, high: bool) -> (Surface<Interval>, Boundary) {
    let far: Vec<[f64; 3]> = slopes.iter().map(|&s| [1.0, s, 0.0]).collect();
    gen_net(&[far.clone(), far], 1, wide, high)
}

fn slope_range(slopes: &[f64], (lo, hi): (f64, f64)) -> (f64, f64) {
    let n = slopes.len() - 1;
    let at = |r: f64| {
        let x = r * n as f64;
        let k = (x.floor() as usize).min(n - 1);
        slopes[k] + (slopes[k + 1] - slopes[k]) * (x - k as f64)
    };
    let mut v = vec![at(lo), at(hi)];
    for k in 0..=n {
        let r = k as f64 / n as f64;
        if lo < r && r < hi {
            v.push(slopes[k]);
        }
    }
    (
        v.iter().copied().fold(f64::INFINITY, f64::min),
        v.iter().copied().fold(f64::NEG_INFINITY, f64::max),
    )
}

/// P1: a flat wall folding back at a small angle. No pair whose slope
/// ranges overlap in more than a point, and no hull whose slope is not
/// monotone, may certify. f64 and widened, low side and high.
#[test]
fn p1_a_flat_fan_folding_back_at_a_small_angle_is_never_certified() {
    let mut report = String::new();
    for alpha in [0.8, 1e-1, 1e-3, 1e-6, 1e-9, 1e-12] {
        for wide in [0.0, 1e-13] {
            for high in [false, true] {
                // up to slope 1 at r = 0.5 (a knot), back by alpha.
                // And a fold off every dyadic line: knots at thirds.
                for slopes in [vec![0.0, 1.0, 1.0 - alpha], vec![0.0, 0.7, 1.0, 1.0 - alpha]] {
                    let (s, b) = flat_fan(&slopes, wide, high);
                    let (mut bad, mut cert, mut asked) = (0, 0, 0);
                    let (mut hbad, mut hcert, mut hasked) = (0, 0, 0);
                    let (mut rp, mut rh) = (String::new(), String::new());
                    walk(
                        &s,
                        &b,
                        &[1, 2, 3, 4],
                        2,
                        high,
                        |x, y, got| {
                            let (a, c) = (slope_range(&slopes, x.1), slope_range(&slopes, y.1));
                            let overlap = a.0.max(c.0) < a.1.min(c.1);
                            asked += 1;
                            cert += usize::from(certified(got));
                            if overlap && certified(got) {
                                bad += 1;
                                rp += &format!(
                                    "FALSE CERT pair alpha={alpha} wide={wide} high={high} {x:?} {y:?}\n"
                                );
                            }
                        },
                        |h, got| {
                            // The hull is one-to-one off the side exactly
                            // where the slope is strictly monotone on it.
                            let n = slopes.len() - 1;
                            let fold_r = (n - 1) as f64 / n as f64;
                            let across = h.1.0 < fold_r && fold_r < h.1.1;
                            hasked += 1;
                            let c = got.as_ref().is_some_and(certified);
                            hcert += usize::from(c);
                            if across && c {
                                hbad += 1;
                                rh += &format!(
                                    "FALSE CERT hull alpha={alpha} wide={wide} high={high} {h:?}\n"
                                );
                            }
                        },
                    );
                    report += &rp;
                    report += &rh;
                    report += &format!(
                        "alpha={alpha:e} wide={wide:e} high={high} n={}: pairs {asked} cert {cert} bad {bad}; hulls {hasked} cert {hcert} bad {hbad}\n",
                        slopes.len()
                    );
                    assert!(cert > 0 && hcert > 0, "not vacuous\n{report}");
                }
            }
        }
    }
    println!("{report}");
    assert!(!report.contains("FALSE CERT"), "{report}");
}

/// P2: random nets, the certificate against a mesh oracle. A certified
/// pair's two meshes must not cross; a certified hull's mesh must not
/// cross itself.
#[test]
fn p2_random_nets_no_certified_pair_crosses() {
    let mut rng = Rng(0x5eed_c0de);
    let (mut nets, mut pairs, mut cert, mut crossed_asked) = (0, 0, 0, 0);
    let (mut hulls, mut hcert) = (0, 0);
    let mut report = String::new();
    let count: usize = std::env::var("REVIEW_NETS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(60);
    for trial in 0..count {
        let d = 1 + rng.pick(3);
        let q = 1 + rng.pick(3);
        let n = q + 1 + rng.pick(4);
        let high = rng.pick(2) == 1;
        let wide = if rng.pick(3) == 0 { 1e-13 } else { 0.0 };
        // Families: 0 wild, 1 a gentle fan plus noise, 2 a fan that wraps.
        let family = rng.pick(3);
        let amp = [1.0, 0.15, 0.3][family];
        let mut rows = vec![vec![[0.0; 3]; n]];
        for a in 1..=d {
            let mut row = Vec::new();
            for bq in 0..n {
                let r = bq as f64 / (n - 1) as f64;
                let base = match family {
                    0 => [0.0, 0.0, 0.0],
                    1 => [a as f64 / d as f64, (r - 0.5) * a as f64 / d as f64, 0.0],
                    _ => {
                        let phi = r * 9.0;
                        let k = a as f64 / d as f64;
                        [k * phi.cos(), k * phi.sin(), 0.4 * k]
                    }
                };
                row.push([
                    base[0] + amp * rng.next(),
                    base[1] + amp * rng.next(),
                    base[2] + amp * rng.next(),
                ]);
            }
            rows.push(row);
        }
        let (s, b) = gen_net(&rows, q, wide, high);
        nets += 1;
        let (mut rp, mut rh) = (String::new(), String::new());
        walk(
            &s,
            &b,
            &[1, 2, 3],
            3,
            high,
            |x, y, got| {
                pairs += 1;
                if certified(got) {
                    cert += 1;
                    let (ma, mb) = (Mesh::of(&s, x, 8), Mesh::of(&s, y, 8));
                    if cross_meshes(&ma, &mb) {
                        rp += &format!(
                            "FALSE CERT pair trial={trial} d={d} q={q} n={n} high={high} wide={wide} {x:?} {y:?}\n"
                        );
                    }
                } else if trial % 6 == 0 {
                    let (ma, mb) = (Mesh::of(&s, x, 6), Mesh::of(&s, y, 6));
                    crossed_asked += usize::from(cross_meshes(&ma, &mb));
                }
            },
            |h, got| {
                hulls += 1;
                if got.as_ref().is_some_and(certified) {
                    hcert += 1;
                    if cross_self(&Mesh::of(&s, h, 10)) {
                        rh += &format!(
                            "FALSE CERT hull trial={trial} d={d} q={q} n={n} high={high} wide={wide} {h:?}\n"
                        );
                    }
                }
            },
        );
        report += &rp;
        report += &rh;
    }
    println!(
        "nets {nets}: pairs {pairs} certified {cert}; uncertified pairs seen crossing (a sixth of the nets) {crossed_asked}; hulls {hulls} certified {hcert}\n{report}"
    );
    assert!(cert > 0 && hcert > 0 && crossed_asked > 0, "not vacuous");
    assert!(report.is_empty(), "{report}");
}

/// P3: named walls, every outcome printed. Each has a true crossing;
/// the pairs holding it are found by the mesh oracle and must not be
/// certified.
#[test]
fn p3_named_crossing_walls() {
    let mut report = String::new();
    let mut walls: Vec<(&str, Vec<Vec<[f64; 3]>>, usize)> = Vec::new();
    // (c) a cone wrapping 1.25 turns about V, its lean varying so the
    // second turn crosses the first.
    {
        let n = 16;
        let fan: Vec<[f64; 3]> = (0..n)
            .map(|k| {
                let phi = k as f64 / (n - 1) as f64 * 2.5 * core::f64::consts::PI;
                let z = 0.5 + 0.25 * (1.7 * phi).sin();
                [phi.cos(), phi.sin(), z]
            })
            .collect();
        walls.push(("wrap 1.25 turns, d=1", vec![fan.clone(), fan.clone()], 1));
        let mid: Vec<[f64; 3]> = fan.iter().map(|p| [0.4 * p[0], 0.4 * p[1], 0.4 * p[2] + 0.1]).collect();
        walls.push(("wrap 1.25 turns, d=2", vec![fan.clone(), mid, fan.clone()], 2));
    }
    // (d) a lune: both u sides collapsed, its halves crossing about
    // mid-height (azimuth folds back at a different lean).
    {
        let az = [0.0, 0.6, 1.2, 0.9, 0.6];
        let lean = [0.2, 0.35, 0.5, 0.65, 0.8];
        let mid: Vec<[f64; 3]> = az
            .iter()
            .zip(lean)
            .map(|(&p, a): (&f64, f64)| [a, p.cos(), p.sin()])
            .collect();
        let pole = vec![[1.0, 0.0, 0.0]; 5];
        walls.push(("lune, halves cross", vec![mid.clone(), mid.clone(), pole.clone()], 1));
        // crossing pushed towards the pole: lean difference large.
        let lean2 = [0.02, 0.03, 0.05, 0.9, 1.4];
        let mid2: Vec<[f64; 3]> = az
            .iter()
            .zip(lean2)
            .map(|(&p, a): (&f64, f64)| [a, p.cos(), p.sin()])
            .collect();
        walls.push(("lune, halves cross near a pole", vec![mid2.clone(), mid2, pole], 1));
    }
    // (b)/(e) a twisted wall: its fan folds at the side at r = 0.3 and the
    // fold runs obliquely into the chart; made non-planar by a small z.
    {
        let s1 = [0.09, -0.21, 0.49];
        let s2 = [0.0, 0.5, 1.0];
        let r1: Vec<[f64; 3]> = s1.iter().map(|&s| [1.0, s, 0.3 * s * s]).collect();
        let r2: Vec<[f64; 3]> = s2.iter().map(|&s| [1.0, s, 0.1]).collect();
        walls.push(("twist: fold from (0, 0.3) obliquely", vec![r1.clone(), r1, r2], 2));
    }
    // a radial fold: the wall turns back toward V along t at about 0.55.
    {
        let fan = vec![[1.0, 0.0, 0.0], [1.0, 0.5, 0.2], [1.0, 1.0, 0.6]];
        let back: Vec<[f64; 3]> = fan.iter().map(|p| [0.2 * p[0], 0.2 * p[1] + 0.05, 0.2 * p[2]]).collect();
        walls.push(("radial fold at t ~ 0.55", vec![fan.clone(), fan, back], 1));
    }
    for (name, rows, q) in walls {
        for wide in [0.0, 1e-13] {
            for high in [false, true] {
                let (s, b) = gen_net(&rows, q, wide, high);
                let (mut asked, mut cert, mut crossing, mut bad) = (0, 0, 0, 0);
                let (mut hasked, mut hcert, mut hcross, mut hbad) = (0, 0, 0, 0);
                let (mut rp, mut rh) = (String::new(), String::new());
                walk(
                    &s,
                    &b,
                    &[1, 2, 3],
                    8,
                    high,
                    |x, y, got| {
                        asked += 1;
                        let c = cross_meshes(&Mesh::of(&s, x, 8), &Mesh::of(&s, y, 8));
                        crossing += usize::from(c);
                        cert += usize::from(certified(got));
                        if c && certified(got) {
                            bad += 1;
                            rp += &format!("FALSE CERT pair {name} {x:?} {y:?}\n");
                        }
                    },
                    |h, got| {
                        hasked += 1;
                        let c = cross_self(&Mesh::of(&s, h, 12));
                        hcross += usize::from(c);
                        let g = got.as_ref().is_some_and(certified);
                        hcert += usize::from(g);
                        if c && g {
                            hbad += 1;
                            rh += &format!("FALSE CERT hull {name} {h:?}\n");
                        }
                    },
                );
                report += &rp;
                report += &rh;
                report += &format!(
                    "{name} wide={wide:e} high={high}: pairs {asked} crossing {crossing} cert {cert} bad {bad}; hulls {hasked} self-crossing {hcross} cert {hcert} bad {hbad}\n"
                );
            }
        }
    }
    println!("{report}");
    assert!(!report.contains("FALSE CERT"), "{report}");
}

/// P4: `S_t` vanishing at one point of the side that is not a cell's
/// middle. What each depth answers for the cells holding that point.
#[test]
fn p4_a_first_order_zero_off_the_middle() {
    let mut report = String::new();
    for (name, zero) in [("r0 = 1/3", 1.0 / 3.0), ("r0 = 1/2", 0.5), ("r0 = 3/8", 0.375)] {
        // row 1 along x through the origin at r = zero; row 2 a fan.
        let r1 = vec![[-zero, 0.0, 0.0], [1.0 - zero, 0.0, 0.0]];
        let r2 = vec![[1.0, -1.0, 0.3], [1.0, 1.0, 0.6]];
        let (s, b) = gen_net(&[r1.clone(), r1, r2], 1, 0.0, false);
        for depth in 2..=7u32 {
            let m = 1usize << depth;
            let k = ((zero * m as f64).floor() as usize).min(m - 1);
            let x = cell(depth, 0, k, false);
            // a pair apart: the cell holding the zero against one two over.
            let y = cell(depth, 0, if k + 2 < m { k + 2 } else { k - 2 }, false);
            let apart = self_pair(&s, &b, x, y);
            let nb = cell(depth, 0, if k + 1 < m { k + 1 } else { k - 1 }, false);
            let h = hull_of(x, nb);
            let meet = monotone_at_collapse(&s, &b, FaceKey::default(), h, band());
            report += &format!(
                "{name} depth {depth}: cell {k} holds the zero; apart -> {}; hull -> {}\n",
                tag(&apart),
                hull_tag(&meet)
            );
            assert!(!certified(&apart), "{report}");
            assert!(!meet.as_ref().is_some_and(certified), "{report}");
        }
    }
    println!("{report}");
}

/// P5: a sheared flat wall whose blown-up chart has both diagonal
/// entries positive everywhere and a determinant that changes sign:
/// `S = (t(1+3r), t(1+3r)(r+Kt), 0)`, so in the frame `c = x`, `e = y`
/// the chart is `(β, γ) = (t(1+3r), r+Kt)`, its Jacobian
/// `[[1+3r, 3t], [K, 1]]`, its determinant `1+3r−3Kt`, zero on the fold
/// `t = (1+3r)/(3K)`. A rectangle holding a point of the fold strictly
/// inside is not one-to-one. Only the determinant can refuse it.
#[test]
fn p5_a_sheared_wall_only_the_determinant_refuses() {
    let k = 20.0;
    let r1 = vec![[0.5, 0.0, 0.0], [1.25, 0.25, 0.0], [2.0, 2.0, 0.0]];
    let r2 = vec![
        [1.0, k, 0.0],
        [2.5, 0.5 + 2.5 * k, 0.0],
        [4.0, 4.0 + 4.0 * k, 0.0],
    ];
    // The net is what the doc says: S at a few points.
    let (s, b) = gen_net(&[r1.clone(), r1.clone(), r2.clone()], 2, 0.0, false);
    for (t, r) in [(0.3, 0.2), (0.7, 0.9), (0.05, 0.5)] {
        let p = ev(&s, t, r);
        let want = [t * (1.0 + 3.0 * r), t * (1.0 + 3.0 * r) * (r + k * t), 0.0];
        assert!(
            (p[0] - want[0]).abs() < 1e-12 && (p[1] - want[1]).abs() < 1e-9,
            "{p:?} {want:?}"
        );
    }
    let mut report = String::new();
    for wide in [0.0, 1e-13] {
        let (s, b2) = gen_net(&[r1.clone(), r1.clone(), r2.clone()], 2, wide, false);
        let (mut asked, mut folded, mut cert, mut bad) = (0, 0, 0, 0);
        for depth in 3..=8u32 {
            let m = 1usize << depth;
            let h = 1.0 / m as f64;
            for kk in 0..m {
                for a in 1..=4usize.min(m) {
                    let rect = ((0.0, a as f64 * h), (kk as f64 * h, (kk + 1) as f64 * h));
                    let fold = (1..8).any(|j| {
                        let r = rect.1.0 + h * j as f64 / 8.0;
                        let tf = (1.0 + 3.0 * r) / (3.0 * k);
                        tf < rect.0.1 * 0.999
                    });
                    let got = monotone_at_collapse(&s, &b2, FaceKey::default(), rect, band());
                    let plain = monotone(&s, rect.0, rect.1);
                    let c = got.as_ref().is_some_and(certified) || plain;
                    asked += 1;
                    folded += usize::from(fold);
                    cert += usize::from(c);
                    if fold && c {
                        bad += 1;
                        if bad <= 5 {
                            report += &format!("FALSE CERT hull wide={wide} depth={depth} {rect:?} plain={plain}\n");
                        }
                    }
                }
            }
        }
        report += &format!("shear wide={wide:e}: hulls {asked} holding the fold {folded} certified {cert} bad {bad}\n");
        assert!(cert > 0 && folded > 0, "not vacuous\n{report}");
    }
    let _ = b;
    println!("{report}");
    assert!(!report.contains("FALSE CERT"), "{report}");
}

/// P6: a flat wall folding back radially: `S = ρ(t)·(1, slope(r), 0)`,
/// `ρ = 2t − 1.8t²`, greatest at `t = 5/9`. A rectangle holding that
/// line strictly inside is not one-to-one; two cells apart along the
/// side are disjoint exactly where their slope ranges are.
#[test]
fn p6_a_flat_wall_folding_back_radially() {
    let slopes = [0.0, 0.5, 1.0];
    let fan: Vec<[f64; 3]> = slopes.iter().map(|&s| [1.0, s, 0.0]).collect();
    let back: Vec<[f64; 3]> = slopes.iter().map(|&s| [0.2, 0.2 * s, 0.0]).collect();
    let mut report = String::new();
    for high in [false, true] {
        let (s, b) = gen_net(&[fan.clone(), fan.clone(), back.clone()], 1, 0.0, high);
        let (mut hasked, mut hfold, mut hcert, mut pcert, mut pasked) = (0, 0, 0, 0, 0);
        walk(
            &s,
            &b,
            &[1, 2, 3, 4],
            16,
            high,
            |x, y, got| {
                pasked += 1;
                let (a, c) = (slope_range(&slopes, x.1), slope_range(&slopes, y.1));
                let overlap = a.0.max(c.0) < a.1.min(c.1);
                // radial ranges, by the distance of t from the side
                let rho = |u: (f64, f64)| {
                    let (t0, t1) = if high { (1.0 - u.1, 1.0 - u.0) } else { u };
                    let f = |t: f64| 2.0 * t - 1.8 * t * t;
                    let mut v = vec![f(t0), f(t1)];
                    if t0 < 5.0 / 9.0 && 5.0 / 9.0 < t1 {
                        v.push(f(5.0 / 9.0));
                    }
                    (
                        v.iter().copied().fold(f64::INFINITY, f64::min),
                        v.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                    )
                };
                let (p, q) = (rho(x.0), rho(y.0));
                let radial = p.0.max(q.0) < p.1.min(q.1);
                pcert += usize::from(certified(got));
                assert!(
                    !(overlap && radial && certified(got)),
                    "FALSE CERT pair high={high} {x:?} {y:?}"
                );
            },
            |h, got| {
                hasked += 1;
                let (t0, t1) = if high { (1.0 - h.0.1, 1.0 - h.0.0) } else { h.0 };
                let fold = t0 < 5.0 / 9.0 && 5.0 / 9.0 < t1;
                hfold += usize::from(fold);
                let c = got.as_ref().is_some_and(certified);
                hcert += usize::from(c);
                assert!(!(fold && c), "FALSE CERT hull high={high} {h:?}");
            },
        );
        report += &format!("radial high={high}: pairs {pasked} cert {pcert}; hulls {hasked} holding the fold {hfold} cert {hcert}\n");
    }
    println!("{report}");
}
