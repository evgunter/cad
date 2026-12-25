//! Review probe (PR 10814, reviewer R2, second round): the order of four rays
//! (`ray_order::Pairs`) against rays whose true order is known, each pair read
//! as a reader that is right but partial could read it.
//!
//! **The model.** Rays stand in clusters. The rays of one cluster leave within
//! twenty degrees of each other and are ordered by a hidden rank, which their
//! directions do not show (two edges in a touch's arc). Two with one rank run
//! together. Clusters stand forty-five degrees apart or more, so two rays of
//! two clusters are ordered by their directions. A pair is read as the census
//! reads it (`Leaving::of`): within sixty degrees `Beside` by the rank or the
//! direction, or `Along`, or not at all (`Unread`); further round, `Round` with
//! the shorter way where the sine is past a half.
//!
//! **What is asked.** An answer, where one is given, is the true one: the two
//! corners share a gap between two successive places or they do not.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom_core::NonzeroSign;

use crate::ray_order::{Leave, Pairs};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// A ray: its cluster's place round the point, its rank in the cluster, and
/// its own direction.
#[derive(Clone, Copy, Debug)]
struct Ray {
    cluster: usize,
    rank: u64,
    angle: f64,
}

/// How far apart the rays of one cluster may point, in degrees: twenty, or
/// `R2_ORDER_SPREAD`. At nothing, the directions of two that touch never
/// differ, so no third ray is within sixty degrees of one and not of the other.
fn spread() -> f64 {
    std::env::var("R2_ORDER_SPREAD")
        .ok()
        .and_then(|d| d.parse().ok())
        .unwrap_or(20.0)
}

fn rays(rng: &mut Rng, n: usize) -> Vec<Ray> {
    // Up to n clusters, their centres 45 degrees apart or more.
    let count = 1 + rng.below(n as u64) as usize;
    let mut centres: Vec<f64> = Vec::new();
    while centres.len() < count {
        let c = if rng.below(3) == 0 {
            // On a grid, so that pairs stand at the sixty and the thirty degree
            // marks and opposite.
            f64::from(rng.below(24) as u32) * TAU / 24.0
        } else {
            rng.unit() * TAU
        };
        let far = |d: f64| {
            let off = (c - d + PI).rem_euclid(TAU) - PI;
            off.abs() >= 45.0_f64.to_radians()
        };
        if centres.iter().all(|&d| far(d)) {
            centres.push(c);
        }
    }
    centres.sort_by(f64::total_cmp);
    (0..n)
        .map(|_| {
            let cluster = rng.below(count as u64) as usize;
            Ray {
                cluster,
                rank: rng.below(3),
                angle: centres[cluster] + (rng.unit() - 0.5) * spread().to_radians(),
            }
        })
        .collect()
}

fn way(positive: bool) -> NonzeroSign {
    if positive {
        NonzeroSign::Positive
    } else {
        NonzeroSign::Negative
    }
}

/// The pair as a reader that is right reads it; `hide` leaves out what it may.
fn read(x: Ray, y: Ray, hide: bool) -> Leave {
    let off = (y.angle - x.angle + PI).rem_euclid(TAU) - PI;
    if off.cos() > 0.5 {
        if hide {
            return Leave::Unread;
        }
        if x.cluster == y.cluster {
            if x.rank == y.rank {
                Leave::Along
            } else {
                Leave::Beside(way(y.rank > x.rank))
            }
        } else {
            Leave::Beside(way(off > 0.0))
        }
    } else if off.sin() > 0.5 {
        Leave::Round(Some(NonzeroSign::Positive))
    } else if off.sin() < -0.5 {
        Leave::Round(Some(NonzeroSign::Negative))
    } else {
        Leave::Round(None)
    }
}

/// The rays' true places round the point, from the first cluster's least rank.
fn places(rays: &[Ray]) -> Vec<usize> {
    let mut keys: Vec<(usize, u64)> = rays.iter().map(|r| (r.cluster, r.rank)).collect();
    keys.sort_unstable();
    keys.dedup();
    rays.iter()
        .map(|r| keys.iter().position(|k| *k == (r.cluster, r.rank)).unwrap())
        .collect()
}

/// Whether the sweeps from 0 to 1 and from 2 to 3 share a gap; `None` where
/// one's two bounds are at one place.
fn share(at: &[usize]) -> Option<bool> {
    let n = at.iter().max().unwrap() + 1;
    if at[0] == at[1] || at[2] == at[3] {
        return None;
    }
    let covers = |from: usize, to: usize, gap: usize| (gap + n - from) % n < (to + n - from) % n;
    Some((0..n).any(|g| covers(at[0], at[1], g) && covers(at[2], at[3], g)))
}

/// **No answer of four rays denies their true order**, with every pair read
/// and with some left unread. Prints how many were answered.
#[test]
fn review_10814_r2_an_order_read_in_part_never_denies_the_true_one() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let rounds: u64 = std::env::var("R2_ORDER_ROUNDS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(300_000);
    let (mut answered, mut refused, mut wrong, mut full_refused) = (0u64, 0u64, 0u64, 0u64);
    let mut shown = 0;
    for _ in 0..rounds {
        let four = rays(&mut rng, 4);
        let truth = share(&places(&four));
        let hidden = rng.below(4) == 0;
        let mask = if hidden { rng.below(64) } else { 0 };
        let mut k = 0;
        let pairs = Pairs::<4>::of(|i, j| {
            k += 1;
            read(four[i], four[j], mask >> (k - 1) & 1 == 1)
        });
        let said = pairs.corners_share();
        match (said, truth) {
            (None, _) => {
                refused += 1;
                full_refused += u64::from(mask == 0 && truth.is_some());
                if mask == 0 && truth.is_some() && shown < 12 {
                    shown += 1;
                    eprintln!("REFUSED with every pair read: {four:?} truth {truth:?}");
                }
            }
            (Some(_), None) => {
                wrong += 1;
                eprintln!(
                    "ANSWERED a corner whose bounds run together: {four:?} mask {mask:b} said {said:?}"
                );
            }
            (Some(s), Some(t)) if s == t => answered += 1,
            (Some(s), Some(t)) => {
                wrong += 1;
                if wrong < 40 {
                    eprintln!("WRONG: {four:?} mask {mask:b} said {s} truth {t}");
                }
            }
        }
    }
    eprintln!(
        "R2 order: answered {answered}, refused {refused} (with every pair read and a true answer: {full_refused}), wrong {wrong}"
    );
    assert_eq!(wrong, 0);
}

/// The same for three rays: whether the third is strictly inside the corner
/// from the first to the second.
#[test]
fn review_10814_r2_a_ray_read_in_part_is_never_put_on_the_wrong_side() {
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    let (mut answered, mut refused, mut wrong) = (0u64, 0u64, 0u64);
    for _ in 0..200_000 {
        let three = rays(&mut rng, 3);
        let at = places(&three);
        let n = at.iter().max().unwrap() + 1;
        let past = |p: usize| (p + n - at[0]) % n;
        let truth = (at[0] != at[1]).then(|| at[2] != at[0] && past(at[2]) < past(at[1]));
        let mask = if rng.below(4) == 0 { rng.below(8) } else { 0 };
        let mut k = 0;
        let pairs = Pairs::<3>::of(|i, j| {
            k += 1;
            read(three[i], three[j], mask >> (k - 1) & 1 == 1)
        });
        match (pairs.holds(), truth) {
            (None, _) => refused += 1,
            (Some(s), Some(t)) if s == t => answered += 1,
            (said, _) => {
                wrong += 1;
                if wrong < 40 {
                    eprintln!("WRONG: {three:?} mask {mask:b} said {said:?} truth {truth:?}");
                }
            }
        }
    }
    eprintln!("R2 holds: answered {answered}, refused {refused}, wrong {wrong}");
    assert_eq!(wrong, 0);
}

/// The pair read where running together is not transitive: two of one cluster
/// run together where their ranks differ by one or less.
fn read_loose(x: Ray, y: Ray, hide: bool) -> Leave {
    match read(x, y, hide) {
        Leave::Beside(_) | Leave::Along
            if x.cluster == y.cluster && x.rank.abs_diff(y.rank) <= 1 =>
        {
            Leave::Along
        }
        other => other,
    }
}

/// The longest stretch that both sweeps cover, in ranks, a cluster a hundred
/// ranks from the next; `None` where one's own bounds run together.
fn overlap(rays: &[Ray]) -> Option<u64> {
    let clusters = rays.iter().map(|r| r.cluster).max().unwrap() as u64 + 1;
    let total = clusters * 100;
    let at = |r: Ray| r.cluster as u64 * 100 + r.rank;
    let tied = |x: Ray, y: Ray| x.cluster == y.cluster && x.rank.abs_diff(y.rank) <= 1;
    if tied(rays[0], rays[1]) || tied(rays[2], rays[3]) {
        return None;
    }
    let covers =
        |from: u64, to: u64, u: u64| (u + total - from) % total < (to + total - from) % total;
    let both = |u: u64| {
        covers(at(rays[0]), at(rays[1]), u % total) && covers(at(rays[2]), at(rays[3]), u % total)
    };
    let mut longest = 0;
    let mut run = 0;
    for u in 0..2 * total {
        run = if both(u) { run + 1 } else { 0 };
        longest = longest.max(run.min(total));
    }
    Some(longest)
}

/// **Where running together is not transitive, no answer denies the rays.**
/// Two corners that overlap by two ranks or more share material, and two that
/// overlap by one or none share nothing that is past the band.
#[test]
fn review_10814_r2_ties_that_chain_never_deny_the_true_order() {
    let mut rng = Rng(0x1234_5678_9abc_def1);
    let (mut answered, mut refused, mut wrong) = (0u64, 0u64, 0u64);
    for _ in 0..300_000 {
        let mut four = rays(&mut rng, 4);
        for r in &mut four {
            r.rank = rng.below(5);
        }
        let Some(longest) = overlap(&four) else {
            continue;
        };
        let truth = longest >= 2;
        let mask = if rng.below(4) == 0 { rng.below(64) } else { 0 };
        let mut k = 0;
        let pairs = Pairs::<4>::of(|i, j| {
            k += 1;
            read_loose(four[i], four[j], mask >> (k - 1) & 1 == 1)
        });
        match pairs.corners_share() {
            None => refused += 1,
            Some(s) if s == truth => answered += 1,
            Some(s) => {
                wrong += 1;
                if wrong < 40 {
                    eprintln!(
                        "WRONG (chained ties): {four:?} mask {mask:b} said {s}, overlap {longest}"
                    );
                }
            }
        }
    }
    eprintln!("R2 chained ties: answered {answered}, refused {refused}, wrong {wrong}");
    assert_eq!(wrong, 0);
}

/// **A ray far round from the first is before one that stands just short of
/// the first, whatever their directions say of the two.** Ray 1 leaves just
/// clockwise of ray 0, as a touch of the two says. Ray 2 leaves sixty degrees
/// or more counterclockwise of ray 0, and within sixty of ray 1 by their
/// directions, which is so where ray 1's direction leans past ray 0's within
/// their touch's arc. Round the point the three stand 1, 0, 2, so the corner
/// from ray 0 counterclockwise to ray 1 is all but the whole turn and holds
/// ray 2.
///
/// Red at `029e32609`: the answer is `Some(false)`. The pair of rays 1 and 2
/// is read as an order along the round cut at ray 0, and the two stand either
/// side of that cut.
#[test]
fn review_10814_r2_a_ray_far_round_is_before_one_just_short_of_the_first() {
    let (on, back) = (NonzeroSign::Positive, NonzeroSign::Negative);
    let pairs = Pairs::<3>::of(|i, j| match (i, j) {
        (0, 1) => Leave::Beside(back),
        (0, 2) => Leave::Round(Some(on)),
        _ => Leave::Beside(on),
    });
    assert_ne!(pairs.holds(), Some(false));
    // The same three with ray 2 the other side: clockwise of ray 0 and far,
    // and ray 1 just counterclockwise of ray 0. The corner from ray 0 to ray 1
    // is a hair, and does not hold ray 2.
    let pairs = Pairs::<3>::of(|i, j| match (i, j) {
        (0, 1) => Leave::Beside(on),
        (0, 2) => Leave::Round(Some(back)),
        _ => Leave::Beside(back),
    });
    assert_ne!(pairs.holds(), Some(true));
}
