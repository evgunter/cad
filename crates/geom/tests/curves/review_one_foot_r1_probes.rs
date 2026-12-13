//! Review probes of the one foot (`geom::one_foot`): shallow feet whose
//! proved bracket is printed bit for bit, for an exact rational oracle
//! (`scripts`-free: the oracle is run by the reviewer over this output),
//! and rows that hold what the search owes at `f64`.

use geom::one_foot::{FootSearch, search};
use geom::{Curve3, NurbsCurve3};
use geom_core::spline::KnotVector;
use geom_core::spline::SpanLocate as _;
use geom_core::{Band, Interval, Point3};

/// A rational quadratic Bézier on `[0, 1]`.
fn bezier2(p: [[f64; 2]; 3], w: [f64; 3]) -> Curve3<f64> {
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(
            knots,
            p.iter().map(|c| Point3::new(c[0], c[1], 0.0)).collect(),
            w.to_vec(),
        )
        .unwrap(),
    ))
}

pub struct Shallow {
    pub name: String,
    pub p: [[f64; 2]; 3],
    pub w: [f64; 3],
    pub q: [f64; 2],
    pub seed: f64,
}

/// The parabola `y = x²/(2ρ)` over `x ∈ [−l, l]`, moved by `o`, and a
/// point `delta` short of its vertex's centre of curvature, `eta` aside.
fn parabola(l: f64, rho: f64, delta: f64, eta: f64, o: [f64; 2], seed: f64) -> Shallow {
    let h = l * l / (2.0 * rho);
    Shallow {
        name: format!("parabola l={l:e} rho={rho:e} delta={delta:e} eta={eta:e} o={o:?}"),
        p: [[-l + o[0], h + o[1]], [o[0], -h + o[1]], [l + o[0], h + o[1]]],
        w: [1.0; 3],
        q: [eta + o[0], rho - delta + o[1]],
        seed,
    }
}

/// A quarter circle of radius `r` about `c` as a rational quadratic, and
/// a point `delta` from the centre at the angle `phi`.
fn arc(r: f64, c: [f64; 2], delta: f64, phi: f64, seed: f64) -> Shallow {
    Shallow {
        name: format!("arc r={r:e} c={c:?} delta={delta:e} phi={phi}"),
        p: [[r + c[0], c[1]], [r + c[0], r + c[1]], [c[0], r + c[1]]],
        w: [1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0],
        q: [c[0] + delta * phi.cos(), c[1] + delta * phi.sin()],
        seed,
    }
}

pub fn shallow_cases() -> Vec<Shallow> {
    let mut out = Vec::new();
    for o in [[0.0, 0.0], [100.0, 100.0], [900.0, 900.0]] {
        for delta in [1e-1, 1e-3, 1e-5, 1e-6, 1e-8] {
            for (eta, seed) in [(1e-9, 0.5001), (3e-7, 0.52), (-2e-7, 0.47)] {
                out.push(parabola(1.0, 1.0, delta, eta * delta * 1e6, o, seed));
            }
        }
        // A larger carrier: 100 m across, 50 m radius of curvature.
        for delta in [1e-3, 1e-6] {
            out.push(parabola(50.0, 50.0, delta, 1e-7, o, 0.5003));
        }
        // A near-double foot: past the centre of curvature, two feet
        // about to merge.
        for d in [1e-6, 1e-8] {
            let x0 = (2.0f64 * d / 3.0).sqrt();
            let eta = -(2.0 / 3.0) * x0 * d * (1.0 - 1e-3);
            out.push(parabola(1.0, 1.0, -d, eta, o, 0.5 + 0.55 * x0));
        }
        for (r, delta) in [(1.0, 1e-6), (10.0, 1e-3), (10.0, 1e-6), (500.0, 1e-3), (500.0, 1e-6)] {
            out.push(arc(r, o, delta, 0.7, 0.43));
        }
    }
    // Steep feet: points within a tenth of a nanometre of the carrier.
    for o in [[0.0, 0.0], [100.0, 100.0], [900.0, 900.0], [-900.0, 900.0]] {
        for x0 in [-0.61f64, 0.013, 0.37, 0.83] {
            let mut c = parabola(1.0, 1.0, 0.0, 0.0, o, 0.5 + x0 / 2.0 + 1e-4);
            c.name = format!("steep parabola x0={x0} o={o:?}");
            c.q = [x0 + o[0], x0 * x0 / 2.0 + 1e-10 + o[1]];
            out.push(c);
        }
        for (r, phi) in [(1.0f64, 0.3f64), (30.0, 0.9), (500.0, 1.2)] {
            let mut c = arc(r, o, 0.0, phi, 0.5);
            c.name = format!("steep arc r={r} phi={phi} o={o:?}");
            c.q = [o[0] + (r + 1e-10) * phi.cos(), o[1] + (r + 1e-10) * phi.sin()];
            out.push(c);
        }
    }
    out
}

fn hex(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

/// Prints each shallow case's search at `f64` and at `Interval`, for the
/// exact oracle. Run with `--no-capture`.
#[test]
fn shallow_feet_print_their_brackets() {
    for case in shallow_cases() {
        let carrier = bezier2(case.p, case.w);
        let q = Point3::new(case.q[0], case.q[1], 0.0);
        let speed = |a: f64, b: f64| {
            carrier.speed_hi_between_at(a, b)
        };
        let found = search(|s| carrier.ders1_at(s), q, case.seed, Some((0.0, 1.0)), speed);
        let icarrier: Curve3<Interval> = carrier.map_scalar(geom_core::lift::Embed);
        let qi = q.map(|x| Interval::from_bounds(x, x));
        let ispeed = |a: f64, b: f64| {
            icarrier
                .speed_hi_between_at(a, b)
                .structure_bracket()
                .unwrap()
                .1
        };
        let ifound = search(|s| icarrier.ders1_at(s), qi, case.seed, Some((0.0, 1.0)), ispeed);
        let show = |f: FootSearch| match f {
            FootSearch::Root(e) => format!(
                "root {} {} {} {}",
                hex(e.candidate()),
                hex(e.bracket().0),
                hex(e.bracket().1),
                hex(e.reach())
            ),
            FootSearch::End(end) => format!("end {end:?}"),
            FootSearch::Unproved { last } => format!("unproved {}", hex(last)),
        };
        let nums: Vec<String> = case
            .p
            .iter()
            .flatten()
            .chain(case.w.iter())
            .chain(case.q.iter())
            .map(|x| hex(*x))
            .collect();
        println!(
            "CASE|{}|{}|{}|{}|{}",
            case.name,
            nums.join(" "),
            hex(speed(0.4, 0.6)),
            show(found),
            show(ifound)
        );
    }
    let _ = Band::least();
}

fn nums(case: &Shallow) -> String {
    case.p
        .iter()
        .flatten()
        .chain(case.w.iter())
        .chain(case.q.iter())
        .map(|x| hex(*x))
        .collect::<Vec<_>>()
        .join(" ")
}

fn band9() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// Prints, for the oracle: (HELD) searches held to an interval whose
/// lower end stands a little off the unconstrained candidate, so a held
/// end is claimed or not beside a root a few steps inside; (ON) the
/// public reading of steep on-carrier points, the `On` parameter and its
/// reach.
#[test]
fn held_ends_and_on_readings_print() {
    for case in shallow_cases() {
        let carrier = bezier2(case.p, case.w);
        let q = Point3::new(case.q[0], case.q[1], 0.0);
        let speed = |a: f64, b: f64| carrier.speed_hi_between_at(a, b);
        if let FootSearch::Root(free) =
            search(|s| carrier.ders1_at(s), q, case.seed, Some((0.0, 1.0)), speed)
        {
            for w in [-1e-9, -1e-11, -1e-13, -1e-15, 1e-15, 1e-13, 1e-11, 1e-9] {
                let lo = free.candidate() + w;
                let held = search(|s| carrier.ders1_at(s), q, lo.max(case.seed), Some((lo, 1.0)), speed);
                let what = match held {
                    FootSearch::End(e) => format!("end {e:?}"),
                    FootSearch::Root(e) => format!("root {}", hex(e.candidate())),
                    FootSearch::Unproved { .. } => "unproved".into(),
                };
                println!("HELD|{}|{}|{}|{}|{}", case.name, nums(&case), hex(speed(0.4, 0.6)), hex(lo), what);
            }
        }
        if case.name.starts_with("steep") {
            let read = carrier.on_carrier(q, case.seed, band9());
            if let Ok(geom::OnCarrier::On { t, reach, .. }) = read {
                println!("ON|{}|{}|{}|{}|{}", case.name, nums(&case), hex(speed(0.4, 0.6)), hex(t), hex(reach));
            } else {
                println!("ONFAIL|{}|{read:?}", case.name);
            }
        }
    }
}

/// A search that stalls short of a shallow foot (Gauss–Newton's step
/// shrinks with the slope) is then bracketed about whichever stationary
/// point is nearest: printed with whether the admitted candidate is a
/// local farthest point (its gap greater than both neighbours').
#[test]
fn a_stalled_search_and_the_stationary_point_it_brackets() {
    for (delta, seed) in [(-1e-6, 0.5 + 1e-5), (-1e-4, 0.5 + 1e-4), (-1e-2, 0.5 + 1e-3), (-1e-2, 0.51)] {
        let case = parabola(1.0, 1.0, delta, 1e-12, [0.0, 0.0], seed);
        let carrier = bezier2(case.p, case.w);
        let q = Point3::new(case.q[0], case.q[1], 0.0);
        let speed = |a: f64, b: f64| carrier.speed_hi_between_at(a, b);
        let found = search(|s| carrier.ders1_at(s), q, case.seed, Some((0.0, 1.0)), speed);
        let gap = |t: f64| (carrier.eval_at(t) - q).norm();
        if let FootSearch::Root(e) = found {
            let (t, h) = (e.candidate(), 3e-3);
            let farthest = gap(t) > gap(t - h) && gap(t) > gap(t + h);
            let foot = carrier.foot(q, case.seed, band9());
            println!(
                "STALL delta={delta:e} seed={seed}: candidate {t:.12} bracket width {:.3e} reach {:.3e} farthest={farthest} gap(seed)={:.12e} gap(cand)={:.12e}; public foot seed()={:.12}",
                e.bracket().1 - e.bracket().0,
                e.reach(),
                gap(seed),
                gap(t),
                foot.seed()
            );
        } else {
            println!("STALL delta={delta:e} seed={seed}: {found:?}");
        }
    }
}

/// **A dual foot's tangent is the root's**, on curved carriers: against
/// a central difference of the `f64` foot in the point's `x`, with the
/// value channel bit for bit the `f64` build's.
#[test]
fn a_dual_foots_tangent_is_a_finite_difference_on_curved_carriers() {
    use geom_core::Dual64;
    let lift = |x: f64| Dual64::constant(x);
    let ellipse = Curve3::<f64>::ellipse(
        Point3::new(0.3, -0.2, 0.0),
        geom_core::Vec3::unit_z(),
        geom_core::Size::fixture(2.0),
        geom_core::Size::fixture(1.0),
        geom_core::Vec3::unit_x(),
    )
    .unwrap();
    let para = parabola(1.0, 1.0, 0.4, 0.2, [3.0, -2.0], 0.6);
    let rat = arc(3.0, [1.0, 2.0], 1.3, 0.7, 0.4);
    let cases: Vec<(&str, Curve3<f64>, Point3<f64>, f64)> = vec![
        ("ellipse", ellipse, Point3::new(1.9, 1.1, 0.0), 0.5),
        ("parabola", bezier2(para.p, para.w), Point3::new(para.q[0], para.q[1], 0.0), para.seed),
        ("rational arc", bezier2(rat.p, rat.w), Point3::new(rat.q[0], rat.q[1], 0.0), rat.seed),
    ];
    for (what, base, q, seed) in cases {
        let at = |x: f64| base.foot(Point3::new(x, q.y, q.z), seed, band9()).seed();
        let h = 1e-5;
        let fd = (at(q.x + h) - at(q.x - h)) / (2.0 * h);
        let dual = base.map_scalar(geom_core::lift::Stated(&lift));
        let qd = Point3::new(Dual64::variable(q.x), lift(q.y), lift(q.z));
        let foot = dual.foot(qd, lift(seed), band9());
        let on = foot.on_carrier(band9());
        let t = foot.seed();
        println!("DUAL {what}: t={} dt/dx={} fd={fd} on={on:?}", t.value, t.deriv);
        assert_eq!(t.value.to_bits(), at(q.x).to_bits(), "{what}: the value channel");
        assert!(
            (t.deriv - fd).abs() <= 1e-6 * fd.abs().max(1.0),
            "{what}: the tangent {} against the difference {fd}",
            t.deriv
        );
    }
}

/// `Curve3::speed_hi_between_at` against the speed sampled over the
/// bracket, per carrier kind: never below any sample.
#[test]
fn the_speed_bound_is_never_below_a_sampled_speed() {
    let ellipse = Curve3::<f64>::ellipse(
        Point3::new(0.3, -0.2, 0.0),
        geom_core::Vec3::unit_z(),
        geom_core::Size::fixture(2000.0),
        geom_core::Size::fixture(0.5),
        geom_core::Vec3::unit_x(),
    )
    .unwrap();
    let para = parabola(50.0, 0.01, 0.4, 0.2, [3.0, -2.0], 0.6);
    let rat = arc(300.0, [1.0, 2.0], 1.3, 0.7, 0.4);
    let mut rat_w = rat.w;
    rat_w[1] = 1e-3;
    let cases: Vec<(&str, Curve3<f64>, (f64, f64))> = vec![
        ("ellipse", ellipse, (0.0, 6.2)),
        ("parabola", bezier2(para.p, para.w), (0.0, 1.0)),
        ("rational arc", bezier2(rat.p, rat.w), (0.0, 1.0)),
        ("rational, small middle weight", bezier2(rat.p, rat_w), (0.0, 1.0)),
    ];
    for (what, c, (lo, hi)) in cases {
        let mut worst = f64::NEG_INFINITY;
        for i in 0..400 {
            let a = lo + (hi - lo) * (i as f64) / 400.0;
            for width in [1e-15, 1e-9, 1e-4, 1e-2, 0.06 * (1.0 + a.abs())] {
                let b = (a + width).min(hi);
                let bound = c.speed_hi_between_at(a, b);
                for k in 0..=16 {
                    let s = a + (b - a) * (k as f64) / 16.0;
                    let speed = c.ders1_at(s).1.norm();
                    worst = worst.max(speed / bound);
                    assert!(speed <= bound * (1.0 + 1e-12), "{what}: {speed} over {bound} at {s} in [{a}, {b}]");
                }
            }
        }
        println!("SPEED {what}: greatest sampled speed over its bound = {worst}");
    }
}

/// Inside the session box (semi-axes 800 m and 400 m) at a 1e-12 band:
/// a point of the ellipse itself, read on its own carrier.
#[test]
fn a_point_of_an_in_box_ellipse_at_a_picometre_band() {
    let ellipse = Curve3::<f64>::ellipse(
        Point3::new(0.0, 0.0, 0.0),
        geom_core::Vec3::unit_z(),
        geom_core::Size::fixture(800.0),
        geom_core::Size::fixture(400.0),
        geom_core::Vec3::unit_x(),
    )
    .unwrap();
    for zero in [1e-9, 1e-12] {
        let band = Band::new(zero, 10.0 * zero).unwrap();
        for t in [0.3, 1.2, 2.9, 5.0, 6.1] {
            let q = ellipse.eval_at(t);
            let foot = ellipse.foot(q, t + 1e-3, band);
            println!("ONBOX zero={zero:e} t={t}: gap={:e} {:?}", foot.gap(), foot.on_carrier(band).map(|on| match on {
                geom::OnCarrier::On { reach, .. } => format!("On reach={reach:e}"),
                geom::OnCarrier::Off => "Off".into(),
            }).map_err(|e| e.escalation().map(|d| d.predicate)));
        }
    }
}

/// The exact sign of the along-residual `C′·(q − C)` of a rational
/// quadratic Bézier at `t`: of `Σ (N′W − NW′)·(qW − N)`, whose sign is the
/// residual's since `W > 0` (the exact rational oracle, `exact_q`).
fn exact_residual_sign(case: &Shallow, t: f64) -> i32 {
    use crate::exact_q::Q;
    let f = Q::from_f64;
    let (t, one, two) = (f(t), f(1.0), f(2.0));
    let s = one.sub(&t);
    let basis = [s.mul(&s), two.mul(&s).mul(&t), t.mul(&t)];
    let w: Vec<Q> = case.w.iter().map(|x| f(*x)).collect();
    let sum = |c: &dyn Fn(usize) -> Q| {
        (0..3).fold(f(0.0), |acc, i| acc.add(&basis[i].mul(&c(i))))
    };
    // A quadratic's derivative: `2[(c1 − c0)(1 − t) + (c2 − c1)t]`.
    let der = |c: &dyn Fn(usize) -> Q| {
        two.mul(&c(1).sub(&c(0)).mul(&s).add(&c(2).sub(&c(1)).mul(&t)))
    };
    let weight = |i: usize| w[i].clone();
    let (big_w, big_wd) = (sum(&weight), der(&weight));
    let g = (0..2).fold(f(0.0), |acc, k| {
        let num = |i: usize| w[i].mul(&f(case.p[i][k]));
        let (n, nd) = (sum(&num), der(&num));
        let tangent = nd.mul(&big_w).sub(&n.mul(&big_wd));
        let offset = f(case.q[k]).mul(&big_w).sub(&n);
        acc.add(&tangent.mul(&offset))
    });
    match g.cmp_f64(0.0) {
        core::cmp::Ordering::Less => -1,
        core::cmp::Ordering::Equal => 0,
        core::cmp::Ordering::Greater => 1,
    }
}

/// **The bracket the search calls proved changes sign exactly**, at
/// `f64`: the exact residual of the carrier the stored numbers state has
/// opposite signs at the bracket's two ends (or is zero at one), on
/// shallow feet (a point near the centre of curvature), near-double
/// feet, and steep feet of points on carriers far from the origin. Red
/// where the sign change is the `f64` sign of a rounded product.
#[test]
fn the_bracket_called_proved_changes_sign_exactly_at_f64() {
    let mut failed = Vec::new();
    let cases = shallow_cases();
    for case in &cases {
        let carrier = bezier2(case.p, case.w);
        let q = Point3::new(case.q[0], case.q[1], 0.0);
        let speed = |a: f64, b: f64| carrier.speed_hi_between_at(a, b);
        if let FootSearch::Root(found) =
            search(|s| carrier.ders1_at(s), q, case.seed, Some((0.0, 1.0)), speed)
        {
            let (a, b) = found.bracket();
            if exact_residual_sign(case, a) * exact_residual_sign(case, b) > 0 {
                failed.push(case.name.clone());
            }
        }
    }
    assert!(
        failed.is_empty(),
        "{} of {} brackets hold no exact sign change: {failed:#?}",
        failed.len(),
        cases.len()
    );
}

/// **A held end is the foot only where the exact residual does not
/// point into the interval**, at `f64`: red where the end's sign is the
/// `f64` sign of a rounded residual.
#[test]
fn a_held_end_is_claimed_only_where_the_exact_residual_points_out_at_f64() {
    let mut failed = Vec::new();
    let mut ends = 0;
    for case in &shallow_cases() {
        let carrier = bezier2(case.p, case.w);
        let q = Point3::new(case.q[0], case.q[1], 0.0);
        let speed = |a: f64, b: f64| carrier.speed_hi_between_at(a, b);
        let FootSearch::Root(free) =
            search(|s| carrier.ders1_at(s), q, case.seed, Some((0.0, 1.0)), speed)
        else {
            continue;
        };
        for w in [-1e-9, -1e-11, -1e-13, -1e-15, 1e-15, 1e-13, 1e-11, 1e-9] {
            let lo = free.candidate() + w;
            let held = search(|s| carrier.ders1_at(s), q, lo.max(case.seed), Some((lo, 1.0)), speed);
            if matches!(held, FootSearch::End(geom::one_foot::HeldEnd::Lo)) {
                ends += 1;
                if exact_residual_sign(case, lo) > 0 {
                    failed.push(format!("{} held from {lo:e}", case.name));
                }
            }
        }
    }
    assert!(
        failed.is_empty(),
        "{} of {ends} held ends stand where the exact residual points into the interval: {failed:#?}",
        failed.len()
    );
}
