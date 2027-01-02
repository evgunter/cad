//! **Following the way**: pieces proposed in `f64` and proved in
//! enclosures (the module docs of [`super`] have the argument).

use std::sync::Arc;

use super::dependence::{cause, grown, loosened, singular};
use super::tape::{Along, Arithmetic, Input, Inputs, Moving, Near, Tape, defined};
use super::{Equations, Found, NotHeld, Over, Reached, Refusal, Solution, Start};
use crate::descent::{Descent, Ended, Reach};
use crate::interval::certification::Certification;
use crate::interval::{add_up, middle_of, mul_up};
use crate::linalg::gauss_jordan::invert;
use crate::work::{Allowed, Cap, Counted, Counter};
use crate::{Interval, bracket_mid};

/// How much work a way may take, in the unit of [`price`], which is about
/// 10 µs in a release build: following a way takes some seconds at most,
/// whatever its size. A small sketch tries a hundred thousand pieces in
/// that and a way to a wall takes some hundreds. It counts the tries of
/// [`System::solve`](super::System::solve) alone. The polish at the end
/// inverts over all the stated unknowns, eliminated ones too, and
/// [`over`] proves the recorded pieces again: neither is charged.
// work-bound: cap — `Refusal::RanOut`, with how far the way was proved
pub(super) const WORK: Cap = Cap::new(
    &Counted {
        name: "homotopy_work",
        unit: "steps of about 10 µs of following a solution",
    },
    400_000,
);

/// What one try at a piece costs, proved or not: `n` unknowns are followed
/// and the equations take `steps` operations. The inverses take `n³`, and
/// the gradients `n` passes over the steps.
pub(super) fn price(n: usize, steps: usize) -> usize {
    let cubed = n.saturating_mul(n).saturating_mul(n);
    let passes = n.saturating_add(8).saturating_mul(steps);
    4 + cubed / 2000 + passes / 100
}

/// The shortest piece, as a share of the whole way: about `1e-12`. Where a
/// piece this short proves nothing, shorter ones do not help: the solution
/// moves by about the root of the share left to a meeting, and well below
/// this that is lost in its own rounding.
const SHORTEST: f64 = 1.0 / (1u64 << 40) as f64;

/// How far back from the place where a way stopped the first of the places
/// lies that it is compared with, as a share of the way, or the witness
/// where that is nearer. Over so short a stretch nothing regular moves by
/// more than a small part of itself, and it is still ten million times
/// [`SHORTEST`]. What passes nothing there does, or starts from it at the
/// witness, so a second place at [`NEARER`] of the stretch is compared as
/// well: what is nothing at the one is not at the other.
const BACK: f64 = 1.0 / (1u64 << 16) as f64;

/// How far back the second place lies, as a part of the first's. What goes
/// up from nothing at the first, even as the seventh power, has an eighth
/// of its size there.
const NEARER: f64 = 0.25;

/// The most that a piece grows by over the one before it.
const LONGER: f64 = 2.0;

/// Where a piece was proved with this much of its box to spare, the next
/// is as long; with more, longer in proportion.
const SPENT: f64 = 0.6;

/// How often Newton's iteration is run. From a solution near by it is at
/// rounding in four or five.
// work-bound: construction — it has not converged, and the piece is tried
// again at half its length
const NEWTON: usize = 16;

/// How often the size of a piece's box is corrected to what the operator
/// asked for.
// work-bound: construction — the piece is tried again at half its length
const SIZINGS: usize = 3;

/// How often the bound on one box size is iterated before the operator is
/// asked over it.
// work-bound: construction — the size that the operator is asked over
const SETTLINGS: usize = 40;

/// How much larger than its image a box is made, so that the image lies
/// strictly inside it.
const ROOM: f64 = 1.1;

/// How often the solution at one place is enclosed again in the box that
/// the last time gave. The box's size is about squared by each, so four or
/// five reach rounding, and the first that no longer halves it ends them.
// work-bound: construction — a wider enclosure of the same solution
const TIGHTENINGS: usize = 8;

/// How often a recorded piece is halved over a box of values. A piece was
/// proved about as long as it could be for one set of values, and a box of
/// them leaves less room.
// work-bound: construction — `NotHeld::TooWide`
const HALVINGS: usize = 4;

/// A stretch of the way, by shares of it, with the free unknowns proposed
/// at its two ends.
#[derive(Clone, Debug)]
pub(super) struct Piece {
    from: f64,
    to: f64,
    start: Vec<f64>,
    end: Vec<f64>,
}

impl Piece {
    /// The middle, and how far every share of the piece lies from it at
    /// most.
    fn span(&self) -> (f64, f64) {
        let middle = bracket_mid((self.from, self.to));
        let apart = |a: f64, b: f64| if a == b { 0.0 } else { (a - b).next_up() };
        (middle, apart(middle, self.from).max(apart(self.to, middle)))
    }

    /// The two halves of the piece, on its own chord.
    fn halves(&self) -> [Piece; 2] {
        let middle = self.span().0;
        let there = self.at(middle);
        let first = Piece {
            from: self.from,
            to: middle,
            start: self.start.clone(),
            end: there.clone(),
        };
        let second = Piece {
            from: middle,
            to: self.to,
            start: there,
            end: self.end.clone(),
        };
        [first, second]
    }

    /// The point of the chord at `share`.
    fn at(&self, share: f64) -> Vec<f64> {
        let part = (share - self.from) / (self.to - self.from);
        let one = |(a, b): (&f64, &f64)| a + part * (b - a);
        self.start.iter().zip(&self.end).map(one).collect()
    }
}

/// What a proved piece leaves.
struct Proved {
    /// How far each free unknown lies from the piece's `end` at most.
    exit: Vec<f64>,
    /// The most of its box that the operator's image takes up, below 1.
    spent: f64,
}

/// The straight way of every value, and of the misses.
struct Way<'a> {
    equations: &'a Equations,
    from: &'a [f64],
    to: &'a [Interval],
    /// `to − from`.
    step: Vec<Interval>,
    misses: &'a [Interval],
}

type Matrix = Vec<Vec<f64>>;
type Rows<N> = Vec<Vec<(usize, N)>>;

pub(super) fn inverse(mut m: Matrix) -> Option<Matrix> {
    let mut inv = vec![vec![0.0; m.len()]; m.len()];
    invert(&mut m, &mut inv).then_some(inv)
}

/// The partials of every root of `tape` by the unknowns.
fn jacobian<A: Arithmetic>(tape: &Tape, a: &A, v: &[A::N]) -> Rows<A::N> {
    let partials = tape.partials(a, v);
    tape.roots
        .iter()
        .map(|root| {
            let mut row = Vec::new();
            tape.gradient(a, &partials, root, false, |by, d| {
                if let Input::Unknown(k) = by {
                    row.push((k, d));
                }
            });
            row
        })
        .collect()
}

fn dense<N: Copy>(rows: &Rows<N>, n: usize, zero: N) -> Vec<Vec<N>> {
    rows.iter()
        .map(|row| {
            let mut out = vec![zero; n];
            for (k, d) in row {
                out[*k] = *d;
            }
            out
        })
        .collect()
}

/// `|I − Y·J|` over the piece, entry by entry, rounded up. The terms are
/// summed while they still say how they move, so what cancels over the
/// piece does.
fn contraction(along: &Along, y: &Matrix, rows: &Rows<Moving>) -> Matrix {
    let n = y.len();
    (0..n)
        .map(|i| {
            let mut out: Vec<Moving> = (0..n)
                .map(|c| along.at(Interval::point(if i == c { 1.0 } else { 0.0 })))
                .collect();
            for (w, row) in y[i].iter().zip(rows) {
                if *w == 0.0 {
                    continue;
                }
                let w = Interval::point(-w);
                for (c, d) in row {
                    out[*c] = along.add(out[*c], scaled(w, *d));
                }
            }
            out.into_iter().map(|e| along.range(e).mag()).collect()
        })
        .collect()
}

fn scaled(by: Interval, x: Moving) -> Moving {
    Moving {
        at: by * x.at,
        rate: by * x.rate,
    }
}

/// `|Y·h|` over the piece, rounded up.
fn preconditioned(along: &Along, y: &Matrix, h: &[Moving]) -> Vec<f64> {
    y.iter()
        .map(|row| {
            let mut sum = along.at(Interval::zero());
            for (w, h) in row.iter().zip(h) {
                if *w != 0.0 {
                    sum = along.add(sum, scaled(Interval::point(*w), *h));
                }
            }
            along.range(sum).mag()
        })
        .collect()
}

/// `a + E·z`, rounded up.
fn image(a: &[f64], e: &Matrix, z: &[f64]) -> Vec<f64> {
    let row = |(a, row): (&f64, &Vec<f64>)| {
        let terms = row.iter().zip(z).filter(|(e, _)| **e != 0.0);
        terms.fold(*a, |sum, (e, z)| add_up(sum, mul_up(*e, *z)))
    };
    a.iter().zip(e).map(row).collect()
}

/// **The inclusion that a piece is proved by**: the image of the box `z`
/// lies strictly inside it, and so does everything that the solution may
/// be where the piece begins. The first makes the solution in the box the
/// only one, and the second makes it the one that was being followed.
fn inside(image: &[f64], start: &[f64], z: &[f64]) -> bool {
    let strictly = |x: &[f64]| x.iter().zip(z).all(|(x, z)| x < z);
    strictly(image) && strictly(start)
}

pub(super) fn box_about(x: f64, r: f64) -> Interval {
    Interval::point(x) + Interval::from_bounds(-r, r)
}

fn still_at(along: &Along, v: &[f64]) -> Vec<Moving> {
    v.iter().map(|x| along.at(Interval::point(*x))).collect()
}

impl Way<'_> {
    fn new<'a>(
        equations: &'a Equations,
        from: &'a [f64],
        to: &'a [Interval],
        misses: &'a [Interval],
    ) -> Way<'a> {
        let step = from
            .iter()
            .zip(to)
            .map(|(from, to)| *to - Interval::point(*from))
            .collect();
        Way {
            equations,
            from,
            to,
            step,
            misses,
        }
    }

    /// The values and the misses at `share`, rounded.
    fn near(&self, share: f64) -> (Vec<f64>, Vec<f64>) {
        let to = self.to.iter().map(|v| middle_of(*v));
        let values = if share == 1.0 {
            to.collect()
        } else {
            self.from
                .iter()
                .zip(to)
                .map(|(a, b)| a + share * (b - a))
                .collect()
        };
        let misses = self.misses.iter();
        (
            values,
            misses.map(|m| (1.0 - share) * middle_of(*m)).collect(),
        )
    }

    /// The values and the misses over the piece about `share`.
    fn over(&self, along: &Along, share: f64) -> (Vec<Moving>, Vec<Moving>) {
        let t = Interval::point(share);
        let values = if along.still && share == 1.0 {
            self.to.iter().map(|v| along.at(*v)).collect()
        } else {
            self.from
                .iter()
                .zip(&self.step)
                .map(|(from, step)| Moving {
                    at: Interval::point(*from) + t * *step,
                    rate: *step,
                })
                .collect()
        };
        let less = Interval::one() - t;
        let misses = self
            .misses
            .iter()
            .map(|m| Moving {
                at: less * *m,
                rate: -*m,
            })
            .collect();
        (values, misses)
    }

    /// Every step of `tape` at `f64`.
    fn rounded(&self, tape: &Tape, x: &[f64], share: f64) -> Vec<f64> {
        let (values, misses) = self.near(share);
        tape.run(
            &Near,
            &Inputs {
                unknowns: x,
                values: &values,
                misses: &misses,
            },
        )
    }

    /// `tape`'s Jacobian at `f64`.
    fn slopes(&self, tape: &Tape, x: &[f64], share: f64) -> Matrix {
        let v = self.rounded(tape, x, share);
        dense(&jacobian(tape, &Near, &v), x.len(), 0.0)
    }

    /// **Newton's iteration** on `tape` at `share` from `x`, until a step is
    /// no more than the arithmetic's own error makes of nothing, in every
    /// unknown. `None` where it does not get there.
    fn newton(&self, tape: &Tape, x: &[f64], share: f64) -> Option<Vec<f64>> {
        let mut x = x.to_vec();
        let mut last = vec![f64::INFINITY; x.len()];
        for _ in 0..NEWTON {
            let v = self.rounded(tape, &x, share);
            let h: Vec<f64> = tape.roots.iter().map(|r| v[r.slot]).collect();
            let y = inverse(dense(&jacobian(tape, &Near, &v), x.len(), 0.0))?;
            let step: Vec<f64> = y
                .iter()
                .map(|row| row.iter().zip(&h).fold(0.0, |sum, (w, h)| sum + w * h))
                .collect();
            let slow = |(d, last): (&f64, &f64)| d.abs() > 0.5 * last;
            let slowed = step.iter().zip(&last).any(slow);
            let noise = slowed.then(|| self.noise(tape, &y, &x, share)).flatten();
            x.iter_mut().zip(&step).for_each(|(x, d)| *x -= d);
            if !x.iter().all(|x| x.is_finite()) {
                return None;
            }
            let still = |noise: Vec<f64>| step.iter().zip(noise).all(|(d, n)| d.abs() <= n);
            if step.iter().all(|d| *d == 0.0) || noise.is_some_and(still) {
                return Some(x);
            }
            last = step.iter().map(|d| d.abs()).collect();
        }
        None
    }

    /// About how large a step of Newton's the arithmetic's error makes at a
    /// solution: by how wide the equations' enclosures at the point `x`
    /// are, and the last digit of each unknown. No test goes red without
    /// the last digit, since an equation's own rounding is about as large
    /// wherever it is not exact. Where it is, the digit is what lets a step
    /// too small to move the unknown end the iteration.
    fn noise(&self, tape: &Tape, y: &Matrix, x: &[f64], share: f64) -> Option<Vec<f64>> {
        let along = Along::new(0.0);
        let v = self.run(tape, &along, share, &still_at(&along, x))?;
        let off: Vec<f64> = tape.roots.iter().map(|r| v[r.slot].at.width()).collect();
        let one = |(row, x): (&Vec<f64>, &f64)| {
            let through = row.iter().zip(&off).fold(0.0, |s, (w, d)| s + w.abs() * d);
            2.0 * through + 4.0 * f64::EPSILON * x.abs()
        };
        Some(y.iter().zip(x).map(one).collect())
    }

    /// What `tape` comes to over the piece about `share`, where all of it
    /// is defined.
    fn run(&self, tape: &Tape, along: &Along, share: f64, x: &[Moving]) -> Option<Vec<Moving>> {
        let (values, misses) = self.over(along, share);
        let v = tape.run(
            along,
            &Inputs {
                unknowns: x,
                values: &values,
                misses: &misses,
            },
        );
        defined(along, &v).then_some(v)
    }

    /// **The proof of one piece.** `entry` bounds how far the solution
    /// being followed lies from the piece's start, unknown by unknown.
    fn carry(&self, piece: &Piece, entry: &[f64]) -> Option<Proved> {
        let tape = &self.equations.left;
        let n = entry.len();
        let (middle, reach) = piece.span();
        let along = Along::new(reach);
        let ends = || piece.start.iter().zip(&piece.end);
        let mid: Vec<f64> = ends().map(|(a, b)| bracket_mid((*a, *b))).collect();
        let line: Vec<Moving> = ends()
            .zip(&mid)
            .map(|((a, b), m)| Moving {
                at: Interval::point(*m),
                rate: Interval::point(if reach == 0.0 {
                    0.0
                } else {
                    (b - a) / (piece.to - piece.from)
                }),
            })
            .collect();
        // How far a proposed end lies from the chord there.
        let off = |share: f64, proposed: &[f64]| -> Vec<f64> {
            let tau = Interval::point(share) - Interval::point(middle);
            let away = |(l, x): (&Moving, &f64)| (l.at + l.rate * tau - Interval::point(*x)).mag();
            line.iter().zip(proposed).map(away).collect()
        };
        let y = inverse(self.slopes(tape, &mid, middle))?;
        let bend = self.bend(&along, middle, &line, &y)?;
        let start: Vec<f64> = off(piece.from, &piece.start)
            .iter()
            .zip(entry)
            .map(|(a, b)| add_up(*a, *b))
            .collect();
        let least: Vec<f64> = mid
            .iter()
            .map(|x| x.abs() * f64::EPSILON + f64::MIN_POSITIVE)
            .collect();
        let mut z: Vec<f64> = (0..n)
            .map(|i| (2.0 * bend[i]).max(2.0 * start[i]).max(least[i]))
            .collect();
        for _ in 0..SIZINGS {
            let carried: Vec<Moving> = line
                .iter()
                .zip(&z)
                .map(|(l, z)| Moving {
                    at: l.at + Interval::from_bounds(-z, *z),
                    rate: l.rate,
                })
                .collect();
            let v = self.run(tape, &along, middle, &carried)?;
            let e = contraction(&along, &y, &jacobian(tape, &along, &v));
            let k = image(&bend, &e, &z);
            if inside(&k, &start, &z) {
                // An unknown in terms of others has to have a value all
                // along too.
                self.run(&self.equations.places, &along, middle, &carried)?;
                let exit = off(piece.to, &piece.end)
                    .iter()
                    .zip(&k)
                    .map(|(a, b)| add_up(*a, *b))
                    .collect();
                return Some(Proved {
                    exit: self.tightened(tape, piece.to, &piece.end, exit),
                    spent: (0..n).fold(0.0f64, |m, i| m.max(k[i] / z[i])),
                });
            }
            z = settled(&bend, &start, &least, &e)?;
        }
        None
    }

    /// The exit of a recorded piece over a box of values, proved whole or in
    /// halves; or the share from which it is not.
    fn carry_over(&self, piece: &Piece, entry: &[f64], halvings: usize) -> Result<Vec<f64>, f64> {
        let whole = |piece: &Piece, entry: &[f64]| self.carry(piece, entry).map(|p| p.exit);
        in_halves(&whole, piece, entry, halvings)
    }

    /// `|Y·H|` on the chord, over the piece, rounded up. It is worked out
    /// from its value in the middle and how fast it moves: `h(τ) = h(0) +
    /// ∫h′`, whose error is one order smaller in the piece's length than
    /// that of `h` over the piece.
    fn bend(&self, along: &Along, middle: f64, line: &[Moving], y: &Matrix) -> Option<Vec<f64>> {
        let tape = &self.equations.left;
        let still = Along::new(0.0);
        let mid: Vec<Moving> = line.iter().map(|l| still.at(l.at)).collect();
        let there = self.run(tape, &still, middle, &mid)?;
        let v = self.run(tape, along, middle, line)?;
        let hold = |rates: &mut dyn Iterator<Item = Interval>| -> Vec<Moving> {
            rates.map(|r| along.at(r)).collect()
        };
        let rates = tape.rates(
            along,
            &tape.partials(along, &v),
            &Inputs {
                unknowns: &hold(&mut line.iter().map(|l| l.rate)),
                values: &hold(&mut self.step.iter().copied()),
                misses: &hold(&mut self.misses.iter().map(|m| -*m)),
            },
        );
        let zero = along.at(Interval::zero());
        Some(
            y.iter()
                .map(|row| {
                    let (mut h, mut rate) = (Interval::zero(), zero);
                    for (w, root) in row.iter().zip(&tape.roots) {
                        if *w != 0.0 {
                            h = h + Interval::point(*w) * there[root.slot].at;
                            rate = along.add(rate, scaled(Interval::point(*w), rates[root.slot]));
                        }
                    }
                    (h + along.integral(rate)).mag()
                })
                .collect(),
        )
    }

    /// **A tighter bound on how far a solution of `tape` lies from `x`** at
    /// `share`, given that it lies within `within`. Every solution in a box
    /// lies in the operator's image of it, inside the box or not, so
    /// nothing here has to be proved again, and a reading that fails leaves
    /// the bound.
    fn tightened(&self, tape: &Tape, share: f64, x: &[f64], mut within: Vec<f64>) -> Vec<f64> {
        let along = Along::new(0.0);
        let at = still_at(&along, x);
        let Some(y) = inverse(self.slopes(tape, x, share)) else {
            return within;
        };
        let Some(on) = self.run(tape, &along, share, &at) else {
            return within;
        };
        let h: Vec<Moving> = tape.roots.iter().map(|r| on[r.slot]).collect();
        let miss = preconditioned(&along, &y, &h);
        for _ in 0..TIGHTENINGS {
            let about: Vec<Moving> = x
                .iter()
                .zip(&within)
                .map(|(x, r)| along.at(box_about(*x, *r)))
                .collect();
            let Some(v) = self.run(tape, &along, share, &about) else {
                break;
            };
            let k = image(
                &miss,
                &contraction(&along, &y, &jacobian(tape, &along, &v)),
                &within,
            );
            let narrower = k.iter().zip(&within).any(|(k, r)| *k < 0.5 * r);
            // `min` passes over an image that did not certify.
            within.iter_mut().zip(k).for_each(|(r, k)| *r = r.min(k));
            if !narrower {
                break;
            }
        }
        within
    }

    /// Every unknown at `share`, enclosed, with the free ones within `exit`
    /// of `x`.
    fn places(&self, share: f64, x: &[f64], exit: &[f64]) -> Vec<Interval> {
        let along = Along::new(0.0);
        let free: Vec<Moving> = x
            .iter()
            .zip(exit)
            .map(|(x, r)| along.at(box_about(*x, *r)))
            .collect();
        let (values, misses) = self.over(&along, share);
        let tape = &self.equations.places;
        let v = tape.run(
            &along,
            &Inputs {
                unknowns: &free,
                values: &values,
                misses: &misses,
            },
        );
        tape.roots.iter().map(|r| v[r.slot].at).collect()
    }

    /// Every unknown at `share`, rounded.
    fn placed(&self, share: f64, x: &[f64]) -> Vec<f64> {
        let tape = &self.equations.places;
        let v = self.rounded(tape, x, share);
        tape.roots.iter().map(|r| v[r.slot]).collect()
    }

    /// How far the way was followed: up to `share`, at `x` within `exit`.
    fn reached(&self, share: f64, x: &[f64], exit: &[f64]) -> Reached {
        let held = self.places(share, x, exit);
        Reached {
            share,
            values: self.near(share).0,
            unknowns: found(&self.placed(share, x), &held),
        }
    }

    /// The Jacobian of the equations as they were stated, at `share` with
    /// every unknown at `x`; and in each equation, the derivative of each
    /// root and quotient.
    fn stated(&self, share: f64, x: &[f64]) -> (Matrix, Vec<Vec<f64>>) {
        let tape = &self.equations.stated;
        let v = self.rounded(tape, x, share);
        let slopes = dense(&jacobian(tape, &Near, &v), x.len(), 0.0);
        (slopes, tape.steep(&v))
    }
}

/// `carry` over `piece`, whole or in halves. The second half has to hold
/// where the first one leaves the solution.
fn in_halves(
    carry: &impl Fn(&Piece, &[f64]) -> Option<Vec<f64>>,
    piece: &Piece,
    entry: &[f64],
    halvings: usize,
) -> Result<Vec<f64>, f64> {
    if let Some(exit) = carry(piece, entry) {
        return Ok(exit);
    }
    if halvings == 0 {
        return Err(piece.from);
    }
    let [first, second] = piece.halves();
    let between = in_halves(carry, &first, entry, halvings - 1)?;
    in_halves(carry, &second, &between, halvings - 1)
}

/// `near`, and how far off each may be at most where `held` holds the
/// solution.
fn found(near: &[f64], held: &[Interval]) -> Vec<Found> {
    let one = |(near, held): (&f64, &Interval)| {
        let value = if near.is_finite() {
            *near
        } else {
            middle_of(*held)
        };
        let within = (*held - Interval::point(value)).mag();
        Found {
            value,
            within: if within.is_nan() {
                f64::INFINITY
            } else {
                within
            },
        }
    };
    near.iter().zip(held).map(one).collect()
}

/// The box size that holds its own image under `e`, with [`ROOM`]: the
/// fixed point of `z = ROOM·(bend + E·z)`. `None` where there is none in
/// sight, as where `E` does not contract.
fn settled(bend: &[f64], start: &[f64], least: &[f64], e: &Matrix) -> Option<Vec<f64>> {
    let floor: Vec<f64> = (0..bend.len())
        .map(|i| (ROOM * bend[i]).max(ROOM * start[i]).max(least[i]))
        .collect();
    let mut z = floor.clone();
    for _ in 0..SETTLINGS {
        let next = image(bend, e, &z);
        if !next.iter().all(|z| z.is_finite()) {
            return None;
        }
        let next: Vec<f64> = next
            .iter()
            .zip(&floor)
            .map(|(k, f)| (ROOM * k).max(*f))
            .collect();
        let still = next.iter().zip(&z).all(|(n, z)| *n <= ROOM * z);
        z = next;
        if still {
            return Some(z);
        }
    }
    None
}

/// The misses of the witness, or the equations that it leaves without a
/// value or a derivative.
fn misses(equations: &Equations, start: &Start<'_>) -> Result<Vec<Interval>, Refusal> {
    let along = Along::new(0.0);
    let tape = &equations.stated;
    let v = tape.run(
        &along,
        &Inputs {
            unknowns: &still_at(&along, start.unknowns),
            values: &still_at(&along, start.values),
            misses: &[],
        },
    );
    let rows = jacobian(tape, &along, &v);
    let none = |k: &usize| {
        let row: Vec<Moving> = rows[*k].iter().map(|d| d.1).collect();
        !defined(&along, &[v[tape.roots[*k].slot]]) || !defined(&along, &row)
    };
    let none: Vec<usize> = (0..rows.len()).filter(none).collect();
    if none.is_empty() {
        Ok(tape.roots.iter().map(|r| v[r.slot].at).collect())
    } else {
        Err(Refusal::Undefined { equations: none })
    }
}

pub(super) fn follow(
    equations: &Arc<Equations>,
    start: &Start<'_>,
    values: &[f64],
    allowed: Allowed,
) -> Result<Solution, Refusal> {
    let finite = |v: &[f64], n: usize| v.len() == n && v.iter().all(|x| x.is_finite());
    let unknowns = equations.places.roots.len();
    if !finite(start.unknowns, unknowns)
        || !finite(start.values, equations.values)
        || !finite(values, equations.values)
    {
        return Err(Refusal::Input);
    }
    let misses = misses(equations, start)?;
    let to: Vec<Interval> = values.iter().map(|v| Interval::point(*v)).collect();
    let way = Way::new(equations, start.values, &to, &misses);
    let mut x: Vec<f64> = equations.free.iter().map(|u| start.unknowns[*u]).collect();
    // The witness solves the way's start exactly.
    let mut entry = vec![0.0; x.len()];
    let (mut share, mut long) = (0.0f64, 1.0f64);
    let mut pieces: Vec<Piece> = Vec::new();
    let mut work = Counter::new(allowed);
    let mut descent: Option<Descent<()>> = None;
    let search = crate::work::Search::open();
    while share < 1.0 {
        search.round();
        if long < SHORTEST {
            return Err(stopped(&way, start, &pieces, (share, &x, &entry)));
        }
        if !work.admits(equations.price) {
            let out = work.ran_out();
            let capped = match descent.as_ref().and_then(|d| d.ended(false, Some(out))) {
                Some(Ended::Capped(capped)) => Some(capped),
                _ => None,
            };
            return Err(Refusal::RanOut {
                reached: way.reached(share, &x, &entry),
                out,
                capped,
            });
        }
        work.spend(equations.price);
        let to = if long >= 1.0 - share {
            1.0
        } else {
            share + long
        };
        let proved = way.newton(&equations.left, &x, to).and_then(|end| {
            let piece = Piece {
                from: share,
                to,
                start: x.clone(),
                end,
            };
            way.carry(&piece, &entry).map(|p| (piece, p))
        });
        match proved {
            Some((piece, proved)) => {
                long = (to - share) * (SPENT / proved.spent).clamp(1.0, LONGER);
                (share, entry) = (to, proved.exit);
                x.clone_from(&piece.end);
                pieces.push(piece);
            }
            None => long = 0.5 * (to - share),
        }
        descent = Some(Descent::after(descent, Reach::open(1.0 - share), ()));
    }
    let free = x.iter().zip(&entry).map(|(x, r)| box_about(*x, *r));
    Ok(Solution {
        equations: Arc::clone(equations),
        unknowns: polished(&way, &x, &entry),
        free: free.collect(),
        values: values.to_vec(),
        from: start.values.to_vec(),
        misses,
        pieces: pieces.into(),
        need: work.need(),
    })
}

/// **Every unknown at today's values**, the free ones being within `exit`
/// of `x`: Newton's iteration once more, on the equations as they were
/// stated and all unknowns together, so that no digit is lost to the
/// elimination. Where it does not converge the bounds are what the
/// elimination leaves.
fn polished(way: &Way<'_>, x: &[f64], exit: &[f64]) -> Vec<Found> {
    let tape = &way.equations.stated;
    let held = way.places(1.0, x, exit);
    let placed = way.placed(1.0, x);
    let near = way.newton(tape, &placed, 1.0).unwrap_or(placed);
    let mut out = found(&near, &held);
    let at: Vec<f64> = out.iter().map(|f| f.value).collect();
    let within = out.iter().map(|f| f.within).collect();
    let within = way.tightened(tape, 1.0, &at, within);
    out.iter_mut().zip(within).for_each(|(f, r)| f.within = r);
    out
}

/// The refusal of a way that no shorter piece carries on from `at`: the
/// share, the free unknowns and how far off each is.
fn stopped(
    way: &Way<'_>,
    start: &Start<'_>,
    pieces: &[Piece],
    (share, x, exit): (f64, &[f64], &[f64]),
) -> Refusal {
    let equations = way.equations;
    let Some(last) = pieces.last() else {
        let along = Along::new(0.0);
        let tape = &equations.stated;
        let v = way
            .run(tape, &along, 0.0, &still_at(&along, start.unknowns))
            .unwrap_or_default();
        let sets = if v.is_empty() {
            Vec::new()
        } else {
            let zero = along.at(Interval::zero());
            let rows = dense(&jacobian(tape, &along, &v), start.unknowns.len(), zero);
            let known = |d: &Moving| (middle_of(d.at), d.at.width());
            singular(rows.iter().map(|r| r.iter().map(known).collect()).collect())
        };
        return if sets.is_empty() {
            Refusal::Stopped {
                reached: Reached {
                    share: 0.0,
                    values: start.values.to_vec(),
                    unknowns: start
                        .unknowns
                        .iter()
                        .map(|x| Found {
                            value: *x,
                            within: 0.0,
                        })
                        .collect(),
                },
                cause: super::Cause::Unclear,
            }
        } else {
            Refusal::Singular { sets }
        };
    };
    let reached = way.reached(share, x, exit);
    let back = share - (share - BACK).max(0.0);
    let look = |away: f64| {
        let back = share - away;
        let piece = pieces.iter().rev().find(|p| p.from <= back).unwrap_or(last);
        let x = way.newton(&equations.left, &piece.at(back), back)?;
        Some(way.stated(back, &way.placed(back, &x)))
    };
    let cause = look(back)
        .zip(look(NEARER * back))
        .map(|((far, far_steep), (near, near_steep))| {
            let at: Vec<f64> = reached.unknowns.iter().map(|f| f.value).collect();
            let (now, steep) = way.stated(share, &at);
            let losing = |k: &usize| {
                let before = far_steep[*k].iter().zip(&near_steep[*k]);
                let mut each = before.zip(&steep[*k]);
                each.any(|((far, near), now)| grown([*far, *near], *now))
            };
            let lost: Vec<usize> = (0..steep.len()).filter(losing).collect();
            cause(lost, [far, near], now)
        })
        .unwrap_or(super::Cause::Unclear);
    Refusal::Stopped { reached, cause }
}

pub(super) fn over(solution: &Solution, values: &[Interval]) -> Result<Over, NotHeld> {
    if values.len() != solution.values.len() || !values.iter().all(|v| v.mag().is_finite()) {
        return Err(NotHeld::Input);
    }
    let way = Way::new(
        &solution.equations,
        &solution.from,
        values,
        &solution.misses,
    );
    let mut entry = vec![0.0; solution.free.len()];
    let mut end: &[f64] = &[];
    for piece in solution.pieces.iter() {
        entry = way
            .carry_over(piece, &entry, HALVINGS)
            .map_err(|share| NotHeld::TooWide { share })?;
        end = &piece.end;
    }
    let held = way.places(1.0, end, &entry);
    if !held.iter().all(|v| v.mag().is_finite()) {
        return Err(NotHeld::TooWide { share: 1.0 });
    }
    Ok(Over {
        equations: Arc::clone(&solution.equations),
        free: end
            .iter()
            .zip(&entry)
            .map(|(x, r)| box_about(*x, *r))
            .collect(),
        held,
        values: values.to_vec(),
    })
}

/// The partials of each root of `tape` by the unknowns, and its derivative
/// as the values move by `along`.
fn moved<A: Arithmetic>(
    tape: &Tape,
    a: &A,
    on: &Inputs<'_, A::N>,
    along: &[A::N],
    zero: A::N,
) -> (Rows<A::N>, Vec<A::N>) {
    let v = tape.run(a, on);
    let partials = tape.partials(a, &v);
    let mut by_values = Vec::new();
    let rows = tape
        .roots
        .iter()
        .map(|root| {
            let (mut row, mut sum) = (Vec::new(), zero);
            tape.gradient(a, &partials, root, true, |by, d| match by {
                Input::Unknown(k) => row.push((k, d)),
                Input::Value(k) => sum = a.add(sum, a.mul(d, along[k])),
            });
            by_values.push(sum);
            row
        })
        .collect();
    (rows, by_values)
}

/// One solve of the equations as they were stated.
pub(super) fn derivative(solution: &Solution, along: &[f64]) -> Option<Vec<f64>> {
    if along.len() != solution.values.len() {
        return None;
    }
    let x: Vec<f64> = solution.unknowns.iter().map(|f| f.value).collect();
    let on = Inputs {
        unknowns: &x,
        values: &solution.values,
        misses: &[],
    };
    let (rows, by_values) = moved(&solution.equations.stated, &Near, &on, along, 0.0);
    let y = inverse(dense(&rows, x.len(), 0.0))?;
    let out: Vec<f64> = y
        .iter()
        .map(|row| {
            -row.iter()
                .zip(&by_values)
                .fold(0.0, |sum, (w, h)| sum + w * h)
        })
        .collect();
    out.iter().all(|x| x.is_finite()).then_some(out)
}

/// The rates `r` solve `J·r = −b`, so `r = −Y·b + (I − Y·J)·r`. With `E =
/// |I − Y·J|` and `w = |Y·b|`, a box `|r| ≤ z` for which `w + E·z < z` holds
/// them, as `E` then contracts.
pub(super) fn derivative_enclosure(
    equations: &Equations,
    free: &[Interval],
    values: &[Interval],
    along: &[Interval],
) -> Option<Vec<Interval>> {
    if along.len() != values.len() {
        return None;
    }
    let still = Along::new(0.0);
    let hold = |v: &[Interval]| -> Vec<Moving> { v.iter().map(|v| still.at(*v)).collect() };
    let zero = still.at(Interval::zero());
    let none = vec![zero; equations.stated.roots.len()];
    let (free, values, along) = (hold(free), hold(values), hold(along));
    let on = Inputs {
        unknowns: &free,
        values: &values,
        misses: &none,
    };
    let (rows, by_values) = moved(&equations.left, &still, &on, &along, zero);
    let near: Rows<f64> = rows
        .iter()
        .map(|row| row.iter().map(|(k, d)| (*k, middle_of(d.at))).collect())
        .collect();
    let y = inverse(dense(&near, free.len(), 0.0))?;
    let w = preconditioned(&still, &y, &by_values);
    let e = contraction(&still, &y, &rows);
    let least = vec![f64::MIN_POSITIVE; w.len()];
    let z = settled(&w, &w, &least, &e)?;
    if !inside(&image(&w, &e, &z), &w, &z) {
        return None;
    }
    // The size of `r` is bounded; its place is `−Y·b`, give or take `E·z`.
    let nothing = vec![0.0; z.len()];
    let give = image(&nothing, &e, &z);
    let rates: Vec<Moving> = y
        .iter()
        .zip(give)
        .map(|(row, give)| {
            let mut sum = Interval::from_bounds(-give, give);
            for (w, b) in row.iter().zip(&by_values) {
                sum = sum - Interval::point(*w) * b.at;
            }
            still.at(sum)
        })
        .collect();
    let (rows, by_values) = moved(&equations.places, &still, &on, &along, zero);
    let out: Vec<Moving> = rows
        .iter()
        .zip(by_values)
        .map(|(row, own)| {
            row.iter()
                .fold(own, |sum, (k, d)| still.add(sum, still.mul(*d, rates[*k])))
        })
        .collect();
    defined(&still, &out).then(|| out.iter().map(|v| v.at).collect())
}

/// The equations that the error in unknown `of` comes through.
pub(super) fn loose(solution: &Solution, of: usize) -> Vec<usize> {
    let tape = &solution.equations.stated;
    let to: Vec<Interval> = solution
        .values
        .iter()
        .map(|v| Interval::point(*v))
        .collect();
    let way = Way::new(&solution.equations, &solution.from, &to, &solution.misses);
    let x: Vec<f64> = solution.unknowns.iter().map(|f| f.value).collect();
    let along = Along::new(0.0);
    let Some(v) = way.run(tape, &along, 1.0, &still_at(&along, &x)) else {
        return Vec::new();
    };
    let rows = dense(
        &jacobian(tape, &along, &v),
        x.len(),
        along.at(Interval::zero()),
    );
    let near: Matrix = rows
        .iter()
        .map(|r| r.iter().map(|d| middle_of(d.at)).collect())
        .collect();
    match inverse(near.clone()) {
        Some(y) => {
            let off: Vec<f64> = tape.roots.iter().map(|r| v[r.slot].at.mag()).collect();
            loosened(&near, &y[of], &off)
        }
        // They repeat one another as far as an `f64` can tell.
        None => {
            let known = |d: &Moving| (middle_of(d.at), d.at.width());
            let mut all =
                singular(rows.iter().map(|r| r.iter().map(known).collect()).collect()).concat();
            all.sort_unstable();
            all.dedup();
            all
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use super::super::{Refusal, Solution, Start, System};
    use super::{
        Cap, Counted, Piece, WORK, Way, follow, image, in_halves, inside, misses, polished, price,
    };
    use crate::sym::rational::Rat;
    use crate::test_support::work_factor as times;
    use crate::{Bounds, Interval, WorkAllowance};

    test_utils::gated_to!["crates/geom-core/src/homotopy/"];

    /// The point at distances 50 and 40 from the ends of a base `w`.
    fn triangle() -> System {
        System::new(2, 1, |s| {
            let (x, y, w) = (s.unknowns()[0], s.unknowns()[1], s.values()[0]);
            let c = |c| s.constant(c);
            vec![
                (x.square() + y.square()).sqrt() - c(50.0),
                ((x - w).square() + y.square()).sqrt() - c(40.0),
            ]
        })
        .unwrap()
    }
    /// At a base of 50: `x = 34`, `y² = 50² − 34²`.
    const DRAWN: [f64; 2] = [34.0, 36.660_605_559_646_72];
    const START: Start<'_> = Start {
        unknowns: &DRAWN,
        values: &[50.0],
    };

    /// Room for `tries` at the triangle's pieces.
    fn tries(tries: usize) -> Cap {
        Cap::new(
            &Counted {
                name: "few",
                unit: "steps",
            },
            tries * triangle().equations.price,
        )
    }

    /// The allowed work decides whether there is an answer and never which,
    /// and the need is the least factor that answers.
    #[test]
    fn a_way_past_its_allowed_work_says_how_far_it_got() {
        let system = triangle();
        let go =
            |cap: Cap, factor| follow(&system.equations, &START, &[89.0], times(factor).of(cap));
        let whole = go(WORK, 1).unwrap();
        // Whether more would have helped is said by how the last try went.
        let ends = (1..whole.pieces()).map(|n| match go(tries(n), 1) {
            Err(Refusal::RanOut { capped, .. }) => capped.is_some(),
            other => panic!("{n} tries should not be enough: {other:?}"),
        });
        let ends: Vec<bool> = ends.collect();
        assert!(ends.contains(&true) && ends.contains(&false), "{ends:?}");
        // Each try is paid for, those that prove nothing too: as many as
        // there are pieces do not get there.
        let Err(Refusal::RanOut { reached, out, .. }) = go(tries(whole.pieces()), 1) else {
            panic!("this way has a try that proves nothing");
        };
        assert_eq!(out.spent(), whole.pieces() * system.equations.price);
        assert!(reached.share > 0.0 && reached.share < 1.0, "{reached:?}");
        assert!((reached.values[0] - (50.0 + 39.0 * reached.share)).abs() < 1e-12);
        let need = go(tries(1), 1000).unwrap().need().factor().get();
        assert!(matches!(
            go(tries(1), need - 1),
            Err(Refusal::RanOut { .. })
        ));
        assert_eq!(go(tries(1), need).unwrap().unknowns(), whole.unknowns());
    }

    /// A way to a wall ends at the shortest piece, a long way inside the
    /// allowed work.
    #[test]
    fn a_wall_is_met_before_the_work_runs_out() {
        let (system, few) = (triangle(), WorkAllowance::ONE.of(tries(200)));
        let end = follow(&system.equations, &START, &[95.0], few);
        assert!(matches!(end, Err(Refusal::Stopped { .. })), "{end:?}");
    }

    /// The cap is of time and not of pieces: a large system tries few, and
    /// a small one more than any way needs.
    #[test]
    fn a_large_system_is_allowed_fewer_pieces() {
        let pieces = |n: usize| WORK.size() / price(n, 20 * n);
        for (n, least, most) in [(2, 20_000, 100_000), (30, 1_000, 10_000), (240, 20, 200)] {
            assert!((least..most).contains(&pieces(n)), "{n}: {}", pieces(n));
        }
        // What does not fit is not wrapped to what does.
        assert!(price(usize::MAX, usize::MAX) > WORK.size());
    }

    /// Both halves of what a piece is proved by.
    #[test]
    fn a_box_is_proved_by_holding_its_image_and_what_comes_in() {
        let z = [1.0, 1.0];
        assert!(inside(&[0.5, 0.9], &[0.0, 0.9], &z));
        for bad in [1.0, 1.5, f64::NAN, f64::INFINITY] {
            assert!(!inside(&[0.5, bad], &[0.0, 0.9], &z), "image {bad}");
            assert!(!inside(&[0.5, 0.9], &[bad, 0.9], &z), "entry {bad}");
        }
    }

    /// Each half is carried on from where the one before it leaves off, and
    /// a refusal says how far the halves before it came.
    #[test]
    fn a_half_begins_with_what_the_half_before_it_leaves() {
        let piece = Piece {
            from: 0.0,
            to: 1.0,
            start: vec![0.0],
            end: vec![1.0],
        };
        // Quarters are carried, and each adds its number to the entry.
        let carry = |p: &Piece, entry: &[f64]| {
            assert_eq!((p.start[0], p.end[0]), (p.from, p.to));
            (p.to - p.from <= 0.25).then(|| vec![10.0 * entry[0] + 4.0 * p.to])
        };
        assert_eq!(in_halves(&carry, &piece, &[5.0], 2), Ok(vec![51234.0]));
        assert_eq!(in_halves(&carry, &piece, &[5.0], 1), Err(0.0));
        let short = |p: &Piece, entry: &[f64]| carry(p, entry).filter(|_| p.to <= 0.5);
        assert_eq!(in_halves(&short, &piece, &[5.0], 2), Err(0.5));
    }

    /// Where polishing moves a number, its bound still reaches all that was
    /// held: over this box `x² = 1` proves nothing sharper.
    #[test]
    fn a_polished_number_is_bounded_from_where_it_is() {
        let square = System::new(1, 1, |s| vec![s.unknowns()[0].square() - s.values()[0]]).unwrap();
        let to = [Interval::from_bounds(1.0, 1.0)];
        let none = [Interval::from_bounds(0.0, 0.0)];
        let way = Way::new(&square.equations, &[1.0], &to, &none);
        let found = polished(&way, &[3.0], &[2.9])[0];
        assert_eq!(found.value, 1.0);
        assert!(found.within >= 4.9 && found.within < 4.9001, "{found:?}");
    }

    /// Rounding can keep an iteration stepping about its end for ever. It
    /// has ended all the same.
    #[test]
    fn newton_ends_where_only_rounding_moves_it() {
        let system = triangle();
        let mut rng = test_utils::fuzz::start("homotopy_newton");
        for _ in 0..test_utils::fuzz::scaled(300) {
            let base = [rng.range(15.0, 85.0)];
            let to = [Interval::from_bounds(base[0], base[0])];
            let none = [Interval::from_bounds(0.0, 0.0); 2];
            let way = Way::new(&system.equations, &base, &to, &none);
            let x = (base[0] * base[0] + 900.0) / (2.0 * base[0]);
            let near = [x * 1.001, (2500.0 - x * x).sqrt()];
            let end = way.newton(&system.equations.stated, &near, 1.0);
            assert!(end.is_some(), "a base of {} from {near:?}", base[0]);
        }
    }

    /// A piece is proved only for the solution that comes into it. Told
    /// that it may lie as far off as the solution below the base, the box
    /// would hold both, and proves nothing.
    #[test]
    fn a_piece_has_to_hold_what_comes_into_it() {
        let system = triangle();
        let to: Vec<Interval> = vec![Interval::from_bounds(50.0, 50.0)];
        let misses = vec![Interval::from_bounds(-1e-13, 1e-13); 2];
        let way = Way::new(&system.equations, &[50.0], &to, &misses);
        let piece = Piece {
            from: 0.0,
            to: 1.0,
            start: DRAWN.to_vec(),
            end: DRAWN.to_vec(),
        };
        assert!(way.carry(&piece, &[1e-9, 1e-9]).is_some());
        assert!(way.carry(&piece, &[1e-9, 2.0 * DRAWN[1]]).is_none());
    }

    /// `x − v = 0`, left to the way by a value of 1 beside `x`.
    fn line() -> System {
        System::new(1, 2, |s| {
            vec![s.unknowns()[0] * s.values()[1] - s.values()[0]]
        })
        .unwrap()
    }

    fn exact(x: f64) -> Rat {
        Rat::of_f64(x).unwrap()
    }
    /// Whether `x ≤ y`, exactly.
    fn at_most(x: &Rat, y: &Rat) -> bool {
        let d = y.add(&x.neg().unwrap()).unwrap();
        d.f64_bracket()
            .is_some_and(|(_, hi)| d.is_zero() || hi > 0.0)
    }

    /// **What a piece leaves holds the solution to the last digit**: where
    /// `x` is `v` itself, the exact `v` at the piece's end lies within the
    /// exit, the rounding of the chord included.
    #[test]
    fn an_exit_holds_the_solution_to_the_last_digit() {
        let system = line();
        let mut rng = test_utils::fuzz::start("homotopy_exit");
        for _ in 0..test_utils::fuzz::scaled(300) {
            let (a, b) = (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
            let to = [b, 1.0].map(|v| Interval::from_bounds(v, v));
            let none = [Interval::from_bounds(0.0, 0.0)];
            let start = [a, 1.0];
            let way = Way::new(&system.equations, &start, &to, &none);
            let (from, share) = (rng.range(0.0, 0.5), rng.range(0.5, 1.0));
            let at = |t: f64| a + t * (b - a);
            let piece = Piece {
                from,
                to: share,
                start: vec![at(from)],
                end: vec![at(share)],
            };
            let exit = way.carry(&piece, &[1e-15]).unwrap().exit[0];
            // a + t·(b − a) − end.
            let step = exact(b).add(&exact(-a)).unwrap();
            let truth = exact(a).add(&exact(share).mul(&step).unwrap()).unwrap();
            let off = truth.add(&exact(-piece.end[0])).unwrap();
            assert!(
                at_most(&off, &exact(exit)) && at_most(&exact(-exit), &off),
                "{a} to {b} at {share}: off by {:?}, within {exit}",
                off.f64_bracket()
            );
        }
    }

    /// **What an answer says of itself holds, to the last digit**: `x + y =
    /// v₀`, `x + c·y = v₁` with `c` near 1, against the exact quotient.
    #[test]
    fn a_bound_holds_the_exact_solution() {
        let system = System::new(2, 3, |s| {
            let (x, y, v) = (s.unknowns()[0], s.unknowns()[1], s.values());
            vec![x + y - v[0], x + y * v[2] - v[1]]
        })
        .unwrap();
        let mut rng = test_utils::fuzz::start("homotopy_bound");
        for _ in 0..test_utils::fuzz::scaled(200) {
            let c = 1.0 + rng.log_uniform(1e-14, 1.0);
            let start = Start {
                unknowns: &[1.0, 1.0],
                values: &[2.0, 1.0 + c, c],
            };
            let (a, y) = (rng.range(1.0, 9.0), rng.range(-9.0, 9.0));
            let values = [a, a + y * (c - 1.0), c];
            let one = WorkAllowance::ONE.of(WORK);
            let solution = follow(&system.equations, &start, &values, one).unwrap();
            let less = |x: f64, y: f64| exact(x).add(&exact(-y)).unwrap();
            let y = less(values[1], a)
                .mul(&less(c, 1.0).recip().unwrap())
                .unwrap();
            let x = exact(a).add(&y.neg().unwrap()).unwrap();
            for (found, truth) in solution.unknowns().iter().zip([x, y]) {
                let off = truth.add(&exact(-found.value)).unwrap();
                assert!(
                    at_most(&off, &exact(found.within)) && at_most(&exact(-found.within), &off),
                    "{values:?}: {found:?} is off by {:?}",
                    off.f64_bracket()
                );
            }
        }
    }

    /// The proposed end need not lie on the chord to its last digit, and
    /// the exit is measured from the end. The way itself is exact here.
    #[test]
    fn an_exit_is_measured_from_the_proposed_end() {
        let system = line();
        let to = [1.0, 1.0].map(|v| Interval::from_bounds(v, v));
        let none = [Interval::from_bounds(0.0, 0.0)];
        let way = Way::new(&system.equations, &[0.0, 1.0], &to, &none);
        for eighths in 1..8 {
            for ulps in -8..9 {
                let share = f64::from(eighths) / 8.0;
                let end = share + f64::from(ulps) * share * f64::EPSILON;
                let piece = Piece {
                    from: 0.0,
                    to: share,
                    start: vec![0.0],
                    end: vec![end],
                };
                let exit = way.carry(&piece, &[0.0]).unwrap().exit[0];
                let off = exact(share).add(&exact(-end)).unwrap();
                assert!(
                    at_most(&off, &exact(exit)) && at_most(&exact(-exit), &off),
                    "{end} for {share}: within {exit}"
                );
            }
        }
    }

    /// Every share of a piece is within its reach of its middle.
    #[test]
    fn a_piece_is_reached_from_its_middle() {
        let mut rng = test_utils::fuzz::start("homotopy_span");
        for _ in 0..test_utils::fuzz::scaled(500) {
            let from = rng.log_uniform(1e-9, 1.0);
            let to = from + (1.0 - from) * rng.log_uniform(1e-15, 1.0);
            let ends = (vec![0.0], vec![0.0]);
            let (middle, reach) = Piece {
                from,
                to,
                start: ends.0,
                end: ends.1,
            }
            .span();
            let sum = |sign: f64| exact(middle).add(&exact(sign * reach)).unwrap();
            assert!(
                at_most(&sum(-1.0), &exact(from)) && at_most(&exact(to), &sum(1.0)),
                "{from} to {to}"
            );
        }
    }

    /// An iteration is carried on until it is done, or says that it is not.
    /// On `x³ = 1` its steps shrink by a third from far above, which is no
    /// sign of an end, and from near 0 it is first thrown far away.
    #[test]
    fn newton_ends_at_a_solution_or_says_that_it_did_not() {
        let cube = System::new(1, 1, |s| {
            let x = s.unknowns()[0];
            vec![x.square() * x - s.values()[0]]
        })
        .unwrap();
        let to = [Interval::from_bounds(1.0, 1.0)];
        let none = [Interval::from_bounds(0.0, 0.0)];
        let way = Way::new(&cube.equations, &[1.0], &to, &none);
        let mut ended = [0, 0];
        for k in 0..60 {
            let from = libm::exp2(f64::from(k - 30) / 6.0);
            match way.newton(&cube.equations.stated, &[from], 1.0) {
                Some(x) => {
                    assert!((x[0] - 1.0).abs() <= f64::EPSILON, "{from}: {x:?}");
                    ended[0] += 1;
                }
                None => ended[1] += 1,
            }
        }
        assert!(ended[0] > 5 && ended[1] > 5, "{ended:?}");
    }

    /// What holds nothing that is known is no bound.
    #[test]
    fn what_is_not_enclosed_has_no_bound() {
        for held in [(f64::NAN, 1.0), (f64::NEG_INFINITY, f64::INFINITY)] {
            let held = Interval::from_bounds(held.0, held.1);
            assert_eq!(super::found(&[1.0], &[held])[0].within, f64::INFINITY);
        }
    }

    /// The bounds of the proof are rounded up, term by term.
    #[test]
    fn an_image_is_rounded_up() {
        let tiny = 2f64.powi(-60);
        assert!(image(&[1.0], &vec![vec![tiny]], &[1.0])[0] > 1.0);
        let (e, z) = (0.1, 0.3);
        let held = image(&[0.0], &vec![vec![e]], &[z])[0];
        assert!(at_most(&exact(e).mul(&exact(z)).unwrap(), &exact(held)));
        assert!(held > e * z || exact(e).mul(&exact(z)) == Some(exact(e * z)));
    }

    /// What the witness misses is held with its rounding.
    #[test]
    fn a_miss_is_held_exactly() {
        let square = System::new(1, 1, |s| vec![s.unknowns()[0].square() - s.values()[0]]).unwrap();
        let start = Start {
            unknowns: &[0.1],
            values: &[0.3],
        };
        let miss = misses(&square.equations, &start).unwrap()[0];
        let e = miss.ends().unwrap();
        let truth = exact(0.1)
            .mul(&exact(0.1))
            .unwrap()
            .add(&exact(-0.3))
            .unwrap();
        assert!(at_most(&exact(e.lo()), &truth) && at_most(&truth, &exact(e.hi())));
        assert!(e.lo() < e.hi(), "{e:?} is one number, and the miss is none");
    }

    /// Over a box of values the way of each member is held at each instant.
    #[test]
    fn the_way_of_every_member_is_held() {
        let system = line();
        let to = [(2.0, 5.0), (1.0, 1.0)].map(|(a, b)| Interval::from_bounds(a, b));
        let none = [Interval::from_bounds(0.0, 0.0)];
        let way = Way::new(&system.equations, &[1.0, 1.0], &to, &none);
        let along = super::Along::new(0.25);
        let value = way.over(&along, 0.5).0[0];
        for member in [2.0, 3.0, 5.0] {
            for tau in [-0.25, 0.0, 0.25] {
                // The member's own rate, and what is left of it is held.
                let rate = value.rate.ends().unwrap();
                assert!(rate.lo() <= member - 1.0 && member - 1.0 <= rate.hi());
                let e = (value.at + value.rate * Interval::from_bounds(tau, tau))
                    .ends()
                    .unwrap();
                let at = 1.0 + (0.5 + tau) * (member - 1.0);
                assert!(e.lo() <= at && at <= e.hi(), "{at} in {e:?}");
            }
        }
    }

    /// What `over` refuses says how far every member was held.
    #[test]
    fn too_wide_a_box_says_from_where() {
        let solution: Solution = follow(
            &triangle().equations,
            &START,
            &[89.0],
            WorkAllowance::ONE.of(WORK),
        )
        .unwrap();
        let wide = solution.over(&[Interval::from_bounds(88.5, 89.5)]);
        let Err(super::NotHeld::TooWide { share }) = wide else {
            panic!("{wide:?}");
        };
        let first = solution.pieces.first().unwrap();
        assert!(share >= first.to && share < 1.0, "{share}");
    }

    /// Pieces lengthen again once a hard place is passed: `x` here turns
    /// about the origin at a distance of 0.01, a hundredth of the way.
    #[test]
    fn pieces_lengthen_past_a_hard_place() {
        let near = System::new(1, 1, |s| {
            let v = s.values()[0].square() + s.constant(0.01).square();
            vec![s.unknowns()[0].square() - v]
        })
        .unwrap();
        let start = Start {
            unknowns: &[1.00005],
            values: &[1.0],
        };
        let one = WorkAllowance::ONE.of(WORK);
        let solution = follow(&near.equations, &start, &[-1.0], one).unwrap();
        let long = |p: &Piece| p.to - p.from;
        let shortest = solution.pieces.iter().map(long).fold(1.0, f64::min);
        let past = solution.pieces.iter().filter(|p| p.from > 0.5).map(long);
        let longest = past.fold(0.0, f64::max);
        assert!(longest > 4.0 * shortest, "{longest} after {shortest}");
    }
}
