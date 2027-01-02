//! **Whether a spline face's loops bound one region of its chart**
//! ([`loops_bound_a_region`]): the statement every reader that sums over the loops
//! rests on, asked where the face holds a ring.
//!
//! - **Placed.** Each ring lies in the outer loop's region, in its cover
//!   ([`crate::pcurves::face_lift`], the ring rule).
//! - **Wound against it.** Each ring runs the other way round what it
//!   bounds ([`loops_side`], check 6's reading, of one loop).
//! - **Apart.** No two loops come within the band of each other along the
//!   wall ([`LoopsApart`]). So no two cross, and one point of a loop places all
//!   of it.
//! - **Not nested.** No ring starts inside another.
//!
//! What it does not ask is whether one loop crosses itself
//! (`work/restfront/no-check-reads-whether-a-spline-faces-loop-crosses-itself.md`).

use geom::NurbsSurface;
use geom_brep::curve_pair::apart::nets::{self, Net, Node, Run, Way};
use geom_core::interval::{Interval, certified_hi, certified_lo};
use geom_core::{Band, Decide, Margin, Real};

use super::side::{self, Loop, Row};
use super::{
    Chain, Channel, CurvedSideWhy, Patch, Piece, Rect, SplineTrimRead, Trim, TrimChart,
    bezier_cells, gap, lifted, loops_side, window_surfaces,
};
use crate::body::Body;
use geom_core::k_stats::OpenRuns;

use crate::chain_parity::{ChainSideUnread, Side};
use crate::entity::FaceKey;
use crate::pcurves::{
    FaceLift, PIECE_VISITS, RingPlacementError, SplineTrimGap, WINDOW_SHARE, unread,
};
use crate::validate::decide_positive;

/// How many pairs of pieces, or of runs of them, one pair of loops may
/// have read ([`LoopsApart::decided`]).
// work-bound: cap — the loops are not shown apart: tier 3 refuses as `ValidationError::LoopsNotShownApart`, and the volume refuses
const PAIR_VISITS: usize = 1 << 16;

/// What a window's arms cost in those pairs, one reading over the chart's
/// cells: a price on [`PAIR_VISITS`], and no bound of its own.
// work-bound: unspendable — no loop: a price on `PAIR_VISITS`
const WINDOW_VISITS: usize = 1 << 6;

/// How many windows [`LoopsApart::way`] may read early in one walk of
/// two loops ([`LoopsApart::clear`]): on pairs of pieces not yet halved to their way's own size, which
/// a chart whose speeds vary leaves far short. They are not charged to
/// [`PAIR_VISITS`], so they only ever spare it halvings: loops that clear
/// without them clear with them.
// work-bound: cap — pairs are halved to their way's size before a window is read, and what `PAIR_VISITS` then cannot clear is not shown apart
const EARLY_WINDOWS: usize = 1 << 8;

/// How many of the nearest pairs [`LoopsApart::shown_within`] keeps at each
/// halving.
// work-bound: cap — the loops' nearest places may go unread, and a gap in the band refuses as `ValidationError::LoopsNotShownApart`
const NEAREST: usize = 32;

/// The share of the way asked for that [`LoopsApart::shown_within`] halves its
/// pairs to, in the whole chart's arms, where a pair reads as smaller than
/// it is by as much as the chart's speeds vary. A price: pairs left larger
/// show a gap in the band less often.
const FINE: f64 = 1024.0;

/// Why a face's loops were not shown to bound one region. A loop is named
/// by its place among the face's, `0` the outer one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum LoopsUnread {
    /// The loops have no lift in one sheet: one winds the chart, or a ring
    /// lies outside the outer loop, or its place is undecided.
    Unplaced(RingPlacementError),
    /// The chart or a loop's chain is not read.
    Chain(SplineTrimGap),
    /// A loop's own way round was not decided, and why.
    Way(usize, CurvedSideWhy),
    /// A ring runs the way the outer loop does.
    WoundAlike(usize),
    /// Two loops were not shown apart: they cross, touch, or come closer
    /// than the reading tells from that, or their gap is shown past the
    /// band's zero and neither past the band nor in it.
    Near([usize; 2]),
    /// The gap between two loops is in the band, a lower bound on it past
    /// the band's zero and an upper one within its end.
    InBand([usize; 2], geom_core::Indeterminate),
    /// The ring `.0` lies inside the ring `.1`.
    Nested(usize, usize),
    /// Whether one ring lies inside another was not decided.
    Nesting([usize; 2], ChainSideUnread),
}

/// **`face`'s loops in one sheet, shown to bound one region of it**
/// (module docs).
///
/// # Errors
///
/// [`LoopsUnread`], by which of the statements was not shown.
pub(crate) fn loops_bound_a_region<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Result<FaceLift<T>, LoopsUnread> {
    let lift = crate::pcurves::face_lift(body, face, band).map_err(LoopsUnread::Unplaced)?;
    if lift.rings().is_empty() {
        return Ok(lift);
    }
    let unread = LoopsUnread::Chain;
    let surface = body
        .proven_face(face)
        .surface()
        .map_err(|_| unread(SplineTrimGap::Pending))?;
    let chart = surface
        .spline_chart()
        .ok_or(unread(SplineTrimGap::NoCells))?;
    let sheet = TrimChart::of(surface, chart, band).map_err(unread)?;
    // A screw's wall has no other way here: a ring in one is read by its cells.
    geom::surfaces::screw::screw_took_general_route(surface, "the region of a face with a ring");
    let cells = bezier_cells(&chart.value_view()).ok_or(unread(SplineTrimGap::NoCells))?;
    let (mut chains, mut edges) = (Vec::new(), Vec::new());
    let mut take = |of| -> Result<(), LoopsUnread> {
        let chain = sheet.chain(of).map_err(unread)?;
        edges.push(TrimChart::edges(body, of, &chain.rows).map_err(unread)?);
        chains.push(chain);
        Ok(())
    };
    take(lift.outer())?;
    for ring in lift.rings() {
        take(ring.lift())?;
    }
    chains_bound_a_region(&sheet, (&chart.value_view(), &cells), &chains, &edges, band)?;
    Ok(lift)
}

/// The statements past a ring's place, of `chains`, the outer loop's first
/// and each ring's in its cover, `edges` the edges each one's rows are
/// (none for a chain that its pieces alone state).
fn chains_bound_a_region<T: Decide>(
    sheet: &TrimChart<T>,
    (chart, cells): (&NurbsSurface<T::Value>, &[Patch<T::Value>]),
    chains: &[Chain<T::Value>],
    edges: &[Vec<Row<T::Value>>],
    band: Band,
) -> Result<(), LoopsUnread> {
    const NO_BOX: LoopsUnread = LoopsUnread::Chain(SplineTrimGap::NoBox);
    let mut round = None;
    for (i, chain) in chains.iter().enumerate() {
        let one = Loop {
            pieces: &chain.pieces,
            rows: edges.get(i).map_or(&[], Vec::as_slice),
        };
        let way = loops_side(sheet, side::Net::of(chart), &[one], None, band)
            .map_err(|why| LoopsUnread::Way(i, why))?;
        if *round.get_or_insert(way) == way && i > 0 {
            return Err(LoopsUnread::WoundAlike(i));
        }
    }
    let mut read = Vec::new();
    for chain in chains {
        let run = tree(&chain.pieces).ok_or(NO_BOX)?;
        let trim = sheet.trim(chain.clone(), PIECE_VISITS).ok_or(NO_BOX)?;
        read.push((chain, run, trim));
    }
    let Some((_, _, outer)) = read.first() else {
        return Ok(());
    };
    let whole = outer.domain_arms(cells, band);
    for (j, (b, b_tree, b_trim)) in read.iter().enumerate() {
        for (i, (a, a_tree, a_trim)) in read[..j].iter().enumerate() {
            let allowance = geom_brep::FitAllowance::together([a.allowance, b.allowance]);
            let charged = allowance.map_or(band, |fit| fit.clearance_band(band));
            // A window is read about the later loop, a ring.
            LoopsApart {
                trim: outer,
                cells,
                band,
                whole,
            }
            .decided::<T>(b_tree, a_tree, charged)
            .map_err(|gap| {
                gap.map_or(LoopsUnread::Near([i, j]), |diag| {
                    LoopsUnread::InBand([i, j], diag)
                })
            })?;
            // Of loops that are apart, one lies inside another only where
            // their boxes meet; the outer loop holds each ring.
            if i == 0 || !boxes_meet(rect(a_tree), rect(b_tree)) {
                continue;
            }
            for (inside, of, holds, trim) in [(i, a, j, b_trim), (j, b, i, a_trim)] {
                let start = of.pieces.first().and_then(Piece::start_box).ok_or(NO_BOX)?;
                match trim.place_in_cover(cells, start, (band, allowance)) {
                    Side::Out => {}
                    Side::In => return Err(LoopsUnread::Nested(inside, holds)),
                    Side::Near(why) => return Err(LoopsUnread::Nesting([i, j], why)),
                }
            }
        }
    }
    Ok(())
}

/// `x`, exact.
fn point(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

fn boxes_meet(a: Rect, b: Rect) -> bool {
    gap(a.u, b.u) == 0.0 && gap(a.v, b.v) == 0.0
}

/// The run of a loop's `pieces` ([`nets`]); `None` for none of them, or a
/// piece with no box.
fn tree<S: Decide<Value = S>>(pieces: &[Piece<S>]) -> Option<Run<2>> {
    let net = |piece: Piece<Interval>| {
        let node = |&[u, v, weight]: &super::Node<Interval>| Node { at: [u, v], weight };
        Net::new(piece.net.iter().map(node).collect())
    };
    let nets: Option<Vec<_>> = lifted(pieces)?.into_iter().map(net).collect();
    Run::over(&nets?)
}

/// The box of a run, as the chart names it.
fn rect(run: &Run<2>) -> Rect {
    let [u, v] = *run.bounds();
    Rect { u, v }
}

/// **The chart in metres over a window**: a displacement `(du, dv)` in it
/// is at least `√((arms₀·du)² + (arms₁·dv)²)` long along the wall
/// ([`Trim::arms_over`]), and every way out of the window at least `exit`.
#[derive(Clone, Copy)]
struct Meter {
    arms: [f64; 2],
    exit: f64,
}

impl Meter {
    /// A lower bound on the way between two boxes.
    fn between(self, a: Rect, b: Rect) -> f64 {
        nets::between(&[a.u, a.v], &[b.u, b.v], self.arms).min(self.exit)
    }

    /// The larger side of a box.
    fn size(self, r: Rect) -> f64 {
        ((r.u.1 - r.u.0) * self.arms[0]).max((r.v.1 - r.v.0) * self.arms[1])
    }

    /// **A lower bound on the way between two pieces**, in the chart
    /// stretched by the arms ([`nets::strip`]).
    fn strip(self, a: &Net<2>, b: &Net<2>) -> f64 {
        let stretched = |net: &Net<2>| -> Vec<[Interval; 2]> {
            let stretch = |node: &Node<2>| {
                let [u, v] = node.point();
                [u * point(self.arms[0]), v * point(self.arms[1])]
            };
            net.nodes().iter().map(stretch).collect()
        };
        nets::strip(&stretched(a), &stretched(b), |[u, v]| [-v, u]).min(self.exit)
    }
}

impl<S: Decide<Value = S>> Trim<S> {
    /// The whole chart's meter: no way leaves a chart, on a closed channel
    /// the cover's included. `None` where it has no arms.
    fn domain_arms(&self, cells: &[Patch<S>], band: Band) -> Option<Meter> {
        let arms = self.meter_arms(cells, self.domain, band)?;
        Some(Meter {
            arms,
            exit: f64::INFINITY,
        })
    }

    /// [`Trim::arms_over`] over `window`, about the origin, as their floors. An
    /// arm in band is none: a narrower window's stands in for it, or the
    /// loops are not shown apart, which refuses.
    fn meter_arms(&self, cells: &[Patch<S>], window: Rect, band: Band) -> Option<[f64; 2]> {
        let mut pending = OpenRuns::default();
        let arms = pending.hold_on(
            || self.arms_over(cells, window, band),
            |arms| arms.as_ref().err().copied().flatten(),
        );
        pending.passed("a narrower window's arms stand in, or the loops are not shown apart");
        let (u, v) = arms.ok()?;
        let floor = |x: S| x.structure_ends().map(|x| x.lo());
        Some([floor(u.get())?, floor(v.get())?])
    }

    /// The meter over a window round `at`, the widest of [`Trim::windows`]
    /// that has arms; why the widest is said there.
    fn meter_about(&self, cells: &[Patch<S>], at: Rect, band: Band) -> Option<Meter> {
        let q = self.principal(at);
        let ((du, dv), (su, sv)) = (self.domain.size(), q.size());
        let room = (su.max(du / WINDOW_SHARE), sv.max(dv / WINDOW_SHARE));
        self.windows(q, room).find_map(|window| {
            let window = window?;
            let arms = self.meter_arms(cells, window, band)?;
            let arm = |channel| match channel {
                Channel::U => arms[0],
                Channel::V => arms[1],
            };
            let exit = self
                .ways_out(q, window)
                .map(|(room, channel)| certified_lo(point(room) * point(arm(channel))))
                .fold(f64::INFINITY, f64::min);
            Some(Meter { arms, exit })
        })
    }

    /// **An upper bound on the way along the chart between two of its
    /// points**, `about` a box that holds both: no more than the length of
    /// the straight chart segment between them, whose steps `du` and `dv`
    /// are the box's sides at most. Its square is at most
    /// `|S_u|²·du² + |S_v|²·dv² + 2·|S_u·S_v|·du·dv`, of the greatest speeds
    /// over a window that holds the segment, and
    /// `(S_u·S_v)² = |S_u|²·|S_v|² − |S_u × S_v|²`. The window is the
    /// narrowest of [`Trim::windows`], over which the speeds turn least.
    /// `None` where it is not read. A crossing of a closed channel's seam is
    /// not charged for its gap, as in [`Trim::arms_over`].
    fn way_at_most(&self, cells: &[Patch<S>], about: Rect) -> Option<f64> {
        let long = |(lo, hi): (f64, f64)| point(certified_hi(point(hi) - point(lo)));
        let (su, sv) = (long(about.u), long(about.v));
        let (du, dv) = self.domain.size();
        let room = (du / WINDOW_SHARE, dv / WINDOW_SHARE);
        let window = self.windows(self.principal(about), room).next_back()??;
        let ends = |x: S| x.structure_ends().map(geom_core::Ends::pair);
        let mut most: Option<f64> = None;
        for moved in self.laps_of(window) {
            for surface in window_surfaces(cells, moved) {
                let read = geom_brep::chart_stretch_inf(&surface?);
                let (u, v) = (point(ends(read.sup_u)?.1), point(ends(read.sup_v)?.1));
                let area = point(ends(read.area_inf)?.0);
                let dot = ((u * v).powi(2) - area.powi(2))
                    .max(Interval::zero())
                    .sqrt();
                let (u, v) = (u * su, v * sv);
                let across = dot * su * sv * point(2.0);
                let way = certified_hi((u.powi(2) + v.powi(2) + across).sqrt());
                if !way.is_finite() {
                    return None;
                }
                most = Some(most.map_or(way, |most| most.max(way)));
            }
        }
        most
    }
}

/// **Whether two loops stay clear of each other along the wall**: every
/// pair of their pieces has a certified way between them past the band, a
/// pair that has not halved until it has. Boxes part the runs, and a strip
/// in any direction ([`nets::strip`]) the pieces, so two loops that run
/// side by side take as many pieces as their gap's square root asks and
/// not as many as the gap. Loops not shown clear are in the band only where
/// two of their places are shown within it ([`Self::shown_within`]).
struct LoopsApart<'a, S: Real> {
    trim: &'a Trim<S>,
    cells: &'a [Patch<S>],
    band: Band,
    /// The whole chart's meter, which a pair is read on first.
    whole: Option<Meter>,
}

impl<S: Decide<Value = S>> LoopsApart<'_, S> {
    /// The verdict, decided once on the least way read between the loops.
    /// Loops not clear of each other by all of the band are asked again
    /// for a way past its zero end. Found, their gap is in the band where two
    /// of their places are also shown within its end ([`Self::shown_within`]).
    /// Otherwise they are not shown apart: a lower bound in the band says
    /// nothing of how wide the gap is.
    ///
    /// # Errors
    ///
    /// The escalation of a gap in band, or `None` where the gap was shown
    /// neither past the band nor in it.
    fn decided<T: Decide>(
        &self,
        a: &Run<2>,
        b: &Run<2>,
        charged: Band,
    ) -> Result<(), Option<geom_core::Indeterminate>> {
        let end = charged.escalate();
        let at_least = [end, charged.zero()]
            .into_iter()
            .find_map(|need| self.clear(need, a, b, (PAIR_VISITS, EARLY_WINDOWS)));
        let told = |&least: &f64| least > end || self.shown_within(end, a, b).is_some();
        let Some(least) = at_least.filter(told) else {
            // Refused on the record, with no margin.
            unread::<T>(self.band).map_err(|_| None)?;
            return Err(None);
        };
        decide_positive(SplineTrimRead::Clear, Margin::<T>::at_least(least), charged)
            .map_err(|diag| Some(diag.erased()))
    }

    /// The least way read between `a` and `b`, where every pair of their
    /// pieces has one past `need` within `visits` readings and `early`
    /// windows ([`EARLY_WINDOWS`]), by [`nets::search`]; `None` where one was
    /// not found.
    fn clear(
        &self,
        need: f64,
        a: &Run<2>,
        b: &Run<2>,
        (visits, mut early): (usize, usize),
    ) -> Option<f64> {
        let (su, sv) = self.trim.domain.size();
        let size = |&[u, v]: &nets::Extents<2>| ((u.1 - u.0) / su).max((v.1 - v.0) / sv);
        let way = |a: &Run<2>, b: &Run<2>, visits: &mut usize| {
            Way::AtLeast(self.way(need, a, b, (visits, &mut early)))
        };
        nets::search((a, b), need, visits, size, way).ok()
    }

    /// An upper bound on the way between `a` and `b`, no more than `reach`,
    /// off a point of each. The pairs nearest each other on the
    /// whole chart's meter are halved together, and at a small share of
    /// `reach` a point of each is read ([`Trim::way_at_most`]). `None`
    /// says nothing: the nearest places may have been passed over. A chart
    /// with no arms over its whole is metered as though its domain were a
    /// metre each way, so its pairs may be passed over, or halved less.
    fn shown_within(&self, reach: f64, a: &Run<2>, b: &Run<2>) -> Option<f64> {
        let (du, dv) = self.trim.domain.size();
        let meter = Meter {
            arms: self.whole.map_or([1.0 / du, 1.0 / dv], |m| m.arms),
            exit: f64::INFINITY,
        };
        let mut pairs = vec![(0.0, a.clone(), b.clone())];
        loop {
            let mut halved = false;
            let mut next = Vec::new();
            for (_, a, b) in &pairs {
                let mut parts = |t: &Run<2>| {
                    let fine = t.piece().is_some() && meter.size(rect(t)) * FINE <= reach;
                    let halves = (!fine).then(|| t.halves()).flatten();
                    halved |= halves.is_some();
                    halves.map_or_else(|| vec![t.clone()], Vec::from)
                };
                let (of_a, of_b) = (parts(a), parts(b));
                for x in &of_a {
                    next.extend(of_b.iter().map(|y| {
                        let way = meter.between(rect(x), rect(y));
                        (way, x.clone(), y.clone())
                    }));
                }
            }
            next.sort_by(|(x, ..), (y, ..)| x.total_cmp(y));
            next.truncate(NEAREST);
            pairs = next;
            if !halved {
                break;
            }
        }
        let start = |t: &Run<2>| {
            let [u, v] = t.piece()?.start()?;
            Some(Rect { u, v })
        };
        pairs.iter().find_map(|(_, a, b)| {
            let way = self
                .trim
                .way_at_most(self.cells, start(a)?.hull(start(b)?))?;
            (way <= reach).then_some(way)
        })
    }

    /// A lower bound on the way between `a` and `b`: read on the whole
    /// chart's meter, and where that finds none past `need`, on a
    /// window's, charged to `visits` or, where it is read early, to
    /// `early` ([`EARLY_WINDOWS`]).
    fn way(
        &self,
        need: f64,
        a: &Run<2>,
        b: &Run<2>,
        (visits, early): (&mut usize, &mut usize),
    ) -> f64 {
        let pieces = a.piece().zip(b.piece());
        let (ra, rb) = (rect(a), rect(b));
        let on = |m: Meter| {
            let way = m.between(ra, rb);
            match pieces {
                Some((x, y)) if way <= need => way.max(m.strip(x, y)),
                _ => way,
            }
        };
        let way = self.whole.map_or(0.0, on);
        if way > need {
            return way;
        }
        // The whole chart's arms are its least anywhere: a pair that they
        // leave close for its size, or that they do not read, is read on
        // its own window's, and so, early, is a larger one. Pieces that
        // touch have no way, and ask for none.
        let parted = pieces.is_some() && way > 0.0;
        let halved = |m: Meter| parted && way >= m.size(ra).max(m.size(rb));
        if self.whole.is_none_or(halved) {
            *visits = visits.saturating_sub(WINDOW_VISITS);
        } else if parted && *early > 0 {
            *early -= 1;
        } else {
            return way;
        }
        let window = self.trim.meter_about(self.cells, ra, self.band);
        way.max(window.map_or(0.0, on))
    }
}

#[cfg(test)]
#[path = "loops_rows.rs"]
mod rows;
