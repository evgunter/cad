//! **The normal at a spline chart's collapsed side** ([`at_corner`]): a pole,
//! where a whole side of the knot rectangle is one stored point
//! ([`crate::chart_singularity::collapsed_sides`]).
//!
//! `S_u × S_v` vanishes along such a side, so the jet there has no normal to
//! read. The surface may have one: the limit of its normals as the side is
//! come to. Along a side `v = c` that limit is the direction of `S_uv × S_v`,
//! and both of those are read off the net's second row alone. The chart leaves
//! the point, at the side's place `s`, along
//!
//! ```text
//! q(s) = Σ wᵢ·Nᵢ(s)·dᵢ,   dᵢ = Pᵢ − pole,
//! ```
//!
//! `Pᵢ` and `wᵢ` the second row and its weights, up to a positive factor, and
//! the limit is the direction of `q × q′`, its sign the side's.
//!
//! **It is one normal of the whole side, or none.** At a cone's apex the limit
//! exists at every `s` and turns with it, so no one normal is the point's; at
//! a chart that folds back over itself about the point it flips. Neither shows
//! at one `s`. So the reading is of the whole side at once:
//!
//! ```text
//! q × q′ = Σ_{i<j} wᵢ·wⱼ·(Nᵢ·Nⱼ′ − Nⱼ·Nᵢ′)·(dᵢ × dⱼ),
//! ```
//!
//! and every coefficient is nonnegative: the weights are positive, and the
//! B-spline basis is totally positive (`Nⱼ/Nᵢ` never falls where `j > i`). So over a knot span the limit
//! lies in the cone of the products `dᵢ × dⱼ` of the span's own rows, and
//! where every product of every span points one way, to the band, that way is
//! the normal at every place of the side.
//!
//! The products of a span that turns half a turn or more do not point one way
//! though the limit does, so the row is cut into pieces, by knot insertion,
//! which changes no point of `q`, and read again ([`LADDER`]).

use geom::{NurbsCurve3, NurbsSurface};
use geom_core::k_stats::{Magnitude, decide_magnitude, one_sided};
use geom_core::ladder::{Answering, Rung, climb};
use geom_core::spline::algebra::split_points;
use geom_core::{Band, Decide, Lever, Margin, Point3, SizedPass, UnitVec3, Vec3, is_exact_zero};

use crate::dihedral_side::{CreaseReading, SideRead};
use crate::ssi::{ChartAxis, ChartEnd, ChartSide};

/// The pieces each knot span of the side is read in, coarsest first. A span
/// of a whole turn, the widest a chart of one turn has, turns less than half
/// a turn over a quarter of itself unless its speed is very uneven.
// work-bound: cap — the side reads no one normal, and the corner refuses `Crease` as at an apex
const LADDER: [usize; 4] = [1, 2, 4, 8];

/// **The outward chart normal at a corner `(u, v)` that is at a collapsed side
/// of `chart`**, before the face's sense; `None` where the corner is at no
/// such side, or at two at once, which is no one side's point.
///
/// The corner is at the side where its point is at the side's and its own
/// parameter is, both decided zero: a chart may come back to its pole on
/// another sheet, and a corner in band of the side is not at it.
///
/// `reach` levers how far two directions of the normal are apart.
///
/// # Errors
///
/// The [`CreaseReading`] of a side with no one normal: its distance from the
/// corner, zero, where the normal turns along it or the net has no two
/// directions there to read one from; or, in band, that turn.
pub(crate) fn at_corner<T: Decide>(
    chart: &NurbsSurface<T>,
    (u, v): (T, T),
    reach: Lever<T>,
    band: Band,
) -> Option<Result<Vec3<T>, CreaseReading>> {
    let sides = crate::chart_singularity::collapsed_sides(chart);
    if sides.is_empty() {
        return None;
    }
    let jet = chart.ders(u, v);
    let mut at = sides.into_iter().filter_map(|(side, pole)| {
        let (own, ends, speed) = match side.fixed {
            ChartAxis::U => (u, chart.knot_values_u().domain(), jet.du.norm()),
            ChartAxis::V => (v, chart.knot_values_v().domain(), jet.dv.norm()),
        };
        let end = match side.end {
            ChartEnd::Low => ends.0,
            ChartEnd::High => ends.1,
        };
        let off = (jet.point - pole).norm().max((own - end).abs() * speed);
        let at_it = one_sided(
            SideRead::Regular,
            Margin::of(off),
            band,
            "a corner not shown to be at the side reads its own jet, which has no normal there",
        );
        if at_it.prunes(SizedPass::Zero).is_none() {
            // Over a box, some corners may be at the side.
            let _ = at_it.answers(SizedPass::Zero);
            return None;
        }
        (at_it.rests().ok()).map(|read| (side, pole, read.margin))
    });
    let (side, pole, reading) = at.next()?;
    if at.next().is_some() {
        return None;
    }
    let read = of_side(chart, side, pole, reach, band).unwrap_or(Err(Ok(reading)));
    Some(read.map(UnitVec3::get))
}

/// The one normal of `side`, whose point is `pole`, at every place along it,
/// or in band the turn it was read by; `None` where there is none.
fn of_side<T: Decide>(
    chart: &NurbsSurface<T>,
    side: ChartSide,
    pole: Point3<T>,
    reach: Lever<T>,
    band: Band,
) -> Option<Result<UnitVec3<T>, CreaseReading>> {
    let leaving = second_row(chart, side)?;
    // `S_u × S_v` runs along `q × q′` beside a low `u` or a high `v`, and
    // against it beside the other two.
    let along = (side.fixed == ChartAxis::V) == (side.end == ChartEnd::High);
    // any-climb: proof — one-normal: a rung answers only where every product
    // points one way to the band, and then the limit does at each place of the
    // side (module docs), so any two that answer hold the one normal.
    let read = climb(Answering::Any, LADDER, |pieces| {
        let knots = leaving.knot_values();
        let Some(runs) = knots.breakpoint_values() else {
            return Rung::Passes;
        };
        let at: Vec<f64> = (runs.windows(2))
            .flat_map(|run| split_points(run[0], run[1], pieces).chain([run[1]]))
            .collect();
        let held: Vec<_> = runs
            .iter()
            .copied()
            .zip(knots.runs().map(|(_, m)| m))
            .collect();
        let add = apart((&held, knots.degree()), &at[..at.len() - 1]);
        match leaving.refine_knots(&add) {
            Ok(row) => Rung::of_reading(one_way(&row, pole, reach, band)),
            Err(_) => Rung::Passes,
        }
    });
    match read.into_reading() {
        Ok(way) => way.map(|n| Ok(if along { n } else { -n })),
        Err(diag) => Some(Err(Err(diag))),
    }
}

/// **What to insert into knots of runs `held` and this degree to cut a net
/// apart at each of `at`**, inside the domain and rising: each to the full
/// multiplicity, so that the pieces between two of them share no control point
/// but at the cut, and the control points of a piece reach no further than the
/// piece's own blossom.
pub(crate) fn apart((held, degree): (&[(f64, usize)], usize), at: &[f64]) -> Vec<f64> {
    let there = |x: f64| held.iter().find(|&&(k, _)| k == x).map_or(0, |&(_, m)| m);
    (at.iter())
        .flat_map(|&x| core::iter::repeat_n(x, degree.saturating_sub(there(x))))
        .collect()
}

/// The net's row next to `side`, as a curve along it.
fn second_row<T: Decide>(chart: &NurbsSurface<T>, side: ChartSide) -> Option<NurbsCurve3<T>> {
    let (nu, nv) = chart.control_counts();
    let (count, across, knots) = match side.fixed {
        ChartAxis::U => (nv, nu, chart.knot_values_v()),
        ChartAxis::V => (nu, nv, chart.knot_values_u()),
    };
    let next = match side.end {
        ChartEnd::Low => 1,
        ChartEnd::High => across.checked_sub(2)?,
    };
    let index = |k: usize| match side.fixed {
        ChartAxis::U => next * nv + k,
        ChartAxis::V => k * nv + next,
    };
    let control = (0..count).map(|k| chart.control().get(index(k)).copied());
    let weights = (0..count).map(|k| chart.held_weights().get(index(k)).copied());
    NurbsCurve3::new(
        knots.clone(),
        control.collect::<Option<_>>()?,
        weights.collect::<Option<_>>()?,
    )
    .ok()
}

/// One rung: the direction every product `dᵢ × dⱼ` of `row`'s spans points,
/// to the band (module docs). `None` where one is decided to point another
/// way, and where a span's rays are not decided apart, so its products are
/// too short to point.
///
/// Two rows that are one stored ray have a product of exactly zero, which
/// adds nothing to the sum and is not read.
fn one_way<T: Decide>(
    row: &NurbsCurve3<T>,
    pole: Point3<T>,
    reach: Lever<T>,
    band: Band,
) -> Result<Option<UnitVec3<T>>, geom_core::Indeterminate> {
    let rays: Vec<Vec3<T>> = row.control().iter().map(|&p| p - pole).collect();
    let structure = row.knot_values().structure();
    let degree = structure.degree();
    // Per nonempty span, its products, each with the distance of the shorter
    // ray's end from the longer ray.
    let mut spans: Vec<Vec<(Vec3<T>, T)>> = Vec::new();
    for span in (structure.first_span()..=structure.last_span())
        .filter(|&span| structure.span_is_nonempty(span))
    {
        let Some(rays) = rays.get(span - degree..=span) else {
            return Ok(None);
        };
        let mut products = Vec::new();
        for (j, &b) in rays.iter().enumerate() {
            for &a in &rays[..j] {
                let c = a.cross(b);
                if !is_exact_zero(c.norm()) {
                    products.push((c, c.norm() / a.norm().max(b.norm())));
                }
            }
        }
        spans.push(products);
    }
    let sum = (spans.iter().flatten()).fold(Vec3::zero(), |sum, &(c, _)| sum + c);
    let way = UnitVec3::along(sum);
    // Every span opens: the farthest of its rays' ends off another ray, of the
    // span that opens least.
    let opens = (spans.iter())
        .map(|products| {
            products
                .iter()
                .fold(T::zero(), |far, &(_, off)| far.max(off))
        })
        .reduce(T::min);
    let Some(opens) = opens else {
        return Ok(None);
    };
    let opens = decide_magnitude(SideRead::PoleOpens, Margin::of(opens), band);
    if opens.map_err(geom_core::Escalation::erased)? == Magnitude::Zero {
        return Ok(None);
    }
    // The widest turn is read alone: where it is in band no other is past it.
    let turn = (spans.iter().flatten())
        .map(|&(c, _)| (c.normalize() - way.get()).norm())
        .fold(T::zero(), T::max);
    let turns = decide_magnitude(SideRead::PoleTurn, Margin::levered(turn, reach), band);
    if turns.map_err(geom_core::Escalation::erased)? == Magnitude::Positive {
        return Ok(None);
    }
    Ok(Some(way))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom::NurbsSurface;
    use geom_core::spline::{KnotVector, Knots};
    use geom_core::test_support::fixture_lever;
    use geom_core::{Band, Point3, Real, Tol, Vec3};

    use super::at_corner;
    use crate::dihedral_side::CreaseReading;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// Bézier in `u` and `v`, `rows[j]` the net's row at the `j`-th place of
    /// `v`, each a point and its weight.
    fn patch(rows: &[Vec<([f64; 3], f64)>]) -> NurbsSurface<f64> {
        let bezier = |n: usize| Knots::from(KnotVector::bezier(n - 1, (0.0, 1.0)).unwrap());
        let (nu, nv) = (rows[0].len(), rows.len());
        let of = |i: usize| rows[i % nv][i / nv];
        let point = |i: usize| of(i).0;
        NurbsSurface::new(
            bezier(nu),
            bezier(nv),
            (0..nu * nv)
                .map(|i| Point3::new(point(i)[0], point(i)[1], point(i)[2]))
                .collect(),
            (0..nu * nv).map(|i| of(i).1).collect(),
        )
        .unwrap()
    }

    /// A wall from the point `(0, 0, 0)` at `v = 0`, its second row at the
    /// azimuths `turns` (in quarters), a metre out and `rise` up, under
    /// `weights`, and a third row above that.
    fn fan(turns: &[f64], weights: &[f64], rise: f64) -> NurbsSurface<f64> {
        let row = |r: f64, z: f64| {
            (turns.iter().zip(weights))
                .map(|(q, &w)| {
                    let (s, c) = (q * core::f64::consts::FRAC_PI_2).sin_cos();
                    ([r * c, r * s, z], w)
                })
                .collect::<Vec<_>>()
        };
        patch(&[row(0.0, 0.0), row(1.0, rise), row(1.2, rise + 0.7)])
    }

    fn read(net: &NurbsSurface<f64>, at: (f64, f64)) -> Option<Result<Vec3<f64>, CreaseReading>> {
        at_corner(net, at, fixture_lever(1.0), band())
    }

    /// The four charts of one surface with `net`'s pole at a side of each,
    /// with the pole's own corner in each and whether the chart's normal is
    /// `net`'s.
    fn charts(net: &NurbsSurface<f64>) -> [(NurbsSurface<f64>, (f64, f64), bool); 4] {
        let down = net.reversed_v();
        let end = down.knot_values_v().domain().1;
        [
            (net.clone(), (0.4, 0.0), true),
            (down.clone(), (0.4, end), false),
            (net.transposed(), (0.0, 0.4), false),
            (down.transposed(), (end, 0.4), true),
        ]
    }

    /// **At a smooth pole the corner reads the surface's normal**, at each side
    /// of the chart, whatever the second row's weights are, and as the chart's
    /// own normal beside the pole does. Red against: the sign taken without the
    /// side; the products taken of one place alone, which the uneven row and
    /// the whole turn both pass, is `a_side_whose_normal_turns_reads_none`'s.
    #[test]
    fn a_smooth_pole_reads_its_normal_on_every_side() {
        let h = core::f64::consts::FRAC_1_SQRT_2;
        for (what, net) in [
            ("a quarter", fan(&[0.0, 0.5, 1.0], &[1.0, h, 1.0], 0.0)),
            (
                "uneven weights",
                fan(&[0.0, 0.3, 1.0], &[2.0, 0.4, 0.7], 0.0),
            ),
            // Rows half a turn apart and more: the span has to be cut.
            (
                "half a turn",
                fan(&[0.0, 0.7, 1.3, 2.0], &[1.0, 0.4, 0.4, 1.0], 0.0),
            ),
            (
                "most of a turn",
                fan(&[0.0, 0.7, 1.4, 2.1, 2.8, 3.5], &[1.0; 6], 0.0),
            ),
        ] {
            for (chart, at, along) in charts(&net) {
                let got = read(&chart, at).expect("a pole").expect(what);
                // The fan turns counter-clockwise from a low side.
                let want = if along { -1.0 } else { 1.0 };
                assert!(
                    (got - Vec3::new(0.0, 0.0, want)).norm() < 1e-14,
                    "{what}: {got:?}"
                );
            }
            let beside = net.ders(0.4, 1e-6);
            let beside = beside.du.cross(beside.dv).normalize();
            assert!((beside.z + 1.0).abs() < 1e-6, "{what}: {beside:?}");
        }
    }

    /// **A side whose normal turns, folds or is not there reads none**, and as
    /// a decided distance, zero, from the pole. Red against: a normal read at
    /// the corner's own place, which each of the first two has.
    #[test]
    fn a_side_whose_normal_turns_reads_none() {
        let mut pinched = fan(&[0.0, 0.5, 1.0], &[1.0; 3], 0.0);
        pinched = pinched.map_points(|p| if p.z == 0.0 { Point3::origin() } else { p });
        for (what, net) in [
            ("a cone's apex", fan(&[0.0, 0.5, 1.0], &[1.0; 3], 0.6)),
            ("a fold", fan(&[0.0, 1.2, -0.2, 1.0], &[1.0; 4], 0.0)),
            ("one ray", fan(&[0.3, 0.3, 0.3], &[1.0; 3], 0.0)),
            ("a second row on the pole", pinched),
        ] {
            for (chart, at, _) in charts(&net) {
                let got = read(&chart, at).expect("a pole");
                assert!(matches!(got, Err(Ok(_))), "{what}: {got:?}");
            }
        }
    }

    /// A turn in the band is undecided, and past it on either side is read.
    #[test]
    fn a_turn_in_the_band_is_undecided() {
        let b = band();
        let at = |rise: f64| read(&fan(&[0.0, 0.5, 1.0], &[1.0; 3], rise), (0.4, 0.0)).unwrap();
        assert!(at(0.1 * b.zero()).is_ok());
        let mid = (b.zero() * b.escalate()).sqrt();
        assert!(matches!(at(mid), Err(Err(_))), "{:?}", at(mid));
        assert!(matches!(at(100.0 * b.escalate()), Err(Ok(_))));
    }

    /// **A corner beside a pole is not at it**, in the band of it or past, and
    /// one of a wall with two poles is at its own. Red against: the side taken
    /// by the point alone, or by the parameter alone.
    #[test]
    fn a_corner_beside_a_pole_is_not_at_it() {
        let b = band();
        let net = fan(&[0.0, 0.5, 1.0], &[1.0; 3], 0.0);
        // Two metres of the second row's reach for a unit of `v`.
        for off in [5.0 * b.zero(), 100.0 * b.escalate()] {
            assert!(read(&net, (0.4, off / 2.0)).is_none(), "{off:e} off");
        }
        assert!(read(&net, (0.4, 0.05 * b.zero())).is_some());
        // Both ends of `v` at one point: each corner reads its own side.
        let row = |r: f64, z: f64| vec![([r, 0.0, z], 1.0), ([r, r, z], 1.0), ([0.0, r, z], 1.0)];
        let both = patch(&[
            row(0.0, 0.0),
            row(1.0, 0.0),
            row(2.0, 1.0),
            row(1.0, 0.0),
            row(0.0, 0.0),
        ]);
        let [low, high] = [0.0, 1.0].map(|v| read(&both, (0.4, v)).unwrap().unwrap());
        assert!(
            (low.z + 1.0).abs() < 1e-14 && (high.z - 1.0).abs() < 1e-14,
            "{low:?} {high:?}"
        );
        // A chart that is regular everywhere has no pole.
        assert!(read(&patch(&[row(1.0, 0.0), row(1.0, 1.0)]), (0.4, 0.0)).is_none());
    }

    /// The same reading at an enclosure: a pole's normal is held.
    #[test]
    fn at_an_enclosure_the_normal_is_held() {
        let h = core::f64::consts::FRAC_1_SQRT_2;
        let net = fan(&[0.0, 0.5, 1.0], &[1.0, h, 1.0], 0.0);
        let net = net.fixture_at(geom_core::Interval::from_f64);
        let at = (
            geom_core::Interval::from_f64(0.4),
            geom_core::Interval::from_f64(0.0),
        );
        let one = geom_core::Interval::from_f64(1.0);
        let got = at_corner(&net, at, fixture_lever(one), band())
            .unwrap()
            .unwrap();
        let z = geom_core::interval::certified_hi(got.z);
        assert!((z + 1.0).abs() < 1e-12, "{got:?}");
    }
}
