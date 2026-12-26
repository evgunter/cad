//! **The cyclic order of a few rays out of one point, read pair by pair**,
//! and what two corners between such rays share.
//!
//! A corner of a face is the sweep between two of its edges, so whether two
//! corners share material is a question of order alone: four rays about a
//! point, and what lies between which of them each corner covers. A pair of
//! rays leaves in one of a few ways ([`Leave`]), and the order is put together
//! from those. No ray is read against a corner's middle, and two rays that leave
//! nearly opposite ways are asked for no sign: what lies between them orders
//! them.
//!
//! **The pairs are read each by itself, and the order is what all of them
//! allow** ([`Pairs::agree`]). Every order of the rays is tried, and one stands
//! where angles exist that put every two as their reading has them. What every
//! order that stands answers is the answer, so a pair that is not read matters
//! only where the answer turns on it.
//!
//! **A direction is thirty degrees loose.** Two that touch are ordered
//! by the touch, which can be the reverse of the order of their directions
//! there. The two directions are then less than thirty degrees apart: a gap that
//! bends by `κ` and is in the zero `ζ` at the point, and at its least no deeper
//! than that, has a slope of at most `√(4κζ)`, a half where `κζ` is a sixteenth
//! (`crate::touch_arc::bend_slowly`). So a third ray can be read within sixty
//! degrees of one of them and further round from the other. Angles in the
//! rays' own order that are nearest their directions are off by half the
//! greatest reversal, so every two are as far apart as their directions to
//! within thirty degrees. [`Leave::ways`] allows that, and no reading of a third
//! ray is taken for its order against the two. Vertices that stand off their
//! curves by the zero can take the turn to thirty-six degrees. A model of rays
//! with directions up to eighty degrees apart in one touch found no answer
//! denied (the review of PR 10814).
//!
//! **What the two corners share is a stretch from one ray to another.** It is
//! nothing where the two rays run together ([`Leave::Along`]). Else it is
//! something: the two part by more than the band while both run, by the reading
//! that says so (`crate::touch_arc::parts`, or a sign levered at the lesser
//! reach), or they stand sixty degrees apart. No lever is asked of those, so
//! between two edges a dozen `ε` long there may be no more than the band.
//! Running together is not transitive, since each two are allowed the band, so
//! either of two that do may be the first, and each has a place of its own.

use geom_core::NonzeroSign;

/// How one ray leaves a point against another, about the reader's normal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Leave {
    /// Within sixty degrees of it by their directions, and to one side:
    /// counterclockwise (Positive) or clockwise. The two part by more than the
    /// band. The side need not be their directions' (module docs).
    Beside(NonzeroSign),
    /// The two leave together, and never part by more than the band while
    /// both run.
    Along,
    /// Sixty degrees round from it or more, which is proved and is not what is
    /// left where nearer is not. `Some` is the way round, to a hundred and fifty
    /// degrees, and `None` is less than thirty-seven degrees from the opposite
    /// way, where that says nothing.
    Round(Option<NonzeroSign>),
    /// Sixty degrees to the half turn round this way, over a box that lies
    /// either side of a hundred and fifty.
    Half(NonzeroSign),
    /// Within sixty degrees of the opposite way, over a box that lies either
    /// side of what `Round` says.
    Across,
    /// Thirty to a hundred and fifty degrees round this way, over a box that
    /// lies either side of sixty: `Beside` or `Round`.
    Wide(NonzeroSign),
    /// Within sixty degrees of it, and nothing decided which of the first two.
    Unread,
    /// Nothing decided even that. No order is read past one.
    Open,
}

/// The whole turn, in degrees.
// work-bound: unspendable — no loop: an angle
const TURN: i32 = 360;

/// **One way that two rays may stand**: how far the second is round from the
/// first, counterclockwise, in degrees, the least and the most.
#[derive(Clone, Copy, Debug)]
struct Standing {
    least: i32,
    most: i32,
    /// Whether the two run together.
    along: bool,
}

/// Two that run together, the second counterclockwise of the first, and
/// clockwise.
const ALONG: [Standing; 2] = [Standing::of(0, 60).along(), Standing::of(300, TURN).along()];

impl Standing {
    const fn of(least: i32, most: i32) -> Self {
        Self {
            least,
            most,
            along: false,
        }
    }

    const fn along(self) -> Self {
        Self {
            along: true,
            ..self
        }
    }
}

impl Leave {
    /// The ways that the two may stand: thirty degrees past what the reading
    /// says of their directions, either way (module docs). None for a
    /// pair that is open, which leaves no order.
    fn ways(self) -> Vec<Standing> {
        use NonzeroSign::{Negative, Positive};
        match self {
            Self::Open => Vec::new(),
            Self::Along => ALONG.to_vec(),
            Self::Beside(Positive) => vec![Standing::of(0, 90)],
            Self::Beside(Negative) => vec![Standing::of(270, TURN)],
            Self::Unread => vec![
                Standing::of(0, 90),
                Standing::of(270, TURN),
                ALONG[0],
                ALONG[1],
            ],
            Self::Wide(Positive) => vec![Standing::of(0, 180)],
            Self::Wide(Negative) => vec![Standing::of(180, TURN)],
            Self::Round(Some(Positive)) => vec![Standing::of(30, 180)],
            Self::Round(Some(Negative)) => vec![Standing::of(180, 330)],
            Self::Half(Positive) => vec![Standing::of(30, 210)],
            Self::Half(Negative) => vec![Standing::of(150, 330)],
            Self::Round(None) => vec![Standing::of(113, 247)],
            Self::Across => vec![Standing::of(90, 270)],
        }
    }
}

/// How each of `N` rays leaves against each other: ray `j` against ray `i`,
/// for `i` before `j`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pairs<const N: usize>([[Leave; N]; N]);

/// **An order of the rays round the point**, with what runs together in it.
struct Order<const N: usize> {
    /// Each ray's place, counterclockwise from the first.
    at: [usize; N],
    /// Whether the way counterclockwise from ray `i` to ray `j` is no more than
    /// the two running together.
    hair: [[bool; N]; N],
}

impl<const N: usize> Order<N> {
    /// How many places `to` is past `from`.
    fn past(&self, from: usize, to: usize) -> usize {
        (self.at[to] + N - self.at[from]) % N
    }

    /// Whether the sweep from one ray to another goes on past the place of
    /// `ray`.
    fn sweeps(&self, [from, to]: [usize; 2], ray: usize) -> bool {
        self.past(from, ray) < self.past(from, to)
    }
}

/// What the orders tried so far say.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Said {
    /// None was admitted.
    Nothing,
    /// Each says this.
    All(bool),
    /// Two say different things, or one says nothing.
    Unagreed,
}

impl Said {
    fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::Nothing, one) | (one, Self::Nothing) => one,
            (one, other) if one == other => one,
            _ => Self::Unagreed,
        }
    }
}

/// The most that each ray's angle is past each other's: `[i][j]` is ray `j`'s
/// past ray `i`'s, both from the first ray on.
type Most<const N: usize> = [[i32; N]; N];

impl<const N: usize> Pairs<N> {
    /// The pairs as `leave(i, j)` says each, for `i` before `j`.
    pub(crate) fn of(mut leave: impl FnMut(usize, usize) -> Leave) -> Self {
        let mut pairs = Self([[Leave::Along; N]; N]);
        for i in 0..N {
            for j in i + 1..N {
                pairs.0[i][j] = leave(i, j);
            }
        }
        pairs
    }

    /// **What `says` answers at every order that the pairs admit**: `None`
    /// where two orders answer apart, one does not answer, or none is
    /// admitted, and wherever a pair is open.
    ///
    /// An order is admitted where every ray can be given an angle, in the order
    /// of the places, that puts each two as one of their ways has them
    /// ([`Leave::ways`]).
    fn agree(&self, says: impl Fn(&Order<N>) -> Option<bool>) -> Option<bool> {
        let pairs: Vec<_> = (0..N)
            .flat_map(|i| (i + 1..N).map(move |j| (i, j)))
            .collect();
        let mut said = Said::Nothing;
        for code in 0..N.pow(N as u32) {
            let mut left = code;
            let at = [(); N].map(|()| {
                let place = left % N;
                left /= N;
                place
            });
            if at[0] != 0 || !(0..N).all(|place| at.contains(&place)) {
                continue;
            }
            let most = at.map(|from| at.map(|to| if from < to { TURN } else { 0 }));
            let mut order = Order {
                at,
                hair: [[false; N]; N],
            };
            said = said.and(self.over(&pairs, &mut order, most, &says));
        }
        match said {
            Said::All(said) => Some(said),
            Said::Nothing | Said::Unagreed => None,
        }
    }

    /// What `says` answers in this order, with the pairs of `left` still to be
    /// put as each of their ways.
    fn over(
        &self,
        left: &[(usize, usize)],
        order: &mut Order<N>,
        most: Most<N>,
        says: &impl Fn(&Order<N>) -> Option<bool>,
    ) -> Said {
        let Some((&(i, j), left)) = left.split_first() else {
            return says(order).map_or(Said::Unagreed, Said::All);
        };
        let mut said = Said::Nothing;
        for way in self.0[i][j].ways() {
            // Angles are from the first ray on, so a ray placed before another
            // is a turn further round from it.
            let round = if order.at[i] < order.at[j] { 0 } else { TURN };
            let most = tighter(most, (i, j), way.most - round);
            let most = tighter(most, (j, i), round - way.least);
            // A ray that has to be past itself has no angle.
            if (0..N).any(|r| most[r][r] < 0) {
                continue;
            }
            let on = way.most <= TURN / 2;
            order.hair[i][j] = way.along && on;
            order.hair[j][i] = way.along && !on;
            said = said.and(self.over(left, order, most, says));
            if said == Said::Unagreed {
                break;
            }
        }
        said
    }
}

/// `most` with ray `j`'s angle no more than `by` past ray `i`'s, and what that
/// says of every other two through them.
fn tighter<const N: usize>(most: Most<N>, (i, j): (usize, usize), by: i32) -> Most<N> {
    let mut out = most;
    for (r, out) in out.iter_mut().enumerate() {
        for (s, out) in out.iter_mut().enumerate() {
            *out = (*out).min(most[r][i] + by + most[j][s]);
        }
    }
    out
}

impl Pairs<4> {
    /// **Whether two corners share material**: the first the sweep
    /// counterclockwise from ray 0 to ray 1, the second from ray 2 to ray 3.
    /// They do where a stretch is in both whose two ends do not run together
    /// (module docs). `None` where the pairs do not say, and for a corner whose
    /// own two bounds run together, which is nothing or the whole turn.
    pub(crate) fn corners_share(&self) -> Option<bool> {
        self.agree(|order| {
            let hair = |[from, to]: [usize; 2]| order.hair[from][to];
            let corners = [[0, 1], [2, 3]];
            if corners
                .iter()
                .any(|&[from, to]| hair([from, to]) || hair([to, from]))
            {
                return None;
            }
            // What both sweep starts where one does inside the other, and ends
            // where the first of them ends.
            let [one, other] = corners;
            Some([(one, other), (other, one)].iter().any(|&(starts, over)| {
                let from = starts[0];
                let first = order.past(from, starts[1]) < order.past(from, over[1]);
                let to = if first { starts[1] } else { over[1] };
                order.sweeps(over, from) && !hair([from, to])
            }))
        })
    }
}

impl Pairs<3> {
    /// **Whether ray 2 is strictly inside the corner** swept counterclockwise
    /// from ray 0 to ray 1, and runs with neither. `None` as
    /// [`Pairs::corners_share`].
    pub(crate) fn holds(&self) -> Option<bool> {
        self.agree(|order| {
            let hair = |from: usize, to: usize| order.hair[from][to];
            (!hair(0, 1) && !hair(1, 0))
                .then(|| order.sweeps([0, 1], 2) && !hair(0, 2) && !hair(2, 1))
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod ray_order_rows {
    use core::f64::consts::{PI, TAU};

    use super::{Leave, NonzeroSign, Pairs};

    /// Two angles as a pair of rays exactly read.
    fn exact(a: f64, b: f64) -> Leave {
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
        } else if off.abs() < 5.0 * PI / 6.0 {
            Leave::Round(Some(way))
        } else {
            Leave::Round(None)
        }
    }

    /// A ray of the model: which cluster it is in, its place there, and its
    /// direction.
    #[derive(Clone, Copy, Debug)]
    struct Ray {
        cluster: usize,
        rank: usize,
        angle: f64,
    }

    /// Places a cluster is from the next, far past its own.
    const APART: usize = 100;

    /// How the model's ray `y` leaves against `x`. Two of one cluster within
    /// sixty degrees go by their places, whatever their directions say, and run
    /// together where those are one apart or none.
    fn modelled(x: Ray, y: Ray) -> Leave {
        let off = (y.angle - x.angle + PI).rem_euclid(TAU) - PI;
        if x.cluster != y.cluster || off.abs() >= PI / 3.0 {
            return exact(x.angle, y.angle);
        }
        match x.rank.abs_diff(y.rank) {
            0 | 1 => Leave::Along,
            _ if y.rank > x.rank => Leave::Beside(NonzeroSign::Positive),
            _ => Leave::Beside(NonzeroSign::Negative),
        }
    }

    /// **No answer denies the rays, and few refuse where every pair is read.**
    /// Rays stand in clusters, and within one their order is not that of their
    /// directions, which are up to twenty degrees apart, as those of edges in
    /// one touch's arc are. Some pairs are left unread. Two corners share where
    /// both sweep two places or more, and a ray is inside a corner two places
    /// or more from its bounds. Red where a reading of a third ray is taken for
    /// its order against two that touch, where running together is taken for one
    /// place, and where a stretch between two that do is taken for material.
    #[test]
    fn corners_answer_as_rays_whose_directions_mislead() {
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut below = |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            usize::try_from(state >> 33).unwrap() % n
        };
        let (mut answered, mut whole, mut refused) = (0, 0, 0);
        for _ in 0..4_000 {
            let clusters = 1 + below(4);
            // In twenty-fourths of the turn, three apart or more.
            let mut centres = vec![below(24)];
            while centres.len() < clusters {
                let centre = below(24);
                let clear = |&c: &usize| (3..=21).contains(&((centre + 24 - c) % 24));
                if centres.iter().all(clear) {
                    centres.push(centre);
                }
            }
            centres.sort_unstable();
            let rays = [(); 4].map(|()| {
                let cluster = below(clusters);
                let lean = f64::from(u32::try_from(below(2_001)).unwrap()) / 100.0 - 10.0;
                Ray {
                    cluster,
                    rank: below(5),
                    angle: f64::from(u32::try_from(centres[cluster]).unwrap()) * TAU / 24.0
                        + lean.to_radians(),
                }
            });
            let turn = clusters * APART;
            let past = |from: usize, to: usize| {
                let at = |r: usize| rays[r].cluster * APART + rays[r].rank;
                (at(to) + turn - at(from)) % turn
            };
            let hidden = if below(4) == 0 { below(64) } else { 0 };
            let leave = |i: usize, j: usize| {
                if hidden >> (i * (5 - i) / 2 + j - 1 - i) & 1 == 1 {
                    Leave::Unread
                } else {
                    modelled(rays[i], rays[j])
                }
            };
            let tied = |i: usize, j: usize| past(i, j).min(past(j, i)) < 2;
            let mut check = |said: Option<bool>, truth: bool| match said {
                Some(said) => {
                    assert_eq!(said, truth, "{rays:?}, unread {hidden:b}");
                    answered += 1;
                }
                None if hidden == 0 => refused += 1,
                None => {}
            };
            if !tied(0, 1) {
                whole += usize::from(hidden == 0);
                let inside = past(0, 2) < past(0, 1) && past(0, 2).min(past(2, 1)) >= 2;
                check(Pairs::<3>::of(leave).holds(), inside);
            }
            if !tied(0, 1) && !tied(2, 3) {
                whole += usize::from(hidden == 0);
                let both = |from: usize, to: usize, [on, end]: [usize; 2]| {
                    past(on, from) < past(on, end) && past(from, to).min(past(from, end)) >= 2
                };
                let share = both(0, 1, [2, 3]) || both(2, 3, [0, 1]);
                check(Pairs::<4>::of(leave).corners_share(), share);
            }
        }
        assert!(answered > 3_500, "{answered}");
        assert!(refused * 40 < whole, "{refused} of {whole}");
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

    /// **A pair that lies either side of sixty degrees is tried as each.** The
    /// nearer way alone answers in the first pose and the further one alone in
    /// the second, and in neither does the pair. Red where it is taken for one
    /// of the two.
    #[test]
    fn a_pair_either_side_of_sixty_is_tried_as_each() {
        let (on, back) = (NonzeroSign::Positive, NonzeroSign::Negative);
        let said = |first: Leave, [second, third]: [Leave; 2]| {
            Pairs::<3>::of(|i, j| match (i, j) {
                (0, 1) => first,
                (0, 2) => second,
                _ => third,
            })
            .holds()
        };
        let (near, far) = (Leave::Beside(on), Leave::Round(Some(on)));
        let poses = [
            (Leave::Round(Some(back)), [Some(false), None]),
            (Leave::Across, [None, Some(true)]),
        ];
        for (second, each) in poses {
            let rest = [second, Leave::Beside(back)];
            assert_eq!([said(near, rest), said(far, rest)], each);
            assert_eq!(said(Leave::Wide(on), rest), None);
        }
    }

    /// **What a box needs is not allowed at a point, and is over a box.** Two
    /// corners meet along a bound at 60 degrees, and the second ends at 210,
    /// where a pair at sixty reads as round and one at a hundred and fifty as
    /// near opposite. They share nothing. Then a ray round from both bounds of a
    /// corner, one way: it is outside where the corner is under a hundred and
    /// fifty degrees, and not read where that may be a half turn. Red where
    /// either range is taken for the other.
    #[test]
    fn a_box_is_allowed_more_than_a_point() {
        let on = NonzeroSign::Positive;
        let (round, opposite) = (Leave::Round(Some(on)), Leave::Round(None));
        let said = |across: Leave| {
            Pairs::<4>::of(|i, j| match (i, j) {
                (0, 1 | 2) => round,
                (1, 2) => Leave::Along,
                _ => across,
            })
            .corners_share()
        };
        assert_eq!(said(opposite), Some(false));
        assert_eq!(said(Leave::Across), None);
        let said = |turn: Leave| {
            let leave = |i, j| if (i, j) == (0, 1) { turn } else { round };
            Pairs::<3>::of(leave).holds()
        };
        assert_eq!(said(round), Some(false));
        assert_eq!(said(Leave::Half(on)), None);
    }

    /// **Two that touch, with a third about sixty degrees from them, are in the
    /// touch's order.** Two stand at 58 and 62 degrees from the first, and their
    /// touch puts the further one first: it is in the corner from the first ray
    /// to the nearer. Then the first two touch, the second a hair short of the
    /// first, and the third, sixty degrees on, is nearer the second by its
    /// direction: it is in the corner that is all but the hair. Red where the
    /// first is ordered by how far each is from the first ray, or the second by
    /// the sign of the last two.
    #[test]
    fn a_touch_across_sixty_degrees_is_the_touchs_to_order() {
        let (on, back) = (NonzeroSign::Positive, NonzeroSign::Negative);
        let said = |[one, two, three]: [Leave; 3]| {
            Pairs::<3>::of(|i, j| match (i, j) {
                (0, 1) => one,
                (0, 2) => two,
                _ => three,
            })
            .holds()
        };
        let far = |way| Leave::Round(Some(way));
        for (way, other, held) in [(on, back, true), (back, on, false)] {
            let across = [Leave::Beside(way), far(way), Leave::Beside(other)];
            assert_eq!(said(across), Some(held), "58 and 62 degrees, {way:?}");
            let beyond = [Leave::Beside(other), far(way), Leave::Beside(way)];
            assert_eq!(said(beyond), Some(held), "a hair short, {way:?}");
        }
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
