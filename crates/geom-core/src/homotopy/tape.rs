//! **The equations as straight-line code**, run with their partials in
//! `f64`, where a solution is proposed, and in [`Moving`] enclosures over
//! one piece of the way, where it is proved.

use std::collections::BTreeMap;

use super::form::{Form, Forms, Id};
use crate::interval::middle_of;
use crate::sym::rational::Rat;
use crate::{Bounds, Interval, Real};

/// A constant of the equations, at both arithmetics.
#[derive(Clone, Copy, Debug)]
pub(super) struct Coefficient {
    near: f64,
    held: Interval,
    unit: bool,
    zero: bool,
}

impl Coefficient {
    fn of(c: &Rat) -> Self {
        let held = short(c).unwrap_or_else(|| {
            let (lo, hi) = c.f64_bracket().unwrap_or((f64::NAN, f64::NAN));
            Interval::from_bounds(lo, hi)
        });
        Self {
            near: middle_of(held),
            held,
            unit: *c == Rat::one(),
            zero: c.is_zero(),
        }
    }

    fn whole(c: f64) -> Self {
        Self {
            near: c,
            held: point(c),
            unit: c == 1.0,
            zero: c == 0.0,
        }
    }

    fn bits(bits: u64) -> Self {
        Self::whole(f64::from_bits(bits))
    }
}

/// `c` as one division of numbers that an `f64` holds exactly, which is
/// the tightest enclosure that there is; `None` where it is no such
/// quotient.
fn short(c: &Rat) -> Option<Interval> {
    use num_traits::ToPrimitive;
    // work-bound: unspendable — no loop: the largest whole number up to which every one is an `f64`
    const EXACT: i64 = 1 << 53;
    let (num, den, exp2) = c.parts();
    let whole = |n: num_bigint::BigInt| {
        n.to_i64()
            .filter(|n| n.abs() <= EXACT)
            .and_then(|n| n.to_f64())
    };
    // Two powers, each of them a normal number.
    if !(-1800..=1800).contains(&exp2) {
        return None;
    }
    let half = exp2 / 2;
    let powers = [half, exp2 - half].map(|e| point(crate::pow2(e)));
    Some(point(whole(num)?) / point(whole(den)?) * powers[0] * powers[1])
}

pub(super) fn point(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// The arithmetic that a [`Tape`] runs in.
pub(super) trait Arithmetic {
    type N: Copy;
    fn constant(&self, c: &Coefficient) -> Self::N;
    fn add(&self, x: Self::N, y: Self::N) -> Self::N;
    fn neg(&self, x: Self::N) -> Self::N;
    fn mul(&self, x: Self::N, y: Self::N) -> Self::N;
    fn div(&self, x: Self::N, y: Self::N) -> Self::N;
    fn square(&self, x: Self::N) -> Self::N;
    fn sqrt(&self, x: Self::N) -> Self::N;
    fn sin(&self, x: Self::N) -> Self::N;
    fn cos(&self, x: Self::N) -> Self::N;

    fn times(&self, c: &Coefficient, x: Self::N) -> Self::N {
        if c.unit {
            x
        } else {
            self.mul(self.constant(c), x)
        }
    }
}

/// Rounded, with `libm`'s transcendentals.
pub(super) struct Near;

impl Arithmetic for Near {
    type N = f64;
    fn constant(&self, c: &Coefficient) -> f64 {
        c.near
    }
    fn add(&self, x: f64, y: f64) -> f64 {
        x + y
    }
    fn neg(&self, x: f64) -> f64 {
        -x
    }
    fn mul(&self, x: f64, y: f64) -> f64 {
        x * y
    }
    fn div(&self, x: f64, y: f64) -> f64 {
        x / y
    }
    fn square(&self, x: f64) -> f64 {
        crate::Real::powi(x, 2)
    }
    fn sqrt(&self, x: f64) -> f64 {
        x.sqrt()
    }
    fn sin(&self, x: f64) -> f64 {
        crate::Real::sin(x)
    }
    fn cos(&self, x: f64) -> f64 {
        crate::Real::cos(x)
    }
}

/// **A quantity along one piece of the way**: at each `τ` of the piece it
/// lies in `at + rate·τ`, with `τ` the share of the way from the piece's
/// middle.
///
/// Two points that move together keep their difference, because the parts
/// that are linear in `τ` subtract. Plain intervals forget that, and prove
/// far shorter pieces.
#[derive(Clone, Copy, Debug)]
pub(super) struct Moving {
    pub(super) at: Interval,
    pub(super) rate: Interval,
}

/// The arithmetic of [`Moving`] over `|τ| ≤ reach`.
pub(super) struct Along {
    /// Whether the piece is one instant, where every rate is dropped.
    pub(super) still: bool,
    /// `[−reach, reach]`.
    tau: Interval,
    /// `[0, reach²]`, which holds `τ²`.
    tau_squared: Interval,
}

impl Along {
    pub(super) fn new(reach: f64) -> Self {
        Self {
            still: reach == 0.0,
            tau: Interval::from_bounds(-reach, reach),
            tau_squared: Interval::from_bounds(0.0, reach).powi(2),
        }
    }

    /// Everything that `x` is over the piece.
    pub(super) fn range(&self, x: Moving) -> Interval {
        if self.still {
            x.at
        } else {
            x.at + x.rate * self.tau
        }
    }

    /// Everything that the integral of `x` from the piece's middle is over
    /// the piece.
    pub(super) fn integral(&self, x: Moving) -> Interval {
        x.at * self.tau + x.rate * (point(0.5) * self.tau_squared)
    }

    pub(super) fn at(&self, at: Interval) -> Moving {
        Moving {
            at,
            rate: point(0.0),
        }
    }

    /// `f(x)`, by Taylor's theorem about the middle `s` of `x.at`: `f(s) +
    /// f′(s)·(x − s) + ½f″(ξ)·(x − s)²`, with `ξ` somewhere that `x` goes.
    /// `half_second` is `½f″` over an enclosure.
    fn smooth(
        &self,
        x: Moving,
        f: impl Fn(Interval) -> Interval,
        first: impl Fn(Interval) -> Interval,
        half_second: impl Fn(Interval) -> Interval,
    ) -> Moving {
        if self.still {
            return self.at(f(x.at));
        }
        let s = point(middle_of(x.at));
        let (off, slope) = (x.at - s, first(s));
        let away = (off + x.rate * self.tau).powi(2);
        Moving {
            at: f(s) + slope * off + half_second(self.range(x)) * away,
            rate: slope * x.rate,
        }
    }
}

impl Arithmetic for Along {
    type N = Moving;
    fn constant(&self, c: &Coefficient) -> Moving {
        self.at(c.held)
    }
    fn add(&self, x: Moving, y: Moving) -> Moving {
        if self.still {
            return self.at(x.at + y.at);
        }
        Moving {
            at: x.at + y.at,
            rate: x.rate + y.rate,
        }
    }
    fn neg(&self, x: Moving) -> Moving {
        Moving {
            at: -x.at,
            rate: -x.rate,
        }
    }
    fn mul(&self, x: Moving, y: Moving) -> Moving {
        if self.still {
            return self.at(x.at * y.at);
        }
        Moving {
            at: x.at * y.at + x.rate * y.rate * self.tau_squared,
            rate: x.at * y.rate + x.rate * y.at,
        }
    }
    fn div(&self, x: Moving, y: Moving) -> Moving {
        if self.still {
            return self.at(x.at / y.at);
        }
        let one = point(1.0);
        let over = self.smooth(y, |s| one / s, |s| -(one / s.powi(2)), |s| one / s.powi(3));
        self.mul(x, over)
    }
    fn square(&self, x: Moving) -> Moving {
        if self.still {
            return self.at(x.at.powi(2));
        }
        Moving {
            at: x.at.powi(2) + x.rate.powi(2) * self.tau_squared,
            rate: point(2.0) * x.at * x.rate,
        }
    }
    fn sqrt(&self, x: Moving) -> Moving {
        self.smooth(
            x,
            Real::sqrt,
            |s| point(0.5) / s.sqrt(),
            |s| point(-0.125) / (s * s.sqrt()),
        )
    }
    fn sin(&self, x: Moving) -> Moving {
        self.smooth(x, Real::sin, Real::cos, |s| point(-0.5) * s.sin())
    }
    fn cos(&self, x: Moving) -> Moving {
        self.smooth(x, Real::cos, |s| -s.sin(), |s| point(-0.5) * s.cos())
    }
}

/// Where in a [`Tape`] a quantity is worked out.
pub(super) type Slot = usize;

#[derive(Clone, Debug)]
enum Step {
    Unknown(usize),
    Value(usize),
    Miss(usize),
    Sum(Vec<(Slot, Coefficient)>, Coefficient),
    Plus(Slot, Slot),
    Bits(Coefficient),
    Product(Slot, Slot),
    Quotient(Slot, Slot),
    Square(Slot),
    Sqrt(Slot),
    Sin(Slot),
    Cos(Slot),
}

/// What a [`Tape`] is run on.
pub(super) struct Inputs<'a, N> {
    pub(super) unknowns: &'a [N],
    pub(super) values: &'a [N],
    pub(super) misses: &'a [N],
}

/// The partials of one step by its operands, the second unused by a step
/// that has one.
type Partials<N> = (N, N);

/// **Expressions in the order that they are worked out**, and the
/// quantities asked of them.
#[derive(Clone, Debug)]
pub(super) struct Tape {
    steps: Vec<Step>,
    pub(super) roots: Vec<Root>,
}

#[derive(Clone, Debug)]
pub(super) struct Root {
    pub(super) slot: Slot,
    /// The steps under it, the last first: those that an unknown moves,
    /// and all of them.
    moved: Vec<Slot>,
    under: Vec<Slot>,
}

/// Which input a partial is by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Input {
    Unknown(usize),
    Value(usize),
}

impl Tape {
    /// `roots`, with the unknown `free[k]` as input `k`.
    pub(super) fn of(forms: &Forms, roots: &[Id], free: &[usize]) -> Self {
        let mut slot: BTreeMap<Id, Slot> = BTreeMap::new();
        let mut steps = Vec::new();
        for id in forms.under(roots) {
            let s = |id: &Id| slot[id];
            let step = match forms.get(id) {
                Form::Unknown(u) => {
                    Step::Unknown(free.iter().position(|f| f == u).unwrap_or_else(|| {
                        unreachable!("an eliminated unknown is read by nothing")
                    }))
                }
                Form::Value(v) => Step::Value(*v),
                Form::Miss(e) => Step::Miss(*e),
                Form::Sum(sum) => Step::Sum(
                    sum.terms
                        .iter()
                        .map(|(a, c)| (s(a), Coefficient::of(c)))
                        .collect(),
                    Coefficient::of(&sum.constant),
                ),
                Form::Plus(a, b) => Step::Plus(s(a), s(b)),
                Form::Bits(bits) => Step::Bits(Coefficient::bits(*bits)),
                Form::Product(a, b) => Step::Product(s(a), s(b)),
                Form::Quotient(a, b) => Step::Quotient(s(a), s(b)),
                Form::Square(a) => Step::Square(s(a)),
                Form::Sqrt(a) => Step::Sqrt(s(a)),
                Form::Sin(a) => Step::Sin(s(a)),
                Form::Cos(a) => Step::Cos(s(a)),
            };
            slot.insert(id, steps.len());
            steps.push(step);
        }
        let roots = roots
            .iter()
            .map(|r| {
                let under = forms.under(&[*r]);
                let moved = under.iter().rev().filter(|i| forms.moves(**i));
                Root {
                    slot: slot[r],
                    moved: moved.map(|i| slot[i]).collect(),
                    under: under.iter().rev().map(|i| slot[i]).collect(),
                }
            })
            .collect();
        Self { steps, roots }
    }

    /// What every step comes to.
    pub(super) fn run<A: Arithmetic>(&self, a: &A, on: &Inputs<'_, A::N>) -> Vec<A::N> {
        let mut out: Vec<A::N> = Vec::with_capacity(self.steps.len());
        for step in &self.steps {
            let v = match step {
                Step::Unknown(k) => on.unknowns[*k],
                Step::Value(k) => on.values[*k],
                Step::Miss(k) => on.misses[*k],
                Step::Bits(c) => a.constant(c),
                Step::Sum(terms, constant) => {
                    let mut sum = None;
                    for (s, c) in terms {
                        let term = a.times(c, out[*s]);
                        sum = Some(match sum {
                            Some(sum) => a.add(sum, term),
                            None => term,
                        });
                    }
                    match sum {
                        Some(sum) if constant.zero => sum,
                        Some(sum) => a.add(sum, a.constant(constant)),
                        None => a.constant(constant),
                    }
                }
                Step::Plus(x, y) => a.add(out[*x], out[*y]),
                Step::Product(x, y) => a.mul(out[*x], out[*y]),
                Step::Quotient(x, y) => a.div(out[*x], out[*y]),
                Step::Square(x) => a.square(out[*x]),
                Step::Sqrt(x) => a.sqrt(out[*x]),
                Step::Sin(x) => a.sin(out[*x]),
                Step::Cos(x) => a.cos(out[*x]),
            };
            out.push(v);
        }
        out
    }

    /// Each step's partials, `v` being what [`Tape::run`] gave.
    pub(super) fn partials<A: Arithmetic>(&self, a: &A, v: &[A::N]) -> Vec<Partials<A::N>> {
        let c = |c: f64| a.constant(&Coefficient::whole(c));
        let (zero, one, two) = (c(0.0), c(1.0), c(2.0));
        self.steps
            .iter()
            .enumerate()
            .map(|(k, step)| match step {
                Step::Unknown(_)
                | Step::Value(_)
                | Step::Miss(_)
                | Step::Bits(_)
                | Step::Sum(..) => (zero, zero),
                Step::Plus(..) => (one, one),
                Step::Product(x, y) => (v[*y], v[*x]),
                Step::Quotient(_, y) => {
                    let over = a.div(one, v[*y]);
                    (over, a.neg(a.mul(v[k], over)))
                }
                Step::Square(x) => (a.mul(two, v[*x]), zero),
                Step::Sqrt(_) => (a.div(one, a.mul(two, v[k])), zero),
                Step::Sin(x) => (a.cos(v[*x]), zero),
                Step::Cos(x) => (a.neg(a.sin(v[*x])), zero),
            })
            .collect()
    }

    /// How many operations there are.
    pub(super) fn len(&self) -> usize {
        self.steps.len()
    }

    /// How steep each root and each quotient under each of the roots is:
    /// the derivatives that grow without bound where its value is lost.
    pub(super) fn steep(&self, v: &[f64]) -> Vec<Vec<f64>> {
        let partials = self.partials(&Near, v);
        let steep = |s: &&Slot| matches!(self.steps[**s], Step::Sqrt(_) | Step::Quotient(..));
        self.roots
            .iter()
            .map(|r| {
                r.under
                    .iter()
                    .filter(steep)
                    .map(|s| partials[*s].0)
                    .collect()
            })
            .collect()
    }

    /// How fast every step moves where the inputs move at `rates`.
    pub(super) fn rates<A: Arithmetic>(
        &self,
        a: &A,
        partials: &[Partials<A::N>],
        rates: &Inputs<'_, A::N>,
    ) -> Vec<A::N> {
        let zero = a.constant(&Coefficient::whole(0.0));
        let mut out: Vec<A::N> = Vec::with_capacity(self.steps.len());
        for (step, d) in self.steps.iter().zip(partials) {
            let v = match step {
                Step::Unknown(k) => rates.unknowns[*k],
                Step::Value(k) => rates.values[*k],
                Step::Miss(k) => rates.misses[*k],
                Step::Bits(_) => zero,
                Step::Sum(terms, _) => terms
                    .iter()
                    .fold(zero, |sum, (s, c)| a.add(sum, a.times(c, out[*s]))),
                Step::Plus(x, y) => a.add(out[*x], out[*y]),
                Step::Product(x, y) | Step::Quotient(x, y) => {
                    a.add(a.mul(d.0, out[*x]), a.mul(d.1, out[*y]))
                }
                Step::Square(x) | Step::Sqrt(x) | Step::Sin(x) | Step::Cos(x) => {
                    a.mul(d.0, out[*x])
                }
            };
            out.push(v);
        }
        out
    }

    /// The partials of `root` by the unknowns that it reads, and where
    /// `by_values` by the values too, each handed to `each` once.
    pub(super) fn gradient<A: Arithmetic>(
        &self,
        a: &A,
        partials: &[Partials<A::N>],
        root: &Root,
        by_values: bool,
        mut each: impl FnMut(Input, A::N),
    ) {
        let mut by: Vec<Option<A::N>> = vec![None; self.steps.len()];
        by[root.slot] = Some(a.constant(&Coefficient::whole(1.0)));
        let onto = |by: &mut Vec<Option<A::N>>, to: Slot, more: A::N| {
            by[to] = Some(match by[to] {
                Some(old) => a.add(old, more),
                None => more,
            });
        };
        for &s in if by_values { &root.under } else { &root.moved } {
            let Some(d) = by[s] else { continue };
            match &self.steps[s] {
                Step::Unknown(k) => each(Input::Unknown(*k), d),
                Step::Value(k) => each(Input::Value(*k), d),
                Step::Miss(_) | Step::Bits(_) => {}
                Step::Sum(terms, _) => {
                    for (t, c) in terms {
                        onto(&mut by, *t, a.times(c, d));
                    }
                }
                Step::Plus(x, y) => {
                    onto(&mut by, *x, d);
                    onto(&mut by, *y, d);
                }
                Step::Product(x, y) | Step::Quotient(x, y) => {
                    onto(&mut by, *x, a.mul(d, partials[s].0));
                    onto(&mut by, *y, a.mul(d, partials[s].1));
                }
                Step::Square(x) | Step::Sqrt(x) | Step::Sin(x) | Step::Cos(x) => {
                    onto(&mut by, *x, a.mul(d, partials[s].0));
                }
            }
        }
    }
}

/// Whether everything in `v` stands for a number over the whole piece.
pub(super) fn defined(along: &Along, v: &[Moving]) -> bool {
    v.iter()
        .all(|x| along.range(*x).ends().is_some_and(|e| e.mag().is_finite()))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::panic)]

    use super::{Along, Arithmetic, Coefficient, Moving, point};
    use crate::sym::rational::Rat;
    use crate::{Bounds, Interval, Real};

    test_utils::gated_to!["crates/geom-core/src/homotopy/"];

    /// A constant is held where no `f64` is it.
    #[test]
    fn a_constant_is_held_exactly() {
        let whole = |n: f64| Rat::of_f64(n).unwrap_or_else(Rat::zero);
        let past = whole(2f64.powi(53))
            .add(&Rat::one())
            .unwrap_or_else(Rat::zero);
        let third = whole(3.0).recip().unwrap_or_else(Rat::zero);
        for (c, below, above) in [
            (past.clone(), 2f64.powi(53), 2f64.powi(53) + 2.0),
            (
                past.neg().unwrap_or_else(Rat::zero),
                -2f64.powi(53) - 2.0,
                -2f64.powi(53),
            ),
            (third, 1.0 / 3.0, (1.0f64 / 3.0).next_up()),
        ] {
            let e = Coefficient::of(&c).held.ends();
            assert!(
                e.is_some_and(|e| e.lo() <= below && above <= e.hi()),
                "{c:?} between {below} and {above} is held in {e:?}"
            );
        }
    }

    /// The integral from the middle, at every instant and of every member.
    #[test]
    fn an_integral_is_held_at_every_instant() {
        let reach = 0.5;
        let along = Along::new(reach);
        for (at, rate) in [(0.0, 3.0), (0.25, -2.0), (1.0, 0.0), (-1.0, 8.0)] {
            let x = Moving {
                at: point(at),
                rate: point(rate),
            };
            let held = along.integral(x).ends();
            for tau in [-0.5, -0.25, 0.0, 0.25, 0.5] {
                let exact = at * tau + 0.5 * rate * tau * tau;
                assert!(
                    held.is_some_and(|e| e.lo() <= exact && exact <= e.hi()),
                    "{at} + {rate}·τ to {tau} is {exact}, outside {held:?}"
                );
            }
        }
    }

    /// Each operation, over a piece, holds what it comes to at every
    /// instant and every member of what it is given.
    #[test]
    fn what_moves_is_held_at_every_instant() {
        let mut rng = test_utils::fuzz::start("homotopy_moving");
        for _ in 0..test_utils::fuzz::scaled(2000) {
            let reach = if rng.below(8) == 0 {
                0.0
            } else {
                rng.log_uniform(1e-6, 1.0)
            };
            let along = Along::new(reach);
            let mut some = || {
                let (at, rate) = (rng.range(0.5, 4.0), rng.range(-3.0, 3.0));
                let (wide, fast) = (rng.log_uniform(1e-9, 0.3), rng.log_uniform(1e-9, 0.3));
                let held = Moving {
                    at: Interval::from_bounds(at - wide, at + wide),
                    rate: Interval::from_bounds(rate - fast, rate + fast),
                };
                (
                    held,
                    [
                        at + wide * rng.range(-0.99, 0.99),
                        rate + fast * rng.range(-0.99, 0.99),
                    ],
                )
            };
            let ((x, member_x), (y, member_y)) = (some(), some());
            let tau = reach * rng.range(-1.0, 1.0);
            let now = |[at, rate]: [f64; 2]| point(at) + point(rate) * point(tau);
            let (a, b) = (now(member_x), now(member_y));
            let cases: [(&str, Moving, Interval); 8] = [
                ("+", along.add(x, y), a + b),
                ("×", along.mul(x, y), a * b),
                ("÷", along.div(x, y), a / b),
                ("²", along.square(x), a.powi(2)),
                ("√", along.sqrt(x), a.sqrt()),
                ("sin", along.sin(x), a.sin()),
                ("cos", along.cos(x), a.cos()),
                ("−", along.neg(x), -a),
            ];
            for (name, held, exact) in cases {
                let here = held.at + held.rate * point(tau);
                // Where the piece leaves an operation's domain nothing is held.
                let (Some(here), Some(range)) = (here.ends(), along.range(held).ends()) else {
                    continue;
                };
                let Some(exact) = exact.ends() else {
                    panic!("{name} is held where it has no value: {x:?} and {y:?} at {tau}");
                };
                for held in [here, range] {
                    assert!(
                        held.lo() <= exact.hi() && exact.lo() <= held.hi(),
                        "{name} of {x:?} and {y:?} at {tau} is {exact:?}, and {held:?} is held"
                    );
                }
            }
        }
    }
}
