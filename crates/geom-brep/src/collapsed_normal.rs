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
//! though the limit does, so the row is refined, which changes no point of
//! `q`, and read again ([`LADDER`]).

use geom::{NurbsCurve3, NurbsSurface};
use geom_core::k_stats::Magnitude;
use geom_core::ladder::{Answering, Rung, climb};
use geom_core::spline::algebra::equal_split_points;
use geom_core::{Band, Decide, Lever, Margin, Point3, UnitVec3, Vec3, is_exact_zero};

use crate::dihedral_side::{CreaseReading, SideRead};
use crate::ssi::{ChartAxis, ChartEnd, ChartSide};

/// The pieces each knot span of the side is read in, coarsest first. A span
/// of a whole turn, the widest a chart of one turn has, turns less than half
/// a turn over a quarter of itself unless its speed is very uneven.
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
        match crate::dihedral::decide_magnitude_reported(
            SideRead::Regular,
            Margin::of(off),
            band,
        ) {
            Ok((Magnitude::Zero, reading)) => Some((side, pole, reading)),
            Ok((Magnitude::Positive, _)) | Err(_) => None,
        }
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
    // any-climb: every rung that answers reads the one normal of the side
    let read = climb(Answering::Any, LADDER, |pieces| {
        let add = equal_split_points(leaving.knots_f64_interim(), pieces);
        match leaving.refine_knots(&add) {
            Ok(row) => one_way(&row, pole, reach, band),
            Err(_) => Rung::Passes,
        }
    });
    match read.into_reading() {
        Ok(way) => way.map(|n| Ok(if along { n } else { -n })),
        Err(diag) => Some(Err(Err(diag))),
    }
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
/// to the band (module docs). Passes where one is decided to point another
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
) -> Rung<UnitVec3<T>, geom_core::Indeterminate> {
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
            return Rung::Passes;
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
    for products in &spans {
        // The span opens: the farthest of its rays' ends off another ray.
        let open = (products.iter()).fold(T::zero(), |far, &(_, off)| far.max(off));
        match crate::dihedral::decide_magnitude_reported(
            SideRead::PoleOpens,
            Margin::of(open),
            band,
        ) {
            Ok((Magnitude::Positive, _)) => {}
            Ok((Magnitude::Zero, _)) => return Rung::Passes,
            Err(diag) => return Rung::InBand(diag.erased()),
        }
        for &(c, _) in products {
            let turn = (c.normalize() - way.get()).norm();
            match crate::dihedral::decide_magnitude_reported(
                SideRead::PoleTurn,
                Margin::levered(turn, reach),
                band,
            ) {
                Ok((Magnitude::Zero, _)) => {}
                Ok((Magnitude::Positive, _)) => return Rung::Passes,
                Err(diag) => return Rung::InBand(diag.erased()),
            }
        }
    }
    Rung::Answers(way)
}
