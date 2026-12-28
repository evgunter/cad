//! **The multivariate polynomial GCD over `Q`** that keeps a form in
//! lowest terms ([`form`]), and the square-free, pairwise-coprime
//! split of a denominator built on it. Pure Rust, in-tree: no C library
//! is linked into the kernel.
//!
//! # The algorithm, and why it is this one
//!
//! **Modular, then lifted and checked.** The gcd is computed in
//! `Z/p[x₁…xₙ]` for word-sized primes `p` by Brown's dense recursive
//! algorithm (evaluate the last variable at points of `Z/p`, recurse,
//! interpolate), the images are combined across primes by the Chinese
//! remainder theorem and read back as rationals, and the candidate is
//! accepted only when it divides both inputs EXACTLY over `Q`
//! ([`Poly::div_exact`]). Two other spellings were weighed:
//!
//! - a polynomial remainder sequence over `Q` multiplies coefficients
//!   up at every step, and the ring refuses past `COEFF_BITS`, so a
//!   gcd of two forms over `f64` literals would refuse on the swell
//!   rather than on the forms;
//! - FLINT is a C library under the LGPL; the kernel is MIT/Apache and
//!   C-free.
//!
//! **What makes the answer the gcd and not merely a common factor.** An
//! image `gcd(ā, b̄)` in `Z/p` has degree at least that of the true
//! gcd's image wherever the evaluation keeps the leading coefficients
//! (Brown; the points and primes that would drop one are skipped), so a
//! CONSTANT image proves the gcd is one, and a candidate whose degree
//! is the image's and which divides both inputs over `Q` is the gcd.
//! Every other outcome — no prime whose lift divides, a work bound
//! reached — is `None`, which the caller reads as "no cancellation
//! found": a missed cancellation keeps a larger form, never a wrong
//! one. The primes and evaluation points are fixed, so nothing is
//! random: the answer is a function of the two inputs, the [`Work`](gcd::Work) it
//! may spend, and the ring's coefficient bound
//! ([`rational::coeff_bound`]), which
//! the lift's reconstruction and the checking division both read — a
//! retry attempt at a wider ring can find a gcd the default declined.
//!
//! **Cost.** A coprime pair — the common case, a numerator against a
//! key it shares nothing with — exits at the first evaluation chain:
//! one evaluation per variable and one univariate gcd. A pair with a
//! common factor pays one image per point of each variable's degree
//! bound, at each level of the recursion.

use std::sync::OnceLock;

use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{One, Signed, Zero};

use super::form::{Mono, Poly, grlex};
use super::rational::Rat;

/// **The work a gcd may spend**, in coefficient operations counted
/// down — Brown's evaluations, interpolations and univariate gcds,
/// divisions and products alike — and the step cap of every exact
/// division it runs ([`Poly::div_exact_any`]). Past either the gcd
/// declines, and the work reads [`Work::exhausted`]: a decline the
/// budget caused, which the caller reports, as against one the
/// algebra caused (no prime whose lift divides), which it does not.
pub(super) struct Work {
    left: u64,
    steps: usize,
    out: bool,
}

impl Work {
    /// `bound` coefficient operations, and divisions of at most `bound`
    /// steps.
    pub(super) fn new(bound: usize) -> Self {
        Self {
            left: bound as u64,
            steps: bound,
            out: false,
        }
    }

    fn spend(&mut self, n: usize) -> Option<()> {
        match self.left.checked_sub(n as u64) {
            Some(left) => {
                self.left = left;
                Some(())
            }
            None => {
                self.out = true;
                None
            }
        }
    }

    /// The step cap of one exact division under this work.
    pub(super) fn steps(&self) -> usize {
        self.steps
    }

    /// Notes that a division ran into [`Work::steps`].
    pub(super) fn capped(&mut self) {
        self.out = true;
    }

    /// Whether the work ran out, or a division reached its step cap.
    pub(super) fn exhausted(&self) -> bool {
        self.out
    }
}

// ------------------------------------------------------------ Z/p

/// The primes the images are taken over: the largest below `2^62`,
/// found once by a deterministic Miller–Rabin.
fn primes() -> &'static [u64] {
    // kept-result: free — integer arithmetic
    static PRIMES: OnceLock<Vec<u64>> = OnceLock::new();
    PRIMES.get_or_init(|| {
        let mut out = Vec::new();
        let mut n = (1u64 << 62) - 1;
        while out.len() < 12 {
            if is_prime(n) {
                out.push(n);
            }
            n -= 2;
        }
        out
    })
}

fn mulm(a: u64, b: u64, p: u64) -> u64 {
    ((u128::from(a) * u128::from(b)) % u128::from(p)) as u64
}

fn addm(a: u64, b: u64, p: u64) -> u64 {
    let s = a + b;
    if s >= p { s - p } else { s }
}

fn subm(a: u64, b: u64, p: u64) -> u64 {
    if a >= b { a - b } else { a + p - b }
}

fn powm(mut a: u64, mut e: u64, p: u64) -> u64 {
    let mut r = 1;
    while e > 0 {
        if e & 1 == 1 {
            r = mulm(r, a, p);
        }
        a = mulm(a, a, p);
        e >>= 1;
    }
    r
}

/// `a⁻¹ mod p`, for `a ≠ 0` and `p` prime.
fn invm(a: u64, p: u64) -> u64 {
    powm(a, p - 2, p)
}

/// Deterministic for every `u64` with these bases.
fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let bases = [2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    for &b in &bases {
        if n.is_multiple_of(b) {
            return n == b;
        }
    }
    let (mut d, mut s) = (n - 1, 0);
    while d % 2 == 0 {
        d /= 2;
        s += 1;
    }
    'witness: for &b in &bases {
        let mut x = powm(b, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = mulm(x, x, n);
            if x == n - 1 {
                continue 'witness;
            }
        }
        return false;
    }
    true
}

/// A rational's image in `Z/p`; `None` where `p` divides its
/// denominator.
fn rat_mod(c: &Rat, p: u64) -> Option<u64> {
    let (n, d, e) = c.parts();
    let m = BigInt::from(p);
    let n = n.mod_floor(&m);
    let d = d.mod_floor(&m);
    let to = |b: &BigInt| u64::try_from(b).ok();
    let (n, d) = (to(&n)?, to(&d)?);
    if d == 0 {
        return None;
    }
    let two = if e >= 0 {
        powm(2, u64::from(e.unsigned_abs()), p)
    } else {
        invm(powm(2, u64::from(e.unsigned_abs()), p), p)
    };
    Some(mulm(mulm(n, invm(d, p), p), two, p))
}

// ----------------------------------------------- univariate over Z/p

/// A dense univariate polynomial over `Z/p`, low degree first, no
/// trailing zero (the zero polynomial is empty).
type Up = Vec<u64>;

fn utrim(mut a: Up) -> Up {
    while a.last() == Some(&0) {
        a.pop();
    }
    a
}

fn ueval(a: &Up, x: u64, p: u64) -> u64 {
    a.iter()
        .rev()
        .fold(0, |acc, &c| addm(mulm(acc, x, p), c, p))
}

fn uscale(a: &Up, k: u64, p: u64) -> Up {
    utrim(a.iter().map(|&c| mulm(c, k, p)).collect())
}

fn uadd(a: &Up, b: &Up, p: u64) -> Up {
    let n = a.len().max(b.len());
    utrim(
        (0..n)
            .map(|i| addm(*a.get(i).unwrap_or(&0), *b.get(i).unwrap_or(&0), p))
            .collect(),
    )
}

fn umul(a: &Up, b: &Up, p: u64) -> Up {
    if a.is_empty() || b.is_empty() {
        return Up::new();
    }
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            out[i + j] = addm(out[i + j], mulm(x, y, p), p);
        }
    }
    utrim(out)
}

/// `(q, r)` with `a = q·b + r`, `deg r < deg b`, for `b ≠ 0`.
fn udivrem(a: &Up, b: &Up, p: u64) -> (Up, Up) {
    let mut r = a.clone();
    if r.len() < b.len() {
        return (Up::new(), r);
    }
    let inv = invm(*b.last().unwrap_or(&1), p);
    let mut q = vec![0; r.len() - b.len() + 1];
    while r.len() >= b.len() && !r.is_empty() {
        let shift = r.len() - b.len();
        let k = mulm(*r.last().unwrap_or(&0), inv, p);
        q[shift] = k;
        for (j, &c) in b.iter().enumerate() {
            r[shift + j] = subm(r[shift + j], mulm(k, c, p), p);
        }
        r = utrim(r);
    }
    (utrim(q), r)
}

fn umonic(a: &Up, p: u64) -> Up {
    match a.last() {
        Some(&l) => uscale(a, invm(l, p), p),
        None => Up::new(),
    }
}

/// The monic gcd; zero only for two zeros.
fn ugcd(a: &Up, b: &Up, p: u64) -> Up {
    let (mut a, mut b) = (a.clone(), b.clone());
    while !b.is_empty() {
        let (_, r) = udivrem(&a, &b, p);
        a = b;
        b = r;
    }
    umonic(&a, p)
}

// --------------------------------------------- multivariate over Z/p

/// A dense exponent vector over the gcd's local variables.
type Exps = Vec<u16>;

/// A sparse polynomial over `Z/p`, terms sorted by `Exps` DESCENDING
/// (lexicographic, the first variable most significant), no zero
/// coefficient.
type Mp = Vec<(Exps, u64)>;

/// Sorts and merges an unsorted list of terms into an [`Mp`].
fn mp_from(mut terms: Vec<(Exps, u64)>, p: u64) -> Mp {
    terms.sort_by(|a, b| b.0.cmp(&a.0));
    let mut out: Mp = Vec::with_capacity(terms.len());
    for (e, c) in terms {
        match out.last_mut() {
            Some((le, lc)) if *le == e => *lc = addm(*lc, c, p),
            _ => out.push((e, c)),
        }
    }
    out.retain(|(_, c)| *c != 0);
    out
}

/// The terms grouped by their exponents on the variables BEFORE `k`,
/// each group a univariate polynomial in variable `k` (whose exponent
/// is zeroed in the key), keys descending.
fn split_at(a: &Mp, k: usize) -> Vec<(Exps, Up)> {
    let mut groups: std::collections::BTreeMap<Exps, Up> = std::collections::BTreeMap::new();
    for (e, c) in a {
        let mut key = e.clone();
        let d = usize::from(key[k]);
        key[k] = 0;
        let up = groups.entry(key).or_default();
        if up.len() <= d {
            up.resize(d + 1, 0);
        }
        up[d] = *c;
    }
    groups.into_iter().rev().collect()
}

fn join(groups: &[(Exps, Up)], k: usize, p: u64) -> Mp {
    let mut terms = Vec::new();
    for (key, up) in groups {
        for (d, &c) in up.iter().enumerate() {
            if c != 0 {
                let mut e = key.clone();
                e[k] = d as u16;
                terms.push((e, c));
            }
        }
    }
    mp_from(terms, p)
}

/// `a` at `x_k = alpha`.
fn eval_at(a: &Mp, k: usize, alpha: u64, p: u64, work: &mut Work) -> Option<Mp> {
    work.spend(a.len())?;
    let terms = a
        .iter()
        .map(|(e, c)| {
            let mut e2 = e.clone();
            let d = e2[k];
            e2[k] = 0;
            (e2, mulm(*c, powm(alpha, u64::from(d), p), p))
        })
        .collect();
    Some(mp_from(terms, p))
}

fn mp_monic(a: &Mp, p: u64) -> Mp {
    let Some((_, l)) = a.first() else {
        return Mp::new();
    };
    let inv = invm(*l, p);
    a.iter()
        .map(|(e, c)| (e.clone(), mulm(*c, inv, p)))
        .collect()
}

fn is_constant(a: &Mp) -> bool {
    a.len() == 1 && a[0].0.iter().all(|&d| d == 0)
}

/// The evaluation points: fixed, spread over `Z/p`, never small
/// integers (a document's polynomials are often special at 0 and 1).
fn point(i: u64, p: u64) -> u64 {
    mulm(0x9E37_79B9_7F4A_7C15 % p, i + 7, p)
}

/// **Brown's gcd in `Z/p[x₀…x_{k−1}]`**, monic (lexicographic leading
/// coefficient one); `None` where the work runs out or no set of points
/// interpolates.
fn brown(a: &Mp, b: &Mp, k: usize, p: u64, work: &mut Work) -> Option<Mp> {
    let n = a.first().map_or(0, |t| t.0.len());
    if a.is_empty() {
        return Some(mp_monic(b, p));
    }
    if b.is_empty() {
        return Some(mp_monic(a, p));
    }
    if k == 0 {
        return Some(vec![(vec![0; n], 1)]);
    }
    let last = k - 1;
    let uses = |m: &Mp| m.iter().any(|(e, _)| e[last] > 0);
    if !uses(a) && !uses(b) {
        return brown(a, b, last, p, work);
    }
    work.spend(a.len() + b.len())?;
    let (ga, gb) = (split_at(a, last), split_at(b, last));
    // The univariate contents, their gcd and the divisions by them cost
    // about the square of the degree per group: metered so, beside the
    // evaluations below.
    let width = |g: &[(Exps, Up)]| g.iter().map(|(_, u)| u.len()).max().unwrap_or(0);
    let groups = ga.len() + gb.len() + 1;
    let w = width(&ga).max(width(&gb));
    work.spend(groups.saturating_mul(w).saturating_mul(w).saturating_mul(2))?;
    let content = |g: &[(Exps, Up)]| g.iter().fold(Up::new(), |acc, (_, u)| ugcd(&acc, u, p));
    let (ca, cb) = (content(&ga), content(&gb));
    let c = ugcd(&ca, &cb, p);
    let prim = |g: Vec<(Exps, Up)>, cont: &Up| -> Vec<(Exps, Up)> {
        g.into_iter()
            .map(|(key, u)| (key, udivrem(&u, cont, p).0))
            .collect()
    };
    let (ga, gb) = (prim(ga, &ca), prim(gb, &cb));
    if k == 1 {
        // Univariate: the content IS the gcd.
        return Some(join(&[(vec![0; n], c)], last, p));
    }
    let (lca, lcb) = (ga[0].1.clone(), gb[0].1.clone());
    let g = ugcd(&lca, &lcb, p);
    let deg = |gs: &[(Exps, Up)]| gs.iter().map(|(_, u)| u.len()).max().unwrap_or(1) - 1;
    let bound = deg(&ga).min(deg(&gb)) + g.len() - 1;
    let (a1, b1) = (join(&ga, last, p), join(&gb, last, p));
    let mut h: Option<Vec<(Exps, Up)>> = None;
    let mut q: Up = vec![1];
    let mut lead: Option<Exps> = None;
    let mut i = 0u64;
    let mut tried = 0usize;
    while tried < 4 * (bound + 2) + 8 {
        i += 1;
        let alpha = point(i, p);
        if ueval(&lca, alpha, p) == 0 || ueval(&lcb, alpha, p) == 0 {
            continue;
        }
        tried += 1;
        let img = brown(
            &eval_at(&a1, last, alpha, p, work)?,
            &eval_at(&b1, last, alpha, p, work)?,
            last,
            p,
            work,
        )?;
        if is_constant(&img) {
            return Some(mp_monic(&join(&[(vec![0; n], c)], last, p), p));
        }
        let m = img[0].0.clone();
        let img: Mp = img
            .iter()
            .map(|(e, v)| (e.clone(), mulm(*v, ueval(&g, alpha, p), p)))
            .collect();
        let restart = match &lead {
            None => true,
            Some(l) => m < *l,
        };
        if restart {
            h = Some(img.iter().map(|(e, v)| (e.clone(), vec![*v])).collect());
            q = vec![subm(0, alpha, p), 1];
            lead = Some(m);
        } else if lead.as_ref().is_some_and(|l| m > *l) {
            continue;
        } else {
            let hv = h.take()?;
            work.spend((hv.len() + img.len()).saturating_mul(q.len()))?;
            let scale = invm(ueval(&q, alpha, p), p);
            let mut keys: Vec<Exps> = hv.iter().map(|(e, _)| e.clone()).collect();
            keys.extend(img.iter().map(|(e, _)| e.clone()));
            keys.sort_by(|x, y| y.cmp(x));
            keys.dedup();
            let next = keys
                .into_iter()
                .filter_map(|key| {
                    let old = hv
                        .iter()
                        .find(|(e, _)| *e == key)
                        .map_or(Up::new(), |(_, u)| u.clone());
                    let new = img.iter().find(|(e, _)| *e == key).map_or(0, |(_, v)| *v);
                    let delta = mulm(subm(new, ueval(&old, alpha, p), p), scale, p);
                    let u = uadd(&old, &uscale(&q, delta, p), p);
                    (!u.is_empty()).then_some((key, u))
                })
                .collect();
            h = Some(next);
            q = umul(&q, &vec![subm(0, alpha, p), 1], p);
        }
        if q.len() - 1 > bound {
            let hv = h.take()?;
            work.spend(hv.len().saturating_mul(q.len()).saturating_mul(2))?;
            let cont = content(&hv);
            let w: Vec<(Exps, Up)> = hv
                .into_iter()
                .map(|(key, u)| (key, umul(&udivrem(&u, &cont, p).0, &c, p)))
                .collect();
            return Some(mp_monic(&join(&w, last, p), p));
        }
    }
    None
}

// ------------------------------------------------------------ over Q

/// The local variables of a set of polynomials: their indeterminate
/// ids, sorted and distinct.
pub(super) fn variables<'a>(ps: impl IntoIterator<Item = &'a Poly>) -> Vec<u128> {
    let mut v: Vec<u128> = ps
        .into_iter()
        .flat_map(|p| p.monos().flat_map(|m| m.iter().map(|&(id, _)| id)))
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

fn image(a: &Poly, vars: &[u128], p: u64) -> Option<Mp> {
    let mut terms = Vec::with_capacity(a.terms().len());
    for (m, c) in a.terms() {
        let mut e = vec![0u16; vars.len()];
        for &(id, d) in m {
            let i = vars.binary_search(&id).ok()?;
            e[i] = u16::try_from(d).ok()?;
        }
        terms.push((e, rat_mod(c, p)?));
    }
    Some(mp_from(terms, p))
}

fn mono_of(e: &Exps, vars: &[u128]) -> Mono {
    e.iter()
        .zip(vars)
        .filter(|(d, _)| **d > 0)
        .map(|(d, id)| (*id, u32::from(*d)))
        .collect()
}

/// `n/d` with `n ≡ c·d (mod m)` and `|n|, d ≤ √(m/2)`, or `None`.
fn reconstruct(c: &BigInt, m: &BigInt) -> Option<(BigInt, BigInt)> {
    let bound = (m / BigInt::from(2)).sqrt();
    let (mut r0, mut r1) = (m.clone(), c.mod_floor(m));
    let (mut t0, mut t1) = (BigInt::zero(), BigInt::one());
    while r1 > bound {
        let q = &r0 / &r1;
        let r2 = &r0 - &q * &r1;
        let t2 = &t0 - &q * &t1;
        (r0, r1, t0, t1) = (r1, r2, t1, t2);
    }
    if t1.is_zero() || t1.abs() > bound {
        return None;
    }
    Some(if t1.is_negative() {
        (-r1, -t1)
    } else {
        (r1, t1)
    })
}

/// **The gcd of two polynomials over `Q`**, scaled so its grlex-leading
/// coefficient is one: `Some(one)` when they are coprime, `None` where
/// the gcd declines (module docs). Both must be non-zero.
pub(super) fn gcd(a: &Poly, b: &Poly, work: &mut Work) -> Option<Poly> {
    if a.is_zero() || b.is_zero() {
        return None;
    }
    if a.as_constant().is_some() || b.as_constant().is_some() {
        return Some(Poly::one());
    }
    let vars = variables([a, b]);
    // A variable in one only cannot be in the gcd: the gcd is then the
    // gcd of the other's coefficients in it — not taken here, and a
    // disjoint pair is coprime outright.
    let (va, vb) = (variables([a]), variables([b]));
    if !va.iter().any(|v| vb.binary_search(v).is_ok()) {
        return Some(Poly::one());
    }
    if projected_coprime(a, b, work)? || projected_coprime(b, a, work)? {
        return Some(Poly::one());
    }
    let mut acc: Option<(Vec<Exps>, Vec<BigInt>, BigInt)> = None;
    for &p in primes() {
        let (Some(ap), Some(bp)) = (image(a, &vars, p), image(b, &vars, p)) else {
            continue;
        };
        // A prime that drops a leading term could shrink the image.
        if ap.len() != a.terms().len() || bp.len() != b.terms().len() {
            continue;
        }
        let g = brown(&ap, &bp, vars.len(), p, work)?;
        if is_constant(&g) {
            return Some(Poly::one());
        }
        // Normalise under grlex — the order the answer is scaled by.
        let lead = g
            .iter()
            .max_by(|x, y| grlex(&mono_of(&x.0, &vars), &mono_of(&y.0, &vars)))?;
        let inv = invm(lead.1, p);
        let mut g: Vec<(Exps, u64)> = g
            .iter()
            .map(|(e, c)| (e.clone(), mulm(*c, inv, p)))
            .collect();
        g.sort_by(|x, y| y.0.cmp(&x.0));
        let support: Vec<Exps> = g.iter().map(|(e, _)| e.clone()).collect();
        let residues: Vec<BigInt> = g.iter().map(|(_, c)| BigInt::from(*c)).collect();
        let pm = BigInt::from(p);
        acc = match acc {
            Some((s, r, m)) if s == support => {
                // CRT: x ≡ r (mod m), x ≡ c (mod p).
                let minv = BigInt::from(invm(u64::try_from(&m.mod_floor(&pm)).ok()?, p));
                let r = r
                    .iter()
                    .zip(&residues)
                    .map(|(ri, ci)| {
                        let t = ((ci - ri) * &minv).mod_floor(&pm);
                        ri + &m * t
                    })
                    .collect();
                Some((s, r, m * &pm))
            }
            Some((s, r, m)) if degree_of(&s) < degree_of(&support) => Some((s, r, m)),
            _ => Some((support, residues, pm)),
        };
        let (s, r, m) = acc.as_ref()?;
        work.spend(s.len())?;
        let mut terms = Vec::with_capacity(s.len());
        let mut whole = true;
        for (e, ri) in s.iter().zip(r) {
            let Some((nn, dd)) = reconstruct(ri, m) else {
                whole = false;
                break;
            };
            let Some(c) = Rat::of_bigints(nn, dd) else {
                whole = false;
                break;
            };
            terms.push((mono_of(e, &vars), c));
        }
        if !whole {
            continue;
        }
        terms.sort_by(|x, y| x.0.cmp(&y.0));
        let cand = Poly::from_sorted_terms(terms)?;
        if a.div_exact_any(&cand, work).is_some() && b.div_exact_any(&cand, work).is_some() {
            return Some(cand);
        }
    }
    None
}

/// **Coprime, proved on a projection**: `a`'s variables that `b` lacks
/// set to fixed points of `Z/p`, and the gcd taken in `b`'s variables
/// alone — for a numerator of hundreds of terms against a key in a
/// handful of variables, a gcd of a few terms instead of one in every
/// variable of both.
///
/// Why a constant image proves `gcd(a, b) = 1` over `Q`. The gcd `g`
/// divides `b`, so it lies in `b`'s variables. Take `g` monic under
/// grlex and `b = g·r`. Every coefficient of `b` has a `p`-integral
/// image and none vanishes (the prime is skipped otherwise), so `b`'s
/// content has `p`-adic valuation zero and its leading coefficient,
/// `r`'s, is a `p`-unit — so `r`'s content has valuation at most zero
/// and, contents multiplying (Gauss), `g`'s has valuation at least
/// zero: `g` is `p`-integral with leading coefficient one, and its
/// image `ḡ` is non-constant. `ḡ` divides `b̄`, and it divides `ā`
/// with the other variables at ANY values, since `g` does not involve
/// them. So a non-constant `g` gives a non-constant gcd of the
/// projected images, and Brown's image ([`brown`]) is never of lower
/// degree than the true one where the leading coefficients survive.
/// `Some(false)` is no claim either way — the caller computes the gcd
/// in full.
fn projected_coprime(a: &Poly, b: &Poly, work: &mut Work) -> Option<bool> {
    let vb = variables([b]);
    let va = variables([a]);
    if va.iter().all(|v| vb.binary_search(v).is_ok()) {
        return Some(false);
    }
    'primes: for &p in primes().iter().take(2) {
        let Some(bp) = image(b, &vb, p) else {
            continue;
        };
        if bp.len() != b.terms().len() {
            continue;
        }
        work.spend(a.terms().len())?;
        let mut terms = Vec::with_capacity(a.terms().len());
        for (m, c) in a.terms() {
            let Some(mut cc) = rat_mod(c, p) else {
                continue 'primes;
            };
            let mut e = vec![0u16; vb.len()];
            for &(id, d) in m {
                match vb.binary_search(&id) {
                    Ok(i) => e[i] = u16::try_from(d).ok()?,
                    Err(_) => {
                        let j = va.binary_search(&id).ok()? as u64;
                        cc = mulm(cc, powm(point(1000 + j, p), u64::from(d), p), p);
                    }
                }
            }
            terms.push((e, cc));
        }
        let ap = mp_from(terms, p);
        if ap.is_empty() {
            return Some(false);
        }
        return Some(is_constant(&brown(&ap, &bp, vb.len(), p, work)?));
    }
    Some(false)
}

fn degree_of(s: &[Exps]) -> u32 {
    s.iter()
        .map(|e| e.iter().map(|&d| u32::from(d)).sum())
        .max()
        .unwrap_or(0)
}

/// `∂p/∂x` over `Q`.
fn derivative(p: &Poly, x: u128) -> Option<Poly> {
    let mut out = Poly::zero();
    for (m, c) in p.terms() {
        let Some(&(_, e)) = m.iter().find(|(id, _)| *id == x) else {
            continue;
        };
        let mono: Mono = m
            .iter()
            .filter_map(|&(id, d)| {
                if id != x {
                    Some((id, d))
                } else {
                    (d > 1).then_some((id, d - 1))
                }
            })
            .collect();
        out.insert(mono, c.mul(&Rat::new(i128::from(e), 1, 0)?)?)?;
    }
    Some(out)
}

/// `p` scaled so its grlex-leading coefficient is one, with the scale
/// it was divided by — the normalisation a denominator's key is held
/// in. Not `root`'s `content_split`, which divides by the positive
/// content instead and so keeps every coefficient's sign: the one a
/// sign reading needs, where this one takes the leading sign away.
pub(super) fn monic(p: &Poly) -> Option<(Rat, Poly)> {
    let (_, l) = super::form::leading(p)?;
    let l = l.clone();
    Some((l.clone(), p.scaled(&l.recip()?)?))
}

/// **A non-constant polynomial split into square-free pieces**, each
/// monic: `f = c·Π gᵢ^{eᵢ}` with the `gᵢ` pairwise coprime. `None`
/// where a gcd declines — the caller keeps `f` whole, which is a key
/// that is merely not split.
pub(super) fn squarefree(f: &Poly, work: &mut Work) -> Option<Vec<(Poly, u32)>> {
    let mut pieces: Vec<(Poly, u32)> = Vec::new();
    let mut todo = vec![monic(f)?.1];
    while let Some(g) = todo.pop() {
        let x = variables([&g])[0];
        let d = derivative(&g, x)?;
        let h = gcd(&g, &d, work)?;
        if h.as_constant().is_some() {
            pieces.push((g, 1));
        } else {
            let rest = g.div_exact_any(&h, work)?;
            todo.push(h);
            todo.push(monic(&rest)?.1);
        }
    }
    coprime(pieces, work)
}

/// **A list of factors refined to pairwise-coprime pieces** with the
/// same product: two pieces that share a gcd `h` become `u/h`, `v/h`
/// and `h`, exponents added, until no pair shares one. Constants drop
/// out (the caller's scale holds them); equal pieces merge.
pub(super) fn coprime(mut pieces: Vec<(Poly, u32)>, work: &mut Work) -> Option<Vec<(Poly, u32)>> {
    let mut out: Vec<(Poly, u32)> = Vec::new();
    while let Some((u, eu)) = pieces.pop() {
        if u.as_constant().is_some() {
            continue;
        }
        let mut split = None;
        for (i, (v, _)) in out.iter().enumerate() {
            if *v == u {
                split = Some((i, None));
                break;
            }
            let h = gcd(&u, v, work)?;
            if h.as_constant().is_none() {
                split = Some((i, Some(h)));
                break;
            }
        }
        match split {
            None => out.push((u, eu)),
            Some((i, None)) => out[i].1 += eu,
            Some((i, Some(h))) => {
                let (v, ev) = out.swap_remove(i);
                pieces.push((monic(&u.div_exact_any(&h, work)?)?.1, eu));
                pieces.push((monic(&v.div_exact_any(&h, work)?)?.1, ev));
                pieces.push((h, eu + ev));
            }
        }
    }
    Some(out)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    fn r(n: i128) -> Rat {
        Rat::new(n, 1, 0).unwrap()
    }

    fn x(i: u128) -> Poly {
        Poly::indet(i)
    }

    fn c(n: i128) -> Poly {
        Poly::constant(r(n))
    }

    fn mul(a: &Poly, b: &Poly) -> Poly {
        let budget = crate::sym::SymBudget {
            max_terms: 1 << 12,
            max_degree: 1 << 10,
        };
        a.mul(b, budget).unwrap()
    }

    fn add(a: &Poly, b: &Poly) -> Poly {
        a.add(b).unwrap()
    }

    fn work() -> Work {
        Work::new(10_000_000)
    }

    #[test]
    fn the_primes_are_prime_and_distinct() {
        let ps = primes();
        assert_eq!(ps.len(), 12, "twelve primes");
        assert!(
            ps.iter().all(|&p| is_prime(p) && p < 1 << 62),
            "each below 2^62"
        );
        assert!(!is_prime((1 << 61) + 1), "a composite is refused");
    }

    #[test]
    fn a_shared_factor_is_found_and_coprime_pairs_answer_one() {
        // u = x + 2y − 3z, v = x·y + 1/3, w = y² + z.
        let u = add(&add(&x(1), &mul(&c(2), &x(2))), &mul(&c(-3), &x(3)));
        let third = Poly::constant(Rat::new(1, 3, 0).unwrap());
        let v = add(&mul(&x(1), &x(2)), &third);
        let w = add(&mul(&x(2), &x(2)), &x(3));
        let a = mul(&mul(&u, &v), &w);
        let b = mul(&mul(&u, &u), &w);
        let g = gcd(&a, &b, &mut work()).expect("a gcd");
        assert_eq!(g, monic(&mul(&u, &w)).unwrap().1, "gcd(u·v·w, u²·w) = u·w");
        let one = gcd(&v, &w, &mut work()).expect("a gcd");
        assert_eq!(one, Poly::one(), "v and w are coprime");
    }

    #[test]
    fn a_factor_shared_past_the_keys_variables_is_found_not_projected_away() {
        // u = x + 2y − 3z shared; the numerator carries t and s, the
        // key does not, so the projection runs and must not answer one.
        let u = add(&add(&x(1), &mul(&c(2), &x(2))), &mul(&c(-3), &x(3)));
        let num = mul(
            &u,
            &add(
                &mul(&mul(&x(1), &x(4)), &x(5)),
                &add(&mul(&x(2), &x(4)), &c(5)),
            ),
        );
        let key = mul(&u, &add(&mul(&x(2), &x(2)), &x(3)));
        assert_eq!(
            gcd(&num, &key, &mut work()).expect("a gcd"),
            monic(&u).unwrap().1,
            "gcd(u·(xts + yt + 5), u·(y² + z)) = u"
        );
        assert_eq!(
            gcd(&key, &num, &mut work()).expect("a gcd"),
            monic(&u).unwrap().1
        );
        let mut w = work();
        assert_eq!(projected_coprime(&num, &key, &mut w), Some(false));
        // Coprime: the projection proves it.
        let other = add(&mul(&x(2), &x(2)), &x(3));
        assert_eq!(projected_coprime(&num, &other, &mut w), Some(true));
        // Shared factor in the key's variables times a power.
        let num2 = mul(&mul(&u, &u), &add(&x(4), &c(1)));
        assert_eq!(
            gcd(&num2, &key, &mut work()).expect("a gcd"),
            monic(&u).unwrap().1
        );
    }

    #[test]
    fn a_square_splits_out_of_a_key() {
        // f = (x − y)²·(x + y + 1)
        let s = add(&x(1), &mul(&c(-1), &x(2)));
        let t = add(&add(&x(1), &x(2)), &c(1));
        let f = mul(&mul(&s, &s), &t);
        let mut pieces = squarefree(&f, &mut work()).expect("a split");
        pieces.sort_by_key(|(_, e)| *e);
        assert_eq!(pieces.len(), 2, "two pieces: {pieces:?}");
        assert_eq!(pieces[0], (monic(&t).unwrap().1, 1), "the simple factor");
        assert_eq!(pieces[1], (monic(&s).unwrap().1, 2), "the square");
    }

    #[test]
    fn rational_coefficients_past_one_word_lift() {
        // u = (2^70 + 1)·x + y/(3^20); a = u·(x + 1), b = u·(y − 5)
        let big = Rat::of_bigints(BigInt::from(2).pow(70) + 1, BigInt::one()).unwrap();
        let small = Rat::of_bigints(BigInt::one(), BigInt::from(3).pow(20)).unwrap();
        let u = add(&x(1).scaled(&big).unwrap(), &x(2).scaled(&small).unwrap());
        let a = mul(&u, &add(&x(1), &c(1)));
        let b = mul(&u, &add(&x(2), &c(-5)));
        let g = gcd(&a, &b, &mut work()).expect("a gcd");
        assert_eq!(g, monic(&u).unwrap().1, "the gcd is u, lifted over primes");
    }

    #[test]
    fn a_gcd_past_its_work_declines() {
        let u = add(&x(1), &x(2));
        let a = mul(&u, &add(&x(1), &c(3)));
        let b = mul(&u, &add(&x(2), &c(3)));
        assert!(
            gcd(&a, &b, &mut Work::new(3)).is_none(),
            "three operations is not enough"
        );
    }
}
