//! **Following the way**: pieces proposed in `f64` and proved in
//! enclosures (the module docs of [`super`] have the argument).

use std::sync::Arc;

use super::dependence::dependent;
use super::tape::{Along, Arithmetic, Input, Inputs, Moving, Near, Tape, defined, point};
use super::{Equations, Reached, Refusal, Solution, Witness, magnitude};
use crate::descent::{Descent, Ended, Reach};
use crate::linalg::gauss_jordan::invert;
use crate::work::{Allowed, Cap, Counted, Counter};
use crate::{Interval, bracket_mid};

/// How many pieces a way may try, those that prove nothing included. A
/// way to a wall narrows by halves and a few pieces a step, so it stops at
/// [`SHORTEST`] in some hundreds, and the longest edits measured take under
/// a hundred. This allows several times either, and holds a call on a
/// large sketch to seconds.
// work-bound: cap — `Refusal::RanOut`, with how far the way was proved
pub(super) const PIECES: Cap = Cap::new(
    &Counted {
        name: "homotopy_pieces",
        unit: "pieces of the way",
    },
    2000,
);

/// The shortest piece, as a share of the whole way: about `1e-12`. Where a
/// piece this short proves nothing, shorter ones do not help: the solution
/// moves by about the root of the share left to a meeting, and well below
/// this that is lost in its own rounding.
const SHORTEST: f64 = 1.0 / (1u64 << 40) as f64;

/// How far ahead a way that stopped is looked over for an equation without
/// a value there: past the last piece that failed.
const AHEAD: f64 = 8.0 * SHORTEST;

/// The most that a piece grows by over the one before it.
const LONGER: f64 = 2.0;

/// Where a piece was proved with this much of its box to spare, the next
/// is as long; with more, longer in proportion.
const SPENT: f64 = 0.6;

/// How often Newton's iteration is run before what it has is taken as the
/// proposal. From a solution near by it is at rounding in four or five.
// work-bound: construction — the proposal, which a proof takes or refuses
const NEWTON: usize = 12;

/// The share of the largest unknown, or of the largest step, that a step
/// of Newton's is small at: from there one or two more reach rounding.
const SMALL: f64 = 1e-6;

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

/// How often the solution at a piece's end is enclosed again in the box
/// that the last time gave. The box's size is about squared by each, so
/// four or five reach rounding, and the first that no longer halves it
/// ends them.
// work-bound: construction — a wider enclosure of the same solution
const TIGHTENINGS: usize = 8;

/// A stretch of the way, by shares of it, with the free unknowns proposed
/// at its two ends.
#[derive(Clone, Debug)]
pub(super) struct Piece {
    from: f64,
    to: f64,
    start: Vec<f64>,
    end: Vec<f64>,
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

/// `x + y` and `x · y`, rounded up, for terms that are not negative.
fn sum_up(x: f64, y: f64) -> f64 {
    (x + y).next_up()
}
fn product_up(x: f64, y: f64) -> f64 {
    if x == 0.0 || y == 0.0 {
        0.0
    } else {
        (x * y).next_up()
    }
}

type Matrix = Vec<Vec<f64>>;
type Rows<N> = Vec<Vec<(usize, N)>>;

fn inverse(mut m: Matrix) -> Option<Matrix> {
    let n = m.len();
    let mut inv: Matrix = (0..n)
        .map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect())
        .collect();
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

fn dense(rows: &Rows<f64>, n: usize) -> Matrix {
    rows.iter()
        .map(|row| {
            let mut out = vec![0.0; n];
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
                .map(|c| along.at(point(if i == c { 1.0 } else { 0.0 })))
                .collect();
            for (w, row) in y[i].iter().zip(rows) {
                if *w == 0.0 {
                    continue;
                }
                let w = point(-w);
                for (c, d) in row {
                    out[*c] = along.add(out[*c], scaled(w, *d));
                }
            }
            out.into_iter().map(|e| magnitude(along.range(e))).collect()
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
            let mut sum = along.at(point(0.0));
            for (w, h) in row.iter().zip(h) {
                if *w != 0.0 {
                    sum = along.add(sum, scaled(point(*w), *h));
                }
            }
            magnitude(along.range(sum))
        })
        .collect()
}

/// `a + E·z`, rounded up.
fn image(a: &[f64], e: &Matrix, z: &[f64]) -> Vec<f64> {
    a.iter()
        .zip(e)
        .map(|(a, row)| {
            row.iter()
                .zip(z)
                .fold(*a, |sum, (e, z)| sum_up(sum, product_up(*e, *z)))
        })
        .collect()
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
            .map(|(from, to)| *to - point(*from))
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
        let mid = crate::interval::middle_of::<Interval>;
        let to = self.to.iter().map(|v| mid(*v));
        let values = if share == 1.0 {
            to.collect()
        } else {
            self.from
                .iter()
                .zip(to)
                .map(|(a, b)| a + share * (b - a))
                .collect()
        };
        (
            values,
            self.misses
                .iter()
                .map(|m| (1.0 - share) * mid(*m))
                .collect(),
        )
    }

    /// The values and the misses over the piece about `share`.
    fn over(&self, along: &Along, share: f64) -> (Vec<Moving>, Vec<Moving>) {
        let t = point(share);
        let values = if along.still && share == 1.0 {
            self.to.iter().map(|v| along.at(*v)).collect()
        } else {
            self.from
                .iter()
                .zip(&self.step)
                .map(|(from, step)| Moving {
                    at: point(*from) + t * *step,
                    rate: *step,
                })
                .collect()
        };
        let less = point(1.0) - t;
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

    /// The Jacobian of what is left to solve, and what it comes to, at
    /// `f64`.
    fn proposal_at(&self, x: &[f64], share: f64) -> (Vec<f64>, Matrix) {
        let tape = &self.equations.left;
        let (values, misses) = self.near(share);
        let v = tape.run(
            &Near,
            &Inputs {
                unknowns: x,
                values: &values,
                misses: &misses,
            },
        );
        let h = tape.roots.iter().map(|r| v[r.slot]).collect();
        (h, dense(&jacobian(tape, &Near, &v), x.len()))
    }

    /// Newton's iteration at `share` from `x`, until its steps are at
    /// rounding: small, and no longer halving. The first steps from far off
    /// need not halve either, and a proposal left there can be proved to
    /// have the solution near it and still be a poor answer.
    fn newton(&self, x: &[f64], share: f64) -> Option<Vec<f64>> {
        let mut x = x.to_vec();
        let (mut last, mut most) = (f64::INFINITY, 0.0f64);
        for _ in 0..NEWTON {
            let (h, j) = self.proposal_at(&x, share);
            let y = inverse(j)?;
            let mut size = 0.0f64;
            for (x, row) in x.iter_mut().zip(&y) {
                let d = row.iter().zip(&h).fold(0.0, |sum, (w, h)| sum + w * h);
                *x -= d;
                size = size.max(d.abs());
            }
            most = x.iter().fold(most.max(size), |m, x| m.max(x.abs()));
            if size == 0.0 || size.is_nan() || (size <= SMALL * most && size > 0.5 * last) {
                break;
            }
            last = size;
        }
        x.iter().all(|x| x.is_finite()).then_some(x)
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
        let middle = bracket_mid((piece.from, piece.to));
        let reach = if piece.from == piece.to {
            0.0
        } else {
            (middle - piece.from)
                .next_up()
                .max((piece.to - middle).next_up())
        };
        let along = Along::new(reach);
        let ends = || piece.start.iter().zip(&piece.end);
        let mid: Vec<f64> = ends().map(|(a, b)| bracket_mid((*a, *b))).collect();
        let line: Vec<Moving> = ends()
            .zip(&mid)
            .map(|((a, b), m)| Moving {
                at: point(*m),
                rate: point(if reach == 0.0 {
                    0.0
                } else {
                    (b - a) / (piece.to - piece.from)
                }),
            })
            .collect();
        // How far a proposed end lies from the chord there.
        let off = |share: f64, proposed: &[f64]| -> Vec<f64> {
            let tau = point(share) - point(middle);
            let away = |(l, x): (&Moving, &f64)| magnitude(l.at + l.rate * tau - point(*x));
            line.iter().zip(proposed).map(away).collect()
        };
        let y = inverse(self.proposal_at(&mid, middle).1)?;
        let bend = self.bend(&along, middle, &line, &y)?;
        let start: Vec<f64> = off(piece.from, &piece.start)
            .iter()
            .zip(entry)
            .map(|(a, b)| sum_up(*a, *b))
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
            // Strictly inside, and holding where the piece before it ended.
            if (0..n).all(|i| k[i] < z[i] && start[i] < z[i]) {
                self.run(&self.equations.places, &along, middle, &carried)?;
                let exit = off(piece.to, &piece.end)
                    .iter()
                    .zip(&k)
                    .map(|(a, b)| sum_up(*a, *b))
                    .collect();
                return Some(Proved {
                    exit: self.tightened(piece, exit),
                    spent: (0..n).fold(0.0f64, |m, i| m.max(k[i] / z[i])),
                });
            }
            z = settled(&bend, &start, &least, &e)?;
        }
        None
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
        let zero = along.at(point(0.0));
        Some(
            y.iter()
                .map(|row| {
                    let (mut h, mut rate) = (point(0.0), zero);
                    for (w, root) in row.iter().zip(&tape.roots) {
                        if *w != 0.0 {
                            h = h + point(*w) * there[root.slot].at;
                            rate = along.add(rate, scaled(point(*w), rates[root.slot]));
                        }
                    }
                    magnitude(h + along.integral(rate))
                })
                .collect(),
        )
    }

    /// **A tighter bound on how far the followed solution lies from the
    /// piece's end**, there. Every solution in a box lies in the
    /// operator's image of it, inside the box or not, so nothing here has
    /// to be proved again, and a reading that fails leaves the bound.
    fn tightened(&self, piece: &Piece, mut exit: Vec<f64>) -> Vec<f64> {
        let tape = &self.equations.left;
        let along = Along::new(0.0);
        let end: Vec<Moving> = piece.end.iter().map(|x| along.at(point(*x))).collect();
        let Some(y) = inverse(self.proposal_at(&piece.end, piece.to).1) else {
            return exit;
        };
        let Some(on) = self.run(tape, &along, piece.to, &end) else {
            return exit;
        };
        let h: Vec<Moving> = tape.roots.iter().map(|r| on[r.slot]).collect();
        let miss = preconditioned(&along, &y, &h);
        for _ in 0..TIGHTENINGS {
            let about: Vec<Moving> = end
                .iter()
                .zip(&exit)
                .map(|(x, r)| along.at(x.at + Interval::from_bounds(-r, *r)))
                .collect();
            let Some(v) = self.run(tape, &along, piece.to, &about) else {
                break;
            };
            let k = image(
                &miss,
                &contraction(&along, &y, &jacobian(tape, &along, &v)),
                &exit,
            );
            let narrower = k.iter().zip(&exit).any(|(k, r)| *k < 0.5 * r);
            exit.iter_mut().zip(k).for_each(|(r, k)| *r = r.min(k));
            if !narrower {
                break;
            }
        }
        exit
    }

    /// How far the way was followed: up to `share`, at `x`.
    fn reached(&self, share: f64, x: &[f64]) -> Reached {
        let (values, misses) = self.near(share);
        let tape = &self.equations.places;
        let v = tape.run(
            &Near,
            &Inputs {
                unknowns: x,
                values: &values,
                misses: &misses,
            },
        );
        Reached {
            share,
            values,
            unknowns: tape.roots.iter().map(|r| v[r.slot]).collect(),
        }
    }

    /// The equations as they were stated that depend on one another at a
    /// place.
    fn dependent(&self, at: &Reached) -> Vec<Vec<usize>> {
        let tape = &self.equations.stated;
        let v = tape.run(
            &Near,
            &Inputs {
                unknowns: &at.unknowns,
                values: &at.values,
                misses: &[],
            },
        );
        dependent(dense(&jacobian(tape, &Near, &v), at.unknowns.len()))
    }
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
        let next: Vec<f64> = image(bend, e, &z)
            .iter()
            .zip(&floor)
            .map(|(k, f)| (ROOM * k).max(*f))
            .collect();
        if !next.iter().all(|z| z.is_finite()) {
            return None;
        }
        let still = next.iter().zip(&z).all(|(n, z)| *n <= ROOM * z);
        z = next;
        if still {
            return Some(z);
        }
    }
    None
}

/// The equations of `tape` that have no value or no derivative over a
/// piece, and what each comes to there.
fn undefined(
    tape: &Tape,
    along: &Along,
    values: &[Moving],
    unknowns: &[Moving],
) -> (Vec<usize>, Vec<Moving>) {
    let on = Inputs {
        unknowns,
        values,
        misses: &[],
    };
    let v = tape.run(along, &on);
    let rows = jacobian(tape, along, &v);
    let none = |k: &usize| {
        let row: Vec<Moving> = rows[*k].iter().map(|d| d.1).collect();
        !defined(along, &[v[tape.roots[*k].slot]]) || !defined(along, &row)
    };
    let none = (0..rows.len()).filter(none).collect();
    (none, tape.roots.iter().map(|r| v[r.slot]).collect())
}

/// The misses of the witness, or the equations that it leaves without a
/// value or a derivative.
fn misses(equations: &Equations, witness: &Witness<'_>) -> Result<Vec<Interval>, Refusal> {
    let along = Along::new(0.0);
    let at = |v: &[f64]| -> Vec<Moving> { v.iter().map(|x| along.at(point(*x))).collect() };
    let (none, misses) = undefined(
        &equations.stated,
        &along,
        &at(witness.values),
        &at(witness.unknowns),
    );
    if none.is_empty() {
        Ok(misses.iter().map(|m| m.at).collect())
    } else {
        Err(Refusal::Undefined { equations: none })
    }
}

pub(super) fn follow(
    equations: &Arc<Equations>,
    witness: &Witness<'_>,
    values: &[f64],
    allowed: Allowed,
) -> Result<Solution, Refusal> {
    let finite = |v: &[f64], n: usize| v.len() == n && v.iter().all(|x| x.is_finite());
    let unknowns = equations.places.roots.len();
    if !finite(witness.unknowns, unknowns)
        || !finite(witness.values, equations.values)
        || !finite(values, equations.values)
    {
        return Err(Refusal::Input);
    }
    let misses = misses(equations, witness)?;
    let to: Vec<Interval> = values.iter().map(|v| point(*v)).collect();
    let way = Way::new(equations, witness.values, &to, &misses);
    let mut x: Vec<f64> = equations
        .free
        .iter()
        .map(|u| witness.unknowns[*u])
        .collect();
    // The witness solves the way's start exactly.
    let mut entry = vec![0.0; x.len()];
    let (mut share, mut long) = (0.0f64, 1.0f64);
    let mut pieces: Vec<Piece> = Vec::new();
    let mut work = Counter::new(allowed);
    let mut descent: Option<Descent<()>> = None;
    while share < 1.0 {
        if long < SHORTEST {
            return Err(stopped(&way, share, &x));
        }
        if !work.admits(1) {
            let out = work.ran_out();
            let capped = match descent.as_ref().and_then(|d| d.ended(false, Some(out))) {
                Some(Ended::Capped(capped)) => Some(capped),
                _ => None,
            };
            return Err(Refusal::RanOut {
                reached: way.reached(share, &x),
                out,
                capped,
            });
        }
        work.spend(1);
        let to = if long >= 1.0 - share {
            1.0
        } else {
            share + long
        };
        let proved = way.newton(&x, to).and_then(|end| {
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
    let (free, held) = arrived(&way, &x, &entry);
    Ok(Solution {
        equations: Arc::clone(equations),
        unknowns: way.reached(1.0, &x).unknowns,
        free,
        held,
        values: to,
        from: witness.values.to_vec(),
        misses,
        pieces: pieces.into(),
        need: work.need(),
    })
}

/// The refusal of a way that no shorter piece carries on from `share`.
fn stopped(way: &Way<'_>, share: f64, x: &[f64]) -> Refusal {
    let reached = way.reached(share, x);
    if share == 0.0 {
        // Whether it is the witness, or what lies right after it.
        let here = Piece {
            from: 0.0,
            to: 0.0,
            start: x.to_vec(),
            end: x.to_vec(),
        };
        if way.carry(&here, &vec![0.0; x.len()]).is_none() {
            return Refusal::Singular {
                sets: way.dependent(&reached),
            };
        }
    }
    let ahead = Along::new(AHEAD);
    let unknowns: Vec<Moving> = reached
        .unknowns
        .iter()
        .map(|x| ahead.at(point(*x)))
        .collect();
    let mut equations = undefined(
        &way.equations.stated,
        &ahead,
        &way.over(&ahead, share).0,
        &unknowns,
    )
    .0;
    if equations.is_empty() {
        equations = way.dependent(&reached).into_iter().flatten().collect();
        equations.sort_unstable();
        equations.dedup();
    }
    Refusal::Stopped { reached, equations }
}

/// The free unknowns and all of them at today's values, enclosed, `exit`
/// bounding how far the free ones lie from `x`.
fn arrived(way: &Way<'_>, x: &[f64], exit: &[f64]) -> (Vec<Interval>, Vec<Interval>) {
    let along = Along::new(0.0);
    let free: Vec<Interval> = x
        .iter()
        .zip(exit)
        .map(|(x, r)| point(*x) + Interval::from_bounds(-r, *r))
        .collect();
    let run = |tape: &Tape, unknowns: &[Interval]| -> Vec<Interval> {
        let (values, misses) = way.over(&along, 1.0);
        let v = tape.run(
            &along,
            &Inputs {
                unknowns: &unknowns.iter().map(|v| along.at(*v)).collect::<Vec<_>>(),
                values: &values,
                misses: &misses,
            },
        );
        tape.roots.iter().map(|r| v[r.slot].at).collect()
    };
    let held = run(&way.equations.places, &free);
    debug_assert!(
        run(&way.equations.stated, &held)
            .iter()
            .all(|h| crate::Bounds::ends(*h).is_some_and(|e| e.lo() <= 0.0 && e.hi() >= 0.0)),
        "an equation has no value, or is off zero, over the whole box proved to hold its solution"
    );
    (free, held)
}

pub(super) fn over(solution: &Solution, values: &[Interval]) -> Result<Solution, Refusal> {
    let bounded = |v: &Interval| crate::Bounds::ends(*v).is_some_and(|e| e.mag().is_finite());
    if values.len() != solution.values.len() || !values.iter().all(bounded) {
        return Err(Refusal::Input);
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
        let Some(proved) = way.carry(piece, &entry) else {
            return Err(Refusal::TooWide { share: piece.from });
        };
        entry = proved.exit;
        end = &piece.end;
    }
    let (free, held) = arrived(&way, end, &entry);
    Ok(Solution {
        free,
        held,
        values: values.to_vec(),
        ..solution.clone()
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

pub(super) fn derivative(solution: &Solution, along: &[f64]) -> Option<Vec<f64>> {
    let equations = &*solution.equations;
    if along.len() != solution.values.len() {
        return None;
    }
    let mid =
        |v: &[Interval]| -> Vec<f64> { v.iter().map(|v| crate::interval::middle_of(*v)).collect() };
    let free: Vec<f64> = equations
        .free
        .iter()
        .map(|u| solution.unknowns[*u])
        .collect();
    let none = vec![0.0; solution.misses.len()];
    let on = Inputs {
        unknowns: &free,
        values: &mid(&solution.values),
        misses: &none,
    };
    let (rows, by_values) = moved(&equations.left, &Near, &on, along, 0.0);
    let y = inverse(dense(&rows, free.len()))?;
    let rates: Vec<f64> = y
        .iter()
        .map(|row| {
            -row.iter()
                .zip(&by_values)
                .fold(0.0, |sum, (w, h)| sum + w * h)
        })
        .collect();
    let (rows, by_values) = moved(&equations.places, &Near, &on, along, 0.0);
    let out: Vec<f64> = rows
        .iter()
        .zip(by_values)
        .map(|(row, own)| row.iter().fold(own, |sum, (k, d)| sum + d * rates[*k]))
        .collect();
    out.iter().all(|x| x.is_finite()).then_some(out)
}

/// The rates `r` solve `J·r = −b`, so `r = −Y·b + (I − Y·J)·r`. With `E =
/// |I − Y·J|` and `w = |Y·b|`, a box `|r| ≤ z` for which `w + E·z < z` holds
/// them, as `E` then contracts.
pub(super) fn derivative_enclosure(
    solution: &Solution,
    along: &[Interval],
) -> Option<Vec<Interval>> {
    let equations = &*solution.equations;
    if along.len() != solution.values.len() {
        return None;
    }
    let still = Along::new(0.0);
    let hold = |v: &[Interval]| -> Vec<Moving> { v.iter().map(|v| still.at(*v)).collect() };
    let zero = still.at(point(0.0));
    let none = vec![zero; solution.misses.len()];
    let (free, values, along) = (hold(&solution.free), hold(&solution.values), hold(along));
    let on = Inputs {
        unknowns: &free,
        values: &values,
        misses: &none,
    };
    let (rows, by_values) = moved(&equations.left, &still, &on, &along, zero);
    let near: Rows<f64> = rows
        .iter()
        .map(|row| {
            row.iter()
                .map(|(k, d)| (*k, crate::interval::middle_of(d.at)))
                .collect()
        })
        .collect();
    let y = inverse(dense(&near, free.len()))?;
    let w = preconditioned(&still, &y, &by_values);
    let e = contraction(&still, &y, &rows);
    let least = vec![f64::MIN_POSITIVE; w.len()];
    let z = settled(&w, &w, &least, &e)?;
    let bound = image(&w, &e, &z);
    if !bound.iter().zip(&z).all(|(k, z)| k < z) {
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
                sum = sum - point(*w) * b.at;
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

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use super::super::{Refusal, System, Witness};
    use super::{Cap, Counted, PIECES, Piece, Way, follow, point};
    use crate::test_support::work_factor as times;
    use crate::{Interval, WorkAllowance};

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

    fn capped(size: usize) -> Cap {
        Cap::new(
            &Counted {
                name: "few",
                unit: "pieces of the way",
            },
            size,
        )
    }

    /// The allowed work decides whether there is an answer and never which,
    /// and the need is the least factor that answers.
    #[test]
    fn a_way_past_its_allowed_work_says_how_far_it_got() {
        let system = triangle();
        let witness = Witness {
            unknowns: &DRAWN,
            values: &[50.0],
        };
        let go =
            |cap: Cap, factor| follow(&system.equations, &witness, &[89.0], times(factor).of(cap));
        let whole = go(PIECES, 1).unwrap();
        assert!(
            whole.pieces() > 4,
            "{} pieces are too few to cut short",
            whole.pieces()
        );
        let Err(Refusal::RanOut { reached, out, .. }) = go(capped(4), 1) else {
            panic!("4 tries should not be enough");
        };
        assert_eq!((out.allowed(), out.spent()), (4, 4));
        assert!(reached.share > 0.0 && reached.share < 1.0, "{reached:?}");
        assert!((reached.values[0] - (50.0 + 39.0 * reached.share)).abs() < 1e-12);
        let need = go(capped(4), 1000).unwrap().need().factor().get();
        assert!(matches!(
            go(capped(4), need - 1),
            Err(Refusal::RanOut { .. })
        ));
        let least = go(capped(4), need).unwrap();
        assert_eq!(
            least
                .unknowns()
                .iter()
                .map(|x| x.to_bits())
                .collect::<Vec<_>>(),
            whole
                .unknowns()
                .iter()
                .map(|x| x.to_bits())
                .collect::<Vec<_>>()
        );
    }

    /// A way to a wall ends at the shortest piece, a long way inside the
    /// allowed work: a quarter of it is enough here.
    #[test]
    fn a_wall_is_met_before_the_work_runs_out() {
        let system = triangle();
        let witness = Witness {
            unknowns: &DRAWN,
            values: &[50.0],
        };
        let end = follow(
            &system.equations,
            &witness,
            &[95.0],
            WorkAllowance::ONE.of(capped(PIECES.size() / 4)),
        );
        assert!(matches!(end, Err(Refusal::Stopped { .. })), "{end:?}");
    }

    /// A piece is proved only for the solution that comes into it. Told
    /// that it may lie as far off as the solution below the base, the box
    /// would hold both, and proves nothing.
    #[test]
    fn a_piece_has_to_hold_what_comes_into_it() {
        let system = triangle();
        let to: Vec<Interval> = vec![point(50.0)];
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
}
