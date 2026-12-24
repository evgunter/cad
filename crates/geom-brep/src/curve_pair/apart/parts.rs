//! **The parts of a spline none of which meets itself**, read off the legs
//! of its control nets ([`super::super::parts_that_run_on`]).
//!
//! **What a part is.** A Bézier piece runs along its net's legs: a point of
//! it is the net's first node and a share of each leg, and no share falls
//! as the parameter grows, a rational piece's neither. So a leg that leans
//! along a unit `d`, `L·d ≥ ½|L|` ([`leans`]), carries the piece forward
//! along `d` by half of all the length it adds to it, however slowly the
//! curve runs, and across a crease too. The legs of a part that do not lean
//! along the part's way are left out, no longer than [`LEFT`] of the zero
//! band in all, `λ`. So two points of a part a distance `δ` apart have at
//! most `2δ + 3λ` of it between them. Two within the zero band of each
//! other have all of the part between them within three of it there, and a
//! loop the part closes is shorter than the zero band.
//!
//! **What a cut asks.** Two parts meet at the cut between them, and the
//! loop reads no corner there. So beside a cut that is no crease the curve
//! is asked to go on through it, over more than the band's escalation to
//! each side ([`run_through`]), but for the legs its two parts leave out;
//! and each part to be longer than that. A cusp, or a turn back too tight
//! for the band to tell from one, fails the one or the other
//! ([`PartsUnread`]).

use geom_core::bisect::PIECE_BUDGET;
use geom_core::interval::{Interval, certified_hi, certified_lo};
use geom_core::{Band, Decide, Real};

use super::nets::Net;
use super::{Bezier, Span, Weighted, splines};

/// The most length of a part's legs that do not lean along its way, in zero
/// bands. The module docs need less than a third, for a loop that closes
/// inside a part to be shorter than the band; and it is to be far over what
/// rounding leaves between control points in one place.
const LEFT: geom_core::Lit = geom_core::lit!(0.25);

/// Why a spline was not shown to be made of parts that run on
/// ([`super::super::parts_that_run_on`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartsUnread {
    /// It has no net to read: a knot, a weight or a control point of it is
    /// not read as a number, or a weight is not shown positive.
    NoNet,
    /// It was halved as often as one of its spans may be, and a piece of it
    /// still has no way of its own: its control points are held too loosely
    /// for how short the piece is.
    Loose,
    /// It turns back, or by a corner, within the band's escalation of one
    /// place: a cusp, or a turn too tight for the band to tell from one.
    TurnsBack,
    /// It turns so tightly that a part between two turns is no longer than
    /// the band's escalation.
    ShortPart,
}

impl PartsUnread {
    /// The one sentence it is rendered by.
    #[must_use]
    pub const fn sentence(self) -> &'static str {
        match self {
            Self::NoNet => "its control points are not all read",
            Self::Loose => "its control points are held too loosely to say which way it runs",
            Self::TurnsBack => "it turns back at a cusp, or as tightly as at one",
            Self::ShortPart => "it turns twice within a stretch as short as the tolerance reads",
        }
    }
}

/// A run of pieces read as one part.
struct Part<T> {
    run: (T, T),
    /// Whether it starts at a crease.
    creased: bool,
    /// The direction it runs on along; zero where it has none, and leaves
    /// out all its legs.
    way: [f64; 3],
    legs: Legs,
}

/// The legs of a run of pieces, as they stand to one direction.
struct Legs {
    /// Those that lean along it, in order.
    lean: Vec<Leg>,
    /// At most how long the others are in all, in metres.
    left: f64,
}

/// A leg of a net.
type Leg = [Interval; 3];

/// `span`'s parts (module docs), in order, each the next's start.
///
/// # Errors
///
/// [`PartsUnread`] where it is not shown to be made of such.
pub(in crate::curve_pair) fn parts<T: Decide>(
    span: &Span<'_, T>,
    band: Band,
) -> Result<Vec<(T, T)>, PartsUnread> {
    let most = band.zero() * LEFT.get();
    let mut parts: Vec<Part<T>> = Vec::new();
    for Bezier { net, run, creased } in splines(span).ok_or(PartsUnread::NoNet)? {
        let net = (net.into_iter().map(Weighted::lifted))
            .collect::<Option<_>>()
            .and_then(Net::new)
            .ok_or(PartsUnread::NoNet)?;
        let mut due = vec![(net, run, creased)];
        for read in 0.. {
            let Some((net, run, creased)) = due.pop() else {
                break;
            };
            if read == PIECE_BUDGET {
                return Err(PartsUnread::Loose);
            }
            let legs = legs(&net);
            if let Some(last) = parts.last_mut()
                && last.takes(&legs, most)
            {
                last.run.1 = run.1;
                continue;
            }
            let way = way(&legs);
            let along = Legs::along(&legs, way);
            if along.left > most {
                let (a, b) = net.halves().ok_or(PartsUnread::NoNet)?;
                let m = geom::mid_param(run.0, run.1);
                due.push((b, (m, run.1), false));
                due.push((a, (run.0, m), creased));
                continue;
            }
            // A part that may all be left out says no way: it is the start
            // of this one.
            if let Some(last) = parts.last_mut() {
                let left = last.legs.left + length(&last.legs.lean) + along.left;
                if left <= most {
                    last.run.1 = run.1;
                    last.way = way;
                    last.legs = Legs { left, ..along };
                    continue;
                }
            }
            parts.push(Part {
                run,
                creased,
                way,
                legs: along,
            });
        }
    }
    let reach = band.escalate();
    if parts.len() > 1 {
        if parts.iter().any(|part| part.runs() <= reach) {
            return Err(PartsUnread::ShortPart);
        }
        let through = |pair: &[Part<T>]| {
            pair[1].creased || run_through(&pair[0].legs.lean, &pair[1].legs.lean, reach)
        };
        if !parts.windows(2).all(through) {
            return Err(PartsUnread::TurnsBack);
        }
    }
    Ok(parts.iter().map(|part| part.run).collect())
}

impl<T> Part<T> {
    /// Takes `legs` on where no more than `most` of its own and theirs is
    /// left out along its way.
    fn takes(&mut self, legs: &[Leg], most: f64) -> bool {
        let more = Legs::along(legs, self.way);
        let left = self.legs.left + more.left;
        let takes = left <= most;
        if takes {
            self.legs.lean.extend(more.lean);
            self.legs.left = left;
        }
        takes
    }

    /// The least it runs along its way, in metres.
    fn runs(&self) -> f64 {
        let on: f64 = (self.legs.lean.iter())
            .map(|&leg| certified_lo(dot(leg, self.way)))
            .sum();
        on - self.legs.left
    }
}

impl Legs {
    /// `legs` as they stand to `way`.
    fn along(legs: &[Leg], way: [f64; 3]) -> Self {
        let (lean, others): (Vec<Leg>, Vec<Leg>) = legs.iter().partition(|&&leg| leans(leg, way));
        Self {
            lean,
            left: length(&others),
        }
    }
}

/// The legs of `net`.
fn legs(net: &Net<3>) -> Vec<Leg> {
    let nodes: Vec<Leg> = net.nodes().iter().map(super::Node::point).collect();
    nodes
        .windows(2)
        .map(|pair| core::array::from_fn(|c| pair[1][c] - pair[0][c]))
        .collect()
}

/// At most how long `legs` are in all.
fn length(legs: &[Leg]) -> f64 {
    certified_hi(
        legs.iter()
            .fold(Interval::zero(), |sum, &leg| sum + norm(leg)),
    )
}

/// The direction of the sum of `legs`; zero where it has none.
fn way(legs: &[Leg]) -> [f64; 3] {
    let middle = |x: Interval| 0.5 * certified_lo(x) + 0.5 * certified_hi(x);
    let sum: [f64; 3] = core::array::from_fn(|c| legs.iter().map(|leg| middle(leg[c])).sum());
    let len = sum.iter().map(|x| x.powi(2)).sum::<f64>().sqrt();
    if len > 0.0 && len.is_finite() {
        sum.map(|x| x / len)
    } else {
        [0.0; 3]
    }
}

/// Whether `leg` runs at least half its length along `way`, a unit vector
/// to rounding or zero.
fn leans(leg: Leg, way: [f64; 3]) -> bool {
    certified_lo(dot(leg, way)) > 0.5 * certified_hi(norm(leg))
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
