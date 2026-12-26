//! **A system of equations solved along a straight way from a witness,
//! with a proof** (DESIGN `[sketches.drawing]`, `[sketches.solve]`; W2,
//! W3, W6 and W7 in `crates/editor-core/README.md`). It knows nothing of
//! profiles.
//!
//! Equations often have several solutions, and nothing in them says which
//! is meant. A [`Witness`] does: numbers for the unknowns, and the values
//! that they were accepted at. Every value then goes in a straight line
//! from the witness's to today's, and so does what the witness misses each
//! equation by, down to nothing. [`System::solve`] answers with the
//! solution that moves with them, or says where the way stopped.
//!
//! # What is proved
//!
//! With `x` the unknowns, `t` from 0 to 1 the share of the way, `p₀` and
//! `p₁` the values, `F` the equations and `m = F(x₀; p₀)` the misses, the
//! way is `H(x, t) = F(x; p₀ + t·(p₁ − p₀)) − (1 − t)·m = 0`, and the
//! witness `x₀` solves it exactly at `t = 0`.
//!
//! The way is cut into pieces that share their ends. A piece carries a box
//! `Z` along the chord `c(τ)` between two points that Newton's method
//! proposed, `τ` being the share of the way from the piece's middle. With
//! `Y` any matrix, today the approximate inverse of the Jacobian in the
//! middle,
//!
//! `K(τ) = −Y·H(c(τ), τ) + (I − Y·∂H/∂x(c(τ) + Z, τ))·Z`
//!
//! holds `x − c(τ)` for every solution in `c(τ) + Z`. Where `K(τ)` lies
//! strictly inside `Z` for all `τ` of the piece at once, at each instant
//! the carried box holds exactly one solution, and the Jacobian is regular
//! all over it. So one solution runs through the piece, continuously. The
//! next piece's box has to hold where that one ends. Nothing else moves the
//! way on, so an answer is joined to its witness, and it is the only one
//! near by at every instant, the two ends included.
//!
//! All of it runs in outward-rounded intervals ([`Interval`]), `m` too,
//! and `f64` only proposes. A wrong proposal, a Newton iteration that
//! landed on another solution among them, costs a proof and never makes
//! one. **There is no margin to read in a band here**: the inclusion is
//! strict in outward-rounded arithmetic, and anything short of it refuses.
//!
//! # What is linear is eliminated first
//!
//! It is found on the equations' structure and solved in exact rationals
//! (`form`). That changes neither the way nor what is regular along it: it
//! puts some unknowns in terms of others, misses included. An equation is
//! linear here when its coefficients are constants. One whose coefficient
//! is worked out from a value is left to the way.
//!
//! What cancels within one equation is no part of it: `x/v − x/v` is
//! nothing, at `v = 0` too. Nothing cancels between equations, since the
//! miss of each goes with it: `(x − y)/v` stays where `x = y` is said.
//!
//! # What is promised
//!
//! - **The same bits on every platform** for one system, witness and
//!   values: `libm`'s transcendentals, `sqrt`, fixed orders of summation
//!   and elimination, and nothing that reads a clock, a thread or a hash's
//!   order.
//! - **Not the same bits under reordered equations or unknowns.** Rows are
//!   summed and pivoted in their order. The solution that both answers
//!   enclose is the same one.
//! - **No scale.** No constant here is a length, so a sketch a thousand
//!   times smaller takes the same pieces.

use std::cell::{Cell, RefCell};
use std::marker::PhantomData;
use std::sync::Arc;

use crate::descent::Capped;
use crate::sym::rational::{COEFF_BITS, with_coeff_bound};
use crate::work::{RanOut, WorkAllowance, WorkNeed};
use crate::{Bounds, Interval};

mod dependence;
mod form;
mod tape;
mod way;

use form::{Form, Forms, Id};
use tape::Tape;
use way::Piece;

/// Marks one system's expressions, invariant so that no other's fit.
type Brand<'g> = PhantomData<Cell<&'g ()>>;

/// An expression of the system being stated: an unknown, a value, a
/// constant, or something worked out from those by `+ − × ÷`,
/// [`square`](Expr::square), [`sqrt`](Expr::sqrt), [`sin`](Expr::sin) and
/// [`cos`](Expr::cos).
///
/// It belongs to the [`System::new`] call that made it:
///
/// ```compile_fail
/// use geom_core::homotopy::System;
/// let mut kept = None;
/// let _ = System::new(1, 0, |s| {
///     kept = Some(s.unknowns()[0]);
///     vec![s.unknowns()[0]]
/// });
/// ```
#[derive(Clone, Copy)]
pub struct Expr<'g> {
    forms: &'g RefCell<Forms>,
    id: Id,
    brand: Brand<'g>,
}

impl core::fmt::Debug for Expr<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Expr({})", self.id)
    }
}

impl<'g> Expr<'g> {
    fn made(self, make: impl FnOnce(&mut Forms) -> Id) -> Self {
        Self {
            id: make(&mut self.forms.borrow_mut()),
            ..self
        }
    }

    /// `self²`, which an enclosure bounds more tightly than `self·self`
    /// written over two readings.
    #[must_use]
    pub fn square(self) -> Self {
        self.made(|f| f.square(self.id))
    }

    /// The square root. It has no value below zero and no derivative at
    /// zero, so the way stops where its argument gets there.
    #[must_use]
    pub fn sqrt(self) -> Self {
        self.made(|f| f.atom(Form::Sqrt(self.id)))
    }

    /// The sine, of radians.
    #[must_use]
    pub fn sin(self) -> Self {
        self.made(|f| f.atom(Form::Sin(self.id)))
    }

    /// The cosine, of radians.
    #[must_use]
    pub fn cos(self) -> Self {
        self.made(|f| f.atom(Form::Cos(self.id)))
    }
}

macro_rules! operator {
    ($trait:ident, $op:ident) => {
        impl<'g> core::ops::$trait for Expr<'g> {
            type Output = Self;
            fn $op(self, other: Self) -> Self {
                self.made(|f| f.$op(self.id, other.id))
            }
        }
    };
}
operator!(Add, add);
operator!(Sub, sub);
operator!(Mul, mul);
operator!(Div, div);

impl core::ops::Neg for Expr<'_> {
    type Output = Self;
    fn neg(self) -> Self {
        self.made(|f| f.neg(self.id))
    }
}

/// What a system's equations are written in.
#[derive(Debug)]
pub struct Scope<'g> {
    unknowns: Vec<Expr<'g>>,
    values: Vec<Expr<'g>>,
    forms: &'g RefCell<Forms>,
}

impl<'g> Scope<'g> {
    /// The unknowns, in the order that a [`Witness`] and an answer hold
    /// them.
    #[must_use]
    pub fn unknowns(&self) -> &[Expr<'g>] {
        &self.unknowns
    }

    /// The values, in the order that a [`Witness`] and
    /// [`System::solve`] hold them.
    #[must_use]
    pub fn values(&self) -> &[Expr<'g>] {
        &self.values
    }

    /// The constant `c`, exactly the number that the `f64` is. What can
    /// change between a witness and today is a value and no constant.
    #[must_use]
    pub fn constant(&self, c: f64) -> Expr<'g> {
        Expr {
            id: self.forms.borrow_mut().constant(c),
            forms: self.forms,
            brand: PhantomData,
        }
    }
}

/// **Why equations are no system to solve**, read off their form alone, at
/// no number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Structure {
    /// There are not as many equations as unknowns, and none shows on its
    /// form that it repeats others.
    Count {
        /// How many equations.
        equations: usize,
        /// How many unknowns.
        unknowns: usize,
    },
    /// Each set, by the equations' indices, is one that a combination
    /// eliminates every unknown from: one of its equations follows from
    /// the others, or contradicts them. No set names all that depend on
    /// one another only at some numbers ([`Refusal::Singular`]).
    Repeats(Vec<Vec<usize>>),
}

/// The numbers that say which solution is meant.
#[derive(Clone, Copy, Debug)]
pub struct Witness<'a> {
    /// A number for each unknown. It need not solve the equations.
    pub unknowns: &'a [f64],
    /// The values that those numbers were accepted at.
    pub values: &'a [f64],
}

/// How far the way was followed.
#[derive(Clone, Debug, PartialEq)]
pub struct Reached {
    /// The share of the way, from 0 at the witness to 1 at today's values,
    /// up to which the solution is proved.
    pub share: f64,
    /// The values there.
    pub values: Vec<f64>,
    /// The solution there.
    pub unknowns: Vec<f64>,
}

/// **Why there is no answer.** Equations are named by their index.
#[derive(Clone, Debug, PartialEq)]
pub enum Refusal {
    /// The witness or today's values are not one finite number each.
    Input,
    /// These equations have no value at the witness, or no derivative: a
    /// division by zero, or the length of nothing.
    Undefined {
        /// The equations.
        equations: Vec<usize>,
    },
    /// The witness is itself a place where solutions meet, or too near one
    /// to tell: these equations depend on one another there.
    Singular {
        /// Each set that depends on itself.
        sets: Vec<Vec<usize>>,
    },
    /// **The way stops here**, and pieces however short prove no more of
    /// it: past this place two solutions meet, or there is none, or an
    /// equation stops having a value.
    Stopped {
        /// The last place proved.
        reached: Reached,
        /// The equations that lose their value or their derivative right
        /// after it, or where none does, those that come to depend on one
        /// another.
        equations: Vec<usize>,
    },
    /// The allowed work ran out on the way. The solution is proved up to
    /// `reached`, which is no answer.
    RanOut {
        /// The last place proved.
        reached: Reached,
        /// What ran out.
        out: RanOut,
        /// That more work might have answered, where the last piece tried
        /// still got further.
        capped: Option<Capped>,
    },
    /// Over a box of values alone ([`Solution::over`]): from this share of
    /// the way on, the pieces that the `f64` way was proved on are too
    /// short to hold every member's. A smaller box may be held.
    TooWide {
        /// The share of the way up to which every member's is.
        share: f64,
    },
}

/// The unknowns' and values' part of a [`System`], shared with its
/// answers.
#[derive(Debug)]
struct Equations {
    values: usize,
    /// As they were stated, over every unknown.
    stated: Tape,
    /// What is left after the elimination, less the misses, over the free
    /// unknowns.
    left: Tape,
    /// Every unknown, over the free ones, the values and the misses.
    places: Tape,
    /// The free unknowns, ascending.
    free: Vec<usize>,
}

/// **Equations over unknowns and values**, with what is linear in the
/// unknowns eliminated.
#[derive(Clone, Debug)]
pub struct System {
    equations: Arc<Equations>,
}

impl System {
    /// The system whose equations each say that an expression is zero.
    ///
    /// ```
    /// use geom_core::homotopy::{System, Witness};
    /// use geom_core::WorkAllowance;
    /// // The point at given distances from (0, 0) and (w, 0).
    /// let system = System::new(2, 3, |s| {
    ///     let ([x, y], [w, a, b]) = (s.unknowns(), s.values()) else { return vec![] };
    ///     vec![
    ///         (x.square() + y.square()).sqrt() - *a,
    ///         ((*x - *w).square() + y.square()).sqrt() - *b,
    ///     ]
    /// }).unwrap();
    /// let drawn = Witness { unknowns: &[2.9, 4.2], values: &[6.0, 5.0, 5.0] };
    /// let above = system.solve(&drawn, &[8.0, 5.0, 5.0], WorkAllowance::ONE).unwrap();
    /// assert!((above.unknowns()[1] - 3.0).abs() < 1e-12);
    /// ```
    ///
    /// # Errors
    ///
    /// [`Structure`], where the equations' form shows that they fix no
    /// solution, or say something twice.
    pub fn new<F>(unknowns: usize, values: usize, state: F) -> Result<Self, Structure>
    where
        F: for<'g> FnOnce(&Scope<'g>) -> Vec<Expr<'g>>,
    {
        // The exact ring's own bound, whatever a caller up the stack set it
        // to: which equations it can eliminate turns on it.
        with_coeff_bound(COEFF_BITS, || Self::stated(unknowns, values, state))
    }

    fn stated<F>(unknowns: usize, values: usize, state: F) -> Result<Self, Structure>
    where
        F: for<'g> FnOnce(&Scope<'g>) -> Vec<Expr<'g>>,
    {
        let forms = RefCell::new(Forms::default());
        let atoms = |n: usize, form: fn(usize) -> Form| -> Vec<Id> {
            (0..n).map(|k| forms.borrow_mut().atom(form(k))).collect()
        };
        let (xs, vs) = (atoms(unknowns, Form::Unknown), atoms(values, Form::Value));
        let stated: Vec<Id> = {
            let named = |ids: &[Id]| {
                ids.iter()
                    .map(|id| Expr {
                        forms: &forms,
                        id: *id,
                        brand: PhantomData,
                    })
                    .collect()
            };
            let scope = Scope {
                unknowns: named(&xs),
                values: named(&vs),
                forms: &forms,
            };
            state(&scope).iter().map(|e| e.id).collect()
        };
        let mut forms = forms.into_inner();
        let less: Vec<Id> = stated
            .iter()
            .enumerate()
            .map(|(k, id)| {
                let miss = forms.atom(Form::Miss(k));
                forms.sub(*id, miss)
            })
            .collect();
        let left = form::eliminate(&mut forms, &less, &xs)?;
        if stated.len() != unknowns {
            return Err(Structure::Count {
                equations: stated.len(),
                unknowns,
            });
        }
        let free: Vec<usize> = (0..unknowns)
            .filter(|u| left.places[*u] == xs[*u])
            .collect();
        let all: Vec<usize> = (0..unknowns).collect();
        Ok(Self {
            equations: Arc::new(Equations {
                values,
                stated: Tape::of(&forms, &stated, &all),
                left: Tape::of(&forms, &left.equations, &free),
                places: Tape::of(&forms, &left.places, &free),
                free,
            }),
        })
    }

    /// How many unknowns the way is followed in, once what is linear is
    /// eliminated.
    #[must_use]
    pub fn followed(&self) -> usize {
        self.equations.free.len()
    }

    /// **The solution at `values` that is joined to `witness`** by the
    /// straight way ([module docs](self)).
    ///
    /// # Errors
    ///
    /// [`Refusal`], every variant but [`Refusal::TooWide`].
    pub fn solve(
        &self,
        witness: &Witness<'_>,
        values: &[f64],
        allowance: WorkAllowance,
    ) -> Result<Solution, Refusal> {
        way::follow(&self.equations, witness, values, allowance.of(way::PIECES))
    }
}

/// **A solution, and the proof's box round it.**
#[derive(Clone, Debug)]
pub struct Solution {
    equations: Arc<Equations>,
    unknowns: Vec<f64>,
    /// The free unknowns, and every unknown, each enclosed.
    free: Vec<Interval>,
    held: Vec<Interval>,
    /// The values it is the solution at.
    values: Vec<Interval>,
    /// What it was followed from, and on.
    from: Vec<f64>,
    misses: Vec<Interval>,
    pieces: Arc<[Piece]>,
    need: WorkNeed,
}

impl Solution {
    /// The `f64` answer.
    #[must_use]
    pub fn unknowns(&self) -> &[f64] {
        &self.unknowns
    }

    /// The box that holds the exact solution, whose numbers the `f64`
    /// answer rounds. Over a box of values ([`Solution::over`]) it holds
    /// the solution at each member.
    #[must_use]
    pub fn enclosure(&self) -> &[Interval] {
        &self.held
    }

    /// How many pieces the way was proved in.
    #[must_use]
    pub fn pieces(&self) -> usize {
        self.pieces.len()
    }

    /// The least work factor that answers.
    #[must_use]
    pub fn need(&self) -> WorkNeed {
        self.need
    }

    /// **The solutions at every member of a box of values**, each the one
    /// joined to the witness by that member's own straight way.
    ///
    /// Nothing is solved again: the way that was followed is what each
    /// containment is taken about, and it is widened to hold every
    /// member's. An answer keeps [`Solution::unknowns`].
    ///
    /// # Errors
    ///
    /// [`Refusal::Input`], and [`Refusal::TooWide`] where the box is wider
    /// than those pieces hold.
    pub fn over(&self, values: &[Interval]) -> Result<Self, Refusal> {
        way::over(self, values)
    }

    /// **How the solution moves with the values**: the derivative of each
    /// unknown as the values move by `along`, by one linear solve at the
    /// solution. `None` where it overflows.
    #[must_use]
    pub fn derivative(&self, along: &[f64]) -> Option<Vec<f64>> {
        way::derivative(self, along)
    }

    /// [`Solution::derivative`], enclosed over the whole of
    /// [`Solution::enclosure`] and of the values that it is at. `None`
    /// where the box is too wide to enclose it.
    #[must_use]
    pub fn derivative_enclosure(&self, along: &[Interval]) -> Option<Vec<Interval>> {
        way::derivative_enclosure(self, along)
    }
}

/// An upper bound on `|v|`, not finite where `v` does not certify.
fn magnitude(v: Interval) -> f64 {
    v.ends().map_or(f64::INFINITY, crate::Ends::mag)
}
