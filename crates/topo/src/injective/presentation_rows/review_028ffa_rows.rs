//! Reviewer probes: random chart arcs meeting at a straight angle (or a
//! cusp) on every periodic chart, the presented rectangle held against the
//! boundary's own polyline on all its copies. Shares no code with the
//! reading: own de Boor, own crossing count.
#![allow(clippy::all, clippy::pedantic, clippy::print_stderr)]
use super::*;
use core::f64::consts::{FRAC_PI_2, PI};

type P = (f64, f64);

fn bs(p: &[P], t: f64) -> P {
    let n = p.len();
    let m = n - 2;
    let mut kv = vec![0.0; 3];
    kv.extend((1..m).map(|i| i as f64 / m as f64));
    kv.extend([1.0; 3]);
    let k = ((t * m as f64).floor() as usize).min(m - 1) + 2;
    let mut d: Vec<P> = (0..3).map(|j| p[j + k - 2]).collect();
    for r in 1..3 {
        for j in (r..3).rev() {
            let i = j + k - 2;
            let a = (t - kv[i]) / (kv[i + 3 - r] - kv[i]);
            d[j] = (
                (1.0 - a) * d[j - 1].0 + a * d[j].0,
                (1.0 - a) * d[j - 1].1 + a * d[j].1,
            );
        }
    }
    d[2]
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum S {
    Cyl,
    Cone,
    Sphere,
    Torus,
}

fn surf(s: S) -> Surface<Interval> {
    match s {
        S::Cyl => cylinder(),
        S::Sphere => unit_sphere(),
        S::Torus => ring(2.0),
        S::Cone => Surface::Cone {
            frame: geom::Frame::new(origin(), ez(), ex()),
            half_angle: geom::HalfAngle::fixture(iv0(0.5)),
        },
    }
}

struct Net {
    /// From the vertex outward, on the vertex's lift.
    pts: Vec<P>,
    /// Stored lift.
    lift: P,
    /// Stored from the vertex (start) or into it (finish).
    from: bool,
}

/// `net[0]` read (key 10), `net[1]` other; the loop comes along net[k_in]
/// into the vertex.
fn boundary(s: &Surface<Interval>, nets: &[Net; 2], in0: bool, shut: bool) -> Boundary {
    let mut vs = BTreeMap::new();
    let on = |p: P| s.point_eval(p.0, p.1);
    vs.insert(vertex(1), on(nets[0].pts[0]));
    let rims = (0..2)
        .map(|i| {
            let n = &nets[i];
            let mut p: Vec<P> = n
                .pts
                .iter()
                .map(|q| (q.0 + n.lift.0 * TURN, q.1 + n.lift.1 * TURN))
                .collect();
            let far = vertex(if shut { 2 } else { 2 + i as u64 });
            vs.insert(far, on(*n.pts.last().unwrap()));
            let mut ends = [vertex(1), far];
            if !n.from {
                p.reverse();
                ends.reverse();
            }
            let (row, _) = general_net(&p, (0.0, 1.0));
            let mut r = harmonic_rim(
                10 + i as u64,
                [1, 2],
                harmonic([0.0; 2], 1.0, (0.0, 0.0, 0.0)),
                (0.0, 1.0),
            );
            r.ends = ends;
            r.uses[0].curve = ChartCurve::of(row, (0.0, 1.0), false);
            let comes_in = (i == 0) == in0;
            // Stored into the vertex and the loop comes in: along.
            r.uses[0].plus = !n.from == comes_in;
            r
        })
        .collect();
    Boundary {
        closes: false,
        unmet: None,
        loops: [None; 2],
        corners: Vec::new(),
        sense: geom_brep::FaceSense::ALONG,
        edges: rims,
        vertices: vs,
        extent: None,
        outer: None,
        facts: None,
    }
    .with_runs()
    .with_vertex_runs(&[vertex(1)])
}

fn polyline(n: &Net, along_loop: bool) -> Vec<P> {
    const N: usize = 1500;
    let mut q: Vec<P> = (0..=N).map(|i| bs(&n.pts, i as f64 / N as f64)).collect();
    // `along_loop`: leaves the vertex.
    if !along_loop {
        q.reverse();
    }
    q
}

#[test]
fn review_runs_against_the_polyline() {
    let seed: u64 = std::env::var("REVIEW_SEED")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(1);
    let count: usize = std::env::var("REVIEW_N")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(400);
    let mut rng = test_utils::fuzz::pinned("review_028ffa", seed);
    // The columns near a whole turn: long monotone arcs, cells along them.
    let long = std::env::var("REVIEW_LONG").is_ok();
    let mut stats: BTreeMap<String, usize> = BTreeMap::new();
    let mut bad = 0;
    for case in 0..count {
        let kind = if long {
            [S::Cyl, S::Torus][rng.below(2)]
        } else {
            [S::Cyl, S::Cone, S::Sphere, S::Torus, S::Torus][rng.below(5)]
        };
        let s = surf(kind);
        let per = [true, kind == S::Torus];
        let mut to = |a: f64, b: f64| rng.range(a, b);
        let v: P = match kind {
            S::Sphere => (to(-3.0, 3.0), to(-1.5, 1.5)),
            S::Cone => (to(-3.0, 3.0), to(0.05, 2.0)),
            _ => (to(-3.0, 3.0), to(-3.0, 3.0)),
        };
        let mono = long || to(0.0, 1.0) < 0.65;
        let swap = kind == S::Torus && to(0.0, 1.0) < 0.5;
        let th = to(0.0, TURN);
        let cusp = to(0.0, 1.0) < 0.12;
        let slope = to(-1.0, 1.0) * if to(0.0, 1.0) < 0.5 { 0.3 } else { 4.0 };
        let slope = if long {
            to(0.1, 0.9) * if kind == S::Cyl { 3.0 } else { 1.0 }
        } else {
            slope
        };
        let shut = to(0.0, 1.0) < 0.25;
        let mk = |sg: f64, to: &mut dyn FnMut(f64, f64) -> f64, end: Option<P>| -> Vec<P> {
            let n = 4 + (to(0.0, 4.0) as usize);
            let mut p = vec![v];
            if mono {
                let len = if long {
                    to(2.5, 6.27)
                } else if to(0.0, 1.0) < 0.5 {
                    to(0.05, 2.0)
                } else {
                    to(2.0, 6.27)
                };
                let h = len / (n - 1) as f64;
                p.push((v.0 + sg * h, v.1 + sg * h * slope));
                for i in 2..n {
                    let x = sg * h * i as f64;
                    p.push((
                        v.0 + x,
                        v.1 + x * slope + to(-0.6, 0.6) * h * if long { 0.2 } else { 1.0 },
                    ));
                }
            } else {
                let l = to(0.05, 1.5);
                p.push((v.0 + sg * l * th.cos(), v.1 + sg * l * th.sin()));
                for _ in 2..n {
                    let q = *p.last().unwrap();
                    p.push((q.0 + to(-3.0, 3.0), q.1 + to(-3.0, 3.0)));
                }
            }
            if let Some(e) = end {
                // Close on the first arc's far end, on some lift.
                let q = *p.last().unwrap();
                let near = |a: f64, b: f64, per: bool| {
                    if per {
                        a + ((b - a) / TURN).round() * TURN
                    } else {
                        a
                    }
                };
                *p.last_mut().unwrap() = (near(e.0, q.0, per[0]), near(e.1, q.1, per[1]));
            }
            if mono && swap {
                p = p
                    .iter()
                    .map(|q| (v.0 + q.1 - v.1, v.1 + q.0 - v.0))
                    .collect();
            }
            p
        };
        let a = mk(1.0, &mut to, None);
        let end = shut.then(|| {
            let e = *a.last().unwrap();
            if mono && swap {
                (v.0 + e.1 - v.1, v.1 + e.0 - v.0)
            } else {
                e
            }
        });
        let b = mk(if cusp { 1.0 } else { -1.0 }, &mut to, end);
        let far = |p: &Vec<P>| {
            let q = p[p.len() - 1];
            let d = |x: f64, per: bool| {
                if per {
                    x - (x / TURN).round() * TURN
                } else {
                    x
                }
            };
            d(q.0 - v.0, per[0]).abs().max(d(q.1 - v.1, per[1]).abs())
        };
        if far(&a) < 1e-2 || far(&b) < 1e-2 {
            continue;
        }
        let out = |p: &P| match kind {
            S::Sphere => p.1.abs() > FRAC_PI_2 - 1e-6,
            S::Cone => p.1 < 1e-6,
            _ => false,
        };
        let mut lift = || {
            (
                to(-1.49, 1.49).round(),
                if per[1] { to(-1.49, 1.49).round() } else { 0.0 },
            )
        };
        let (la, lb) = (lift(), lift());
        let nets = [
            Net {
                pts: a,
                lift: la,
                from: to(0.0, 1.0) < 0.5,
            },
            Net {
                pts: b,
                lift: lb,
                from: to(0.0, 1.0) < 0.5,
            },
        ];
        let lines0 = [polyline(&nets[0], true), polyline(&nets[1], true)];
        if lines0.iter().flatten().any(|p| out(p)) {
            continue;
        }
        let in0 = to(0.0, 1.0) < 0.5;
        let b = boundary(&s, &nets, in0, shut);
        // Claim 3: the reach against the dense extent.
        let mut under = true;
        for i in 0..2 {
            let ext = |f: fn(&P) -> f64| {
                let (l, h) = lines0[i]
                    .iter()
                    .map(f)
                    .fold((9e9f64, -9e9f64), |a, x| (a.0.min(x), a.1.max(x)));
                h - l
            };
            let w = [ext(|p| p.0), ext(|p| p.1)];
            let true_under = (0..2).all(|k| !per[k] || w[k] < TURN);
            let read = reaches_under_a_turn(&s, &b.edges[i], band());
            under &= read;
            if read && !true_under {
                bad += 1;
                eprintln!("REACH case {case} {kind:?} edge {i}: {w:?}");
            }
            if !read && true_under {
                *stats
                    .entry("reach refused under a turn".into())
                    .or_default() += 1;
            }
        }
        let c = Corner {
            vertex: vertex(1),
            read: 0,
            other: 1,
            on: OnShared::Both,
            lens: false,
        };
        let reading = reading_in(&s, &b, false, c, band()).is_some();
        *stats
            .entry(format!(
                "{kind:?} cusp {cusp} under {under} reading {reading}"
            ))
            .or_default() += 1;
        for _ in 0..6 {
            let big = to(0.0, 1.0);
            let half = |to: &mut dyn FnMut(f64, f64) -> f64| {
                if big < 0.4 {
                    to(0.001, 0.05)
                } else if big < 0.75 {
                    to(0.05, 1.0)
                } else {
                    to(1.0, 3.3)
                }
            };
            let (hu, hv) = (
                half(&mut to),
                half(&mut to) * if to(0.0, 1.0) < 0.5 { 0.1 } else { 1.0 },
            );
            let (hu, hv) = if long {
                let w = to(1.2, 3.3);
                let t = w * slope * to(0.3, 1.0);
                if swap { (t, w) } else { (w, t) }
            } else {
                (hu, hv)
            };
            let k = lift_of(&mut to, per);
            let m = (
                v.0 + to(-0.95, 0.95) * hu + k.0 * TURN,
                v.1 + to(-0.95, 0.95) * hv + k.1 * TURN,
            );
            let mut cell = ((m.0 - hu, m.0 + hu), (m.1 - hv, m.1 + hv));
            match kind {
                S::Sphere => cell.1 = (cell.1.0.max(-FRAC_PI_2), cell.1.1.min(FRAC_PI_2)),
                S::Cone => cell.1.0 = cell.1.0.max(0.0),
                _ => {}
            }
            let mut local = Local::of(&b, chart_ball(&s, cell.0, cell.1), band());
            local.edges = vec![0, 1];
            if !local.vertices.contains(&vertex(1)) {
                local.vertices.push(vertex(1));
            }
            let piece = about_the_seam(&s, &b, &local, 1, cell);
            let Ok(got) = seam_read(&piece) else { continue };
            *stats
                .entry(format!("{kind:?} presented, run {}", got.run.is_some()))
                .or_default() += 1;
            if hu.max(hv) > 1.0 {
                *stats
                    .entry(format!("{kind:?} presented, cell over 2 rad"))
                    .or_default() += 1;
            }
            let columns_u = matches!(got.side, Side::YLo | Side::YHi);
            let (col, hgt) = if columns_u {
                (got.x, got.y)
            } else {
                (got.y, got.x)
            };
            let mut why = Vec::new();
            for (ax, (r, own)) in [(got.x, cell.0), (got.y, cell.1)].into_iter().enumerate() {
                if r.0 > own.0 || r.1 < own.1 {
                    why.push(format!("cell off R on {ax}"));
                }
                if per[ax] && r.1 - r.0 >= TURN {
                    why.push(format!("R a turn on {ax}"));
                }
            }
            if per[usize::from(!columns_u)] && col.1 - col.0 > 5.0 {
                *stats.entry("columns over 5 rad".into()).or_default() += 1;
            }
            match kind {
                S::Sphere if got.y.0 <= -FRAC_PI_2 || got.y.1 >= FRAC_PI_2 => {
                    why.push("pole".into())
                }
                S::Cone if got.y.0 <= 0.0 => why.push("apex".into()),
                _ => {}
            }
            // The loop: into V along one, out along the other.
            let lines = [polyline(&nets[0], !in0), polyline(&nets[1], in0)];
            for j in 0..40 {
                let a = col.0 + (col.1 - col.0) * (j as f64 + 0.437) / 40.0;
                let mut hits: Vec<(f64, bool)> = Vec::new();
                for l in &lines {
                    let (cl, hl): (fn(&P) -> f64, fn(&P) -> f64) = if columns_u {
                        (|p| p.0, |p| p.1)
                    } else {
                        (|p| p.1, |p| p.0)
                    };
                    let pc = per[usize::from(!columns_u)];
                    let ph = per[usize::from(columns_u)];
                    for kc in if pc { -4..=4 } else { 0..=0 } {
                        for w in l.windows(2) {
                            let (x0, x1) =
                                (cl(&w[0]) + kc as f64 * TURN, cl(&w[1]) + kc as f64 * TURN);
                            if (x0 <= a) == (x1 <= a) {
                                continue;
                            }
                            let f = (a - x0) / (x1 - x0);
                            let h0 = hl(&w[0]) + f * (hl(&w[1]) - hl(&w[0]));
                            for kh in if ph { -4..=4 } else { 0..=0 } {
                                let h = h0 + kh as f64 * TURN;
                                if hgt.0 <= h && h <= hgt.1 {
                                    hits.push((h, x1 > x0));
                                }
                            }
                        }
                    }
                }
                if hits.len() != 1 {
                    why.push(format!("column {a}: {} crossings {hits:?}", hits.len()));
                    break;
                }
                // Left of +u is +v; left of +v is -u.
                let above = if columns_u { hits[0].1 } else { !hits[0].1 };
                let said = matches!(got.side, Side::YLo | Side::XLo);
                if above != said {
                    why.push(format!("side: face above {above}, read {:?}", got.side));
                    break;
                }
            }
            if !why.is_empty() {
                bad += 1;
                if bad < 12 {
                    eprintln!(
                        "BAD case {case} {kind:?} cusp {cusp} shut {shut} V {v:?} cell {cell:?} got {got:?}\n   {why:?}\n   {:?}\n   {:?}",
                        nets[0].pts, nets[1].pts
                    );
                }
            }
        }
    }
    eprintln!("STATS seed {seed} bad {bad} {stats:#?}");
    assert_eq!(bad, 0);
}

fn lift_of(to: &mut dyn FnMut(f64, f64) -> f64, per: [bool; 2]) -> P {
    (
        to(-1.49, 1.49).round(),
        if per[1] { to(-1.49, 1.49).round() } else { 0.0 },
    )
}

/// Claim 3 on projected rows: circles of a sphere, a torus-free check of
/// the reach against the azimuth unwrapped off the points in space.
#[test]
fn review_reach_of_a_spheres_circles() {
    let mut rng = test_utils::fuzz::pinned("review_reach", 7);
    let s = unit_sphere();
    let (mut n, mut wide, mut none, mut worst) = (0, 0, 0, 0.0f64);
    for _ in 0..600 {
        let (lat, az) = (rng.range(-1.5, 1.5), rng.range(-3.1, 3.1));
        let n0 = Vec3::new(lat.cos() * az.cos(), lat.cos() * az.sin(), lat.sin());
        let d = rng.range(-0.95, 0.95);
        let r = (1.0 - d * d).sqrt();
        let x = Vec3::new(-az.sin(), az.cos(), 0.0);
        let y = n0.cross(x);
        let up = |w: Vec3<f64>| w.map(iv0);
        let c = Curve3::circle(
            Point3::origin() + up(n0 * d),
            up(n0),
            geom_core::Size::fixture(iv0(r)),
            up(x),
        );
        let (t0, l) = (rng.range(-3.0, 3.0), rng.range(0.1, 6.28));
        let Ok(row) = geom_brep::chart_pcurve_over(&c, iv0(t0), iv0(t0 + l), &s, band()) else {
            none += 1;
            continue;
        };
        let Some(curve) = ChartCurve::of(row, (t0, t0 + l), false) else {
            none += 1;
            continue;
        };
        let rim = Rim {
            stated: None,
            key: edge(1),
            arc: Some((c, (iv0(t0), iv0(t0 + l)))),
            ends: [vertex(1), vertex(2)],
            uses: vec![Use {
                plus: true,
                image: None,
                iso: None,
                curve: Some(curve),
            }],
            ..Rim::bare()
        };
        let read = reaches_under_a_turn(&s, &rim, band());
        let (mut lo, mut hi, mut u, mut last) = (0.0f64, 0.0f64, 0.0f64, None::<f64>);
        for i in 0..=20000 {
            let t = t0 + l * i as f64 / 20000.0;
            let p = n0 * d + x * (r * t.cos()) + y * (r * t.sin());
            let a = p.y.atan2(p.x);
            if let Some(b) = last {
                let e = a - b;
                u += e - (e / TURN).round() * TURN;
            }
            last = Some(a);
            lo = lo.min(u);
            hi = hi.max(u);
        }
        n += 1;
        if read {
            assert!(hi - lo < TURN, "read under a turn, is {}", hi - lo);
        }
        if !read && hi - lo < TURN {
            wide += 1;
            worst = worst.max(TURN - (hi - lo));
        }
    }
    eprintln!(
        "REACH circles {n}, unread {none}, refused though under {wide}, widest shortfall {worst}"
    );
}

/// Claim 8: the longest second arc still read, against a whole turn.
#[test]
fn review_arcs_of_nearly_a_turn() {
    let s = cylinder();
    let (carrier, _) = seam_section(true, None).edges[1].arc.clone().unwrap();
    for pad in [0.0, 1e-12, 1e-9, 1e-6] {
        let read = |short: f64| {
            let mut b = seam_section(
                true,
                Some((
                    carrier.clone(),
                    (PI + FRAC_PI_2 - (TURN - short), PI + FRAC_PI_2),
                )),
            );
            let (c, (t0, t1)) = b.edges[1].arc.clone().unwrap();
            let w = |t: Interval| Interval::from_bounds(t.lo() - pad, t.hi() + pad);
            b.edges[1].arc = Some((c, (w(t0), w(t1))));
            seam_corner(&s, &b).is_some()
        };
        let e = (0..15)
            .map(|k| 10f64.powi(-k))
            .filter(|&x| read(x))
            .fold(9.0, f64::min);
        eprintln!("NEARLY cylinder pad {pad}: read down to {e} short of a turn");
    }
    let t = ring(2.0);
    let c = Corner {
        vertex: vertex(1),
        read: 0,
        other: 1,
        on: OnShared::Both,
        lens: false,
    };
    let read = |short: f64| {
        let a = 1.0 - (TURN - short);
        let b = walls_corner(wall_rim(2, [3, 1], (a, 1.0), true), on_ring(g(a), a));
        reading_in(&t, &b, false, c, band()).is_some()
    };
    let e = (0..15)
        .map(|k| 10f64.powi(-k))
        .filter(|&x| read(x))
        .fold(9.0, f64::min);
    eprintln!("NEARLY torus: read down to {e} short of a turn");
}

/// The section of the unit sphere and a rod about `z` of radius `r` at
/// `(c, 0)`, as a cubic Hermite spline over the rod's azimuth, `phi`.
fn section_arc(c: f64, r: f64, (p0, p1): P) -> Curve3<Interval> {
    const N: usize = 160;
    let h = (p1 - p0) / N as f64;
    let at_ = |p: f64| {
        let (s, k) = p.sin_cos();
        let z = (1.0 - c * c - r * r - 2.0 * c * r * k).sqrt();
        (
            Vec3::new(c + r * k, r * s, z),
            Vec3::new(-r * s, r * k, c * r * s / z),
        )
    };
    let mut kv = vec![p0; 4];
    let mut pts = Vec::new();
    for i in 0..=N {
        let p = p0 + h * i as f64;
        let (x, d) = at_(p);
        if i > 0 {
            pts.push(Point3::origin() + (x - d * (h / 3.0)));
        }
        if i == 0 || i == N {
            pts.push(Point3::origin() + x);
        } else {
            kv.extend([p; 2]);
        }
        if i < N {
            pts.push(Point3::origin() + (x + d * (h / 3.0)));
        }
    }
    // Interior points between two inner controls are implied by the double knots.
    kv.extend([p1; 4]);
    let n = pts.len();
    let net = geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped(kv, 3).expect("knots"),
        pts,
        vec![1.0; n],
    )
    .expect("net");
    Curve3::Nurbs(std::sync::Arc::new(net)).fixture_at(geom_core::lift::Embed)
}

/// **Two shared section splines, cut in two at a vertex, on a sphere and a
/// rod** (claims 5, 7 and 11): which pairs of pieces are certified, against
/// the truth read off the two implicits. `lower` pieces run on past the
/// section's other branch at `-z`, where the two faces cross.
#[test]
fn review_a_sphere_and_a_rod_sharing_two_section_splines() {
    let (r, reach) = (0.5, 0.9);
    let (mut wrong, mut sides, mut met) = (0, 0, 0);
    let gaps = std::env::var("REVIEW_GAP")
        .ok()
        .and_then(|x| x.parse().ok())
        .map_or(vec![0.05], |g: f64| vec![g]);
    for gap in gaps {
        // (c + r)² = 1 − gap²: the branches stand at ±gap at azimuth 0.
        let c = (1.0f64 - gap * gap).sqrt() - r;
        for (v0, pole) in [
            (0.0, None),
            (0.2, None),
            (0.0, Some(0.02)),
            (0.2, Some(0.004)),
        ] {
            // The ball's chart: about `z`, or its pole `pole` off the vertex.
            let (e1, e2, e3) = match pole {
                None => (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()),
                Some(a) => {
                    let p = arc0(c, r, v0);
                    let t = Vec3::new(0.3, 0.8, 0.52);
                    let t = t - p * t.dot(p);
                    let t = t * (1.0 / t.norm());
                    let e3: Vec3<f64> = p * f64::cos(a) + t * f64::sin(a);
                    let x = p.cross(e3);
                    let e1 = x * (1.0 / x.norm());
                    (e1, e3.cross(e1), e3)
                }
            };
            let ball = Surface::Sphere {
                frame: geom::Frame::new(origin(), e3.map(iv0), e1.map(iv0)),
                radius: geom::Radius::fixture(iv0(1.0), geom_core::Tol::witness()),
            };
            let rod = Surface::Cylinder {
                frame: geom::Frame::new(Point3::new(iv0(c), iv0(0.0), iv0(0.0)), ez(), ex()),
                radius: geom::Radius::fixture(iv0(r), geom_core::Tol::witness()),
            };
            let arcs = [
                section_arc(c, r, (v0, v0 + reach)),
                section_arc(c, r, (v0 - reach, v0)),
            ];
            let spans = [(v0, v0 + reach), (v0 - reach, v0)];
            let make = |s: &Surface<Interval>, plus: bool| -> Boundary {
                let rims: Vec<Rim> = (0..2)
                    .map(|i| {
                        let (a, b) = spans[i];
                        let row = geom_brep::chart_pcurve_over(&arcs[i], iv0(a), iv0(b), s, band())
                            .expect("row");
                        Rim {
                            stated: None,
                            key: edge(10 + i as u64),
                            arc: Some((arcs[i].clone(), (iv0(a), iv0(b)))),
                            ends: if i == 0 {
                                [vertex(1), vertex(2)]
                            } else {
                                [vertex(3), vertex(1)]
                            },
                            uses: vec![Use {
                                plus,
                                image: None,
                                iso: None,
                                curve: ChartCurve::of(row, spans[i], false),
                            }],
                            ..Rim::bare()
                        }
                    })
                    .collect();
                Boundary {
                    closes: false,
                    unmet: None,
                    loops: [None; 2],
                    corners: Vec::new(),
                    sense: geom_brep::FaceSense::ALONG,
                    vertices: BTreeMap::from([
                        (vertex(1), arcs[0].eval(iv0(v0))),
                        (vertex(2), arcs[0].eval(iv0(v0 + reach))),
                        (vertex(3), arcs[1].eval(iv0(v0 - reach))),
                    ]),
                    edges: rims,
                    extent: None,
                    outer: None,
                    facts: None,
                }
                .with_runs()
                .with_vertex_runs(&[vertex(1)])
            };
            let p = arcs[0].eval(iv0(v0));
            let (x, y, z) = (mid(p.x), mid(p.y), mid(p.z));
            let q = Vec3::new(x, y, z);
            let on_ball = (q.dot(e2).atan2(q.dot(e1)), q.dot(e3).asin());
            let on_rod = (v0, z);
            for (h, down) in [
                (1.2 * gap, 1.0),
                (0.3 * gap, 1.0),
                (0.03 * gap, 1.0),
                (0.15 * gap, 14.5),
                (0.4 * gap, 5.6),
                (0.8 * gap, 2.9),
            ] {
                if h * down > 0.7 || h * down <= 2.0 * z && down > 1.0 && pole.is_some() {
                    continue;
                }
                let mut line = String::new();
                for (up_ball, up_rod) in
                    [(true, true), (true, false), (false, true), (false, false)]
                {
                    let (ba, bb) = (make(&ball, up_ball), make(&rod, up_rod));
                    let cell = |(u, v): P, s: f64| {
                        ((u - h * s, u + 0.9 * h * s), (v - h * down, v + 0.8 * h))
                    };
                    let (mut ca, cb) = (cell(on_ball, 1.0), cell(on_rod, 2.0));
                    ca.1 = (ca.1.0.max(-FRAC_PI_2), ca.1.1.min(FRAC_PI_2));
                    let loc = |s: &Surface<Interval>, b: &Boundary, c: (P, P)| {
                        let mut l = Local::of(b, chart_ball(s, c.0, c.1), band());
                        l.edges = vec![0, 1];
                        if !l.vertices.contains(&vertex(1)) {
                            l.vertices.push(vertex(1));
                        }
                        l
                    };
                    let (la, lb) = (loc(&ball, &ba, ca), loc(&rod, &bb, cb));
                    let a = about_the_seam(&ball, &ba, &la, 1, ca);
                    let b = about_the_seam(&rod, &bb, &lb, 2, cb);
                    let near = Near {
                        edges: vec![(0, 0), (1, 1)],
                        vertices: vec![vertex(1)],
                    };
                    let (ra, rb) = (seam_read(&a), seam_read(&b));
                    // The sides, off the implicits: the ball's piece above the
                    // curve is inside the rod; the rod's piece above is outside the ball.
                    for (got, up, sphere) in [(&ra, up_ball, true), (&rb, up_rod, false)] {
                        if let Ok(g) = got {
                            assert!(g.run.is_some() && g.past.is_none());
                            // Each line of `R` across the run: its low end off the
                            // face and its high end on it where the side is a low one.
                            for i in 0..9 {
                                let f = (i as f64 + 0.5) / 9.0;
                                let lo_side = matches!(g.side, Side::YLo | Side::XLo);
                                for hi in [false, true] {
                                    let (u, v) = if matches!(g.side, Side::YLo | Side::YHi) {
                                        (
                                            g.x.0 + (g.x.1 - g.x.0) * f,
                                            if hi { g.y.1 } else { g.y.0 },
                                        )
                                    } else {
                                        (
                                            if hi { g.x.1 } else { g.x.0 },
                                            g.y.0 + (g.y.1 - g.y.0) * f,
                                        )
                                    };
                                    let (above, off) = if sphere {
                                        let q = e1 * (v.cos() * u.cos())
                                            + e2 * (v.cos() * u.sin())
                                            + e3 * v.sin();
                                        let d = ((q.x - c).powi(2) + q.y * q.y).sqrt() - r;
                                        (q.z > 0.0 && d < 0.0, d.abs())
                                    } else {
                                        let (px, py) = (c + r * u.cos(), r * u.sin());
                                        let d = px * px + py * py + v * v - 1.0;
                                        (v > 0.0 && d > 0.0, d.abs())
                                    };
                                    if off < 1e-8 {
                                        continue;
                                    }
                                    sides += 1;
                                    assert_eq!(
                                        above == up,
                                        hi == lo_side,
                                        "gap {gap} v0 {v0} h {h} sphere {sphere} up {up}: {g:?} at ({u}, {v})"
                                    );
                                }
                            }
                        }
                    }
                    let got = certify_pair(&a, &b, &near, band());
                    let yes = matches!(got, Outcome::Certified { .. });
                    // Both lower and both cells reach the other branch: they cross there.
                    let low = |s: bool| if s { ca.1.0.sin() } else { cb.1.0 };
                    let cross = pole.is_none()
                        && !up_ball
                        && !up_rod
                        && low(true) < -z.abs()
                        && low(false) < -z.abs();
                    if yes && cross {
                        wrong += 1;
                    }
                    if cross && ra.is_ok() && rb.is_ok() {
                        met += 1;
                    }
                    line += &format!(
                        " {}{}:{}{}{}",
                        if up_ball { 'u' } else { 'l' },
                        if up_rod { 'u' } else { 'l' },
                        if ra.is_ok() && rb.is_ok() { "P" } else { "-" },
                        if yes { "C" } else { "." },
                        if cross { "X" } else { "" }
                    );
                }
                eprintln!(
                    "SECTION gap {gap} v0 {v0} pole {pole:?} h/gap {:.2} down {down}:{line}",
                    h / gap
                );
            }
        }
    }
    eprintln!("SECTION sides checked {sides}, crossing pairs presented {met}, certified {wrong}");
    assert_eq!(wrong, 0, "a crossing pair certified");
}

fn arc0(c: f64, r: f64, p: f64) -> Vec3<f64> {
    Vec3::new(
        c + r * p.cos(),
        r * p.sin(),
        (1.0 - c * c - r * r - 2.0 * c * r * p.cos()).sqrt(),
    )
}

/// Where a copy a turn on is what `apart` is for: a torus's run rising
/// 3.5 of `v` over the cell's columns, and the first arc coming round the
/// ring to the same columns at `v = -2.6`, nearest the cell there and
/// missing `R`, its copy a turn up inside it.
#[test]
fn review_a_strand_whose_copy_a_turn_on_is_in_r() {
    let s = surf(S::Torus);
    for flip in [1.0, -1.0] {
        let f = |p: &[P]| -> Vec<P> { p.iter().map(|q| (q.0, flip * q.1)).collect() };
        let nets = [
            Net {
                pts: f(&[
                    (0.0, 0.0),
                    (-0.1, -0.7),
                    (-0.6, -1.0),
                    (-2.0, -2.0),
                    (-4.0, -3.0),
                    (-5.6, -3.0),
                    (-6.25, -3.0),
                ]),
                lift: (0.0, 0.0),
                from: false,
            },
            Net {
                pts: f(&[(0.0, 0.0), (0.1, 0.7), (0.3, 2.1), (0.6, 4.2), (0.9, 4.4)]),
                lift: (0.0, 0.0),
                from: true,
            },
        ];
        let b = boundary(&s, &nets, true, false);
        for hi in [0.05, 0.5] {
            let cell = ((-0.05, hi), (-0.1, 0.1));
            let mut local = Local::of(&b, chart_ball(&s, cell.0, cell.1), band());
            local.edges = vec![0, 1];
            if !local.vertices.contains(&vertex(1)) {
                local.vertices.push(vertex(1));
            }
            let got = seam_read(&about_the_seam(&s, &b, &local, 1, cell));
            eprintln!("STRAND flip {flip} hi {hi}: {got:?}");
            // The strand's copy stands at `|v| = TURN - 3` over the columns.
            let strand = flip * (TURN - 3.0);
            assert!(
                !got.is_ok_and(|g| g.y.0 < strand && strand < g.y.1),
                "the strand is in R"
            );
        }
    }
}

/// An arc that ends at the sphere's pole, run on at its other end `V`: a
/// circle through `V` and the pole, beside another tangent to it at `V`.
#[test]
fn review_an_arc_ending_at_the_pole() {
    let s = unit_sphere();
    let up = |w: Vec3<f64>| w.map(iv0);
    let p = Vec3::new(0.6f64.cos(), 0.0, 0.6f64.sin());
    let pole = Vec3::unit_z();
    // The circle through V and the pole in the plane tilted `k` off the meridian.
    let (mut read, mut sides) = (0, 0);
    for k in [0.3, 0.8] {
        let d = pole - p;
        let n1 = {
            let m = Vec3::new(0.0, 1.0, 0.0);
            let w = d.cross(m) * (1.0 / d.norm());
            m * f64::cos(k) + w * f64::sin(k)
        };
        let t = n1.cross(p) * (1.0 / n1.cross(p).norm());
        // A second plane holding `t`.
        let a = t.cross(p);
        let n2 = {
            let w = a * f64::cos(0.4) + p * f64::sin(0.4);
            w * (1.0 / w.norm())
        };
        let arc = |n: Vec3<f64>, len: f64, ends: geom_brep::SingularEnds| {
            let c = n * n.dot(p);
            let r = (p - c).norm();
            let k3 = Curve3::circle(
                Point3::origin() + up(c),
                up(n),
                geom_core::Size::fixture(iv0(r)),
                up((p - c) * (1.0 / r)),
            );
            let (a, b) = if len > 0.0 { (0.0, len) } else { (len, 0.0) };
            let row = geom_brep::chart_pcurve_over_ends(&k3, iv0(a), iv0(b), ends, &s, band());
            (
                k3,
                (a, b),
                row.ok().and_then(|r| ChartCurve::of(r, (a, b), false)),
            )
        };
        // The pole's parameter on the first circle, the way that gets there.
        let c = n1 * n1.dot(p);
        let (x, y) = (p - c, n1.cross(p - c));
        let q = pole - c;
        let ang = q.dot(y).atan2(q.dot(x));
        for ang in [ang, if ang > 0.0 { ang - TURN } else { ang + TURN }] {
            let e = arc(
                n1,
                ang,
                geom_brep::SingularEnds {
                    start: ang < 0.0,
                    end: ang > 0.0,
                },
            );
            // The other tangent at V, leaving the other way.
            let same = n2.cross(p).dot(n1.cross(p)) > 0.0;
            let o = arc(
                n2,
                if same == (ang > 0.0) { -0.7 } else { 0.7 },
                geom_brep::SingularEnds::default(),
            );
            let rim = |i: u64,
                       (k3, sp, cu): &(Curve3<Interval>, P, Option<ChartCurve>),
                       plus: bool| Rim {
                stated: None,
                key: edge(10 + i),
                arc: Some((k3.clone(), (iv0(sp.0), iv0(sp.1)))),
                ends: if sp.0 == 0.0 {
                    [vertex(1), vertex(2 + i)]
                } else {
                    [vertex(2 + i), vertex(1)]
                },
                uses: vec![Use {
                    plus,
                    image: None,
                    iso: None,
                    curve: cu.clone(),
                }],
                ..Rim::bare()
            };
            // The loop leaves V along the first.
            let far = |a: &(Curve3<Interval>, P, Option<ChartCurve>)| {
                a.0.eval(iv0(if a.1.0 == 0.0 { a.1.1 } else { a.1.0 }))
            };
            let b = Boundary {
                closes: false,
                unmet: None,
                loops: [None; 2],
                corners: Vec::new(),
                sense: geom_brep::FaceSense::ALONG,
                vertices: BTreeMap::from([
                    (vertex(1), Point3::origin() + up(p)),
                    (vertex(2), far(&e)),
                    (vertex(3), far(&o)),
                ]),
                edges: vec![rim(0, &e, ang > 0.0), rim(1, &o, o.1.0 != 0.0)],
                extent: None,
                outer: None,
                facts: None,
            }
            .with_runs()
            .with_vertex_runs(&[vertex(1)]);
            let reach = [0, 1].map(|i| reaches_under_a_turn(&s, &b.edges[i], band()));
            eprintln!(
                "POLE corner {} lean {:?} curves {:?} reads {:?} lies back {}",
                seam_corner(&s, &b).is_some(),
                corner_lean(&s, &b, vertex(1), &b.edges[0], &b.edges[1], band()),
                [0, 1].map(|i| is_curved(&s, &b.edges[i])),
                [0, 1].map(|i| reads_curve(&s, &b.edges[i], band())),
                lies_back(&b.edges[0], &b.edges[1], vertex(1))
            );
            let raw = [&e, &o].map(|x| {
                x.2.as_ref().map(|c| {
                    let t = iv0(0.0);
                    (c.at(t), c.rate(Axis::U, t), c.rate(Axis::V, t))
                })
            });
            eprintln!("POLE raw {raw:?}");
            for (w, hi) in [
                (0.01, 0.01),
                (0.1, 0.1),
                (0.3, FRAC_PI_2 - 0.6),
                (3.0, FRAC_PI_2 - 0.6),
            ] {
                let cell = ((-w, w), (0.6 - 0.01, 0.6 + hi));
                let mut l = Local::of(&b, chart_ball(&s, cell.0, cell.1), band());
                l.edges = vec![0, 1];
                if !l.vertices.contains(&vertex(1)) {
                    l.vertices.push(vertex(1));
                }
                let got = seam_read(&about_the_seam(&s, &b, &l, 1, cell));
                eprintln!("POLE k {k} ang {ang:.3} reach {reach:?} w {w} hi {hi:.3}: {got:?}");
                if let Ok(g) = &got {
                    read += 1;
                    assert!(g.y.1 < FRAC_PI_2);
                    if w > 0.05 {
                        continue;
                    }
                    // Face left of travel: along `dir` with left `r × dir`.
                    let dir = t * if ang > 0.0 { 1.0 } else { -1.0 };
                    let _ = dir;
                    for (u, v, hi) in [(0.0, g.y.0, false), (0.0, g.y.1, true)] {
                        if !matches!(g.side, Side::YLo | Side::YHi) {
                            continue;
                        }
                        let q = Vec3::new(v.cos() * u.cos(), v.cos() * u.sin(), v.sin());
                        let left = p.cross(n1.cross(p - c) * if ang > 0.0 { 1.0 } else { -1.0 });
                        sides += 1;
                        assert_eq!(
                            (q - p).dot(left) > 0.0,
                            hi == matches!(g.side, Side::YLo),
                            "{g:?}"
                        );
                    }
                }
            }
        }
    }
    eprintln!("POLE read {read} sides {sides}");
}
