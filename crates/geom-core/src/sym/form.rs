//! **The documented limits.** The normal form is a QUOTIENT of polynomials
//! over the parameter symbols — a field of fractions, not a polynomial ring
//! — so a reciprocal is a first-class part of it and `(x/y)·y − x` DOES
//! decide symbolically: `x/y` is the form `x` over `y`, multiplying by `y`
//! gives `xy/y`, and the difference's numerator is the zero polynomial.
//! (The tier's headline row needs exactly that: an extruded strut's carrier
//! is `origin + (w/‖w‖)·t`, so its endpoint residual is literally
//! `w·(‖w‖·‖w‖⁻¹ − 1)`; with the reciprocal held opaque that residual is
//! not the zero form, the tier discharges the rest of the identity
//! population and the macroscopic box still refuses — measured on
//! `m10_3_driver_interval`'s slab at a ±0.05 band: 945 identities
//! discharged, `geom_brep::CertifyRead::EndpointEnd` still indeterminate at `[0, 0.21]`.)
//!
//! **Every form is in LOWEST TERMS** (ERROR-DESIGN E12's identity test):
//! its denominator is a product of monic, square-free KEYS ([`Keys`](form::Keys))
//! that are never multiplied out to be combined, and no key shares a
//! factor with the numerator. Exact trial division by the held keys is
//! the fast path after every operation; a multivariate GCD over Q
//! ([`gcd`], modular, in-repo) is the rest. (Two keys may share a
//! factor with each other — a product adds both operands' keys as they
//! are; [`Form`] says what that costs.) So `P/P` is one, `0/D`
//! is zero, and two spellings of one rational function are one form —
//! which is what lets them key one atom. No constant stands below the
//! line: a denominator's scale goes above it, so `3 · 8⁻¹` and the literal
//! `0.375` are one form.
//!
//! What remains outside the PLAIN form: no functional identity of any
//! opaque atom — each atom is an indeterminate keyed by its argument's
//! form, so two occurrences of ONE atom cancel and nothing else about it
//! is known there. The walk that knows the roots ([`Cx::roots`](form::Cx::roots)) adds
//! `sqrt(X)² = X` and `abs(X)² = X²` inside the product; transcendental
//! atoms and non-rational literals stay opaque in both.
//!
//! **Two bounds, not one** ([`SymBudget`]): `max_terms` bounds a held
//! half's size AFTER reduction (a form past it freezes, which is reach),
//! and [`SymBudget::max_work`] bounds what one operation may spend on
//! the way: the term pairs a product or a root substitution would form,
//! and one gcd's coefficient operations and one exact division's steps.
//! Past it a product or a substitution is refused before it is built —
//! the product's node freezes, and so does the substitution's except
//! inside a sum or a product, which holds the power (below) — and a gcd
//! or a division makes no cancellation. A product whose operands
//! multiply past `max_terms` pairs but cancel back below it is formed.
//!
//! **A budget effect that does not freeze is still reported.** Three
//! things the budget can cost a form without failing it: a gcd out of
//! work, a division at its step cap (each keeps a factor lowest terms
//! would cancel), and a root square whose reduction the budget refuses
//! or whose form is past it (held, its power kept). Each notes
//! [`fell_short`](form::fell_short), and the walk marks the node and
//! every node above it, so a decision such a form leaves unproven reads
//! `Budget` — a larger budget might prove it — as one a freeze cost
//! does.

use core::cmp::Ordering;
use std::cell::Cell;

#[cfg(feature = "sym-profile-testing")]
use super::profile;
use std::sync::Arc;

use super::gcd;
use super::rational::Rat;
use super::{AtomInfo, Hash128, IndetMap, SymBudget, SymOp};

/// A monomial: indeterminate ids with their exponents, sorted by id and
/// carrying no zero exponent. The empty vector is the constant monomial.
/// Its `Ord` — the vector's lexicographic order — is the term order of
/// [`Poly`].
pub(super) type Mono = Vec<(u128, u32)>;

/// The polynomial normal form over the parameter symbols, π and the
/// opaque atoms — with exact rational coefficients, and no zero
/// coefficient stored, so **the form is zero iff it has no terms**.
///
/// # What a `Poly` is in memory, and why the order is the map's
///
/// The terms are one **sorted vector** of `(monomial, coefficient)`
/// pairs — sorted by the monomial under [`Mono`]'s own `Ord`, each
/// monomial at most once, no zero coefficient — so a form of ten terms
/// is one allocation for the terms and one per monomial rather than a
/// tree node per term. The order is exactly the order a
/// `BTreeMap<Mono, Rat>` iterates in, and that is not a convenience:
/// [`Poly::digest`] feeds the terms to the hasher in this order, the
/// digest is the key an opaque atom is minted under, and the atom key
/// is what a decision reads. Every operation below keeps the vector
/// sorted by merging or by binary search; nothing sorts after the
/// fact, so no term is ever out of place between two operations.
/// `m10_sym_profile_interval`'s walk ledger pins the digests the tier
/// builds on the slab and the plate at their nominals.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub(super) struct Poly {
    /// Sorted by monomial, no monomial twice, no zero coefficient — the
    /// invariant every constructor and [`Poly::insert`] keep, and
    /// private so that nothing outside this module can break it;
    /// [`Poly::terms`] reads it.
    terms: Vec<(Mono, Rat)>,
}

impl Poly {
    pub(super) fn zero() -> Self {
        Self::default()
    }

    pub(super) fn one() -> Self {
        Self::constant(Rat::one())
    }

    pub(super) fn constant(c: Rat) -> Self {
        Self::term(Mono::new(), c)
    }

    /// The form of a single indeterminate, coefficient one.
    pub(super) fn indet(id: u128) -> Self {
        Self::term(vec![(id, 1)], Rat::one())
    }

    /// The one-term polynomial `c · m` — the zero polynomial when `c`
    /// is zero.
    pub(super) fn term(mono: Mono, c: Rat) -> Self {
        let terms = if c.is_zero() {
            Vec::new()
        } else {
            vec![(mono, c)]
        };
        Self { terms }
    }

    pub(super) fn is_zero(&self) -> bool {
        self.terms.is_empty()
    }

    /// **A polynomial from terms already sorted by monomial**, with no
    /// zero coefficient and no repeat — the invariant the type keeps,
    /// checked here rather than assumed, because every caller (a
    /// monomial divided out, an exact division's quotient, the gcd's
    /// lift, the root relation's sum) builds its order back by sorting
    /// or from an ordered map, and a wrong order would be a silently
    /// wrong polynomial.
    /// `None` when the invariant does not hold.
    pub(super) fn from_sorted_terms(terms: Vec<(Mono, Rat)>) -> Option<Self> {
        let sorted = terms.windows(2).all(|w| w[0].0 < w[1].0);
        (sorted && !terms.iter().any(|(_, c)| c.is_zero())).then_some(Self { terms })
    }

    /// The terms, sorted by monomial.
    pub(super) fn terms(&self) -> &[(Mono, Rat)] {
        &self.terms
    }

    /// The monomials, in the terms' order.
    pub(super) fn monos(&self) -> impl Iterator<Item = &Mono> {
        self.terms.iter().map(|(m, _)| m)
    }

    /// The value of a CONSTANT polynomial (no indeterminate).
    pub(super) fn as_constant(&self) -> Option<Rat> {
        match self.terms.as_slice() {
            [] => Some(Rat::zero()),
            [(m, c)] => m.is_empty().then(|| c.clone()),
            _ => None,
        }
    }

    /// The largest total degree of any term (zero for the zero form).
    pub(super) fn degree(&self) -> u32 {
        self.monos()
            .map(|m| m.iter().map(|(_, e)| *e).sum::<u32>())
            .max()
            .unwrap_or(0)
    }

    /// Adds `c · mono`, merging into the term already there, and drops
    /// the term when the sum is zero. `None` where the ring refuses
    /// the sum.
    pub(super) fn insert(&mut self, mono: Mono, c: Rat) -> Option<()> {
        if c.is_zero() {
            return Some(());
        }
        match self.terms.binary_search_by(|(m, _)| m.cmp(&mono)) {
            Err(i) => self.terms.insert(i, (mono, c)),
            Ok(i) => self.merge_at(i, &c)?,
        }
        Some(())
    }

    /// Adds `c` into the coefficient at `i` (that term's first), and
    /// drops the term when the sum is zero.
    fn merge_at(&mut self, i: usize, c: &Rat) -> Option<()> {
        let sum = self.terms[i].1.add(c)?;
        if sum.is_zero() {
            self.terms.remove(i);
        } else {
            self.terms[i].1 = sum;
        }
        Some(())
    }

    /// The sum: one merge of the two sorted vectors, adding the
    /// coefficients where a monomial is in both (this side's first).
    pub(super) fn add(&self, other: &Self) -> Option<Self> {
        let mut terms = Vec::with_capacity(self.terms.len() + other.terms.len());
        merge_sorted(
            &self.terms,
            &other.terms,
            |t| &t.0,
            |(m, ca), (_, cb)| {
                let sum = ca.add(cb)?;
                Some((!sum.is_zero()).then(|| (m.clone(), sum)))
            },
            Clone::clone,
            &mut terms,
        )?;
        Some(Self { terms })
    }

    pub(super) fn neg(&self) -> Option<Self> {
        let terms = self
            .terms
            .iter()
            .map(|(m, c)| Some((m.clone(), c.neg()?)))
            .collect::<Option<Vec<_>>>()?;
        Some(Self { terms })
    }

    /// `k · self` — every coefficient multiplied by one rational, the
    /// monomials untouched. Cheaper than a product by a constant
    /// polynomial (no budget check is needed: neither the term count
    /// nor the degree can move) and the one home for what
    /// a reciprocal's scale and
    /// [`trig`](super::trig)'s integer multiples both do.
    pub(super) fn scaled(&self, k: &Rat) -> Option<Self> {
        let mut out = Self::zero();
        for (m, c) in self.terms() {
            out.insert(m.clone(), c.mul(k)?)?;
        }
        Some(out)
    }

    /// The product, or `None` for the caller to freeze.
    ///
    /// **Refused BEFORE it is built**, on bounds that cost nothing to
    /// compute: more than [`SymBudget::max_work`] term pairs `|a|·|b|`
    /// — the WORK bound, not the reach: a product past `max_terms`
    /// terms is formed, and its form freezes only if it is still past
    /// the reach once cancelled — and degree exactly
    /// `deg(a) + deg(b)`, which is exact for the leading monomial
    /// because a product of two nonzero polynomials over a field cannot
    /// cancel it. Building first and refusing after would do the work
    /// and throw it away.
    ///
    /// Every product term is summed in `(a-term, b-term)` order — the
    /// order the coefficient sums are taken in, which the ring's
    /// refusals can see: by inserting each by binary search into the
    /// sorted vector up to [`SORTED_PRODUCT_PAIRS`], and past it by one
    /// stable sort ([`Poly::mul_sorted`]), which sums in the same order.
    /// The holding of every term pair at once costs up to `max_work`
    /// entries (about 50 MB at a 4,096-term budget).
    pub(super) fn mul(&self, other: &Self, budget: SymBudget) -> Option<Self> {
        let Some(pairs) = self.terms.len().checked_mul(other.terms.len()) else {
            #[cfg(feature = "sym-profile-testing")]
            profile::note(profile::FreezeCause::Terms);
            refused(Refusal::Budget);
            return None;
        };
        if pairs > budget.max_work() {
            #[cfg(feature = "sym-profile-testing")]
            profile::note(profile::FreezeCause::Terms);
            refused(Refusal::Budget);
            return None;
        }
        if self
            .degree()
            .checked_add(other.degree())
            .is_none_or(|d| d > budget.max_degree)
        {
            #[cfg(feature = "sym-profile-testing")]
            profile::note(profile::FreezeCause::Degree);
            refused(Refusal::Budget);
            return None;
        }
        if pairs > SORTED_PRODUCT_PAIRS {
            return self.mul_sorted(other, pairs);
        }
        let mut out = Self {
            terms: Vec::with_capacity(pairs),
        };
        for (ma, ca) in &self.terms {
            for (mb, cb) in &other.terms {
                out.insert(mono_mul(ma, mb)?, ca.mul(cb)?)?;
            }
        }
        out.terms.shrink_to_fit();
        Some(out)
    }

    /// **A large product, sorted once**: every term product in
    /// `(a-term, b-term)` order, a STABLE sort by monomial, and each
    /// monomial's products summed in that order — the sums the inserting
    /// loop takes, in its order, so the ring refuses where it would; but
    /// one sort where the loop shifts the vector once per new term,
    /// which is quadratic in the product (the door's profile on `die`,
    /// `work/sym/the-mitres-feet-distance-freezes-at-sym.md`).
    fn mul_sorted(&self, other: &Self, pairs: usize) -> Option<Self> {
        let mut products: Vec<(Mono, Rat)> = Vec::with_capacity(pairs);
        for (ma, ca) in &self.terms {
            for (mb, cb) in &other.terms {
                products.push((mono_mul(ma, mb)?, ca.mul(cb)?));
            }
        }
        products.sort_by(|x, y| x.0.cmp(&y.0));
        let mut terms: Vec<(Mono, Rat)> = Vec::with_capacity(products.len());
        for (m, c) in products {
            match terms.last_mut() {
                Some((lm, lc)) if *lm == m => *lc = lc.add(&c)?,
                _ => terms.push((m, c)),
            }
        }
        terms.retain(|(_, c)| !c.is_zero());
        terms.shrink_to_fit();
        Some(Self { terms })
    }

    /// The form's canonical digest — the key an opaque atom is minted
    /// under, so two atoms with equal-form arguments are one
    /// indeterminate. The terms feed the hasher in the vector's order,
    /// which is the monomial order.
    pub(super) fn digest(&self) -> u128 {
        let mut h = Hash128::new().word(0x504f_4c59_4e46_524d);
        for (m, c) in &self.terms {
            h = h.word(m.len() as u64);
            for (id, e) in m {
                h = h.wide(*id).word(u64::from(*e));
            }
            h = c.feed(h);
        }
        h.finish()
    }
}

impl Poly {
    /// **`Q` with `self = Q·d` exactly**, for a non-constant `d`; `None`
    /// wherever `d` does not divide `self` or the division declines.
    ///
    /// **Two necessary conditions first, at the cost of four monomials.**
    /// Under the monomial order [`grlex`], `lead(Q·d) = lead(Q)·lead(d)`
    /// and `trail(Q·d) = trail(Q)·trail(d)`, so an exact division needs
    /// `lead(d) | lead(self)` and `trail(d) | trail(self)` as monomials.
    /// Either failing declines before a single step — which is where
    /// nearly every root argument that is not an exact quotient goes.
    ///
    /// **Then division by the leading term.** Each step takes the
    /// remainder's grlex-largest term `r`, the quotient term `t = r /
    /// lead(d)` (declining where the monomial does not divide), and
    /// subtracts `t·d` from the remainder. **The invariant, held exactly
    /// at every step, is `rest = self − q·d`**: it holds at the start
    /// (`rest = self`, `q = 0`), and a step adds `t` to `q` and
    /// subtracts `t·d` from `rest` in the exact ring — `t·lead(d)` IS the
    /// term `r` the step removed (`t`'s coefficient is `r`'s over
    /// `lead(d)`'s, exact), and the rest of `t·d` is merged in term by
    /// term. So a `rest` that reaches zero IS the statement `self = q·d`,
    /// and no product needs checking afterwards. Every arithmetic refusal
    /// answers `None`, never a truncated form.
    ///
    /// **Cost.** The remainder is held in a map ordered by [`grlex`], so a
    /// step pops its leading term in `O(log n)` and merges `|d| − 1`
    /// products in `O(|d|·log n)`: a division that runs is linear in
    /// its steps times `|d|`, and `q` is collected once and sorted at the
    /// end. Under a monomial order every product is smaller than the term
    /// it replaces, so the leading term falls at every step and each `t`
    /// is a new monomial: `q` gains one term per step, and the step cap
    /// is the budget's own term cap — a quotient past `budget.max_terms`
    /// terms is not a form the tier can hold. Measured in release:
    /// - a division the conditions decline — `geom-core`'s
    ///   `decide_4_root_quotient_rows::a_declined_division_costs_nothing_the_budget_allows`,
    ///   the non-divisible `sqrt(x³⁴/(x² − y − z − u − v))`, whose
    ///   trailing term fails — takes the whole DECISION 0.3 ms at a
    ///   4096-term budget and 0.1 ms at 65536, with zero division steps,
    ///   where a loop that rebuilds `q` and the remainder at every step
    ///   spends its whole cap on the same shape: 0.78 s at 4096 and
    ///   1.06 s at 16384;
    /// - a division that passes both conditions and runs to its end
    ///   before declining — `(xⁿ + 1)/(x − 1)`, whose remainder is the
    ///   constant 2 — takes 4001 steps in 1.3 ms at `n = 4000` and
    ///   60001 steps in 20 ms at `n = 60000` (a local timing, not a row):
    ///   linear in the steps.
    ///
    /// A refusal partway (the ring, an exponent) leaves the cost
    /// profile's thread-local note set, although no node froze. It is
    /// harmless: the caller always builds a form (the quotient's root, or
    /// the atom it would have minted), so the node is recorded as built
    /// and the note is never read — `form_in` clears it before the next
    /// `combine`.
    pub(super) fn div_exact(&self, d: &Self, budget: SymBudget) -> Option<Self> {
        self.div_exact_capped(d, budget.max_terms, &mut false)
    }

    /// **`Q` with `self = Q·d` exactly, for any non-zero `d`** — a
    /// constant divides every polynomial — capped at the work's
    /// [`gcd::Work::steps`]; the division the lowest-terms
    /// normalisation and the gcd's check run. A division stopped by the
    /// cap marks the work [exhausted](gcd::Work::exhausted): it is a
    /// budget's decline, not the algebra's.
    pub(super) fn div_exact_any(&self, d: &Self, work: &mut gcd::Work) -> Option<Self> {
        match d.as_constant() {
            Some(c) if c.is_zero() => None,
            Some(c) => self.scaled(&c.recip()?),
            None => {
                let mut capped = false;
                let q = self.div_exact_capped(d, work.steps(), &mut capped);
                if capped {
                    work.capped();
                }
                q
            }
        }
    }

    fn div_exact_capped(&self, d: &Self, cap: usize, capped: &mut bool) -> Option<Self> {
        use std::collections::BTreeMap;
        use std::collections::btree_map::Entry;

        if self.is_zero() || d.as_constant().is_some() || d.degree() > self.degree() {
            return None;
        }
        let (dm, dc) = leading(d)?;
        mono_div(&leading(self)?.0, dm)?;
        mono_div(&trailing(self)?.0, &trailing(d)?.0)?;
        let inverse = dc.recip()?;
        let mut rest: BTreeMap<GrlexKey, Rat> = self
            .terms()
            .iter()
            .map(|(m, c)| (GrlexKey(m.clone()), c.clone()))
            .collect();
        let mut q: Vec<(Mono, Rat)> = Vec::new();
        while let Some((GrlexKey(rm), rc)) = rest.pop_last() {
            if q.len() >= cap {
                *capped = true;
                return None;
            }
            #[cfg(test)]
            DIV_STEPS.set(DIV_STEPS.get() + 1);
            let tm = mono_div(&rm, dm)?;
            let tc = rc.mul(&inverse)?;
            for (m, c) in d.terms() {
                if m == dm {
                    continue;
                }
                let product = tc.mul(c)?.neg()?;
                match rest.entry(GrlexKey(mono_mul(&tm, m)?)) {
                    Entry::Occupied(mut e) => {
                        let sum = e.get().add(&product)?;
                        if sum.is_zero() {
                            e.remove();
                        } else {
                            *e.get_mut() = sum;
                        }
                    }
                    Entry::Vacant(e) => {
                        e.insert(product);
                    }
                }
            }
            q.push((tm, tc));
        }
        q.sort_by(|a, b| a.0.cmp(&b.0));
        Self::from_sorted_terms(q)
    }
}

/// The term pairs past which [`Poly::mul`] sorts its products once
/// rather than inserting each.
// work-bound: unspendable — no loop: a larger product is sorted once, to the same form
const SORTED_PRODUCT_PAIRS: usize = 1024;

/// A monomial ordered by [`grlex`] — the remainder map's key in
/// [`Poly::div_exact`], so the leading term is the map's last.
#[derive(PartialEq, Eq)]
struct GrlexKey(Mono);

impl Ord for GrlexKey {
    fn cmp(&self, other: &Self) -> Ordering {
        grlex(&self.0, &other.0)
    }
}

impl PartialOrd for GrlexKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
thread_local! {
    /// The steps [`Poly::div_exact`] took on this thread — read by the
    /// unit rows that pin a decline as taken BEFORE any step.
    static DIV_STEPS: core::cell::Cell<u64> = const { core::cell::Cell::new(0) };
}

/// **The exponent of `id` in `m`** — zero where the monomial does not
/// carry it. One home: a monomial is a sorted `(id, exponent)` vector,
/// so every rule that asks "to what power does this atom appear" would
/// otherwise spell the same `find` again ([`algebra`](super::algebra),
/// the root relation and [`signed`](super::signed) all ask).
pub(super) fn exp_of(m: &Mono, id: u128) -> u32 {
    m.iter().find(|(i, _)| *i == id).map_or(0, |(_, e)| *e)
}

/// The product of two monomials, refusing an exponent overflow.
pub(super) fn mono_mul(a: &Mono, b: &Mono) -> Option<Mono> {
    let mut out: Mono = Vec::with_capacity(a.len() + b.len());
    merge_sorted(
        a,
        b,
        |t| &t.0,
        |&(id, ea), &(_, eb)| {
            let Some(e) = ea.checked_add(eb) else {
                #[cfg(feature = "sym-profile-testing")]
                profile::note(profile::FreezeCause::Overflow);
                refused(Refusal::Ring);
                return None;
            };
            Some(Some((id, e)))
        },
        |t| *t,
        &mut out,
    )?;
    Some(out)
}

/// **The graded-lexicographic monomial order** — total degree first,
/// then the exponent at the smallest indeterminate id where the two
/// differ. The one order the tier's leading-term arithmetic runs under
/// ([`leading`], [`trailing`], [`Poly::div_exact`] and `signed`'s
/// polynomial square root): `a > b` implies `a·m > b·m`, and the empty
/// monomial is the least, which is what a division or a root
/// recurrence by leading terms needs. `Mono`'s own `Ord` — the order a
/// `Poly` STORES its terms in — is a vector comparison and is NOT a
/// monomial order, which is the hazard this one home exists for.
/// Allocation-free: one merge over the two sorted vectors.
pub(super) fn grlex(a: &Mono, b: &Mono) -> Ordering {
    let degree = |m: &Mono| m.iter().map(|&(_, e)| u64::from(e)).sum::<u64>();
    degree(a).cmp(&degree(b)).then_with(|| {
        let (mut i, mut j) = (0, 0);
        loop {
            match (a.get(i), b.get(j)) {
                (None, None) => return Ordering::Equal,
                (Some(_), None) => return Ordering::Greater,
                (None, Some(_)) => return Ordering::Less,
                (Some(&(ia, ea)), Some(&(ib, eb))) => match ia.cmp(&ib) {
                    Ordering::Equal if ea == eb => {
                        i += 1;
                        j += 1;
                    }
                    Ordering::Equal => return ea.cmp(&eb),
                    // `a` carries `ia` and `b` does not: `a` is larger.
                    Ordering::Less => return Ordering::Greater,
                    Ordering::Greater => return Ordering::Less,
                },
            }
        }
    })
}

/// **`t / r` as monomials**, where `r` divides `t`; `None` where it
/// does not (an exponent of `r` past `t`'s, or an indeterminate of `r`
/// that `t` lacks). One merge over the two sorted vectors.
pub(super) fn mono_div(t: &Mono, r: &Mono) -> Option<Mono> {
    let mut out: Mono = Vec::with_capacity(t.len());
    let mut j = 0;
    for &(id, e) in t {
        if r.get(j).is_some_and(|&(rid, _)| rid < id) {
            return None;
        }
        let re = match r.get(j) {
            Some(&(rid, re)) if rid == id => {
                j += 1;
                re
            }
            _ => 0,
        };
        if re > e {
            return None;
        }
        if e > re {
            out.push((id, e - re));
        }
    }
    (j == r.len()).then_some(out)
}

/// The LEADING term of `p` under [`grlex`] — not the last term in
/// storage order. `None` for the zero polynomial.
pub(super) fn leading(p: &Poly) -> Option<&(Mono, Rat)> {
    p.terms().iter().max_by(|a, b| grlex(&a.0, &b.0))
}

/// The TRAILING term of `p` under [`grlex`]. `None` for the zero
/// polynomial.
pub(super) fn trailing(p: &Poly) -> Option<&(Mono, Rat)> {
    p.terms().iter().min_by(|a, b| grlex(&a.0, &b.0))
}

/// One walk over two vectors sorted by `key`, in key order, appended
/// to `out`: an element whose key is on one side only goes through
/// `one`; a pair with equal keys goes through `both`, whose `None`
/// refuses the whole merge (the ring's or the exponent's refusal) and
/// whose `Some(None)` drops the pair (a sum that cancelled). The two
/// merges of this module — a polynomial sum and a monomial product —
/// are this with different `both`s.
fn merge_sorted<T, K: Ord + ?Sized>(
    a: &[T],
    b: &[T],
    key: impl Fn(&T) -> &K,
    mut both: impl FnMut(&T, &T) -> Option<Option<T>>,
    mut one: impl FnMut(&T) -> T,
    out: &mut Vec<T>,
) -> Option<()> {
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        match key(&a[i]).cmp(key(&b[j])) {
            core::cmp::Ordering::Less => {
                out.push(one(&a[i]));
                i += 1;
            }
            core::cmp::Ordering::Greater => {
                out.push(one(&b[j]));
                j += 1;
            }
            core::cmp::Ordering::Equal => {
                out.extend(both(&a[i], &b[j])?);
                i += 1;
                j += 1;
            }
        }
    }
    out.extend(a[i..].iter().map(&mut one));
    out.extend(b[j..].iter().map(&mut one));
    Some(())
}

/// **One factor of a denominator**: a non-constant polynomial, monic
/// under [`grlex`] (leading coefficient one), held with the digest it
/// is ordered by. A form's denominator is a product of these, kept as
/// the list ([`Keys`]) beside its expansion.
pub(super) type Key = Arc<Poly>;

/// **A denominator as its factors** `(digest, key, exponent)`, sorted
/// by digest, each key once, every exponent positive. The empty list
/// is the denominator one.
pub(super) type Keys = Vec<(u128, Key, u32)>;

/// **The arithmetic's context**: the session's budget, and — in the
/// walk that applies them — the algebraic atoms whose squares the
/// arithmetic knows ([`Roots`]).
#[derive(Clone, Copy)]
pub(super) struct Cx<'a> {
    pub(super) budget: SymBudget,
    pub(super) roots: Option<Roots<'a>>,
}

/// **The `sqrt` and `abs` atoms the product reduces**: `sqrt(X)² = X`
/// for every `Sqrt` atom of the table and, where `abs` is set,
/// `abs(X)² = X²` for every `Abs` atom. ERROR-DESIGN E12's identity
/// test: no form carries one of these to a power of two or more.
#[derive(Clone, Copy)]
pub(super) struct Roots<'a> {
    pub(super) atoms: &'a IndetMap<AtomInfo>,
    pub(super) abs: bool,
}

impl<'a> Cx<'a> {
    /// Every atom opaque: the plain walk's arithmetic.
    pub(super) fn plain(budget: SymBudget) -> Self {
        Self {
            budget,
            roots: None,
        }
    }

    /// The square of an algebraic atom: `X` for `sqrt(X)`, `X²` for
    /// `abs(X)`. `None` for any other indeterminate.
    fn square(&self, id: u128) -> Option<Form> {
        let roots = self.roots?;
        let info = roots.atoms.get(&id)?;
        let arg = info.args[0].as_ref()?;
        match info.op {
            SymOp::Sqrt => Some((**arg).clone()),
            SymOp::Abs if roots.abs => arg.mul(arg, *self),
            _ => None,
        }
    }

    fn is_root(&self, id: u128) -> bool {
        self.roots.is_some_and(|r| {
            r.atoms
                .get(&id)
                .is_some_and(|i| i.op == SymOp::Sqrt || (r.abs && i.op == SymOp::Abs))
        })
    }

    /// Whether `p` carries one of the context's roots to a power past
    /// one — what [`reduce_roots`] would substitute.
    fn squares_in(&self, p: &Poly) -> bool {
        self.roots.is_some()
            && p.monos()
                .flat_map(|m| m.iter())
                .any(|&(id, e)| e >= 2 && self.is_root(id))
    }
}

/// **The normal form: a quotient of two polynomials IN LOWEST TERMS**
/// over the parameter symbols, π and the atoms, with exact rational
/// coefficients and a denominator that is never the zero polynomial.
///
/// # The invariants every constructor keeps
///
/// - **The denominator is a product of keys** ([`Keys`]), each monic
///   and square-free, never multiplied out to be read: [`Form::den`] is
///   their expansion, held beside them for the readers that ask a
///   polynomial. A reciprocal MINTS keys from the old numerator — split
///   ([`gcd::squarefree`]) into square-free factors pairwise coprime
///   AMONG THEMSELVES; a product adds both operands' keys, exponents
///   added where a key is the same key; a sum takes the keys' least
///   common multiple BY KEY. **Two keys of one form may share a factor**
///   — `1/(x² − 1) · 1/(x − 1)` holds `x² − 1` and `x − 1` — because
///   nothing refines a product's keys against each other. The
///   denominator's expansion is still the product, and the form is
///   still in lowest terms and canonical (equality reads the
///   expansions); what it costs is a sum over such keys, whose
///   by-key multiple over-multiplies and leaves [`settle`] to cancel
///   the excess against the numerator.
///   No constant stands below the line: a reciprocal's scale goes into
///   the numerator.
/// - **No key divides the numerator**, and no key shares a factor with
///   it: after every operation each key is tried by exact division (the
///   fast path) and then by [`gcd::gcd`], and a key that shares a proper
///   factor is split. So `x²/x` is `x`, `0/D` is `0`, and `N/(r·N)` is
///   the constant `1/r`. Where a gcd declines on its work bound the
///   form keeps the factor — a cancellation missed, a larger form, never
///   a wrong one.
/// - **In the walk that knows the roots** ([`Cx::roots`]) no `sqrt` or
///   `abs` atom appears to a power past one: in a numerator the product
///   reduces it as it is formed (`sqrt(X)² → X`) — unless the reduced
///   product is past the budget, where the power is HELD as the retry
///   ladder's kept atom would hold it, rather than the node frozen —
///   and below the line a
///   root is a key of its own ([`mint`] splits it out) whose square is
///   `X`'s quotient turned over. That is what reaches a nested root:
///   `|ê| = sqrt(ê·ê)` keys the constant one, because `ê·ê`'s inner
///   roots have already cancelled. A denominator is not made root-free:
///   `1/|t|` stays `1/|t|`, which is the shape rule F's sign reads and
///   rule G's split are written against.
///
/// # Why the zero test stays a theorem
///
/// The form is zero **iff its NUMERATOR is the zero polynomial**. As a
/// rational function that is exactly zero; as a real number at the box's
/// actual parameter point it is `p(x)/q(x) = 0` PROVIDED `q(x) ≠ 0`, and
/// clause 1 of [`crate::predicate::Decide::sign_within`]'s test already
/// guarantees that: a division by an enclosure containing zero is undefined
/// there, so the interval decoration drops to `Trv`, `Trv` propagates, and
/// `certified_bracket()` refuses the margin before the identity test is
/// ever asked. The clause was there for `sqrt(-1)`; it covers `1/0` by the
/// same sentence. A cancelled factor is one of those denominators, so
/// dividing it out is an equality wherever the expression has a value;
/// `sqrt(X)² = X` holds wherever the atom has a real value, which is the
/// same clause.
///
/// **A denominator has FOUR sources and the argument covers all four**
/// — it is NOT "only what the value channel divided by":
///
/// - **(i) the numerators of the reciprocals above the form** (each quotient's denominator).
///   [`Form::recip`] mints them below the line, split into square-free
///   factors, so every key that enters this way is a FACTOR of a real
///   the value channel actually DIVIDED by — zero wherever that factor
///   is, so the divisor is too — and clause 1 has refused any box where
///   one vanishes.
/// - **(ii) rule D's closed-form denominators.** `trig`'s
///   `build_closed_forms` manufactures `Dx·S` and, per halving,
///   `2·Dx·S·c₂`, factors nothing divided by. `S = sqrt(1 + X²) ≥ 1` for
///   every real `X`, and each `c₂` is `cos(φ/2ʲ)` for `φ = atan X ∈
///   (−π/2, π/2)` and `j ≥ 1`, so `c₂ > cos(π/4)`: facts about the
///   FUNCTIONS, not about any value, and `trig::fold` never runs a
///   zeroth halving. An arcsine's `sqrt(1 − X²)`, which is zero at
///   `X = ±1`, stands in numerators alone, and its halves are
///   `cos(φ/2ʲ) ≥ cos(π/4)`, ends included. A direction's
///   `sqrt(X² + Y²)` is minted only where its argument is positive by
///   its form, and no fraction of its angle is folded.
/// - **(iii) the root relation's denominators.** `sqrt(X)² → X` puts
///   `X`'s denominator under the result, and a root key `s` below the
///   line squared is `X` turned over: a denominator already in the DAG
///   or the atom's own argument, zero only where `s` is.
/// - **(iv) rule G's split denominators** (`root`'s canonical form):
///   the `sqrt(D')` atom, the `|R|` atom (`R² = D'`) or the exact
///   rational root that `sqrt(N/D) = sqrt(N)/sqrt(D)` leaves below, for
///   `D'` the primitive part of a `D` the split proved positive — zero
///   iff `D` is, so again a root of something already covered.
///
/// On a box clause 1 admits, then, a cancelled factor is non-zero at
/// every point and the two forms denote the same real function, which is
/// what the theorem needs.
#[derive(Clone, Debug)]
pub(super) struct Form {
    pub(super) num: Poly,
    /// The expansion of [`Form::keys`]: monic, one where there are none.
    pub(super) den: Poly,
    pub(super) keys: Keys,
    /// **This form is not a rational function of the parameters** — it
    /// was built through a division by the ZERO polynomial, so it has
    /// no value anywhere and nothing derived from it may be declared
    /// identically zero.
    ///
    /// Why a poison and not a freeze (the reviewer's row
    /// `atan(1/(x-x)) - atan(1/(x-x))`). Freezing turns an
    /// unrepresentable subexpression into an INDETERMINATE keyed by its
    /// node id, and two occurrences of one node share that id — so the
    /// two `atan`s would be one unknown `u`, `u - u` would be the zero
    /// polynomial, and the tier would answer `Zero` for an expression
    /// with no real value. Freezing is the right answer for something
    /// the form cannot REPRESENT; it is the wrong answer for something
    /// that does not EXIST. Poison propagates through every combinator
    /// and makes [`Form::is_zero`] false, so the theorem's clause 2
    /// cannot be satisfied through it.
    ///
    /// This is the form-side half of clause 1. The value-side half
    /// (`MarginKind::Invalid` from the numeric channel) catches a
    /// domain violation the SCALAR can see — an uncertified interval,
    /// a NaN. It cannot see this one: at `f64` the whole expression
    /// evaluates to a finite `0.0`, because `1/0` is `+inf`,
    /// `atan(+inf)` is `pi/2`, and the difference is an honest zero.
    /// The two halves catch different things and both are needed.
    pub(super) poisoned: bool,
}

/// Two forms are equal when they are the same quotient: the keys are
/// how the denominator is held, not part of what it is.
impl PartialEq for Form {
    fn eq(&self, other: &Self) -> bool {
        let Self {
            num,
            den,
            keys: _,
            poisoned,
        } = self;
        poisoned == &other.poisoned && num == &other.num && den == &other.den
    }
}

impl Eq for Form {}

/// The key list's expansion.
fn expand(keys: &Keys, budget: SymBudget) -> Option<Poly> {
    let mut out = Poly::one();
    for (_, k, e) in keys {
        for _ in 0..*e {
            out = out.mul(k, budget)?;
        }
    }
    Some(out)
}

/// `b`'s exponents added into `a`'s, `times` over.
fn add_keys(a: &mut Keys, b: &Keys, times: u32) {
    for (d, k, e) in b {
        let e = e * times;
        match a.binary_search_by(|t| t.0.cmp(d)) {
            Ok(i) => a[i].2 += e,
            Err(i) => a.insert(i, (*d, Arc::clone(k), e)),
        }
    }
}

/// The work one gcd, one square-free split or one exact division may
/// spend under `budget`.
fn gcd_work(budget: SymBudget) -> gcd::Work {
    gcd::Work::new(budget.max_work())
}

/// Notes [`fell_short`] where `work` ran out: the decline it caused is
/// the budget's.
fn report(work: &gcd::Work) {
    if work.exhausted() {
        fell_short();
    }
}

/// `num / k` exactly, or `None`, under one division's work.
fn divide_out(num: &Poly, k: &Poly, cx: Cx) -> Option<Poly> {
    let mut work = gcd_work(cx.budget);
    let q = num.div_exact_any(k, &mut work);
    report(&work);
    q
}

impl Form {
    /// The one place a form with a value is assembled: `den` is the
    /// expansion of `keys`. Every key is a monic, non-constant
    /// polynomial ([`Key`]) to a positive power ([`Keys`]), so a constant
    /// `den` is the empty product, one.
    fn held(num: Poly, keys: Keys, budget: SymBudget) -> Option<Self> {
        let den = expand(&keys, budget)?;
        debug_assert!(
            den.as_constant().is_none_or(|c| c == Rat::one()),
            "a constant stands below the line"
        );
        Some(Self {
            num,
            den,
            keys,
            poisoned: false,
        })
    }

    pub(super) fn poly(num: Poly) -> Self {
        Self {
            num,
            den: Poly::one(),
            keys: Keys::new(),
            poisoned: false,
        }
    }

    /// **`num / den`** in lowest terms: `num` times the reciprocal of
    /// `den` ([`Form::recip`]), POISON where `den` is the zero
    /// polynomial. `None` where the ring or the budget refuses, for the
    /// caller to freeze.
    pub(super) fn quotient(num: Poly, den: Poly, cx: Cx) -> Option<Self> {
        Self::poly(num).mul(&Self::poly(den).recip(cx)?, cx)
    }

    pub(super) fn zero() -> Self {
        Self::poly(Poly::zero())
    }

    /// The form of an expression with no value: see [`Form::poisoned`].
    /// Its numerator is deliberately the ONE polynomial, so that a
    /// reader who ignores the flag still never reads it as a zero.
    pub(super) fn poison() -> Self {
        Self {
            num: Poly::one(),
            den: Poly::one(),
            keys: Keys::new(),
            poisoned: true,
        }
    }

    /// Whether either operand is poison — the propagation rule, in one
    /// place so no combinator can forget it.
    pub(super) fn tainted(&self, other: &Self) -> bool {
        self.poisoned || other.poisoned
    }

    pub(super) fn is_zero(&self) -> bool {
        !self.poisoned && self.num.is_zero()
    }

    /// The sum over the keys' least common multiple, its numerator
    /// reduced by the root relations: a root atom below the line is a
    /// key of its own, so a cofactor can carry it, and `1/s + s` is
    /// `(1 + s²)/s` before the relation takes `s²` to `X`.
    pub(super) fn add(&self, other: &Self, cx: Cx) -> Option<Self> {
        if self.tainted(other) {
            return Some(Self::poison());
        }
        if self.is_zero() {
            return Some(other.clone());
        }
        if other.is_zero() {
            return Some(self.clone());
        }
        if self.keys == other.keys {
            let num = self.num.add(&other.num)?;
            return settle(num, self.keys.clone(), cx);
        }
        let mut lcm = self.keys.clone();
        for (d, k, e) in &other.keys {
            match lcm.binary_search_by(|t| t.0.cmp(d)) {
                Ok(i) => lcm[i].2 = lcm[i].2.max(*e),
                Err(i) => lcm.insert(i, (*d, Arc::clone(k), *e)),
            }
        }
        let cofactor = |keys: &Keys| -> Keys {
            lcm.iter()
                .filter_map(|(d, k, e)| {
                    let have = keys
                        .binary_search_by(|t| t.0.cmp(d))
                        .map_or(0, |i| keys[i].2);
                    (*e > have).then(|| (*d, Arc::clone(k), e - have))
                })
                .collect()
        };
        let ma = expand(&cofactor(&self.keys), cx.budget)?;
        let mb = expand(&cofactor(&other.keys), cx.budget)?;
        let num = self
            .num
            .mul(&ma, cx.budget)?
            .add(&other.num.mul(&mb, cx.budget)?)?;
        if !cx.squares_in(&num) {
            return settle(num, lcm, cx);
        }
        reduce_and_settle(num, lcm, cx, |num, keys| {
            settle(num, keys, Cx { roots: None, ..cx })
        })
    }

    pub(super) fn neg(&self) -> Option<Self> {
        if self.poisoned {
            return Some(Self::poison());
        }
        Some(Self {
            num: self.num.neg()?,
            den: self.den.clone(),
            keys: self.keys.clone(),
            poisoned: false,
        })
    }

    /// The product: numerators multiplied and reduced by the root
    /// relations, exponents of the keys added.
    pub(super) fn mul(&self, other: &Self, cx: Cx) -> Option<Self> {
        if self.tainted(other) {
            return Some(Self::poison());
        }
        if self.is_zero() || other.is_zero() {
            return Some(Self::zero());
        }
        let rooted = |f: &Self| f.keys.iter().any(|(_, k, _)| root_key(k, cx).is_some());
        if !rooted(self) && !rooted(other) {
            return self.mul_crossed(other, cx);
        }
        let mut keys = self.keys.clone();
        add_keys(&mut keys, &other.keys, 1);
        let num = self.num.mul(&other.num, cx.budget)?;
        reduce_and_settle(num, keys, cx, |num, keys| {
            settle(num, keys, Cx { roots: None, ..cx })
        })
    }

    /// **The product of two forms with no root key below either
    /// line**, cancelled across (Henrici): a key of one operand is
    /// coprime to that operand's own numerator, so it can share a
    /// factor only with the other's — two smaller gcds than the
    /// product's against every key. A product the root relations then
    /// change is settled whole again, its new numerator against every
    /// key; one they leave alone is assembled as built.
    ///
    /// **The same form as settling the whole product only while every
    /// gcd answers and both operands are in lowest terms.** An operand
    /// a declined gcd left holding a factor is not re-settled against
    /// its own keys here, where the whole product's settle would try it
    /// again; and at the work bound the two smaller gcds can answer
    /// where the whole product's would decline, so the crossed form is
    /// then the more reduced. Both are exact: neither is a wrong form.
    fn mul_crossed(&self, other: &Self, cx: Cx) -> Option<Self> {
        let (an, bk) = settle_parts(self.num.clone(), other.keys.clone(), cx)?;
        let (bn, ak) = settle_parts(other.num.clone(), self.keys.clone(), cx)?;
        let mut keys = ak;
        add_keys(&mut keys, &bk, 1);
        let num = an.mul(&bn, cx.budget)?;
        if !cx.squares_in(&num) {
            return Self::held(num, keys, cx.budget);
        }
        reduce_and_settle(num, keys, cx, |num, keys| Self::held(num, keys, cx.budget))
    }

    /// The form with every `sqrt`/`abs` square the context knows
    /// reduced — the identity for a form built by the arithmetic, and
    /// the normalisation of one a rule assembled from polynomials.
    pub(super) fn reduced(&self, cx: Cx) -> Option<Self> {
        if self.poisoned || cx.roots.is_none() {
            return Some(self.clone());
        }
        if !cx.squares_in(&self.num) && !cx.squares_in(&self.den) {
            return Some(self.clone());
        }
        Self::poly(self.num.clone()).mul(&Self::poly(self.den.clone()).recip(cx)?, cx)
    }

    /// **The reciprocal**: the old denominator over the old numerator,
    /// whose scale goes above the line and whose polynomial is minted
    /// into keys ([`mint`]). POISON when the numerator is identically
    /// zero, which is not a rational function and has no value at any
    /// point.
    pub(super) fn recip(&self, cx: Cx) -> Option<Self> {
        if self.poisoned || self.num.is_zero() {
            return Some(Self::poison());
        }
        let (scale, keys) = mint(&self.num, cx)?;
        settle(self.den.scaled(&scale.recip()?)?, keys, cx)
    }

    /// The form's canonical digest — the key an opaque atom is minted
    /// under, so two atoms with equal-form arguments are one
    /// indeterminate. The poison flag is part of it, so an atom over a
    /// poisoned argument is never keyed as one over a clean argument;
    /// the atom itself is poisoned too, which is the load-bearing half.
    pub(super) fn digest(&self) -> u128 {
        Hash128::new()
            .word(0x464f_524d_5f4e_4652)
            .word(u64::from(self.poisoned))
            .wide(self.num.digest())
            .wide(self.den.digest())
            .finish()
    }
}

/// **A new denominator's keys**: `p = scale · Π keyᵢ^eᵢ`. The
/// monomial every term carries is split into one key per indeterminate
/// (so a root atom below the line is a key of its own, which the root
/// relation reads), and the rest into square-free, pairwise-coprime
/// keys ([`gcd::squarefree`]) where the split runs, one monic key where
/// it declines.
fn mint(p: &Poly, cx: Cx) -> Option<(Rat, Keys)> {
    if let Some(c) = p.as_constant() {
        return Some((c, Keys::new()));
    }
    let (scale, m) = gcd::monic(p)?;
    let g = content(&m);
    let m = divide(&m, &g)?;
    let mut keys = Keys::new();
    for &(id, e) in &g {
        let k = Poly::indet(id);
        add_keys(&mut keys, &vec![(k.digest(), Arc::new(k), e)], 1);
    }
    if m.as_constant().is_none() {
        let mut work = gcd_work(cx.budget);
        let pieces = gcd::squarefree(&m, &mut work);
        report(&work);
        let pieces = pieces.unwrap_or_else(|| vec![(m, 1)]);
        for (k, e) in pieces {
            add_keys(&mut keys, &vec![(k.digest(), Arc::new(k), e)], 1);
        }
    }
    Some((scale, keys))
}

/// The root atom a key IS, where it is one: a single indeterminate the
/// context knows the square of.
fn root_key(k: &Poly, cx: Cx) -> Option<u128> {
    match k.terms() {
        [(m, _)] => match m.as_slice() {
            [(id, 1)] if cx.is_root(*id) => Some(*id),
            _ => None,
        },
        _ => None,
    }
}

/// **A root atom below the line**, `s^e` for `s² = X`: `1/s^e =
/// X.den^h / (s^(e%2) · X.num^h)` with `h = e/2`, and then `N/s =
/// (N/X.num)·s·X.den` wherever `X.num` divides `N`. Answers the new
/// numerator, the exponent of `s` left, and the keys brought below.
fn settle_root(num: Poly, s: &Key, e: u32, x: &Form, cx: Cx) -> Option<(Poly, u32, Keys)> {
    let mut below = Keys::new();
    let mut num = num;
    let h = e / 2;
    if h > 0 {
        let (scale, more) = mint(&x.num, cx)?;
        let inv = scale.recip()?;
        for _ in 0..h {
            num = num.mul(&x.den, cx.budget)?.scaled(&inv)?;
        }
        let (up, extra) = reduce_roots(num, cx)?;
        num = up;
        add_keys(&mut below, &more, h);
        add_keys(&mut below, &extra, 1);
    }
    let mut e = e % 2;
    if e == 1
        && x.num.as_constant().is_none()
        && let Some(q) = divide_out(&num, &x.num, cx)
    {
        let (up, extra) = reduce_roots(q.mul(s, cx.budget)?.mul(&x.den, cx.budget)?, cx)?;
        num = up;
        add_keys(&mut below, &extra, 1);
        e = 0;
    }
    Some((num, e, below))
}

/// **Lowest terms**: every key tried against the numerator — exact
/// division first, then the gcd, which splits a key that shares a
/// proper factor — and the form assembled. `0/D` is `0`.
fn settle(num: Poly, keys: Keys, cx: Cx) -> Option<Form> {
    if num.is_zero() {
        return Some(Form::zero());
    }
    let (num, out) = settle_parts(num, keys, cx)?;
    Form::held(num, out, cx.budget)
}

/// **A numerator over keys with the root relations applied**, then in
/// lowest terms — or, where the reduction is refused on the budget or
/// its form is past it, `hold(num, keys)`: the atom's power kept as
/// the retry ladder's kept atom would keep it, which is never a wrong
/// form, where freezing the node would lose what the held power meets.
/// A hold the budget caused is noted ([`fell_short`]).
fn reduce_and_settle(
    num: Poly,
    keys: Keys,
    cx: Cx,
    hold: impl FnOnce(Poly, Keys) -> Option<Form>,
) -> Option<Form> {
    let before = REFUSED.take();
    let reduced = reduce_roots(num.clone(), cx).and_then(|(up, more)| {
        let mut all = keys.clone();
        add_keys(&mut all, &more, 1);
        settle(up, all, cx)
    });
    let why = REFUSED.get();
    if why.is_none() {
        REFUSED.set(before);
    }
    match reduced {
        Some(f) if within(cx.budget, &f) => Some(f),
        reduced => {
            if reduced.is_some() || why == Some(Refusal::Budget) {
                fell_short();
            }
            hold(num, keys)
        }
    }
}

/// [`settle`]'s work: the numerator divided down and the keys left,
/// before the denominator is expanded.
fn settle_parts(mut num: Poly, keys: Keys, cx: Cx) -> Option<(Poly, Keys)> {
    let mut out = Keys::new();
    let mut todo: Vec<(Key, u32)> = keys.into_iter().map(|(_, k, e)| (k, e)).collect();
    // The numerator's indeterminates, a superset of them as it is
    // divided down: a key that shares none shares no factor.
    let mut vars = indets(&num);
    while let Some((k, mut e)) = todo.pop() {
        if root_key(&k, cx).is_none() && !indets(&k).iter().any(|v| vars.binary_search(v).is_ok()) {
            add_keys(&mut out, &vec![(k.digest(), k, e)], 1);
            continue;
        }
        if let Some(s) = root_key(&k, cx) {
            // The atom above the line cancels first: `N·s / s = N`.
            while e > 0 {
                match divide_out(&num, &k, cx) {
                    Some(q) => {
                        num = q;
                        e -= 1;
                    }
                    None => break,
                }
            }
            if e == 0 {
                continue;
            }
            let x = cx.square(s)?;
            if x.poisoned || x.num.is_zero() {
                return None;
            }
            let (up, left, below) = settle_root(num, &k, e, &x, cx)?;
            num = up;
            vars = indets(&num);
            todo.extend(below.into_iter().map(|(_, k2, e2)| (k2, e2)));
            if left > 0 {
                add_keys(&mut out, &vec![(k.digest(), k, left)], 1);
            }
            continue;
        }
        while e > 0 {
            match divide_out(&num, &k, cx) {
                Some(q) => {
                    num = q;
                    e -= 1;
                }
                None => break,
            }
        }
        if e == 0 {
            continue;
        }
        // A key of total degree one is irreducible, so a division that
        // failed is its gcd's answer too.
        if k.monos()
            .all(|m| m.iter().map(|&(_, x)| x).sum::<u32>() <= 1)
        {
            add_keys(&mut out, &vec![(k.digest(), k, e)], 1);
            continue;
        }
        match settle_gcd(&num, &k, cx.budget) {
            Some(g) if g.as_constant().is_none() => {
                let rest = divide_out(&k, &g, cx)?;
                let (_, rest) = gcd::monic(&rest)?;
                todo.push((Arc::new(g), e));
                if rest.as_constant().is_none() {
                    todo.push((Arc::new(rest), e));
                }
            }
            _ => add_keys(&mut out, &vec![(k.digest(), k, e)], 1),
        }
    }
    // Two keys of one root met only in `out`: settle again.
    if out
        .iter()
        .any(|(_, k, e)| *e >= 2 && root_key(k, cx).is_some())
    {
        return settle_parts(num, out, cx);
    }
    rationalize_constants(num, out, cx)
}

/// **A constant root binomial below the line taken above it**: a key
/// `a·s + b·t` (or `a·s + b`) whose terms are each a `sqrt`/`abs` atom
/// of a CONSTANT argument, or a rational, is a non-zero algebraic
/// NUMBER, and `(a·s + b·t)(a·s − b·t) = a²·S − b²·T` is rational. So
/// `N/(a·s + b·t)^e = N·(a·s − b·t)^e / (a²·S − b²·T)^e`, the numerator
/// reduced by the root relation. Left below the line such a key makes
/// every sum over it carry the binomial's coefficients through a common
/// denominator, which the ring refuses past its bound where the forms
/// it would cancel against are rational (two of the literal D-tab's
/// mapped-source margins froze so). A key over a parameter is never
/// touched: a denominator is not made root-free in general ([`Form`]).
/// The factor multiplied in is a non-zero constant, so no new zero
/// source enters the form.
fn rationalize_constants(mut num: Poly, keys: Keys, cx: Cx) -> Option<(Poly, Keys)> {
    if cx.roots.is_none() {
        return Some((num, keys));
    }
    let constant_root = |id: u128| {
        cx.is_root(id)
            && cx
                .square(id)
                .is_some_and(|x| !x.poisoned && x.keys.is_empty() && x.num.as_constant().is_some())
    };
    let binomial = |k: &Poly| -> Option<Poly> {
        let [(m1, c1), (m2, c2)] = k.terms() else {
            return None;
        };
        let rooty = |m: &Mono| match m.as_slice() {
            [] => Some(false),
            [(id, 1)] if constant_root(*id) => Some(true),
            _ => None,
        };
        let (r1, r2) = (rooty(m1)?, rooty(m2)?);
        if !r1 && !r2 {
            return None;
        }
        // The conjugate: the second root term's sign flipped.
        let flip_second = r2;
        let mut conj = Poly::zero();
        conj.insert(m1.clone(), if flip_second { c1.clone() } else { c1.neg()? })?;
        conj.insert(m2.clone(), if flip_second { c2.neg()? } else { c2.clone() })?;
        Some(conj)
    };
    let mut out = Keys::new();
    let mut changed = false;
    for (d, k, e) in keys {
        let Some(conj) = binomial(&k) else {
            out.push((d, k, e));
            continue;
        };
        let (norm, extra) = reduce_roots(k.mul(&conj, cx.budget)?, cx)?;
        let Some(r) = norm
            .as_constant()
            .filter(|r| !r.is_zero() && extra.is_empty())
        else {
            out.push((d, k, e));
            continue;
        };
        let inv = r.recip()?;
        for _ in 0..e {
            num = num.mul(&conj, cx.budget)?.scaled(&inv)?;
        }
        changed = true;
    }
    if !changed {
        return Some((num, out));
    }
    let (num, extra) = reduce_roots(num, cx)?;
    add_keys(&mut out, &extra, 1);
    Some((num, out))
}

/// [`settle_gcd`]'s key: the two inputs' digests, the work bound and
/// the ring's coefficient bound — every input the answer reads.
type GcdKey = (u128, u128, usize, u64);

/// One remembered gcd ([`settle_gcd`]).
#[derive(Clone)]
struct SettledGcd {
    /// The gcd, or that none was found.
    g: Option<Poly>,
    /// What finding it came to.
    since: Since,
}

std::thread_local! {
    /// [`settle_gcd`]'s answers on this thread, each with whether the
    /// work ran out computing it.
    static SETTLE_GCDS: core::cell::RefCell<std::collections::HashMap<GcdKey, SettledGcd>> =
        core::cell::RefCell::default();
}

/// The entries [`SETTLE_GCDS`] holds before it is emptied.
// work-bound: unspendable — no loop: the size of a memo, past which the same gcd is taken again
const SETTLE_GCDS_CAP: usize = 1 << 14;

/// **[`gcd::gcd`] of a numerator and a key, remembered.** The gcd reads
/// the two polynomials, the work it may spend and the ring's
/// coefficient bound (its lift and its checking division,
/// [`gcd`]'s docs) and nothing else, so those four are the key; a
/// retry attempt at a wider ring is its own entry. A proof asks the
/// same pair again and again: the door's rows rebuild the same nodes,
/// and a sum's keys meet the same numerators — on the corpus's `die`,
/// 5016 of 9041 asks repeated a pair already asked (`sym/lowterms`, the
/// door's profile). The digests are the canonical ones an atom is keyed
/// by. It is kept on the thread, where it was measured; on the session
/// it would need the same key, since a retry attempt runs inside one
/// session at its own ring. An entry keeps whether its gcd ran out of
/// work, and a hit reports that again ([`fell_short`]).
fn settle_gcd(num: &Poly, k: &Poly, budget: SymBudget) -> Option<Poly> {
    let key = (
        num.digest(),
        k.digest(),
        budget.max_work(),
        if super::mutant(12) { 0 } else { super::rational::coeff_bound() },
    );
    let SettledGcd { g, since } = match SETTLE_GCDS.with(|m| m.borrow().get(&key).cloned()) {
        Some(hit) => hit,
        None => {
            let mut work = gcd_work(budget);
            let before = Mark::now();
            let g = gcd::gcd(num, k, &mut work);
            // A gcd found is the gcd at every bound: what the bound
            // stopped on the way to it cost nothing.
            let Since { lost, spent } = before.since();
            let stopped = g.is_none() && lost.stopped;
            // Read before the count is put back, which a hit notes again.
            let half_done = spent_out();
            NOTED.set(before);
            let short = work.exhausted();
            let entry = SettledGcd {
                g,
                since: Since {
                    lost: Lost { short, stopped },
                    spent,
                },
            };
            if half_done && !super::mutant(7) {
                entry.since.note();
                return None;
            }
            SETTLE_GCDS.with(|m| {
                let mut m = m.borrow_mut();
                if m.len() >= SETTLE_GCDS_CAP {
                    m.clear();
                }
                m.insert(key, entry.clone());
            });
            entry
        }
    };
    since.note();
    g
}

/// The indeterminates `p` carries, sorted and distinct.
fn indets(p: &Poly) -> Vec<u128> {
    gcd::variables([p])
}

/// **The root relations applied to a numerator**: every `sqrt`/`abs`
/// atom the context knows, to a power past one, replaced by its square
/// — `s^e → X^(e/2)·s^(e%2)` — over one common denominator, until none
/// is left. Terminates because an atom's argument was built before the
/// atom, so a substitution trades a square for squares of strictly
/// older atoms. Answers the reduced numerator and the keys of the
/// denominators the squares brought in.
///
/// **Its refusals are its own**, not those of a substitution term by
/// term: it forms each power's factor `X.num^k · X.den^(h−k)`, refuses
/// a pass BEFORE it is built whose term pairs — each numerator term
/// against its factor's terms — pass [`SymBudget::max_work`], as a
/// product is refused ([`Poly::mul`]), however few monomials they
/// would collapse to, and reads the degree once per pass. So it can
/// refuse where a term-by-term sum would not (a large factor, or pairs
/// past the bound whose monomials fall inside it) and build where it
/// would refuse on degree midway; where both build, the form is the
/// same.
fn reduce_roots(mut num: Poly, cx: Cx) -> Option<(Poly, Keys)> {
    let mut keys = Keys::new();
    if cx.roots.is_none() {
        return Some((num, keys));
    }
    loop {
        let Some(id) = num
            .monos()
            .flat_map(|m| m.iter())
            .find(|&&(id, e)| e >= 2 && cx.is_root(id))
            .map(|&(id, _)| id)
        else {
            return Some((num, keys));
        };
        let x = cx.square(id)?;
        if x.poisoned {
            return None;
        }
        let h = num.monos().map(|m| exp_of(m, id) / 2).max().unwrap_or(0);
        let mut nums = vec![Poly::one()];
        let mut dens = vec![Poly::one()];
        for _ in 0..h {
            nums.push(nums.last()?.mul(&x.num, cx.budget)?);
            dens.push(dens.last()?.mul(&x.den, cx.budget)?);
        }
        // `X.num^k · X.den^(h−k)`, once per `k`, and the terms summed in
        // one ordered map: re-merging a growing sum once per term was
        // quadratic in the numerator (the door's profile, `sym/lowterms`).
        let factors: Vec<Poly> = (0..=h as usize)
            .map(|k| nums[k].mul(&dens[h as usize - k], cx.budget))
            .collect::<Option<_>>()?;
        let factor_of = |mono: &Mono| &factors[(exp_of(mono, id) / 2) as usize];
        let pairs = num
            .monos()
            .try_fold(0usize, |n, m| n.checked_add(factor_of(m).terms.len()));
        if pairs.is_none_or(|p| p > cx.budget.max_work()) {
            #[cfg(feature = "sym-profile-testing")]
            profile::note(profile::FreezeCause::Terms);
            refused(Refusal::Budget);
            return None;
        }
        let mut acc: std::collections::BTreeMap<Mono, Rat> = std::collections::BTreeMap::new();
        for (mono, coeff) in num.terms() {
            let e = exp_of(mono, id);
            let rest: Mono = mono
                .iter()
                .filter(|(i, _)| *i != id || e % 2 == 1)
                .map(|&(i, ex)| if i == id { (i, 1) } else { (i, ex) })
                .collect();
            for (m, c) in factor_of(mono).terms() {
                let c = coeff.mul(c)?;
                match acc.entry(mono_mul(&rest, m)?) {
                    std::collections::btree_map::Entry::Occupied(mut o) => {
                        let sum = o.get().add(&c)?;
                        *o.get_mut() = sum;
                    }
                    std::collections::btree_map::Entry::Vacant(v) => {
                        v.insert(c);
                    }
                }
            }
        }
        let acc = Poly::from_sorted_terms(acc.into_iter().filter(|(_, c)| !c.is_zero()).collect())?;
        if acc.degree() > cx.budget.max_degree {
            refused(Refusal::Budget);
            return None;
        }
        num = acc;
        add_keys(&mut keys, &x.keys, h);
    }
}

/// **The monomial in both `a` and `b`** — per indeterminate, the
/// smaller exponent, and nothing where either lacks it.
fn shared(a: &Mono, b: &Mono) -> Mono {
    a.iter()
        .filter_map(|&(id, e)| {
            let k = e.min(exp_of(b, id));
            (k > 0).then_some((id, k))
        })
        .collect()
}

/// The monomial every term of `p` is divisible by — the same
/// min-exponent merge as [`shared`], folded over the terms. The empty
/// monomial for the zero polynomial and wherever the terms share no
/// indeterminate.
///
/// The decision read ([`super::signed`]) divides it out of a decision's
/// halves to read a sign through the positive factors dressing it.
pub(super) fn content(p: &Poly) -> Mono {
    let mut it = p.monos();
    let Some(first) = it.next() else {
        return Mono::new();
    };
    let mut g: Mono = first.clone();
    for m in it {
        if g.is_empty() {
            break;
        }
        g = shared(&g, m);
    }
    g
}

/// `p` with every term divided by `g`, or `None` where `g` does not
/// divide one — the caller's invariant is that it does (`g` is the
/// shared content of both halves), and refusing rather than dropping
/// an indeterminate costs one comparison and keeps a future caller
/// from getting a silently wrong polynomial.
///
/// **The result is re-sorted, not re-used in place.** Dividing does NOT
/// preserve the monomial order — `[(1,1),(2,1)] < [(1,2)]`, but after
/// dividing by `[(1,1)]` the first is `[(2,1)]` and the second
/// `[(1,1)]`, and the order has flipped — so the terms are collected
/// and sorted ONCE, which is `n log n` against the `n` binary-searched
/// inserts (each an `O(n)` memmove) the first spelling cost.
pub(super) fn divide(p: &Poly, g: &Mono) -> Option<Poly> {
    if g.is_empty() {
        return Some(p.clone());
    }
    let mut terms: Vec<(Mono, Rat)> = Vec::with_capacity(p.terms().len());
    for (m, c) in p.terms() {
        terms.push((mono_div(m, g)?, c.clone()));
    }
    terms.sort_by(|(a, _), (b, _)| a.cmp(b));
    Poly::from_sorted_terms(terms)
}

/// **What refused a form**, noted at each site that refuses one, so the
/// walk (`form_in`) can tell a node frozen on the session's budget from
/// one frozen on the ring's guards. The last refusal before the walk
/// reads it is the one that froze the node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    /// A term or degree bound of the session's budget
    /// ([`SymBudget`]).
    Budget,
    /// The ring's guards: a coefficient past its bound, an exponent
    /// overflow, a zero divisor, a non-finite literal.
    Ring,
}

std::thread_local! {
    static REFUSED: Cell<Option<Refusal>> = const { Cell::new(None) };
}

/// Notes that `why` refused a form.
pub(super) fn refused(why: Refusal) {
    REFUSED.set(Some(why));
}

/// The last refusal noted since the last read, cleared.
pub(super) fn take_refusal() -> Option<Refusal> {
    REFUSED.take()
}

/// **What a stretch of the algebra gave up on its way**, without the form
/// it answered saying so. Counted on the thread as it happens
/// ([`fell_short`], [`ring_stopped`]) and read over a stretch by [`Mark`]. A
/// memo keeps it beside its answer and notes it again on a hit
/// ([`Since::note`]), and the walk carries it to every node built over it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Lost {
    /// The session's budget cost a form something ([`fell_short`]): a
    /// larger budget might prove more.
    pub(super) short: bool,
    /// The ring's coefficient bound stopped an operation
    /// ([`ring_stopped`]): work without it is the same work at every wider
    /// bound under the same budget.
    pub(super) stopped: bool,
}

impl Lost {
    /// What either gave up.
    pub(super) fn or(self, other: Self) -> Self {
        Self {
            short: self.short || other.short,
            stopped: self.stopped || other.stopped,
        }
    }
}

/// **What a stretch came to**: what it gave up, and what it cost at a wider
/// ring ([`spend`]). A memo's answer comes to what the work it stands for
/// came to, so neither turns on whether some earlier ask, on this thread or
/// in this session, has filled the memo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Since {
    pub(super) lost: Lost,
    pub(super) spent: u64,
}

impl Since {
    /// Notes it again, as the work it was read over noted it.
    pub(super) fn note(self) {
        if self.lost.short {
            fell_short();
        }
        if self.lost.stopped {
            ring_stopped();
        }
        spend(self.spent);
    }
}

/// What was noted on this thread up to a moment: the start of a stretch that
/// [`Mark::since`] reads the end of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Mark {
    short: u64,
    stopped: u64,
    spent: u64,
}

std::thread_local! {
    static NOTED: Cell<Mark> = const {
        Cell::new(Mark {
            short: 0,
            stopped: 0,
            spent: 0,
        })
    };
}

impl Mark {
    pub(super) fn now() -> Self {
        NOTED.get()
    }

    /// What the stretch since came to.
    pub(super) fn since(self) -> Since {
        let now = Self::now();
        Since {
            lost: Lost {
                short: now.short != self.short,
                stopped: now.stopped != self.stopped,
            },
            spent: now.spent.wrapping_sub(self.spent),
        }
    }

    /// What was given up since.
    pub(super) fn lost(self) -> Lost {
        self.since().lost
    }
}

std::thread_local! {
    /// The count of [`Mark::spent`] past which the open [`Allowance`] is out.
    static ALLOWED: Cell<u64> = const { Cell::new(u64::MAX) };
}

/// **The work one ask may come to at a wider ring**, open while this lives.
/// Past it no coefficient that costs is made ([`spent_out`]), so whatever was
/// being built is half done: its caller answers nothing with it, and no memo
/// keeps it.
pub(super) struct Allowance(u64);

impl Allowance {
    /// Allows `units` more from now.
    pub(super) fn of(units: u64) -> Self {
        Self(ALLOWED.replace(Mark::now().spent.saturating_add(units)))
    }
}

impl Drop for Allowance {
    fn drop(&mut self) {
        ALLOWED.set(self.0);
    }
}

/// Whether the open [`Allowance`] is out. `false` where none is open.
pub(super) fn spent_out() -> bool {
    NOTED.get().spent > ALLOWED.get()
}

/// Counts `units` of coefficient work done at a wider ring: steps of a word
/// of the gcd that brings a coefficient to lowest terms, which is where the
/// time goes.
pub(super) fn spend(units: u64) {
    if units > 0 {
        let mut noted = NOTED.get();
        noted.spent = noted.spent.saturating_add(units);
        NOTED.set(noted);
    }
}

/// **Notes that the ring's coefficient bound stopped an operation**
/// ([`Rat::from_parts`](super::rational::Rat), an alignment in its `add`).
/// Every reader of the bound notes here.
pub(super) fn ring_stopped() {
    let mut noted = NOTED.get();
    noted.stopped = noted.stopped.wrapping_add(1);
    NOTED.set(noted);
}

/// Notes that the budget cost a form something without refusing it: a
/// gcd or a division that ran out of work (a cancellation not made), or
/// a root square held past the budget (module docs). A decision that such a
/// form leaves unproven is reported `Budget`.
pub(super) fn fell_short() {
    let mut noted = NOTED.get();
    noted.short = noted.short.wrapping_add(1);
    NOTED.set(noted);
}

/// Whether a form is inside the session's freezing budget — both halves
/// of the quotient, because a denominator that grows without bound costs
/// exactly what a numerator does.
pub(super) fn within(budget: SymBudget, f: &Form) -> bool {
    let ok = |p: &Poly| p.terms.len() <= budget.max_terms && p.degree() <= budget.max_degree;
    let inside = ok(&f.num) && ok(&f.den);
    #[cfg(feature = "sym-profile-testing")]
    if !inside {
        profile::note_within(budget, f);
    }
    inside
}

/// `base^n` for `n >= 0`, budget-checked at every step so a large
/// exponent freezes rather than allocating its way to the ceiling.
pub(super) fn powi_form(base: &Form, n: u32, cx: Cx) -> Option<Form> {
    // `x^0` is 1 only where `x` has a value; a poisoned base has none,
    // so the exponent cannot rescue it.
    if base.poisoned {
        return Some(Form::poison());
    }
    let mut acc = Form::poly(Poly::one());
    for _ in 0..n {
        acc = acc.mul(base, cx)?;
        if !within(cx.budget, &acc) {
            refused(Refusal::Budget);
            return None;
        }
    }
    Some(acc)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    //! The sorted-vector polynomial's invariant and its digest, on the
    //! cases a vector can handle differently from a map — a monomial
    //! arriving twice, a sum that cancels to zero, the empty
    //! polynomial, the constant term's position, and the products
    //! built in either operand order. Rows from SYM-4's reviews
    //! (`origin/sym/4-review-r2`, with `origin/sym/4-review-r1`'s
    //! differential run beside them), adopted as ordinary rows.
    use super::*;

    fn budget() -> SymBudget {
        SymBudget {
            max_terms: 4096,
            max_degree: 128,
        }
    }

    fn r(a: i128, b: i128) -> Rat {
        Rat::new(a, b, 0).unwrap()
    }

    /// Sorted strictly by monomial, no zero coefficient.
    fn canonical(p: &Poly) -> bool {
        p.terms().windows(2).all(|w| w[0].0 < w[1].0) && p.terms().iter().all(|(_, c)| !c.is_zero())
    }

    fn poly(terms: &[(&[(u128, u32)], Rat)]) -> Poly {
        let mut p = Poly::zero();
        for (m, c) in terms {
            p.insert(m.to_vec(), c.clone()).unwrap();
        }
        p
    }

    #[test]
    fn a_monomial_arriving_twice_merges_and_a_cancelling_sum_drops_the_term() {
        let x: &[(u128, u32)] = &[(7, 1)];
        let mut p = Poly::zero();
        p.insert(x.to_vec(), r(1, 3)).unwrap();
        p.insert(x.to_vec(), r(2, 3)).unwrap();
        assert_eq!(p.terms().len(), 1);
        assert_eq!(p.terms()[0].1, Rat::one());
        assert!(canonical(&p));
        // The same value inserted in the other order, and via `add`.
        let mut q = Poly::zero();
        q.insert(x.to_vec(), r(2, 3)).unwrap();
        q.insert(x.to_vec(), r(1, 3)).unwrap();
        assert_eq!(p, q);
        assert_eq!(p.digest(), q.digest());
        let s = Poly::term(x.to_vec(), r(1, 3))
            .add(&Poly::term(x.to_vec(), r(2, 3)))
            .unwrap();
        assert_eq!(s, p);
        // Cancel to zero, three ways: insert, add, add of neg.
        p.insert(x.to_vec(), r(-1, 1)).unwrap();
        assert!(p.is_zero() && p.terms().is_empty());
        assert_eq!(p, Poly::zero());
        assert_eq!(p.digest(), Poly::zero().digest());
        let t = q.add(&q.neg().unwrap()).unwrap();
        assert!(t.is_zero());
        assert_eq!(t.digest(), Poly::zero().digest());
        assert_eq!(t.as_constant(), Some(Rat::zero()));
        // A middle term cancelling out of a three-term sum keeps the
        // rest sorted and contiguous.
        let a = poly(&[(&[], r(1, 1)), (&[(3, 1)], r(2, 1)), (&[(5, 2)], r(4, 1))]);
        let b = poly(&[(&[(3, 1)], r(-2, 1)), (&[(9, 1)], r(1, 1))]);
        let c = a.add(&b).unwrap();
        assert_eq!(c.terms().len(), 3);
        assert!(canonical(&c));
        assert_eq!(
            c,
            poly(&[(&[], r(1, 1)), (&[(5, 2)], r(4, 1)), (&[(9, 1)], r(1, 1))])
        );
        assert_eq!(c, b.add(&a).unwrap());
    }

    #[test]
    fn the_constant_term_is_first_and_the_empty_polynomial_is_the_zero() {
        // The empty monomial is the least under `Vec`'s lexicographic
        // `Ord`, so the constant term is the first entry — as it was
        // the first key of the map.
        let p = poly(&[(&[(2, 1)], r(3, 1)), (&[], r(5, 1)), (&[(1, 3)], r(1, 1))]);
        assert!(p.terms()[0].0.is_empty());
        assert_eq!(p.terms()[0].1, r(5, 1));
        assert!(canonical(&p));
        assert_eq!(p.as_constant(), None);
        assert_eq!(Poly::constant(r(5, 1)).as_constant(), Some(r(5, 1)));
        assert_eq!(Poly::constant(Rat::zero()), Poly::zero());
        assert_eq!(Poly::term(vec![(4, 1)], Rat::zero()), Poly::zero());
        assert_eq!(Poly::zero().degree(), 0);
        assert_eq!(Poly::zero().add(&Poly::zero()).unwrap(), Poly::zero());
        assert_eq!(Poly::zero().mul(&p, budget()).unwrap(), Poly::zero());
        assert_eq!(p.mul(&Poly::zero(), budget()).unwrap(), Poly::zero());
        assert_eq!(Poly::zero().neg().unwrap(), Poly::zero());
        assert_eq!(p.degree(), 3);
        assert_eq!(
            Poly::one().add(&Poly::one()).unwrap().as_constant(),
            Some(r(2, 1))
        );
    }

    #[test]
    fn products_in_either_operand_order_and_either_association_are_one_polynomial() {
        // (1 + x + y)(1 - x + y²) and its mirror; then a cube two ways.
        let x: &[(u128, u32)] = &[(11, 1)];
        let y: &[(u128, u32)] = &[(13, 1)];
        let y2: &[(u128, u32)] = &[(13, 2)];
        let a = poly(&[(&[], r(1, 1)), (x, r(1, 1)), (y, r(1, 1))]);
        let b = poly(&[(&[], r(1, 1)), (x, r(-1, 1)), (y2, r(1, 1))]);
        let ab = a.mul(&b, budget()).unwrap();
        let ba = b.mul(&a, budget()).unwrap();
        assert!(canonical(&ab));
        assert_eq!(ab, ba);
        assert_eq!(ab.digest(), ba.digest());
        // 1 + x + y - x - x² - xy + y² + xy² + y³ = 1 + y - x² - xy + y² + xy² + y³
        assert_eq!(ab.terms().len(), 7);
        let abc = ab.mul(&a, budget()).unwrap();
        let bca = b.mul(&a.mul(&a, budget()).unwrap(), budget()).unwrap();
        assert_eq!(abc, bca);
        assert_eq!(abc.digest(), bca.digest());
        assert!(canonical(&abc));
        // Sums associate and commute to the bit.
        let s1 = a.add(&b).unwrap().add(&ab).unwrap();
        let s2 = ab.add(&b.add(&a).unwrap()).unwrap();
        assert_eq!(s1, s2);
        assert_eq!(s1.digest(), s2.digest());
        // Coefficients through the dyadic and the non-dyadic shape
        // agree term by term: (1/3)·(3x) == x == 0.5·(2x).
        let third_x = Poly::term(x.to_vec(), r(1, 3));
        let three = Poly::constant(r(3, 1));
        let half_x = Poly::term(x.to_vec(), Rat::of_f64(0.5).unwrap());
        let two = Poly::constant(Rat::of_f64(2.0).unwrap());
        let p = third_x.mul(&three, budget()).unwrap();
        let q = half_x.mul(&two, budget()).unwrap();
        assert_eq!(p, q);
        assert_eq!(p, Poly::indet(11));
        assert_eq!(p.digest(), Poly::indet(11).digest());
    }

    // ---- the leading-term arithmetic: grlex, mono_div, div_exact ----

    /// Every monomial over ids {3, 5, 7} with exponents 0..=3, in the
    /// type's invariant shape (sorted by id, no zero exponent).
    fn monos() -> Vec<Mono> {
        let mut out = Vec::new();
        for a in 0..=3u32 {
            for b in 0..=3u32 {
                for c in 0..=3u32 {
                    out.push(
                        [(3u128, a), (5, b), (7, c)]
                            .into_iter()
                            .filter(|&(_, e)| e > 0)
                            .collect(),
                    );
                }
            }
        }
        out
    }

    /// **`grlex` is a MONOMIAL order**, exhaustively over 64 monomials:
    /// total, antisymmetric, equal exactly on equal monomials,
    /// transitive, multiplicative (`a > b ⇒ a·m > b·m`), with `1` the
    /// least. A tie-break that is not a monomial order reds the
    /// multiplicative clause.
    #[test]
    fn grlex_is_a_monomial_order() {
        let ms = monos();
        for a in &ms {
            assert_ne!(grlex(a, &Mono::new()), Ordering::Less, "1 is the least");
            for b in &ms {
                let ab = grlex(a, b);
                assert_eq!(ab, grlex(b, a).reverse(), "antisymmetric");
                assert_eq!(ab == Ordering::Equal, a == b, "equal iff equal");
                for m in &ms {
                    let am = mono_mul(a, m).unwrap();
                    let bm = mono_mul(b, m).unwrap();
                    assert_eq!(grlex(&am, &bm), ab, "multiplicative: {a:?} {b:?} by {m:?}");
                    if ab == Ordering::Greater && grlex(b, m) == Ordering::Greater {
                        assert_eq!(grlex(a, m), Ordering::Greater, "transitive");
                    }
                }
            }
        }
    }

    /// `mono_div` inverts `mono_mul` and refuses exactly the non-divisors.
    #[test]
    fn mono_div_inverts_mono_mul() {
        let ms = monos();
        for a in &ms {
            for b in &ms {
                let ab = mono_mul(a, b).unwrap();
                assert_eq!(mono_div(&ab, b).as_ref(), Some(a));
                let divides = b.iter().all(|&(id, e)| exp_of(a, id) >= e);
                assert_eq!(mono_div(a, b).is_some(), divides, "{a:?} / {b:?}");
            }
        }
    }

    /// **The leading term is grlex's maximum, not the last in storage
    /// order**: `x² + y + x·y` (`x` id 3, `y` id 5) stores `y` last —
    /// `Mono`'s vector order puts `[(5, 1)]` after both `[(3, …)]` — while
    /// the grlex leading term is `x²` (degree 2, and the larger `x`
    /// exponent of the tie with `x·y`) and the trailing term is `y`.
    #[test]
    fn leading_is_the_grlex_maximum_not_the_stored_last() {
        let mut p = Poly::term(vec![(3, 2)], Rat::one());
        p.insert(vec![(5, 1)], Rat::one()).unwrap();
        p.insert(vec![(3, 1), (5, 1)], Rat::one()).unwrap();
        assert_ne!(
            p.terms().last().map(|(m, _)| m.clone()),
            Some(vec![(3, 2)]),
            "the row needs a storage order whose last term is not the leading one"
        );
        assert_eq!(leading(&p).map(|(m, _)| m.clone()), Some(vec![(3, 2)]));
        assert_eq!(trailing(&p).map(|(m, _)| m.clone()), Some(vec![(5, 1)]));
    }

    /// `x + k` over one indeterminate.
    fn x_plus(k: Rat) -> Poly {
        let mut p = Poly::indet(3);
        p.insert(Mono::new(), k).unwrap();
        p
    }

    /// `x^n − 1` over one indeterminate.
    fn x_pow_minus_one(n: u32) -> Poly {
        let mut p = Poly::term(vec![(3, n)], Rat::one());
        p.insert(Mono::new(), Rat::new(-1, 1, 0).unwrap()).unwrap();
        p
    }

    /// **The step cap is the budget's term cap.** `(x^n − 1)/(x − 1)`
    /// has an `n`-term quotient: under a 50-term budget `n = 50` divides
    /// and `n = 51` declines although `D | N`, and under the tests'
    /// 4096-term budget `n = 600` divides.
    #[test]
    fn the_division_is_capped_at_the_budgets_term_cap() {
        let d = x_plus(Rat::new(-1, 1, 0).unwrap());
        let small = SymBudget {
            max_terms: 50,
            max_degree: 1024,
        };
        let q = x_pow_minus_one(50)
            .div_exact(&d, small)
            .expect("50 terms fit");
        assert_eq!(q.terms().len(), 50);
        assert!(x_pow_minus_one(51).div_exact(&d, small).is_none());
        let big = SymBudget {
            max_terms: 4096,
            max_degree: 1024,
        };
        let q = x_pow_minus_one(600)
            .div_exact(&d, big)
            .expect("600 terms fit");
        assert_eq!(q.terms().len(), 600);
        assert_eq!(q.mul(&d, big).unwrap(), x_pow_minus_one(600));
    }

    /// **A non-zero remainder is a decline, never a quotient**: `(x² + x
    /// + 1)/(x + 1)` leaves the constant `1`, and a division that
    /// dropped it would answer `x`.
    #[test]
    fn a_non_zero_remainder_declines() {
        let d = x_plus(Rat::one());
        let mut n = Poly::term(vec![(3, 2)], Rat::one());
        n.insert(vec![(3, 1)], Rat::one()).unwrap();
        n.insert(Mono::new(), Rat::one()).unwrap();
        assert!(n.div_exact(&d, budget()).is_none());
        let exact = d.mul(&d, budget()).unwrap();
        assert_eq!(exact.div_exact(&d, budget()), Some(d.clone()));
    }

    /// **The ring refusing partway is a decline**: `x^40/(x + 2^100)`
    /// builds `2^(100·j)` coefficients until the ring refuses.
    #[test]
    fn a_ring_refusal_partway_declines() {
        let d = x_plus(Rat::new(1, 1, 100).unwrap());
        let n = Poly::term(vec![(3, 40)], Rat::one());
        assert!(n.div_exact(&d, budget()).is_none());
    }

    /// **A division that is not exact declines BEFORE any step when a
    /// necessary monomial condition fails**: `x³⁴ / (x² − y − z − u −
    /// v)` has `trail(d) = v` (grlex's least degree-1 term) not
    /// dividing `trail(x³⁴) = x³⁴`, so the division takes zero steps —
    /// the shape a rebuild-per-step loop spent the budget's whole cap on.
    #[test]
    fn a_failed_necessary_condition_declines_before_any_step() {
        let mut d = Poly::term(vec![(3, 2)], Rat::one());
        for id in [5, 7, 9, 11] {
            d.insert(vec![(id, 1)], Rat::new(-1, 1, 0).unwrap())
                .unwrap();
        }
        let n = Poly::term(vec![(3, 34)], Rat::one());
        DIV_STEPS.set(0);
        assert!(n.div_exact(&d, budget()).is_none());
        assert_eq!(
            DIV_STEPS.get(),
            0,
            "declined by the monomial conditions alone"
        );
        // And a division that does run takes one step per quotient term.
        let exact = d.mul(&d, budget()).unwrap();
        DIV_STEPS.set(0);
        assert_eq!(exact.div_exact(&d, budget()), Some(d.clone()));
        assert_eq!(DIV_STEPS.get(), d.terms().len() as u64);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod lowest_terms {
    //! The lowest-terms form's own rows: the gcd memo's key, the root
    //! relation in a sum, what the keys keep, the budget effects that
    //! do not freeze, and each step of the settle a mutant could drop
    //! without any document noticing.
    use super::*;
    use crate::sym::rational::with_coeff_bound;
    use num_bigint::BigInt;

    fn budget(max_terms: usize) -> SymBudget {
        SymBudget {
            max_terms,
            max_degree: 128,
        }
    }

    fn big() -> SymBudget {
        budget(4096)
    }

    fn x(i: u128) -> Poly {
        Poly::indet(i)
    }

    fn c(n: i128) -> Poly {
        Poly::constant(Rat::new(n, 1, 0).unwrap())
    }

    fn add(a: &Poly, b: &Poly) -> Poly {
        a.add(b).unwrap()
    }

    fn mul(a: &Poly, b: &Poly) -> Poly {
        a.mul(b, big()).unwrap()
    }

    fn clear_memo() {
        SETTLE_GCDS.with(|m| m.borrow_mut().clear());
    }

    /// `u·(x + 1)` against the key `u·(y² + x)` for `u = (2⁷⁰ + 1)·x +
    /// y`: square-free, of degree two, so `settle` asks the gcd, whose
    /// answer `u` lifts at the ring's own bound and not at 32 bits.
    fn shared_pair() -> (Poly, Poly) {
        let wide = Rat::of_bigints(BigInt::from(2).pow(70) + 1, BigInt::from(1)).unwrap();
        let u = add(&x(1).scaled(&wide).unwrap(), &x(2));
        let num = mul(&u, &add(&x(1), &c(1)));
        let key = gcd::monic(&mul(&u, &add(&mul(&x(2), &x(2)), &x(1))))
            .unwrap()
            .1;
        (num, key)
    }

    fn found(g: &Option<Poly>) -> bool {
        g.as_ref().is_some_and(|g| g.as_constant().is_none())
    }

    /// Whether the budget cost anything since `mark`, which moves to now.
    fn short_since(mark: &mut Mark) -> bool {
        let short = mark.lost().short;
        *mark = Mark::now();
        short
    }

    /// **A gcd's hit comes to what the gcd came to at a wider ring**, and one
    /// that ran out of its allowance is not kept: it may be half done. Red
    /// with a hit that notes no work, and with the entry kept.
    #[test]
    fn a_gcds_work_is_noted_on_a_hit_and_half_a_one_is_not_kept() {
        let (num, key) = shared_pair();
        clear_memo();
        with_coeff_bound(1024, || {
            let work = || {
                let before = Mark::now();
                let g = settle_gcd(&num, &key, big());
                (g, before.since().spent)
            };
            {
                let _none = Allowance::of(0);
                assert_eq!(work().0, None);
            }
            let (g, first) = work();
            assert!(found(&g) && first > 0, "{g:?}, {first}");
            assert_eq!(work(), (g, first));
        });
    }

    /// **The gcd memo keys the ring's coefficient bound**: the pair's
    /// gcd is found at the default ring and declined at 32 bits, and an
    /// answer at one bound is never the answer at the other, in either
    /// order. Reds with the bound dropped from the key.
    #[test]
    fn the_gcd_memo_keys_the_ring_bound() {
        let (num, key) = shared_pair();
        clear_memo();
        let wide = settle_gcd(&num, &key, big());
        assert!(found(&wide), "at the default ring the gcd is u: {wide:?}");
        let narrow = with_coeff_bound(32, || settle_gcd(&num, &key, big()));
        assert!(narrow.is_none(), "a 32-bit ring declines: {narrow:?}");
        clear_memo();
        assert!(with_coeff_bound(32, || settle_gcd(&num, &key, big())).is_none());
        assert_eq!(
            settle_gcd(&num, &key, big()),
            wide,
            "a narrow ring's decline answered the default ring's ask"
        );
        // The bound's stop is noted by the memo's answer as by the gcd,
        // and a gcd that was found notes none.
        for (bits, ask) in [(32, "from the memo"), (32, "again")] {
            let before = Mark::now();
            assert!(with_coeff_bound(bits, || settle_gcd(&num, &key, big())).is_none());
            assert!(before.lost().stopped, "{ask}: the bound's decline is noted");
        }
        let before = Mark::now();
        assert_eq!(settle_gcd(&num, &key, big()), wide);
        assert!(
            !before.lost().stopped,
            "a gcd that is found was not stopped"
        );
        assert_eq!(
            Form::quotient(num.clone(), key.clone(), Cx::plain(big())).unwrap(),
            {
                clear_memo();
                Form::quotient(num, key, Cx::plain(big())).unwrap()
            },
            "the quotient after a narrow ask is the fresh one"
        );
        clear_memo();
    }

    /// **The gcd memo keys the work bound**: a budget whose work runs
    /// out declines the pair, a larger one finds the factor, and
    /// neither answers for the other, in either order. Reds with the
    /// work bound dropped from the key.
    #[test]
    fn the_gcd_memo_keys_the_work_bound() {
        let (num, key) = shared_pair();
        let (short, long) = (budget(1), big());
        clear_memo();
        let declined = settle_gcd(&num, &key, short);
        assert!(declined.is_none(), "128 operations is not enough");
        assert!(
            found(&settle_gcd(&num, &key, long)),
            "the short ask's decline answered"
        );
        clear_memo();
        assert!(found(&settle_gcd(&num, &key, long)));
        assert!(
            settle_gcd(&num, &key, short).is_none(),
            "the long ask's factor answered the short one"
        );
        clear_memo();
    }

    /// `sqrt(x² + y²)`, as the table of a walk that knows the roots.
    const S: u128 = 101;
    const T: u128 = 102;

    fn root_table() -> IndetMap<AtomInfo> {
        let mut atoms = IndetMap::default();
        let arg = add(&mul(&x(1), &x(1)), &mul(&x(2), &x(2)));
        atoms.insert(
            S,
            AtomInfo {
                op: SymOp::Sqrt,
                payload: 0,
                args: [Some(Arc::new(Form::poly(arg))), None, None],
            },
        );
        atoms.insert(
            T,
            AtomInfo {
                op: SymOp::Sqrt,
                payload: 0,
                args: [Some(Arc::new(Form::poly(c(2)))), None, None],
            },
        );
        atoms
    }

    fn rooted(atoms: &IndetMap<AtomInfo>, b: SymBudget) -> Cx<'_> {
        Cx {
            budget: b,
            roots: Some(Roots { atoms, abs: true }),
        }
    }

    fn squares(f: &Form, id: u128) -> bool {
        f.num
            .monos()
            .chain(f.den.monos())
            .flat_map(|m| m.iter())
            .any(|&(i, e)| i == id && e >= 2)
    }

    /// **A sum over a root key reduces its square**: `1/s + s` is
    /// `(1 + X)/s` for `s = sqrt(X)`, one form with no `s²` in it, and
    /// so is `(s + 1)/s + s/t` with the root a cofactor of the other
    /// key. Reds with `Form::add` leaving its numerator unreduced.
    #[test]
    fn a_sum_over_a_root_key_reduces_its_square() {
        let atoms = root_table();
        let cx = rooted(&atoms, big());
        let s = Form::poly(x(S));
        let inv = s.recip(cx).unwrap();
        let sum = inv.add(&s, cx).unwrap();
        assert!(!squares(&sum, S), "s² left in 1/s + s: {sum:?}");
        let one_plus_x = add(&c(1), &add(&mul(&x(1), &x(1)), &mul(&x(2), &x(2))));
        let spelled = Form::poly(one_plus_x).mul(&inv, cx).unwrap();
        assert_eq!(sum, spelled, "1/s + s and (1 + X)/s are one form");
        let t = x(3);
        let a = Form::quotient(add(&x(S), &c(1)), x(S), cx).unwrap();
        let b = Form::quotient(x(S), t, cx).unwrap();
        let sum = a.add(&b, cx).unwrap();
        assert!(!squares(&sum, S), "s² left in (s + 1)/s + s/t: {sum:?}");
    }

    /// **What a form's keys keep**: in `1/(x² − 1) · 1/(x − 1)` the two
    /// keys share `x − 1` — nothing refines a product's keys against
    /// each other — and still each key is monic and square-free, none
    /// shares a factor with the numerator, the denominator is the
    /// product, and the form is the one `1/((x − 1)²(x + 1))` mints.
    #[test]
    fn a_products_keys_may_share_a_factor_and_the_form_is_still_in_lowest_terms() {
        let cx = Cx::plain(big());
        let x2m1 = add(&mul(&x(1), &x(1)), &c(-1));
        let xm1 = add(&x(1), &c(-1));
        let a = Form::quotient(Poly::one(), x2m1.clone(), cx).unwrap();
        let b = Form::quotient(Poly::one(), xm1.clone(), cx).unwrap();
        let p = a.mul(&b, cx).unwrap();
        let keys: Vec<&Poly> = p.keys.iter().map(|(_, k, _)| &**k).collect();
        assert_eq!(keys.len(), 2, "{keys:?}");
        let mut work = gcd::Work::new(1 << 20);
        assert_eq!(
            gcd::gcd(keys[0], keys[1], &mut work),
            Some(xm1.clone()),
            "the keys share x − 1"
        );
        for k in &keys {
            assert_eq!(gcd::monic(k).unwrap().1, **k, "monic: {k:?}");
            let pieces = gcd::squarefree(k, &mut gcd::Work::new(1 << 20)).unwrap();
            assert!(pieces.iter().all(|(_, e)| *e == 1), "square-free: {k:?}");
            assert_eq!(
                gcd::gcd(&p.num, k, &mut gcd::Work::new(1 << 20)),
                Some(Poly::one())
            );
        }
        assert_eq!(p.den, mul(&x2m1, &xm1), "the denominator is the product");
        let minted = Form::quotient(Poly::one(), mul(&x2m1, &xm1), cx).unwrap();
        assert_eq!(p, minted, "one form");
    }

    /// **A held root square is the budget's**: `(s·x)·s` at a one-term
    /// reach reduces to `X·x`, two terms, so the product holds `s²·x`
    /// (one term) and notes [`fell_short`]. Reds with the note dropped.
    #[test]
    fn a_held_root_square_is_noted_as_the_budgets() {
        let atoms = root_table();
        let cx = rooted(&atoms, budget(1));
        let a = Form::poly(mul(&x(S), &x(1)));
        let b = Form::poly(x(S));
        let mut mark = Mark::now();
        let p = a.mul(&b, cx).expect("held, not refused");
        assert!(squares(&p, S), "the square is held: {p:?}");
        assert!(short_since(&mut mark), "and noted as the budget's");
        let roomy = a.mul(&b, rooted(&atoms, big())).unwrap();
        assert!(!squares(&roomy, S), "reduced with room");
        assert!(!short_since(&mut mark), "and not noted");
    }

    /// **A gcd out of work is the budget's**: the shared pair at a
    /// one-term budget (128 operations) declines, the decline is noted,
    /// and a memo hit notes it again; with room it is found and not
    /// noted. Reds with the note dropped, at either the gcd or the hit.
    #[test]
    fn a_gcd_out_of_work_is_noted_as_the_budgets() {
        let (num, key) = shared_pair();
        clear_memo();
        let mut mark = Mark::now();
        assert!(settle_gcd(&num, &key, budget(1)).is_none());
        assert!(short_since(&mut mark), "the decline is the budget's");
        assert!(settle_gcd(&num, &key, budget(1)).is_none());
        assert!(short_since(&mut mark), "and so is the memo's answer");
        assert!(found(&settle_gcd(&num, &key, big())));
        assert!(!short_since(&mut mark), "a gcd with room notes nothing");
        clear_memo();
    }

    /// **A division at its step cap is the budget's**: `(x²⁰⁰ − 1)/(x −
    /// 1)` takes 200 steps, past a one-term budget's 128, so it declines
    /// and notes it; `(x¹⁰⁰ − 1)/(x − 1)` fits and does not. The cap
    /// scales with the budget (`SymBudget::max_work`).
    #[test]
    fn a_division_at_its_step_cap_is_noted_as_the_budgets() {
        let pow = |n: u32| add(&Poly::term(vec![(1, n)], Rat::one()), &c(-1));
        let d = add(&x(1), &c(-1));
        let small = Cx::plain(budget(1));
        let mut mark = Mark::now();
        assert!(divide_out(&pow(200), &d, small).is_none());
        assert!(short_since(&mut mark), "the cap is the budget's");
        assert!(divide_out(&pow(100), &d, small).is_some());
        assert!(
            !short_since(&mut mark),
            "a division inside it notes nothing"
        );
        assert!(divide_out(&pow(200), &d, Cx::plain(budget(2))).is_some());
        assert!(!short_since(&mut mark), "and the cap moves with the budget");
    }

    /// `2⁶⁴ − 1`, `2` and `−(2⁶⁴ − 1)` — three products landing on one
    /// monomial `xyz`, in this order: summed in order, `2⁶⁴ + 1` passes
    /// a 64-bit ring; summed in reverse, every partial sum fits.
    /// `pad` extra terms in fresh indeterminates on each side carry the
    /// product past [`SORTED_PRODUCT_PAIRS`] so the sorted product
    /// takes it.
    fn order_witness(pad: u128) -> (Poly, Poly) {
        let w = Rat::of_bigints(BigInt::from(2).pow(64) - 1, BigInt::from(1)).unwrap();
        let mut a = add(&add(&x(1), &x(2)), &x(3));
        let mut b = Poly::zero();
        b.insert(vec![(2, 1), (3, 1)], w.clone()).unwrap();
        b.insert(vec![(1, 1), (3, 1)], Rat::new(2, 1, 0).unwrap())
            .unwrap();
        b.insert(vec![(1, 1), (2, 1)], w.neg().unwrap()).unwrap();
        for i in 0..pad {
            a = add(&a, &x(100 + i));
            b = add(&b, &x(1000 + i));
        }
        (a, b)
    }

    /// **A product sums each monomial in `(a-term, b-term)` order**, on
    /// both paths: the witness refuses at a 64-bit ring whether the
    /// product is inserted term by term or sorted once, and its operands
    /// swapped build. Reds with either path summing in another order.
    #[test]
    fn a_product_sums_in_operand_order_and_refuses_where_that_order_does() {
        for pad in [0, 40] {
            let (a, b) = order_witness(pad);
            let pairs = a.terms().len() * b.terms().len();
            assert_eq!(pad == 0, pairs <= SORTED_PRODUCT_PAIRS, "the path");
            with_coeff_bound(64, || {
                assert!(a.mul(&b, big()).is_none(), "in order, pad {pad}: refused");
                assert!(b.mul(&a, big()).is_some(), "swapped, pad {pad}: built");
            });
        }
    }

    /// **A minted key is square-free**: `1/((x + 1)²·(x + y))` holds the
    /// keys `x + 1` squared and `x + y`, not their product. Reds with
    /// the square-free split dropped from `mint`.
    #[test]
    fn a_minted_key_is_square_free() {
        let x1 = add(&x(1), &c(1));
        let xy = add(&x(1), &x(2));
        let f = Form::quotient(Poly::one(), mul(&mul(&x1, &x1), &xy), Cx::plain(big())).unwrap();
        let mut keys: Vec<(Poly, u32)> =
            f.keys.iter().map(|(_, k, e)| ((**k).clone(), *e)).collect();
        keys.sort_by_key(|(_, e)| *e);
        assert_eq!(keys, vec![(xy, 1), (x1, 2)], "{:?}", f.keys);
    }

    /// **A constant root binomial goes above the line**: `1/(√2 + 1)` is
    /// `√2 − 1`, denominator one. Reds with `rationalize_constants`
    /// dropped.
    #[test]
    fn a_constant_root_binomial_is_rationalised() {
        let atoms = root_table();
        let cx = rooted(&atoms, big());
        let f = Form::quotient(Poly::one(), add(&x(T), &c(1)), cx).unwrap();
        assert!(f.keys.is_empty(), "no key: {f:?}");
        assert_eq!(f.num, add(&x(T), &c(-1)), "√2 − 1");
    }

    /// **A key sharing a proper factor with the numerator is split by
    /// the gcd** — `u = x² + y` against the key `u·(y² + x)`, which is
    /// square-free and not linear, so neither the mint's split nor a
    /// trial division sees it — through a quotient, and through a sum
    /// over the one key whose operands share nothing with it and whose
    /// sum does. Reds with the settle's gcd declining.
    #[test]
    fn a_shared_factor_neither_divides_is_cancelled_by_the_gcd() {
        let cx = Cx::plain(big());
        let u = add(&mul(&x(1), &x(1)), &x(2));
        let v = add(&mul(&x(2), &x(2)), &x(1));
        let w = add(&x(2), &c(2));
        let k = mul(&u, &v);
        let want = Form::quotient(w.clone(), v.clone(), cx).unwrap();
        let q = Form::quotient(mul(&u, &w), k.clone(), cx).unwrap();
        assert_eq!(q, want, "u·w / (u·v) is w/v");
        let over = |n: Poly| Form::quotient(n, k.clone(), cx).unwrap();
        let (a, b) = (over(mul(&mul(&x(1), &x(1)), &w)), over(mul(&x(2), &w)));
        assert_eq!(a.keys.len(), 1, "x²·w shares nothing with the key: {a:?}");
        let sum = a.add(&b, cx).unwrap();
        assert_eq!(sum, want, "x²·w/(u·v) + y·w/(u·v) is w/v");
    }

    /// **A product past the work bound is refused before it is built**:
    /// a 130-term sum squared is 16,900 term pairs, past a 130-term
    /// budget's 16,640, and at a 133-term budget it is formed (its
    /// 8,515 terms are the caller's to freeze). Reds with the pair gate
    /// dropped from `Poly::mul`.
    #[test]
    fn a_product_past_the_work_bound_is_refused_before_it_is_built() {
        let sum = (0..130).fold(Poly::zero(), |acc, i| add(&acc, &x(i + 1)));
        assert!(sum.mul(&sum, budget(130)).is_none(), "16,900 > 16,640");
        assert!(sum.mul(&sum, budget(133)).is_some(), "16,900 ≤ 17,024");
    }

    /// `Σ c·x^a·y^b·s^e` over `(a, b, e)` with unit coefficients.
    fn rooted_sum(terms: impl IntoIterator<Item = (u32, u32, u32)>) -> Poly {
        let mut num = Poly::zero();
        for (a, b, e) in terms {
            let m: Mono = [(1, a), (2, b), (S, e)]
                .into_iter()
                .filter(|&(_, k)| k > 0)
                .collect();
            num.insert(m, Rat::new(1, 1, 0).unwrap()).unwrap();
        }
        num
    }

    /// **A root substitution past the work bound is refused before it
    /// is built**, at the bound: `s²·Σ_{a+b=63} x^a·y^b` for
    /// `s = sqrt(x² + y²)` forms 128 term pairs, a one-term budget's
    /// `max_work`, and is formed; one plain term more is 129 pairs, and
    /// is refused, though they collapse to 67 monomials. Reds with the
    /// pair gate dropped from `reduce_roots`, or with it read at `>=`.
    /// "Before" is held by the time bar, not here:
    /// `sym::tests::a_decision_that_closes_only_with_rule_g_off` runs
    /// past the fast set's bar with the gate moved below the loop.
    #[test]
    fn a_root_substitution_past_the_work_bound_is_refused_before_it_is_built() {
        let atoms = root_table();
        let at = (0..64).map(|a| (a, 63 - a, 2));
        let num = rooted_sum(at.clone());
        let _ = REFUSED.take();
        let (up, _) = reduce_roots(num, rooted(&atoms, budget(1))).expect("128 pairs ≤ 128");
        assert_eq!(up.terms().len(), 66, "the pairs collapse to 66 monomials");
        let past = rooted_sum(at.chain([(70, 0, 0)]));
        assert!(
            reduce_roots(past.clone(), rooted(&atoms, budget(1))).is_none(),
            "129 pairs > 128"
        );
        assert_eq!(
            REFUSED.take(),
            Some(Refusal::Budget),
            "refused on the budget"
        );
        let (up, _) = reduce_roots(past, rooted(&atoms, budget(2))).expect("129 ≤ 256");
        assert_eq!(up.terms().len(), 67, "the pairs collapse to 67 monomials");
    }

    /// **Each term's pairs are counted against its own power's
    /// factor**: 20 terms at `s⁴` (`X²`, three terms), 30 at `s²` (`X`,
    /// two) and 8 plain (one) are 60 + 60 + 8 = 128 pairs, formed at a
    /// one-term budget; a ninth plain term is 129, refused. Reds with
    /// every term counted against the largest factor (174 pairs).
    #[test]
    fn a_root_substitutions_pairs_are_counted_per_power() {
        let atoms = root_table();
        let mixed = |plain: u32| {
            rooted_sum(
                (0..20)
                    .map(|a| (a, 0, 4))
                    .chain((0..30).map(|a| (a, 1, 2)))
                    .chain((0..plain).map(|a| (a, 2, 0))),
            )
        };
        let cx = rooted(&atoms, budget(1));
        assert!(reduce_roots(mixed(8), cx).is_some(), "128 pairs ≤ 128");
        let _ = REFUSED.take();
        assert!(reduce_roots(mixed(9), cx).is_none(), "129 pairs > 128");
        assert_eq!(
            REFUSED.take(),
            Some(Refusal::Budget),
            "refused on the budget"
        );
    }

    /// **A factor shared past the key's indeterminates cancels in a
    /// form**: `(x + y)(z + 3) / ((x + y)(x − 2))` is `(z + 3)/(x − 2)`,
    /// where the projection onto the key's `x, y` must not call the pair
    /// coprime. Reds with the projection always answering coprime.
    #[test]
    fn a_factor_shared_past_the_keys_indeterminates_cancels_in_a_form() {
        let cx = Cx::plain(big());
        let u = add(&x(1), &x(2));
        let (z3, x2) = (add(&x(3), &c(3)), add(&x(1), &c(-2)));
        let f = Form::quotient(mul(&u, &z3), mul(&u, &x2), cx).unwrap();
        assert_eq!(f, Form::quotient(z3, x2, cx).unwrap());
    }
}
