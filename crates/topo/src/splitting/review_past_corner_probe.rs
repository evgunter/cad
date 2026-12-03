//! Review probes (embedcorner/review-past-corner-a; never merged).
use super::*;
use geom_core::{Interval, Real, Tol};

fn lever<T: Decide>(r: f64, band: Band) -> impl Fn(T) -> bool {
    move |gap: T| {
        matches!(
            decide("review_probe", Margin::of(gap - T::from_f64(r)), band),
            Ok(Sign::Positive)
        )
    }
}

fn ellipse<T: Decide>(a: f64, b: f64, o: [f64; 3], ax: [f64; 3], u: [f64; 3]) -> geom::Curve3<T> {
    let p = |v: [f64; 3]| Point3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2]));
    let w = |v: [f64; 3]| Vec3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2]));
    let f = geom::Frame::new(p(o), w(ax), w(u));
    if a == b {
        geom::Curve3::Circle(geom::Circle::new(f, T::from_f64(a)))
    } else {
        geom::Curve3::Ellipse(geom::Ellipse::new(f, T::from_f64(a), T::from_f64(b)))
    }
}

/// Dense f64 minimum distance from q to the arc (samples + golden refine).
fn min_dist(c: &geom::Curve3<f64>, (t0, t1): (f64, f64), q: Point3<f64>) -> f64 {
    let n = 20000;
    let d = |t: f64| (c.eval(t) - q).norm();
    let (mut best, mut bt) = (f64::INFINITY, t0);
    for i in 0..=n {
        let t = t0 + (t1 - t0) * i as f64 / n as f64;
        if d(t) < best {
            best = d(t);
            bt = t;
        }
    }
    let h = (t1 - t0).abs() / n as f64;
    let (mut lo, mut hi) = ((bt - h).max(t0.min(t1)), (bt + h).min(t0.max(t1)));
    for _ in 0..200 {
        let m1 = lo + (hi - lo) / 3.0;
        let m2 = hi - (hi - lo) / 3.0;
        if d(m1) < d(m2) { hi = m2 } else { lo = m1 }
    }
    best.min(d(0.5 * (lo + hi)))
}

/// **M2, built**: an ellipse a hair from round, centred under the ball's
/// centre on its axis, grazes the ball's sphere over most of the span
/// (so the piece walk exhausts its budget in the first half, depth
/// first) and enters the ball near the span's far end. The floor must
/// answer not clear; with "exhausted ⇒ clear" (M2) it would answer clear.
#[test]
fn m2_a_grazing_ellipse_exhausts_the_budget_before_it_enters_the_ball() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (a, b, h) = (1.0_f64, 0.9999_f64, 1.0_f64);
    // dist(θ)² = h² + a²cos²θ + b²sin²θ, decreasing on [0, π/2].
    let dist = |th: f64| (h * h + a * a * th.cos().powi(2) + b * b * th.sin().powi(2)).sqrt();
    let delta = dist(0.0) - dist(std::f64::consts::FRAC_PI_2);
    let r = dist(0.0) - 0.9 * delta; // enters by 0.1·Δ at θ = π/2
    let span = (0.0, std::f64::consts::FRAC_PI_2);
    let q = Point3::new(0.0, 0.0, h);
    let c: geom::Curve3<f64> = ellipse(a, b, [0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let md = min_dist(&c, span, q);
    eprintln!(
        "Δ = {delta:e}, r = {r}, min dist = {md}, intrusion = {:e}, band zero {:e} esc {:e}",
        r - md,
        band.zero(),
        band.escalate()
    );
    assert!(
        r - md > 1e2 * band.escalate(),
        "the arc enters the ball past the band"
    );
    let Some(ArcFloor::Conic { cover, .. }) = arc_distance_floor(&c, span, q) else {
        panic!()
    };
    assert!(!lever::<f64>(r, band)(cover), "the cover does not clear it");
    // The walk as ArcPieces::clear runs it.
    let clear = lever::<f64>(r, band);
    let hi = geom::carrier_speed::speed_range(&c).1;
    let walk = c.point_walk(q, span, hi, |p| {
        if !clear(p.gap) {
            return geom::PieceStep::Stop(());
        }
        if clear(p.gap - p.reach) {
            return geom::PieceStep::Settled;
        }
        geom::PieceStep::Halve
    });
    eprintln!("walk = {walk:?}");
    assert!(
        walk.is_err(),
        "the walk exhausts its budget (M2's case): {walk:?}"
    );
    assert!(
        !arc_distance_floor(&c, span, q)
            .unwrap()
            .clears(lever::<f64>(r, band)),
        "the floor clears an arc that enters the ball"
    );
    // At Interval, through the cell door's Ball.
    let ci: geom::Curve3<Interval> = ellipse(a, b, [0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let qi = Point3::new(
        Interval::from_f64(0.0),
        Interval::from_f64(0.0),
        Interval::from_f64(h),
    );
    let ball =
        crate::cell_region::Ball::holding(qi, Point3::new(Interval::from_f64(r), qi.y, qi.z));
    assert!(
        !ball.clear_of_arc_as(
            &ci,
            (Interval::from_f64(span.0), Interval::from_f64(span.1)),
            band
        ),
        "the cell's ball is cleared of an arc that enters it"
    );
}

/// **A randomized sweep of the conic floor against dense sampling**:
/// circles and ellipses (ratios to 1e4, either stored order), posed
/// generically, spans long and short (to past a full turn, reversed),
/// balls near, in the annulus, on the conic off the arc, at the ends.
/// No "clear" may be answered where a sampled point lies in the ball.
#[test]
fn the_conic_floor_never_clears_a_ball_a_sampled_point_enters() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut s: u64 = 0x9e3779b97f4a7c15;
    let mut rnd = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    let (mut clears, mut by_pieces, mut bad, mut total, mut iclears) = (0, 0, 0, 0, 0);
    for _ in 0..4000 {
        let a = 10f64.powf(rnd() * 4.0 - 2.0);
        let kind = rnd();
        let b = if kind < 0.2 {
            a
        } else {
            a * 10f64.powf(-4.0 * rnd())
        };
        let (a, b) = if rnd() < 0.5 { (a, b) } else { (b, a) };
        let (o, ax, u) = (
            [rnd() - 0.5, rnd() - 0.5, rnd() - 0.5],
            [rnd() - 0.5, rnd() - 0.5, rnd() - 0.5],
            [rnd() - 0.5, rnd() - 0.5, rnd() - 0.5],
        );
        let c: geom::Curve3<f64> = ellipse(a, b, o, ax, u);
        let t0 = rnd() * 20.0 - 10.0;
        let len = match (rnd() * 4.0) as u32 {
            0 => rnd() * 1e-2,
            1 => rnd() * 1.0,
            2 => rnd() * 6.3,
            _ => 6.0 + rnd() * 1.0,
        };
        let span = if rnd() < 0.1 {
            (t0 + len, t0)
        } else {
            (t0, t0 + len)
        };
        let scale = a.max(b);
        // q: near a point of the conic (on or off the arc), or in the annulus.
        let tq = match (rnd() * 3.0) as u32 {
            0 => span.0 + (span.1 - span.0) * rnd(),
            1 => span.1 + (rnd() - 0.5) * 0.05,
            _ => rnd() * 7.0,
        };
        let base = if rnd() < 0.3 {
            c.eval(tq) - (c.eval(tq) - o_point(o)) * rnd()
        } else {
            c.eval(tq)
        };
        let off = 10f64.powf(-rnd() * 6.0) * scale;
        let dirv = Vec3::new(rnd() - 0.5, rnd() - 0.5, rnd() - 0.5);
        let q = base + dirv * off;
        let md = min_dist(&c, (span.0.min(span.1), span.0.max(span.1)), q);
        let r = md * (0.5 + rnd());
        let Some(floor) = arc_distance_floor(&c, span, q) else {
            continue;
        };
        let cover = match floor {
            ArcFloor::Conic { cover, .. } => cover,
            _ => panic!(),
        };
        total += 1;
        let cl = floor.clears(lever::<f64>(r, band));
        let ci: geom::Curve3<Interval> = ellipse(a, b, o, ax, u);
        let iv = |x: f64| Interval::from_f64(x);
        let qi = Point3::new(iv(q.x), iv(q.y), iv(q.z));
        let cli = arc_distance_floor(&ci, (iv(span.0), iv(span.1)), qi)
            .is_some_and(|f| f.clears(lever::<Interval>(r, band)));
        if cli && md < r {
            bad += 1;
            eprintln!("FALSE CLEAR (Interval) a={a} b={b} span={span:?} q={q:?} r={r} md={md}");
        }
        if cli {
            iclears += 1;
        }
        if cl {
            clears += 1;
            if !lever::<f64>(r, band)(cover) {
                by_pieces += 1;
            }
            if md < r {
                bad += 1;
                eprintln!("FALSE CLEAR a={a} b={b} span={span:?} q={q:?} r={r} md={md}");
            }
        }
    }
    eprintln!(
        "total {total}, clears {clears} (Interval {iclears}), by pieces {by_pieces}, false {bad}"
    );
    assert_eq!(bad, 0);
}

fn o_point(o: [f64; 3]) -> Point3<f64> {
    Point3::new(o[0], o[1], o[2])
}
