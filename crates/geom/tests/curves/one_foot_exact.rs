//! **The one foot (`geom::one_foot`) against an exact rational oracle**:
//! what its search owes at `f64`, on shallow feet (a point near the
//! centre of curvature), near-double feet and steep feet of points on
//! carriers far from the origin, rational quadratics whose along-residual
//! is read exactly ([`exact_residual_sign`]). Built with
//! `ONE_FOOT_MUTANT` naming a site of `geom::one_foot::MUTANT_SITES`, the
//! row each site names in its doc goes red.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::one_foot::{FootSearch, search};
use geom::{Curve3, NurbsCurve3};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3};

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

struct Shallow {
    name: String,
    p: [[f64; 2]; 3],
    w: [f64; 3],
    q: [f64; 2],
    seed: f64,
}

/// The parabola `y = x²/(2ρ)` over `x ∈ [−l, l]`, moved by `o`, and a
/// point `delta` short of its vertex's centre of curvature, `eta` aside.
fn parabola(l: f64, rho: f64, delta: f64, eta: f64, o: [f64; 2], seed: f64) -> Shallow {
    let h = l * l / (2.0 * rho);
    Shallow {
        name: format!("parabola l={l:e} rho={rho:e} delta={delta:e} eta={eta:e} o={o:?}"),
        p: [
            [-l + o[0], h + o[1]],
            [o[0], -h + o[1]],
            [l + o[0], h + o[1]],
        ],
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

fn shallow_cases() -> Vec<Shallow> {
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
        for (r, delta) in [
            (1.0, 1e-6),
            (10.0, 1e-3),
            (10.0, 1e-6),
            (500.0, 1e-3),
            (500.0, 1e-6),
        ] {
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
            c.q = [
                o[0] + (r + 1e-10) * phi.cos(),
                o[1] + (r + 1e-10) * phi.sin(),
            ];
            out.push(c);
        }
    }
    out
}

fn band9() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// The one search at `f64`, posed against the session box.
fn searched(
    carrier: &Curve3<f64>,
    q: Point3<f64>,
    seed: f64,
    hold: Option<(f64, f64)>,
) -> FootSearch {
    geom::one_foot::with_reads(carrier, |reads| {
        search(
            reads,
            q,
            seed,
            hold,
            band9(),
            geom_core::tolerance::SESSION_BOX_EXTENT,
        )
    })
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
    let sum = |c: &dyn Fn(usize) -> Q| (0..3).fold(f(0.0), |acc, i| acc.add(&basis[i].mul(&c(i))));
    // A quadratic's derivative: `2[(c1 − c0)(1 − t) + (c2 − c1)t]`.
    let der =
        |c: &dyn Fn(usize) -> Q| two.mul(&c(1).sub(&c(0)).mul(&s).add(&c(2).sub(&c(1)).mul(&t)));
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

/// How far, in parameter, the exact root of `case` lies outside `(a, b)`:
/// zero where the exact residual changes sign across it (or is zero at
/// an end), else the distance from the end whose sign matches the other's
/// to the first float past it where the exact sign flips.
fn exact_off(case: &Shallow, (a, b): (f64, f64)) -> f64 {
    let (sa, sb) = (exact_residual_sign(case, a), exact_residual_sign(case, b));
    if sa * sb <= 0 {
        return 0.0;
    }
    // The residual falls through a foot: positive before it, so a
    // positive pair stands before the root and a negative pair after it.
    let (from, dir) = if sa > 0 { (b, 1.0) } else { (a, -1.0) };
    let mut step = (1.0 + from.abs()).next_up() - (1.0 + from.abs());
    let mut x = from;
    for _ in 0..200 {
        x = from + dir * step;
        if exact_residual_sign(case, x) != sa {
            break;
        }
        step *= 2.0;
    }
    (x - from).abs()
}

/// The steep claim's allowance: the pose's rounding lever `L ÷ s` in
/// a short chain's units (`SHORT_CHAIN_ULPS` units of `UNIT_ROUNDOFF`,
/// half the posed reading's rounding budget). A test
/// oracle, not the run's ε (listed in `scripts/gates/bare-rounding-sites.tsv`).
fn steep_allowance(lever: f64) -> f64 {
    geom_core::running::SHORT_CHAIN_ULPS * geom_core::running::UNIT_ROUNDOFF * lever
}

/// **The bracket the search shows holds the exact foot, as its pose
/// claims**, at `f64` on every case:
///
/// - a **shallow** bracket (ends decided past the band) holds an exact
///   sign change of the residual of the carrier the stored numbers state;
/// - a **steep** bracket (two adjacent floats, read as real numbers)
///   claims the root to within the pose's rounding lever `L ÷ s`, which
///   the band's headroom carries and the reach does not: the exact root
///   lies within a few units in the last place of the lever of it,
///   measured along the carrier.
///
/// Red under `ONE_FOOT_MUTANT=unposed-sign` (every bracket posed steep:
/// a shallow foot's lever passes the reach it was posed against). Green
/// under `ONE_FOOT_MUTANT=steep-narrower`, which shows the steep claim is
/// not exact containment.
#[test]
fn the_bracket_shown_holds_the_exact_foot_as_its_pose_claims_at_f64() {
    let mut failed = Vec::new();
    let cases = shallow_cases();
    for case in &cases {
        let carrier = bezier2(case.p, case.w);
        let q = Point3::new(case.q[0], case.q[1], 0.0);
        if let FootSearch::Root(found) = searched(&carrier, q, case.seed, Some((0.0, 1.0))) {
            let (a, b) = found.bracket();
            let off = exact_off(case, (a, b));
            let metres = off * carrier.speed_hi_between_at((a - off).max(0.0), (b + off).min(1.0));
            let holds = match found.posed() {
                // Posed steep only where the lever is within the reach it
                // was posed against.
                geom::one_foot::Posed::Steep => {
                    found.lever() <= geom_core::tolerance::SESSION_BOX_EXTENT
                        && metres <= steep_allowance(found.lever())
                }
                geom::one_foot::Posed::Shallow | geom::one_foot::Posed::Proved => off == 0.0,
            };
            if !holds {
                failed.push(format!(
                    "{}: {:?}, the exact root {metres:e} m outside, lever {:e}",
                    case.name,
                    found.posed(),
                    found.lever()
                ));
            }
        }
    }
    assert!(
        failed.is_empty(),
        "{} of {} brackets miss the exact foot past their claim: {failed:#?}",
        failed.len(),
        cases.len()
    );
}

/// The pose's lever `L ÷ s` at a held end `t` ([`geom::one_foot`]'s
/// `steep`), NaN where its slope rises: what a steep end's claim is read
/// to within.
fn held_lever(carrier: &Curve3<f64>, q: Point3<f64>, t: f64) -> f64 {
    geom::one_foot::with_reads(carrier, |reads| {
        let (c, d1, d2) = (reads.jet)(t);
        let gp = d2.dot(q - c) - d1.dot(d1);
        let s = -gp / d1.dot(d1);
        if s > 0.0 {
            ((reads.far)(t, t) + (q - c).norm()) / s
        } else {
            f64::NAN
        }
    })
}

/// **A held end is the foot only where the exact residual does not
/// point into the interval, as its pose claims**, at `f64`, with the
/// interval's lower end a little either side of the free foot: a
/// shallow end's residual is decided past the band, so the exact one
/// points out; a steep end is read as a real number, so the exact root
/// stands inside it by no more than the pose's rounding lever. Red under
/// `ONE_FOOT_MUTANT=held-end-unproved`.
#[test]
fn a_held_end_is_claimed_only_where_the_exact_residual_points_out_at_f64() {
    let mut failed = Vec::new();
    let mut ends = 0;
    for case in &shallow_cases() {
        let carrier = bezier2(case.p, case.w);
        let q = Point3::new(case.q[0], case.q[1], 0.0);
        let FootSearch::Root(free) = searched(&carrier, q, case.seed, Some((0.0, 1.0))) else {
            continue;
        };
        for w in [-1e-9, -1e-11, -1e-13, -1e-15, 1e-15, 1e-13, 1e-11, 1e-9] {
            let lo = free.candidate() + w;
            let held = searched(&carrier, q, lo.max(case.seed), Some((lo, 1.0)));
            if matches!(held, FootSearch::End(geom::one_foot::HeldEnd::Lo)) {
                ends += 1;
                if exact_residual_sign(case, lo) > 0 {
                    // A steep end is read as a real number: the exact root
                    // stands inside it by no more than the pose's lever
                    // allows.
                    let off = exact_off(case, (lo, lo));
                    let lever = held_lever(&carrier, q, lo);
                    let metres = off * carrier.speed_hi_between_at(lo, lo + off);
                    if metres
                        .partial_cmp(&steep_allowance(lever))
                        .is_none_or(core::cmp::Ordering::is_gt)
                    {
                        failed.push(format!(
                            "{} held from {lo:e}: the exact root {metres:e} m inside, lever {lever:e}",
                            case.name
                        ));
                    }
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

/// **A stalled search admits no farthest point, and a foot is never
/// farther than its seed**: on a parabola with the point past its
/// vertex's centre of curvature, the vertex is a farthest point between
/// two feet; from seeds about it, the public foot's gap is no greater
/// than the seed's by more than the band's zero (within it the two are
/// one place, and the admitted one is kept), and where the search admits
/// a candidate it is no farthest point (its gap is no greater than at a
/// step either side).
#[test]
fn a_stalled_search_admits_no_farthest_point() {
    for (delta, seed) in [
        (-1e-6, 0.5 + 1e-5),
        (-1e-4, 0.5 + 1e-4),
        (-1e-2, 0.5 + 1e-3),
        (-1e-2, 0.51),
    ] {
        let case = parabola(1.0, 1.0, delta, 1e-12, [0.0, 0.0], seed);
        let carrier = bezier2(case.p, case.w);
        let q = Point3::new(case.q[0], case.q[1], 0.0);
        let gap = |t: f64| (carrier.eval_at(t) - q).norm();
        if let FootSearch::Root(e) = searched(&carrier, q, seed, Some((0.0, 1.0))) {
            let (t, h) = (e.candidate(), 3e-3);
            assert!(
                !(gap(t) > gap(t - h) && gap(t) > gap(t + h)),
                "delta {delta:e}, seed {seed}: admitted a farthest point at {t}"
            );
        }
        let foot = carrier.foot(q, seed, band9());
        assert!(
            foot.gap() <= gap(seed) + band9().zero(),
            "delta {delta:e}, seed {seed}: the foot's gap {} past its seed's {}",
            foot.gap(),
            gap(seed)
        );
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
        (
            "parabola",
            bezier2(para.p, para.w),
            Point3::new(para.q[0], para.q[1], 0.0),
            para.seed,
        ),
        (
            "rational arc",
            bezier2(rat.p, rat.w),
            Point3::new(rat.q[0], rat.q[1], 0.0),
            rat.seed,
        ),
    ];
    for (what, base, q, seed) in cases {
        let at = |x: f64| base.foot(Point3::new(x, q.y, q.z), seed, band9()).seed();
        let h = 1e-5;
        let fd = (at(q.x + h) - at(q.x - h)) / (2.0 * h);
        let dual = base.fixture_at(geom_core::lift::Stated(&lift));
        let qd = Point3::new(Dual64::variable(q.x), lift(q.y), lift(q.z));
        let foot = dual.foot(qd, lift(seed), band9());
        let on = foot.on_carrier(band9());
        let t = foot.seed();
        println!(
            "DUAL {what}: t={} dt/dx={} fd={fd} on={on:?}",
            t.value, t.deriv
        );
        assert_eq!(
            t.value.to_bits(),
            at(q.x).to_bits(),
            "{what}: the value channel"
        );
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
        (
            "rational, small middle weight",
            bezier2(rat.p, rat_w),
            (0.0, 1.0),
        ),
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
                    assert!(
                        speed <= bound * (1.0 + 1e-12),
                        "{what}: {speed} over {bound} at {s} in [{a}, {b}]"
                    );
                }
            }
        }
        println!("SPEED {what}: greatest sampled speed over its bound = {worst}");
    }
}

/// **A point of an in-box ellipse is admitted at its own parameter at a
/// picometre band**, posed against the run's rounding reach: an ellipse
/// of semi-axes 800 m and 400 m about the origin, its own points read at
/// five parameters. Its lever (up to 1600 m) passes the session box, so
/// a caller holding only a band poses it shallow; read through the run's
/// `R` ([`geom_core::Tol::rounding_reach`], about 2.5e6 m at the witness
/// tolerance) it is steep, and its reach is the adjacent floats', well
/// inside the 1e-12 zero.
#[test]
fn a_point_of_an_in_box_ellipse_is_admitted_at_a_picometre_band() {
    let ellipse = Curve3::<f64>::ellipse(
        Point3::new(0.0, 0.0, 0.0),
        geom_core::Vec3::unit_z(),
        geom_core::Size::fixture(800.0),
        geom_core::Size::fixture(400.0),
        geom_core::Vec3::unit_x(),
    )
    .unwrap();
    let reach = geom_core::Tol::witness().rounding_reach().get();
    for zero in [1e-9, 1e-12] {
        let band = Band::new(zero, 10.0 * zero).unwrap();
        for t in [0.3, 1.2, 2.9, 5.0, 6.1] {
            let q = ellipse.eval_at(t);
            match ellipse.settle_foot(q, t + 1e-3, None, band, reach) {
                Ok(geom::one_foot::Settled::Admitted { t: at, along }) => {
                    let along = geom_core::test_support::metres_of(along);
                    let gap = (ellipse.eval_at(at) - q).norm();
                    assert!(
                        gap + along < zero,
                        "zero {zero:e}, t {t}: gap {gap:e} and reach {along:e} pass the zero"
                    );
                }
                other => panic!("zero {zero:e}, t {t}: {other:?}"),
            }
        }
    }
}
