//! **The parts of a spline none of which meets itself**, read off the legs
//! of its control nets ([`super::super::parts_that_run_on`]).
//!
//! **What a part is.** A Bézier piece's `C′` lies in the cone of its net's
//! legs, a rational one's too: `w²·C′` is the sum over `i < j` of
//! `wᵢ·wⱼ·(Pⱼ − Pᵢ)`, each times something not negative. So where every leg
//! `L` has `L·d ≥ ½|L|` for one unit `d` ([`leans`]), `C′·d ≥ ½|C′|` all
//! along: two points of the part are at least half as far apart as the part
//! is long between them, and two within the band of each other have all of
//! it between them there. That holds however slowly the curve runs, and
//! across a crease that turns by less than the cone.
//!
//! **What is not read.** Legs of a [`SPECK`] or less have no direction to
//! read, and count as none. So beside a cut that is no crease the curve is
//! asked to go on through it, over more than the band's escalation to each
//! side ([`run_through`]), and each part to be longer than that: a cusp, or
//! a turn back too tight for the band to tell from one, fails the one or
//! the other.

use geom_core::interval::{Interval, certified_hi, certified_lo};
use geom_core::{Band, Decide, Real};

use super::nets::Net;
use super::{Bezier, Span, Weighted, splines};

/// How many pieces a spline may be read as.
const PIECES: usize = 1 << 12;

/// The longest leg that counts as none, in zero bands: far under the band,
/// and over what rounding leaves of two control points in one place.
const SPECK: geom_core::Lit = geom_core::lit!(0.015625);

/// A piece, or a run of them read as one part.
struct Part<T> {
    run: (T, T),
    /// Whether it starts at a crease.
    creased: bool,
    /// The direction it runs on along.
    way: [f64; 3],
    /// Its legs with a direction, in order.
    legs: Vec<Leg>,
    /// The least it runs along `way`, in metres.
    long: f64,
}

/// A leg of a net.
type Leg = [Interval; 3];

/// `span`'s parts (module docs), in order, each the next's start; `None`
/// where it is not shown to be made of such, or has no net.
pub(in crate::curve_pair) fn parts<T: Decide>(
    span: &Span<'_, T>,
    band: Band,
) -> Option<Vec<(T, T)>> {
    let speck = band.zero() * SPECK.get();
    let mut due: Vec<(Net<3>, (T, T), bool)> = splines(span)?
        .into_iter()
        .map(|Bezier { net, run, creased }| {
            let net = net
                .into_iter()
                .map(Weighted::lifted)
                .collect::<Option<_>>()?;
            Some((Net::new(net)?, run, creased))
        })
        .collect::<Option<_>>()?;
    due.reverse();
    let mut parts: Vec<Part<T>> = Vec::new();
    let mut left = PIECES;
    while let Some((net, run, creased)) = due.pop() {
        left = left.checked_sub(1)?;
        let legs = legs(&net, speck);
        let Some(way) = way(&legs).filter(|&way| leans(&legs, way)) else {
            if legs.iter().map(|&leg| certified_hi(norm(leg))).sum::<f64>() <= band.zero() {
                return None;
            }
            let (a, b) = net.halves()?;
            let m = geom::mid_param(run.0, run.1);
            due.push((b, (m, run.1), false));
            due.push((a, (run.0, m), creased));
            continue;
        };
        let long = |way| {
            legs.iter()
                .map(|&leg| certified_lo(dot(leg, way)))
                .sum::<f64>()
        };
        match parts.last_mut() {
            Some(last) if leans(&legs, last.way) => {
                last.run.1 = run.1;
                last.long += long(last.way);
                last.legs.extend(legs);
            }
            _ => parts.push(Part {
                run,
                creased,
                way,
                long: long(way),
                legs,
            }),
        }
    }
    let reach = band.escalate();
    let through =
        |pair: &[Part<T>]| pair[1].creased || run_through(&pair[0].legs, &pair[1].legs, reach);
    let whole = parts.len() == 1;
    let shown = whole || parts.windows(2).all(through) && parts.iter().all(|p| p.long > reach);
    shown.then(|| parts.iter().map(|part| part.run).collect())
}

/// The legs of `net` longer than `speck`.
fn legs(net: &Net<3>, speck: f64) -> Vec<Leg> {
    let nodes: Vec<Leg> = net.nodes().iter().map(super::Node::point).collect();
    nodes
        .windows(2)
        .map(|pair| core::array::from_fn(|c| pair[1][c] - pair[0][c]))
        .filter(|&leg| certified_hi(norm(leg)) > speck)
        .collect()
}

/// The direction of the sum of `legs`; `None` for none.
fn way(legs: &[Leg]) -> Option<[f64; 3]> {
    let middle = |x: Interval| 0.5 * certified_lo(x) + 0.5 * certified_hi(x);
    let sum: [f64; 3] = core::array::from_fn(|c| legs.iter().map(|leg| middle(leg[c])).sum());
    let len = sum.iter().map(|x| x.powi(2)).sum::<f64>().sqrt();
    (len > 0.0 && len.is_finite()).then(|| sum.map(|x| x / len))
}

/// Whether every one of `legs` runs at least half its length along `way`,
/// a unit vector to rounding.
fn leans(legs: &[Leg], way: [f64; 3]) -> bool {
    legs.iter()
        .all(|&leg| certified_lo(dot(leg, way)) > 0.5 * certified_hi(norm(leg)))
}

/// Whether the curve goes on through the cut between the legs `a` and `b`:
/// those within `reach` of it to each side lean along the leg across it as
/// a part's do along its way.
fn run_through(a: &[Leg], b: &[Leg], reach: f64) -> bool {
    let (Some(&last), Some(&first)) = (a.last(), b.first()) else {
        return false;
    };
    let goes_on = |leg: Leg, across: Leg| {
        let turn = (0..3).fold(Interval::zero(), |sum, c| sum + leg[c] * across[c]);
        certified_lo(turn) > 0.5 * certified_hi(norm(leg) * norm(across))
    };
    let near = |legs: &mut dyn Iterator<Item = &Leg>, across: Leg| {
        let mut gone = 0.0;
        for &leg in legs {
            if !goes_on(leg, across) {
                return false;
            }
            gone += certified_lo(norm(leg));
            if gone > reach {
                break;
            }
        }
        true
    };
    near(&mut a.iter().rev(), first) && near(&mut b.iter(), last)
}

fn dot(leg: Leg, way: [f64; 3]) -> Interval {
    (0..3).fold(Interval::zero(), |sum, c| {
        sum + leg[c] * super::nets::point(way[c])
    })
}

fn norm(leg: Leg) -> Interval {
    leg.into_iter()
        .fold(Interval::zero(), |sum, x| sum + x.powi(2))
        .sqrt()
}
