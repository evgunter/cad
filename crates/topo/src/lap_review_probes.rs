//! Reviewer probes of PR 9647 (the lap fix): `lapped` against `reduced`,
//! the must-refuse rows, `params`' rounding. Head-only API.
use super::{Axis, ChartCurve, Ends, Interval, PIECES, Pieces, Run, TURN, at, monotone_run, narrowed};
use geom_core::spline::KnotVector;
use geom_core::{Bounds as _, Sign};

const SPAN: (f64, f64) = (-1.516_878_430_242_032_4, -0.516_878_430_242_032_3);

fn closed_row(pts: &[(f64, f64)], span: (f64, f64)) -> (ChartCurve, geom::NurbsCurve2<f64>) {
    let n = pts.len();
    let (a, b) = span;
    #[allow(clippy::cast_precision_loss)]
    let inner = (1..n - 2).map(|i| a + (b - a) * (i as f64 / (n - 2) as f64));
    let kv: Vec<f64> = [a; 3].into_iter().chain(inner).chain([b; 3]).collect();
    let net = geom::NurbsCurve2::new(
        KnotVector::clamped(kv, 2).expect("knots"),
        pts.iter().map(|&(x, y)| geom_core::Point2::new(x, y)).collect(),
        vec![1.0; n],
    )
    .expect("a net");
    let row = geom_brep::Pcurve::General(std::sync::Arc::new(net.map_scalar(at)));
    (ChartCurve::of(row, span, true).expect("a chart curve"), net)
}

fn rows() -> Vec<(&'static str, Vec<(f64, f64)>, [f64; 2])> {
    vec![
        ("deck (1,0)", vec![(0.0, 0.0), (1.0, 0.0), (3.0, -0.5), (TURN - 1.0, 0.0), (TURN, 0.0)], [1.0, 0.0]),
        ("deck (-1,0)", vec![(TURN, 0.0), (TURN - 1.0, 0.0), (3.0, -0.5), (1.0, 0.0), (0.0, 0.0)], [-1.0, 0.0]),
        ("deck (1,1)", vec![(0.0, 0.0), (1.0, 0.5), (3.0, 2.0), (TURN - 1.0, TURN - 0.5), (TURN, TURN)], [1.0, 1.0]),
        ("deck (0,-1)", vec![(0.5, TURN), (1.0, 4.0), (1.5, 3.0), (0.0, 1.0), (0.5, 0.0)], [0.0, -1.0]),
        ("deck (0,0)", vec![(0.0, 0.0), (1.0, -1.0), (2.0, 0.0), (1.0, 1.0), (0.0, 0.0)], [0.0, 0.0]),
    ]
}

fn within(inner: Interval, outer: Interval, slack: f64) -> bool {
    outer.lo() - slack <= inner.lo() && inner.hi() <= outer.hi() + slack
}

/// Claim 1: on every lap n in -3..=3 of every kind of closed NURBS row,
/// the lapped image and rate hold the true lifted curve and lie within
/// what `reduced` reads at the float-offset parameter.
#[test]
fn probe_lapped_is_reduceds_reading_on_every_lap() {
    for (name, pts, deck) in rows() {
        for span in [SPAN, (0.0, 1.0), (3.0, 3.0 + 1.0 / 3.0)] {
            let (c, f) = closed_row(&pts, span);
            let w = span.1 - span.0;
            for column in [Axis::U, Axis::V] {
                let p = Pieces::of(&c, column, span, true);
                let mut slivers = 0;
                for n in [-3_i64, -2, -1, 1, 2, 3] {
                    for i in 0..PIECES {
                        let m = ((0, i), n);
                        let par = p.params(&m);
                        for (ax, axis) in [Axis::U, Axis::V].into_iter().enumerate() {
                            let lap = c.on_lap(axis, p.t[i], n);
                            let red = c.on(axis, par);
                            assert!(within(lap, red, 1e-9), "{name} {span:?} n {n} i {i} {axis:?}: on_lap {lap:?} not in reduced {red:?}");
                            let rl = c.rate_lap(axis, p.t[i], n);
                            let rr = c.rate(axis, par);
                            assert!(within(rl, rr, 1e-6), "{name} {span:?} n {n} i {i} {axis:?}: rate_lap {rl:?} not in reduced {rr:?}");
                            if (rr.hi() - rr.lo()) > 2.0 * (rl.hi() - rl.lo()) + 1e-6 {
                                slivers += 1;
                            }
                            for k in 0..=16 {
                                let t = p.t[i].lo() + (p.t[i].hi() - p.t[i].lo()) * f64::from(k) / 16.0;
                                let q = f.eval(t);
                                #[allow(clippy::cast_precision_loss)]
                                let x = [q.x, q.y][ax] + deck[ax] * TURN * n as f64;
                                assert!(lap.lo() - 1e-12 <= x && x <= lap.hi() + 1e-12, "{name} n {n} i {i} {axis:?}: the lifted curve {x} is outside {lap:?}");
                                let h = w * 1e-6;
                                let (t0, t1) = ((t - h).max(span.0), (t + h).min(span.1));
                                let (q0, q1) = (f.eval(t0), f.eval(t1));
                                let d = ([q1.x, q1.y][ax] - [q0.x, q0.y][ax]) / (t1 - t0);
                                let tol = 1e-3 * (1.0 + d.abs());
                                assert!(rl.lo() - tol <= d && d <= rl.hi() + tol, "{name} n {n} i {i} {axis:?}: the rate {d} is outside {rl:?}");
                            }
                        }
                    }
                }
                eprintln!("PROBE lapped~reduced {name} span {span:?} column {column:?}: members whose reduced rate is over twice as wide: {slivers}");
            }
        }
    }
}

fn harmonic(span: (f64, f64), winding: i32) -> ChartCurve {
    let row = geom_brep::Pcurve::Harmonic {
        u: geom_brep::Channel::Angle { phase: at(0.3), winding },
        v: geom_brep::Channel::Free { c: at(0.2), a: at(0.5), b: at(0.1), l: at(0.0) },
    };
    ChartCurve::of(row, span, true).expect("a chart curve")
}

/// Claim 1, a closed form whose pieces are cut over its own span: a lap
/// on is the float offset's reading.
#[test]
fn probe_a_closed_form_over_its_own_span_reads_a_lap_as_the_offset() {
    for winding in [1, -1] {
        let span = (0.25, 0.25 + TURN);
        let c = harmonic(span, winding);
        let p = Pieces::of(&c, Axis::U, span, true);
        for n in [-2_i64, -1, 1, 2] {
            for i in [0, 1, PIECES / 2, PIECES - 1] {
                let m = ((0, i), n);
                for axis in [Axis::U, Axis::V] {
                    let (a, b) = (p.on(axis, &m), c.on(axis, p.params(&m)));
                    assert!(within(a, b, 1e-9) && within(b, a, 1e-9), "w {winding} n {n} i {i} {axis:?}: {a:?} vs {b:?}");
                }
            }
        }
    }
}

/// Claim 1/2: the pieces of a closed conic read through its join are cut
/// over `(t0 - half, t0 + half)` (`through_of`), 1 + 1/32 turns. Is a
/// member a lap on read where `params` says it is?
#[test]
fn probe_a_closed_form_read_through_its_join_reads_a_lap_where_params_puts_it() {
    let span = (0.0, TURN);
    let c = harmonic(span, 1);
    let half = super::CONIC_HALF_SPAN;
    let p = Pieces::of(&c, Axis::U, (span.0 - half, span.0 + half), true);
    let last = ((0, PIECES - 1), 0);
    let (q, step) = p.next(last.0).expect("continued");
    let on = (q, step);
    let par = p.params(&on);
    let parts = c.lapped(p.t[0], on.1).expect("lapped");
    eprintln!("PROBE through-span: params {par:?}; lapped reads {:?}; last piece ends {}", parts[0].0, p.params(&last).hi());
    let (a, b) = (p.on(Axis::U, &on), c.on(Axis::U, par));
    eprintln!("PROBE through-span: Pieces::on {a:?} vs chart.on(params) {b:?}");
    assert!(
        parts[0].0.lo() <= par.hi() && par.lo() <= parts[0].0.hi(),
        "the member a lap on is read at {:?}, and params puts it at {par:?}", parts[0].0
    );
}

fn across(p: &Pieces<'_>) -> [((i64, usize), i64); 2] {
    let last = ((0, PIECES - 1), 0);
    let (next, laps) = p.next(last.0).expect("a closed row runs on");
    [last, (next, laps)]
}

/// Claim 4: a row that turns back exactly at its join (its rate zero
/// there from both sides), and one that turns a hair past or before it.
#[test]
fn probe_a_turn_at_or_beside_the_join_is_refused() {
    for (name, pts) in [
        ("turn exactly at the join", vec![(0.0, 0.0), (0.0, 0.5), (-2.0, 1.0), (-2.0, -1.0), (0.0, -0.5), (0.0, 0.0)]),
        ("turn a hair past the join", vec![(0.0, 0.0), (1e-13, 0.5), (-2.0, 1.0), (-2.0, -1.0), (-1e-13, -0.5), (0.0, 0.0)]),
        ("turn 1e-6 past the join", vec![(0.0, 0.0), (1e-6, 0.5), (-2.0, 1.0), (-2.0, -1.0), (-1e-6, -0.5), (0.0, 0.0)]),
        ("turn a hair before the join", vec![(0.0, 0.0), (-1e-13, 0.5), (-2.0, 1.0), (-2.0, -1.0), (1e-13, -0.5), (0.0, 0.0)]),
        ("kink, both channels' deck", vec![(0.0, 0.0), (-0.5, 0.3), (3.0, 2.0), (TURN - 1.0, TURN - 0.5), (TURN, TURN)]),
    ] {
        for span in [SPAN, (0.0, 1.0)] {
            let (c, _) = closed_row(&pts, span);
            let p = Pieces::of(&c, Axis::U, span, true);
            let [last, on] = across(&p);
            let u0 = c.on(Axis::U, at(span.1));
            eprintln!("PROBE {name} {span:?}: advance last {:?}, on {:?}", p.advance(&last), p.advance(&on));
            for cols in [(u0.lo() - 1e-3, u0.hi() + 1e-3), (u0.lo() - 1e-9, u0.hi() + 1e-9), (u0.lo() - 0.5, u0.hi() + 0.5)] {
                // every run of up to 6 members either side of the join
                for before in 1..=6_usize {
                    for after in 1..=6_usize {
                        let mut run: Run = (0..before).rev().map(|j| ((0, PIECES - 1 - j), 0)).collect();
                        let mut m = last;
                        for _ in 0..after {
                            let (q, step) = p.next(m.0).expect("on");
                            m = (q, m.1 + step);
                            run.push(m);
                        }
                        assert_eq!(run[before], on);
                        assert!(monotone_run(&p, run, cols, None).is_none(), "{name} {span:?} cols {cols:?} {before}+{after}: read as one graph");
                    }
                }
            }
        }
    }
}

/// Claim 4: runs over two laps and more, forward and back, on rows of a
/// non-zero deck; and a deck-0 loop gone round twice.
#[test]
fn probe_runs_over_several_laps() {
    for (name, pts, deck) in rows() {
        let (c, f) = closed_row(&pts, SPAN);
        let Some(column) = [Axis::U, Axis::V].into_iter().find(|&a| c.wind(a).is_some_and(|k| k != 0)) else {
            // deck (0,0): the loop gone round twice is no graph on either axis
            for column in [Axis::U, Axis::V] {
                let p = Pieces::of(&c, column, SPAN, true);
                let mut run: Run = vec![((0, 0), 0)];
                for _ in 0..(2 * PIECES - 1) {
                    let &(n, l) = run.last().expect("a member");
                    let (q, s) = p.next(n).expect("on");
                    run.push((q, l + s));
                }
                assert!(monotone_run(&p, run, (-0.5, 0.5), None).is_none(), "{name}: a loop twice round read as one graph over {column:?}");
            }
            continue;
        };
        let p = Pieces::of(&c, column, SPAN, true);
        let wind = c.wind(column).expect("a deck");
        let ci = column.index();
        assert_eq!(wind as f64, deck[ci], "{name}");
        // from two pieces before the join, through lap 1 whole, two pieces into lap 2
        let mut run: Run = vec![((0, PIECES - 2), 0)];
        for _ in 0..(PIECES + 3) {
            let &(n, l) = run.last().expect("a member");
            let (q, s) = p.next(n).expect("on");
            run.push((q, l + s));
        }
        assert_eq!(run.last().expect("m").1, 2);
        let start = [pts[0].0, pts[0].1][ci];
        let (x1, x2) = (start + deck[ci] * TURN, start + 2.0 * deck[ci] * TURN);
        let cols = (x1.min(x2) - 1e-3, x1.max(x2) + 1e-3);
        let fwd = monotone_run(&p, run.clone(), cols, None);
        eprintln!("PROBE {name}: two laps forward over {cols:?}: {:?}", fwd.as_ref().map(|(r, rising)| (r.len(), *rising)));
        let (read, rising) = fwd.expect("a monotone row across two joins");
        assert_eq!(rising, wind > 0, "{name}");
        let (ta, tb) = narrowed(&p, &read, rising, cols).expect("narrowed");
        let ends = Ends::of(&p, &read, rising, cols);
        // truth at ta, tb: the lifted curve
        let w = SPAN.1 - SPAN.0;
        let lifted = |t: f64| {
            let laps = ((t - SPAN.0) / w).floor();
            let q = f.eval(t - laps * w);
            [q.x, q.y][ci] + laps * deck[ci] * TURN
        };
        for t in [ta, tb, 0.5 * (ta + tb)] {
            let (x, y) = (ends.along(t), lifted(t));
            assert!(x.lo() - 1e-6 <= y && y <= x.hi() + 1e-6, "{name}: along({t}) {x:?} against the lifted curve {y}");
        }
        assert!(ta <= SPAN.1 + 1e-9 && tb >= SPAN.1 + w - 1e-9, "{name}: ({ta}, {tb}) holds lap 1");
        // back: the same run built by prev from lap 0's second piece
        let mut back: Run = vec![((0, 1), 0)];
        for _ in 0..(PIECES + 3) {
            let &(n, l) = back.first().expect("a member");
            let (q, s) = p.prev(n).expect("back");
            back.insert(0, (q, l + s));
        }
        assert_eq!(back.first().expect("m").1, -2);
        let (y1, y2) = (start - deck[ci] * TURN, start);
        let cols = (y1.min(y2) - 1e-3, y1.max(y2) + 1e-3);
        let bwd = monotone_run(&p, back.clone(), cols, None);
        eprintln!("PROBE {name}: two laps back over {cols:?}: {:?}", bwd.as_ref().map(|(r, rising)| (r.len(), *rising)));
        let (read, rising) = bwd.expect("a monotone row back across two joins");
        assert_eq!(rising, wind > 0, "{name}");
        let (ta, tb) = narrowed(&p, &read, rising, cols).expect("narrowed");
        let ends = Ends::of(&p, &read, rising, cols);
        for t in [ta, tb, 0.5 * (ta + tb)] {
            let (x, y) = (ends.along(t), lifted(t));
            assert!(x.lo() - 1e-6 <= y && y <= x.hi() + 1e-6, "{name}: back: along({t}) {x:?} against the lifted curve {y}");
        }
        assert!(ta <= SPAN.0 - w + 1e-9 && tb >= SPAN.0 - 1e-9, "{name}: back ({ta}, {tb}) holds lap -1");
    }
}

/// Claim 4: a row of a non-zero deck that turns back in its second lap
/// (as every lap) is refused over two laps.
#[test]
fn probe_a_lattice_row_that_turns_back_in_a_later_lap_is_refused() {
    let (c, _) = closed_row(&[(0.0, 0.0), (0.4, 0.1), (0.1, 0.4), (3.0, -0.5), (TURN - 0.4, 0.0), (TURN, 0.0)], SPAN);
    let p = Pieces::of(&c, Axis::U, SPAN, true);
    for start in [PIECES - 1, PIECES - 3, PIECES / 2] {
        for len in [3, 8, PIECES, PIECES + 8, 2 * PIECES] {
            let mut run: Run = vec![((0, start), 0)];
            for _ in 0..len {
                let &(n, l) = run.last().expect("m");
                let (q, s) = p.next(n).expect("on");
                run.push((q, l + s));
            }
            let turned = run.iter().any(|m| p.advance(m) != Some(Sign::Positive));
            for cols in [(TURN - 1e-3, TURN + 0.2), (TURN - 1e-3, 2.0 * TURN + 0.2), (TURN - 1e-9, TURN + 1e-9)] {
                let read = monotone_run(&p, run.clone(), cols, None);
                assert!(!(turned && read.is_some()), "start {start} len {len} cols {cols:?}: a run that turns read as one graph");
            }
        }
    }
}

/// Claim 3: `params` leaves no gap between consecutive members, on any
/// lap, and holds the nearest-rounded offset parameters.
#[test]
fn probe_params_is_outward_and_gapless() {
    for span in [SPAN, (0.0, 1.0), (0.1, 0.1 + 1.0 / 3.0), (-7.3, 2.9)] {
        let (c, _) = closed_row(&rows()[0].1, span);
        let p = Pieces::of(&c, Axis::U, span, true);
        let w = span.1 - span.0;
        let mut gaps = 0;
        for n in -3_i64..=3 {
            for i in 0..PIECES {
                let m = ((0, i), n);
                let par = p.params(&m);
                #[allow(clippy::cast_precision_loss)]
                let (lo, hi) = (p.t[i].lo() + w * n as f64, p.t[i].hi() + w * n as f64);
                assert!(par.lo() <= lo && hi <= par.hi(), "{span:?} n {n} i {i}: {par:?} against ({lo}, {hi})");
                assert!(par.lo() >= lo - 8.0 * f64::EPSILON * (1.0 + lo.abs()) && par.hi() <= hi + 8.0 * f64::EPSILON * (1.0 + hi.abs()), "{span:?} n {n} i {i}: {par:?} wider than a few ulps");
                let (q, s) = p.next(m.0).expect("on");
                let nx = p.params(&(q, n + s));
                if nx.lo() > par.hi() {
                    eprintln!("PROBE params gap: {span:?} n {n} i {i}: {par:?} then {nx:?}");
                    gaps += 1;
                }
            }
        }
        eprintln!("PROBE params: {span:?}: {gaps} gaps between consecutive members over laps -3..=3");
    }
}

/// Claim 2/3 (information): columns that end at the join's own `u`. Where
/// does `narrowed` put the run's end, and what does a rate read over the
/// narrowed parameters (a `Curved`'s `t`) give?
#[test]
fn probe_a_narrowed_range_ending_at_the_join() {
    let (c, _) = closed_row(&rows()[0].1, SPAN);
    let p = Pieces::of(&c, Axis::U, SPAN, true);
    let [last, on] = across(&p);
    for cols in [(TURN - 0.05, TURN), (TURN - 0.05, TURN + 1e-15), (TURN - 0.05, TURN + 1e-9), (TURN, TURN + 0.05), (TURN - 1e-3, TURN + 1e-3)] {
        for run in [vec![((0, PIECES - 2), 0), last, on], vec![last, on], vec![((0, PIECES - 2), 0), last]] {
            let len = run.len();
            let Some((read, rising)) = monotone_run(&p, run, cols, None) else {
                eprintln!("PROBE narrowed-at-join cols {cols:?} len {len}: no monotone run");
                continue;
            };
            let Some((ta, tb)) = narrowed(&p, &read, rising, cols) else {
                eprintln!("PROBE narrowed-at-join cols {cols:?} len {len}: not narrowed");
                continue;
            };
            let ts = Interval::from_bounds(ta, tb);
            let parts = c.reduced(ts).map(|v| v.iter().map(|(t, _)| (t.lo(), t.hi(), t.hi() - t.lo())).collect::<Vec<_>>());
            eprintln!(
                "PROBE narrowed-at-join cols {cols:?} len {len}->{}: (ta, tb) = ({ta:?}, {tb:?}), tb - s1 = {:e}, ta - s1 = {:e}; parts {parts:?}; rate u over it {:?}; column_advance {:?}",
                read.len(), tb - SPAN.1, ta - SPAN.1, c.rate(Axis::U, ts), super::column_advance(c.rate(Axis::U, ts))
            );
        }
    }
}
