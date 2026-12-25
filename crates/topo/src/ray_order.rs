//! **The cyclic order of a few rays out of one point, read pair by pair**,
//! and what two corners between such rays share.
//!
//! A corner of a face is the sweep between two of its edges, so whether two
//! corners share material is a question of order alone: four rays about a
//! point, and which gaps between successive ones each corner covers. A pair
//! of rays leaves in one of a few ways ([`Leave`]), and the order is put
//! together from those. No ray is read against a corner's middle, and two rays that
//! leave nearly opposite ways are asked for no sign: what lies between them
//! orders them.
//!
//! **Why a shared gap is enough.** A gap stands between two rays that are
//! [`Leave::Beside`] one another or [`Leave::Round`]. The first part by more
//! than the band while both run, by the reading that says so
//! (`crate::touch_arc::parts`, or a sign levered at the lesser reach), and
//! the second stand sixty degrees apart. So a gap is wider than the band, and
//! what is thinner is [`Leave::Along`], which leaves none.
//!
//! **A pair that is not read is tried each way that a body could have it.**
//! The orders tried are those that all the other pairs admit, and where every
//! one gives the same answer the pair did not matter ([`Pairs::agree`]).

use core::cmp::Ordering;

use geom_core::NonzeroSign;

/// How one ray leaves a point against another, about the reader's normal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Leave {
    /// Within sixty degrees of it, and to one side: counterclockwise
    /// (Positive) or clockwise. The two part by more than the band.
    Beside(NonzeroSign),
    /// The two leave together, and never part by more than the band while
    /// both run.
    Along,
    /// Sixty degrees round from it or more, which is proved and is not what is
    /// left where nearer is not. `Some` is the shorter way round, proved, and
    /// `None` is within sixty degrees of the opposite way, where that says
    /// nothing.
    Round(Option<NonzeroSign>),
    /// Thirty to a hundred and fifty degrees round this way, over a box that
    /// lies either side of sixty: `Beside` or `Round`.
    Wide(NonzeroSign),
    /// Within sixty degrees of it, and nothing decided which of the first two.
    Unread,
    /// Nothing decided even that. No order is read past one.
    Open,
}

impl Leave {
    /// The ways that a pair which is not read may be: each is tried, and every
    /// member of a box has it one of them. None for one that is read, and for
    /// one that is open, which leaves no order.
    fn ways(self) -> Vec<Self> {
        match self {
            Self::Unread => vec![
                Self::Beside(NonzeroSign::Positive),
                Self::Along,
                Self::Beside(NonzeroSign::Negative),
            ],
            Self::Wide(way) if geom_brep::r1(41) => vec![Self::Round(Some(way))],
            Self::Wide(way) if geom_brep::r1(42) => vec![Self::Beside(way)],
            Self::Wide(way) => vec![Self::Beside(way), Self::Round(Some(way))],
            Self::Beside(_) | Self::Along | Self::Round(_) | Self::Open => Vec::new(),
        }
    }
}

impl Leave {
    /// The first ray against the second, given the second against the first.
    pub(crate) fn flipped(self) -> Self {
        match self {
            Self::Beside(way) => Self::Beside(way.flip()),
            Self::Round(way) => Self::Round(way.map(NonzeroSign::flip)),
            Self::Wide(way) => Self::Wide(way.flip()),
            Self::Along | Self::Unread | Self::Open => self,
        }
    }
}

/// How each of `N` rays leaves against each other: `self.0[i][j]` is ray `j`
/// against ray `i`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pairs<const N: usize>([[Leave; N]; N]);

impl<const N: usize> Pairs<N> {
    /// The pairs as `leave(i, j)` says each, for `i` before `j`.
    pub(crate) fn of(mut leave: impl FnMut(usize, usize) -> Leave) -> Self {
        let mut pairs = Self([[Leave::Along; N]; N]);
        for i in 0..N {
            for j in i + 1..N {
                pairs.set((i, j), leave(i, j));
            }
        }
        pairs
    }

    fn set(&mut self, (i, j): (usize, usize), leave: Leave) {
        self.0[i][j] = leave;
        self.0[j][i] = leave.flipped();
    }

    /// **The rays' places round the point**, counterclockwise from the first,
    /// two that run together at one place; `None` where no order has every
    /// pair as it is, and never for one that is not known: each pair is read
    /// ([`Self::agree`]).
    fn places(&self) -> Option<[usize; N]> {
        // Where the ray stands past the first: with it, just past it, further
        // round, or just short of it again.
        let sector = |r: usize| -> Option<u32> {
            match self.0[0][r] {
                _ if r == 0 => Some(0),
                Leave::Along => Some(0),
                Leave::Beside(NonzeroSign::Positive) => Some(1),
                Leave::Round(_) => Some(2),
                Leave::Beside(NonzeroSign::Negative) => Some(3),
                Leave::Wide(_) | Leave::Unread | Leave::Open => None,
            }
        };
        let by = |way| match way {
            NonzeroSign::Positive => Ordering::Less,
            NonzeroSign::Negative => Ordering::Greater,
        };
        let order = |r: usize, s: usize| -> Option<Ordering> {
            if r == s {
                return Some(Ordering::Equal);
            }
            let (a, b) = (sector(r)?, sector(s)?);
            // Either side of the first ray, where the round is cut. Two that
            // stand just past it and just short of it are apart, and the one
            // past it is the later.
            let across = a.min(b) == 1 && a.max(b) == 3;
            let cut = a == 0 || b == 0 || across;
            Some(match self.0[r][s] {
                Leave::Beside(way) if across && by(way) == a.cmp(&b) => return None,
                _ if cut => a.cmp(&b),
                Leave::Beside(way) => by(way),
                Leave::Along => Ordering::Equal,
                Leave::Round(_) if a != b => a.cmp(&b),
                Leave::Round(way) => {
                    // How far past the first, by thirds of the turn: before
                    // the opposite way, about it, and after.
                    let third = |r: usize| -> u32 {
                        match self.0[0][r] {
                            Leave::Round(Some(NonzeroSign::Positive)) => 0,
                            Leave::Round(Some(NonzeroSign::Negative)) => 2,
                            _ => 1,
                        }
                    };
                    match (third(r).cmp(&third(s)), way) {
                        (apart, None) if !geom_brep::r1(44) && apart.is_ne() => apart,
                        (apart, Some(_)) if !geom_brep::r1(43) && third(r).abs_diff(third(s)) == 2 => apart,
                        // Two in one third are not opposite.
                        (_, way) => by(way?),
                    }
                }
                Leave::Wide(_) | Leave::Unread | Leave::Open => return None,
            })
        };
        let mut below = [0; N];
        for (r, below) in below.iter_mut().enumerate() {
            for s in 0..N {
                *below += usize::from(order(s, r)? == Ordering::Less);
            }
        }
        for r in 0..N {
            for s in 0..N {
                if order(r, s)? != below[r].cmp(&below[s]) {
                    return None;
                }
                // Two at one place are one ray to every other.
                let one = |p: Leave| matches!(p, Leave::Along);
                if below[r] == below[s] && r != s {
                    let same = |t: usize| {
                        t == r
                            || t == s
                            || !matches!((self.0[r][t], self.0[s][t]), (Leave::Beside(x), Leave::Beside(y)) if x != y)
                                && one(self.0[r][t]) == one(self.0[s][t])
                    };
                    if !(0..N).all(same) {
                        return None;
                    }
                }
            }
        }
        // From how many rays stand before each to how many places do.
        Some(below.map(|b| (0..b).filter(|b| below.contains(b)).count()))
    }

    /// **What `says` answers at every order that the pairs admit**: `None`
    /// where two orders answer apart, one does not answer, or none is
    /// admitted.
    ///
    /// Each pair not read is tried each way that it may be ([`Leave::ways`]).
    /// One that is open is not, so the answer is `None`. Running together is no transitive reading, since each allows the
    /// band. So where no order has every pair as it is, a pair that runs
    /// together is tried to either side too: the two part by less than the
    /// band, and either may be first.
    pub(crate) fn agree(self, says: impl Fn(&[usize; N]) -> Option<bool>) -> Option<bool> {
        let open = |free: fn(Leave) -> bool| -> Vec<(usize, usize)> {
            (0..N)
                .flat_map(|i| (i + 1..N).map(move |j| (i, j)))
                .filter(|&(i, j)| free(self.0[i][j]))
                .collect()
        };
        if !geom_brep::r1(2) && !open(|p| p == Leave::Open).is_empty() {
            return None;
        }
        let unread = open(|p| !p.ways().is_empty());
        match self.over(&unread, &says) {
            Tried::Admitted(said) => said,
            Tried::Nothing => {
                let loose = open(|p| p == Leave::Along || !p.ways().is_empty());
                match self.over(&loose, &says) {
                    Tried::Admitted(said) => said,
                    Tried::Nothing => None,
                }
            }
        }
    }

    /// The answers of `says` with the pairs of `free` tried each way.
    fn over(
        mut self,
        free: &[(usize, usize)],
        says: &impl Fn(&[usize; N]) -> Option<bool>,
    ) -> Tried {
        let Some((&pair, rest)) = free.split_first() else {
            return self
                .places()
                .map_or(Tried::Nothing, |places| Tried::Admitted(says(&places)));
        };
        let mut tried = Tried::Nothing;
        let (i, j) = pair;
        // A tie loosened is tried as one that is not read.
        let ways = match self.0[i][j] {
            Leave::Along => Leave::Unread.ways(),
            leave => leave.ways(),
        };
        for way in ways {
            self.set(pair, way);
            tried = match (tried, self.over(rest, says)) {
                (one, Tried::Nothing) | (Tried::Nothing, one) => one,
                (Tried::Admitted(one), Tried::Admitted(other)) => {
                    Tried::Admitted(one.filter(|_| one == other))
                }
            };
        }
        tried
    }
}

/// What the orders tried said ([`Pairs::over`]).
enum Tried {
    /// No order was admitted.
    Nothing,
    /// Some were, and this is what all of them say, `None` where they do not
    /// say one thing.
    Admitted(Option<bool>),
}

impl Pairs<4> {
    /// **Whether two corners share material**: the first the sweep
    /// counterclockwise from ray 0 to ray 1, the second from ray 2 to ray 3.
    /// They do where one gap between successive rays is in both (module docs).
    /// `None` where the pairs do not say, and for a corner whose own two
    /// bounds run together, which is nothing or the whole turn.
    pub(crate) fn corners_share(self) -> Option<bool> {
        self.agree(|at| {
            let places = at.iter().max().map_or(0, |most| most + 1);
            let covers = |from: usize, to: usize, gap: usize| {
                let past = |place: usize| (place + places - from) % places;
                past(gap) < past(to)
            };
            if at[0] == at[1] || at[2] == at[3] {
                return geom_brep::r1(6).then_some(false);
            }
            Some((0..places).any(|gap| covers(at[0], at[1], gap) && covers(at[2], at[3], gap)))
        })
    }
}

impl Pairs<3> {
    /// **Whether ray 2 is strictly inside the corner** swept counterclockwise
    /// from ray 0 to ray 1. `None` as [`Pairs::corners_share`].
    pub(crate) fn holds(self) -> Option<bool> {
        self.agree(|at| {
            let places = at.iter().max().map_or(0, |most| most + 1);
            let past = |place: usize| (place + places - at[0]) % places;
            (at[0] != at[1]).then(|| at[2] != at[0] && past(at[2]) < past(at[1]))
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use core::f64::consts::{PI, TAU};

    use super::{Leave, NonzeroSign, Pairs};

    /// Two angles as a pair of rays exactly read.
    fn exact(a: f64, b: f64) -> Leave {
        read(a, b, 5.0 * PI / 6.0)
    }

    /// [`exact`], no side said from `most` round on.
    fn read(a: f64, b: f64, most: f64) -> Leave {
        let off = (b - a + PI).rem_euclid(TAU) - PI;
        let way = if off > 0.0 {
            NonzeroSign::Positive
        } else {
            NonzeroSign::Negative
        };
        if off.abs() < 1e-12 {
            Leave::Along
        } else if off.abs() < PI / 3.0 {
            Leave::Beside(way)
        } else if off.abs() < most {
            Leave::Round(Some(way))
        } else {
            Leave::Round(None)
        }
    }

    /// Whether two sweeps share more than a bound, by their overlap.
    fn sweeps_share([a, b, c, d]: [f64; 4]) -> bool {
        let (one, off, two) = (
            (b - a).rem_euclid(TAU),
            (c - a).rem_euclid(TAU),
            (d - c).rem_euclid(TAU),
        );
        one.min(off + two) - off > 1e-9 || one.min(off + two - TAU) > 1e-9
    }

    /// Every fourth ray at one of these: steps that put pairs in each kind,
    /// and one hair off each of the axes.
    fn angles() -> Vec<f64> {
        let mut out: Vec<f64> = (0..8).map(|i| f64::from(i) * TAU / 8.0 + 0.1).collect();
        out.extend([0.0, 1.0, 2.0, 3.0].map(|q| q * 0.5 * PI));
        out.extend([1e-3, PI + 1e-3]);
        out
    }

    /// **Corners read pair by pair share what their sweeps do**, at every four
    /// of the angles above, and a ray is inside a corner where it is in its
    /// sweep. Red where a pair kind is ordered wrongly.
    #[test]
    fn corners_share_what_their_sweeps_do() {
        let angles = angles();
        let mut asked = 0;
        for &a in &angles {
            for &b in &angles {
                if exact(a, b) == Leave::Along {
                    continue;
                }
                for &c in &angles {
                    let held = Pairs::<3>::of(|i, j| exact([a, b, c][i], [a, b, c][j])).holds();
                    let past = (c - a).rem_euclid(TAU);
                    let inside =
                        past > 1e-9 && past < (b - a).rem_euclid(TAU) - 1e-9 && TAU - past > 1e-9;
                    assert_eq!(held, Some(inside), "{a} {b} holds {c}");
                    for &d in &angles {
                        if exact(c, d) == Leave::Along {
                            continue;
                        }
                        let rays = [a, b, c, d];
                        // The opposite way begins to say nothing somewhere
                        // from two thirds of the half turn to five sixths.
                        for most in [2.0 * PI / 3.0, 5.0 * PI / 6.0] {
                            let said =
                                Pairs::<4>::of(|i, j| read(rays[i], rays[j], most)).corners_share();
                            assert_eq!(said, Some(sweeps_share(rays)), "{rays:?}");
                        }
                        asked += 1;
                    }
                }
            }
        }
        assert!(asked > 30_000, "{asked}");
    }

    /// **A pair that is not read refuses only where it matters.** Two corners
    /// that leave one ray and sweep the same way share whichever of them starts
    /// first. Two back to back about it share nothing where they run together
    /// and a horn where they do not. Red where an unread pair refuses by
    /// itself, and where it is taken for a side.
    #[test]
    fn an_unread_pair_matters_only_where_the_orders_disagree() {
        let rays = |rays: [f64; 4], open: (usize, usize)| {
            Pairs::<4>::of(|i, j| {
                if (i, j) == open {
                    Leave::Unread
                } else {
                    exact(rays[i], rays[j])
                }
            })
            .corners_share()
        };
        assert_eq!(rays([0.0, 1.5, 0.0, 2.5], (0, 2)), Some(true));
        assert_eq!(rays([0.0, 1.5, 4.0, 0.0], (0, 3)), None);
    }

    /// **A corner whose own two bounds run together is not read**: it is
    /// nothing, or the whole turn. Red where it is taken for nothing.
    #[test]
    fn a_corner_of_no_turn_says_nothing() {
        let (on, back) = (NonzeroSign::Positive, NonzeroSign::Negative);
        let four = Pairs::<4>::of(|i, j| match (i, j) {
            (0, 1) => Leave::Along,
            (0 | 1, 2) => Leave::Round(Some(on)),
            (0 | 1, _) => Leave::Round(Some(back)),
            _ => Leave::Round(None),
        });
        assert_eq!(four.corners_share(), None);
        let three = Pairs::<3>::of(|i, j| match (i, j) {
            (0, 1) => Leave::Along,
            _ => Leave::Round(None),
        });
        assert_eq!(three.holds(), None);
    }

    /// **A pair that lies either side of sixty degrees is tried as each.** By
    /// degrees from the first ray, the last stands thirty-five short of it in
    /// the first pose, and no order has it further. In the second, the second
    /// stands a hundred and forty short, and the two readings answer apart. Red
    /// where either is taken for one of the two.
    #[test]
    fn a_pair_either_side_of_sixty_is_tried_as_each() {
        let (on, back) = (NonzeroSign::Positive, NonzeroSign::Negative);
        let said = |wide: (usize, usize), rest: [Leave; 5]| {
            let mut rest = rest.into_iter();
            Pairs::<4>::of(|i, j| {
                if (i, j) == wide {
                    Leave::Wide(back)
                } else {
                    rest.next().unwrap()
                }
            })
            .corners_share()
        };
        let round = |way| Leave::Round(Some(way));
        let (none, on_it, short) = (Leave::Round(None), Leave::Beside(on), Leave::Beside(back));
        assert_eq!(
            said((0, 3), [on_it, none, none, short, round(on)]),
            Some(false)
        );
        assert_eq!(
            said((0, 1), [round(back), short, round(on), round(on), on_it]),
            None
        );
    }

    /// **A pair that is open leaves no order**, whatever the rest say: a ray
    /// across from a corner's two bounds, and open to one of them.
    #[test]
    fn an_open_pair_refuses() {
        let said = |open: Leave| {
            Pairs::<3>::of(|i, j| match (i, j) {
                (0, 1) => Leave::Beside(NonzeroSign::Positive),
                (0, 2) => Leave::Round(None),
                _ => open,
            })
            .holds()
        };
        assert_eq!(said(Leave::Round(None)), Some(false));
        assert_eq!(said(Leave::Open), None);
        // One whose order does not hang on it in some of the ways that another
        // may be, and does in the rest: those are not to be passed over.
        let (on, back) = (NonzeroSign::Positive, NonzeroSign::Negative);
        let boxed = Pairs::<4>::of(|i, j| match (i, j) {
            (0, 1) => Leave::Wide(on),
            (0, 2) => Leave::Wide(back),
            (0, 3) => Leave::Unread,
            (1, 2) => Leave::Round(Some(back)),
            (1, 3) => Leave::Open,
            _ => Leave::Round(Some(on)),
        });
        assert_eq!(boxed.corners_share(), None);
    }

    /// **Three rays that each run with the next, and the first and last not,
    /// are read where the order between does not matter.** One corner is all
    /// round but for a hair, and the other's first bound runs with both of its
    /// own: they share wherever in the hair that is. The hair itself, for the
    /// first of the two, is shared or not as the order goes. Red where a chain
    /// of ties refuses by itself.
    #[test]
    fn a_chain_of_ties_is_no_contradiction() {
        let said = |hair: NonzeroSign| {
            Pairs::<4>::of(|i, j| match (i, j) {
                (0, 2 | 3) => Leave::Along,
                (2, 3) => Leave::Beside(hair),
                (0, _) => Leave::Round(Some(NonzeroSign::Positive)),
                _ => Leave::Round(Some(NonzeroSign::Negative)),
            })
            .corners_share()
        };
        assert_eq!(said(NonzeroSign::Negative), Some(true));
        assert_eq!(said(NonzeroSign::Positive), None);
    }

    /// **Pairs that no rays could have refuse**: one ray just past the first
    /// and one just short of it, of which the one past is said to be the
    /// earlier. Red where the cut at the first ray hides it.
    #[test]
    fn pairs_that_contradict_each_other_are_no_order() {
        let (on, back) = (NonzeroSign::Positive, NonzeroSign::Negative);
        let said = |across: Leave| {
            Pairs::<3>::of(|i, j| match (i, j) {
                (0, 1) => Leave::Beside(on),
                (0, 2) => Leave::Beside(back),
                _ => across,
            })
            .holds()
        };
        assert_eq!(said(Leave::Beside(back)), Some(false), "either side of it");
        assert_eq!(said(Leave::Beside(on)), None);
        assert_eq!(said(Leave::Round(None)), Some(false));
    }
}
