//! **The equations' structure**: every expression held in one normal form,
//! a combination of atoms with exact rational coefficients, and what is
//! linear in the unknowns eliminated from it.
//!
//! Nothing here reads a number that an unknown or a value takes. An
//! equation counts as linear when its normal form is a combination of
//! unknowns with constant coefficients, whatever else it holds that no
//! unknown moves. So `sin(v)·x`, with `v` a value, is left to the way: its
//! coefficient can pass through zero there.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::Structure;
use crate::sym::rational::Rat;

/// Which expression of a [`Forms`].
pub(super) type Id = usize;

/// `constant + Σ coefficient·atom`: the terms by ascending atom, no
/// coefficient zero, and no atom a [`Form::Sum`] itself.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct Sum {
    pub(super) terms: Vec<(Id, Rat)>,
    pub(super) constant: Rat,
}

impl Sum {
    fn constant(constant: Rat) -> Self {
        Self {
            terms: Vec::new(),
            constant,
        }
    }

    /// `self + k·other`; `None` where a coefficient outgrows the ring.
    fn plus(&self, k: &Rat, other: &Self) -> Option<Self> {
        let mut terms: BTreeMap<Id, Rat> = self.terms.iter().cloned().collect();
        for (atom, c) in &other.terms {
            let c = c.mul(k)?;
            let sum = match terms.get(atom) {
                Some(old) => old.add(&c)?,
                None => c,
            };
            if sum.is_zero() {
                terms.remove(atom);
            } else {
                terms.insert(*atom, sum);
            }
        }
        Some(Self {
            terms: terms.into_iter().collect(),
            constant: self.constant.add(&other.constant.mul(k)?)?,
        })
    }

    fn times(&self, k: &Rat) -> Option<Self> {
        Self::constant(Rat::zero()).plus(k, self)
    }

    /// `self` with each atom that `with` names replaced.
    fn replaced(&self, with: &BTreeMap<Id, Self>) -> Option<Self> {
        let mut out = Self::constant(self.constant.clone());
        for (atom, c) in &self.terms {
            out = match with.get(atom) {
                Some(form) => out.plus(c, form)?,
                None => out.plus(
                    c,
                    &Self {
                        terms: vec![(*atom, Rat::one())],
                        constant: Rat::zero(),
                    },
                )?,
            };
        }
        Some(out)
    }
}

/// One expression. Every operand is an earlier one.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) enum Form {
    Unknown(usize),
    Value(usize),
    /// What the witness misses this equation by, on its way to nothing.
    Miss(usize),
    Sum(Sum),
    /// A sum whose coefficients would outgrow the exact ring.
    Plus(Id, Id),
    /// A constant that the exact ring does not hold, by its bits.
    Bits(u64),
    Product(Id, Id),
    Quotient(Id, Id),
    Square(Id),
    Sqrt(Id),
    Sin(Id),
    Cos(Id),
}

impl Form {
    pub(super) fn operands(&self) -> Vec<Id> {
        match self {
            Self::Unknown(_) | Self::Value(_) | Self::Miss(_) | Self::Bits(_) => Vec::new(),
            Self::Sum(sum) => sum.terms.iter().map(|t| t.0).collect(),
            Self::Plus(a, b) | Self::Product(a, b) | Self::Quotient(a, b) => vec![*a, *b],
            Self::Square(a) | Self::Sqrt(a) | Self::Sin(a) | Self::Cos(a) => vec![*a],
        }
    }
}

/// Every expression of one system, each held once.
#[derive(Debug, Default)]
pub(super) struct Forms {
    forms: Vec<Form>,
    /// Looked up and never walked, so its order reaches nothing.
    at: HashMap<Form, Id>,
    /// Whether an unknown is read under each.
    moves: Vec<bool>,
}

impl Forms {
    pub(super) fn get(&self, id: Id) -> &Form {
        &self.forms[id]
    }

    pub(super) fn moves(&self, id: Id) -> bool {
        self.moves[id]
    }

    pub(super) fn atom(&mut self, form: Form) -> Id {
        if let Some(id) = self.at.get(&form) {
            return *id;
        }
        let moves =
            matches!(form, Form::Unknown(_)) || form.operands().iter().any(|o| self.moves[*o]);
        let id = self.forms.len();
        self.forms.push(form.clone());
        self.at.insert(form, id);
        self.moves.push(moves);
        id
    }

    fn sum(&mut self, sum: Sum) -> Id {
        if let [(atom, one)] = sum.terms.as_slice()
            && sum.constant.is_zero()
            && *one == Rat::one()
        {
            return *atom;
        }
        self.atom(Form::Sum(sum))
    }

    fn as_sum(&self, id: Id) -> Sum {
        match &self.forms[id] {
            Form::Sum(sum) => sum.clone(),
            _ => Sum {
                terms: vec![(id, Rat::one())],
                constant: Rat::zero(),
            },
        }
    }

    fn as_constant(&self, id: Id) -> Option<&Rat> {
        match &self.forms[id] {
            Form::Sum(sum) if sum.terms.is_empty() => Some(&sum.constant),
            _ => None,
        }
    }

    pub(super) fn constant(&mut self, c: f64) -> Id {
        match Rat::of_f64(c) {
            Some(c) => self.sum(Sum::constant(c)),
            None => self.atom(Form::Bits(c.to_bits())),
        }
    }

    pub(super) fn neg(&mut self, a: Id) -> Id {
        self.minus(None, a)
    }

    pub(super) fn sub(&mut self, a: Id, b: Id) -> Id {
        self.minus(Some(a), b)
    }

    /// `a − b`, or `−b`.
    fn minus(&mut self, a: Option<Id>, b: Id) -> Id {
        let from = a.map_or(Sum::constant(Rat::zero()), |a| self.as_sum(a));
        let less = Rat::one().neg();
        if let Some(sum) = less.and_then(|k| from.plus(&k, &self.as_sum(b))) {
            return self.sum(sum);
        }
        let less = self.constant(-1.0);
        let negated = self.atom(Form::Product(less, b));
        match a {
            Some(a) => self.atom(Form::Plus(a, negated)),
            None => negated,
        }
    }

    pub(super) fn add(&mut self, a: Id, b: Id) -> Id {
        match self.as_sum(a).plus(&Rat::one(), &self.as_sum(b)) {
            Some(sum) => self.sum(sum),
            None => self.atom(Form::Plus(a, b)),
        }
    }

    pub(super) fn mul(&mut self, a: Id, b: Id) -> Id {
        for (k, of) in [(a, b), (b, a)] {
            if let Some(k) = self.as_constant(k).cloned()
                && let Some(sum) = self.as_sum(of).times(&k)
            {
                return self.sum(sum);
            }
        }
        if a == b {
            return self.square(a);
        }
        self.atom(Form::Product(a.min(b), a.max(b)))
    }

    pub(super) fn div(&mut self, a: Id, b: Id) -> Id {
        if let Some(k) = self
            .as_constant(b)
            .filter(|k| !k.is_zero())
            .and_then(Rat::recip)
            && let Some(sum) = self.as_sum(a).times(&k)
        {
            return self.sum(sum);
        }
        self.atom(Form::Quotient(a, b))
    }

    pub(super) fn square(&mut self, a: Id) -> Id {
        if let Some(k) = self.as_constant(a).and_then(|k| k.mul(k)) {
            return self.sum(Sum::constant(k));
        }
        self.atom(Form::Square(a))
    }

    /// `form` over operands already rewritten by `to`.
    fn rebuilt(&mut self, form: &Form, to: &BTreeMap<Id, Id>) -> Id {
        let r = |id: &Id| to[id];
        match form {
            Form::Unknown(_) | Form::Value(_) | Form::Miss(_) | Form::Bits(_) => {
                self.atom(form.clone())
            }
            Form::Sum(sum) => {
                let with = sum
                    .terms
                    .iter()
                    .map(|(a, _)| (*a, self.as_sum(r(a))))
                    .collect();
                match sum.replaced(&with) {
                    Some(sum) => self.sum(sum),
                    None => self.summed(sum, to),
                }
            }
            Form::Plus(a, b) => self.add(r(a), r(b)),
            Form::Product(a, b) => self.mul(r(a), r(b)),
            Form::Quotient(a, b) => self.div(r(a), r(b)),
            Form::Square(a) => self.square(r(a)),
            Form::Sqrt(a) => self.atom(Form::Sqrt(r(a))),
            Form::Sin(a) => self.atom(Form::Sin(r(a))),
            Form::Cos(a) => self.atom(Form::Cos(r(a))),
        }
    }

    /// `sum` over rewritten atoms, term by term, for coefficients whose
    /// combination outgrows the ring.
    fn summed(&mut self, sum: &Sum, to: &BTreeMap<Id, Id>) -> Id {
        let mut out = self.atom(Form::Sum(Sum::constant(sum.constant.clone())));
        for (atom, c) in &sum.terms {
            let k = self.atom(Form::Sum(Sum::constant(c.clone())));
            let term = self.mul(k, to[atom]);
            out = self.add(out, term);
        }
        out
    }

    /// Everything read under `roots`, themselves included, ascending: an
    /// operand comes before what reads it.
    pub(super) fn under(&self, roots: &[Id]) -> BTreeSet<Id> {
        let mut seen = BTreeSet::new();
        let mut open = roots.to_vec();
        while let Some(id) = open.pop() {
            if seen.insert(id) {
                open.extend(self.forms[id].operands());
            }
        }
        seen
    }

    /// `roots` with each unknown atom that `with` names replaced.
    fn replace(&mut self, roots: &[Id], with: &BTreeMap<Id, Sum>) -> Vec<Id> {
        let mut to = BTreeMap::new();
        for id in self.under(roots) {
            let new = match with.get(&id) {
                Some(sum) => self.sum(sum.clone()),
                None => {
                    let form = self.forms[id].clone();
                    self.rebuilt(&form, &to)
                }
            };
            to.insert(id, new);
        }
        roots.iter().map(|r| to[r]).collect()
    }

    /// `id` as a combination of unknowns with constant coefficients, and
    /// of things that no unknown moves.
    fn linear(&self, id: Id) -> Option<Sum> {
        let sum = self.as_sum(id);
        sum.terms
            .iter()
            .all(|(a, _)| !self.moves[*a] || matches!(self.forms[*a], Form::Unknown(_)))
            .then_some(sum)
    }

    /// The equations whose misses are read under `id`: those that were
    /// combined to make it.
    fn combined(&self, id: Id) -> Vec<usize> {
        let mut out: Vec<usize> = self
            .under(&[id])
            .into_iter()
            .filter_map(|i| match self.forms[i] {
                Form::Miss(e) => Some(e),
                _ => None,
            })
            .collect();
        out.sort_unstable();
        out
    }
}

/// What is left once everything linear is eliminated.
#[derive(Debug)]
pub(super) struct Left {
    /// The equations still to solve, over the free unknowns.
    pub(super) equations: Vec<Id>,
    /// Every unknown, over the free ones.
    pub(super) places: Vec<Id>,
}

/// **Eliminates what is linear**, round by round, since one unknown put in
/// terms of others can make a further equation linear. `equations` holds
/// each less its own [`Form::Miss`], which goes with it through every
/// combination and so names what was combined.
///
/// An equation that comes down to no unknown at all repeats the others,
/// whatever its constant: it is refused with the set that it depends on.
pub(super) fn eliminate(
    forms: &mut Forms,
    equations: &[Id],
    unknowns: &[Id],
) -> Result<Left, Structure> {
    let mut left = equations.to_vec();
    let mut places = unknowns.to_vec();
    let mut repeats = Vec::new();
    loop {
        let mut solved: BTreeMap<Id, Sum> = BTreeMap::new();
        let mut rest = Vec::new();
        for id in left {
            let Some(row) = forms.linear(id).and_then(|row| row.replaced(&solved)) else {
                rest.push(id);
                continue;
            };
            if !row.terms.iter().any(|(a, _)| forms.moves(*a)) {
                let sum = forms.sum(row);
                repeats.push(forms.combined(sum));
                continue;
            }
            match pivot(forms, &row, &solved) {
                Some(with) => solved = with,
                None => rest.push(id),
            }
        }
        if solved.is_empty() {
            left = rest;
            break;
        }
        let count = rest.len();
        rest.extend(&places);
        let mut all = forms.replace(&rest, &solved);
        places = all.split_off(count);
        left = all;
    }
    if repeats.is_empty() {
        Ok(Left {
            equations: left,
            places,
        })
    } else {
        Err(Structure::Repeats(repeats))
    }
}

/// `solved` with `row = 0` solved for one more unknown: the first whose
/// coefficient is ±1, since that keeps the others' coefficients short, and
/// otherwise the first. `None` where a coefficient outgrows the ring, and
/// the equation is then left to the way.
fn pivot(forms: &Forms, row: &Sum, solved: &BTreeMap<Id, Sum>) -> Option<BTreeMap<Id, Sum>> {
    let one = Rat::one();
    let less = one.neg()?;
    let unknown = |t: &&(Id, Rat)| forms.moves(t.0);
    let (atom, c) = row
        .terms
        .iter()
        .filter(unknown)
        .find(|t| t.1 == one || t.1 == less)
        .or_else(|| row.terms.iter().find(unknown))?;
    let mut others = row.clone();
    others.terms.retain(|t| t.0 != *atom);
    let form = others.times(&c.recip()?.neg()?)?;
    let this = BTreeMap::from([(*atom, form)]);
    let mut out = BTreeMap::new();
    for (a, old) in solved {
        out.insert(*a, old.replaced(&this)?);
    }
    out.extend(this);
    Some(out)
}
