//! Reviewer probes of [`shared_run`] (PR 9827): a closed section drawn
//! in a chart, cut at two vertices into two spline rows, read about
//! vertex 1 in cells of every width, against a side oracle evaluated
//! from the control nets by this file's own de Boor.

use super::*;

/// A closed section `across = f(along)`, `along` the periodic axis the
/// section winds once, cut at `along = 0` (vertex 1) and `along = cut`
/// (vertex 2).
#[derive(Clone, Debug)]
struct Section {
    /// 0 sphere, 1 torus, 2 cylinder.
    kind: u8,
    /// Whether `along` is `u`.
    along_u: bool,
    base: f64,
    amp: [f64; 2],
    phase: [f64; 2],
    cut: f64,
    plus: bool,
    /// Control points per edge.
    n: usize,
}

type Pts = Vec<(f64, f64)>;

impl Section {
    fn surface(&self) -> Surface<Interval> {
        match self.kind {
            0 => unit_sphere(),
            1 => ring(2.0),
            _ => cylinder(),
        }
    }

    fn f(&self, a: f64) -> f64 {
        self.base + self.amp[0] * (a + self.phase[0]).sin() + self.amp[1] * (2.0 * a + self.phase[1]).sin()
    }

    fn df(&self, a: f64) -> f64 {
        self.amp[0] * (a + self.phase[0]).cos() + 2.0 * self.amp[1] * (2.0 * a + self.phase[1]).cos()
    }

    /// Control points `(along, across)` of the edge over `[a0, a1]`, its
    /// first and last legs along the section's tangents there.
    fn control(&self, a0: f64, a1: f64) -> Pts {
        let h = (a1 - a0) / (self.n as f64) * 0.5;
        let mut pts = vec![(a0, self.f(a0)), (a0 + h, self.f(a0) + self.df(a0) * h)];
        let inner = self.n - 4;
        for i in 0..inner {
            let a = a0 + h + (a1 - a0 - 2.0 * h) * ((i + 1) as f64) / ((inner + 1) as f64);
            pts.push((a, self.f(a)));
        }
        pts.push((a1 - h, self.f(a1) - self.df(a1) * h));
        pts.push((a1, self.f(a1)));
        pts
    }

    fn nets(&self) -> [Pts; 2] {
        [self.control(0.0, self.cut), self.control(self.cut, TURN)]
    }

    fn chart(&self, (along, across): (f64, f64)) -> (f64, f64) {
        if self.along_u { (along, across) } else { (across, along) }
    }

    fn point(&self, uv: (f64, f64)) -> Point3<Interval> {
        let (u, v) = uv;
        match self.kind {
            0 => Point3::new(iv0(v.cos() * u.cos()), iv0(v.cos() * u.sin()), iv0(v.sin())),
            1 => {
                let rho = 2.0 + 0.5 * v.cos();
                Point3::new(iv0(rho * u.cos()), iv0(rho * u.sin()), iv0(0.5 * v.sin()))
            }
            _ => Point3::new(iv0(u.cos()), iv0(u.sin()), iv0(v)),
        }
    }

    fn boundary(&self) -> Boundary {
        let nets = self.nets();
        let rim = |n: u64, ends: [u64; 2], pts: &Pts| {
            let chart: Pts = pts.iter().map(|&p| self.chart(p)).collect();
            let (row, _) = general_net(&chart, (0.0, 1.0));
            let mut rim = harmonic_rim(n, ends, harmonic([0.0; 2], 1.0, (0.0, 0.0, 0.0)), (0.0, 1.0));
            rim.uses[0].curve = ChartCurve::of(row, (0.0, 1.0), false);
            rim.uses[0].plus = self.plus;
            rim
        };
        Boundary {
            closes: false,
            unmet: None,
            loops: [None; 2],
            corners: Vec::new(),
            sense: geom_brep::FaceSense::ALONG,
            edges: vec![rim(10, [1, 2], &nets[0]), rim(11, [2, 1], &nets[1])],
            vertices: BTreeMap::from([
                (vertex(1), self.point(self.chart((0.0, self.f(0.0))))),
                (vertex(2), self.point(self.chart((self.cut, self.f(self.cut))))),
            ]),
            extent: None,
            outer: None,
            facts: None,
        }
        .with_runs()
        .with_vertex_runs(&[vertex(1)])
    }
}

/// A clamped uniform quadratic B-spline over `[0, 1]`, as `general_net`
/// knots it, by de Boor.
fn de_boor(pts: &Pts, t: f64) -> (f64, f64) {
    let n = pts.len();
    let spans = n - 2;
    let knot = |i: usize| -> f64 {
        if i < 3 {
            0.0
        } else if i >= n {
            1.0
        } else {
            (i - 2) as f64 / spans as f64
        }
    };
    let k = (((t * spans as f64).floor() as usize).min(spans - 1)) + 2;
    let mut d = [pts[k - 2], pts[k - 1], pts[k]];
    for r in 1..=2usize {
        for j in (r..=2).rev() {
            let i = k - 2 + j;
            let a = (t - knot(i)) / (knot(i + 3 - r) - knot(i));
            d[j] = (
                (1.0 - a) * d[j - 1].0 + a * d[j].0,
                (1.0 - a) * d[j - 1].1 + a * d[j].1,
            );
        }
    }
    d[2]
}

/// The section sampled densely, `(along, across)`, in order round the turn.
fn samples(nets: &[Pts; 2]) -> Pts {
    const M: usize = 6000;
    nets.iter()
        .flat_map(|net| (0..=M).map(move |i| de_boor(net, i as f64 / M as f64)))
        .collect()
}

/// Every `across` at which the sampled section, on any lift, stands at
/// `along = a`; `period` the across axis's period, if any.
fn crossings(samples: &Pts, a: f64) -> Vec<f64> {
    let mut out = Vec::new();
    for k in -3..=3 {
        let a = a - TURN * f64::from(k);
        for w in samples.windows(2) {
            let ((a0, c0), (a1, c1)) = (w[0], w[1]);
            if (a0 - a) * (a1 - a) <= 0.0 && a0 != a1 {
                out.push(c0 + (c1 - c0) * (a - a0) / (a1 - a0));
            }
        }
    }
    out
}

/// Every `along` at which the sampled section, on any lift, stands at
/// `across = c`.
fn levels(samples: &Pts, c: f64, across_periodic: bool) -> Vec<f64> {
    let mut out = Vec::new();
    let ks: &[i32] = if across_periodic { &[-2, -1, 0, 1, 2] } else { &[0] };
    for &k in ks {
        let c = c - TURN * f64::from(k);
        for w in samples.windows(2) {
            let ((a0, c0), (a1, c1)) = (w[0], w[1]);
            if (c0 - c) * (c1 - c) <= 0.0 && c0 != c1 {
                let a = a0 + (a1 - a0) * (c - c0) / (c1 - c0);
                for j in -3..=3 {
                    out.push(a + TURN * f64::from(j));
                }
            }
        }
    }
    out
}

#[derive(Default, Debug)]
struct Tally {
    cells: usize,
    presented: usize,
    run: usize,
    alone: usize,
    wide: usize,
    points: usize,
    wrong: usize,
    off_r: usize,
    twice: usize,
    widest: f64,
}

/// Reads `sec` about vertex 1 in `cell`, and checks the presented region
/// against the section itself.
fn probe(sec: &Section, cell: ((f64, f64), (f64, f64)), rng: &mut test_utils::fuzz::Rng, tally: &mut Tally, log: &mut Vec<String>) {
    let s = sec.surface();
    let b = sec.boundary();
    let ball = chart_ball(&s, cell.0, cell.1);
    let reach = Local::of(&b, ball, band());
    let local = Local {
        edges: vec![0, 1],
        vertices: reach.vertices.clone(),
    };
    if !local.vertices.contains(&vertex(1)) {
        return;
    }
    let piece = Piece {
        toward: None,
        face: face(1),
        surface: &s,
        whole: false,
        boundary: &b,
        u: cell.0,
        v: cell.1,
        local: &local,
        ball,
    };
    tally.cells += 1;
    let Ok(Presentation::Of(p)) = present_chart(&piece, &[0, 1], &local.vertices, band()) else {
        return;
    };
    let Zero::Curve(side, c) = &p.zero else {
        return;
    };
    tally.presented += 1;
    if sec.kind == 0 && !(p.y.1 < core::f64::consts::FRAC_PI_2 && p.y.0 > -core::f64::consts::FRAC_PI_2) {
        tally.off_r += 1;
        log.push(format!("POLE in R {sec:?} {cell:?} R {:?} {:?}", p.x, p.y));
    }
    if c.run.is_some() {
        tally.run += 1;
    } else {
        tally.alone += 1;
    }
    let across_periodic = sec.kind == 1;
    let (along_r, across_r) = if sec.along_u { (p.x, p.y) } else { (p.y, p.x) };
    let width = along_r.1 - along_r.0;
    tally.widest = tally.widest.max(width);
    if width > 3.0 {
        tally.wide += 1;
    }
    let nets = sec.nets();
    let dense = samples(&nets);
    // Whether the zero is a graph over `along`.
    let over_along = matches!(side, Side::YLo | Side::YHi) == sec.along_u;
    let lo_side = matches!(side, Side::XLo | Side::YLo);
    let (cell_along, cell_across) = if sec.along_u { cell } else { (cell.1, cell.0) };
    for _ in 0..40 {
        let a = rng.range(cell_along.0, cell_along.1);
        let x = rng.range(cell_across.0, cell_across.1);
        // Truth: the face is the band on the loop's left of the section.
        let heights = crossings(&dense, a);
        // On a torus the section's copies in `v` bound the face's band
        // above and below, and the fixture draws no second boundary: the
        // truth is read against the one copy in `R`'s range at this
        // column, within three radians of it.
        let lifted: Vec<f64> = heights
            .iter()
            .flat_map(|&h| {
                let ks: &[i32] = if across_periodic { &[-1, 0, 1] } else { &[0] };
                ks.iter().map(move |&k| h + TURN * f64::from(k))
            })
            .filter(|h| !across_periodic || (across_r.0 <= *h && *h <= across_r.1))
            .collect();
        let Some(d) = lifted
            .iter()
            .map(|h| x - h)
            .min_by(|p, q| p.abs().total_cmp(&q.abs()))
        else {
            continue;
        };
        if d.abs() < 1e-4 || (across_periodic && (d.abs() > 3.0 || lifted.len() != 1)) {
            continue;
        }
        // Left of a loop running with `along` rising: across rising where
        // along is u, across falling where along is v.
        let on_face = (d > 0.0) == (sec.plus == sec.along_u);
        if !(along_r.0 <= a && a <= along_r.1 && across_r.0 <= x && x <= across_r.1) {
            tally.off_r += 1;
            log.push(format!("OFF R {sec:?} {cell:?} ({a}, {x}) R {:?} {:?}", p.x, p.y));
            continue;
        }
        // The presented claim: on the zero's side of the run in `R`.
        let claim = if over_along {
            let inside: Vec<f64> = heights
                .iter()
                .flat_map(|&h| {
                    let ks: &[i32] = if across_periodic { &[-1, 0, 1] } else { &[0] };
                    ks.iter().map(move |&k| h + TURN * f64::from(k))
                })
                .filter(|h| across_r.0 <= *h && *h <= across_r.1)
                .collect();
            if inside.len() != 1 {
                tally.twice += 1;
                log.push(format!("COPIES {} {sec:?} {cell:?} along {a} R {:?} {:?}", inside.len(), p.x, p.y));
                continue;
            }
            (x > inside[0]) == lo_side
        } else {
            let inside: Vec<f64> = levels(&dense, x, across_periodic)
                .into_iter()
                .filter(|g| along_r.0 <= *g && *g <= along_r.1)
                .collect();
            if inside.len() != 1 {
                tally.twice += 1;
                log.push(format!("COPIES {} {sec:?} {cell:?} across {x} R {:?} {:?}", inside.len(), p.x, p.y));
                continue;
            }
            (a > inside[0]) == lo_side
        };
        tally.points += 1;
        if claim != on_face {
            tally.wrong += 1;
            log.push(format!(
                "WRONG {sec:?} {cell:?} ({a}, {x}) side {side:?} run {:?} R {:?} {:?}",
                c.run.is_some(),
                p.x,
                p.y
            ));
        }
    }
}

fn section(rng: &mut test_utils::fuzz::Rng, kind: u8, along_u: bool, steep: bool) -> Section {
    let big = if steep { 1.0 } else { 0.35 };
    let amp = match kind {
        0 => [rng.range(0.05, big.min(0.9)), rng.range(0.0, 0.2)],
        _ => [rng.range(0.05, 2.0 * big), rng.range(0.0, 0.5)],
    };
    Section {
        kind,
        along_u,
        base: if kind == 0 { rng.range(-0.25, 0.25) } else { rng.range(-1.0, 1.0) },
        amp,
        phase: [rng.range(0.0, TURN), rng.range(0.0, TURN)],
        cut: rng.range(0.6, TURN - 0.6),
        plus: rng.unit() < 0.5,
        n: 40,
    }
}

fn sweep(label: &str, kind: u8, along_u: bool, cases: usize) -> (Tally, Vec<String>) {
    sweep_at(label, kind, along_u, cases, false)
}

fn sweep_at(label: &str, kind: u8, along_u: bool, cases: usize, polar: bool) -> (Tally, Vec<String>) {
    let mut rng = test_utils::fuzz::pinned(label, 0x5ec7_10_17);
    let (mut tally, mut log) = (Tally::default(), Vec::new());
    for case in 0..cases {
        let mut sec = section(&mut rng, kind, along_u, case % 3 == 0);
        if polar {
            sec.base = rng.range(1.35, 1.5);
            sec.amp = [rng.range(0.01, 0.06), rng.range(0.0, 0.01)];
        }
        let v1 = (0.0, sec.f(0.0));
        for _ in 0..24 {
            // About vertex 1: any width either side, up to past a turn;
            // one in three with the vertex a hair inside one side.
            let wide = |rng: &mut test_utils::fuzz::Rng| rng.log_uniform(1e-4, 7.0);
            let hair = |rng: &mut test_utils::fuzz::Rng| rng.log_uniform(1e-9, 1e-3);
            let (l, r) = match rng.below(4) {
                0 => (hair(&mut rng), wide(&mut rng)),
                1 => (wide(&mut rng), hair(&mut rng)),
                _ => (wide(&mut rng), wide(&mut rng)),
            };
            let (d, e) = (rng.log_uniform(1e-4, 1.2), rng.log_uniform(1e-4, 1.2));
            let along = (v1.0 - l, v1.0 + r);
            let mut across = (v1.1 - d, v1.1 + e);
            if kind == 0 && !polar {
                across = (across.0.max(-1.55), across.1.min(1.55));
            }
            if polar {
                let top = [1.5707, core::f64::consts::FRAC_PI_2 - 1e-9, core::f64::consts::FRAC_PI_2, 1.58][rng.below(4)];
                across = (v1.1 - rng.log_uniform(1e-4, 0.05), if rng.unit() < 0.7 { top } else { v1.1 + rng.log_uniform(1e-4, 0.05) });
            }
            let cell = if along_u { (along, across) } else { (across, along) };
            probe(&sec, cell, &mut rng, &mut tally, &mut log);
        }
    }
    (tally, log)
}

fn report(label: &str, (tally, log): (Tally, Vec<String>)) {
    println!("REVIEW {label}: {tally:?}");
    for line in log.iter().take(12) {
        println!("REVIEW {label}: {line}");
    }
    assert!(tally.run > 0, "{label}: no run was read: {tally:?}");
    assert_eq!((tally.wrong, tally.off_r, tally.twice), (0, 0, 0), "{label}: {tally:?}");
}

#[test]
fn review_a_closed_section_on_a_sphere_is_presented_on_its_side() {
    report("sphere", sweep("review_sphere", 0, true, 60));
}

#[test]
fn review_a_closed_section_near_a_spheres_pole_is_read_off_the_pole_only() {
    report("sphere-pole", sweep_at("review_sphere_pole", 0, true, 60, true));
}

#[test]
fn review_a_closed_section_round_a_toruss_u_is_presented_on_its_side() {
    report("torus-u", sweep("review_torus_u", 1, true, 60));
}

#[test]
fn review_a_closed_section_round_a_toruss_v_is_presented_on_its_side() {
    report("torus-v", sweep("review_torus_v", 1, false, 60));
}

#[test]
fn review_a_closed_section_on_a_cylinder_is_presented_on_its_side() {
    report("cylinder", sweep("review_cylinder", 2, true, 60));
}

/// Claim 8: what `ruled_run` and `walls_run` took by kind against what
/// `shared_run` takes, the other arc stated over nearly a whole turn.
#[test]
fn review_an_arc_of_nearly_a_turn_main_read_is_still_read() {
    use core::f64::consts::{FRAC_PI_2, PI};
    let lens = [PI, 5.0, 6.0, 6.2, 6.28, TURN - 1e-4, TURN - 1e-6, TURN - 1e-9, TURN - 1e-12];
    // A cylinder.
    let s = cylinder();
    let (carrier, _) = seam_section(true, None).edges[1].arc.clone().expect("an arc");
    for len in lens {
        let end = PI + FRAC_PI_2;
        let b = seam_section(true, Some((carrier.clone(), (end - len, end))));
        let (e, o) = (&b.edges[0], &b.edges[1]);
        let main = conic_arc(e) && conic_arc(o) && under_a_turn(o);
        let head = seam_corner(&s, &b).is_some();
        println!(
            "REVIEW turn cylinder other {len}: main {main} head {head} reach e {} o {}",
            reaches_under_a_turn(&s, e, band()),
            reaches_under_a_turn(&s, o, band())
        );
    }
    // The read arc long, which `ruled_run` did not ask.
    for len in lens {
        let mut b = seam_section(true, None);
        let (c, _) = b.edges[0].arc.clone().expect("an arc");
        b.edges[0].arc = Some((c, (iv0(0.0), iv0(len))));
        let (e, o) = (&b.edges[0], &b.edges[1]);
        let main = conic_arc(e) && conic_arc(o) && under_a_turn(o);
        println!(
            "REVIEW turn cylinder read {len}: main {main} head {}",
            seam_corner(&s, &b).is_some()
        );
    }
    // A torus's two wall images.
    let t = ring(2.0);
    let c = Corner {
        vertex: vertex(1),
        read: 0,
        other: 1,
        on: OnShared::Both,
        lens: false,
    };
    for len in lens {
        let from = 1.0 - len;
        let b = walls_corner(wall_rim(2, [3, 1], (from, 1.0), true), on_ring(g(from), from));
        let (e, o) = (&b.edges[0], &b.edges[1]);
        println!(
            "REVIEW turn torus other {len}: main walls_run {} head reading {:?} reach e {} o {}",
            walls_run(&t, e, o),
            reading_in(&t, &b, false, c, band()).is_some(),
            reaches_under_a_turn(&t, e, band()),
            reaches_under_a_turn(&t, o, band())
        );
    }
}

/// Claim 4: a cusp of two shared rows, its tangent at every angle to the
/// axes, on a sphere and a torus: both arms leave vertex 1 along `T`, and
/// bend apart. No cell may read a run.
#[test]
fn review_a_cusp_of_two_shared_rows_is_read_as_no_run() {
    let mut rng = test_utils::fuzz::pinned("review_cusp", 0xc0_5b);
    let (mut cells, mut runs, mut presented, mut corner) = (0, 0, 0, 0);
    for kind in [0u8, 1] {
        let s = if kind == 0 { unit_sphere() } else { ring(2.0) };
        let angles = [0.0, 1e-12, 1e-9, 1e-6, 1e-3, 0.3, 0.785, 1.2];
        for &tilt in &angles {
            for quarter in 0..4 {
                for bend in [0.5, -0.5, 3.0] {
                    let th = tilt + f64::from(quarter) * core::f64::consts::FRAC_PI_2;
                    let (tu, tv) = (th.cos(), th.sin());
                    let (nu, nv) = (-tv, tu);
                    let v0 = (0.0, 0.3);
                    // An arm of length 0.6 from the vertex, bending to `k`.
                    let arm = |k: f64| -> Pts {
                        (0..8)
                            .map(|i| {
                                let t = 0.6 * f64::from(i) / 7.0;
                                let off = if i < 2 { 0.0 } else { k * (t - 0.6 / 7.0) * (t - 0.6 / 7.0) };
                                (v0.0 + tu * t + nu * off, v0.1 + tv * t + nv * off)
                            })
                            .collect()
                    };
                    let e_pts = arm(bend);
                    let mut o_pts = arm(-bend);
                    o_pts.reverse();
                    let pt = |(u, v): (f64, f64)| {
                        if kind == 0 {
                            Point3::new(iv0(v.cos() * u.cos()), iv0(v.cos() * u.sin()), iv0(v.sin()))
                        } else {
                            on_ring(u, v)
                        }
                    };
                    let rim = |n: u64, ends: [u64; 2], pts: &Pts| {
                        let (row, _) = general_net(pts, (0.0, 1.0));
                        let mut rim =
                            harmonic_rim(n, ends, harmonic([0.0; 2], 1.0, (0.0, 0.0, 0.0)), (0.0, 1.0));
                        rim.uses[0].curve = ChartCurve::of(row, (0.0, 1.0), false);
                        rim
                    };
                    let b = Boundary {
                        closes: false,
                        unmet: None,
                        loops: [None; 2],
                        corners: Vec::new(),
                        sense: geom_brep::FaceSense::ALONG,
                        edges: vec![rim(10, [1, 2], &e_pts), rim(11, [3, 1], &o_pts)],
                        vertices: BTreeMap::from([
                            (vertex(1), pt(v0)),
                            (vertex(2), pt(e_pts[7])),
                            (vertex(3), pt(o_pts[0])),
                        ]),
                        extent: None,
                        outer: None,
                        facts: None,
                    }
                    .with_runs()
                    .with_vertex_runs(&[vertex(1)]);
                    if matches!(seam_corner(&s, &b), Some(Reading::Curve)) {
                        corner += 1;
                    }
                    let local = both_arcs();
                    for _ in 0..12 {
                        let h = rng.log_uniform(1e-5, 0.3);
                        let (du, dv) = (rng.range(-0.9, 0.9) * h, rng.range(-0.9, 0.9) * h);
                        let cell = ((v0.0 + du - h, v0.0 + du + h), (v0.1 + dv - h, v0.1 + dv + h));
                        cells += 1;
                        let got = present_chart(
                            &about_the_seam(&s, &b, &local, 1, cell),
                            &[0, 1],
                            &[vertex(1)],
                            band(),
                        );
                        if let Ok(Presentation::Of(p)) = &got {
                            presented += 1;
                            if let Zero::Curve(side, c) = &p.zero {
                                if c.run.is_some() {
                                    runs += 1;
                                    println!(
                                        "REVIEW cusp RUN kind {kind} tilt {th} bend {bend} cell {cell:?} side {side:?} R {:?} {:?}",
                                        p.x, p.y
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    println!("REVIEW cusp: cells {cells} corner-as-curve {corner} presented {presented} runs {runs}");
    assert_eq!(runs, 0, "a cusp read as a run");
}

/// A spindle sheet's apex: `shared_run` reads on any chart, and
/// `chart_regular` names a sphere and a cone alone.
#[test]
fn review_a_run_beside_a_spindles_apex() {
    // A lemon: R = -0.5, r = 1, its apexes at v = ±π/3.
    let apex = core::f64::consts::FRAC_PI_3;
    let s = Surface::Spindle {
        frame: geom::Frame::new(origin(), ez(), ex()),
        sheet: geom::SpindleSheet::fixture(iv0(-0.5), iv0(1.0), geom_core::Tol::witness()),
    };
    let pt = |(u, v): (f64, f64)| {
        let rho = -0.5 + v.cos();
        Point3::new(iv0(rho * u.cos()), iv0(rho * u.sin()), iv0(v.sin()))
    };
    for (what, level) in [("off the apex", apex - 0.3), ("beside the apex", apex - 0.005)] {
        let line = |a: f64, b: f64| -> Pts {
            (0..6)
                .map(|i| {
                    let u = a + (b - a) * f64::from(i) / 5.0;
                    (u, level - 0.004 * u)
                })
                .collect()
        };
        let rim = |n: u64, ends: [u64; 2], pts: &Pts| {
            let (row, _) = general_net(pts, (0.0, 1.0));
            let mut rim = harmonic_rim(n, ends, harmonic([0.0; 2], 1.0, (0.0, 0.0, 0.0)), (0.0, 1.0));
            rim.uses[0].curve = ChartCurve::of(row, (0.0, 1.0), false);
            rim
        };
        let (e, o) = (line(0.0, 0.5), line(-0.5, 0.0));
        let b = Boundary {
            closes: false,
            unmet: None,
            loops: [None; 2],
            corners: Vec::new(),
            sense: geom_brep::FaceSense::ALONG,
            edges: vec![rim(10, [1, 2], &e), rim(11, [3, 1], &o)],
            vertices: BTreeMap::from([
                (vertex(1), pt((0.0, level))),
                (vertex(2), pt(e[5])),
                (vertex(3), pt(o[0])),
            ]),
            extent: None,
            outer: None,
            facts: None,
        }
        .with_runs()
        .with_vertex_runs(&[vertex(1)]);
        let local = both_arcs();
        println!(
            "REVIEW spindle {what}: corner {:?} reads {} {} lies_back {} lean {:?} reach {} {} jet {:?}",
            seam_corner(&s, &b).is_some(),
            reads_curve(&s, &b.edges[0], band()),
            reads_curve(&s, &b.edges[1], band()),
            lies_back(&b.edges[0], &b.edges[1], vertex(1)),
            corner_lean(&s, &b, vertex(1), &b.edges[0], &b.edges[1], band()),
            reaches_under_a_turn(&s, &b.edges[0], band()),
            reaches_under_a_turn(&s, &b.edges[1], band()),
            s.jet(iv0(0.0), iv0(level)).du,
        );
        for (cell_what, v) in [
            ("off it", (level - 0.001, level + 0.001)),
            ("up to the apex", (level - 0.001, apex)),
            ("past the apex", (level - 0.001, apex + 0.01)),
        ] {
            for plus in [true, false] {
                let mut b = b.clone();
                for e in &mut b.edges {
                    e.uses[0].plus = plus;
                }
                let got = seam_read(&about_the_seam(&s, &b, &local, 1, ((-0.02, 0.02), v)));
                println!("REVIEW spindle {what}, cell {cell_what}, plus {plus}: {got:?}");
            }
            let got = seam_read(&about_the_seam(&s, &b, &local, 1, ((-0.02, 0.02), v)));
            println!("REVIEW spindle {what}, cell {cell_what}: {got:?}");
        }
    }
    // The same on a sphere, for the guard's own answer.
    let near = core::f64::consts::FRAC_PI_2 - 0.005;
    let sph = unit_sphere();
    let line = |a: f64, b: f64| -> Pts {
        (0..6)
            .map(|i| {
                let u = a + (b - a) * f64::from(i) / 5.0;
                (u, near + 0.001 * u * u)
            })
            .collect()
    };
    let _ = (sph, line);
}

/// A partner on the same two rows, on the section's other side and on its
/// own: parted only from the other side, on each chart.
#[test]
fn review_a_partner_on_two_shared_rows_is_parted_only_from_the_other_side() {
    let mut rng = test_utils::fuzz::pinned("review_partner", 0x9a27);
    for (kind, along_u, what) in [(0u8, true, "sphere"), (1, true, "torus-u"), (1, false, "torus-v"), (2, true, "cylinder")] {
        let (mut across, mut same, mut both, mut wrong_same) = (0, 0, 0, 0);
        for _ in 0..12 {
            let mut sec = section(&mut rng, kind, along_u, false);
            sec.plus = true;
            let partner = Section { plus: false, ..sec.clone() };
            let s = sec.surface();
            let (bf, bs, bp) = (sec.boundary(), sec.boundary(), partner.boundary());
            let local = both_arcs();
            let near = Near {
                edges: vec![(0, 0), (1, 1)],
                vertices: vec![vertex(1)],
            };
            let v1 = sec.chart((0.0, sec.f(0.0)));
            for _ in 0..6 {
                let h = rng.log_uniform(1e-4, 0.03);
                let cell = |du: f64, dv: f64| ((v1.0 + du - h, v1.0 + du + h), (v1.1 + dv - h, v1.1 + dv + h));
                let (d1, d2) = (rng.range(-0.5, 0.5) * h, rng.range(-0.5, 0.5) * h);
                let a = about_the_seam(&s, &bf, &local, 1, cell(0.0, 0.0));
                let b_other = about_the_seam(&s, &bp, &local, 2, cell(d1, d2));
                let b_same = about_the_seam(&s, &bs, &local, 2, cell(d1, d2));
                if seam_read(&a).is_err() || seam_read(&b_other).is_err() || seam_read(&b_same).is_err() {
                    continue;
                }
                both += 1;
                if matches!(certify_pair(&a, &b_other, &near, band()), Outcome::Certified { .. }) {
                    across += 1;
                }
                let got = certify_pair(&a, &b_same, &near, band());
                if matches!(got, Outcome::Certified { .. }) {
                    wrong_same += 1;
                    println!("REVIEW partner {what}: SAME SIDE CERTIFIED {sec:?} h {h} {got:?}");
                } else {
                    same += 1;
                }
            }
        }
        println!("REVIEW partner {what}: both presented {both}, across certified {across}, same side refused {same}, same side certified {wrong_same}");
        assert_eq!(wrong_same, 0, "{what}");
    }
}
