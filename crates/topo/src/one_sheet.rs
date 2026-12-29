//! **Whether a spline surface passes through no point of space twice**
//! ([`keeps_to_one_sheet`]).
//!
//! Two faces on one surface touch, and never cross, only where the surface
//! does not cross itself. An analytic carrier is stored so that it does not
//! (`census::one_carrier::may_cross_itself`). A spline may, so it is asked.
//!
//! **The proof.** The chart's domain is cut into cells, and each pair of
//! cells is cleared in one of two ways. Two whose restricted nets' hulls
//! are apart hold no common point. Two in one chart rectangle over which the
//! surface is strongly monotone in some plane ([`crate::injective::monotone`])
//! hold none but where they are one place of the chart, since the surface is
//! one-to-one over the rectangle. A pair neither clears is cut again. Every
//! pair cleared, no two places of the domain are one point.
//!
//! **A chart that closes** ([`closes`]) has its two sides on one curve, and a
//! place of one side is the place beside it on the other. Two cells on either
//! side of the seam are read in the rectangle laid across it
//! ([`crate::injective::monotone_joined`]).
//!
//! It answers *yes* or *not shown*. A surface that crosses or touches itself
//! anywhere else is not shown, nor is one a side of which is a point, where
//! no rectangle is one-to-one.

use std::collections::BTreeMap;

use geom::Surface;
use geom_core::interval::{Interval, certified_hi, certified_lo};

/// A cell of the chart: its `u` and its `v` range.
type Cell = [(f64, f64); 2];

/// The least and greatest coordinates of a cell's hull; `None` where the net
/// does not restrict.
type Hull = Option<[(f64, f64); 3]>;

/// How many pairs of cells are read before the question is left.
// work-bound: cap — the surface is not shown to keep to one sheet, and the pair refuses
const PAIRS: usize = 8192;

/// How often a cell is halved before its pair is given up: a crossing's own
/// pair is never cleared, however small, and this ends it. Twelve
/// halvings of each axis are far past what a wall that does not come back on
/// itself has needed.
// work-bound: cap — the surface is not shown to keep to one sheet, and the pair refuses
const HALVINGS: usize = 24;

geom_core::decisions! {
    /// Whether a surface passes through no point twice.
    pub enum OneSheetRead {
        /// Positive where it is shown to.
        Injective,
    }
}

/// **Whether `surface`, a spline, is shown to pass through no point twice**
/// over its whole chart (module docs). One question on the record, whichever
/// cells it took: a box asks it of an enclosure of every member's net, and what
/// is shown of that is shown of each.
pub(crate) fn keeps_to_one_sheet<T: geom_core::SpanLocate>(surface: &Surface<T>) -> bool {
    use geom_core::Sign;
    use geom_core::k_stats::{Answered, AttemptEnd, ask, step};
    let why =
        "the cells' readings are of how finely the chart was cut, and the answer is of it all";
    let read = ask(
        OneSheetRead::Injective,
        || match step(why, || shown(surface), |_| true) {
            true => Ok(Answered::<Sign, ()>::bare(Sign::Positive)),
            false => Err(()),
        },
        |&()| AttemptEnd::Unread,
    );
    read.is_ok()
}

/// The proof.
fn shown<T: geom_core::SpanLocate>(surface: &Surface<T>) -> bool {
    let Some(lifted) = geom_core::scalar_map::Reads::structure_brackets(surface) else {
        return false;
    };
    let lifted: Surface<Interval> = lifted;
    let Some(domain) = crate::cell_region::spline_domain(&lifted) else {
        return false;
    };
    let Some(closed) = lifted.spline_chart().map(closes) else {
        return false;
    };
    let closed = if mutant("noseam") { [false; 2] } else { closed };
    let mut hulls: BTreeMap<[u64; 4], Hull> = BTreeMap::new();
    let mut hull = |cell: Cell| -> Hull {
        let key = [cell[0].0, cell[0].1, cell[1].0, cell[1].1].map(f64::to_bits);
        *hulls.entry(key).or_insert_with(|| {
            let net = lifted.spline_chart()?.rect_net(cell[0], cell[1])?;
            let mut around = [(f64::INFINITY, f64::NEG_INFINITY); 3];
            for p in net {
                for (range, x) in around.iter_mut().zip([p.x, p.y, p.z]) {
                    let (lo, hi) = (certified_lo(x), certified_hi(x));
                    if !(lo.is_finite() && hi.is_finite()) {
                        return None;
                    }
                    *range = (range.0.min(lo), range.1.max(hi));
                }
            }
            Some(around)
        })
    };
    let mut open = vec![([domain, domain], 0)];
    let mut read = 0;
    while let Some(([a, b], halved)) = open.pop() {
        read += 1;
        if read > PAIRS {
            say("PAIRS", read);
            return false;
        }
        let (Some(ha), Some(hb)) = (hull(a), hull(b)) else {
            say("HULL", read);
            return false;
        };
        if !mutant("nohull") && ha.iter().zip(&hb).any(|(x, y)| x.1 < y.0 || y.1 < x.0) {
            continue;
        }
        // Along each axis, the one range that holds both cells, and, where the
        // axis closes, the two that run from one cell over the seam to the
        // other.
        let ways = |axis: usize| {
            let (x, y): ((f64, f64), (f64, f64)) = (a[axis], b[axis]);
            let mut ways = vec![vec![(x.0.min(y.0), x.1.max(y.1))]];
            let (low, high) = if x.0 <= y.0 { (x, y) } else { (y, x) };
            if (closed[axis] || mutant("alwaysseam")) && low.1 <= high.0 {
                ways.push(vec![(high.0, domain[axis].1), (domain[axis].0, low.1)]);
            }
            ways
        };
        let (us, vs) = (ways(0), ways(1));
        let holds = |u: &Vec<_>, v: &Vec<_>| crate::injective::monotone_joined(&lifted, u, v);
        if us.iter().any(|u| vs.iter().any(|v| holds(u, v))) {
            continue;
        }
        if halved == HALVINGS {
            say("HALVINGS", read);
            return false;
        }
        let halves = |cell: Cell| {
            let axis = axis_to_cut(&lifted, cell);
            let mid = geom::mid_param(cell[axis].0, cell[axis].1);
            let (mut low, mut high) = (cell, cell);
            low[axis].1 = mid;
            high[axis].0 = mid;
            [low, high]
        };
        let [a0, a1] = halves(a);
        if a == b {
            open.extend([[a0, a0], [a0, a1], [a1, a1]].map(|pair| (pair, halved + 1)));
        } else {
            let [b0, b1] = halves(b);
            open.extend([[a0, b0], [a0, b1], [a1, b0], [a1, b1]].map(|pair| (pair, halved + 1)));
        }
    }
    say("shown", read);
    true
}
/// REVIEW: which planted fault is on.
pub(crate) fn mutant(name: &str) -> bool {
    use std::sync::OnceLock;
    static M: OnceLock<String> = OnceLock::new();
    M.get_or_init(|| std::env::var("MUT").unwrap_or_default()) == name
}
fn say(why: &str, read: usize) {
    if std::env::var_os("REVIEW_LOG").is_some() {
        eprintln!("  one_sheet: {why} after {read} pairs");
    }
}

/// **The axis to cut a cell along**: the one along which it is longer in
/// space, of those along which the surface's directions turn, since a
/// rectangle fails to be monotone by its turn. A cell that turns along neither
/// is cut along the longer.
///
/// A cell is so kept about as long as it is wide where both turn: in a thin
/// one, the turn along its length outweighs its width. This decides how many
/// cells the proof takes, and nothing that it says.
fn axis_to_cut(surface: &Surface<Interval>, cell: Cell) -> usize {
    let mid = cell.map(|(lo, hi)| geom::mid_param(lo, hi));
    let norm = |d: [f64; 3]| d.iter().map(|x| x.powi(2)).sum::<f64>().sqrt();
    let partials = |u: f64, v: f64| {
        let jet = surface.point_jet(u, v);
        [jet.du, jet.dv]
            .map(|d| [d.x, d.y, d.z].map(|x| geom::mid_param(certified_lo(x), certified_hi(x))))
    };
    let here = partials(mid[0], mid[1]);
    let longer = |a: usize, b: usize| {
        let length = |axis: usize| norm(here[axis]) * (cell[axis].1 - cell[axis].0);
        if length(b) > length(a) { b } else { a }
    };
    // By way of the middle: a closed axis's two ends are one place.
    let turns = |axis: usize| {
        let end = |at: f64| match axis {
            0 => partials(at, mid[1]),
            _ => partials(mid[0], at),
        };
        let from_middle = |there: [[f64; 3]; 2]| {
            (here.iter().zip(&there)).any(|(p, q)| {
                let (np, nq) = (norm(*p), norm(*q));
                // A turn of a rounding is none.
                (0..3).any(|i| (p[i] / np - q[i] / nq).abs() > 1e-6)
            })
        };
        from_middle(end(cell[axis].0)) || from_middle(end(cell[axis].1))
    };
    if mutant("longer") {
        return longer(0, 1);
    }
    match (turns(0), turns(1)) {
        (true, false) => 0,
        (false, true) => 1,
        _ => longer(0, 1),
    }
}

/// **Along which axes a net closes**: its first and its last row of control
/// points and weights are the same values, so the two sides of the chart are
/// one curve, run alike. A row whose values are not single numbers, as over a
/// box, is not shown to be the other. Nor is one that differs by a rounding:
/// the two sides are then two curves, which may cross.
fn closes(net: &geom::NurbsSurface<Interval>) -> [bool; 2] {
    let (nu, nv) = net.control_counts();
    let (points, weights) = (net.control(), net.certified_weights());
    let one = |x: Interval, y: Interval| {
        let point = |x: Interval| (certified_lo(x) == certified_hi(x)).then(|| certified_lo(x));
        point(x).is_some_and(|value| {
            point(y).is_some_and(|z| z == value || mutant("closetol") && (z - value).abs() < 1e-9)
        })
    };
    let same = |i: usize, j: usize| {
        let (Some(p), Some(q)) = (points.get(i), points.get(j)) else {
            return false;
        };
        let (Some(&w), Some(&x)) = (weights.get(i), weights.get(j)) else {
            return false;
        };
        one(p.x, q.x) && one(p.y, q.y) && one(p.z, q.z) && one(w, x)
    };
    // The net's rows along `v` are laid one after another: point `(i, j)` is
    // at `i·nv + j`.
    [
        (0..nv).all(|j| same(j, (nu - 1) * nv + j)),
        (0..nu).all(|i| same(i * nv, i * nv + nv - 1)),
    ]
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    use super::keeps_to_one_sheet;
    use crate::test_support::{barrel, straight_barrel};
    use geom::{NurbsSurface, Surface};
    use geom_core::scalar_map::Included;
    use geom_core::spline::KnotVector;
    use geom_core::{Interval, Point3};
    use std::sync::Arc;

    fn asked(net: &NurbsSurface<f64>) -> [bool; 2] {
        let boxed: NurbsSurface<Interval> = net.included();
        [
            keeps_to_one_sheet(&Surface::Nurbs(Arc::new(net.clone()))),
            keeps_to_one_sheet(&Surface::Nurbs(Arc::new(boxed))),
        ]
    }

    /// A strip a metre wide over the cubic with these four control points.
    fn over(row: [(f64, f64); 4]) -> NurbsSurface<f64> {
        let ends = |n: usize| [vec![0.0; n], vec![1.0; n]].concat();
        NurbsSurface::new(
            KnotVector::clamped(ends(4), 3).unwrap(),
            KnotVector::clamped(ends(2), 1).unwrap(),
            row.iter()
                .flat_map(|&(x, z)| [0.0, 1.0].map(|y| Point3::new(x, y, z)))
                .collect(),
            vec![1.0; 8],
        )
        .unwrap()
    }

    /// An arch keeps to one sheet, and so does a hairpin whose legs do not
    /// meet. A loop, whose legs cross, does not. A teardrop, which comes back
    /// to its start and crosses itself nowhere, is shown across its corner.
    #[test]
    fn a_strip_that_crosses_itself_is_not_shown_and_one_that_does_not_is() {
        assert_eq!(
            asked(&over([(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)])),
            [true; 2]
        );
        assert_eq!(
            asked(&over([(0.0, 0.0), (0.2, 3.0), (0.3, 3.0), (0.1, 0.0)])),
            [true; 2]
        );
        assert_eq!(
            asked(&over([(0.0, 0.0), (2.0, 1.0), (-1.0, 1.0), (1.0, 0.0)])),
            [false; 2]
        );
        assert_eq!(
            asked(&over([(0.0, 0.0), (2.0, 1.0), (-2.0, 1.0), (0.0, 0.0)])),
            [true; 2]
        );
    }

    /// A round wall on one net is shown across its seam, straight and
    /// bulging. One that stops short of closing, by a hair, is not: its two
    /// sides are two curves, nearer than the proof parts.
    #[test]
    fn a_wall_that_closes_is_shown_across_its_seam() {
        assert_eq!(asked(&straight_barrel()), [true; 2]);
        assert_eq!(asked(&barrel(1.0, 0.0)), [true; 2]);
        assert_eq!(asked(&barrel(1.0, 1e-15)), [false; 2]);
    }
}
